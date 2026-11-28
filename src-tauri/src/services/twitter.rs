use super::{ExtractedItem, CANDIDATE_USER_AGENTS};
use serde_json::Value;
use std::path::Path;

/// Extracts numeric tweet status ID from a Twitter / X URL.
pub fn extract_twitter_status_id(url: &str) -> Option<String> {
    for marker in ["/status/", "/statuses/"] {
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

/// Cobalt's Twitter Syndication token generator:
/// `((Number(id) / 1e15) * Math.PI).toString(36).replace(/(0+|\.)/g, '')`
pub fn compute_twitter_syndication_token(tweet_id: &str) -> String {
    let num: f64 = tweet_id.parse::<f64>().unwrap_or(1.0);
    let val = (num / 1e15_f64) * std::f64::consts::PI;
    let int_part = val.trunc() as u64;
    let mut frac = val.fract();

    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut base36 = String::new();
    let mut n = int_part;
    if n > 0 {
        let mut buf = Vec::new();
        while n > 0 {
            buf.push(DIGITS[(n % 36) as usize] as char);
            n /= 36;
        }
        for c in buf.into_iter().rev() {
            if c != '0' {
                base36.push(c);
            }
        }
    }

    for _ in 0..10 {
        frac *= 36.0;
        let d = frac.trunc() as usize;
        if d > 0 && d < 36 {
            base36.push(DIGITS[d] as char);
        }
        frac = frac.fract();
    }

    if base36.is_empty() {
        "a".to_string()
    } else {
        base36
    }
}

/// Ported from `cobalt/api/src/processing/services/twitter.js`:
/// Extracts 4K (`name=4096x4096`) photos from a Twitter/X post via Twitter Syndication CDN (with FxTwitter API fallback).
pub async fn fetch_twitter_photo_items(
    client: &reqwest::Client,
    url: &str,
) -> Result<Vec<ExtractedItem>, String> {
    let tweet_id = extract_twitter_status_id(url)
        .ok_or_else(|| "Could not extract tweet ID".to_string())?;
    let token = compute_twitter_syndication_token(&tweet_id);

    let syndication_url = format!(
        "https://cdn.syndication.twimg.com/tweet-result?id={}&token={}",
        tweet_id, token
    );

    let mut items: Vec<ExtractedItem> = Vec::new();

    if let Ok(resp) = client
        .get(&syndication_url)
        .header("User-Agent", CANDIDATE_USER_AGENTS[0])
        .send()
        .await
    {
        if let Ok(json) = resp.json::<Value>().await {
            if let Some(media_arr) = json["mediaDetails"].as_array() {
                for (idx, m) in media_arr.iter().enumerate() {
                    if m["type"].as_str() == Some("photo") {
                        if let Some(raw_url) = m["media_url_https"].as_str() {
                            let ext = Path::new(raw_url)
                                .extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("jpg");
                            items.push(ExtractedItem {
                                url: format!("{}?name=4096x4096", raw_url),
                                filename: format!("twitter_{}_{}.{}", tweet_id, idx + 1, ext),
                            });
                        }
                    }
                }
            }
            if items.is_empty() {
                if let Some(photos_arr) = json["photos"].as_array() {
                    for (idx, p) in photos_arr.iter().enumerate() {
                        if let Some(raw_url) = p["url"].as_str() {
                            let ext = Path::new(raw_url)
                                .extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or("jpg");
                            items.push(ExtractedItem {
                                url: format!("{}?name=4096x4096", raw_url),
                                filename: format!("twitter_{}_{}.{}", tweet_id, idx + 1, ext),
                            });
                        }
                    }
                }
            }
        }
    }

    if items.is_empty() {
        let fx_url = format!("https://api.fxtwitter.com/status/{}", tweet_id);
        if let Ok(resp) = client
            .get(&fx_url)
            .header("User-Agent", "MediaVaultDesktop/1.0")
            .send()
            .await
        {
            if let Ok(json) = resp.json::<Value>().await {
                if let Some(photos) = json["tweet"]["media"]["photos"].as_array() {
                    for (idx, p) in photos.iter().enumerate() {
                        if let Some(raw_url) = p["url"].as_str() {
                            let high_res = if raw_url.contains('?') {
                                raw_url.to_string()
                            } else {
                                format!("{}?name=4096x4096", raw_url)
                            };
                            items.push(ExtractedItem {
                                url: high_res,
                                filename: format!("twitter_{}_{}.jpg", tweet_id, idx + 1),
                            });
                        }
                    }
                }
            }
        }
    }

    if items.is_empty() {
        return Err("No photos found in Tweet".to_string());
    }

    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_twitter_ids() {
        assert_eq!(
            extract_twitter_status_id("https://x.com/user/status/2126362915150188726?s=20"),
            Some("2126362915150188726".to_string())
        );
        assert_eq!(
            extract_twitter_status_id("https://twitter.com/i/statuses/183920192837465"),
            Some("183920192837465".to_string())
        );
    }

    #[test]
    fn generates_syndication_token() {
        let tok = compute_twitter_syndication_token("2126362915150188726");
        assert!(!tok.is_empty());
        assert!(tok.chars().all(|c| c.is_ascii_alphanumeric() && c != '0'));
    }
}
