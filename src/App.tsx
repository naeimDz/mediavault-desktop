import React, { useEffect, useMemo, useState } from "react";
import {
  AlertTriangle,
  ClipboardPaste,
  Download,
  Layers,
  Loader2,
  X,
} from "lucide-react";
import {
  ActiveQueueItem,
  HistoryEntry,
  MediaDownloadOptions,
  SupportedPlatform,
  ToolchainStatus,
  UserSettings,
} from "./types/media";
import {
  cleanMediaUrl,
  detectPlatform,
  extractValidUrls,
  getPlatformDisplayName,
  PLATFORM_DESCRIPTORS,
} from "./lib/platform";
import { DownloadPreset } from "./lib/presets";
import { TRANSLATIONS } from "./lib/i18n";
import {
  AppUpdateInfo,
  autoUpdateEngineIfStale,
  cancelDownload,
  checkAppUpdate,
  clearDownloadHistory,
  downloadMedia,
  getAppState,
  getEngineStatus,
  onDownloadProgress,
  openDownloadFolder,
  openFileDirect,
  openFileInFolder,
  openReleasesPage,
  removeHistoryItem,
  updateEngine,
  updateUserSettings,
} from "./lib/api";
import { AppViewMode, EngineStatusBar } from "./components/EngineStatusBar";
import { UpdateBanner } from "./components/UpdateBanner";
import { PreferencesView, QuickToolbar } from "./components/PlatformOptions";
import { ActiveQueue } from "./components/ActiveQueue";
import { HistoryPanel } from "./components/HistoryPanel";
import { AboutView } from "./components/AboutView";

