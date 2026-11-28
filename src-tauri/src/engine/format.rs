use super::types::MediaDownloadRequest;

pub fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

/// Subtitle language codes like `en`, `ar`, `zh-Hans`, `pt_BR`. Anything else is rejected.
pub fn sanitize_lang_token(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() || t.len() > 16 || t.eq_ignore_ascii_case("none") {
        return None;
    }
    if t.chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        Some(t.to_string())
    } else {
        None
    }
}

pub fn sanitize_timestamp_token(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.eq_ignore_ascii_case("inf") || trimmed.eq_ignore_ascii_case("end") {
        return Some("inf".to_string());
    }
    if trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || c == ':' || c == '.')
        && trimmed.chars().any(|c| c.is_ascii_digit())
    {
        Some(trimmed.to_string())
    } else {
        None
    }
}

/// Builds a yt-dlp `--download-sections` expression like `*01:15-02:30` if clip range is specified.
pub fn build_clip_section(start: Option<&str>, end: Option<&str>) -> Option<(String, String)> {
    let s_opt = start.and_then(sanitize_timestamp_token);
    let e_opt = end.and_then(sanitize_timestamp_token);

    if s_opt.is_none() && e_opt.is_none() {
        return None;
    }

    let s = s_opt.unwrap_or_else(|| "0".to_string());
    let e = e_opt.unwrap_or_else(|| "inf".to_string());

    let tag = format!(
        "clip_{}_{}",
        s.replace(':', "-").replace('.', "-"),
        e.replace(':', "-").replace('.', "-")
    );

    Some((format!("*{}-{}", s, e), tag))
}

