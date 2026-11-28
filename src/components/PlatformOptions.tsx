import React, { useState } from "react";
import {
  Film,
  FolderCog,
  ListVideo,
  Loader2,
  Music,
  RefreshCw,
  Save,
  Scissors,
  Sliders,
  Sparkles,
  VolumeX,
  X,
} from "lucide-react";
import {
  AppLanguage,
  AudioBitrate,
  AudioFormat,
  BrowserCookiesSource,
  DownloadMode,
  FilenameStyle,
  MediaDownloadOptions,
  SupportedPlatform,
  ToolchainStatus,
  UserSettings,
  VideoQuality,
  YoutubeCodec,
  YoutubeContainer,
} from "../types/media";
import { DOWNLOAD_PRESETS, DownloadPreset } from "../lib/presets";
import { TRANSLATIONS } from "../lib/i18n";

interface QuickToolbarProps {
  lang: AppLanguage;
  detectedPlatform: SupportedPlatform;
  isPlaylistUrl: boolean;
  options: MediaDownloadOptions;
  onChange: (updated: Partial<MediaDownloadOptions>) => void;
  activePresetId: string | null;
  onApplyPreset: (preset: DownloadPreset) => void;
  onOpenPreferences: () => void;
}

export const QuickToolbar: React.FC<QuickToolbarProps> = ({
  lang,
  detectedPlatform,
  isPlaylistUrl,
  options,
  onChange,
  activePresetId,
  onApplyPreset,
  onOpenPreferences,
}) => {
  const t = TRANSLATIONS[lang];
  const hasClipRange = Boolean(
    (options.clipStart && options.clipStart.trim()) ||
      (options.clipEnd && options.clipEnd.trim())
  );
  const [showClipInputs, setShowClipInputs] = useState<boolean>(hasClipRange);

  const handleClearClip = () => {
    onChange({ clipStart: "", clipEnd: "" });
    setShowClipInputs(false);
  };

  return (
    <div className="quick-toolbar-wrap">
      <div className="quick-toolbar">
        {/* Compact 1-line Preset Chips */}
        <div className="quick-presets">
          <span className="toolbar-label">
            <Sparkles size={13} />
            <span>{t.quickPresetLabel}</span>
          </span>
          {DOWNLOAD_PRESETS.map((preset) => (
            <button
              key={preset.id}
              type="button"
              className={`preset-pill ${
                activePresetId === preset.id ? "preset-pill-active" : ""
              }`}
              onClick={() => onApplyPreset(preset)}
              title={lang === "ar" ? preset.subtitleAr : preset.subtitleEn}
            >
              {lang === "ar" ? preset.badgeAr : preset.badgeEn}
            </button>
          ))}
        </div>

        <div className="toolbar-divider" />

        {/* Inline Instant Overrides (Mode + Quality + Clip Range) */}
        <div className="quick-overrides">
          <div className="segmented-mini">
            <button
              type="button"
              className={options.downloadMode === "auto" ? "active" : ""}
              onClick={() => onChange({ downloadMode: "auto" as DownloadMode })}
            >
              <Film size={13} />
              <span>{t.modeVideo}</span>
            </button>
            <button
              type="button"
              className={options.downloadMode === "audio" ? "active" : ""}
              onClick={() => onChange({ downloadMode: "audio" as DownloadMode })}
            >
              <Music size={13} />
              <span>{t.modeAudio}</span>
            </button>
            <button
              type="button"
              className={options.downloadMode === "mute" ? "active" : ""}
              onClick={() => onChange({ downloadMode: "mute" as DownloadMode })}
            >
              <VolumeX size={13} />
              <span>{t.modeMute}</span>
            </button>
          </div>

          {options.downloadMode !== "audio" ? (
            <select
              className="compact-select"
              value={options.videoQuality}
              onChange={(e) => {
                const nextQ = e.target.value as VideoQuality;
                const autoVp9 =
                  (nextQ === "2160" || nextQ === "1440" || nextQ === "max") &&
                  options.youtubeVideoCodec === "h264";
                onChange({
                  videoQuality: nextQ,
                  ...(autoVp9 ? { youtubeVideoCodec: "vp9" as YoutubeCodec } : {}),
                });
              }}
            >
              <option value="max">{t.qualityMax}</option>
              <option value="2160">2160p (4K)</option>
              <option value="1440">1440p (2K)</option>
              <option value="1080">1080p (FHD)</option>
              <option value="720">720p (HD)</option>
              <option value="480">480p</option>
              <option value="360">360p</option>
            </select>
          ) : (
            <select
              className="compact-select"
              value={options.audioFormat}
              onChange={(e) =>
                onChange({ audioFormat: e.target.value as AudioFormat })
              }
            >
              <option value="mp3">MP3 ({options.audioBitrate}k)</option>
              <option value="best">Best (Raw)</option>
              <option value="wav">WAV</option>
              <option value="opus">OPUS</option>
            </select>
          )}

          {detectedPlatform === "youtube" && options.downloadMode !== "audio" && (
            <select
              className="compact-select"
              value={options.youtubeVideoCodec || "h264"}
              onChange={(e) =>
                onChange({ youtubeVideoCodec: e.target.value as YoutubeCodec })
              }
            >
              <option value="h264">H.264 (Edit)</option>
              <option value="vp9">VP9 (4K)</option>
              <option value="av1">AV1</option>
            </select>
          )}

          {detectedPlatform === "tiktok" && (
            <label className="compact-check">
              <input
                type="checkbox"
                checked={!!options.allowH265}
                onChange={(e) => onChange({ allowH265: e.target.checked })}
              />
              <span>H.265</span>
            </label>
          )}

          {isPlaylistUrl && (
            <label className="compact-check" title={t.playlistTooltip}>
              <input
                type="checkbox"
                checked={!!options.downloadPlaylist}
                onChange={(e) => onChange({ downloadPlaylist: e.target.checked })}
              />
              <ListVideo size={13} />
              <span>{t.playlistToggle}</span>
            </label>
          )}

          {/* Time Range Clip Trimmer Toggle Button */}
          <button
            type="button"
            className={`clip-toggle-btn ${
              hasClipRange || showClipInputs ? "clip-toggle-active" : ""
            }`}
            onClick={() => setShowClipInputs((prev) => !prev)}
            title={t.clipHint}
          >
            <Scissors size={13} />
            <span>
              {hasClipRange
                ? `${options.clipStart || "00:00"} → ${options.clipEnd || "End"}`
                : t.clipBtn}
            </span>
          </button>

          <button
            type="button"
            className="btn-link-sm"
            onClick={onOpenPreferences}
            title={t.customizeTooltip}
          >
            <Sliders size={13} />
            <span>{t.customizeBtn}</span>
          </button>
        </div>
      </div>

      {/* Expandable 1-line Clip Range Bar (Only shown when user clicks "قص جزء / Trim Clip") */}
      {(showClipInputs || hasClipRange) && (
        <div className="clip-range-bar">
          <span className="clip-range-label">
            <Scissors size={13} />
            <span>{t.clipBtn}:</span>
          </span>
          <input
            type="text"
            dir="ltr"
            className="clip-time-input"
            placeholder={t.clipFromPlaceholder}
            value={options.clipStart || ""}
            onChange={(e) => onChange({ clipStart: e.target.value })}
          />
          <span className="clip-arrow">→</span>
          <input
            type="text"
            dir="ltr"
            className="clip-time-input"
            placeholder={t.clipToPlaceholder}
            value={options.clipEnd || ""}
            onChange={(e) => onChange({ clipEnd: e.target.value })}
          />
          <span className="clip-range-hint">{t.clipHint}</span>
          <button
            type="button"
            className="clip-clear-btn"
            onClick={handleClearClip}
            title={t.clipClearTooltip}
          >
            <X size={13} />
          </button>
        </div>
      )}
    </div>
  );
};

