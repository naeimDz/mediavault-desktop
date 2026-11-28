pub mod bluesky;
pub mod facebook;
pub mod instagram;
pub mod pinterest;
pub mod tiktok;
pub mod twitter;

use crate::engine::{unix_timestamp_now, DownloadFinishedResult, DownloadProgressEvent, Lang, MediaDownloadRequest};
use futures_util::StreamExt;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tokio_util::sync::CancellationToken;

pub const CANDIDATE_USER_AGENTS: &[&str] = &[
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Safari/605.1.15",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:130.0) Gecko/20100101 Firefox/130.0",
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36 OPR/108.0.0.0",
];

#[derive(Debug, Clone)]
pub struct ExtractedItem {
    pub url: String,
    pub filename: String,
}

/// Attempts to extract and download photo slideshows, carousels, or native Reels/Facebook videos in Rust
/// when `yt-dlp` cannot handle a post (or for TikTok `/photo/` fast path).
pub async fn try_download_native_fallback(
    app: &AppHandle,
    cancel_token: &CancellationToken,
    req: &MediaDownloadRequest,
    target_dir: &Path,
    lang: Lang,
) -> Result<DownloadFinishedResult, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(45))
        .build()
        .map_err(|e| e.to_string())?;

    let items = match req.platform.as_str() {
        "tiktok" => tiktok::fetch_tiktok_slideshow_items(&client, &req.url, &req.download_mode).await?,
        "twitter" => twitter::fetch_twitter_photo_items(&client, &req.url).await?,
        "instagram" => instagram::fetch_instagram_items(&client, &req.url).await?,
        "facebook" => facebook::fetch_facebook_items(&client, &req.url).await?,
        _ if req.url.contains("bsky.app/") => bluesky::fetch_bluesky_items(&client, &req.url).await?,
        _ if req.url.contains("pinterest.com/pin/") => {
            pinterest::fetch_pinterest_items(&client, &req.url).await?
        }
        _ => return Err("Native fallback not applicable for this URL".to_string()),
    };

    let mut total_bytes_all: u64 = 0;
    let mut file_count: u32 = 0;
    let mut last_path = String::new();
    let mut last_filename = String::new();

    for item in &items {
        if cancel_token.is_cancelled() {
            return Err(lang.pick("تم إلغاء التحميل", "Download cancelled"));
        }

        let dest_path = target_dir.join(&item.filename);
        let temp_path = dest_path.with_extension("part");

        let _ = app.emit(
            "download-progress",
            DownloadProgressEvent {
                job_id: req.job_id.clone(),
                status: "downloading".to_string(),
                downloaded_bytes: total_bytes_all,
                total_bytes: None,
                speed_bps: 0,
                file_path: None,
                filename: item.filename.clone(),
                error: None,
                stage: None,
            },
        );

        let mut req_builder = client
            .get(&item.url)
            .header("User-Agent", CANDIDATE_USER_AGENTS[0]);
        if req.platform == "tiktok" {
            req_builder = req_builder.header("Referer", "https://www.tiktok.com/");
        }

        let resp = req_builder.send().await.map_err(|e| e.to_string())?;
        if !resp.status().is_success() {
            continue;
        }

        let mut file = File::create(&temp_path).map_err(|e| e.to_string())?;
        let mut stream = resp.bytes_stream();
        let mut item_bytes: u64 = 0;

        while let Some(chunk) = stream.next().await {
            if cancel_token.is_cancelled() {
                drop(file);
                let _ = fs::remove_file(&temp_path);
                return Err(lang.pick("تم إلغاء التحميل", "Download cancelled"));
            }
            let bytes = chunk.map_err(|e| e.to_string())?;
            file.write_all(&bytes).map_err(|e| e.to_string())?;
            item_bytes += bytes.len() as u64;
        }
        let _ = file.flush();
        drop(file);

        if item_bytes > 0 && fs::rename(&temp_path, &dest_path).is_ok() {
            total_bytes_all += item_bytes;
            file_count += 1;
            last_path = dest_path.to_string_lossy().to_string();
            last_filename = item.filename.clone();
        } else {
            let _ = fs::remove_file(&temp_path);
        }
    }

    if file_count == 0 {
        return Err("Failed to download extracted media items".to_string());
    }

    let _ = app.emit(
        "download-progress",
        DownloadProgressEvent {
            job_id: req.job_id.clone(),
            status: "completed".to_string(),
            downloaded_bytes: total_bytes_all,
            total_bytes: Some(total_bytes_all),
            speed_bps: 0,
            file_path: Some(last_path.clone()),
            filename: last_filename.clone(),
            error: None,
            stage: None,
        },
    );

    Ok(DownloadFinishedResult {
        job_id: req.job_id.clone(),
        filename: last_filename,
        file_path: last_path,
        size_bytes: total_bytes_all,
        timestamp: unix_timestamp_now(),
        file_count,
    })
}
