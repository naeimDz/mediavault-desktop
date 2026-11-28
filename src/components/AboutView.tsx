import React from "react";
import {
  Cpu,
  Film,
  Globe,
  Music,
  Scissors,
  ShieldCheck,
  Sparkles,
} from "lucide-react";
import { AppLanguage, ToolchainStatus } from "../types/media";

interface AboutViewProps {
  lang: AppLanguage;
  toolchainStatus: ToolchainStatus;
}

interface ServiceCapability {
  name: string;
  arabicName: string;
  video: boolean;
  audio: boolean;
  clip: boolean;
  notesAr: string;
  notesEn: string;
  primary?: boolean;
}

const FEATURED_SERVICES: ServiceCapability[] = [
  {
    name: "YouTube & YT Music",
    arabicName: "يوتيوب ويوتيوب ميوزك",
    video: true,
    audio: true,
    clip: true,
    primary: true,
    notesAr:
      "تحميل كامل للفيديوهات الطويلة و Shorts وقوائم التشغيل حتى 4K/8K، كودك H.264 للمونتاج أو VP9/AV1، قص المقاطع، والترجمات.",
    notesEn:
      "Full-length videos, Shorts & playlists up to 4K/8K, H.264 for editing or VP9/AV1, clip range trimming & embedded subtitles.",
  },
  {
    name: "TikTok",
    arabicName: "تيك توك",
    video: true,
    audio: true,
    clip: true,
    primary: true,
    notesAr:
      "فيديو بدون علامة مائية، دعم H.265 للجودة القصوى أو H.264 لبرامج المونتاج (Premiere / CapCut)، واستخراج الصوت الأصلي.",
    notesEn:
      "Watermark-free video, H.265 max clarity or H.264 for Premiere/CapCut editing, and original sound extraction.",
  },
  {
    name: "Instagram",
    arabicName: "إنستغرام",
    video: true,
    audio: true,
    clip: true,
    primary: true,
    notesAr: "يدعم مقاطع Reels والمنشورات الفردية والمتعددة مع دمج الصوت تلقائياً.",
    notesEn: "Supports Reels, single video posts & multi-video carousels with automatic audio merge.",
  },
  {
    name: "Twitter / X",
    arabicName: "تويتر / X",
    video: true,
    audio: true,
    clip: true,
    primary: true,
    notesAr: "تحميل فيديوهات التغريدات بأعلى Bitrate متاح بصيغة MP4 مع دعم قص المقاطع.",
    notesEn: "Highest bitrate MP4 tweet videos, multi-video tweets & timestamp range clipping.",
  },
  {
    name: "Facebook",
    arabicName: "فيسبوك",
    video: true,
    audio: true,
    clip: true,
    notesAr: "يدعم مقاطع الفيديو العامة ومقاطع Reels وروابط fb.watch.",
    notesEn: "Supports public Facebook videos, Reels, and fb.watch shortlinks.",
  },
  {
    name: "Reddit",
    arabicName: "ريديت",
    video: true,
    audio: true,
    clip: true,
    notesAr: "دمج مسار الفيديو والصوت لمقاطع v.redd.it تلقائياً عبر FFmpeg.",
    notesEn: "Automatically merges separate v.redd.it video and audio DASH streams via FFmpeg.",
  },
  {
    name: "SoundCloud",
    arabicName: "ساوند كلاود",
    video: false,
    audio: true,
    clip: true,
    notesAr: "تحميل المقاطع الصوتية بأعلى جودة MP3 320kbps / WAV / OPUS مع البيانات الوصفية.",
    notesEn: "High-bitrate audio extraction (MP3 320kbps, WAV, OPUS) with embedded metadata.",
  },
  {
    name: "Twitch / Kick",
    arabicName: "تويتش وكيك",
    video: true,
    audio: true,
    clip: true,
    notesAr: "تحميل الـ Clips والتسجيلات الكاملة (VODs) مع ميزة قص اللحظات المهمة فقط.",
    notesEn: "Download Clips and long VODs — use Trim Clip to cut exact highlights without downloading hours.",
  },
  {
    name: "Vimeo / Dailymotion",
    arabicName: "فيميو وديلي موشن",
    video: true,
    audio: true,
    clip: true,
    notesAr: "تحميل بأعلى دقة متاحة حتى 4K مع الترجمات والبيانات الوصفية.",
    notesEn: "Up to 4K video download with metadata and subtitle embedding.",
  },
  {
    name: "1000+ Other Sites",
    arabicName: "+1000 موقع ومنصة أخرى",
    video: true,
    audio: true,
    clip: true,
    notesAr:
      "يدعم Pinterest و Snapchat و Bilibili و Loom و VK و Tumblr و Bandcamp ومئات المواقع عبر محرك yt-dlp المدمج.",
    notesEn:
      "Supports Pinterest, Snapchat, Bilibili, Loom, VK, Tumblr, Bandcamp & hundreds more via yt-dlp.",
  },
];

