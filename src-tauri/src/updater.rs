//! App self-update *notification*.
//!
//! Queries the latest public GitHub Release and reports whether it is newer
//! than the running build. It never downloads or executes anything: the user
//! is sent to the official Releases page. The only URL the app ever opens is
//! the constant [`RELEASES_PAGE`], so the frontend cannot request arbitrary URLs.

use serde::{Deserialize, Serialize};
use std::time::Duration;

const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/naeimDz/mediavault-desktop/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/naeimDz/mediavault-desktop/releases/latest";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateInfo {
    pub current_version: String,
    pub latest_version: String,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

/// Parses `v1.2.3`, `1.2.3` or `1.2.3-beta.1` into `(major, minor, patch)`.
fn parse_version(raw: &str) -> Option<(u64, u64, u64)> {
    let core = raw
        .trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

/// True only when `latest` is strictly newer than `current`.
/// Unparseable versions never trigger a notification.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

pub async fn check_for_app_update() -> Result<Option<AppUpdateInfo>, String> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("MediaVault-Desktop/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;

    let release: GithubRelease = client
        .get(LATEST_RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    if release.draft || release.prerelease {
        return Ok(None);
    }

    let current = env!("CARGO_PKG_VERSION");
    if is_newer(&release.tag_name, current) {
        Ok(Some(AppUpdateInfo {
            current_version: current.to_string(),
            latest_version: release.tag_name.trim_start_matches(['v', 'V']).to_string(),
        }))
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_newer_versions() {
        assert!(is_newer("v1.0.2", "1.0.1"));
        assert!(is_newer("1.1.0", "1.0.9"));
        assert!(is_newer("v2.0.0", "1.9.9"));
        assert!(is_newer("v1.0.10", "1.0.9"), "must compare numerically, not lexically");
    }

    #[test]
    fn ignores_same_older_or_invalid() {
        assert!(!is_newer("v1.0.1", "1.0.1"));
        assert!(!is_newer("v1.0.0", "1.0.1"));
        assert!(!is_newer("nightly", "1.0.1"));
        assert!(!is_newer("v1.0.2", "garbage"));
    }

    #[test]
    fn parses_prerelease_suffix() {
        assert_eq!(parse_version("v1.2.3-beta.1"), Some((1, 2, 3)));
        assert_eq!(parse_version("1.2"), Some((1, 2, 0)));
    }
}
