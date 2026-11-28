use super::{ExtractedItem, CANDIDATE_USER_AGENTS};
use serde_json::Value;

/// Extracts numeric post/video/photo ID from a TikTok URL, or None if it's a shortlink that needs redirect resolution.
pub fn extract_tiktok_post_id(url: &str) -> Option<String> {
    for marker in ["/video/", "/photo/", "/v/"] {
        if let Some(idx) = url.find(marker) {
            let after = &url[idx + marker.len()..];
            let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.len() >= 10 {
                return Some(digits);
            }
        }
    }
    None
}

async fn resolve_tiktok_shortlink(client: &reqwest::Client, url: &str) -> Option<String> {
    if let Some(id) = extract_tiktok_post_id(url) {
        return Some(id);
    }

    let resp = client
        .get(url)
        .header("User-Agent", CANDIDATE_USER_AGENTS[0])
        .send()
        .await
        .ok()?;

    let final_url = resp.url().as_str().to_string();
    if let Some(id) = extract_tiktok_post_id(&final_url) {
        return Some(id);
    }

    let body = resp.text().await.ok()?;
    extract_tiktok_post_id(&body)
}

/// Ported from `cobalt/api/src/processing/services/tiktok.js`:
/// Fetches TikTok's `__UNIVERSAL_DATA_FOR_REHYDRATION__` and extracts photo slideshow images + original audio.
pub async fn fetch_tiktok_slideshow_items(
    client: &reqwest::Client,
    url: &str,
    download_mode: &str,
) -> Result<Vec<ExtractedItem>, String> {
    let post_id = resolve_tiktok_shortlink(client, url)
        .await
        .ok_or_else(|| "could not resolve TikTok post ID".to_string())?;

    let target_url = format!("https://www.tiktok.com/@i/video/{}", post_id);
    let mut html = String::new();

    for ua in CANDIDATE_USER_AGENTS {
        if let Ok(resp) = client
            .get(&target_url)
            .header("User-Agent", *ua)
            .send()
            .await
        {
            if let Ok(text) = resp.text().await {
                if text.contains("__UNIVERSAL_DATA_FOR_REHYDRATION__") {
                    html = text;
                    break;
                }
            }
        }
    }

    let marker = r#"<script id="__UNIVERSAL_DATA_FOR_REHYDRATION__" type="application/json">"#;
    let after_marker = html
        .split(marker)
        .nth(1)
        .ok_or_else(|| "TikTok rehydration data not found".to_string())?;
    let json_str = after_marker
        .split("</script>")
        .next()
        .ok_or_else(|| "Malformed TikTok rehydration script".to_string())?;

    let data: Value = serde_json::from_str(json_str).map_err(|e| e.to_string())?;
    let detail = &data["__DEFAULT_SCOPE__"]["webapp.video-detail"]["itemInfo"]["itemStruct"];
    if detail.is_null() {
        return Err("TikTok itemStruct missing".to_string());
    }

    let author = detail["author"]["uniqueId"]
        .as_str()
        .unwrap_or("user")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect::<String>();
    let base_name = format!("tiktok_{}_{}", author, post_id);

    let mut items: Vec<ExtractedItem> = Vec::new();

    if download_mode != "audio" {
        if let Some(images) = detail["imagePost"]["images"].as_array() {
            for (idx, img) in images.iter().enumerate() {
                if let Some(url_list) = img["imageURL"]["urlList"].as_array() {
                    let chosen = url_list
                        .iter()
                        .filter_map(|v| v.as_str())
                        .find(|u| u.contains(".jpeg?") || u.contains(".jpg?"))
                        .or_else(|| url_list.first().and_then(|v| v.as_str()));

                    if let Some(img_url) = chosen {
                        items.push(ExtractedItem {
                            url: img_url.to_string(),
                            filename: format!("{}_photo_{}.jpg", base_name, idx + 1),
                        });
                    }
                }
            }
        }
    }

    if download_mode == "audio" || (download_mode == "auto" && !items.is_empty()) {
        let audio_url = detail["music"]["playUrl"]
            .as_str()
            .filter(|s| !s.is_empty())
            .or_else(|| detail["video"]["playAddr"].as_str().filter(|s| !s.is_empty()));

        if let Some(a_url) = audio_url {
            let ext = if a_url.contains("audio_mpeg") || a_url.contains(".mp3") {
                "mp3"
            } else {
                "m4a"
            };
            items.push(ExtractedItem {
                url: a_url.to_string(),
                filename: format!("{}_audio_original.{}", base_name, ext),
            });
        }
    }

    if items.is_empty() {
        return Err("No slideshow images found in TikTok post".to_string());
    }

    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_tiktok_ids() {
        assert_eq!(
            extract_tiktok_post_id("https://www.tiktok.com/@ramzibuild/video/7708731010443169037"),
            Some("7708731010443169037".to_string())
        );
        assert_eq!(
            extract_tiktok_post_id("https://www.tiktok.com/@user/photo/7381928374651029384?is_from_webapp=1"),
            Some("7381928374651029384".to_string())
        );
        assert_eq!(extract_tiktok_post_id("https://vt.tiktok.com/ZSY12345/"), None);
    }
}
