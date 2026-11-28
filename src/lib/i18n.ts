import { AppLanguage } from "../types/media";

export interface UITranslations {
  brandSubtitle: string;
  navWorkspace: string;
  navPreferences: string;
  navAbout: string;
  engineChecking: string;
  engineUpdating: string;
  engineReady: string;
  engineUpdated: string;
  engineAutoInstall: string;
  engineUpdateTooltip: string;
  openFolderBtn: string;
  openFolderTooltip: string;
  inputPlaceholderSingle: string;
  inputPlaceholderBatch: string;
  clearInputTooltip: string;
  pasteBtn: string;
  pasteTooltip: string;
  batchBtn: string;
  batchTooltip: string;
  downloadBtn: string;
  downloadingBtn: string;
  quickPresetLabel: string;
  modeVideo: string;
  modeAudio: string;
  modeMute: string;
  qualityMax: string;
  clipBtn: string;
  clipBtnActive: string;
  clipFromPlaceholder: string;
  clipToPlaceholder: string;
  clipClearTooltip: string;
  clipHint: string;
  playlistToggle: string;
  playlistTooltip: string;
  customizeBtn: string;
  customizeTooltip: string;
  invalidUrlError: string;
  clipboardError: string;
  queueTitle: string;
  clearFinishedBtn: string;
  cancelBtn: string;
  retryBtn: string;
  copyErrorBtn: string;
  copiedBtn: string;
  playBtn: string;
  folderBtn: string;
  removeTooltip: string;
  statusResolving: string;
  statusDownloading: string;
  statusMerging: string;
  statusProcessing: string;
  statusOf: string;
  statusCompleted: string;
  statusFailed: string;
  historyTitle: string;
  searchPlaceholder: string;
  filterAll: string;
  clearHistoryBtn: string;
  emptyHistory: string;
  emptyHistoryInitial: string;
  emptyHistoryFiltered: string;
  copyUrlTooltip: string;
  deleteHistoryTooltip: string;
  prefsTitle: string;
  prefsSubtitle: string;
  savedNotice: string;
  backToWorkspace: string;
  savePrefsBtn: string;
  cardStorageTitle: string;
  downloadDirLabel: string;
  filenameStyleLabel: string;
  organizeByPlatformLabel: string;
  browserCookiesLabel: string;
  browserCookiesNone: string;
  cardVideoTitle: string;
  defaultQualityLabel: string;
  defaultCodecLabel: string;
  containerAndSubsLabel: string;
  subsNone: string;
  subsAr: string;
  subsEn: string;
  cardAudioAndSocialTitle: string;
  tiktokH265Label: string;
  twitterGifLabel: string;
  disableMetadataLabel: string;
  audioFormatAndBitrateLabel: string;
  engineUpdateBtn: string;
  engineUpdatedMsg: string;
  updateAvailable: string;
  updateNowBtn: string;
  updateDismissTooltip: string;
}

