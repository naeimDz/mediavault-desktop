import React from "react";
import { ArrowUpCircle, X } from "lucide-react";
import { AppLanguage } from "../types/media";
import { AppUpdateInfo } from "../lib/api";
import { TRANSLATIONS } from "../lib/i18n";

interface UpdateBannerProps {
  lang: AppLanguage;
  info: AppUpdateInfo;
  onUpdate: () => void;
  onDismiss: () => void;
}

export const UpdateBanner: React.FC<UpdateBannerProps> = ({
  lang,
  info,
  onUpdate,
  onDismiss,
}) => {
  const t = TRANSLATIONS[lang];

  return (
    <div className="update-banner" role="status">
      <ArrowUpCircle size={16} className="update-banner-icon" />
      <span className="update-banner-text">
        {t.updateAvailable}
        <span className="update-banner-version" dir="ltr">
          v{info.currentVersion} → v{info.latestVersion}
        </span>
      </span>
      <button type="button" className="update-banner-btn" onClick={onUpdate}>
        {t.updateNowBtn}
      </button>
      <button
        type="button"
        className="update-banner-close"
        onClick={onDismiss}
        title={t.updateDismissTooltip}
        aria-label={t.updateDismissTooltip}
      >
        <X size={14} />
      </button>
    </div>
  );
};
