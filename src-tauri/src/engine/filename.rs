/// Returns a RELATIVE yt-dlp output template. The base folder is passed separately with
/// `--paths home:` (an absolute `-o` would make yt-dlp ignore `--paths temp:`).
pub fn build_output_template(
    platform: &str,
    style: &str,
    download_mode: &str,
    clip_tag: Option<&str>,
    playlist: bool,
) -> String {
    let platform: String = platform
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let suffix = clip_tag.map(|t| format!(" [{}]", t)).unwrap_or_default();

    let prefix = if playlist {
        "%(playlist_title|Playlist).80B/%(playlist_index&{} - |)s"
    } else {
        ""
    };

    let pattern = if download_mode == "audio" {
        match style {
            "classic" => format!("{}_%(id)s{}.%(ext)s", platform, suffix),
            "basic" => format!("%(title).130B{}.%(ext)s", suffix),
            "nerdy" => format!("%(title).115B [%(id)s] (audio){}.%(ext)s", suffix),
            _ => format!("%(title).130B - %(uploader).45B{}.%(ext)s", suffix),
        }
    } else {
        match style {
            "classic" => format!("{}_%(id)s{}.%(ext)s", platform, suffix),
            "basic" => format!("%(title).130B (%(height)sp){}.%(ext)s", suffix),
            "nerdy" => format!(
                "%(title).115B [%(id)s] (%(height)sp, %(vcodec)s){}.%(ext)s",
                suffix
            ),
            _ => format!(
                "%(title).130B - %(uploader).45B (%(height)sp){}.%(ext)s",
                suffix
            ),
        }
    };

    format!("{}{}", prefix, pattern)
}

/// Ported from `api/src/processing/create-filename.js`:
/// Replaces Windows-disallowed characters (`< > : " / \ | ? *`) with fullwidth Unicode equivalents
/// so filenames look natural instead of being mangled with underscores.
pub fn sanitize_unicode_filename(input: &str) -> String {
    input
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| match c {
            '<' => '＜',
            '>' => '＞',
            ':' => '：',
            '"' => '＂',
            '/' => '／',
            '\\' => '＼',
            '|' => '｜',
            '?' => '？',
            '*' => '＊',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_template_is_relative_and_safe() {
        let t = build_output_template("youtube", "pretty", "auto", None, false);
        assert!(!t.starts_with('/') && !t.contains(':'));
        assert!(t.contains("%(title).130B"));

        let t = build_output_template("you%tube/..", "classic", "auto", Some("clip_0_inf"), false);
        assert_eq!(t, "youtube_%(id)s [clip_0_inf].%(ext)s");

        let t = build_output_template("youtube", "pretty", "auto", None, true);
        assert!(t.starts_with("%(playlist_title|Playlist).80B/%(playlist_index&{} - |)s"));
        let t = build_output_template("youtube", "pretty", "auto", None, false);
        assert!(!t.contains("playlist_title"));
    }

    #[test]
    fn unicode_sanitization_preserves_readability() {
        assert_eq!(
            sanitize_unicode_filename("Video: Part 1? | Test*"),
            "Video： Part 1？ ｜ Test＊"
        );
    }
}
