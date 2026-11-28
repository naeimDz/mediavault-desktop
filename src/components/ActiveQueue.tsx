import React, { useState } from "react";
import {
  AlertCircle,
  Check,
  CheckCircle2,
  Copy,
  FolderOpen,
  Loader2,
  Play,
  RotateCcw,
  Scissors,
  Trash2,
  XCircle,
} from "lucide-react";
import { ActiveQueueItem, AppLanguage } from "../types/media";
import {
  formatBytes,
  getPlatformDisplayName,
  PLATFORM_DESCRIPTORS,
} from "../lib/platform";
import { TRANSLATIONS } from "../lib/i18n";

interface ActiveQueueProps {
  lang: AppLanguage;
  items: ActiveQueueItem[];
  ytdlpVersion?: string | null;
  onCancel: (jobId: string) => void;
  onRetry: (item: ActiveQueueItem) => void;
  onRemove: (jobId: string) => void;
  onClearFinished: () => void;
  onOpenFile: (filePath: string) => void;
  onOpenInFolder: (filePath: string) => void;
}

export const ActiveQueue: React.FC<ActiveQueueProps> = ({
  lang,
  items,
  ytdlpVersion,
  onCancel,
  onRetry,
  onRemove,
  onClearFinished,
  onOpenFile,
  onOpenInFolder,
}) => {
  const [copiedId, setCopiedId] = useState<string | null>(null);

  if (items.length === 0) {
    return null;
  }

  const handleCopyErrorReport = async (item: ActiveQueueItem) => {
    const report = [
      "MediaVault Desktop v1.0.0",
      `Engine: yt-dlp ${ytdlpVersion ?? "unknown"}`,
      `Platform: ${item.platform}`,
      `Mode: ${item.mode} (${item.quality})`,
      `Error: ${item.error || "Unknown error"}`,
    ].join(" | ");
    try {
      await navigator.clipboard.writeText(report);
      setCopiedId(item.jobId);
      setTimeout(() => setCopiedId((cur) => (cur === item.jobId ? null : cur)), 2000);
    } catch {
      // ignore clipboard errors
    }
  };

  const t = TRANSLATIONS[lang];
  const hasClearable = items.some(
    (item) =>
      item.status === "error" ||
      item.status === "cancelled" ||
      item.status === "completed"
  );

  return (
    <section className="queue-section">
      <div className="section-header-row">
        <div className="section-title-group">
          <h3>
            {t.queueTitle} ({items.length})
          </h3>
        </div>
        {hasClearable && (
          <button type="button" className="btn-text" onClick={onClearFinished}>
            <Trash2 size={14} />
            <span>{t.clearFinishedBtn}</span>
          </button>
        )}
      </div>

      <div className="queue-list">
        {items.map((item) => {
          const platformInfo = PLATFORM_DESCRIPTORS[item.platform];
          const percent =
            item.totalBytes && item.totalBytes > 0
              ? Math.min(
                  100,
                  Math.round((item.downloadedBytes / item.totalBytes) * 100)
                )
              : item.status === "completed"
              ? 100
              : null;

          const actualResMatch = item.filename.match(/\((\d{3,4}p)\b/i);
          const displayQuality = actualResMatch
            ? actualResMatch[1]
            : item.mode === "audio"
            ? t.modeAudio
            : item.quality === "max"
            ? "Max"
            : `${item.quality}p`;

          return (
            <div key={item.jobId} className={`queue-card queue-${item.status}`}>
              <div className="queue-card-top">
                <div className="queue-title-group">
                  <span className={`platform-badge ${platformInfo.badgeColor}`}>
                    {getPlatformDisplayName(item.platform, lang)}
                  </span>
                  <span className="queue-filename" title={item.filename}>
                    {item.filename}
                  </span>
                  <span className="queue-meta-tag">{displayQuality}</span>
                  {item.clipRange && (
                    <span className="queue-meta-tag clip-badge">
                      <Scissors size={11} />
                      <span>{item.clipRange}</span>
                    </span>
                  )}
                </div>

                <div className="queue-actions">
                  {item.status === "resolving" || item.status === "downloading" ? (
                    <button
                      type="button"
                      className="btn-danger-sm"
                      onClick={() => onCancel(item.jobId)}
                    >
                      <XCircle size={14} />
                      <span>{t.cancelBtn}</span>
                    </button>
                  ) : (
                    <>
                      {(item.status === "error" || item.status === "cancelled") && (
                        <button
                          type="button"
                          className="btn-action-sm"
                          onClick={() => onRetry(item)}
                        >
                          <RotateCcw size={13} />
                          <span>{t.retryBtn}</span>
                        </button>
                      )}
                      {item.status === "error" && (
                        <button
                          type="button"
                          className="btn-action-sm"
                          onClick={() => handleCopyErrorReport(item)}
                        >
                          {copiedId === item.jobId ? (
                            <>
                              <Check size={13} />
                              <span>{t.copiedBtn}</span>
                            </>
                          ) : (
                            <>
                              <Copy size={13} />
                              <span>{t.copyErrorBtn}</span>
                            </>
                          )}
                        </button>
                      )}
                      {item.status === "completed" && item.filePath && (
                        <>
                          <button
                            type="button"
                            className="btn-action-sm"
                            onClick={() => onOpenFile(item.filePath!)}
                          >
                            <Play size={13} />
                            <span>{t.playBtn}</span>
                          </button>
                          <button
                            type="button"
                            className="btn-action-sm"
                            onClick={() => onOpenInFolder(item.filePath!)}
                          >
                            <FolderOpen size={13} />
                            <span>{t.folderBtn}</span>
                          </button>
                        </>
                      )}
                      <button
                        type="button"
                        className="btn-icon-only"
                        onClick={() => onRemove(item.jobId)}
                        title={t.removeTooltip}
                      >
                        <Trash2 size={14} />
                      </button>
                    </>
                  )}
                </div>
              </div>

              <div className="progress-track">
                <div
                  className={`progress-fill ${
                    percent === null && item.status === "downloading"
                      ? "progress-indeterminate"
                      : ""
                  }`}
                  style={{
                    width:
                      percent !== null
                        ? `${percent}%`
                        : item.status === "downloading"
                        ? "65%"
                        : item.status === "error"
                        ? "100%"
                        : "15%",
                  }}
                />
              </div>

              <div className="queue-card-bottom">
                <div className="queue-status-text">
                  {item.status === "resolving" && (
                    <>
                      <Loader2 size={13} className="spin" />
                      <span>{t.statusResolving}</span>
                    </>
                  )}
                  {item.status === "downloading" && (
                    <>
                      <Loader2 size={13} className="spin" />
                      <span>
                        {item.stage === "merging"
                          ? t.statusMerging
                          : item.stage === "processing"
                          ? t.statusProcessing
                          : `${t.statusDownloading} \u2066${formatBytes(item.downloadedBytes)}${
                              item.totalBytes
                                ? ` ${t.statusOf}${formatBytes(item.totalBytes)}`
                                : ""
                            }${percent !== null ? ` (${percent}%)` : ""}\u2069`}
                      </span>
                    </>
                  )}
                  {item.status === "completed" && (
                    <>
                      <CheckCircle2 size={13} className="text-success" />
                      <span>
                        {t.statusCompleted} ({formatBytes(item.downloadedBytes)})
                      </span>
                    </>
                  )}
                  {(item.status === "error" || item.status === "cancelled") && (
                    <>
                      <AlertCircle size={13} className="text-danger" />
                      <span className="text-danger">
                        {item.error || t.statusFailed}
                      </span>
                    </>
                  )}
                </div>

                {item.status === "downloading" && item.speedBps > 0 && (
                  <span className="queue-speed" dir="ltr">
                    {formatBytes(item.speedBps)}/s
                  </span>
                )}
              </div>
            </div>
          );
        })}
      </div>
    </section>
  );
};
