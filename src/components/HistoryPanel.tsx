import React, { useState } from "react";
import {
  Copy,
  FolderOpen,
  History,
  Play,
  Search,
  Trash2,
} from "lucide-react";
import { AppLanguage, HistoryEntry, SupportedPlatform } from "../types/media";
import {
  formatBytes,
  getPlatformDisplayName,
  PLATFORM_DESCRIPTORS,
} from "../lib/platform";
import { TRANSLATIONS } from "../lib/i18n";

interface HistoryPanelProps {
  lang: AppLanguage;
  history: HistoryEntry[];
  onOpenFile: (filePath: string) => void;
  onOpenInFolder: (filePath: string) => void;
  onRemoveItem: (id: string) => void;
  onClearAll: () => void;
}

export const HistoryPanel: React.FC<HistoryPanelProps> = ({
  lang,
  history,
  onOpenFile,
  onOpenInFolder,
  onRemoveItem,
  onClearAll,
}) => {
  const t = TRANSLATIONS[lang];
  const [filterPlatform, setFilterPlatform] = useState<SupportedPlatform | "all">("all");
  const [searchQuery, setSearchQuery] = useState("");

  const filtered = history.filter((item) => {
    if (filterPlatform !== "all" && item.platform !== filterPlatform) {
      return false;
    }
    if (searchQuery.trim()) {
      const q = searchQuery.toLowerCase();
      return (
        item.filename.toLowerCase().includes(q) ||
        item.sourceUrl.toLowerCase().includes(q)
      );
    }
    return true;
  });

  const copyLink = (url: string) => {
    navigator.clipboard?.writeText(url);
  };

  return (
    <section className="history-section">
      <div className="section-header-row">
        <div className="section-title-group">
          <History size={16} className="accent-icon" />
          <h3>
            {t.historyTitle} ({history.length})
          </h3>
        </div>

        <div className="history-controls">
          <div className="search-input-wrap">
            <Search size={14} />
            <input
              type="text"
              placeholder={t.searchPlaceholder}
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
            />
          </div>

          <div className="filter-pills">
            {(["all", "youtube", "tiktok", "instagram", "twitter"] as const).map((f) => (
              <button
                key={f}
                type="button"
                className={`filter-pill ${filterPlatform === f ? "filter-pill-active" : ""}`}
                onClick={() => setFilterPlatform(f)}
              >
                {f === "all" ? t.filterAll : getPlatformDisplayName(f, lang)}
              </button>
            ))}
          </div>

          {history.length > 0 && (
            <button
              type="button"
              className="btn-text-danger"
              onClick={onClearAll}
            >
              <Trash2 size={14} />
              <span>{t.clearHistoryBtn}</span>
            </button>
          )}
        </div>
      </div>

      {filtered.length === 0 ? (
        <div className="empty-history">
          <p>{history.length === 0 ? t.emptyHistoryInitial : t.emptyHistoryFiltered}</p>
        </div>
      ) : (
        <div className="history-list">
          {filtered.map((entry) => {
            const pInfo = PLATFORM_DESCRIPTORS[entry.platform] || PLATFORM_DESCRIPTORS.other;
            const dateStr = new Date(entry.timestamp * 1000).toLocaleString(
              lang === "ar" ? "ar-EG" : "en-US",
              {
                dateStyle: "short",
                timeStyle: "short",
              }
            );

            return (
              <div key={entry.id} className="history-row">
                <div className="history-main">
                  <span className={`platform-badge ${pInfo.badgeColor}`}>
                    {getPlatformDisplayName(entry.platform, lang)}
                  </span>
                  <div className="history-info">
                    <span className="history-filename" title={entry.filePath}>
                      {entry.filename}
                    </span>
                    <div className="history-submeta">
                      <span>{formatBytes(entry.sizeBytes)}</span>
                      <span>•</span>
                      <span>
                        {entry.mode === "audio" ? t.modeAudio : `${entry.quality}p`}
                      </span>
                      <span>•</span>
                      <span>{dateStr}</span>
                    </div>
                  </div>
                </div>

                <div className="history-actions">
                  <button
                    type="button"
                    className="btn-action-sm"
                    onClick={() => onOpenFile(entry.filePath)}
                  >
                    <Play size={14} />
                    <span>{t.playBtn}</span>
                  </button>
                  <button
                    type="button"
                    className="btn-action-sm"
                    onClick={() => onOpenInFolder(entry.filePath)}
                  >
                    <FolderOpen size={14} />
                    <span>{t.folderBtn}</span>
                  </button>
                  <button
                    type="button"
                    className="btn-icon-only"
                    onClick={() => copyLink(entry.sourceUrl)}
                    title={t.copyUrlTooltip}
                  >
                    <Copy size={14} />
                  </button>
                  <button
                    type="button"
                    className="btn-icon-only"
                    onClick={() => onRemoveItem(entry.id)}
                    title={t.deleteHistoryTooltip}
                  >
                    <Trash2 size={14} />
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </section>
  );
};
