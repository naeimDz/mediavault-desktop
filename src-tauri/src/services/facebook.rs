use super::{ExtractedItem, CANDIDATE_USER_AGENTS};

/// Extracts a Facebook reel/video/share identifier for filename naming.
pub fn extract_facebook_id(url: &str) -> String {
    for marker in ["/reel/", "/videos/", "/share/r/", "/share/v/", "/share/p/"] {
        if let Some(idx) = url.find(marker) {
            let after = &url[idx + marker.len()..];
            let id: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            if !id.is_empty() {
                return id;
            }
        }
    }
    if let Some(idx) = url.find("fb.watch/") {
        let after = &url[idx + "fb.watch/".len()..];
        let id: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        if !id.is_empty() {
            return id;
        }
    }
    "video".to_string()
}

/// Extracts `"browser_native_hd_url"` or `"browser_native_sd_url"` from Facebook HTML,
/// decoding JSON string escapes (ported from `cobalt/api/src/processing/services/facebook.js`).
pub fn extract_facebook_native_urls(html: &str) -> Vec<String> {
    let mut urls = Vec::new();
    for key in [r#""browser_native_hd_url":"#, r#""browser_native_sd_url":"#] {
        if let Some(idx) = html.find(key) {
            let after = &html[idx + key.len()..];
            if let Ok(Some(decoded)) = serde_json::Deserializer::from_str(after)
                .into_iter::<String>()
                .next()
                .transpose()
            {
                if decoded.starts_with("http://") || decoded.starts_with("https://") {
                    urls.push(decoded);
                }
            }
        }
    }
    urls
}

/// Ported from `cobalt/api/src/processing/services/facebook.js`:
/// Resolves `fb.watch` shortlinks and scrapes `browser_native_hd_url` / `browser_native_sd_url` from Facebook HTML.
pub async fn fetch_facebook_items(
    client: &reqwest::Client,
    url: &str,
) -> Result<Vec<ExtractedItem>, String> {
    let target_url = if url.contains("fb.watch/") {
        // Follow redirect to canonical Facebook URL
        match client
            .get(url)
            .header("User-Agent", CANDIDATE_USER_AGENTS[0])
            .header("Sec-Fetch-Mode", "navigate")
            .header("Sec-Fetch-Site", "none")
            .send()
            .await
        {
            Ok(resp) => resp.url().as_str().to_string(),
            Err(_) => url.to_string(),
        }
    } else {
        url.to_string()
    };

    let html = client
        .get(&target_url)
        .header("User-Agent", CANDIDATE_USER_AGENTS[0])
        .header(
            "Accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8",
        )
        .header("Accept-Language", "en-US,en;q=0.5")
        .header("Sec-Fetch-Mode", "navigate")
        .header("Sec-Fetch-Site", "none")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;

    let urls = extract_facebook_native_urls(&html);
    let chosen = urls
        .into_iter()
        .next()
        .ok_or_else(|| "No browser_native_hd_url/sd_url found in Facebook HTML".to_string())?;

    let id = extract_facebook_id(&target_url);
    Ok(vec![ExtractedItem {
        url: chosen,
        filename: format!("facebook_{}.mp4", id),
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_facebook_ids() {
        assert_eq!(
            extract_facebook_id("https://www.facebook.com/reel/123456789012345/?s=fb"),
            "123456789012345"
        );
        assert_eq!(
            extract_facebook_id("https://www.facebook.com/share/r/AbCdEf123/"),
            "AbCdEf123"
        );
        assert_eq!(extract_facebook_id("https://fb.watch/abc123XYZ/"), "abc123XYZ");
    }

    #[test]
    fn parses_native_urls_from_html() {
        let sample = r#"{"browser_native_hd_url":"https:\/\/video.xx.fbcdn.net\/v\/t42.1790-2\/hd.mp4?efg=123","browser_native_sd_url":"https:\/\/video.xx.fbcdn.net\/sd.mp4"}"#;
        let urls = extract_facebook_native_urls(sample);
        assert_eq!(urls.len(), 2);
        assert_eq!(
            urls[0],
            "https://video.xx.fbcdn.net/v/t42.1790-2/hd.mp4?efg=123"
        );
        assert_eq!(urls[1], "https://video.xx.fbcdn.net/sd.mp4");
    }
}