export const TRANSLATIONS: Record<AppLanguage, UITranslations> = {
  ar: {
    brandSubtitle: "by Naeim",
    navWorkspace: "التحميل والسجل",
    navPreferences: "الإعدادات الافتراضية",
    navAbout: "حول التطبيق والميزات (+1000 منصة)",
    engineChecking: "جاري الفحص...",
    engineUpdating: "جاري تحديث المحرك...",
    engineReady: "المحرك جاهز",
    engineUpdated: "المحرك محدّث",
    engineAutoInstall: "تجهيز تلقائي عند أول تحميل",
    engineUpdateTooltip: "محرك yt-dlp + FFmpeg المدمج — انقر للتحديث الفوري",
    openFolderBtn: "المجلد",
    openFolderTooltip: "فتح مجلد التنزيلات في Windows Explorer",
    inputPlaceholderSingle:
      "الصق رابط YouTube أو TikTok أو Instagram أو Twitter/X (أو أي موقع من +1000 منصة)...",
    inputPlaceholderBatch: "الصق عدة روابط (رابط في كل سطر)...",
    clearInputTooltip: "مسح الحقل",
    pasteBtn: "لصق",
    pasteTooltip: "لصق مباشر من الحافظة",
    batchBtn: "متعدد",
    batchTooltip: "تبديل وضع التحميل لعدة روابط معاً (رابط في كل سطر)",
    downloadBtn: "تحميل",
    downloadingBtn: "جاري...",
    quickPresetLabel: "قالب سريع:",
    modeVideo: "فيديو",
    modeAudio: "صوت",
    modeMute: "صامت",
    qualityMax: "أعلى دقة (4K/Max)",
    clipBtn: "قص جزء",
    clipBtnActive: "قص مفعل",
    clipFromPlaceholder: "من 00:30",
    clipToPlaceholder: "إلى 01:45",
    clipClearTooltip: "إلغاء قص المقطع وتحميل الفيديو كاملاً",
    clipHint: "اتركه فارغاً لتحميل الفيديو كاملاً",
    playlistToggle: "قائمة كاملة",
    playlistTooltip: "تحميل قائمة التشغيل بالكامل بدلاً من الفيديو الحالي فقط",
    customizeBtn: "تخصيص...",
    customizeTooltip: "تعديل التفضيلات الافتراضية الدائمة",
    invalidUrlError: "أدخل رابطاً صحيحاً من YouTube أو TikTok أو Instagram أو Twitter/X.",
    clipboardError: "تعذر القراءة من الحافظة، استخدم Ctrl+V.",
    queueTitle: "طابور التحميل النشط",
    clearFinishedBtn: "مسح المنتهية",
    cancelBtn: "إلغاء",
    retryBtn: "إعادة المحاولة",
    copyErrorBtn: "نسخ التقرير",
    copiedBtn: "تم النسخ ✓",
    playBtn: "تشغيل",
    folderBtn: "المجلد",
    removeTooltip: "إزالة من القائمة",
    statusResolving: "جاري الاتصال بالمنصة واستخراج مسارات البث...",
    statusDownloading: "جاري التحميل:",
    statusMerging: "جاري دمج الفيديو والصوت عبر FFmpeg...",
    statusProcessing: "جاري معالجة وتحويل الوسائط عبر FFmpeg...",
    statusOf: "من ~",
    statusCompleted: "اكتمل التحميل بنجاح",
    statusFailed: "تعذر إكمال التحميل",
    historyTitle: "سجل التنزيلات المحفوظة",
    searchPlaceholder: "ابحث في اسم الملف أو الرابط...",
    filterAll: "الكل",
    clearHistoryBtn: "مسح السجل",
    emptyHistory: "لا توجد تنزيلات بعد، الصق رابطاً للبدء",
    emptyHistoryInitial: "لا توجد تنزيلات بعد، الصق رابطاً للبدء",
    emptyHistoryFiltered: "لا توجد ملفات محملة تطابق البحث الحالي.",
    copyUrlTooltip: "نسخ الرابط الأصلي",
    deleteHistoryTooltip: "حذف من السجل",
    prefsTitle: "الإعدادات الافتراضية",
    prefsSubtitle:
      "اضبط هذه الخيارات مرة واحدة، وسيقوم MediaVault بتطبيقها تلقائياً على جميع تنزيلاتك القادمة.",
    savedNotice: "✓ تم الحفظ",
    backToWorkspace: "العودة للتحميل",
    savePrefsBtn: "حفظ الإعدادات",
    cardStorageTitle: "التخزين والجلسات وتنظيم الملفات",
    downloadDirLabel: "مجلد الحفظ",
    filenameStyleLabel: "طريقة تسمية الملفات",
    organizeByPlatformLabel:
      "فرز تلقائي في مجلدات فرعية (YouTube / TikTok / Instagram / Twitter)",
    browserCookiesLabel:
      "ربط المتصفح (للمقاطع الخاصة أو المقيدة بالعمر)",
    browserCookiesNone: "بدون ربط (تلقائي — يعمل لأغلب الفيديوهات العامة)",
    cardVideoTitle: "افتراضيات الفيديو والترجمة",
    defaultQualityLabel: "الدقة الافتراضية للفيديو",
    defaultCodecLabel: "توافق الفيديو (YouTube)",
    containerAndSubsLabel: "صيغة الملف والترجمة",
    subsNone: "بدون ترجمة",
    subsAr: "ترجمة عربية",
    subsEn: "ترجمة إنجليزية",
    cardAudioAndSocialTitle: "افتراضيات الصوت و TikTok والمحرك",
    tiktokH265Label:
      "TikTok: أعلى جودة بدون علامة مائية (عطّله لتوافق أسرع مع برامج المونتاج)",
    twitterGifLabel:
      "Twitter / X: تحويل المقاطع الصامتة المتكررة إلى صور GIF عالية الجودة",
    disableMetadataLabel:
      "وضع الخصوصية: مسح بيانات المصدر وتفاصيل التحميل من الملفات",
    audioFormatAndBitrateLabel: "صيغة وجودة الصوت الافتراضية",
    engineUpdateBtn: "تحديث المحرك",
    engineUpdatedMsg: "✓ محرك yt-dlp محدث لأحدث إصدار رسمي.",
    updateAvailable: "يتوفر إصدار جديد من MediaVault",
    updateNowBtn: "تحميل التحديث",
    updateDismissTooltip: "لاحقاً",
  },
  en: {
    brandSubtitle: "by Naeim",
    navWorkspace: "Downloader & History",
    navPreferences: "Default Settings",
    navAbout: "About & Features (1000+ Sites)",
    engineChecking: "Checking...",
    engineUpdating: "Updating engine...",
    engineReady: "Engine Ready",
    engineUpdated: "Engine up to date",
    engineAutoInstall: "Auto-installs on first download",
    engineUpdateTooltip: "Bundled yt-dlp + FFmpeg engine — Click for instant update",
    openFolderBtn: "Folder",
    openFolderTooltip: "Open Downloads folder in Windows Explorer",
    inputPlaceholderSingle:
      "Paste YouTube, TikTok, Instagram, Twitter/X URL (or any of 1000+ supported sites)...",
    inputPlaceholderBatch: "Paste multiple URLs (one URL per line)...",
    clearInputTooltip: "Clear input",
    pasteBtn: "Paste",
    pasteTooltip: "Paste directly from clipboard",
    batchBtn: "Multi",
    batchTooltip: "Toggle multi-link download mode (one URL per line)",
    downloadBtn: "Download",
    downloadingBtn: "Working...",
    quickPresetLabel: "Preset:",
    modeVideo: "Video",
    modeAudio: "Audio",
    modeMute: "Muted",
    qualityMax: "Max (4K/8K)",
    clipBtn: "Trim Clip",
    clipBtnActive: "Clip Active",
    clipFromPlaceholder: "From 00:30",
    clipToPlaceholder: "To 01:45",
    clipClearTooltip: "Clear clip range and download full video",
    clipHint: "Leave empty to download full video",
    playlistToggle: "Full Playlist",
    playlistTooltip: "Download entire playlist instead of single video",
    customizeBtn: "Preferences...",
    customizeTooltip: "Edit permanent default settings",
    invalidUrlError: "Please enter a valid URL from YouTube, TikTok, Instagram, or Twitter/X.",
    clipboardError: "Could not read clipboard. Use Ctrl+V.",
    queueTitle: "Active Download Queue",
    clearFinishedBtn: "Clear Ended",
    cancelBtn: "Cancel",
    retryBtn: "Retry",
    copyErrorBtn: "Copy Report",
    copiedBtn: "Copied ✓",
    playBtn: "Play",
    folderBtn: "Folder",
    removeTooltip: "Remove from queue",
    statusResolving: "Connecting to source & extracting media streams...",
    statusDownloading: "Downloading:",
    statusMerging: "Merging video & audio via FFmpeg...",
    statusProcessing: "Processing & converting media via FFmpeg...",
    statusOf: "of ~",
    statusCompleted: "Download completed",
    statusFailed: "Download failed",
    historyTitle: "Saved Download History",
    searchPlaceholder: "Search filename or URL...",
    filterAll: "All",
    clearHistoryBtn: "Clear History",
    emptyHistory: "No downloads yet. Paste a link to get started.",
    emptyHistoryInitial: "No downloads yet. Paste a link to get started.",
    emptyHistoryFiltered: "No downloaded files match your current search.",
    copyUrlTooltip: "Copy original URL",
    deleteHistoryTooltip: "Remove from history",
    prefsTitle: "Default Settings",
    prefsSubtitle:
      "Configure these defaults once; MediaVault will apply them automatically to future downloads.",
    savedNotice: "✓ Saved",
    backToWorkspace: "Back to Downloader",
    savePrefsBtn: "Save Settings",
    cardStorageTitle: "Storage, Sessions & File Organization",
    downloadDirLabel: "Save Folder",
    filenameStyleLabel: "File Naming Style",
    organizeByPlatformLabel:
      "Auto-sort into platform subfolders (YouTube / TikTok / Instagram / Twitter)",
    browserCookiesLabel:
      "Browser Link (For private or age-restricted media)",
    browserCookiesNone: "No Link (Auto — works for 99% of public videos)",
    cardVideoTitle: "Video & Subtitle Defaults",
    defaultQualityLabel: "Default Video Resolution",
    defaultCodecLabel: "Video Compatibility (YouTube)",
    containerAndSubsLabel: "File Format & Subtitles",
    subsNone: "No Subtitles",
    subsAr: "Arabic Subtitles",
    subsEn: "English Subtitles",
    cardAudioAndSocialTitle: "Audio, TikTok & Engine Maintenance",
    tiktokH265Label:
      "TikTok: Max quality without watermark (disable for faster editing software compatibility)",
    twitterGifLabel:
      "Twitter / X: Convert looping silent clips into high-quality GIFs",
    disableMetadataLabel:
      "Privacy Mode: Strip source metadata and download details from files",
    audioFormatAndBitrateLabel: "Default Audio Format & Bitrate",
    engineUpdateBtn: "Update Engine",
    engineUpdatedMsg: "✓ yt-dlp engine is up to date.",
    updateAvailable: "A new version of MediaVault is available",
    updateNowBtn: "Get the update",
    updateDismissTooltip: "Later",
  },
};
