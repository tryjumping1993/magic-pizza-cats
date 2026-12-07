use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::platform;
use crate::updater::release::{GithubRelease, GithubReleaseClient, ReleasePlatform};

const CHECK_INTERVAL_MS: u64 = 6 * 60 * 60 * 1000;
const RETRY_INTERVAL: Duration = Duration::from_secs(60);
const META_FILENAME: &str = "updates-meta.json";

/// Lifecycle phase of the in-app GitHub Releases updater.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    Downloading,
    Current,
    Ready,
    Failed,
    Permission,
    InstallFailed,
}

/// Snapshot of updater state displayed in the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateState {
    pub status: UpdateStatus,
    pub installed: String,
    pub available: Option<String>,
}

impl UpdateState {
    /// Returns `true` when an update is downloaded and ready to trigger install/retry.
    pub fn has_update(&self) -> bool {
        self.available.is_some()
            && matches!(
                self.status,
                UpdateStatus::Ready | UpdateStatus::Permission | UpdateStatus::InstallFailed
            )
    }

    /// Returns `true` while a network check or download is actively running.
    pub fn is_busy(&self) -> bool {
        matches!(
            self.status,
            UpdateStatus::Checking | UpdateStatus::Downloading
        )
    }

    /// Human-readable status text tailored to the current host platform.
    pub fn status_text(&self) -> String {
        self.status_text_for(ReleasePlatform::current())
    }

    /// Human-readable status text tailored to `platform`.
    pub fn status_text_for(&self, platform: ReleasePlatform) -> String {
        let available = self.available.as_deref().unwrap_or("");
        match self.status {
            UpdateStatus::Checking => "Checking…".into(),
            UpdateStatus::Downloading => format!("Downloading v{available}…"),
            UpdateStatus::Current => format!("Up to date · v{}", self.installed),
            UpdateStatus::Ready => format!("v{available} ready to install"),
            UpdateStatus::Permission => match platform {
                ReleasePlatform::Android => "Allow installs in Android Settings".into(),
                ReleasePlatform::Windows => "Allow permission to install update".into(),
            },
            UpdateStatus::Failed => "Could not check for updates".into(),
            UpdateStatus::InstallFailed => match platform {
                ReleasePlatform::Android => "Could not open Android installer".into(),
                ReleasePlatform::Windows => "Could not install update".into(),
            },
            UpdateStatus::Idle => format!("Installed v{}", self.installed),
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct UpdateMeta {
    #[serde(default)]
    last_check_ms: u64,
    #[serde(default)]
    cached: Option<String>,
}

#[derive(Debug)]
struct ReadyArtifact {
    release: GithubRelease,
    file: PathBuf,
}

enum Command {
    Check { force: bool },
    Install,
    Shutdown,
}

/// Background-threaded GitHub Releases auto-updater supporting both Windows and Android.
pub struct ReleaseUpdater {
    tx: Option<mpsc::Sender<Command>>,
    state: Arc<Mutex<UpdateState>>,
    enabled: bool,
}

impl Default for ReleaseUpdater {
    fn default() -> Self {
        Self::new()
    }
}

impl ReleaseUpdater {
    /// Creates the default application updater.
    ///
    /// Automatically inactive on debug builds (`!platform::is_release_build()`), where all
    /// update checks and install calls are no-ops.
    pub fn new() -> Self {
        let installed = platform::app_version_name().to_string();
        if !platform::is_release_build() {
            return Self {
                tx: None,
                state: Arc::new(Mutex::new(UpdateState {
                    status: UpdateStatus::Idle,
                    installed,
                    available: None,
                })),
                enabled: false,
            };
        }

        Self::with_config(
            installed,
            platform::app_version_code(),
            platform::cache_dir(),
            ReleasePlatform::current(),
        )
    }

    /// Explicitly constructs an active updater with custom version, cache directory, and platform.
    pub fn with_config(
        installed_version: String,
        installed_code: u64,
        cache_dir: PathBuf,
        release_platform: ReleasePlatform,
    ) -> Self {
        let state = Arc::new(Mutex::new(UpdateState {
            status: UpdateStatus::Idle,
            installed: installed_version.clone(),
            available: None,
        }));

        let (tx, rx) = mpsc::channel();
        let worker_state = Arc::clone(&state);

        let spawn_res = thread::Builder::new()
            .name("mpc-release-updater".into())
            .spawn(move || {
                let mut worker = UpdaterWorker::new(
                    installed_version,
                    installed_code,
                    cache_dir,
                    release_platform,
                    worker_state,
                );
                worker.run(rx);
            });

        match spawn_res {
            Ok(_) => Self {
                tx: Some(tx),
                state,
                enabled: true,
            },
            Err(err) => {
                log::warn!("Failed to spawn release updater thread: {err}");
                Self {
                    tx: None,
                    state,
                    enabled: false,
                }
            }
        }
    }

    /// Whether this updater is active (true on release builds or via [`Self::with_config`]).
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Returns a cloned snapshot of the current [`UpdateState`].
    pub fn state(&self) -> UpdateState {
        self.state
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_else(|poisoned| poisoned.into_inner().clone())
    }

    /// Schedules an asynchronous update check.
    ///
    /// When `force` is `false`, respects the 6-hour auto-check interval and 60-second retry backoff.
    pub fn check(&self, force: bool) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Command::Check { force });
        }
    }

