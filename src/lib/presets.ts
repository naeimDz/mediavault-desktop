import {
  AudioBitrate,
  AudioFormat,
  DownloadMode,
  VideoQuality,
  YoutubeCodec,
  YoutubeContainer,
} from "../types/media";

export interface DownloadPreset {
  id: string;
  titleAr: string;
  titleEn: string;
  subtitleAr: string;
  subtitleEn: string;
  badgeAr: string;
  badgeEn: string;
  config: {
    downloadMode: DownloadMode;
    videoQuality: VideoQuality;
    youtubeVideoCodec: YoutubeCodec;
    youtubeVideoContainer: YoutubeContainer;
    audioFormat: AudioFormat;
    audioBitrate: AudioBitrate;
    allowH265: boolean;
  };
}

export const DOWNLOAD_PRESETS: DownloadPreset[] = [
  {
    id: "editing-pro",
    titleAr: "جاهز للمونتاج (Premiere / CapCut)",
    titleEn: "Editing Ready (Premiere / CapCut)",
    subtitleAr: "MP4 • H.264 • 1080p — متوافق 100% مع جميع برامج تحرير الفيديو بدون تقطيع",
    subtitleEn: "MP4 • H.264 • 1080p — 100% compatible with Premiere Pro, CapCut & DaVinci",
    badgeAr: "مونتاج",
    badgeEn: "Editing",
    config: {
      downloadMode: "auto",
      videoQuality: "1080",
      youtubeVideoCodec: "h264",
      youtubeVideoContainer: "mp4",
      audioFormat: "mp3",
      audioBitrate: "320",
      allowH265: false,
    },
  },
  {
    id: "max-quality",
    titleAr: "أقصى جودة أصلية (4K / H.265 / VP9)",
    titleEn: "Max Source Quality (4K / H.265 / VP9)",
    subtitleAr: "أعلى دقة متاحة من المصدر (4K ليوتيوب، H.265 بدون علامة مائية لتيك توك)",
    subtitleEn: "Highest available resolution (4K YouTube, H.265 no-watermark TikTok)",
    badgeAr: "4K Ultra",
    badgeEn: "4K Ultra",
    config: {
      downloadMode: "auto",
      videoQuality: "max",
      youtubeVideoCodec: "vp9",
      youtubeVideoContainer: "mp4",
      audioFormat: "best",
      audioBitrate: "320",
      allowH265: true,
    },
  },
  {
    id: "audio-master",
    titleAr: "استخراج صوت نقي (MP3 320kbps)",
    titleEn: "Pure Audio Extract (MP3 320kbps)",
    subtitleAr: "فصل المسار الصوتي أو الموسيقى الأصلية بأعلى جودة",
    subtitleEn: "Extract audio track or original sound in 320kbps MP3",
    badgeAr: "صوت فقط",
    badgeEn: "Audio Only",
    config: {
      downloadMode: "audio",
      videoQuality: "1080",
      youtubeVideoCodec: "h264",
      youtubeVideoContainer: "auto",
      audioFormat: "mp3",
      audioBitrate: "320",
      allowH265: false,
    },
  },
  {
    id: "fast-social",
    titleAr: "سريع للمشاركة (720p HD)",
    titleEn: "Fast Social Share (720p HD)",
    subtitleAr: "حجم ملف خفيف وسرعة تحميل فورية مناسبة للمشاركة السريعة",
    subtitleEn: "Lightweight file size and fast download for instant sharing",
    badgeAr: "سريع",
    badgeEn: "Fast 720p",
    config: {
      downloadMode: "auto",
      videoQuality: "720",
      youtubeVideoCodec: "h264",
      youtubeVideoContainer: "mp4",
      audioFormat: "mp3",
      audioBitrate: "128",
      allowH265: false,
    },
  },
];
