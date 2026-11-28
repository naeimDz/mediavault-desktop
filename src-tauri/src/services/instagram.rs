use super::{ExtractedItem, CANDIDATE_USER_AGENTS};
use serde_json::Value;

/// Extracts shortcode from an Instagram post/reel/tv URL (`/p/<id>`, `/reel/<id>`, `/reels/<id>`, `/tv/<id>`).
pub fn extract_instagram_shortcode(url: &str) -> Option<String> {
    for marker in ["/reel/", "/reels/", "/p/", "/tv/"] {
        if let Some(idx) = url.find(marker) {
            let after = &url[idx + marker.len()..];
            let code: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            if code.len() >= 5 {
                return Some(code);
            }
        }
    }
    None
}

fn parse_instagram_shortcode_media(shortcode_media: &Value, shortcode: &str) -> Vec<ExtractedItem> {
    let mut items = Vec::new();
    if shortcode_media.is_null() {
        return items;
    }

    if let Some(edges) = shortcode_media["edge_sidecar_to_children"]["edges"].as_array() {
        for (idx, edge) in edges.iter().enumerate() {
            let node = &edge["node"];
            let is_video = node["is_video"].as_bool().unwrap_or(false);
            if is_video {
                if let Some(v_url) = node["video_url"].as_str().filter(|s| !s.is_empty()) {
                    items.push(ExtractedItem {
                        url: v_url.to_string(),
                        filename: format!("instagram_{}_{}.mp4", shortcode, idx + 1),
                    });
                    continue;
                }
            }
            if let Some(img_url) = node["display_url"].as_str().filter(|s| !s.is_empty()) {
                items.push(ExtractedItem {
                    url: img_url.to_string(),
                    filename: format!("instagram_{}_{}.jpg", shortcode, idx + 1),
                });
            }
        }
        if !items.is_empty() {
            return items;
        }
    }

    if let Some(v_url) = shortcode_media["video_url"].as_str().filter(|s| !s.is_empty()) {
        items.push(ExtractedItem {
            url: v_url.to_string(),
            filename: format!("instagram_{}.mp4", shortcode),
        });
        return items;
    }

    if let Some(img_url) = shortcode_media["display_url"].as_str().filter(|s| !s.is_empty()) {
        items.push(ExtractedItem {
            url: img_url.to_string(),
            filename: format!("instagram_{}.jpg", shortcode),
        });
    }

    items
}

/// Ported from `api/src/processing/services/instagram.js`:
/// Uses Stage 1 (`/p/{id}/embed/captioned/`) and Stage 2 (`PolarisPostActionLoadPostQueryQuery`, `doc_id: 8845758582119845`)
/// to extract Instagram Reels, single photos, and multi-item Carousels without requiring user cookies.
pub async fn fetch_instagram_items(
    client: &reqwest::Client,
    url: &str,
) -> Result<Vec<ExtractedItem>, String> {
    let shortcode = extract_instagram_shortcode(url)
        .ok_or_else(|| "Could not extract Instagram shortcode".to_string())?;

    let embed_url = format!("https://www.instagram.com/p/{}/embed/captioned/", shortcode);
    if let Ok(resp) = client
        .get(&embed_url)
        .header("User-Agent", CANDIDATE_USER_AGENTS[0])
        .header("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8")
        .header("Sec-Fetch-Dest", "document")
        .header("Sec-Fetch-Mode", "navigate")
        .send()
        .await
    {
        if let Ok(html) = resp.text().await {
            if let Some(idx) = html.find(r#""contextJSON":"#) {
                let after = &html[idx + r#""contextJSON":"#.len()..];
                if let Ok(mut deserializer) =
                    serde_json::Deserializer::from_str(after).into_iter::<String>().next().transpose()
                {
                    if let Some(ref ctx_str) = deserializer.take() {
                        if let Ok(ctx_json) = serde_json::from_str::<Value>(ctx_str) {
                            let media = &ctx_json["gql_data"]["shortcode_media"];
                            let extracted = parse_instagram_shortcode_media(media, &shortcode);
                            if !extracted.is_empty() {
                                return Ok(extracted);
                            }
                        }
                    }
                }
            }
        }
    }

    let lsd = "AVqbxe3J_YA";
    let variables = serde_json::json!({
        "shortcode": shortcode,
        "fetch_tagged_user_count": null,
        "hoisted_comment_id": null,
        "hoisted_reply_id": null
    })
    .to_string();

    let body = format!(
        "av=0&__d=www&__user=0&__a=1&__req=3&__hs=19888.HYP%3Ainstagram_web_pkg.2.1..0.0&dpr=1&__ccg=EXCELLENT&lsd={}&fb_api_caller_class=RelayModern&fb_api_req_friendly_name=PolarisPostActionLoadPostQueryQuery&variables={}&server_timestamps=true&doc_id=8845758582119845",
        lsd,
        variables.replace('"', "%22").replace('{', "%7B").replace('}', "%7D").replace(':', "%3A").replace(',', "%2C")
    );

    if let Ok(resp) = client
        .post("https://www.instagram.com/graphql/query")
        .header("User-Agent", CANDIDATE_USER_AGENTS[0])
        .header("Content-Type", "application/x-www-form-urlencoded")
        .header("X-IG-App-ID", "936619743392459")
        .header("X-FB-LSD", lsd)
        .header("X-FB-Friendly-Name", "PolarisPostActionLoadPostQueryQuery")
        .header("X-ASBD-ID", "129477")
        .header("Sec-Fetch-Site", "same-origin")
        .body(body)
        .send()
        .await
    {
        if let Ok(json) = resp.json::<Value>().await {
            let media = if !json["data"]["xdt_shortcode_media"].is_null() {
                &json["data"]["xdt_shortcode_media"]
            } else {
                &json["data"]["shortcode_media"]
            };
            let extracted = parse_instagram_shortcode_media(media, &shortcode);
            if !extracted.is_empty() {
                return Ok(extracted);
            }
        }
    }

    Err("No downloadable media found via Instagram fallback".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_instagram_shortcodes() {
        assert_eq!(
            extract_instagram_shortcode("https://www.instagram.com/reel/Dfp3ZqUOTH9/?igsh=abc"),
            Some("Dfp3ZqUOTH9".to_string())
        );
        assert_eq!(
            extract_instagram_shortcode("https://www.instagram.com/p/C9xYz123_abc/"),
            Some("C9xYz123_abc".to_string())
        );
    }
}
