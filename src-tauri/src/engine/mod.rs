pub mod cancel;
pub mod errors;
pub mod ffmpeg;
pub mod filename;
pub mod format;
pub mod progress;
pub mod types;
pub mod url;

pub use cancel::DownloadCancelRegistry;
pub use types::{DownloadFinishedResult, DownloadProgressEvent, Lang, MediaDownloadRequest};
pub use url::normalize_and_clean_url;

use cancel::{kill_process_tree, safe_job_dir_name, RegistryGuard, TempDirGuard, CREATE_NO_WINDOW};
use errors::translate_download_error;
use ffmpeg::{convert_video_to_gif, strip_audio_if_needed};
use filename::build_output_template;
use format::{build_clip_section, build_format_selector_and_sort, is_digits, sanitize_lang_token};
use progress::{parse_optional_u64, parse_post_stage, parse_progress_fields};
use url::{platform_subfolder, validate_url};

use crate::services::try_download_native_fallback;
use crate::toolchain::{
    ensure_ytdlp_binary, find_ffmpeg_binary, find_js_runtime, managed_bin_dir,
};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

pub fn unix_timestamp_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub async fn download_media_via_ytdlp(
    app: &AppHandle,
    cancel_registry: &DownloadCancelRegistry,
    req: MediaDownloadRequest,
    base_download_dir: &str,
    organize_by_platform: bool,
) -> Result<DownloadFinishedResult, String> {
    let lang = Lang::from_code(req.ui_lang.as_deref());
    let cancel_token = cancel_registry.register(&req.job_id);
    let _registry_guard = RegistryGuard {
        registry: cancel_registry,
        job_id: req.job_id.clone(),
    };

    let emit = |event: DownloadProgressEvent| {
        let _ = app.emit("download-progress", event);
    };
    let emit_error = |msg: &str, filename: &str| {
        emit(DownloadProgressEvent {
            error: Some(msg.to_string()),
            ..DownloadProgressEvent::new(&req.job_id, "error", filename)
        });
    };
    let emit_cancelled = |filename: &str, downloaded: u64, total: Option<u64>| {
        emit(DownloadProgressEvent {
            downloaded_bytes: downloaded,
            total_bytes: total,
            error: Some(lang.pick(
                "تم إلغاء التحميل بواسطة المستخدم",
                "Download cancelled by the user",
            )),
            ..DownloadProgressEvent::new(&req.job_id, "cancelled", filename)
        });
    };
    let cancelled_msg = lang.pick("تم إلغاء التحميل", "Download cancelled");

    let url = match validate_url(&req.url) {
        Some(u) => u,
        None => {
            let msg = lang.pick(
                "الرابط غير صالح. يجب أن يبدأ بـ http:// أو https:// ولا يحتوي على مسافات.",
                "Invalid link. It must start with http:// or https:// and contain no spaces.",
            );
            emit_error(&msg, &req.url);
            return Err(msg);
        }
    };

    let ytdlp_bin = tokio::select! {
        biased;
        _ = cancel_token.cancelled() => {
            emit_cancelled(&url, 0, None);
            return Err(cancelled_msg);
        }
        res = ensure_ytdlp_binary() => match res {
            Ok(b) => b,
            Err(e) => {
                emit_error(&e, &url);
                return Err(e);
            }
        },
    };

    let ffmpeg_bin = find_ffmpeg_binary();
    let js_rt = find_js_runtime();

    let base_dir = PathBuf::from(base_download_dir);
    let mut target_dir = base_dir.clone();
    if organize_by_platform {
        target_dir = target_dir.join(platform_subfolder(&req.platform));
    }
    let tmp_job_dir = base_dir
        .join(".mediavault_tmp")
        .join(safe_job_dir_name(&req.job_id));

    for dir in [&target_dir, &tmp_job_dir] {
        if let Err(e) = fs::create_dir_all(dir) {
            let msg = format!(
                "{}{}",
                lang.pick("تعذر إنشاء مجلد التحميل: ", "Couldn't create the download folder: "),
                e
            );
            emit_error(&msg, &url);
            return Err(msg);
        }
    }
    let _tmp_guard = TempDirGuard {
        job_dir: tmp_job_dir.clone(),
    };

    // Fast path for explicit TikTok photo slideshow URLs (`/photo/<id>`): extract natively in Rust
    if req.platform == "tiktok" && url.contains("/photo/") {
        if let Ok(photo_res) =
            try_download_native_fallback(app, &cancel_token, &req, &target_dir, lang).await
        {
            return Ok(photo_res);
        }
    }

    let is_playlist = req.download_playlist == Some(true);
    let clip_info = build_clip_section(req.clip_start.as_deref(), req.clip_end.as_deref());
    let output_template = build_output_template(
        &req.platform,
        &req.filename_style,
        &req.download_mode,
        clip_info.as_ref().map(|(_, tag)| tag.as_str()),
        is_playlist,
    );
    let (format_selector, format_sort) = build_format_selector_and_sort(&req);

    let mut base_args: Vec<String> = vec![
        "--force-overwrites".to_string(),
        "--windows-filenames".to_string(),
        "--no-mtime".to_string(),
        "--encoding".to_string(),
        "utf-8".to_string(),
        "--no-quiet".to_string(),
        "--progress".to_string(),
        "--newline".to_string(),
        "--concurrent-fragments".to_string(),
        "4".to_string(),
        "-f".to_string(),
        format_selector,
        "--print".to_string(),
        "before_dl:MV_META|%(height)s|%(ext)s|%(acodec)s|%(title)s".to_string(),
        "--progress-template".to_string(),
        "download:MV_PROG|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s|%(progress.speed)s".to_string(),
        "--progress-template".to_string(),
        "postprocess:MV_POST|%(progress.postprocessor)s|%(progress.status)s".to_string(),
        "--print".to_string(),
        "after_move:MV_FINAL|%(filesize)s|%(height)s|%(filepath)s".to_string(),
        "--paths".to_string(),
        format!("home:{}", target_dir.to_string_lossy()),
        "--paths".to_string(),
        format!("temp:{}", tmp_job_dir.to_string_lossy()),
        "-o".to_string(),
        output_template,
    ];

    if req.disable_metadata == Some(true) {
        base_args.push("--no-embed-metadata".to_string());
        base_args.push("--postprocessor-args".to_string());
        base_args.push("ffmpeg:-map_metadata -1".to_string());
    } else {
        base_args.push("--embed-metadata".to_string());
    }

    if is_playlist {
        base_args.push("--yes-playlist".to_string());
        base_args.push("--ignore-errors".to_string());
    } else {
        base_args.push("--no-playlist".to_string());
    }

    if let Some((ref rt_name, _)) = js_rt {
        base_args.push("--js-runtimes".to_string());
        base_args.push(rt_name.clone());
    }

    if let Some(ref sort_expr) = format_sort {
        base_args.push("-S".to_string());
        base_args.push(sort_expr.clone());
    }

    if let Some(ref ff) = ffmpeg_bin {
        base_args.push("--ffmpeg-location".to_string());
        base_args.push(ff.to_string_lossy().to_string());
    }

    if let Some((ref section_expr, _)) = clip_info {
        base_args.push("--download-sections".to_string());
        base_args.push(section_expr.clone());
        // Prevents audio/video desync when trimming between keyframes (ytDownloader #597/#598).
        base_args.push("--force-keyframes-at-cuts".to_string());
    }

    if req.download_mode == "audio" {
        base_args.push("-x".to_string());
        if req.disable_metadata != Some(true) {
            base_args.push("--embed-thumbnail".to_string());
            base_args.push("--convert-thumbnails".to_string());
            base_args.push("jpg".to_string());
        }
        let audio_fmt = match req.audio_format.as_str() {
            "ogg" => Some("vorbis"),
            "mp3" => Some("mp3"),
            "wav" => Some("wav"),
            "opus" => Some("opus"),
            _ => None,
        };
        if let Some(fmt) = audio_fmt {
            base_args.push("--audio-format".to_string());
            base_args.push(fmt.to_string());
            if fmt != "wav" && is_digits(&req.audio_bitrate) {
                base_args.push("--audio-quality".to_string());
                base_args.push(format!("{}K", req.audio_bitrate));
            }
        }
    } else if req.download_mode == "auto" {
        let container = if req.platform == "youtube" {
            req.youtube_video_container.as_deref().unwrap_or("mp4")
        } else {
            "mp4"
        };
        if matches!(container, "mp4" | "mkv" | "webm") {
            base_args.push("--merge-output-format".to_string());
            base_args.push(container.to_string());
        }
    } else if req.download_mode == "mute" {
        let container = if req.platform == "youtube" {
            req.youtube_video_container.as_deref().unwrap_or("mp4")
        } else {
            "mp4"
        };
        if matches!(container, "mp4" | "mkv" | "webm") {
            base_args.push("--remux-video".to_string());
            base_args.push(container.to_string());
        }
    }

    if let Some(ref browser) = req.browser_cookies {
        let b = browser.trim().to_lowercase();
        if matches!(b.as_str(), "chrome" | "edge" | "firefox" | "brave" | "opera") {
            base_args.push("--cookies-from-browser".to_string());
            base_args.push(b);
        }
    }

    let sub_lang = if req.download_mode != "audio" {
        req.subtitle_lang.as_deref().and_then(sanitize_lang_token)
    } else {
        None
    };

    let mut extra_paths: Vec<PathBuf> = vec![managed_bin_dir()];
    if let Some((_, ref rt_path)) = js_rt {
        if let Some(parent) = rt_path.parent() {
            extra_paths.push(parent.to_path_buf());
        }
    }
    if let Some(ref ff_path) = ffmpeg_bin {
        if let Some(parent) = ff_path.parent() {
            extra_paths.push(parent.to_path_buf());
        }
    }
    if let Ok(existing_path) = env::var("PATH") {
        extra_paths.extend(env::split_paths(&existing_path));
    }
    let joined_path = env::join_paths(extra_paths).ok();

    let mut current_filename = format!("{} ({})", req.platform, req.video_quality);
    let mut final_files: Vec<(String, Option<u64>)> = Vec::new();
    let mut saw_no_audio_stream = false;
    let mut last_downloaded: u64 = 0;
    let mut last_total: Option<u64> = None;
    let mut exited_ok = false;
    let mut stderr_output = String::new();

    for attempt_subs in [sub_lang.as_deref(), None] {
        // Only run the second pass if the first pass actually ran with subtitles and failed on subtitle download.
        if attempt_subs.is_none() && sub_lang.is_some() {
            let sub_failed = stderr_output
                .to_lowercase()
                .contains("unable to download video subtitles");
            if !sub_failed || exited_ok {
                break;
            }
            final_files.clear();
        } else if attempt_subs.is_none() && sub_lang.is_none() {
            // Normal single pass when no subtitles were requested.
        } else if attempt_subs.is_some() && sub_lang.is_none() {
            continue;
        }

        let mut args = base_args.clone();
        if let Some(lang_code) = attempt_subs {
            args.push("--write-subs".to_string());
            args.push("--sub-langs".to_string());
            args.push(format!("{}.*,{}", lang_code, lang_code));
            args.push("--embed-subs".to_string());
        }
        args.push("--".to_string());
        args.push(url.clone());

        let mut cmd = Command::new(&ytdlp_bin);
        cmd.args(&args)
            // Always spawn inside the writable per-job temp dir (prevents Windows Errno 13 in Program Files).
            .current_dir(&tmp_job_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if let Some(ref jp) = joined_path {
            cmd.env("PATH", jp);
        }

        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let msg = format!(
                    "{}{}",
                    lang.pick("تعذر تشغيل محرك التحميل: ", "Couldn't start the download engine: "),
                    e
                );
                emit_error(&msg, &url);
                return Err(msg);
            }
        };

        let (stdout, stderr) = match (child.stdout.take(), child.stderr.take()) {
            (Some(o), Some(e)) => (o, e),
            _ => {
                kill_process_tree(&mut child).await;
                let msg = lang.pick(
                    "تعذر قراءة مخرجات محرك التحميل.",
                    "Couldn't read the download engine output.",
                );
                emit_error(&msg, &url);
                return Err(msg);
            }
        };

        let stderr_handle = tokio::spawn(async move {
            let mut reader = BufReader::new(stderr).lines();
            let mut collected = String::new();
            while let Ok(Some(line)) = reader.next_line().await {
                if !collected.is_empty() {
                    collected.push('\n');
                }
                collected.push_str(&line);
            }
            collected
        });

        let mut stdout_lines = BufReader::new(stdout).lines();
        let mut last_emit = Instant::now()
            .checked_sub(Duration::from_secs(1))
            .unwrap_or_else(Instant::now);
        let mut was_cancelled = false;

        loop {
            tokio::select! {
                _ = cancel_token.cancelled() => {
                    was_cancelled = true;
                    kill_process_tree(&mut child).await;
                    break;
                }
                line_res = stdout_lines.next_line() => {
                    match line_res {
                        Ok(Some(line)) => {
                            let trimmed = line.trim();
                            if let Some(rest) = trimmed.strip_prefix("MV_META|") {
                                let parts: Vec<&str> = rest.splitn(4, '|').collect();
                                let height = parts.first().copied().unwrap_or("").trim();
                                let ext = parts.get(1).copied().unwrap_or("mp4").trim();
                                let acodec = parts.get(2).copied().unwrap_or("").trim();
                                let title = parts.get(3).copied().unwrap_or("").trim();
                                if acodec.eq_ignore_ascii_case("none") {
                                    saw_no_audio_stream = true;
                                }
                                if !title.is_empty() && title != "NA" {
                                    if !height.is_empty() && height != "NA" && req.download_mode != "audio" {
                                        current_filename = format!("{} ({}p).{}", title, height, ext);
                                    } else {
                                        current_filename = format!("{}.{}", title, ext);
                                    }
                                    emit(DownloadProgressEvent::new(&req.job_id, "downloading", &current_filename));
                                }
                            } else if let Some(rest) = trimmed.strip_prefix("MV_PROG|") {
                                let p = parse_progress_fields(rest);
                                last_downloaded = p.downloaded;
                                if p.total.is_some() {
                                    last_total = p.total;
                                }

                                if last_emit.elapsed() >= Duration::from_millis(140) {
                                    emit(DownloadProgressEvent {
                                        downloaded_bytes: p.downloaded,
                                        total_bytes: last_total,
                                        speed_bps: p.speed,
                                        ..DownloadProgressEvent::new(&req.job_id, "downloading", &current_filename)
                                    });
                                    last_emit = Instant::now();
                                }
                            } else if let Some(rest) = trimmed.strip_prefix("MV_POST|") {
                                if let Some(stage) = parse_post_stage(rest) {
                                    emit(DownloadProgressEvent {
                                        downloaded_bytes: last_downloaded,
                                        total_bytes: last_total,
                                        stage: Some(stage.to_string()),
                                        ..DownloadProgressEvent::new(&req.job_id, "downloading", &current_filename)
                                    });
                                }
                            } else if let Some(rest) = trimmed.strip_prefix("MV_FINAL|") {
                                let parts: Vec<&str> = rest.splitn(3, '|').collect();
                                let size_hint = parts.first().and_then(|s| parse_optional_u64(s));
                                if let Some(fp) = parts.get(2) {
                                    let fp_trim = fp.trim();
                                    if !fp_trim.is_empty() && fp_trim != "NA" {
                                        final_files.push((fp_trim.to_string(), size_hint));
                                        if let Some(name) = Path::new(fp_trim).file_name() {
                                            current_filename = name.to_string_lossy().to_string();
                                        }
                                    }
                                }
                            }
                        }
                        Ok(None) => break,
                        Err(_) => break,
                    }
                }
            }
        }

        let status = child.wait().await;
        stderr_output = stderr_handle.await.unwrap_or_default();

        if was_cancelled {
            emit_cancelled(&current_filename, last_downloaded, last_total);
            return Err(cancelled_msg);
        }

        exited_ok = status.map(|s| s.success()).unwrap_or(false);
        if exited_ok || sub_lang.is_none() {
            break;
        }
    }

    let usable = exited_ok || (is_playlist && !final_files.is_empty());
    if !usable || final_files.is_empty() {
        if matches!(
            req.platform.as_str(),
            "tiktok" | "twitter" | "instagram" | "facebook" | "other"
        ) {
            if let Ok(photo_res) =
                try_download_native_fallback(app, &cancel_token, &req, &target_dir, lang).await
            {
                return Ok(photo_res);
            }
        }

        let msg = translate_download_error(&stderr_output, lang);
        emit_error(&msg, &current_filename);
        return Err(msg);
    }

    let single = final_files.len() == 1;
    let mut total_size: u64 = 0;
    let mut file_count: u32 = 0;
    let mut last_path = String::new();

    for (path, size_hint) in &final_files {
        let mut current_path = path.clone();

        if req.platform == "twitter"
            && req.convert_gif == Some(true)
            && req.download_mode == "auto"
            && saw_no_audio_stream
        {
            if let Some(ref ff) = ffmpeg_bin {
                emit(DownloadProgressEvent {
                    downloaded_bytes: last_downloaded,
                    total_bytes: last_total,
                    stage: Some("processing".to_string()),
                    ..DownloadProgressEvent::new(&req.job_id, "downloading", &current_filename)
                });
                if let Some(gif_file) = convert_video_to_gif(ff, &current_path).await {
                    current_path = gif_file;
                }
            }
        } else if req.download_mode == "mute" && req.platform != "youtube" {
            if let Some(ref ff) = ffmpeg_bin {
                let _ = strip_audio_if_needed(ff, &current_path).await;
            }
        }

        let disk_size = fs::metadata(&current_path).map(|m| m.len()).unwrap_or(0);
        let size = if disk_size > 0 {
            disk_size
        } else {
            size_hint.unwrap_or(if single { last_downloaded } else { 0 })
        };

        if size > 0 {
            total_size += size;
            file_count += 1;
            last_path = current_path;
        }
    }

    if file_count == 0 {
        let msg = lang.pick(
            "الملف الناتج فارغ (0 بايت).",
            "The resulting file is empty (0 bytes).",
        );
        emit_error(&msg, &current_filename);
        return Err(msg);
    }

    if let Some(name) = Path::new(&last_path).file_name() {
        current_filename = name.to_string_lossy().to_string();
    }

    emit(DownloadProgressEvent {
        downloaded_bytes: total_size,
        total_bytes: Some(total_size),
        file_path: Some(last_path.clone()),
        ..DownloadProgressEvent::new(&req.job_id, "completed", &current_filename)
    });

    Ok(DownloadFinishedResult {
        job_id: req.job_id.clone(),
        filename: current_filename,
        file_path: last_path,
        size_bytes: total_size,
        timestamp: unix_timestamp_now(),
        file_count,
    })
}
