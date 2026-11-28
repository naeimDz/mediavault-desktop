use super::types::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadErrorKind {
    Private,
    Unavailable,
    AgeRestricted,
    GeoBlocked,
    LoginRequired,
    RateLimited,
    MembersOnly,
    LiveStream,
    CookiesLocked,
    UnsupportedUrl,
    FormatUnavailable,
    FfmpegMissing,
    Forbidden,
}

impl DownloadErrorKind {
    pub fn message(self, lang: Lang) -> String {
        use DownloadErrorKind::*;
        match self {
            Private => lang.pick(
                "هذا المحتوى خاص (Private) ولا يمكن تحميله بدون صلاحية الوصول.",
                "This content is private and can't be downloaded without access rights.",
            ),
            Unavailable => lang.pick(
                "هذا المقطع غير متاح أو تم حذفه من المنصة المصدر.",
                "This video is unavailable or was removed from the source platform.",
            ),
            AgeRestricted => lang.pick(
                "هذا المقطع مقيد بالعمر (+18). اختر متصفحك في خيار (كوكيز المتصفح) من الإعدادات ثم أعد المحاولة.",
                "This video is age-restricted (18+). Choose your browser under \"Browser cookies\" in Settings, then try again.",
            ),
            GeoBlocked => lang.pick(
                "هذا المحتوى محجوب في بلدك (حجب جغرافي).",
                "This content is blocked in your country (geo-restriction).",
            ),
            LoginRequired => lang.pick(
                "طلبت المنصة تسجيل دخول أو تحققاً من الجلسة (أو فرضت حداً مؤقتاً على الطلبات). فعّل (كوكيز المتصفح) من الإعدادات ثم أعد المحاولة.",
                "The platform asked for a login or session check (or temporarily limited requests). Enable \"Browser cookies\" in Settings, then try again.",
            ),
            RateLimited => lang.pick(
                "المنصة تحدّ من الطلبات مؤقتاً (429). انتظر بضع دقائق ثم أعد المحاولة، أو فعّل (كوكيز المتصفح).",
                "The platform is temporarily rate-limiting requests (429). Wait a few minutes and try again, or enable \"Browser cookies\".",
            ),
            MembersOnly => lang.pick(
                "هذا الفيديو حصري للمنتسبين للقناة فقط.",
                "This video is for channel members only.",
            ),
            LiveStream => lang.pick(
                "لا يمكن تحميل البث المباشر الجاري حالياً.",
                "A live stream that is currently running can't be downloaded.",
            ),
            CookiesLocked => lang.pick(
                "تعذر قراءة كوكيز المتصفح أثناء عمله (أغلق المتصفح مؤقتاً أو استخدم Firefox، أو عطّل خيار كوكيز المتصفح).",
                "Couldn't read the browser cookies while the browser is running (close it temporarily, use Firefox, or turn off the browser cookies option).",
            ),
            UnsupportedUrl => lang.pick(
                "هذا الرابط غير مدعوم أو لا يحتوي على وسائط قابلة للتحميل.",
                "This link is not supported or contains no downloadable media.",
            ),
            FormatUnavailable => lang.pick(
                "الجودة أو الصيغة المطلوبة غير متاحة لهذا المقطع. جرّب جودة أخرى أو الوضع التلقائي.",
                "The requested quality or format isn't available for this video. Try another quality or the automatic mode.",
            ),
            FfmpegMissing => lang.pick(
                "FFmpeg غير متوفر. أعد تشغيل التطبيق ليجهّزه تلقائياً أو ثبّته يدوياً.",
                "FFmpeg is missing. Restart the app so it can set it up automatically, or install it manually.",
            ),
            Forbidden => lang.pick(
                "رفضت المنصة الطلب (403). حدّث المحرك أو فعّل (كوكيز المتصفح) ثم أعد المحاولة.",
                "The platform rejected the request (403). Update the engine or enable \"Browser cookies\", then try again.",
            ),
        }
    }
}

