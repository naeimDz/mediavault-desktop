# MediaVault Desktop — by Naeim

<p align="center">
  <strong>Standalone, Privacy-First Desktop Media Downloader for YouTube (4K/8K), TikTok (No Watermark), Instagram, Twitter/X & 1,000+ Sites</strong><br/>
  Built with <strong>Tauri v2 (Rust)</strong> + <strong>React / TypeScript</strong> + <strong>yt-dlp & FFmpeg</strong> • Bilingual (العربية RTL / English LTR)
</p>

---

## ✨ Key Features / أبرز المميزات

| Feature (English) | الميزة (بالعربية) |
| :--- | :--- |
| **1,000+ Platforms in One App**: YouTube (Full 4K/8K, Shorts & Playlists), TikTok (No Watermark, H.265/H.264), Instagram (Reels & Carousels), Twitter/X, Facebook, Reddit, SoundCloud, Twitch, Vimeo & more. | **أكثر من 1000 منصة في تطبيق واحد**: يوتيوب (فيديوهات طويلة حتى 4K/8K و Shorts وقوائم التشغيل)، تيك توك (بدون علامة مائية)، إنستغرام، تويتر/X، فيسبوك، ريديت، ساوند كلاود وغيرها. |
| **Time-Range Clip Trimming ✂️**: Download only the exact timestamp range you need (`01:15` → `02:30`) without downloading a 2-hour video. | **قص جزء محدد من الفيديو قبل التحميل ✂️**: حمّل اللقطة التي تحتاجها فقط (مثلاً من `01:15` إلى `02:30`) في ثوانٍ دون تحميل الفيديو كاملاً. |
| **1-Click Pro Editing Presets**: Instant presets for **Premiere Pro / CapCut (`MP4 • H.264 • 1080p`)**, **4K Ultra (`VP9 / H.265`)**, **Pure Audio (`MP3 320kbps`)**, and **Fast Share (`720p`)**. | **قوالب مونتاج جاهزة بضغطة زر**: قالب جاهز لبرامج **Premiere / CapCut (`MP4 • H.264 • 1080p`)**، وقالب **4K Ultra**، وقالب **صوت نقي (`MP3 320kbps`)**. |
| **1-Click Self-Updating Engine**: Built-in **Update Engine** button runs `yt-dlp -U` automatically in `%LOCALAPPDATA%\MediaVault\bin` without requiring admin privileges. | **تحديث ذاتي للمحرك بضغطة زر**: زر «تحديث المحرك» يحدّث `yt-dlp` مباشرة إلى آخر إصدار رسمي لمواكبة تغييرات المنصات دائماً. |
| **Ultra-Lightweight Native Rust Core**: Powered by Tauri v2 (~8 MB core binary, 10x lighter and faster than Electron apps). | **خفيف وسريع جداً**: مبني بنواة Rust الأصلية (Tauri v2) باستهلاك ذاكرة منخفض جداً مقارنة بتطبيقات Electron الثقيلة. |
| **Bilingual Interface (`عربي RTL` / `English LTR`)**: Instant 1-click language switch in the top bar. | **واجهة ثنائية اللغة (عربي / إنجليزي)**: تبديل فوري بين العربية والإنجليزية بضغطة زر من الشريط العلوي. |

---

## 📥 Installation for Non-Technical Users / التحميل للمستخدم العادي

1. Go to the [**Releases**](../../releases) page and download **`MediaVault_1.0.0_x64-setup.exe`**.
2. Run the installer and launch **MediaVault**.
3. *(Optional Note for Windows SmartScreen / ملاحظة نافذة حماية ويندوز)*:
   - Because this is an independent open-source app without a paid corporate certificate, Windows Defender may show *"Windows protected your PC"*.
   - Click **More info (مزيد من المعلومات)** → **Run anyway (التشغيل على أي حال)**.

---

## 🛠️ Building from Source (For Developers)

### Prerequisites
- **Node.js** `v20+`
- **Rust & Cargo** (`stable`, `msvc` target on Windows)
- **WebView2** (pre-installed on Windows 10/11)

### Commands
```bash
# Install frontend dependencies
npm install

# Run in development mode with hot-reload
npm run tauri dev

# Build production Windows installer (.exe / .msi)
npm run tauri build
```

---

## 🔒 Privacy & Legal Disclaimer / الخصوصية وإخلاء المسؤولية

- **100% Local Privacy (خصوصية محلية تامة)**: MediaVault runs entirely on your local device. It contains **zero trackers, zero telemetry, and zero ads**. When you optionally enable *Browser Cookies* for age-restricted or private media, cookies are read locally on your machine by `yt-dlp` and **never leave your computer** to any third-party server.
- **Personal & Authorized Use Only (للاستخدام الشخصي والقانوني فقط)**: MediaVault does **not** bypass DRM or encrypted streaming services. This tool is intended solely for downloading publicly accessible content, your own content, or media for which you have legal permission/fair-use rights. Users are solely responsible for complying with the Terms of Service of the respective platforms and applicable copyright laws.

---

## 📄 License

Released under the **[MIT License](./LICENSE)** — Copyright (c) 2026 **Naeim**.