export const AboutView: React.FC<AboutViewProps> = ({
  lang,
  toolchainStatus,
}) => {
  const isAr = lang === "ar";

  return (
    <div className="about-page">
      {/* Hero Overview Card */}
      <div className="about-hero">
        <div className="about-hero-main">
          <div className="about-title-row">
            <h2>MediaVault Desktop</h2>
            <span className="version-chip">v1.0.0 • MIT License</span>
            <span className="version-chip chip-green">
              yt-dlp {toolchainStatus.ytdlpVersion ? `v${toolchainStatus.ytdlpVersion}` : "Ready"}
            </span>
            <span className="version-chip chip-red">
              {toolchainStatus.ffmpegInstalled ? "FFmpeg ✓" : "FFmpeg Auto"}
            </span>
          </div>
          {isAr ? (
            <p>
              تطبيق سطح مكتب مستقل وخفيف مبني بـ <strong>Tauri v2 (Rust)</strong> مع محرك{" "}
              <strong>yt-dlp + FFmpeg</strong> المدمج. يعمل محلياً بنسبة 100% على جهازك بدون{" "}
              <code>Node.js</code> وبدون خوادم وسيطة، ويدعم تحميل وقص الفيديو والصوت من{" "}
              <strong>أكثر من 1000 منصة</strong> مع تحديث ذاتي بضغطة زر.
            </p>
          ) : (
            <p>
              A lightweight, 100% standalone desktop media downloader built with{" "}
              <strong>Tauri v2 (Rust)</strong> and powered by <strong>yt-dlp + FFmpeg</strong>.
              Runs locally on your machine with zero trackers, zero ads, and supports downloading
              and trimming media from <strong>1,000+ platforms</strong> with 1-click engine updates.
            </p>
          )}
        </div>

        <div className="about-pillars">
          <div className="pillar-box">
            <ShieldCheck size={18} className="accent-icon" />
            <div>
              <strong>{isAr ? "مستقل وخفيف 100%" : "100% Standalone & Private"}</strong>
              <span>
                {isAr
                  ? "نواة Rust أصلية خفيفة بدون إعلانات أو تتبع أو خادم وسيط"
                  : "Native Rust core with zero trackers, zero ads, and direct connection"}
              </span>
            </div>
          </div>
          <div className="pillar-box">
            <Scissors size={18} className="accent-icon" />
            <div>
              <strong>
                {isAr ? "قص الفيديو قبل التحميل ✂️" : "Time-Range Clip Trimming ✂️"}
              </strong>
              <span>
                {isAr
                  ? "حمّل الجزء الذي تحتاجه فقط (من الدقيقة X إلى الدقيقة Y) في ثوانٍ"
                  : "Download only the exact timestamp range you need without fetching the whole file"}
              </span>
            </div>
          </div>
          <div className="pillar-box">
            <Cpu size={18} className="accent-icon" />
            <div>
              <strong>
                {isAr ? "تحديث ذاتي للمحرك بضغطة زر" : "1-Click Self-Updating Engine"}
              </strong>
              <span>
                {isAr
                  ? "زر تحديث المحرك يضمن مواكبة تغييرات يوتيوب وتيك توك دائماً"
                  : "Keep up with YouTube & TikTok changes anytime with built-in yt-dlp updater"}
              </span>
            </div>
          </div>
        </div>
      </div>

      {/* Formats & Codecs Specifications Grid */}
      <div className="specs-grid">
        <div className="spec-card">
          <h3>
            <Film size={16} />
            <span>{isAr ? "صيغ وكودك ودقات الفيديو" : "Video Formats, Codecs & Resolutions"}</span>
          </h3>
          <ul className="spec-list">
            <li>
              <strong>{isAr ? "الدقات المدعومة:" : "Resolutions:"}</strong>{" "}
              <code>8K (4320p)</code> • <code>4K (2160p)</code> •{" "}
              <code>2K (1440p)</code> • <code>1080p FHD</code> •{" "}
              <code>720p HD</code> • <code>480p</code> • <code>360p</code>
            </li>
            <li>
              <strong>{isAr ? "ترميزات الفيديو (Codecs):" : "Video Codecs:"}</strong>
              <br />• <code>H.264 (AVC1)</code>:{" "}
              {isAr
                ? "متوافق 100% مع Premiere Pro و CapCut و DaVinci."
                : "100% compatible with Premiere Pro, CapCut & DaVinci Resolve."}
              <br />• <code>H.265 (HEVC)</code>:{" "}
              {isAr
                ? "متاح لمقاطع TikTok للحصول على أعلى دقة بدون علامة مائية."
                : "Available on TikTok for maximum unwatermarked 1080p60 clarity."}
              <br />• <code>VP9</code> & <code>AV1</code>:{" "}
              {isAr ? "لدقات 2K و 4K و 8K HDR في يوتيوب." : "For 2K, 4K & 8K HDR streams on YouTube."}
            </li>
            <li>
              <strong>{isAr ? "الحاويات (Containers):" : "Containers:"}</strong>{" "}
              <code>MP4</code> • <code>MKV</code> • <code>WEBM</code>
            </li>
          </ul>
        </div>

        <div className="spec-card">
          <h3>
            <Music size={16} />
            <span>{isAr ? "صيغ الصوت والميزات المتقدمة" : "Audio Formats & Pro Features"}</span>
          </h3>
          <ul className="spec-list">
            <li>
              <strong>{isAr ? "الصيغ الصوتية:" : "Audio Formats:"}</strong> <code>MP3</code> •{" "}
              <code>Best (M4A / OPUS Raw)</code> • <code>WAV</code> • <code>OPUS</code>
            </li>
            <li>
              <strong>{isAr ? "معدلات البت (Bitrates):" : "Bitrates:"}</strong>{" "}
              <code>320 kbps</code> • <code>256 kbps</code> • <code>128 kbps</code>
            </li>
            <li>
              <strong>{isAr ? "ميزات متقدمة:" : "Pro Workflow Features:"}</strong>
              <br />• {isAr ? "قص مقطع زمني محدد قبل التحميل (" : "Timestamp clip trimming ("}
              <code>01:15 → 02:30</code>).
              <br />•{" "}
              {isAr
                ? "تحميل قوائم التشغيل الكاملة أو التحميل الدفعي لعدة روابط."
                : "Full playlist downloads & multi-URL batch mode."}
              <br />•{" "}
              {isAr
                ? "دمج الترجمات والبيانات الوصفية تلقائياً عبر FFmpeg."
                : "Automatic subtitle & metadata embedding via FFmpeg."}
            </li>
          </ul>
        </div>

        <div className="spec-card">
          <h3>
            <Sparkles size={16} />
            <span>
              {isAr
                ? "كيف تتعامل مع المقاطع المقيدة (+18 أو الخاصة)؟"
                : "Handling Age-Restricted (+18) or Private Media"}
            </span>
          </h3>
          <ul className="spec-list">
            <li>
              {isAr ? (
                <>
                  <strong>99% من الفيديوهات العامة</strong> على YouTube و TikTok و Instagram و
                  Twitter تعمل فوراً <strong>بدون أي كوكيز</strong>.
                </>
              ) : (
                <>
                  <strong>99% of public videos</strong> on YouTube, TikTok, Instagram, and
                  Twitter download out-of-the-box with <strong>zero cookies required</strong>.
                </>
              )}
            </li>
            <li>
              {isAr ? (
                <>
                  إذا صادفت مقطعاً مقيداً بالعمر (<code>+18</code>) أو يتطلب تسجيل دخول، افتح تبويب{" "}
                  <strong>«الإعدادات الافتراضية»</strong> واختر متصفحك من قائمة{" "}
                  <code>كوكيز المتصفح</code> (مثل <code>Firefox</code> أو <code>Edge</code>) ثم
                  اضغط إعادة المحاولة.
                </>
              ) : (
                <>
                  For age-restricted (<code>+18</code>) or login-gated media, open{" "}
                  <strong>Default Preferences</strong>, select your browser under{" "}
                  <code>Browser Cookies</code>, and click Retry.
                </>
              )}
            </li>
          </ul>
        </div>
      </div>

      {/* Supported Platforms Table */}
      <div className="services-card">
        <div className="services-header">
          <div className="section-title-group">
            <Globe size={16} className="accent-icon" />
            <h3>
              {isAr
                ? "أبرز المنصات المدعومة (من أصل +1000 موقع مدعوم)"
                : "Featured Supported Platforms (1,000+ Sites Supported)"}
            </h3>
          </div>
          <span className="services-count-badge">
            {isAr ? "مدعوم بالكامل عبر yt-dlp + FFmpeg" : "Powered by yt-dlp + FFmpeg"}
          </span>
        </div>

        <div className="services-table-wrap">
          <table className="services-table">
            <thead>
              <tr>
                <th>{isAr ? "المنصة" : "Platform"}</th>
                <th>{isAr ? "فيديو + صوت" : "Video + Audio"}</th>
                <th>{isAr ? "صوت فقط" : "Audio Only"}</th>
                <th>{isAr ? "قص مقطع ✂️" : "Trim Clip ✂️"}</th>
                <th>{isAr ? "الميزات والتفاصيل المدعومة" : "Supported Capabilities"}</th>
              </tr>
            </thead>
            <tbody>
              {FEATURED_SERVICES.map((srv) => (
                <tr key={srv.name} className={srv.primary ? "row-primary" : ""}>
                  <td>
                    <div className="srv-name-cell">
                      <strong>{isAr ? srv.arabicName : srv.name}</strong>
                      {isAr && <span className="srv-en">{srv.name}</span>}
                    </div>
                  </td>
                  <td className="center-cell">{srv.video ? "✅" : "➖"}</td>
                  <td className="center-cell">{srv.audio ? "✅" : "➖"}</td>
                  <td className="center-cell">{srv.clip ? "✂️ ✅" : "➖"}</td>
                  <td className="notes-cell">{isAr ? srv.notesAr : srv.notesEn}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
};
