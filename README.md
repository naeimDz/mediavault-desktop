# MediaVault Desktop — by Naeim

<p align="center">
  <a href="https://github.com/naeimDz/mediavault-desktop/releases/latest">
    <img src="https://img.shields.io/github/v/release/naeimDz/mediavault-desktop?color=2563eb&label=Latest%20Release&logo=github" alt="Release Badge" />
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Platform Badge" />
  <img src="https://img.shields.io/badge/Architecture-Tauri%20v2%20%7C%20Rust-orange?logo=rust&logoColor=white" alt="Rust Badge" />
  <img src="https://img.shields.io/badge/Privacy-100%25%20Local-success" alt="Privacy Badge" />
  <a href="./LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-emerald?logo=opensourceinitiative&logoColor=white" alt="MIT License Badge" />
  </a>
</p>

<p align="center">
  <strong>The Ultimate Standalone, Privacy-First Desktop Media Downloader for YouTube (4K/8K), TikTok (No Watermark), Instagram, Twitter/X & 1,000+ Sites</strong><br/>
  حمّل وقصّ الفيديو والصوت والصور بأعلى جودة بضغطة زر وبخصوصية تامة، بدون إعلانات وبدون خوادم وسيطة.<br/>
  Built with <strong>Tauri v2 (Rust)</strong> + <strong>React / TypeScript</strong> + <strong>yt-dlp & FFmpeg</strong> • Bilingual (العربية RTL / English LTR)
</p>

<p align="center">
  <img src="./docs/screenshot.png" alt="MediaVault Desktop Interface" width="860" style="border-radius: 12px; box-shadow: 0 10px 30px rgba(0,0,0,0.35);" />
</p>

---

## 📸 Screenshots / لقطات من التطبيق

<p align="center">
  <img src="./docs/downloads.png" alt="Active download queue and history" width="860" />
  <br/><sub><b>Downloads & History</b> — live progress, presets, clip trimming / التحميل والسجل</sub>
</p>

<p align="center">
  <img src="./docs/settings.png" alt="Default settings" width="860" />
  <br/><sub><b>Default Settings</b> — set once, applied to every download / الإعدادات الافتراضية</sub>
</p>

<p align="center">
  <img src="./docs/about.png" alt="Features overview" width="860" />
  <br/><sub><b>Features</b> — quality, formats & one-click updates / الميزات</sub>
</p>

---

## ✨ Key Features / أبرز المميزات