export const App: React.FC = () => {
  const [activeView, setActiveView] = useState<AppViewMode>("workspace");

  const [toolchainStatus, setToolchainStatus] = useState<ToolchainStatus>({
    ready: false,
    ytdlpInstalled: false,
    ytdlpVersion: null,
    ytdlpPath: null,
    ffmpegInstalled: false,
    ffmpegPath: null,
    jsRuntimeName: null,
    jsRuntimePath: null,
    error: null,
  });
  const [engineLoading, setEngineLoading] = useState<boolean>(true);

  const [inputText, setInputText] = useState<string>("");
  const [batchMode, setBatchMode] = useState<boolean>(false);
  const [isSubmitting, setIsSubmitting] = useState<boolean>(false);
  const [bannerError, setBannerError] = useState<string | null>(null);

  const [activePresetId, setActivePresetId] = useState<string | null>(
    "editing-pro"
  );

  const [options, setOptions] = useState<MediaDownloadOptions>({
    downloadMode: "auto",
    videoQuality: "1080",
    audioFormat: "mp3",
    audioBitrate: "320",
    filenameStyle: "pretty",
    youtubeVideoCodec: "h264",
    youtubeVideoContainer: "mp4",
    allowH265: false,
    convertGif: true,
    disableMetadata: false,
    clipStart: "",
    clipEnd: "",
    downloadPlaylist: false,
  });

  const [queue, setQueue] = useState<ActiveQueueItem[]>([]);
  const [appUpdate, setAppUpdate] = useState<AppUpdateInfo | null>(null);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [settings, setSettings] = useState<UserSettings>({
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
  });

  const lang = settings.language || "ar";
  const t = TRANSLATIONS[lang];

  useEffect(() => {
    document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
    document.documentElement.lang = lang;
  }, [lang]);

  const parsedUrls = useMemo(() => extractValidUrls(inputText), [inputText]);
  const detectedPlatform = useMemo<SupportedPlatform>(() => {
    if (parsedUrls.length === 0) return "other";
    return detectPlatform(parsedUrls[0]);
  }, [parsedUrls]);

  const isPlaylistUrl = useMemo<boolean>(() => {
    if (parsedUrls.length === 0) return false;
    return /[?&]list=/i.test(parsedUrls[0]);
  }, [parsedUrls]);

  useEffect(() => {
    let unlisten: (() => void) | null = null;

    const init = async () => {
      try {
        const state = await getAppState();
        const rawDir = state.settings.downloadDir || "Downloads/MediaVault";
        const sanitizedDir = rawDir.replace(/CobaltStudio/gi, "MediaVault");
        const loadedSettings: UserSettings = {
          ...state.settings,
          downloadDir: sanitizedDir,
          browserCookies: state.settings.browserCookies || "none",
          language: state.settings.language || "ar",
        };
        if (rawDir !== sanitizedDir) {
          updateUserSettings(loadedSettings).catch(() => {});
        }
        setSettings(loadedSettings);
        setHistory(state.history);
        setOptions((prev) => ({
          ...prev,
          videoQuality: loadedSettings.defaultQuality,
          youtubeVideoCodec: loadedSettings.defaultYoutubeCodec,
          youtubeVideoContainer: loadedSettings.defaultYoutubeContainer,
          audioFormat: loadedSettings.defaultAudioFormat,
          audioBitrate: loadedSettings.defaultAudioBitrate,
          allowH265: loadedSettings.allowH265,
          convertGif: loadedSettings.convertGif ?? true,
          disableMetadata: loadedSettings.disableMetadata ?? false,
        }));
      } catch {
        // use defaults
      }

      setEngineLoading(true);
      try {
        const status = await getEngineStatus();
        setToolchainStatus(status);
        // Silent background check (every 48h) so yt-dlp stays fresh for non-technical users
        autoUpdateEngineIfStale()
          .then((updated) => {
            if (updated) setToolchainStatus(updated);
          })
          .catch(() => { });
      } finally {
        setEngineLoading(false);
      }

      // Non-blocking: tell the user when a newer MediaVault release exists
      checkAppUpdate().then((info) => {
        if (info) setAppUpdate(info);
      });

      unlisten = await onDownloadProgress((ev) => {
        setQueue((prev) =>
          prev.map((item) =>
            item.jobId === ev.jobId
              ? {
                ...item,
                status: ev.status,
                stage: ev.stage ?? null,
                downloadedBytes: ev.downloadedBytes,
                totalBytes: ev.totalBytes,
                speedBps: ev.speedBps,
                filePath: ev.filePath,
                filename: ev.filename || item.filename,
                error: ev.error,
              }
              : item
          )
        );
      });
    };

    init();

    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const handleToggleLanguage = async () => {
    const nextLang = lang === "ar" ? "en" : "ar";
    const updated: UserSettings = { ...settings, language: nextLang };
    setSettings(updated);
    try {
      await updateUserSettings(updated);
    } catch {
      // ignore
    }
  };

  const handleUpdateEngine = async () => {
    setEngineLoading(true);
    setBannerError(null);
    try {
      const st = await updateEngine();
      setToolchainStatus(st);
    } catch (err: unknown) {
      setBannerError(err instanceof Error ? err.message : String(err));
    } finally {
      setEngineLoading(false);
    }
  };

  const handleApplyPreset = (preset: DownloadPreset) => {
    setActivePresetId(preset.id);
    setOptions((prev) => ({
      ...prev,
      ...preset.config,
    }));
  };

  const handleUpdateOptions = (updated: Partial<MediaDownloadOptions>) => {
    setActivePresetId(null);
    setOptions((prev) => ({ ...prev, ...updated }));
  };

  const handlePasteFromClipboard = async () => {
    try {
      const text = await navigator.clipboard.readText();
      if (text && text.trim()) {
        const urls = extractValidUrls(text);
        const cleanedText = urls.length > 0 ? urls.join("\n") : cleanMediaUrl(text);
        setInputText((prev) =>
          batchMode && prev.trim()
            ? `${prev.trim()}\n${cleanedText}`
            : cleanedText
        );
        setBannerError(null);
      }
    } catch {
      setBannerError(t.clipboardError);
    }
  };

  // Cobalt Web Gem: Global Ctrl+V anywhere in the window automatically catches & cleans pasted media links
  useEffect(() => {
    const onGlobalPaste = (e: ClipboardEvent) => {
      if (activeView !== "workspace") return;
      const target = e.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.isContentEditable)
      ) {
        return;
      }

      const raw = e.clipboardData?.getData("text");
      if (!raw || !raw.trim()) return;
      const urls = extractValidUrls(raw);
      if (urls.length === 0) return;

      e.preventDefault();
      if (urls.length > 1) {
        setBatchMode(true);
      }
      const cleaned = urls.join("\n");
      setInputText((prev) =>
        batchMode && prev.trim() ? `${prev.trim()}\n${cleaned}` : cleaned
      );
      setBannerError(null);
    };

    window.addEventListener("paste", onGlobalPaste);
    return () => window.removeEventListener("paste", onGlobalPaste);
  }, [activeView, batchMode]);

  const handleDropUrl = (e: React.DragEvent) => {
    e.preventDefault();
    const dropped =
      e.dataTransfer.getData("text/uri-list") ||
      e.dataTransfer.getData("text/plain");
    if (!dropped || !dropped.trim()) return;
    const urls = extractValidUrls(dropped);
    if (urls.length === 0) return;
    if (urls.length > 1) {
      setBatchMode(true);
    }
    const cleaned = urls.join("\n");
    setInputText((prev) =>
      batchMode && prev.trim() ? `${prev.trim()}\n${cleaned}` : cleaned
    );
    setBannerError(null);
  };

  const processSingleUrl = async (targetUrl: string) => {
    const platform = detectPlatform(targetUrl);
    const jobId = `job_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`;

    const hasClip =
      Boolean(options.clipStart && options.clipStart.trim()) ||
      Boolean(options.clipEnd && options.clipEnd.trim());
    const clipRangeLabel = hasClip
      ? `${options.clipStart?.trim() || "00:00"} → ${options.clipEnd?.trim() || "End"}`
      : undefined;

    const platformName = getPlatformDisplayName(platform, lang);
    const newItem: ActiveQueueItem = {
      jobId,
      sourceUrl: targetUrl,
      platform,
      filename:
        lang === "ar"
          ? `جاري استخراج ${platformName}...`
          : `Extracting ${platformName}...`,
      mode: options.downloadMode,
      quality: options.videoQuality,
      clipRange: clipRangeLabel,
      status: "resolving",
      downloadedBytes: 0,
      totalBytes: null,
      speedBps: 0,
      filePath: null,
      error: null,
      createdAt: Date.now(),
    };

    setQueue((prev) => [newItem, ...prev]);

    try {
      await downloadMedia({
        jobId,
        url: targetUrl,
        platform,
        ...options,
        uiLang: lang,
        browserCookies:
          settings.browserCookies !== "none"
            ? settings.browserCookies
            : undefined,
      });

      const updatedState = await getAppState();
      setHistory(updatedState.history);
      setQueue((prev) => prev.filter((q) => q.jobId !== jobId));

      if (!toolchainStatus.ytdlpInstalled) {
        getEngineStatus()
          .then((st) => setToolchainStatus(st))
          .catch(() => { });
      }
    } catch (err: unknown) {
      const msg = err instanceof Error ? err.message : String(err);
      setQueue((prev) =>
        prev.map((q) =>
          q.jobId === jobId && q.status !== "cancelled"
            ? {
              ...q,
              status: "error",
              filename:
                q.filename.startsWith("جاري استخراج") ||
                  q.filename.startsWith("Extracting")
                  ? targetUrl
                  : q.filename,
              error: msg,
            }
            : q
        )
      );
    }
  };

  const handleStartDownload = async (e?: React.FormEvent) => {
    if (e) e.preventDefault();
    setBannerError(null);

    if (parsedUrls.length === 0) {
      setBannerError(t.invalidUrlError);
      return;
    }

    setIsSubmitting(true);
    try {
      const urlsToProcess = [...parsedUrls];
      if (!batchMode) {
        setInputText("");
      }

      for (const url of urlsToProcess) {
        await processSingleUrl(url);
      }
    } finally {
      setIsSubmitting(false);
    }
  };

  const handleRetryItem = async (item: ActiveQueueItem) => {
    setQueue((prev) => prev.filter((q) => q.jobId !== item.jobId));
    await processSingleUrl(item.sourceUrl);
  };

  return (
    <div className="app-shell">
      <EngineStatusBar
        status={toolchainStatus}
        loading={engineLoading}
        lang={lang}
        activeView={activeView}
        onChangeView={setActiveView}
        onToggleLanguage={handleToggleLanguage}
        onUpdateEngine={handleUpdateEngine}
        onOpenDownloads={() => openDownloadFolder()}
      />

      {appUpdate && (
        <UpdateBanner
          lang={lang}
          info={appUpdate}
          onUpdate={() => openReleasesPage()}
          onDismiss={() => setAppUpdate(null)}
        />
      )}

      <main
        className="main-content"
        onDragOver={(e) => e.preventDefault()}
        onDrop={handleDropUrl}
      >
        {activeView === "about" ? (
          <AboutView lang={lang} toolchainStatus={toolchainStatus} />
        ) : activeView === "preferences" ? (
          <PreferencesView
            lang={lang}
            settings={settings}
            options={options}
            toolchainStatus={toolchainStatus}
            engineUpdating={engineLoading}
            onUpdateEngine={handleUpdateEngine}
            onSaveAll={async (newSettings, newOptions) => {
              const saved = await updateUserSettings(newSettings);
              setSettings(saved);
              setOptions((prev) => ({ ...prev, ...newOptions }));
            }}
            onCancel={() => setActiveView("workspace")}
          />
        ) : (
          <>
            {/* Compact Command Box: URL Input + 1-Line Quick Toolbar + Clip Range */}
            <section className="command-box">
              <form onSubmit={handleStartDownload} className="command-form">
                <div className="command-input-row">
                  <div className="input-with-badge">
                    {!batchMode ? (
                      <input
                        type="text"
                        className="url-input-clean"
                        dir="ltr"
                        placeholder={t.inputPlaceholderSingle}
                        value={inputText}
                        onChange={(e) => setInputText(e.target.value)}
                      />
                    ) : (
                      <textarea
                        className="url-textarea-clean"
                        dir="ltr"
                        rows={3}
                        placeholder={t.inputPlaceholderBatch}
                        value={inputText}
                        onChange={(e) => setInputText(e.target.value)}
                      />
                    )}

                    {detectedPlatform !== "other" && (
                      <span
                        className={`detected-chip ${PLATFORM_DESCRIPTORS[detectedPlatform].badgeColor}`}
                      >
                        {getPlatformDisplayName(detectedPlatform, lang)}
                        {parsedUrls.length > 1 ? ` (+${parsedUrls.length - 1})` : ""}
                      </span>
                    )}

                    {inputText.trim() && (
                      <button
                        type="button"
                        className="clear-input-btn"
                        onClick={() => setInputText("")}
                        title={t.clearInputTooltip}
                      >
                        <X size={14} />
                      </button>
                    )}
                  </div>

                  <button
                    type="button"
                    className="btn-secondary"
                    onClick={handlePasteFromClipboard}
                    title={t.pasteTooltip}
                  >
                    <ClipboardPaste size={16} />
                    <span>{t.pasteBtn}</span>
                  </button>

                  <button
                    type="button"
                    className={`btn-secondary ${batchMode ? "btn-batch-active" : ""}`}
                    onClick={() => setBatchMode((b) => !b)}
                    title={t.batchTooltip}
                  >
                    <Layers size={15} />
                    <span>{t.batchBtn}</span>
                  </button>

                  <button
                    type="submit"
                    className="btn-primary"
                    disabled={isSubmitting || parsedUrls.length === 0}
                  >
                    {isSubmitting ? (
                      <>
                        <Loader2 size={16} className="spin" />
                        <span>{t.downloadingBtn}</span>
                      </>
                    ) : (
                      <>
                        <Download size={16} />
                        <span>
                          {parsedUrls.length > 1
                            ? `${t.downloadBtn} (${parsedUrls.length})`
                            : t.downloadBtn}
                        </span>
                      </>
                    )}
                  </button>
                </div>

                {/* Single-row Quick Toolbar + Expandable Clip Range */}
                <QuickToolbar
                  lang={lang}
                  detectedPlatform={detectedPlatform}
                  isPlaylistUrl={isPlaylistUrl}
                  options={options}
                  onChange={handleUpdateOptions}
                  activePresetId={activePresetId}
                  onApplyPreset={handleApplyPreset}
                  onOpenPreferences={() => setActiveView("preferences")}
                />
              </form>

              {bannerError && (
                <div className="error-banner">
                  <AlertTriangle size={15} />
                  <span>{bannerError}</span>
                  <button
                    type="button"
                    className="btn-icon-only"
                    onClick={() => setBannerError(null)}
                  >
                    <X size={14} />
                  </button>
                </div>
              )}
            </section>

            {/* Active Queue (Completed items auto-remove into History) */}
            <ActiveQueue
              lang={lang}
              items={queue}
              ytdlpVersion={toolchainStatus.ytdlpVersion}
              onCancel={(jobId) => cancelDownload(jobId)}
              onRetry={handleRetryItem}
              onRemove={(jobId) =>
                setQueue((prev) => prev.filter((item) => item.jobId !== jobId))
              }
              onClearFinished={() =>
                setQueue((prev) =>
                  prev.filter(
                    (item) =>
                      item.status === "resolving" || item.status === "downloading"
                  )
                )
              }
              onOpenFile={(path) => openFileDirect(path)}
              onOpenInFolder={(path) => openFileInFolder(path)}
            />

            {/* Persistent History */}
            <HistoryPanel
              lang={lang}
              history={history}
              onOpenFile={(path) => openFileDirect(path)}
              onOpenInFolder={(path) => openFileInFolder(path)}
              onRemoveItem={async (id) => {
                await removeHistoryItem(id);
                setHistory((prev) => prev.filter((i) => i.id !== id));
              }}
              onClearAll={async () => {
                await clearDownloadHistory();
                setHistory([]);
              }}
            />
          </>
        )}
      </main>
    </div>
  );
};
