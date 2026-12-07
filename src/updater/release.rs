use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::Once;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use url::Url;

const RELEASES_BASE: &str = "https://github.com/tryjumping1993/magic-pizza-cats/releases";
const LATEST_URL: &str =
    "https://api.github.com/repos/tryjumping1993/magic-pizza-cats/releases/latest";
const API_HOSTS: &[&str] = &["api.github.com"];
const DOWNLOAD_HOSTS: &[&str] = &[
    "github.com",
    "release-assets.githubusercontent.com",
    "objects.githubusercontent.com",
];
const MAX_METADATA_BYTES: u64 = 512 * 1024;
pub const MAX_ASSET_BYTES: u64 = 64 * 1024 * 1024;
const MAX_REDIRECTS: usize = 5;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

static RUSTLS_INIT: Once = Once::new();

fn ensure_rustls_provider() {
    RUSTLS_INIT.call_once(|| {
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

/// Target platform for GitHub Releases asset selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReleasePlatform {
    Android,
    Windows,
}

impl ReleasePlatform {
    /// Returns the platform matching the current compilation target.
    pub fn current() -> Self {
        #[cfg(target_os = "android")]
        {
            Self::Android
        }

        #[cfg(not(target_os = "android"))]
        {
            Self::Windows
        }
    }

    /// Expected uploaded GitHub Release asset filename for `tag`.
    pub fn asset_name(&self, tag: &str) -> String {
        match self {
            Self::Android => format!("MagicPizzaCats-Android-{tag}.apk"),
            Self::Windows => format!("MagicPizzaCats-Windows-{tag}.exe"),
        }
    }

    /// File extension for staged update artifacts on this platform.
    pub fn file_extension(&self) -> &'static str {
        match self {
            Self::Android => "apk",
            Self::Windows => "exe",
        }
    }

    /// HTTP `User-Agent` header value for GitHub API and asset requests.
    pub fn user_agent(&self) -> &'static str {
        match self {
            Self::Android => "MagicPizzaCats-Android",
            Self::Windows => "MagicPizzaCats-Windows",
        }
    }
}

/// Validated GitHub Release update artifact metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GithubRelease {
    pub tag: String,
    pub version_code: u64,
    pub size: u64,
    pub sha256: String,
    pub platform: ReleasePlatform,
}

impl GithubRelease {
    /// Display version without leading `'v'` (e.g. `"0.1.0"`).
    pub fn version_name(&self) -> &str {
        self.tag.strip_prefix('v').unwrap_or(&self.tag)
    }

    /// Expected release asset filename for this release's platform and tag.
    pub fn asset_name(&self) -> String {
        self.platform.asset_name(&self.tag)
    }

    /// Canonical GitHub release download URL for this asset.
    pub fn download_url(&self) -> String {
        format!("{RELEASES_BASE}/download/{}/{}", self.tag, self.asset_name())
    }

    /// Serializes this release into the compact JSON cache entry stored on disk.
    pub fn cache_entry(&self) -> String {
        json!({
            "tag": self.tag,
            "size": self.size,
            "sha256": self.sha256,
        })
        .to_string()
    }

    /// Validates a GitHub `/releases/latest` JSON payload against `installed_code` and `platform`.
    ///
    /// Returns:
    /// - `Ok(None)` for drafts, prereleases, non-`vX.Y.Z` tags, or versions `<= installed_code`.
    /// - `Ok(Some(release))` when a newer valid release with a single matching uploaded asset exists.
    /// - `Err(...)` when a newer release has missing/duplicate/invalid asset metadata, checksum, size, or URL.
    pub fn from_latest(
        json: &Value,
        installed_code: u64,
        platform: ReleasePlatform,
    ) -> Result<Option<Self>, String> {
        let draft = json
            .get("draft")
            .and_then(Value::as_bool)
            .ok_or_else(|| "Missing release draft flag".to_string())?;
        let prerelease = json
            .get("prerelease")
            .and_then(Value::as_bool)
            .ok_or_else(|| "Missing release prerelease flag".to_string())?;
        if draft || prerelease {
            return Ok(None);
        }

        let tag = json
            .get("tag_name")
            .and_then(Value::as_str)
            .ok_or_else(|| "Missing release tag_name".to_string())?;
        let Some(code) = version_code(tag) else {
            return Ok(None);
        };
        if code <= installed_code {
            return Ok(None);
        }

        let assets = json
            .get("assets")
            .and_then(Value::as_array)
            .ok_or_else(|| "Missing release assets".to_string())?;
        let expected_name = platform.asset_name(tag);
        let mut matches = assets.iter().filter(|asset| {
            asset.get("name").and_then(Value::as_str) == Some(expected_name.as_str())
                && asset.get("state").and_then(Value::as_str) == Some("uploaded")
        });
        let asset = match (matches.next(), matches.next()) {
            (Some(single), None) => single,
            _ => return Err("Expected one release asset".into()),
        };

        let size = asset
            .get("size")
            .and_then(Value::as_u64)
            .ok_or_else(|| "Invalid release size or checksum".to_string())?;
        let digest = asset.get("digest").and_then(Value::as_str).unwrap_or("");
        let hash = digest
            .strip_prefix("sha256:")
            .ok_or_else(|| "Invalid release size or checksum".to_string())?;

        let release = Self::validated(tag.to_string(), code, size, hash.to_string(), platform)?;
        let download_url = asset
            .get("browser_download_url")
            .and_then(Value::as_str)
            .ok_or_else(|| "Invalid release asset metadata".to_string())?;
        if digest != format!("sha256:{}", release.sha256) || download_url != release.download_url()
        {
            return Err("Invalid release asset metadata".into());
        }

        Ok(Some(release))
    }

