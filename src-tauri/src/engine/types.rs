use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaDownloadRequest {
    pub job_id: String,
    pub url: String,
    pub platform: String, // "youtube" | "tiktok" | "instagram" | "twitter" | "facebook" | "reddit" | "soundcloud" | "snapchat" | "other"
    pub download_mode: String, // "auto" | "audio" | "mute"
    pub video_quality: String, // "max" | "2160" | "1440" | "1080" | "720" | "480" | "360"
    pub youtube_video_codec: Option<String>, // "h264" | "vp9" | "av1"
    pub youtube_video_container: Option<String>, // "auto" | "mp4" | "webm" | "mkv"
    pub audio_format: String,  // "best" | "mp3" | "ogg" | "wav" | "opus"
    pub audio_bitrate: String, // "320" | "256" | "128" | "96" | "64"
    pub filename_style: String, // "pretty" | "basic" | "classic" | "nerdy"
    pub subtitle_lang: Option<String>,
    pub allow_h265: Option<bool>,
    pub convert_gif: Option<bool>,
    pub disable_metadata: Option<bool>,
    pub clip_start: Option<String>, // e.g. "01:15" or "00:01:15"
    pub clip_end: Option<String>,   // e.g. "02:30" or "00:02:30"
    pub download_playlist: Option<bool>,
    pub browser_cookies: Option<String>, // "none" | "chrome" | "edge" | "firefox" | "brave"
    /// Language of the error messages produced by the backend: "ar" (default) | "en".
    pub ui_lang: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgressEvent {
    pub job_id: String,
    pub status: String, // "downloading" | "completed" | "cancelled" | "error"
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed_bps: u64,
    pub file_path: Option<String>,
    pub filename: String,
    pub error: Option<String>,
    /// Set while yt-dlp post-processes after the transfer reached 100%:
    /// "merging" (FFmpeg merge) | "processing" (extract audio, remux, subtitles, ...).
    pub stage: Option<String>,
}

impl DownloadProgressEvent {
    pub fn new(job_id: &str, status: &str, filename: &str) -> Self {
        Self {
            job_id: job_id.to_string(),
            status: status.to_string(),
            downloaded_bytes: 0,
            total_bytes: None,
            speed_bps: 0,
            file_path: None,
            filename: filename.to_string(),
            error: None,
            stage: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadFinishedResult {
    pub job_id: String,
    pub filename: String,
    /// Last file produced (for a playlist: the last item).
    pub file_path: String,
    /// Total size of all produced files.
    pub size_bytes: u64,
    pub timestamp: u64,
    /// Number of files produced (1 for a single video, N for a playlist).
    pub file_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ar,
    En,
}

impl Lang {
    pub fn from_code(code: Option<&str>) -> Lang {
        match code.map(|c| c.trim().to_lowercase()) {
            Some(c) if c.starts_with("en") => Lang::En,
            _ => Lang::Ar,
        }
    }

    pub fn pick(self, ar: &str, en: &str) -> String {
        match self {
            Lang::Ar => ar.to_string(),
            Lang::En => en.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lang_codes() {
        assert_eq!(Lang::from_code(Some("en")), Lang::En);
        assert_eq!(Lang::from_code(Some("EN-us")), Lang::En);
        assert_eq!(Lang::from_code(Some("ar")), Lang::Ar);
        assert_eq!(Lang::from_code(Some("fr")), Lang::Ar);
        assert_eq!(Lang::from_code(None), Lang::Ar);
    }
}
