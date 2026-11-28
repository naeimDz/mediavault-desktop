pub fn platform_subfolder(platform: &str) -> &'static str {
    match platform {
        "tiktok" => "TikTok",
        "youtube" => "YouTube",
        "twitter" => "Twitter",
        "instagram" => "Instagram",
        "facebook" => "Facebook",
        "reddit" => "Reddit",
        "soundcloud" => "SoundCloud",
        "snapchat" => "Snapchat",
        _ => "Other",
    }
}

/// Accepts only plain http/https URLs without whitespace or control characters,
/// normalizes Cobalt-style proxy domains (`fxtwitter`, `vxtwitter`, `ddinstagram`, `vxtiktok`, etc.),
/// and strips tracking query parameters (`si`, `igsh`, `utm_*`, `sender_device`, etc.).
pub fn validate_url(raw: &str) -> Option<String> {
    let u = raw.trim();
    if u.is_empty() || u.len() > 2048 {
        return None;
    }
    if u.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let lower = u.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))?;
    if rest.is_empty() {
        return None;
    }
    Some(normalize_and_clean_url(u))
}

/// Ported from `cobalt/api/src/processing/url.js`:
/// Rewrites social embed/proxy domains to canonical hosts and strips tracking query parameters.
pub fn normalize_and_clean_url(valid_url: &str) -> String {
    let (scheme, after_scheme) = if let Some(r) = valid_url.strip_prefix("https://") {
        ("https://", r)
    } else if let Some(r) = valid_url.strip_prefix("http://") {
        ("http://", r)
    } else if let Some(r) = valid_url.strip_prefix("HTTPS://") {
        ("https://", r)
    } else if let Some(r) = valid_url.strip_prefix("HTTP://") {
        ("http://", r)
    } else {
        return valid_url.to_string();
    };

    let without_hash = after_scheme.split('#').next().unwrap_or(after_scheme);
    let (host_and_path, query_opt) = match without_hash.split_once('?') {
        Some((hp, q)) => (hp, Some(q)),
        None => (without_hash, None),
    };

    let (raw_host, path) = match host_and_path.split_once('/') {
        Some((h, p)) => (h, format!("/{}", p)),
        None => (host_and_path, String::new()),
    };

    let host_lower = raw_host.to_ascii_lowercase();
    let stripped_www = host_lower.strip_prefix("www.").unwrap_or(&host_lower);

    let (norm_host, norm_path) = match stripped_www {
        "vxtwitter.com" | "fxtwitter.com" | "fixvx.com" | "fixupx.com" | "twittpr.com" => {
            ("x.com".to_string(), path)
        }
        "ddinstagram.com" | "d.ddinstagram.com" | "g.ddinstagram.com" | "kkinstagram.com"
        | "instagr.am" => ("www.instagram.com".to_string(), path),
        "vxtiktok.com" | "tnktok.com" | "tfxktok.com" => ("www.tiktok.com".to_string(), path),
        "rxddit.com" | "vxreddit.com" => ("www.reddit.com".to_string(), path),
        "youtube-nocookie.com" => ("www.youtube.com".to_string(), path),
        "clips.twitch.tv" if path.len() > 1 => {
            let slug = path.trim_start_matches('/');
            ("www.twitch.tv".to_string(), format!("/_/clip/{}", slug))
        }
        "dai.ly" if path.len() > 1 => {
            let id = path.trim_start_matches('/');
            ("www.dailymotion.com".to_string(), format!("/video/{}", id))
        }
        "youtu.be" if path.len() > 1 => {
            let first_seg = path.trim_start_matches('/').split('/').next().unwrap_or("");
            ("youtu.be".to_string(), format!("/{}", first_seg))
        }
        "loom.com" if path.starts_with("/share/") => {
            let seg = path.trim_start_matches("/share/").trim_end_matches('/');
            if seg.len() > 32 {
                let tail = &seg[seg.len() - 32..];
                if tail.chars().all(|c| c.is_ascii_hexdigit()) {
                    (raw_host.to_string(), format!("/share/{}", tail))
                } else {
                    (raw_host.to_string(), path)
                }
            } else {
                (raw_host.to_string(), path)
            }
        }
        "vkvideo.ru" | "vk.ru" | "m.vk.com" | "vk.com" => {
            if let Some(q) = query_opt {
                for pair in q.split('&') {
                    if let Some(z_val) = pair.strip_prefix("z=") {
                        if z_val.starts_with("video") || z_val.starts_with("clip") {
                            let clean_z = z_val.split('%').next().unwrap_or(z_val);
                            return format!("{}vk.com/{}", scheme, clean_z);
                        }
                    }
                }
            }
            ("vk.com".to_string(), path)
        }
        _ => (raw_host.to_string(), path),
    };

    const TRACKING_PARAMS: &[&str] = &[
        "si",
        "igsh",
        "igshid",
        "utm_source",
        "utm_medium",
        "utm_campaign",
        "utm_term",
        "utm_content",
        "fbclid",
        "gclid",
        "is_from_webapp",
        "sender_device",
        "web_id",
        "_r",
        "_t",
        "checksum",
        "sec_uid",
        "share_app_id",
        "share_link_id",
        "share_item_id",
        "tt_from",
        "u_code",
        "feature",
        "pp",
        "ref_src",
        "ref_url",
    ];

    let cleaned_query = query_opt
        .map(|q| {
            q.split('&')
                .filter(|pair| {
                    let key = pair.split('=').next().unwrap_or("").to_ascii_lowercase();
                    !key.is_empty() && !TRACKING_PARAMS.contains(&key.as_str())
                })
                .collect::<Vec<&str>>()
                .join("&")
        })
        .unwrap_or_default();

    if cleaned_query.is_empty() {
        format!("{}{}{}", scheme, norm_host, norm_path)
    } else {
        format!("{}{}{}?{}", scheme, norm_host, norm_path, cleaned_query)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_validation() {
        assert_eq!(
            validate_url("  https://youtu.be/abc  "),
            Some("https://youtu.be/abc".to_string())
        );
        assert_eq!(
            validate_url("https://fxtwitter.com/user/status/12345?utm_source=share&s=20"),
            Some("https://x.com/user/status/12345?s=20".to_string())
        );
        assert_eq!(
            validate_url("https://ddinstagram.com/reel/ABC/?igsh=xyz123"),
            Some("https://www.instagram.com/reel/ABC/".to_string())
        );
        assert_eq!(
            validate_url("https://www.youtube.com/watch?v=_7Qx019FaRA&si=tracking123&t=60s"),
            Some("https://www.youtube.com/watch?v=_7Qx019FaRA&t=60s".to_string())
        );
        assert_eq!(
            validate_url("https://youtu.be/_7Qx019FaRA//extra_garbage?si=123"),
            Some("https://youtu.be/_7Qx019FaRA".to_string())
        );
        assert_eq!(
            validate_url("https://www.loom.com/share/My-Recording-Title-1234567890abcdef1234567890abcdef"),
            Some("https://www.loom.com/share/1234567890abcdef1234567890abcdef".to_string())
        );
        assert_eq!(
            validate_url("https://vkvideo.ru/video?z=video-12345_67890%2Falbum"),
            Some("https://vk.com/video-12345_67890".to_string())
        );
        assert!(validate_url("HTTP://example.com/a").is_some());
        assert!(validate_url("--batch-file=/etc/passwd").is_none());
        assert!(validate_url("-o /tmp/x https://a.b").is_none());
        assert!(validate_url("file:///etc/passwd").is_none());
        assert!(validate_url("https://a.b/x y").is_none());
        assert!(validate_url("https://a.b/\nx").is_none());
        assert!(validate_url("https://").is_none());
        assert!(validate_url("").is_none());
        assert!(validate_url(&format!("https://a.b/{}", "x".repeat(3000))).is_none());
    }
}