pub fn classify_download_error(raw: &str) -> Option<DownloadErrorKind> {
    use DownloadErrorKind::*;
    let lower = raw.to_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|n| lower.contains(n));

    if has(&["private video", "privateaccount", "this video is private"]) {
        return Some(Private);
    }
    if has(&[
        "video unavailable",
        "removed by the uploader",
        "status code 404",
        "http error 404",
    ]) {
        return Some(Unavailable);
    }
    if has(&[
        "sign in to confirm your age",
        "age-restricted",
        "comfortable with mature",
    ]) {
        return Some(AgeRestricted);
    }
    if has(&[
        "not available in your country",
        "blocked it in your country",
        "geo-restricted",
        "geo restriction",
        "geo-restriction",
    ]) {
        return Some(GeoBlocked);
    }
    if has(&[
        "sign in to confirm you're not a bot",
        "login required",
        "rate-limit reached",
    ]) {
        return Some(LoginRequired);
    }
    if has(&[
        "http error 429",
        "too many requests",
        "rate-limited",
        "rate limited",
    ]) {
        return Some(RateLimited);
    }
    if has(&["members-only", "join this channel"]) {
        return Some(MembersOnly);
    }
    if has(&["live event will begin", "is live"]) {
        return Some(LiveStream);
    }
    if has(&["could not copy chrome cookie", "dpapi"]) {
        return Some(CookiesLocked);
    }
    if has(&["unsupported url"]) {
        return Some(UnsupportedUrl);
    }
    if has(&["requested format is not available"]) {
        return Some(FormatUnavailable);
    }
    if has(&["ffmpeg not found", "ffmpeg is not installed"]) {
        return Some(FfmpegMissing);
    }
    if has(&["http error 403"]) {
        return Some(Forbidden);
    }
    None
}

pub fn clean_engine_error(raw: &str) -> String {
    let line = raw
        .lines()
        .rev()
        .find(|l| l.contains("ERROR:"))
        .unwrap_or(raw);
    let cleaned = line.replace("ERROR:", "").trim().to_string();
    if cleaned.chars().count() > 300 {
        let mut short: String = cleaned.chars().take(300).collect();
        short.push('…');
        short
    } else {
        cleaned
    }
}

pub fn translate_download_error(raw: &str, lang: Lang) -> String {
    if let Some(kind) = classify_download_error(raw) {
        return kind.message(lang);
    }

    let cleaned = clean_engine_error(raw);
    if cleaned.is_empty() {
        lang.pick(
            "تعذر تحميل الوسائط من هذا الرابط. اضغط إعادة المحاولة أو حدّث المحرك.",
            "Couldn't download the media from this link. Press retry or update the engine.",
        )
    } else {
        format!("{}{}", lang.pick("خطأ من المحرك: ", "Engine error: "), cleaned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_errors() {
        use DownloadErrorKind::*;
        let c = |s: &str| classify_download_error(s);
        assert_eq!(c("ERROR: [youtube] x: Private video. Sign in"), Some(Private));
        assert_eq!(c("ERROR: Video unavailable"), Some(Unavailable));
        assert_eq!(c("Sign in to confirm your age"), Some(AgeRestricted));
        assert_eq!(
            c("The uploader has not made this video available in your country; not available in your country"),
            Some(GeoBlocked)
        );
        assert_eq!(c("Sign in to confirm you're not a bot"), Some(LoginRequired));
        assert_eq!(
            c("Instagram API is not granting access: rate-limit reached or login required"),
            Some(LoginRequired)
        );
        assert_eq!(c("HTTP Error 429: Too Many Requests"), Some(RateLimited));
        assert_eq!(c("HTTP Error 403: Forbidden"), Some(Forbidden));
        assert_eq!(c("Requested format is not available"), Some(FormatUnavailable));
        assert_eq!(c("ERROR: ffprobe and ffmpeg not found"), Some(FfmpegMissing));
        assert_eq!(c("ERROR: Unsupported URL: x"), Some(UnsupportedUrl));
        assert_eq!(c("something weird"), None);
    }

    #[test]
    fn translates_errors_in_both_languages() {
        let ar = translate_download_error("HTTP Error 429: Too Many Requests", Lang::Ar);
        let en = translate_download_error("HTTP Error 429: Too Many Requests", Lang::En);
        assert!(ar.contains("429") && ar.contains("المنصة"));
        assert!(en.contains("429") && en.contains("rate-limiting"));

        let en = translate_download_error("noise\nERROR: Something odd happened\n", Lang::En);
        assert_eq!(en, "Engine error: Something odd happened");
        let ar = translate_download_error("", Lang::Ar);
        assert!(ar.contains("إعادة المحاولة"));

        let long = format!("ERROR: {}", "x".repeat(1000));
        let msg = translate_download_error(&long, Lang::En);
        assert!(msg.chars().count() < 340);
    }
}
