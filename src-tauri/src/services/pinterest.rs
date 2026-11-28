use super::{ExtractedItem, CANDIDATE_USER_AGENTS};

/// Extracts numeric pin ID from a Pinterest URL (`pinterest.com/pin/<id>` or `pinterest.com/pin/<slug>--<id>`).
pub fn extract_pinterest_id(url: &str) -> Option<String> {
    let idx = url.find("/pin/")?;
    let after = &url[idx + "/pin/".len()..];
    let seg = after.split('/').next().unwrap_or("");
    let id_candidate = if let Some((_, tail)) = seg.rsplit_once("--") {
        tail
    } else {
        seg
    };
    let digits: String = id_candidate
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.len() >= 6 {
        Some(digits)
    } else {
        None
    }
}

/// Ported from `api/src/processing/services/pinterest.js`:
/// Extracts original image/GIF from Pinterest pin HTML (`i.pinimg.com`).
pub async fn fetch_pinterest_items(
    client: &reqwest::Client,
    url: &str,
) -> Result<Vec<ExtractedItem>, String> {
    let pin_id = extract_pinterest_id(url).ok_or_else(|| "Not a Pinterest pin URL".to_string())?;
    let pin_url = format!("https://www.pinterest.com/pin/{}/", pin_id);

    let html = client
        .get(&pin_url)
        .header("User-Agent", CANDIDATE_USER_AGENTS[0])
        .send()
        .await
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;

    if html.contains(r#""__typename":"PinNotFound""#) {
        return Err("Pinterest Pin not found".to_string());
    }

    for prefix in [
        "https://i.pinimg.com/originals/",
        "https://i.pinimg.com/736x/",
        "https://i.pinimg.com/",
    ] {
        if let Some(idx) = html.find(prefix) {
            let slice = &html[idx..];
            let candidate: String = slice
                .chars()
                .take_while(|c| !matches!(c, '"' | '\'' | '<' | '>' | ' '))
                .collect();
            if candidate.ends_with(".jpg") || candidate.ends_with(".gif") || candidate.ends_with(".png") {
                let ext = if candidate.ends_with(".gif") {
                    "gif"
                } else if candidate.ends_with(".png") {
                    "png"
                } else {
                    "jpg"
                };
                return Ok(vec![ExtractedItem {
                    url: candidate,
                    filename: format!("pinterest_{}.{}", pin_id, ext),
                }]);
            }
        }
    }

    Err("No image found in Pinterest Pin".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_pinterest_ids() {
        assert_eq!(
            extract_pinterest_id("https://www.pinterest.com/pin/cool-design--123456789012345/"),
            Some("123456789012345".to_string())
        );
    }
}
