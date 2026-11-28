use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

fn default_browser_cookies() -> String {
    "none".to_string()
}

fn default_language() -> String {
    "ar".to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserSettings {
    pub download_dir: String,
    pub organize_by_platform: bool,
    pub default_quality: String,
    pub default_youtube_codec: String,
    pub default_youtube_container: String,
    pub default_audio_format: String,
    pub default_audio_bitrate: String,
    pub allow_h265: bool,
    #[serde(default = "default_true")]
    pub convert_gif: bool,
    #[serde(default)]
    pub disable_metadata: bool,
    #[serde(default = "default_browser_cookies", alias = "youtubeBrowserCookies")]
    pub browser_cookies: String,
    #[serde(default = "default_language")]
    pub language: String,
}

impl Default for UserSettings {
    fn default() -> Self {
        let base_downloads = dirs::download_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("MediaVault");

        Self {
            download_dir: base_downloads.to_string_lossy().to_string(),
            organize_by_platform: true,
            default_quality: "1080".to_string(),
            default_youtube_codec: "h264".to_string(),
            default_youtube_container: "mp4".to_string(),
            default_audio_format: "mp3".to_string(),
            default_audio_bitrate: "320".to_string(),
            allow_h265: true,
            convert_gif: true,
            disable_metadata: false,
            browser_cookies: default_browser_cookies(),
            language: default_language(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub source_url: String,
    pub platform: String,
    pub filename: String,
    pub file_path: String,
    pub size_bytes: u64,
    pub timestamp: u64,
    pub mode: String,
    pub quality: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppPersistentState {
    pub settings: UserSettings,
    pub history: Vec<HistoryEntry>,
}

pub fn get_state_file_path() -> PathBuf {
    let base = dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("MediaVault");
    let _ = fs::create_dir_all(&dir);
    let target = dir.join("state.json");

    // Migrate state.json from legacy CobaltStudioDesktop folder if MediaVault state doesn't exist yet
    if !target.exists() {
        let legacy = base.join("CobaltStudioDesktop").join("state.json");
        if legacy.exists() {
            let _ = fs::copy(&legacy, &target);
        }
    }

    target
}

pub fn load_state() -> AppPersistentState {
    let path = get_state_file_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut state) = serde_json::from_str::<AppPersistentState>(&raw) {
            let mut changed = false;
            if state.settings.download_dir.contains("CobaltStudio") {
                state.settings.download_dir = state.settings.download_dir.replace("CobaltStudio", "MediaVault");
                changed = true;
            }
            if changed {
                let _ = save_state(&state);
            }
            return state;
        }
    }
    let default_state = AppPersistentState::default();
    let _ = save_state(&default_state);
    default_state
}

pub fn save_state(state: &AppPersistentState) -> Result<(), String> {
    let path = get_state_file_path();
    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}