pub fn build_format_selector_and_sort(req: &MediaDownloadRequest) -> (String, Option<String>) {
    if req.download_mode == "audio" {
        return ("bestaudio/best".to_string(), None);
    }

    if req.platform == "youtube" {
        let height_filter = match req.video_quality.as_str() {
            "max" => String::new(),
            q if is_digits(q) => format!("[height<={}]", q),
            _ => "[height<=1080]".to_string(),
        };

        let codec_filter = match req.youtube_video_codec.as_deref().unwrap_or("h264") {
            "h264" => "[vcodec^=avc1]",
            "vp9" => "[vcodec^=vp9]",
            "av1" => "[vcodec^=av01]",
            _ => "",
        };

        let container = req.youtube_video_container.as_deref().unwrap_or("mp4");

        if req.download_mode == "mute" {
            let fmt = if codec_filter.is_empty() {
                format!("bv*{h}/bv*/b{h}/best", h = height_filter)
            } else {
                format!(
                    "bv*{h}{c}/bv*{h}/bv*/b{h}/best",
                    h = height_filter,
                    c = codec_filter
                )
            };
            return (fmt, None);
        }

        let prefer_m4a = container == "mp4" || codec_filter == "[vcodec^=avc1]";
        let fmt = if prefer_m4a {
            format!(
                "bv*{h}{c}+ba[ext=m4a]/bv*{h}{c}+ba/bv*{h}+ba[ext=m4a]/bv*{h}+ba/b{h}/best",
                h = height_filter,
                c = codec_filter
            )
        } else {
            format!(
                "bv*{h}{c}+ba/bv*{h}+ba/b{h}/best",
                h = height_filter,
                c = codec_filter
            )
        };
        return (fmt, None);
    }

    let mut sort_keys: Vec<String> = Vec::new();
    if req.video_quality != "max" && is_digits(&req.video_quality) {
        sort_keys.push(format!("res:{}", req.video_quality));
    }

    if req.platform == "tiktok" && req.allow_h265 == Some(false) {
        sort_keys.push("codec:h264".to_string());
    }

    let sort_opt = if sort_keys.is_empty() {
        None
    } else {
        Some(sort_keys.join(","))
    };

    let fmt = if req.download_mode == "mute" {
        "bv*/b/best".to_string()
    } else {
        "bv*+ba/b/best".to_string()
    };

    (fmt, sort_opt)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req() -> MediaDownloadRequest {
        MediaDownloadRequest {
            job_id: "job-1".to_string(),
            url: "https://example.com/v".to_string(),
            platform: "youtube".to_string(),
            download_mode: "auto".to_string(),
            video_quality: "1080".to_string(),
            youtube_video_codec: Some("h264".to_string()),
            youtube_video_container: Some("mp4".to_string()),
            audio_format: "mp3".to_string(),
            audio_bitrate: "320".to_string(),
            filename_style: "pretty".to_string(),
            subtitle_lang: None,
            allow_h265: None,
            convert_gif: None,
            disable_metadata: None,
            clip_start: None,
            clip_end: None,
            download_playlist: None,
            browser_cookies: None,
            ui_lang: None,
        }
    }

    #[test]
    fn timestamp_tokens() {
        assert_eq!(sanitize_timestamp_token(" 01:15 "), Some("01:15".into()));
        assert_eq!(sanitize_timestamp_token("1.5"), Some("1.5".into()));
        assert_eq!(sanitize_timestamp_token("END"), Some("inf".into()));
        assert_eq!(sanitize_timestamp_token(""), None);
        assert_eq!(sanitize_timestamp_token("::"), None);
        assert_eq!(sanitize_timestamp_token("1;rm -rf"), None);
    }

    #[test]
    fn clip_section() {
        assert_eq!(
            build_clip_section(Some("01:15"), Some("02:30")),
            Some(("*01:15-02:30".to_string(), "clip_01-15_02-30".to_string()))
        );
        assert_eq!(
            build_clip_section(None, Some("end")),
            Some(("*0-inf".to_string(), "clip_0_inf".to_string()))
        );
        assert_eq!(build_clip_section(None, None), None);
        assert_eq!(build_clip_section(Some("abc"), Some("x y")), None);
    }

    #[test]
    fn subtitle_lang_tokens() {
        assert_eq!(sanitize_lang_token("en"), Some("en".into()));
        assert_eq!(sanitize_lang_token("zh-Hans"), Some("zh-Hans".into()));
        assert_eq!(sanitize_lang_token("none"), None);
        assert_eq!(sanitize_lang_token(""), None);
        assert_eq!(sanitize_lang_token("en,--exec"), None);
        assert_eq!(sanitize_lang_token("en.*"), None);
    }

    #[test]
    fn youtube_format_selector() {
        let (fmt, sort) = build_format_selector_and_sort(&req());
        assert!(fmt.contains("[height<=1080]"));
        assert!(fmt.contains("[vcodec^=avc1]"));
        assert!(fmt.contains("ba[ext=m4a]"));
        assert!(sort.is_none());

        let mut r = req();
        r.video_quality = "max".into();
        r.youtube_video_codec = Some("av1".into());
        r.youtube_video_container = Some("webm".into());
        let (fmt, _) = build_format_selector_and_sort(&r);
        assert!(fmt.contains("[vcodec^=av01]"));
        assert!(!fmt.contains("height<="));

        let mut r = req();
        r.video_quality = String::new();
        let (fmt, _) = build_format_selector_and_sort(&r);
        assert!(!fmt.contains("[height<=]"));
        assert!(fmt.contains("[height<=1080]"));

        let mut r = req();
        r.download_mode = "mute".into();
        let (fmt, _) = build_format_selector_and_sort(&r);
        assert!(!fmt.contains("+ba"));

        let mut r = req();
        r.download_mode = "audio".into();
        assert_eq!(
            build_format_selector_and_sort(&r),
            ("bestaudio/best".to_string(), None)
        );
    }

    #[test]
    fn non_youtube_sort() {
        let mut r = req();
        r.platform = "tiktok".into();
        r.video_quality = "720".into();
        r.allow_h265 = Some(false);
        let (fmt, sort) = build_format_selector_and_sort(&r);
        assert_eq!(fmt, "bv*+ba/b/best");
        assert_eq!(sort.as_deref(), Some("res:720,codec:h264"));

        r.video_quality = "max".into();
        r.allow_h265 = None;
        let (_, sort) = build_format_selector_and_sort(&r);
        assert!(sort.is_none());
    }
}
