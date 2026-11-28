import { AppLanguage, SupportedPlatform } from "../types/media";

export interface PlatformDescriptor {
  id: SupportedPlatform;
  name: string;
  arabicName: string;
  badgeColor: string;
  accentHex: string;
  description: string;
}

export const PLATFORM_DESCRIPTORS: Record<SupportedPlatform, PlatformDescriptor> = {
  tiktok: {
    id: "tiktok",
    name: "TikTok",
    arabicName: "تيك توك",
    badgeColor: "platform-tiktok",
    accentHex: "#00f2fe",
    description: "فيديو بدون علامة مائية • دعم H.265 أو H.264 للمونتاج • الصوت الأصلي",
  },
  youtube: {
    id: "youtube",
    name: "YouTube",
    arabicName: "يوتيوب",
    badgeColor: "platform-youtube",
    accentHex: "#ff3b5c",
    description: "جودة حتى 4K/8K • كودك H.264 للمونتاج أو VP9/AV1 • قص الفيديو والترجمات",
  },
  twitter: {
    id: "twitter",
    name: "Twitter / X",
    arabicName: "تويتر / X",
    badgeColor: "platform-twitter",
    accentHex: "#1d9bf0",
    description: "أعلى معدل بت MP4 • التغريدات متعددة الوسائط",
  },
  instagram: {
    id: "instagram",
    name: "Instagram",
    arabicName: "إنستغرام",
    badgeColor: "platform-instagram",
    accentHex: "#e1306c",
    description: "مقاطع Reels • المنشورات الفردية والمتعددة (Carousel)",
  },
  facebook: {
    id: "facebook",
    name: "Facebook",
    arabicName: "فيسبوك",
    badgeColor: "platform-twitter",
    accentHex: "#1877f2",
    description: "تحميل مقاطع الفيديو والـ Reels العامة من فيسبوك",
  },
  reddit: {
    id: "reddit",
    name: "Reddit",
    arabicName: "ريديت",
    badgeColor: "platform-youtube",
    accentHex: "#ff4500",
    description: "تحميل مقاطع الفيديو من Reddit مع دمج الصوت تلقائياً",
  },
  soundcloud: {
    id: "soundcloud",
    name: "SoundCloud",
    arabicName: "ساوند كلاود",
    badgeColor: "platform-instagram",
    accentHex: "#ff5500",
    description: "تحميل المقاطع الصوتية بأعلى جودة مع البيانات الوصفية",
  },
  snapchat: {
    id: "snapchat",
    name: "Snapchat",
    arabicName: "سناب شات",
    badgeColor: "platform-other",
    accentHex: "#fffc00",
    description: "تحميل مقاطع Spotlight والقصص العامة (Stories)",
  },
  other: {
    id: "other",
    name: "Supported Site",
    arabicName: "منصة مدعومة",
    badgeColor: "platform-other",
    accentHex: "#a78bfa",
    description: "استخراج مباشر عبر محرك yt-dlp المدمج (يدعم +1000 موقع)",
  },
};

export function getPlatformDisplayName(
  platform: SupportedPlatform,
  lang: AppLanguage
): string {
  const info = PLATFORM_DESCRIPTORS[platform] || PLATFORM_DESCRIPTORS.other;
  return lang === "ar" ? info.arabicName : info.name;
}

export function detectPlatform(rawUrl: string): SupportedPlatform {
  const trimmed = rawUrl.trim();
  if (!trimmed) return "other";

  try {
    const withProtocol = /^https?:\/\//i.test(trimmed) ? trimmed : `https://${trimmed}`;
    const parsed = new URL(withProtocol);
    const host = parsed.hostname.toLowerCase().replace(/^www\./, "");

    if (
      host === "tiktok.com" ||
      host.endsWith(".tiktok.com") ||
      host === "vt.tiktok.com" ||
      host === "vm.tiktok.com"
    ) {
      return "tiktok";
    }

    if (
      host === "youtube.com" ||
      host.endsWith(".youtube.com") ||
      host === "youtu.be" ||
      host === "youtube-nocookie.com"
    ) {
      return "youtube";
    }

    if (
      host === "twitter.com" ||
      host.endsWith(".twitter.com") ||
      host === "x.com" ||
      host.endsWith(".x.com") ||
      host === "t.co" ||
      host === "vxtwitter.com" ||
      host === "fixvx.com" ||
      host === "fxtwitter.com"
    ) {
      return "twitter";
    }

    if (
      host === "instagram.com" ||
      host.endsWith(".instagram.com") ||
      host === "ddinstagram.com" ||
      host === "instagr.am"
    ) {
      return "instagram";
    }

    if (
      host === "facebook.com" ||
      host.endsWith(".facebook.com") ||
      host === "fb.watch" ||
      host === "fb.com"
    ) {
      return "facebook";
    }

    if (
      host === "reddit.com" ||
      host.endsWith(".reddit.com") ||
      host === "redd.it"
    ) {
      return "reddit";
    }

    if (
      host === "soundcloud.com" ||
      host.endsWith(".soundcloud.com") ||
      host === "on.soundcloud.com"
    ) {
      return "soundcloud";
    }

    if (
      host === "snapchat.com" ||
      host.endsWith(".snapchat.com") ||
      host === "t.snapchat.com"
    ) {
      return "snapchat";
    }

    return "other";
  } catch {
    return "other";
  }
}

