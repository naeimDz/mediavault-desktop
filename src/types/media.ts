export type SupportedPlatform =
  | "tiktok"
  | "youtube"
  | "twitter"
  | "instagram"
  | "facebook"
  | "reddit"
  | "soundcloud"
  | "snapchat"
  | "other";

export type AppLanguage = "ar" | "en";
export type DownloadMode = "auto" | "audio" | "mute";
export type VideoQuality = "max" | "2160" | "1440" | "1080" | "720" | "480" | "360";
export type YoutubeCodec = "h264" | "vp9" | "av1";
export type YoutubeContainer = "auto" | "mp4" | "webm" | "mkv";
export type AudioFormat = "best" | "mp3" | "ogg" | "wav" | "opus";
export type AudioBitrate = "320" | "256" | "128" | "96" | "64";
export type FilenameStyle = "classic" | "pretty" | "basic" | "nerdy";
export type BrowserCookiesSource = "none" | "chrome" | "edge" | "firefox" | "brave";

export interface MediaDownloadOptions {
  downloadMode: DownloadMode;
  videoQuality: VideoQuality;
  audioFormat: AudioFormat;
  audioBitrate: AudioBitrate;
  filenameStyle: FilenameStyle;
  subtitleLang?: string;
  youtubeVideoCodec?: YoutubeCodec;
  youtubeVideoContainer?: YoutubeContainer;
  allowH265?: boolean;
  convertGif?: boolean;
  disableMetadata?: boolean;
  clipStart?: string;
  clipEnd?: string;
  downloadPlaylist?: boolean;
}

export interface MediaDownloadRequest extends MediaDownloadOptions {
  jobId: string;
  url: string;
  platform: SupportedPlatform;
  browserCookies?: string;
  uiLang?: AppLanguage;
}

export interface ToolchainStatus {
  ready: boolean;
  ytdlpInstalled: boolean;
  ytdlpVersion: string | null;
  ytdlpPath: string | null;
  ffmpegInstalled: boolean;
  ffmpegPath: string | null;
  jsRuntimeName: string | null;
  jsRuntimePath: string | null;
  error: string | null;
}

export interface UserSettings {
  downloadDir: string;
  organizeByPlatform: boolean;
  defaultQuality: VideoQuality;
  defaultYoutubeCodec: YoutubeCodec;
  defaultYoutubeContainer: YoutubeContainer;
  defaultAudioFormat: AudioFormat;
  defaultAudioBitrate: AudioBitrate;
  allowH265: boolean;
  convertGif: boolean;
  disableMetadata: boolean;
  browserCookies: BrowserCookiesSource;
  language: AppLanguage;
}

export interface HistoryEntry {
  id: string;
  sourceUrl: string;
  platform: SupportedPlatform;
  filename: string;
  filePath: string;
  sizeBytes: number;
  timestamp: number;
  mode: DownloadMode;
  quality: string;
}

export interface AppPersistentState {
  settings: UserSettings;
  history: HistoryEntry[];
}

export interface DownloadProgressEvent {
  jobId: string;
  status: "resolving" | "downloading" | "completed" | "cancelled" | "error";
  downloadedBytes: number;
  totalBytes: number | null;
  speedBps: number;
  filePath: string | null;
  filename: string;
  error: string | null;
  stage?: "merging" | "processing" | null;
}

export interface ActiveQueueItem {
  jobId: string;
  sourceUrl: string;
  platform: SupportedPlatform;
  filename: string;
  mode: DownloadMode;
  quality: string;
  clipRange?: string;
  status: "resolving" | "downloading" | "completed" | "cancelled" | "error";
  stage?: "merging" | "processing" | null;
  downloadedBytes: number;
  totalBytes: number | null;
  speedBps: number;
  filePath: string | null;
  error: string | null;
  createdAt: number;
}