interface PreferencesViewProps {
  lang: AppLanguage;
  settings: UserSettings;
  options: MediaDownloadOptions;
  toolchainStatus: ToolchainStatus;
  engineUpdating: boolean;
  onUpdateEngine: () => Promise<void>;
  onSaveAll: (
    newSettings: UserSettings,
    newOptions: Partial<MediaDownloadOptions>
  ) => Promise<void>;
  onCancel: () => void;
}

export const PreferencesView: React.FC<PreferencesViewProps> = ({
  lang,
  settings,
  options,
  toolchainStatus,
  engineUpdating,
  onUpdateEngine,
  onSaveAll,
  onCancel,
}) => {
  const t = TRANSLATIONS[lang];
  const [localSettings, setLocalSettings] = React.useState<UserSettings>(settings);
  const [filenameStyle, setFilenameStyle] = React.useState<FilenameStyle>(
    options.filenameStyle || "pretty"
  );
  const [subtitleLang, setSubtitleLang] = React.useState<string>(
    options.subtitleLang || "none"
  );
  const [savedNotice, setSavedNotice] = React.useState<boolean>(false);
  const [engineFeedback, setEngineFeedback] = React.useState<string | null>(null);

  React.useEffect(() => {
    setLocalSettings(settings);
  }, [settings]);

  const handleTriggerUpdate = async () => {
    setEngineFeedback(null);
    try {
      await onUpdateEngine();
      setEngineFeedback(t.engineUpdatedMsg);
      setTimeout(() => setEngineFeedback(null), 3500);
    } catch (err: unknown) {
      setEngineFeedback(err instanceof Error ? err.message : String(err));
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    await onSaveAll(localSettings, {
      videoQuality: localSettings.defaultQuality,
      youtubeVideoCodec: localSettings.defaultYoutubeCodec,
      youtubeVideoContainer: localSettings.defaultYoutubeContainer,
      audioFormat: localSettings.defaultAudioFormat,
      audioBitrate: localSettings.defaultAudioBitrate,
      allowH265: localSettings.allowH265,
      convertGif: localSettings.convertGif,
      disableMetadata: localSettings.disableMetadata,
      filenameStyle,
      subtitleLang: subtitleLang === "none" ? undefined : subtitleLang,
    });
    setSavedNotice(true);
    setTimeout(() => setSavedNotice(false), 2000);
  };

  return (
    <form className="prefs-page" onSubmit={handleSubmit}>
      <div className="prefs-header">
        <div>
          <h2>{t.prefsTitle}</h2>
          <p>{t.prefsSubtitle}</p>
        </div>
        <div className="prefs-header-actions">
          {savedNotice && <span className="saved-pill">{t.savedNotice}</span>}
          <button type="button" className="btn-secondary" onClick={onCancel}>
            {t.backToWorkspace}
          </button>
          <button type="submit" className="btn-primary">
            <Save size={15} />
            <span>{t.savePrefsBtn}</span>
          </button>
        </div>
      </div>

      <div className="prefs-grid">
        {/* Card 1: Storage, Sessions & Files */}
        <div className="prefs-card">
          <h3>
            <FolderCog size={16} />
            <span>{t.cardStorageTitle}</span>
          </h3>

          <div className="field-group">
            <label className="field-label">{t.downloadDirLabel}</label>
            <input
              type="text"
              dir="ltr"
              className="field-input"
              value={localSettings.downloadDir}
              onChange={(e) =>
                setLocalSettings({ ...localSettings, downloadDir: e.target.value })
              }
            />
          </div>

          <div className="field-group">
            <label className="field-label">{t.filenameStyleLabel}</label>
            <select
              className="field-select"
              value={filenameStyle}
              onChange={(e) => setFilenameStyle(e.target.value as FilenameStyle)}
            >
              <option value="pretty">Pretty (Title - Channel + Resolution)</option>
              <option value="basic">Basic (Title + Resolution)</option>
              <option value="classic">Classic (Platform + Video ID)</option>
              <option value="nerdy">Nerdy (Title + ID + Resolution + Codec)</option>
            </select>
          </div>

          <div className="field-group">
            <label className="field-label">{t.browserCookiesLabel}</label>
            <select
              className="field-select"
              value={localSettings.browserCookies || "none"}
              onChange={(e) =>
                setLocalSettings({
                  ...localSettings,
                  browserCookies: e.target.value as BrowserCookiesSource,
                })
              }
            >
              <option value="none">{t.browserCookiesNone}</option>
              <option value="chrome">Google Chrome</option>
              <option value="edge">Microsoft Edge</option>
              <option value="firefox">Mozilla Firefox</option>
              <option value="brave">Brave Browser</option>
            </select>
          </div>

          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={localSettings.organizeByPlatform}
              onChange={(e) =>
                setLocalSettings({
                  ...localSettings,
                  organizeByPlatform: e.target.checked,
                })
              }
            />
            <span>{t.organizeByPlatformLabel}</span>
          </label>
        </div>

        {/* Card 2: Video & Subtitle Defaults */}
        <div className="prefs-card">
          <h3>
            <Film size={16} />
            <span>{t.cardVideoTitle}</span>
          </h3>

          <div className="field-group">
            <label className="field-label">{t.defaultQualityLabel}</label>
            <select
              className="field-select"
              value={localSettings.defaultQuality}
              onChange={(e) =>
                setLocalSettings({
                  ...localSettings,
                  defaultQuality: e.target.value as VideoQuality,
                })
              }
            >
              <option value="max">{t.qualityMax}</option>
              <option value="2160">2160p (4K)</option>
              <option value="1440">1440p (2K)</option>
              <option value="1080">1080p (Full HD)</option>
              <option value="720">720p (HD)</option>
              <option value="480">480p</option>
            </select>
          </div>

          <div className="field-group">
            <label className="field-label">{t.defaultCodecLabel}</label>
            <select
              className="field-select"
              value={localSettings.defaultYoutubeCodec}
              onChange={(e) =>
                setLocalSettings({
                  ...localSettings,
                  defaultYoutubeCodec: e.target.value as YoutubeCodec,
                })
              }
            >
              <option value="h264">H.264 (Premiere / CapCut / DaVinci)</option>
              <option value="vp9">VP9 (2K / 4K HDR)</option>
              <option value="av1">AV1</option>
            </select>
          </div>

          <div className="field-group">
            <label className="field-label">{t.containerAndSubsLabel}</label>
            <div className="split-row">
              <select
                className="field-select"
                value={localSettings.defaultYoutubeContainer}
                onChange={(e) =>
                  setLocalSettings({
                    ...localSettings,
                    defaultYoutubeContainer: e.target.value as YoutubeContainer,
                  })
                }
              >
                <option value="mp4">MP4</option>
                <option value="mkv">MKV</option>
                <option value="webm">WEBM</option>
                <option value="auto">Auto</option>
              </select>

              <select
                className="field-select"
                value={subtitleLang}
                onChange={(e) => setSubtitleLang(e.target.value)}
              >
                <option value="none">{t.subsNone}</option>
                <option value="ar">{t.subsAr}</option>
                <option value="en">{t.subsEn}</option>
              </select>
            </div>
          </div>
        </div>

        {/* Card 3: Audio, TikTok & Engine Maintenance */}
        <div className="prefs-card">
          <h3>
            <Music size={16} />
            <span>{t.cardAudioAndSocialTitle}</span>
          </h3>

          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={localSettings.allowH265}
              onChange={(e) =>
                setLocalSettings({
                  ...localSettings,
                  allowH265: e.target.checked,
                })
              }
            />
            <span>{t.tiktokH265Label}</span>
          </label>

          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={localSettings.convertGif}
              onChange={(e) =>
                setLocalSettings({
                  ...localSettings,
                  convertGif: e.target.checked,
                })
              }
            />
            <span>{t.twitterGifLabel}</span>
          </label>

          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={localSettings.disableMetadata}
              onChange={(e) =>
                setLocalSettings({
                  ...localSettings,
                  disableMetadata: e.target.checked,
                })
              }
            />
            <span>{t.disableMetadataLabel}</span>
          </label>

          <div className="field-group">
            <label className="field-label">{t.audioFormatAndBitrateLabel}</label>
            <div className="split-row">
              <select
                className="field-select"
                value={localSettings.defaultAudioFormat}
                onChange={(e) =>
                  setLocalSettings({
                    ...localSettings,
                    defaultAudioFormat: e.target.value as AudioFormat,
                  })
                }
              >
                <option value="mp3">MP3</option>
                <option value="best">Best (Raw)</option>
                <option value="wav">WAV</option>
                <option value="opus">OPUS</option>
              </select>

              <select
                className="field-select"
                value={localSettings.defaultAudioBitrate}
                onChange={(e) =>
                  setLocalSettings({
                    ...localSettings,
                    defaultAudioBitrate: e.target.value as AudioBitrate,
                  })
                }
              >
                <option value="320">{"\u2066320 kbps\u2069"}</option>
                <option value="256">{"\u2066256 kbps\u2069"}</option>
                <option value="128">{"\u2066128 kbps\u2069"}</option>
              </select>
            </div>
          </div>

          <div className="ytdlp-status-row">
            <div className="ytdlp-status-meta">
              <span
                className={`ytdlp-dot ${
                  toolchainStatus.ytdlpInstalled ? "ytdlp-dot-ok" : "ytdlp-dot-pending"
                }`}
              />
              <span>
                {toolchainStatus.ytdlpInstalled
                  ? `yt-dlp v${toolchainStatus.ytdlpVersion || "latest"}${
                      toolchainStatus.ffmpegInstalled ? " • FFmpeg ✓" : ""
                    }${
                      toolchainStatus.jsRuntimeName
                        ? ` • JS (${toolchainStatus.jsRuntimeName})`
                        : ""
                    }`
                  : t.engineAutoInstall}
              </span>
            </div>
            <button
              type="button"
              className="btn-action-sm"
              disabled={engineUpdating}
              onClick={handleTriggerUpdate}
            >
              {engineUpdating ? (
                <Loader2 size={13} className="spin" />
              ) : (
                <RefreshCw size={13} />
              )}
              <span>{engineUpdating ? t.engineUpdating : t.engineUpdateBtn}</span>
            </button>
          </div>
          {engineFeedback && <span className="hint-text">{engineFeedback}</span>}
          {toolchainStatus.ytdlpPath && (
            <span className="hint-text" dir="ltr">
              {toolchainStatus.ytdlpPath}
            </span>
          )}
        </div>
      </div>
    </form>
  );
};