const TRACKING_QUERY_PARAMS = new Set([
  "si",
  "igsh",
  "igshid",
  "utm_source",
  "utm_medium",
  "utm_campaign",
  "utm_term",
  "utm_content",
  "fbclid",
  "gclid",
  "is_from_webapp",
  "sender_device",
  "web_id",
  "_r",
  "_t",
  "checksum",
  "sec_uid",
  "share_app_id",
  "share_link_id",
  "share_item_id",
  "tt_from",
  "u_code",
  "feature",
  "pp",
  "ref_src",
  "ref_url",
]);

/// Ported from Cobalt's `url.js`: rewrites proxy/embed domains and strips tracking query params.
export function cleanMediaUrl(rawUrl: string): string {
  const trimmed = rawUrl.trim();
  if (!trimmed) return trimmed;

  try {
    const withProtocol = /^https?:\/\//i.test(trimmed) ? trimmed : `https://${trimmed}`;
    const parsed = new URL(withProtocol);
    const host = parsed.hostname.toLowerCase().replace(/^www\./, "");

    if (
      host === "vxtwitter.com" ||
      host === "fxtwitter.com" ||
      host === "fixvx.com" ||
      host === "fixupx.com" ||
      host === "twittpr.com"
    ) {
      parsed.hostname = "x.com";
    } else if (
      host === "ddinstagram.com" ||
      host.endsWith(".ddinstagram.com") ||
      host === "kkinstagram.com" ||
      host === "instagr.am"
    ) {
      parsed.hostname = "www.instagram.com";
    } else if (
      host === "vxtiktok.com" ||
      host === "tnktok.com" ||
      host === "tfxktok.com"
    ) {
      parsed.hostname = "www.tiktok.com";
    } else if (host === "rxddit.com" || host === "vxreddit.com") {
      parsed.hostname = "www.reddit.com";
    } else if (host === "youtube-nocookie.com") {
      parsed.hostname = "www.youtube.com";
    }

    for (const key of [...parsed.searchParams.keys()]) {
      if (TRACKING_QUERY_PARAMS.has(key.toLowerCase())) {
        parsed.searchParams.delete(key);
      }
    }

    parsed.hash = "";
    return parsed.toString();
  } catch {
    return trimmed;
  }
}

export function extractValidUrls(text: string): string[] {
  const lines = text
    .split(/[\r\n]+/)
    .map((l) => l.trim())
    .filter(Boolean);

  const valid: string[] = [];
  for (const line of lines) {
    const matches = line.match(/https?:\/\/[^\s"'<>]+/gi);
    if (matches) {
      for (const m of matches) {
        const cleaned = cleanMediaUrl(m);
        if (!valid.includes(cleaned)) {
          valid.push(cleaned);
        }
      }
    } else if (
      /^(www\.|vt\.tiktok\.com|vm\.tiktok\.com|vxtiktok\.com|tiktok\.com|youtube\.com|youtu\.be|x\.com|twitter\.com|fxtwitter\.com|vxtwitter\.com|fixupx\.com|instagram\.com|ddinstagram\.com|facebook\.com|fb\.watch|reddit\.com|soundcloud\.com|snapchat\.com|vimeo\.com|twitch\.tv|pinterest\.com)/i.test(
        line
      )
    ) {
      const normalized = cleanMediaUrl(`https://${line}`);
      if (!valid.includes(normalized)) {
        valid.push(normalized);
      }
    }
  }
  return valid;
}

export function formatBytes(bytes: number): string {
  if (!bytes || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB"];
  let idx = 0;
  let value = bytes;
  while (value >= 1024 && idx < units.length - 1) {
    value /= 1024;
    idx++;
  }
  return `${value.toFixed(idx === 0 ? 0 : 1)} ${units[idx]}`;
}
