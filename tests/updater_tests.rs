use std::fmt::Write as _;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use magic_pizza_cats::updater::release::{MAX_ASSET_BYTES, validate_github_url};
use magic_pizza_cats::updater::{
    GithubRelease, GithubReleaseClient, ReleasePlatform, UpdateState, UpdateStatus, version_code,
};

fn valid_sha256() -> String {
    "a".repeat(64)
}

fn asset_for(platform: ReleasePlatform, tag: &str, suffix: &str) -> Value {
    let name = match platform {
        ReleasePlatform::Android => format!("MagicPizzaCats-Android-{tag}{suffix}.apk"),
        ReleasePlatform::Windows => format!("MagicPizzaCats-Windows-{tag}{suffix}.exe"),
    };
    json!({
        "name": name,
        "state": "uploaded",
        "size": 123_456,
        "digest": format!("sha256:{}", valid_sha256()),
        "browser_download_url": format!(
            "https://github.com/tryjumping1993/magic-pizza-cats/releases/download/{tag}/{name}"
        ),
    })
}

fn release_for(platform: ReleasePlatform) -> Value {
    json!({
        "draft": false,
        "prerelease": false,
        "tag_name": "v0.1.0",
        "assets": [
            asset_for(platform, "v0.1.0", "-debug"),
            asset_for(platform, "v0.1.0", ""),
        ],
    })
}

fn multi_platform_release(tag: &str) -> Value {
    json!({
        "draft": false,
        "prerelease": false,
        "tag_name": tag,
        "assets": [
            asset_for(ReleasePlatform::Android, tag, "-debug"),
            asset_for(ReleasePlatform::Android, tag, ""),
            asset_for(ReleasePlatform::Windows, tag, "-debug"),
            asset_for(ReleasePlatform::Windows, tag, ""),
        ],
    })
}

// ---------------------------------------------------------------------------
// Ported from GithubReleaseTest.kt (run for BOTH Android and Windows)
// ---------------------------------------------------------------------------

#[test]
fn selects_the_signed_asset_name_and_round_trips_the_cache_android() {
    let update = GithubRelease::from_latest(&release_for(ReleasePlatform::Android), 999, ReleasePlatform::Android)
        .expect("valid Android release")
        .expect("update should be selected");

    assert_eq!(update.version_code, 1000);
    assert_eq!(update.version_name(), "0.1.0");
    assert_eq!(update.asset_name(), "MagicPizzaCats-Android-v0.1.0.apk");
    assert_eq!(
        GithubRelease::from_cache(&update.cache_entry(), 999, ReleasePlatform::Android)
            .expect("valid cache entry"),
        Some(update.clone()),
    );
    assert_eq!(
        GithubRelease::from_cache(&update.cache_entry(), 1000, ReleasePlatform::Android)
            .expect("valid cache entry at same version"),
        None,
    );
}

#[test]
fn selects_the_signed_asset_name_and_round_trips_the_cache_windows() {
    let update = GithubRelease::from_latest(&release_for(ReleasePlatform::Windows), 999, ReleasePlatform::Windows)
        .expect("valid Windows release")
        .expect("update should be selected");

    assert_eq!(update.version_code, 1000);
    assert_eq!(update.version_name(), "0.1.0");
    assert_eq!(update.asset_name(), "MagicPizzaCats-Windows-v0.1.0.exe");
    assert_eq!(
        GithubRelease::from_cache(&update.cache_entry(), 999, ReleasePlatform::Windows)
            .expect("valid cache entry"),
        Some(update.clone()),
    );
    assert_eq!(
        GithubRelease::from_cache(&update.cache_entry(), 1000, ReleasePlatform::Windows)
            .expect("valid cache entry at same version"),
        None,
    );
}

#[test]
fn skips_same_or_older_versions_and_unpublished_releases_both_platforms() {
    for platform in [ReleasePlatform::Android, ReleasePlatform::Windows] {
        let base = release_for(platform);

        assert_eq!(
            GithubRelease::from_latest(&base, 1000, platform).unwrap(),
            None
        );
        assert_eq!(
            GithubRelease::from_latest(&base, 1001, platform).unwrap(),
            None
        );

        let mut draft = base.clone();
        draft["draft"] = json!(true);
        assert_eq!(
            GithubRelease::from_latest(&draft, 1, platform).unwrap(),
            None
        );

        let mut prerelease = base.clone();
        prerelease["prerelease"] = json!(true);
        assert_eq!(
            GithubRelease::from_latest(&prerelease, 1, platform).unwrap(),
            None
        );

        let mut rc = base.clone();
        rc["tag_name"] = json!("v0.1.0-rc.1");
        assert_eq!(GithubRelease::from_latest(&rc, 1, platform).unwrap(), None);
    }
}

