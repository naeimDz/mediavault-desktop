use super::cancel::CREATE_NO_WINDOW;
use std::fs;
use std::path::Path;
use std::process::Stdio;
use tokio::process::Command;

pub async fn strip_audio_if_needed(ffmpeg_bin: &Path, file_path: &str) -> Option<u64> {
    let input = Path::new(file_path);
    if !input.exists() {
        return None;
    }
    let ext = input.extension().and_then(|e| e.to_str()).unwrap_or("mp4");
    let temp = input.with_extension(format!("muted_tmp.{}", ext));

    let mut cmd = Command::new(ffmpeg_bin);
    cmd.args([
        "-y",
        "-i",
        file_path,
        "-c:v",
        "copy",
        "-an",
        &temp.to_string_lossy(),
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    if let Ok(status) = cmd.status().await {
        if status.success() && temp.exists() && fs::rename(&temp, input).is_ok() {
            return fs::metadata(input).map(|m| m.len()).ok();
        }
    }
    let _ = fs::remove_file(&temp);
    None
}

/// Ported from `cobalt/api/src/stream/ffmpeg.js`:
/// Converts a Twitter looping MP4 ("GIF") into a true high-quality `.gif` using two-stage Lanczos + Palettegen.
pub async fn convert_video_to_gif(ffmpeg_bin: &Path, file_path: &str) -> Option<String> {
    let input = Path::new(file_path);
    if !input.exists() {
        return None;
    }
    let gif_path = input.with_extension("gif");

    let mut cmd = Command::new(ffmpeg_bin);
    cmd.args([
        "-y",
        "-i",
        file_path,
        "-vf",
        "fps=15,scale='min(540,iw)':-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse",
        "-loop",
        "0",
        "-f",
        "gif",
        &gif_path.to_string_lossy(),
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    if let Ok(status) = cmd.status().await {
        if status.success()
            && gif_path.exists()
            && fs::metadata(&gif_path).map(|m| m.len()).unwrap_or(0) > 0
        {
            let _ = fs::remove_file(input);
            return Some(gif_path.to_string_lossy().to_string());
        }
    }
    let _ = fs::remove_file(&gif_path);
    None
}
