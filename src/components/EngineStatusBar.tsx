import React from "react";
import {
  Download,
  FolderOpen,
  Globe,
  Info,
  RefreshCw,
  SlidersHorizontal,
} from "lucide-react";
import { AppLanguage, ToolchainStatus } from "../types/media";
import { TRANSLATIONS } from "../lib/i18n";

export type AppViewMode = "workspace" | "preferences" | "about";

interface EngineStatusBarProps {
  status: ToolchainStatus;
  loading: boolean;
  lang: AppLanguage;
  activeView: AppViewMode;
  onChangeView: (view: AppViewMode) => void;
  onToggleLanguage: () => void;
  onUpdateEngine: () => void;
  onOpenDownloads: () => void;
}

export const EngineStatusBar: React.FC<EngineStatusBarProps> = ({
  status,
  loading,
  lang,
  activeView,
  onChangeView,
  onToggleLanguage,
  onUpdateEngine,
  onOpenDownloads,
}) => {
  const t = TRANSLATIONS[lang];

  return (
    <header className="topbar-compact">
      <div className="topbar-right">
        <div className="brand-compact">
          <div className="brand-logo-sm">M</div>
          <div className="brand-text-wrap">
            <span className="brand-name">MediaVault</span>
            <span className="brand-author">{t.brandSubtitle}</span>
          </div>
        </div>

        <nav className="nav-tabs">
          <button
            type="button"
            className={`nav-tab ${activeView === "workspace" ? "nav-tab-active" : ""}`}
            onClick={() => onChangeView("workspace")}
          >
            <Download size={15} />
            <span>{t.navWorkspace}</span>
          </button>
          <button
            type="button"
            className={`nav-tab ${activeView === "preferences" ? "nav-tab-active" : ""}`}
            onClick={() => onChangeView("preferences")}
          >
            <SlidersHorizontal size={15} />
            <span>{t.navPreferences}</span>
          </button>
          <button
            type="button"
            className={`nav-tab ${activeView === "about" ? "nav-tab-active" : ""}`}
            onClick={() => onChangeView("about")}
          >
            <Info size={15} />
            <span>{t.navAbout}</span>
          </button>
        </nav>
      </div>

      <div className="topbar-left">
        <button
          type="button"
          className={`engine-badge ${
            loading
              ? "engine-badge-warn"
              : status.ytdlpInstalled
              ? "engine-badge-ok"
              : "engine-badge-warn"
          }`}
          onClick={onUpdateEngine}
          disabled={loading}
          title={
            status.ytdlpInstalled
              ? `yt-dlp ${status.ytdlpVersion ? `v${status.ytdlpVersion}` : ""}${
                  status.ffmpegInstalled ? " • FFmpeg" : ""
                }\n${t.engineUpdateTooltip}`
              : t.engineUpdateTooltip
          }
        >
          <span className="status-dot" />
          <span>
            {loading
              ? t.engineUpdating
              : status.ytdlpInstalled
              ? t.engineUpdated
              : t.engineAutoInstall}
          </span>
          <RefreshCw size={13} className={loading ? "spin" : ""} />
        </button>

        <button
          type="button"
          className="subtle-btn"
          onClick={onToggleLanguage}
          title={lang === "ar" ? "Switch to English" : "التبديل إلى العربية"}
        >
          <Globe size={14} />
          <span>{lang === "ar" ? "EN" : "عربي"}</span>
        </button>

        <button
          type="button"
          className="subtle-btn"
          onClick={onOpenDownloads}
          title={t.openFolderTooltip}
        >
          <FolderOpen size={15} />
          <span>{t.openFolderBtn}</span>
        </button>
      </div>
    </header>
  );
};