    /// Triggers installation of the ready update (Windows self-replace or Android install intent).
    /// If no staged artifact is ready, initiates a forced update check instead.
    pub fn install(&self) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Command::Install);
        }
    }

    /// Signals the background worker thread to exit cleanly.
    pub fn close(&self) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Command::Shutdown);
        }
    }
}

impl Drop for ReleaseUpdater {
    fn drop(&mut self) {
        self.close();
    }
}

struct UpdaterWorker {
    installed_version: String,
    installed_code: u64,
    updates_dir: PathBuf,
    meta_path: PathBuf,
    client: GithubReleaseClient,
    state: Arc<Mutex<UpdateState>>,
    restored: bool,
    last_attempt: Option<Instant>,
    ready: Option<ReadyArtifact>,
}

impl UpdaterWorker {
    fn new(
        installed_version: String,
        installed_code: u64,
        cache_dir: PathBuf,
        release_platform: ReleasePlatform,
        state: Arc<Mutex<UpdateState>>,
    ) -> Self {
        Self {
            installed_version,
            installed_code,
            updates_dir: cache_dir.join("updates"),
            meta_path: cache_dir.join(META_FILENAME),
            client: GithubReleaseClient::new(release_platform),
            state,
            restored: false,
            last_attempt: None,
            ready: None,
        }
    }

    fn run(&mut self, rx: mpsc::Receiver<Command>) {
        while let Ok(cmd) = rx.recv() {
            match cmd {
                Command::Check { force } => self.handle_check(force),
                Command::Install => self.handle_install(),
                Command::Shutdown => break,
            }
        }
    }

