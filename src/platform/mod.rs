use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;
use serde::de::DeserializeOwned;

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "android")]
pub mod android;

/// Outcome of requesting an in-app update installation on the host OS.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallOutcome {
    Started,
    PermissionNeeded,
    Failed,
}

/// Application display version compiled in by `build.rs` (e.g. `"0.1.0"` or `"0.1.0-dev"`).
pub fn app_version_name() -> &'static str {
    env!("MPC_VERSION_NAME")
}

/// Monotonic numeric version code compiled in by `build.rs` (fallback `1`).
pub fn app_version_code() -> u64 {
    env!("MPC_VERSION_CODE").parse::<u64>().unwrap_or(1)
}

/// Whether this binary was compiled as a release build eligible for in-app auto-updates.
pub fn is_release_build() -> bool {
    env!("MPC_RELEASE_BUILD") == "1" || !cfg!(debug_assertions)
}

/// Persistent per-user data directory for settings, saves, and profile state.
pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        android::internal_data_dir()
    }

    #[cfg(target_os = "windows")]
    {
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            if !local_app_data.is_empty() {
                return PathBuf::from(local_app_data).join("MagicPizzaCats");
            }
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return dir.to_path_buf();
            }
        }
        PathBuf::from("MagicPizzaCats")
    }

    #[cfg(not(any(target_os = "android", target_os = "windows")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg).join("MagicPizzaCats");
            }
        }
        if let Some(home) = std::env::var_os("HOME") {
            if !home.is_empty() {
                return PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("MagicPizzaCats");
            }
        }
        std::env::temp_dir().join("MagicPizzaCats")
    }
}

/// Cache directory used for downloaded update packages and metadata.
pub fn cache_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        android::cache_dir()
    }

    #[cfg(not(target_os = "android"))]
    {
        data_dir().join("cache")
    }
}

/// Platform startup hooks:
/// - Windows: removes leftover `*.old.exe` from a previous self-update.
/// - Android: configures immersive fullscreen and `FLAG_KEEP_SCREEN_ON`.
pub fn on_startup() {
    #[cfg(target_os = "windows")]
    {
        windows::cleanup_old_exe();
    }

    #[cfg(target_os = "android")]
    {
        android::configure_window();
    }
}

/// Reads and deserializes a JSON file stored inside [`data_dir()`].
pub fn load_json_file<T: DeserializeOwned>(name: &str) -> Option<T> {
    let path = data_dir().join(name);
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

/// Atomically serializes `value` as JSON into `data_dir().join(name)` via a temporary file + rename.
pub fn save_json_file<T: Serialize>(name: &str, value: &T) -> io::Result<()> {
    let dir = data_dir();
    fs::create_dir_all(&dir)?;

    let bytes = serde_json::to_vec_pretty(value)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    let target = dir.join(name);

    static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_name = format!(".{name}.{}.{seq}.tmp", std::process::id());
    let tmp_path = dir.join(tmp_name);

    let write_res = (|| -> io::Result<()> {
        let mut file = fs::File::create(&tmp_path)?;
        io::Write::write_all(&mut file, &bytes)?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    if let Err(err) = fs::rename(&tmp_path, &target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    Ok(())
}

/// Copies UTF-8 text to the OS clipboard. Returns `true` on success.
pub fn copy_to_clipboard(text: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        windows::copy_to_clipboard(text)
    }

    #[cfg(target_os = "android")]
    {
        android::set_clipboard(text)
    }

    #[cfg(not(any(target_os = "windows", target_os = "android")))]
    {
        let _ = text;
        false
    }
}

/// Reads UTF-8 text from the OS clipboard, if available.
pub fn paste_from_clipboard() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        windows::paste_from_clipboard()
    }

    #[cfg(target_os = "android")]
    {
        android::get_clipboard()
    }

    #[cfg(not(any(target_os = "windows", target_os = "android")))]
    {
        None
    }
}
