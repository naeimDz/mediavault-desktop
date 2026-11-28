import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import {
  AppPersistentState,
  DownloadProgressEvent,
  MediaDownloadRequest,
  ToolchainStatus,
  UserSettings,
} from "../types/media";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

const DEFAULT_BROWSER_STATE: AppPersistentState = {
  settings: {
    downloadDir: "Downloads/MediaVault",
    organizeByPlatform: true,
    defaultQuality: "1080",
    defaultYoutubeCodec: "h264",
    defaultYoutubeContainer: "mp4",
    defaultAudioFormat: "mp3",
    defaultAudioBitrate: "320",
    allowH265: true,
    convertGif: true,
    disableMetadata: false,
    browserCookies: "none",
    language: "ar",
  },
  history: [],
};

export async function getEngineStatus(): Promise<ToolchainStatus> {
  if (isTauriRuntime()) {
    return invoke<ToolchainStatus>("get_engine_status");
  }
  return {
    ready: false,
    ytdlpInstalled: false,
    ytdlpVersion: null,
    ytdlpPath: null,
    ffmpegInstalled: false,
    ffmpegPath: null,
    jsRuntimeName: null,
    jsRuntimePath: null,
    error: "Runs inside desktop app runtime",
  };
}

export async function ensureEngineRunning(): Promise<ToolchainStatus> {
  if (isTauriRuntime()) {
    return invoke<ToolchainStatus>("ensure_engine_running");
  }
  return getEngineStatus();
}

export async function updateEngine(): Promise<ToolchainStatus> {
  if (isTauriRuntime()) {
    return invoke<ToolchainStatus>("update_engine");
  }
  throw new Error("Engine update is only available inside the desktop app.");
}

export async function autoUpdateEngineIfStale(): Promise<ToolchainStatus | null> {
  if (isTauriRuntime()) {
    return invoke<ToolchainStatus>("auto_update_engine_if_stale");
  }
  return null;
}

export async function downloadMedia(request: MediaDownloadRequest): Promise<{
  jobId: string;
  filename: string;
  filePath: string;
  sizeBytes: number;
  timestamp: number;
  fileCount: number;
}> {
  if (isTauriRuntime()) {
    return invoke("download_media", { request });
  }
  throw new Error("Media download requires the Tauri desktop runtime.");
}

export async function cancelDownload(jobId: string): Promise<boolean> {
  if (isTauriRuntime()) {
    return invoke<boolean>("cancel_download", { jobId });
  }
  return false;
}

export async function getAppState(): Promise<AppPersistentState> {
  if (isTauriRuntime()) {
    return invoke<AppPersistentState>("get_app_state");
  }
  const cached = localStorage.getItem("mediavault_state");
  if (cached) {
    try {
      const parsed = JSON.parse(cached) as AppPersistentState;
      return {
        settings: {
          ...DEFAULT_BROWSER_STATE.settings,
          ...parsed.settings,
        },
        history: parsed.history ?? [],
      };
    } catch {
      return DEFAULT_BROWSER_STATE;
    }
  }
  return DEFAULT_BROWSER_STATE;
}

export async function updateUserSettings(
  settings: UserSettings
): Promise<UserSettings> {
  if (isTauriRuntime()) {
    return invoke<UserSettings>("update_user_settings", { settings });
  }
  const current = await getAppState();
  current.settings = settings;
  localStorage.setItem("mediavault_state", JSON.stringify(current));
  return settings;
}

export async function clearDownloadHistory(): Promise<void> {
  if (isTauriRuntime()) {
    return invoke("clear_download_history");
  }
  const current = await getAppState();
  current.history = [];
  localStorage.setItem("mediavault_state", JSON.stringify(current));
}

export async function removeHistoryItem(id: string): Promise<void> {
  if (isTauriRuntime()) {
    return invoke("remove_history_item", { id });
  }
  const current = await getAppState();
  current.history = current.history.filter((i) => i.id !== id);
  localStorage.setItem("mediavault_state", JSON.stringify(current));
}

export async function openFileInFolder(filePath: string): Promise<void> {
  if (isTauriRuntime()) {
    return invoke("open_file_in_folder", { filePath });
  }
}

export async function openFileDirect(filePath: string): Promise<void> {
  if (isTauriRuntime()) {
    return invoke("open_file_direct", { filePath });
  }
}

export async function openDownloadFolder(): Promise<void> {
  if (isTauriRuntime()) {
    return invoke("open_download_folder");
  }
}

export interface AppUpdateInfo {
  currentVersion: string;
  latestVersion: string;
}

/** Resolves to update info when a newer release exists, otherwise null. Never throws. */
export async function checkAppUpdate(): Promise<AppUpdateInfo | null> {
  if (!isTauriRuntime()) return null;
  try {
    return await invoke<AppUpdateInfo | null>("check_app_update");
  } catch {
    return null; // offline / rate-limited: stay silent
  }
}

export async function openReleasesPage(): Promise<void> {
  if (isTauriRuntime()) {
    return invoke("open_releases_page");
  }
}

export async function onDownloadProgress(
  handler: (event: DownloadProgressEvent) => void
): Promise<UnlistenFn> {
  if (isTauriRuntime()) {
    return listen<DownloadProgressEvent>("download-progress", (e) => {
      handler(e.payload);
    });
  }
  return () => { };
}