    fn handle_check(&mut self, force: bool) {
        let now_instant = Instant::now();
        if !force && self.restored {
            if let Some(prev) = self.last_attempt {
                if now_instant.saturating_duration_since(prev) < RETRY_INTERVAL {
                    return;
                }
            }
        }

        let mut meta = self.read_meta();
        let now_ms = current_unix_ms();
        let due = force
            || meta.last_check_ms == 0
            || now_ms < meta.last_check_ms
            || (now_ms - meta.last_check_ms) >= CHECK_INTERVAL_MS;

        if !due
            && self.restored
            && (self.ready.is_none() || self.ready.as_ref().is_some_and(|r| r.file.is_file()))
        {
            return;
        }

        self.last_attempt = Some(now_instant);
        if due {
            self.set_status(UpdateStatus::Checking, None);
        }

        let had_cached_update = meta.cached.is_some();
        let mut available = self.load_cached(&mut meta);

        if due || (had_cached_update && available.is_none()) {
            match self.client.latest(self.installed_code) {
                Ok(None) => {
                    self.clear_cache(&mut meta);
                    available = None;
                    meta.last_check_ms = current_unix_ms();
                    self.write_meta(&meta);
                }
                Ok(Some(release)) => {
                    let same_as_cached = available
                        .as_ref()
                        .is_some_and(|existing| existing.release == release);
                    if same_as_cached {
                        meta.last_check_ms = current_unix_ms();
                        self.write_meta(&meta);
                    } else {
                        match self.stage(release, &mut meta) {
                            Ok(staged) => {
                                available = Some(staged);
                                meta.last_check_ms = current_unix_ms();
                                self.write_meta(&meta);
                            }
                            Err(err) => {
                                log::warn!("Update download/verification failed: {err}");
                                self.finish_check(
                                    available,
                                    UpdateStatus::Failed,
                                    true,
                                );
                                return;
                            }
                        }
                    }
                }
                Err(err) => {
                    log::warn!("Update check failed: {err}");
                    self.finish_check(available, UpdateStatus::Failed, true);
                    return;
                }
            }
        }

        let status = if available.is_some() {
            UpdateStatus::Ready
        } else {
            UpdateStatus::Current
        };
        self.finish_check(available, status, false);
    }

    fn finish_check(
        &mut self,
        available: Option<ReadyArtifact>,
        fallback_status: UpdateStatus,
        keep_ready_if_present: bool,
    ) {
        self.restored = true;
        let status = if keep_ready_if_present && available.is_some() {
            UpdateStatus::Ready
        } else {
            fallback_status
        };
        let release = available.as_ref().map(|a| a.release.clone());
        self.ready = available;
        self.set_status(status, release.as_ref());
    }

    fn handle_install(&mut self) {
        let Some(ready) = self.ready.as_ref() else {
            self.handle_check(true);
            return;
        };

        if !ready.file.is_file() || !self.client.matches(&ready.release, &ready.file) {
            let mut meta = self.read_meta();
            self.clear_cache(&mut meta);
            self.ready = None;
            self.handle_check(true);
            return;
        }

        let release = ready.release.clone();
        let file = ready.file.clone();

        #[cfg(target_os = "windows")]
        {
            if let Err(err) = platform::windows::install_windows_update(&file) {
                log::warn!("Windows update install failed: {err}");
                self.set_status(UpdateStatus::InstallFailed, Some(&release));
            }
        }

        #[cfg(target_os = "android")]
        {
            if let Err(err) = platform::android::verify_apk_signature(
                &file,
                release.version_code,
                release.version_name(),
                self.installed_code,
            ) {
                log::warn!("Android APK verification failed before install: {err}");
                let mut meta = self.read_meta();
                self.clear_cache(&mut meta);
                self.ready = None;
                self.set_status(UpdateStatus::InstallFailed, None);
                return;
            }

            match platform::android::request_apk_install(&file) {
                platform::InstallOutcome::Started => {
                    self.set_status(UpdateStatus::Ready, Some(&release));
                }
                platform::InstallOutcome::PermissionNeeded => {
                    self.set_status(UpdateStatus::Permission, Some(&release));
                }
                platform::InstallOutcome::Failed => {
                    self.set_status(UpdateStatus::InstallFailed, Some(&release));
                }
            }
        }

        #[cfg(not(any(target_os = "windows", target_os = "android")))]
        {
            let _ = file;
            self.set_status(UpdateStatus::InstallFailed, Some(&release));
        }
    }

