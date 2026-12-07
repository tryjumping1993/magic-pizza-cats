pub mod manager;
pub mod release;

pub use manager::{ReleaseUpdater, UpdateState, UpdateStatus};
pub use release::{GithubRelease, GithubReleaseClient, ReleasePlatform, version_code};
