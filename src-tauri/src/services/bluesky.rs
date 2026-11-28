use super::{ExtractedItem, CANDIDATE_USER_AGENTS};
use crate::engine::filename::sanitize_unicode_filename;
use serde_json::Value;

/// Extracts `(user, post_id)` from a Bluesky post URL (`https://bsky.app/profile/<user>/post/<post>`).
pub fn extract_bluesky_post(url: &str) -> Option<(String, String)> {
    let idx = url.find("/profile/")?;
    let after_profile = &url[idx + "/profile/".len()..];
    let (user, rest) = after_profile.split_once("/post/")?;
    let post_id: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    if !user.is_empty() && !post_id.is_empty() {
        Some((user.to_string(), post_id))
    } else {
        None
    }
}

/// Ported from `api/src/processing/services/bluesky.js`:
/// Queries `public.api.bsky.app/xrpc/app.bsky.feed.getPostThread` to extract fullsize Bluesky images and unscaled Tenor GIFs.
pub async fn fetch_bluesky_items(
    client: &reqwest::Client,
    url: &str,
) -> Result<Vec<ExtractedItem>, String> {
    let (user, post_id) =
        extract_bluesky_post(url).ok_or_else(|| "Not a Bluesky post URL".to_string())?;
    let api_url = format!(
        "https://public.api.bsky.app/xrpc/app.bsky.feed.getPostThread?depth=0&parentHeight=0&uri=at://{}/app.bsky.feed.post/{}",
        user, post_id
    );

    let resp = client
        .get(&api_url)
        .header("User-Agent", CANDIDATE_USER_AGENTS[0])
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let json = resp.json::<Value>().await.map_err(|e| e.to_string())?;
    let embed = &json["thread"]["post"]["embed"];
    let safe_user = sanitize_unicode_filename(&user);
    let base_name = format!("bluesky_{}_{}", safe_user, post_id);

    let mut items = Vec::new();
    let images_opt = embed["images"]
        .as_array()
        .or_else(|| embed["media"]["images"].as_array());

    if let Some(images) = images_opt {
        for (idx, img) in images.iter().enumerate() {
            if let Some(full) = img["fullsize"].as_str().filter(|s| !s.is_empty()) {
                items.push(ExtractedItem {
                    url: full.to_string(),
                    filename: if images.len() == 1 {
                        format!("{}.jpg", base_name)
                    } else {
                        format!("{}_{}.jpg", base_name, idx + 1)
                    },
                });
            }
        }
    }

    if items.is_empty() {
        let ext_uri = embed["external"]["uri"]
            .as_str()
            .or_else(|| embed["media"]["external"]["uri"].as_str());
        if let Some(uri) = ext_uri {
            if uri.contains("media.tenor.com") {
                let clean_gif = uri.split('?').next().unwrap_or(uri);
                items.push(ExtractedItem {
                    url: clean_gif.to_string(),
                    filename: format!("{}.gif", base_name),
                });
            }
        }
    }

    if items.is_empty() {
        return Err("No images or GIFs found in Bluesky post".to_string());
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_bluesky_ids() {
        assert_eq!(
            extract_bluesky_post("https://bsky.app/profile/alice.bsky.social/post/3lbxyz123"),
            Some(("alice.bsky.social".to_string(), "3lbxyz123".to_string()))
        );
    }
}