#[test]
fn refuses_debug_only_releases_both_platforms() {
    for platform in [ReleasePlatform::Android, ReleasePlatform::Windows] {
        let mut debug_only = release_for(platform);
        debug_only["assets"] = json!([asset_for(platform, "v0.1.0", "-debug")]);
        assert!(
            GithubRelease::from_latest(&debug_only, 1, platform).is_err(),
            "debug-only release should fail for {platform:?}"
        );
    }
}

#[test]
fn rejects_download_urls_outside_this_repository_both_platforms() {
    for platform in [ReleasePlatform::Android, ReleasePlatform::Windows] {
        let mut asset = asset_for(platform, "v0.1.0", "");
        asset["browser_download_url"] = json!(format!(
            "https://github.com/other/repo/releases/download/v0.1.0/update.{}",
            platform.file_extension()
        ));
        let mut rel = release_for(platform);
        rel["assets"] = json!([asset]);
        assert!(
            GithubRelease::from_latest(&rel, 1, platform).is_err(),
            "foreign repo download URL must be rejected for {platform:?}"
        );
    }
}

#[test]
fn requires_a_release_asset_checksum_both_platforms() {
    for platform in [ReleasePlatform::Android, ReleasePlatform::Windows] {
        let mut asset = asset_for(platform, "v0.1.0", "");
        asset["digest"] = Value::Null;
        let mut rel = release_for(platform);
        rel["assets"] = json!([asset]);
        assert!(
            GithubRelease::from_latest(&rel, 1, platform).is_err(),
            "missing digest must be rejected for {platform:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Additional edge-case coverage
// ---------------------------------------------------------------------------

#[test]
fn selects_windows_exe_and_android_apk_independently_from_multi_platform_release() {
    let rel = multi_platform_release("v1.2.3");

    let win = GithubRelease::from_latest(&rel, 1_000_000, ReleasePlatform::Windows)
        .expect("Windows selection should succeed")
        .expect("Windows update expected");
    assert_eq!(win.version_code, 1_002_003);
    assert_eq!(win.asset_name(), "MagicPizzaCats-Windows-v1.2.3.exe");
    assert_eq!(
        win.download_url(),
        "https://github.com/tryjumping1993/magic-pizza-cats/releases/download/v1.2.3/MagicPizzaCats-Windows-v1.2.3.exe"
    );

    let android = GithubRelease::from_latest(&rel, 1_000_000, ReleasePlatform::Android)
        .expect("Android selection should succeed")
        .expect("Android update expected");
    assert_eq!(android.version_code, 1_002_003);
    assert_eq!(android.asset_name(), "MagicPizzaCats-Android-v1.2.3.apk");
    assert_eq!(
        android.download_url(),
        "https://github.com/tryjumping1993/magic-pizza-cats/releases/download/v1.2.3/MagicPizzaCats-Android-v1.2.3.apk"
    );
}

#[test]
fn version_code_edge_cases() {
    assert_eq!(version_code("v0.0.1"), Some(1));
    assert_eq!(version_code("v0.1.0"), Some(1_000));
    assert_eq!(version_code("v1.0.0"), Some(1_000_000));
    assert_eq!(version_code("v12.34.56"), Some(12_034_056));
    assert_eq!(version_code("v2100.0.0"), Some(2_100_000_000));
    assert_eq!(version_code("v2099.999.999"), Some(2_099_999_999));

    // Out-of-range or malformed tags
    assert_eq!(version_code("v0.0.0"), None);
    assert_eq!(version_code("v2100.0.1"), None);
    assert_eq!(version_code("v9999.999.999"), None);
    assert_eq!(version_code("v10000.0.0"), None);
    assert_eq!(version_code("v1.1000.0"), None);
    assert_eq!(version_code("v1.0.1000"), None);
    assert_eq!(version_code("v01.0.0"), None);
    assert_eq!(version_code("v0.01.0"), None);
    assert_eq!(version_code("v0.0.01"), None);
    assert_eq!(version_code("0.1.0"), None);
    assert_eq!(version_code("v1.2"), None);
    assert_eq!(version_code("v1.2.3.4"), None);
    assert_eq!(version_code("v0.1.0-rc.1"), None);
    assert_eq!(version_code("v0.1.0+build"), None);
    assert_eq!(version_code(""), None);
}

#[test]
fn rejects_invalid_digests_sizes_states_and_duplicates() {
    for platform in [ReleasePlatform::Android, ReleasePlatform::Windows] {
        // Uppercase SHA-256 hex rejected
        let mut upper = asset_for(platform, "v0.1.0", "");
        upper["digest"] = json!(format!("sha256:{}", "A".repeat(64)));
        let mut rel = release_for(platform);
        rel["assets"] = json!([upper]);
        assert!(GithubRelease::from_latest(&rel, 1, platform).is_err());

        // Missing sha256: prefix rejected
        let mut no_prefix = asset_for(platform, "v0.1.0", "");
        no_prefix["digest"] = json!(valid_sha256());
        rel["assets"] = json!([no_prefix]);
        assert!(GithubRelease::from_latest(&rel, 1, platform).is_err());

        // Short SHA-256 rejected
        let mut short_hash = asset_for(platform, "v0.1.0", "");
        short_hash["digest"] = json!(format!("sha256:{}", "a".repeat(63)));
        rel["assets"] = json!([short_hash]);
        assert!(GithubRelease::from_latest(&rel, 1, platform).is_err());

        // Zero-byte asset rejected
        let mut zero_size = asset_for(platform, "v0.1.0", "");
        zero_size["size"] = json!(0);
        rel["assets"] = json!([zero_size]);
        assert!(GithubRelease::from_latest(&rel, 1, platform).is_err());

        // Over 64 MiB asset rejected
        let mut huge_size = asset_for(platform, "v0.1.0", "");
        huge_size["size"] = json!(MAX_ASSET_BYTES + 1);
        rel["assets"] = json!([huge_size]);
        assert!(GithubRelease::from_latest(&rel, 1, platform).is_err());

        // Non-uploaded asset state rejected
        let mut starter = asset_for(platform, "v0.1.0", "");
        starter["state"] = json!("starter");
        rel["assets"] = json!([starter]);
        assert!(GithubRelease::from_latest(&rel, 1, platform).is_err());

        // Duplicate matching assets rejected
        let valid_a = asset_for(platform, "v0.1.0", "");
        let valid_b = asset_for(platform, "v0.1.0", "");
        rel["assets"] = json!([valid_a, valid_b]);
        assert!(GithubRelease::from_latest(&rel, 1, platform).is_err());

        // Mismatched tag in download URL rejected
        let mut wrong_tag_url = asset_for(platform, "v0.1.0", "");
        wrong_tag_url["browser_download_url"] = json!(format!(
            "https://github.com/tryjumping1993/magic-pizza-cats/releases/download/v0.2.0/{}",
            platform.asset_name("v0.1.0")
        ));
        rel["assets"] = json!([wrong_tag_url]);
        assert!(GithubRelease::from_latest(&rel, 1, platform).is_err());
    }
}

#[test]
fn cache_round_trip_rejects_corrupted_entries() {
    assert!(GithubRelease::from_cache("not-json", 1, ReleasePlatform::Windows).is_err());

    let bad_hash = json!({
        "tag": "v0.2.0",
        "size": 1024,
        "sha256": "zzzz",
    })
    .to_string();
    assert!(GithubRelease::from_cache(&bad_hash, 1, ReleasePlatform::Windows).is_err());

    let bad_size = json!({
        "tag": "v0.2.0",
        "size": MAX_ASSET_BYTES + 1,
        "sha256": valid_sha256(),
    })
    .to_string();
    assert!(GithubRelease::from_cache(&bad_size, 1, ReleasePlatform::Android).is_err());

    let non_semver_tag = json!({
        "tag": "nightly-2026",
        "size": 1024,
        "sha256": valid_sha256(),
    })
    .to_string();
    assert_eq!(
        GithubRelease::from_cache(&non_semver_tag, 1, ReleasePlatform::Android).unwrap(),
        None
    );
}

#[test]
fn client_matches_verifies_file_size_and_sha256() {
    let payload = b"magic-pizza-cats-test-binary-payload";
    let mut hasher = Sha256::new();
    hasher.update(payload);
    let mut digest = String::with_capacity(64);
    for b in hasher.finalize() {
        let _ = write!(&mut digest, "{b:02x}");
    }

    let release = GithubRelease {
        tag: "v0.2.0".into(),
        version_code: 2_000,
        size: payload.len() as u64,
        sha256: digest,
        platform: ReleasePlatform::Windows,
    };

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temp_path = std::env::temp_dir().join(format!(
        "mpc-updater-test-{}-{nonce}.exe",
        std::process::id()
    ));

    let client = GithubReleaseClient::new(ReleasePlatform::Windows);
    assert!(!client.matches(&release, &temp_path));

    fs::write(&temp_path, payload).expect("write temp payload");
    assert!(client.matches(&release, &temp_path));

    fs::write(&temp_path, b"corrupted-payload-with-wrong-bytes!!").expect("overwrite temp payload");
    assert!(!client.matches(&release, &temp_path));

    let _ = fs::remove_file(&temp_path);
}

#[test]
fn url_validation_enforces_https_port_userinfo_and_host_allowlist() {
    let api_hosts = &["api.github.com"];
    let dl_hosts = &[
        "github.com",
        "release-assets.githubusercontent.com",
        "objects.githubusercontent.com",
    ];

    assert!(validate_github_url(
        "https://api.github.com/repos/tryjumping1993/magic-pizza-cats/releases/latest",
        api_hosts
    )
    .is_ok());
    assert!(validate_github_url(
        "https://github.com:443/tryjumping1993/magic-pizza-cats/releases/download/v0.1.0/MagicPizzaCats-Windows-v0.1.0.exe",
        dl_hosts
    )
    .is_ok());
    assert!(validate_github_url(
        "https://objects.githubusercontent.com/github-production-release-asset/123",
        dl_hosts
    )
    .is_ok());

    // HTTP (not HTTPS)
    assert!(validate_github_url("http://api.github.com/repos/a/b", api_hosts).is_err());
    // Non-443 port
    assert!(validate_github_url("https://api.github.com:8443/repos/a/b", api_hosts).is_err());
    // Embedded userinfo
    assert!(validate_github_url("https://user@api.github.com/repos/a/b", api_hosts).is_err());
    assert!(validate_github_url("https://user:pass@github.com/a/b", dl_hosts).is_err());
    // Untrusted host
    assert!(validate_github_url("https://evil.example.com/a/b", dl_hosts).is_err());
    assert!(validate_github_url("https://github.com/a/b", api_hosts).is_err());
}

#[test]
fn update_state_helpers_and_platform_status_text() {
    let ready = UpdateState {
        status: UpdateStatus::Ready,
        installed: "0.1.0".into(),
        available: Some("0.2.0".into()),
    };
    assert!(ready.has_update());
    assert!(!ready.is_busy());
    assert_eq!(
        ready.status_text_for(ReleasePlatform::Windows),
        "v0.2.0 ready to install"
    );

    let checking = UpdateState {
        status: UpdateStatus::Checking,
        installed: "0.1.0".into(),
        available: None,
    };
    assert!(!checking.has_update());
    assert!(checking.is_busy());

    let permission = UpdateState {
        status: UpdateStatus::Permission,
        installed: "0.1.0".into(),
        available: Some("0.2.0".into()),
    };
    assert!(permission.has_update());
    assert_eq!(
        permission.status_text_for(ReleasePlatform::Android),
        "Allow installs in Android Settings"
    );

    let failed = UpdateState {
        status: UpdateStatus::InstallFailed,
        installed: "0.1.0".into(),
        available: Some("0.2.0".into()),
    };
    assert!(failed.has_update());
    assert_eq!(
        failed.status_text_for(ReleasePlatform::Android),
        "Could not open Android installer"
    );
    assert_eq!(
        failed.status_text_for(ReleasePlatform::Windows),
        "Could not install update"
    );
}