| Feature (English) | الميزة (بالعربية) |
| :--- | :--- |
| **1,000+ Platforms in One App**: YouTube (4K/8K, Shorts & Full Playlists), TikTok (Watermark-Free, H.265/H.264), Instagram (Reels & Carousels), Twitter/X, Facebook, Reddit, SoundCloud, Twitch, Vimeo & more. | **أكثر من 1000 منصة مدعومة**: يوتيوب (دقات 4K/8K، الشورتس، وقوائم التشغيل الكاملة)، تيك توك (بدون علامة مائية)، إنستغرام، تويتر/X، فيسبوك، ساوند كلاود وغيرها. |
| **Time-Range Clip Trimming**: Download only the exact timestamp range you need (`01:15` → `02:30`) in seconds without downloading a 2-hour video. | **قص جزء محدد من الفيديو قبل التحميل**: حدد البداية والنهاية (`01:15` إلى `02:30`) لتحميل اللقطة المطلوبة فقط في ثوانٍ وتوفير باقة الإنترنت. |
| **Privacy Mode (Strip Metadata)**: Automatically removes source platform tracking metadata and download fingerprints from saved files. | **وضع الخصوصية (مسح بيانات المصدر)**: مسح بيانات التتبع والبيانات الوصفية لحماية الخصوصية وتجريد الملف من أي بصمة رقمية للمصدر. |
| **Twitter / X Auto-GIF Converter**: Seamlessly converts looping silent Twitter clips into true, high-clarity .GIF image files. | **تحويل مقاطع X/Twitter إلى GIF**: تحويل الفيديوهات القصيرة الصامتة المتكررة تلقائياً إلى صور متحركة GIF حقيقية عالية الجودة. |
| **1-Click Pro Editing Presets**: Instant presets for **Premiere Pro / CapCut (`MP4 • H.264 • 1080p`)**, **4K Ultra (`VP9 / H.265`)**, **Pure Audio (`MP3 320kbps`)**, and **Fast Share (`720p`)**. | **قوالب مونتاج جاهزة بضغطة زر**: قوالب فورية لبرامج المونتاج **Premiere / CapCut (`H.264`)**، وقالب **4K Ultra**، وقالب **صوت فائق النقاوة (`MP3 320kbps`)**. |
| **Automatic Subtitle Embedding**: Embeds multi-language subtitles (Arabic, English, etc.) directly into downloaded video containers. | **تضمين الترجمات التلقائية**: دمج الترجمات باللغة العربية أو الإنجليزية داخل حاوية الفيديو تلقائياً. |
| **1-Click Self-Updating Engine**: Update the core download engine to the latest official release with a single click, without requiring administrator privileges. | **تحديث بضغطة زر دون صلاحيات مسؤول**: تحديث فوري للمحرك لمواكبة أي تغييرات تجريها المنصات لضمان استمرار التحميل دون توقف. |
| **Ultra-Lightweight Native Rust Core**: Powered by Tauri v2 (~8 MB core binary, 10x lighter and faster than Electron apps with zero bloat). | **خفيف وسريع جداً**: استهلاك شبه معدوم لموارد الجهاز مقارنة بتطبيقات Electron الثقيلة. |
| **Bilingual Interface (`عربي RTL` / `English LTR`)**: Instant 1-click language switch in the top bar. | **واجهة ثنائية اللغة (عربي / إنجليزي)**: تبديل فوري بين العربية والإنجليزية من الشريط العلوي. |

---

## 📥 Installation for Non-Technical Users / طريقة التثبيت والاستخدام

1. Go to the [**Latest Releases**](https://github.com/naeimDz/mediavault-desktop/releases/latest) page and download **`MediaVault_1.0.0_x64-setup.exe`**.
2. Run the installer and launch **MediaVault**.
3. *(Optional Note for Windows SmartScreen / ملاحظة نافذة حماية ويندوز)*:
   - Because this is an independent open-source app without an expensive corporate certificate, Windows Defender may show *"Windows protected your PC"*.
   - Click **More info (مزيد من المعلومات)** → **Run anyway (التشغيل على أي حال)**.

---

## 🛠️ Building from Source (For Developers)

### Prerequisites
- **Node.js** `v20+`
- **Rust & Cargo** (`stable`, `msvc` target on Windows)
- **WebView2** (pre-installed on Windows 10/11)

### Commands
```bash
# Clone the repository
git clone https://github.com/naeimDz/mediavault-desktop.git
cd mediavault-desktop

# Install frontend dependencies
npm install

# Run in development mode with hot-reload
npm run tauri dev

# Build production Windows installer (.exe / .msi)
npm run tauri build
```

---

## 🔒 Privacy & Legal Disclaimer / الخصوصية وإخلاء المسؤولية

- **100% Local Privacy (خصوصية محلية تامة)**: MediaVault runs entirely on your local device. It contains **zero trackers, zero telemetry, and zero ads**. When you optionally enable *Browser Link* for age-restricted or private media, cookies are read locally on your machine and **never leave your computer** to any third-party server.
- **Personal & Authorized Use Only (للاستخدام الشخصي والقانوني فقط)**: MediaVault does **not** bypass DRM or encrypted streaming services. This tool is intended solely for downloading publicly accessible content, your own content, or media for which you have legal permission/fair-use rights. Users are solely responsible for complying with the Terms of Service of the respective platforms and applicable copyright laws.

---

## 📄 License

Released under the **[MIT License](./LICENSE)** — Copyright (c) 2026 **Naeim**.
