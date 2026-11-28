use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Mutex;
use tokio::process::Command;
use tokio_util::sync::CancellationToken;

#[cfg(target_os = "windows")]
pub const CREATE_NO_WINDOW: u32 = 0x08000000;

/// A CancellationToken is level-triggered: if `cancel()` is called before anyone awaits
/// `cancelled()`, the signal is NOT lost (unlike `Notify::notify_waiters()`).
pub struct DownloadCancelRegistry {
    tokens: Mutex<HashMap<String, CancellationToken>>,
}

impl Default for DownloadCancelRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl DownloadCancelRegistry {
    pub fn new() -> Self {
        Self {
            tokens: Mutex::new(HashMap::new()),
        }
    }

    pub fn register(&self, job_id: &str) -> CancellationToken {
        let token = CancellationToken::new();
        if let Ok(mut map) = self.tokens.lock() {
            map.insert(job_id.to_string(), token.clone());
        }
        token
    }

    pub fn cancel(&self, job_id: &str) -> bool {
        if let Ok(map) = self.tokens.lock() {
            if let Some(token) = map.get(job_id) {
                token.cancel();
                return true;
            }
        }
        false
    }

    pub fn remove(&self, job_id: &str) {
        if let Ok(mut map) = self.tokens.lock() {
            map.remove(job_id);
        }
    }
}

/// Removes the job from the registry on every exit path (success, error, early return, `?`).
pub struct RegistryGuard<'a> {
    pub registry: &'a DownloadCancelRegistry,
    pub job_id: String,
}

impl Drop for RegistryGuard<'_> {
    fn drop(&mut self) {
        self.registry.remove(&self.job_id);
    }
}

/// Deletes this job's private temp folder on every exit path. Other jobs are never touched.
pub struct TempDirGuard {
    pub job_dir: PathBuf,
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.job_dir);
        if let Some(parent) = self.job_dir.parent() {
            let _ = fs::remove_dir(parent);
        }
    }
}

pub fn safe_job_dir_name(job_id: &str) -> String {
    let cleaned: String = job_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(64)
        .collect();
    if cleaned.is_empty() {
        "job".to_string()
    } else {
        cleaned
    }
}

/// Terminates the yt-dlp process AND any child processes it spawned (PyInstaller worker, ffmpeg, deno/node).
/// On Windows, `child.kill()` only terminates the top-level PID, leaving child `ffmpeg.exe` alive and locking temp files.
pub async fn kill_process_tree(child: &mut tokio::process::Child) {
    #[cfg(target_os = "windows")]
    {
        if let Some(pid) = child.id() {
            let mut tk = Command::new("taskkill");
            tk.args(["/F", "/T", "/PID", &pid.to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW);
            let _ = tk.status().await;
        }
    }
    let _ = child.kill().await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    #[test]
    fn job_dir_names_cannot_escape() {
        let n = safe_job_dir_name("../../evil/..\\x");
        assert!(!n.contains('/') && !n.contains('\\') && !n.contains('.'));
        assert_eq!(safe_job_dir_name(""), "job");
        assert_eq!(safe_job_dir_name("abc-123_x"), "abc-123_x");
    }

    #[tokio::test]
    async fn cancel_before_wait_is_not_lost() {
        let reg = DownloadCancelRegistry::new();
        let token = reg.register("j");
        assert!(reg.cancel("j"));
        tokio::time::timeout(Duration::from_millis(200), token.cancelled())
            .await
            .expect("cancel signal must not be lost");
        assert!(!reg.cancel("unknown"));
    }

    #[tokio::test]
    async fn registry_guard_cleans_up() {
        let reg = DownloadCancelRegistry::new();
        {
            let _t = reg.register("j");
            let _g = RegistryGuard {
                registry: &reg,
                job_id: "j".to_string(),
            };
            assert!(reg.cancel("j"));
        }
        assert!(!reg.cancel("j"));
    }

    #[test]
    fn temp_guard_only_removes_its_own_job() {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("mv_test_{}", ts));
        let a = root.join(".mediavault_tmp").join("a");
        let b = root.join(".mediavault_tmp").join("b");
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(&b).unwrap();
        fs::write(a.join("x.part"), b"1").unwrap();
        fs::write(b.join("y.part"), b"2").unwrap();
        drop(TempDirGuard { job_dir: a.clone() });
        assert!(!a.exists());
        assert!(b.join("y.part").exists(), "other job's files must survive");
        drop(TempDirGuard { job_dir: b.clone() });
        assert!(!root.join(".mediavault_tmp").exists());
        let _ = fs::remove_dir_all(&root);
    }
}