    /// Parses and validates a cached release JSON entry produced by [`Self::cache_entry`].
    pub fn from_cache(
        entry: &str,
        installed_code: u64,
        platform: ReleasePlatform,
    ) -> Result<Option<Self>, String> {
        let json: Value =
            serde_json::from_str(entry).map_err(|err| format!("Invalid cache entry: {err}"))?;
        let tag = json
            .get("tag")
            .and_then(Value::as_str)
            .ok_or_else(|| "Missing cached tag".to_string())?;
        let Some(code) = version_code(tag) else {
            return Ok(None);
        };
        if code <= installed_code {
            return Ok(None);
        }

        let size = json
            .get("size")
            .and_then(Value::as_u64)
            .ok_or_else(|| "Missing cached size".to_string())?;
        let sha256 = json
            .get("sha256")
            .and_then(Value::as_str)
            .ok_or_else(|| "Missing cached sha256".to_string())?;

        Self::validated(tag.to_string(), code, size, sha256.to_string(), platform).map(Some)
    }

    fn validated(
        tag: String,
        version_code: u64,
        size: u64,
        sha256: String,
        platform: ReleasePlatform,
    ) -> Result<Self, String> {
        if !(1..=MAX_ASSET_BYTES).contains(&size) || !is_valid_sha256(&sha256) {
            return Err("Invalid release size or checksum".into());
        }
        Ok(Self {
            tag,
            version_code,
            size,
            sha256,
            platform,
        })
    }
}

/// Parses a strict `vX.Y.Z` tag into a monotonic numeric version code:
/// `major * 1_000_000 + minor * 1_000 + patch` in `1..=2_100_000_000`.
///
/// Rules (exact match to `GithubRelease.kt`):
/// - `major`: `0` or `[1-9][0-9]{0,3}` (`0..=9999`)
/// - `minor`: `0` or `[1-9][0-9]{0,2}` (`0..=999`)
/// - `patch`: `0` or `[1-9][0-9]{0,2}` (`0..=999`)
/// - No leading zeros on multi-digit components, no suffixes or extra dots.
pub fn version_code(tag: &str) -> Option<u64> {
    let rest = tag.strip_prefix('v')?;
    let mut parts = rest.split('.');
    let major_s = parts.next()?;
    let minor_s = parts.next()?;
    let patch_s = parts.next()?;
    if parts.next().is_some() {
        return None;
    }

    let major = parse_version_component(major_s, 4)?;
    let minor = parse_version_component(minor_s, 3)?;
    let patch = parse_version_component(patch_s, 3)?;

    let code = major
        .checked_mul(1_000_000)?
        .checked_add(minor.checked_mul(1_000)?)?
        .checked_add(patch)?;

    (1..=2_100_000_000).contains(&code).then_some(code)
}

fn parse_version_component(s: &str, max_digits: usize) -> Option<u64> {
    if s.is_empty() || s.len() > max_digits {
        return None;
    }
    if s.len() > 1 && s.starts_with('0') {
        return None;
    }
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u64>().ok()
}

