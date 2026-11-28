pub mod engine;
pub mod services;
pub mod storage;
pub mod toolchain;
pub mod updater;

use engine::{
    download_media_via_ytdlp, DownloadCancelRegistry, DownloadFinishedResult, MediaDownloadRequest,
};
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use storage::{load_state, save_state, AppPersistentState, HistoryEntry, UserSettings};
use tauri::{AppHandle, State};
use toolchain::{
    ensure_toolchain_ready, get_toolchain_status, maybe_auto_update_ytdlp_if_stale,
    update_ytdlp_binary, ToolchainStatus,
};

pub struct AppState {
    pub cancel_registry: DownloadCancelRegistry,
    pub persistent: Mutex<AppPersistentState>,
}

#[tauri::command]
async fn get_engine_status() -> Result<ToolchainStatus, String> {
    Ok(get_toolchain_status().await)
}

#[tauri::command]
async fn ensure_engine_running() -> Result<ToolchainStatus, String> {
    ensure_toolchain_ready().await
}

#[tauri::command]
async fn update_engine() -> Result<ToolchainStatus, String> {
    update_ytdlp_binary().await
}

#[tauri::command]
async fn auto_update_engine_if_stale() -> Result<ToolchainStatus, String> {
    maybe_auto_update_ytdlp_if_stale().await
}

#[tauri::command]
async fn download_media(
    app: AppHandle,
    state: State<'_, AppState>,
    mut request: MediaDownloadRequest,
) -> Result<DownloadFinishedResult, String> {
    let (download_dir, organize_by_platform, default_cookies, default_lang, convert_gif, disable_metadata) = {
        let guard = state.persistent.lock().map_err(|e| e.to_string())?;
        (
            guard.settings.download_dir.clone(),
            guard.settings.organize_by_platform,
            guard.settings.browser_cookies.clone(),
            guard.settings.language.clone(),
            guard.settings.convert_gif,
            guard.settings.disable_metadata,
        )
    };

    if request.browser_cookies.is_none() && default_cookies != "none" {
        request.browser_cookies = Some(default_cookies);
    }
    if request.ui_lang.is_none() {
        request.ui_lang = Some(default_lang);
    }
    if request.convert_gif.is_none() {
        request.convert_gif = Some(convert_gif);
    }
    if request.disable_metadata.is_none() {
        request.disable_metadata = Some(disable_metadata);
    }

    let source_url = request.url.clone();
    let platform = request.platform.clone();
    let mode = request.download_mode.clone();
    let quality = request.video_quality.clone();

    let result = download_media_via_ytdlp(
        &app,
        &state.cancel_registry,
        request,
        &download_dir,
        organize_by_platform,
    )
    .await?;

    if let Ok(mut guard) = state.persistent.lock() {
        let history_filename = if result.file_count > 1 {
            format!("{} (+{} files)", result.filename, result.file_count - 1)
        } else {
            result.filename.clone()
        };
        let entry = HistoryEntry {
            id: result.job_id.clone(),
            source_url,
            platform,
            filename: history_filename,
            file_path: result.file_path.clone(),
            size_bytes: result.size_bytes,
            timestamp: result.timestamp,
            mode,
            quality,
        };
        guard.history.insert(0, entry);
        if guard.history.len() > 250 {
            guard.history.truncate(250);
        }
        let _ = save_state(&guard);
    }

    Ok(result)
}

#[tauri::command]
fn cancel_download(state: State<'_, AppState>, job_id: String) -> Result<bool, String> {
    Ok(state.cancel_registry.cancel(&job_id))
}

#[tauri::command]
fn get_app_state(state: State<'_, AppState>) -> Result<AppPersistentState, String> {
    let guard = state.persistent.lock().map_err(|e| e.to_string())?;
    Ok(guard.clone())
}

#[tauri::command]
fn update_user_settings(
    state: State<'_, AppState>,
    settings: UserSettings,
) -> Result<UserSettings, String> {
    let mut guard = state.persistent.lock().map_err(|e| e.to_string())?;
    guard.settings = settings.clone();
    save_state(&guard)?;
    Ok(settings)
}

#[tauri::command]
fn clear_download_history(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.persistent.lock().map_err(|e| e.to_string())?;
    guard.history.clear();
    save_state(&guard)
}

#[tauri::command]
fn remove_history_item(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let mut guard = state.persistent.lock().map_err(|e| e.to_string())?;
    guard.history.retain(|item| item.id != id);
    save_state(&guard)
}

#[tauri::command]
fn open_file_in_folder(file_path: String) -> Result<(), String> {
    let p = Path::new(&file_path);
    if !p.exists() {
        return Err("الملف غير موجود في المسار المحدد.".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer.exe")
            .arg(format!("/select,{}", file_path))
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Some(parent) = p.parent() {
            Command::new("xdg-open")
                .arg(parent)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
    }

    Ok(())
}

#[tauri::command]
fn open_file_direct(file_path: String) -> Result<(), String> {
    let p = Path::new(&file_path);
    if !p.exists() {
        return Err("الملف غير موجود في المسار المحدد.".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer.exe")
            .arg(&file_path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        Command::new("xdg-open")
            .arg(&file_path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
fn open_download_folder(state: State<'_, AppState>) -> Result<(), String> {
    let dir = {
        let guard = state.persistent.lock().map_err(|e| e.to_string())?;
        guard.settings.download_dir.clone()
    };
    let _ = std::fs::create_dir_all(&dir);

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer.exe")
            .arg(&dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        Command::new("xdg-open")
            .arg(&dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
async fn check_app_update() -> Result<Option<updater::AppUpdateInfo>, String> {
    updater::check_for_app_update().await
}

/// Opens the official Releases page only (no caller-supplied URL).
#[tauri::command]
fn open_releases_page() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer.exe")
            .arg(updater::RELEASES_PAGE)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(not(target_os = "windows"))]
    {
        Command::new("xdg-open")
            .arg(updater::RELEASES_PAGE)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_persistent = load_state();

    tauri::Builder::default()
        .manage(AppState {
            cancel_registry: DownloadCancelRegistry::new(),
            persistent: Mutex::new(initial_persistent),
        })
        .invoke_handler(tauri::generate_handler![
            get_engine_status,
            ensure_engine_running,
            update_engine,
            auto_update_engine_if_stale,
            download_media,
            cancel_download,
            get_app_state,
            update_user_settings,
            clear_download_history,
            remove_history_item,
            open_file_in_folder,
            open_file_direct,
            open_download_folder,
            check_app_update,
            open_releases_page,
        ])
        .run(tauri::generate_context!())
        .expect("error while running MediaVault Desktop");
}