    fn stage(
        &mut self,
        release: GithubRelease,
        meta: &mut UpdateMeta,
    ) -> Result<ReadyArtifact, String> {
        self.set_status(UpdateStatus::Downloading, Some(&release));

        fs::create_dir_all(&self.updates_dir)
            .map_err(|err| format!("Could not open update cache: {err}"))?;

        static PART_SEQ: AtomicU64 = AtomicU64::new(0);
        let seq = PART_SEQ.fetch_add(1, Ordering::Relaxed);
        let ext = release.platform.file_extension();
        let partial = self.updates_dir.join(format!(
            "download-{}-{seq}.part.{ext}",
            std::process::id()
        ));

        let result = (|| -> Result<ReadyArtifact, String> {
            self.client.download(&release, &partial)?;
            self.verify_platform_artifact(&release, &partial)?;

            let final_path = self.file_for(&release);
            if final_path.exists() {
                let _ = fs::remove_file(&final_path);
            }
            fs::rename(&partial, &final_path)
                .map_err(|err| format!("Could not store the update: {err}"))?;

            meta.cached = Some(release.cache_entry());
            self.write_meta(meta);
            self.cleanup_stale_files(Some(&final_path));

            Ok(ReadyArtifact {
                release,
                file: final_path,
            })
        })();

        if partial.exists() {
            let _ = fs::remove_file(&partial);
        }

        result
    }

    fn load_cached(&self, meta: &mut UpdateMeta) -> Option<ReadyArtifact> {
        let entry = meta.cached.as_deref()?;
        let parsed = GithubRelease::from_cache(entry, self.installed_code, self.client.platform());
        let Ok(Some(release)) = parsed else {
            self.clear_cache(meta);
            return None;
        };

        let file = self.file_for(&release);
        if !self.client.matches(&release, &file) {
            self.clear_cache(meta);
            return None;
        }

        if self.verify_platform_artifact(&release, &file).is_err() {
            self.clear_cache(meta);
            return None;
        }

        Some(ReadyArtifact { release, file })
    }

    fn verify_platform_artifact(&self, release: &GithubRelease, path: &Path) -> Result<(), String> {
        #[cfg(target_os = "android")]
        {
            platform::android::verify_apk_signature(
                path,
                release.version_code,
                release.version_name(),
                self.installed_code,
            )
        }

        #[cfg(not(target_os = "android"))]
        {
            let _ = (release, path);
            Ok(())
        }
    }

    fn clear_cache(&self, meta: &mut UpdateMeta) {
        self.cleanup_stale_files(None);
        meta.cached = None;
        self.write_meta(meta);
    }

    fn cleanup_stale_files(&self, keep: Option<&Path>) {
        let Ok(entries) = fs::read_dir(&self.updates_dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if keep.is_some_and(|k| k == path) {
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let is_artifact = name.ends_with(".apk")
                || name.ends_with(".exe")
                || name.ends_with(".part")
                || name.contains(".part.");
            if is_artifact {
                let _ = fs::remove_file(&path);
            }
        }
    }

    fn file_for(&self, release: &GithubRelease) -> PathBuf {
        self.updates_dir.join(release.asset_name())
    }

    fn read_meta(&self) -> UpdateMeta {
        fs::read_to_string(&self.meta_path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    fn write_meta(&self, meta: &UpdateMeta) {
        if let Some(parent) = self.meta_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let Ok(bytes) = serde_json::to_vec_pretty(meta) else {
            return;
        };
        let tmp = self.meta_path.with_extension("json.tmp");
        let write_ok = (|| -> std::io::Result<()> {
            let mut file = fs::File::create(&tmp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            Ok(())
        })()
        .is_ok();

        if write_ok {
            if fs::rename(&tmp, &self.meta_path).is_err() {
                let _ = fs::remove_file(&tmp);
            }
        } else {
            let _ = fs::remove_file(&tmp);
        }
    }

    fn set_status(&self, status: UpdateStatus, release: Option<&GithubRelease>) {
        let next = UpdateState {
            status,
            installed: self.installed_version.clone(),
            available: release.map(|r| r.version_name().to_string()),
        };
        if let Ok(mut guard) = self.state.lock() {
            *guard = next;
        }
    }
}

fn current_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().min(u128::from(u64::MAX)) as u64)
        .unwrap_or(0)
}