fn is_valid_sha256(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Validates that `url` uses HTTPS, default/443 port, no userinfo, and an allowlisted host.
pub fn validate_github_url(raw: &str, allowed_hosts: &[&str]) -> Result<Url, String> {
    let url = Url::parse(raw).map_err(|_| "Unexpected GitHub URL".to_string())?;
    check_parsed_url(&url, allowed_hosts)?;
    Ok(url)
}

fn check_parsed_url(url: &Url, allowed_hosts: &[&str]) -> Result<(), String> {
    let host = url.host_str().unwrap_or("");
    let valid_scheme = url.scheme() == "https";
    let valid_host = allowed_hosts.contains(&host);
    let valid_userinfo = url.username().is_empty() && url.password().is_none();
    let valid_port = matches!(url.port(), None | Some(443));

    if !valid_scheme || !valid_host || !valid_userinfo || !valid_port {
        return Err("Unexpected GitHub URL".into());
    }
    Ok(())
}

/// HTTPS client for querying GitHub Releases and downloading verified release binaries.
pub struct GithubReleaseClient {
    agent: Agent,
    platform: ReleasePlatform,
}

impl Default for GithubReleaseClient {
    fn default() -> Self {
        Self::new(ReleasePlatform::current())
    }
}

impl GithubReleaseClient {
    pub fn new(platform: ReleasePlatform) -> Self {
        ensure_rustls_provider();

        let tls = TlsConfig::builder()
            .provider(TlsProvider::Rustls)
            .root_certs(RootCerts::WebPki)
            .build();

        let config = Agent::config_builder()
            .max_redirects(0)
            .http_status_as_error(false)
            .https_only(true)
            .timeout_connect(Some(REQUEST_TIMEOUT))
            .timeout_per_read(Some(REQUEST_TIMEOUT))
            .tls_config(tls)
            .build();

        Self {
            agent: config.into(),
            platform,
        }
    }

    pub fn platform(&self) -> ReleasePlatform {
        self.platform
    }

    /// Fetches `/releases/latest` from GitHub and validates whether a newer release is available.
    pub fn latest(&self, installed_code: u64) -> Result<Option<GithubRelease>, String> {
        let resp = self.request(LATEST_URL, API_HOSTS, "application/vnd.github+json")?;
        let status = resp.status().as_u16();
        if status == 404 {
            return Ok(None);
        }
        if status != 200 {
            return Err(format!("GitHub returned HTTP {status}"));
        }

        let mut reader = resp.into_body().into_reader();
        let mut buf = Vec::new();
        copy_limited(&mut reader, Some(&mut buf), MAX_METADATA_BYTES, None)?;

        let json: Value = serde_json::from_slice(&buf)
            .map_err(|err| format!("Invalid GitHub JSON response: {err}"))?;
        GithubRelease::from_latest(&json, installed_code, self.platform)
    }

    /// Streams `release` into `destination`, enforcing exact byte size and SHA-256 digest.
    pub fn download(&self, release: &GithubRelease, destination: &Path) -> Result<(), String> {
        let url = release.download_url();
        let resp = self.request(&url, DOWNLOAD_HOSTS, "application/octet-stream")?;
        let status = resp.status().as_u16();
        if status != 200 {
            return Err(format!("GitHub returned HTTP {status}"));
        }

        let mut reader = resp.into_body().into_reader();
        let mut file = File::create(destination)
            .map_err(|err| format!("Could not create download destination: {err}"))?;
        let mut hasher = Sha256::new();
        let size = copy_limited(&mut reader, Some(&mut file), release.size, Some(&mut hasher))?;
        file.flush()
            .map_err(|err| format!("Could not flush downloaded file: {err}"))?;

        let actual_hex = sha256_hex(hasher);
        if size != release.size || actual_hex != release.sha256 {
            return Err("Release asset checksum mismatch".into());
        }

        Ok(())
    }

    /// Returns `true` if `path` is a regular file matching `release.size` and `release.sha256`.
    pub fn matches(&self, release: &GithubRelease, path: &Path) -> bool {
        let Ok(meta) = std::fs::metadata(path) else {
            return false;
        };
        if !meta.is_file() || meta.len() != release.size {
            return false;
        }
        let Ok(mut file) = File::open(path) else {
            return false;
        };
        let mut hasher = Sha256::new();
        let Ok(size) = copy_limited(&mut file, None, release.size, Some(&mut hasher)) else {
            return false;
        };
        size == release.size && sha256_hex(hasher) == release.sha256
    }

    fn request(
        &self,
        address: &str,
        allowed_hosts: &[&str],
        accept: &str,
    ) -> Result<ureq::http::Response<ureq::Body>, String> {
        let mut url = validate_github_url(address, allowed_hosts)?;

        for _ in 0..MAX_REDIRECTS {
            check_parsed_url(&url, allowed_hosts)?;
            let resp = self
                .agent
                .get(url.as_str())
                .header("Accept", accept)
                .header("User-Agent", self.platform.user_agent())
                .call()
                .map_err(|err| format!("GitHub request failed: {err}"))?;

            let status = resp.status().as_u16();
            if !(300..=399).contains(&status) {
                return Ok(resp);
            }

            let location = resp
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| "Missing GitHub redirect".to_string())?;
            url = url
                .join(location)
                .map_err(|_| "Unexpected GitHub URL".to_string())?;
        }

        Err("Too many GitHub redirects".into())
    }
}

fn copy_limited(
    input: &mut dyn Read,
    mut output: Option<&mut dyn Write>,
    limit: u64,
    mut hasher: Option<&mut Sha256>,
) -> Result<u64, String> {
    let mut buffer = [0u8; 16 * 1024];
    let mut total = 0u64;

    loop {
        let count = match input.read(&mut buffer) {
            Ok(0) => return Ok(total),
            Ok(n) => n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(format!("I/O error while reading GitHub response: {err}")),
        };

        total = total.saturating_add(count as u64);
        if total > limit {
            return Err("GitHub response exceeded its size limit".into());
        }

        let chunk = &buffer[..count];
        if let Some(out) = output.as_deref_mut() {
            out.write_all(chunk)
                .map_err(|err| format!("I/O error while writing update file: {err}"))?;
        }
        if let Some(digest) = hasher.as_deref_mut() {
            digest.update(chunk);
        }
    }
}

fn sha256_hex(hasher: Sha256) -> String {
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}
