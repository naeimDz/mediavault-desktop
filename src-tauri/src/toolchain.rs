use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::process::Command;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolchainStatus {
    pub ready: bool,
    pub ytdlp_installed: bool,
    pub ytdlp_version: Option<String>,
    pub ytdlp_path: Option<String>,
    pub ffmpeg_installed: bool,
    pub ffmpeg_path: Option<String>,
    pub js_runtime_name: Option<String>,
    pub js_runtime_path: Option<String>,
    pub error: Option<String>,
}

pub fn managed_bin_dir() -> PathBuf {
    let base = dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    let bin_dir = base.join("MediaVault").join("bin");
    let _ = fs::create_dir_all(&bin_dir);
    bin_dir
}

fn legacy_bin_dir() -> PathBuf {
    let base = dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("CobaltStudioDesktop").join("bin")
}

pub fn managed_ytdlp_path() -> PathBuf {
    let bin_name = if cfg!(target_os = "windows") {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    };
    managed_bin_dir().join(bin_name)
}

pub fn managed_ffmpeg_path() -> PathBuf {
    let bin_name = if cfg!(target_os = "windows") {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    managed_bin_dir().join(bin_name)
}

fn find_in_bundled_resources(bin_name: &str) -> Option<PathBuf> {
    let Ok(exe) = env::current_exe() else {
        return None;
    };
    let Some(exe_dir) = exe.parent() else {
        return None;
    };

    let candidates = [
        exe_dir.join(bin_name),
        exe_dir.join("binaries").join(bin_name),
        exe_dir.join("resources").join(bin_name),
        exe_dir.join("resources").join("binaries").join(bin_name),
    ];

    for c in candidates {
        if c.exists() {
            return Some(c);
        }
    }
    None
}

fn find_in_system_path(bin_name: &str) -> Option<PathBuf> {
    if let Ok(paths) = env::var("PATH") {
        for dir in env::split_paths(&paths) {
            let full = dir.join(bin_name);
            if full.exists() {
                return Some(full);
            }
        }
    }
    None
}

pub fn find_ytdlp_binary() -> Option<PathBuf> {
    let bin_name = if cfg!(target_os = "windows") {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    };

    let managed = managed_ytdlp_path();
    if managed.exists() {
        return Some(managed);
    }

    // Check bundled installer resources or legacy folder and copy to managed dir so `yt-dlp -U` works without UAC
    let source_to_copy = find_in_bundled_resources(bin_name).or_else(|| {
        let legacy = legacy_bin_dir().join(bin_name);
        if legacy.exists() {
            Some(legacy)
        } else {
            None
        }
    });

    if let Some(src) = source_to_copy {
        if fs::copy(&src, &managed).is_ok() {
            return Some(managed);
        }
        return Some(src);
    }

    find_in_system_path(bin_name)
}

pub fn find_ffmpeg_binary() -> Option<PathBuf> {
    let bin_name = if cfg!(target_os = "windows") {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };

    let managed = managed_ffmpeg_path();
    if managed.exists() {
        return Some(managed);
    }

    if let Some(bundled) = find_in_bundled_resources(bin_name) {
        if fs::copy(&bundled, &managed).is_ok() {
            return Some(managed);
        }
        return Some(bundled);
    }

    // Check workspace node_modules (dev environment) and cache into managed bin dir for standalone independence
    let mut workspace_candidates: Vec<PathBuf> = Vec::new();
    if let Ok(cwd) = env::current_dir() {
        for root in [Some(cwd.as_path()), cwd.parent(), cwd.parent().and_then(|p| p.parent())]
            .into_iter()
            .flatten()
        {
            workspace_candidates.push(
                root.join("api")
                    .join("node_modules")
                    .join("ffmpeg-static")
                    .join(bin_name),
            );
            let pnpm_dir = root.join("node_modules").join(".pnpm");
            if let Ok(entries) = fs::read_dir(&pnpm_dir) {
                for entry in entries.flatten() {
                    if entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("ffmpeg-static@")
                    {
                        workspace_candidates.push(
                            entry
                                .path()
                                .join("node_modules")
                                .join("ffmpeg-static")
                                .join(bin_name),
                        );
                    }
                }
            }
        }
    }

    for candidate in workspace_candidates {
        if candidate.exists() {
            if fs::copy(&candidate, &managed).is_ok() {
                return Some(managed);
            }
            return Some(candidate);
        }
    }

    find_in_system_path(bin_name)
}

/// Detects an available JavaScript runtime for yt-dlp (`deno`, `node`, or `bun`).
/// Returns `(runtime_name, binary_path)`.
pub fn find_js_runtime() -> Option<(String, PathBuf)> {
    let candidates: &[(&str, &str)] = if cfg!(target_os = "windows") {
        &[("deno", "deno.exe"), ("node", "node.exe"), ("bun", "bun.exe")]
    } else {
        &[("deno", "deno"), ("node", "node"), ("bun", "bun")]
    };

    let bin_dir = managed_bin_dir();
    for (name, exe) in candidates {
        let managed = bin_dir.join(exe);
        if managed.exists() {
            return Some(((*name).to_string(), managed));
        }
        if let Some(bundled) = find_in_bundled_resources(exe) {
            let _ = fs::copy(&bundled, &managed);
            return Some(((*name).to_string(), bundled));
        }
        if let Some(sys) = find_in_system_path(exe) {
            return Some(((*name).to_string(), sys));
        }
    }

    #[cfg(target_os = "windows")]
    {
        let common_win_node = [
            PathBuf::from(r"C:\Program Files\nodejs\node.exe"),
            PathBuf::from(r"C:\nvm4w\nodejs\node.exe"),
        ];
        for p in common_win_node {
            if p.exists() {
                return Some(("node".to_string(), p));
            }
        }
    }

    None
}

fn parse_sha256_for_asset(sums_text: &str, asset_name: &str) -> Option<String> {
    for line in sums_text.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name == asset_name && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

async fn fetch_expected_ytdlp_sha256(client: &reqwest::Client, asset_name: &str) -> Option<String> {
    let resp = client
        .get("https://github.com/yt-dlp/yt-dlp/releases/latest/download/SHA2-256SUMS")
        .header("User-Agent", "MediaVaultDesktop/1.0")
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let text = resp.text().await.ok()?;
    parse_sha256_for_asset(&text, asset_name)
}

pub async fn ensure_ytdlp_binary() -> Result<PathBuf, String> {
    if let Some(existing) = find_ytdlp_binary() {
        return Ok(existing);
    }

    let target = managed_ytdlp_path();
    let temp = target.with_extension("downloading");

    let asset_name = if cfg!(target_os = "windows") {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    };
    let download_url = format!(
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/{}",
        asset_name
    );

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;

    let expected_sha256 = fetch_expected_ytdlp_sha256(&client, asset_name).await;

    let resp = client
        .get(&download_url)
        .header("User-Agent", "MediaVaultDesktop/1.0")
        .send()
        .await
        .map_err(|e| format!("فشل تنزيل محرك التحميل (yt-dlp): {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("فشل تنزيل محرك التحميل (HTTP {})", resp.status()));
    }

    let mut file = File::create(&temp).map_err(|e| format!("تعذر حفظ ملف yt-dlp المؤقت: {}", e))?;
    let mut stream = resp.bytes_stream();
    let mut total_written: u64 = 0;
    let mut header_bytes: Vec<u8> = Vec::with_capacity(2);
    let mut hasher = Sha256::new();

    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(|e| format!("خطأ أثناء تنزيل yt-dlp: {}", e))?;
        if header_bytes.len() < 2 {
            for &b in bytes.iter().take(2 - header_bytes.len()) {
                header_bytes.push(b);
            }
        }
        hasher.update(&bytes);
        total_written += bytes.len() as u64;
        file.write_all(&bytes)
            .map_err(|e| format!("خطأ كتابة yt-dlp: {}", e))?;
    }
    let _ = file.flush();
    drop(file);

    // Sanity & integrity check before installing executable: verify minimum size (>5 MB), PE MZ header, and SHA-256
    #[cfg(target_os = "windows")]
    let valid_binary = total_written > 5_000_000 && header_bytes == b"MZ";
    #[cfg(not(target_os = "windows"))]
    let valid_binary = total_written > 2_000_000;

    if !valid_binary {
        let _ = fs::remove_file(&temp);
        return Err("الملف المنزّل لمحرك yt-dlp غير مكتمل أو تالف.".to_string());
    }

    if let Some(expected) = expected_sha256 {
        let actual: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        if actual != expected {
            let _ = fs::remove_file(&temp);
            return Err("فشل التحقق الأمني (SHA-256) لملف yt-dlp المنزّل.".to_string());
        }
    }

    fs::rename(&temp, &target).map_err(|e| {
        let _ = fs::remove_file(&temp);
        format!("تعذر تثبيت ملف yt-dlp: {}", e)
    })?;

    Ok(target)
}

pub async fn get_toolchain_status() -> ToolchainStatus {
    let ffmpeg_bin = find_ffmpeg_binary();
    let js_rt = find_js_runtime();

    let Some(ytdlp_bin) = find_ytdlp_binary() else {
        return ToolchainStatus {
            ready: false,
            ytdlp_installed: false,
            ytdlp_version: None,
            ytdlp_path: None,
            ffmpeg_installed: ffmpeg_bin.is_some(),
            ffmpeg_path: ffmpeg_bin.map(|p| p.to_string_lossy().to_string()),
            js_runtime_name: js_rt.as_ref().map(|(n, _)| n.clone()),
            js_runtime_path: js_rt.map(|(_, p)| p.to_string_lossy().to_string()),
            error: Some("سيتم تثبيت محرك yt-dlp تلقائياً عند أول تحميل.".to_string()),
        };
    };

    let mut cmd = Command::new(&ytdlp_bin);
    cmd.arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    match cmd.output().await {
        Ok(out) if out.status.success() => {
            let version = String::from_utf8_lossy(&out.stdout).trim().to_string();
            ToolchainStatus {
                ready: true,
                ytdlp_installed: true,
                ytdlp_version: if version.is_empty() {
                    None
                } else {
                    Some(version)
                },
                ytdlp_path: Some(ytdlp_bin.to_string_lossy().to_string()),
                ffmpeg_installed: ffmpeg_bin.is_some(),
                ffmpeg_path: ffmpeg_bin.map(|p| p.to_string_lossy().to_string()),
                js_runtime_name: js_rt.as_ref().map(|(n, _)| n.clone()),
                js_runtime_path: js_rt.map(|(_, p)| p.to_string_lossy().to_string()),
                error: None,
            }
        }
        Ok(_) => ToolchainStatus {
            ready: false,
            ytdlp_installed: false,
            ytdlp_version: None,
            ytdlp_path: Some(ytdlp_bin.to_string_lossy().to_string()),
            ffmpeg_installed: ffmpeg_bin.is_some(),
            ffmpeg_path: ffmpeg_bin.map(|p| p.to_string_lossy().to_string()),
            js_runtime_name: js_rt.as_ref().map(|(n, _)| n.clone()),
            js_runtime_path: js_rt.map(|(_, p)| p.to_string_lossy().to_string()),
            error: Some("تعذر قراءة إصدار محرك yt-dlp.".to_string()),
        },
        Err(e) => ToolchainStatus {
            ready: false,
            ytdlp_installed: false,
            ytdlp_version: None,
            ytdlp_path: Some(ytdlp_bin.to_string_lossy().to_string()),
            ffmpeg_installed: ffmpeg_bin.is_some(),
            ffmpeg_path: ffmpeg_bin.map(|p| p.to_string_lossy().to_string()),
            js_runtime_name: js_rt.as_ref().map(|(n, _)| n.clone()),
            js_runtime_path: js_rt.map(|(_, p)| p.to_string_lossy().to_string()),
            error: Some(format!("تعذر تشغيل محرك yt-dlp: {}", e)),
        },
    }
}

pub async fn ensure_toolchain_ready() -> Result<ToolchainStatus, String> {
    let _ = ensure_ytdlp_binary().await?;
    Ok(get_toolchain_status().await)
}

pub async fn update_ytdlp_binary() -> Result<ToolchainStatus, String> {
    let bin = ensure_ytdlp_binary().await?;

    let mut cmd = Command::new(&bin);
    cmd.arg("-U")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd
        .output()
        .await
        .map_err(|e| format!("فشل تشغيل تحديث المحرك: {}", e))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if !stderr.is_empty() {
            return Err(format!("فشل تحديث المحرك: {}", stderr));
        }
    }

    let _ = write_update_marker();
    Ok(get_toolchain_status().await)
}

fn update_marker_path() -> PathBuf {
    managed_bin_dir().join(".ytdlp_last_check")
}

fn write_update_marker() -> std::io::Result<()> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    fs::write(update_marker_path(), now.to_string())
}

/// Silently updates `yt-dlp` in the background if it hasn't been checked in the last 48 hours.
pub async fn maybe_auto_update_ytdlp_if_stale() -> Result<ToolchainStatus, String> {
    let Some(bin) = find_ytdlp_binary() else {
        return Ok(get_toolchain_status().await);
    };

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let last_check = fs::read_to_string(update_marker_path())
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);

    // 48 hours = 172800 seconds
    if now.saturating_sub(last_check) < 172_800 {
        return Ok(get_toolchain_status().await);
    }

    let _ = write_update_marker();
    let mut cmd = Command::new(&bin);
    cmd.arg("-U")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let _ = cmd.status().await;
    Ok(get_toolchain_status().await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ytdlp_sha256sums() {
        let sample = "a3b4c5d6e7f80910111213141516171819202122232425262728293031323334  yt-dlp.exe\n\
                      ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff  yt-dlp\n";
        assert_eq!(
            parse_sha256_for_asset(sample, "yt-dlp.exe"),
            Some("a3b4c5d6e7f80910111213141516171819202122232425262728293031323334".to_string())
        );
        assert_eq!(parse_sha256_for_asset(sample, "missing.exe"), None);
    }
}
