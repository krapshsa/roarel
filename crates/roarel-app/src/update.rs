use std::fmt;
use std::path::PathBuf;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const GITHUB_REPO: &str = match option_env!("ROAREL_GITHUB_REPO") {
	Some(r) => r,
	None => "krapshsa/roarel",
};

pub fn releases_page_url() -> String {
	format!("https://github.com/{GITHUB_REPO}/releases")
}

pub const fn supports_updates() -> bool {
	cfg!(feature = "official-release")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
	pub version: String,
	pub html_url: String,
	pub download_url: String,
	pub sha256: String,
	pub asset_size: Option<u64>,
	pub notes: Option<String>,
}

#[cfg_attr(not(feature = "official-release"), allow(dead_code))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckOutcome {
	UpToDate,
	Available(Box<ReleaseInfo>),
}

#[cfg_attr(not(feature = "official-release"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateProgress {
	Downloading {
		downloaded: u64,
		total: Option<u64>,
	},
	Extracting,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedUpdate {
	pub version: String,
	pub html_url: String,
	pub staged_dir: PathBuf,
	pub file_hashes: Vec<(String, String)>,
}

#[cfg_attr(not(feature = "official-release"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateFailure {
	Network,
	RateLimited,
	NotWritable,
	Integrity,
	ApplyFailed,
	Generic,
}

#[derive(Debug)]
pub struct UpdateError {
	pub kind: UpdateFailure,
	pub detail: anyhow::Error,
}

impl UpdateError {
	pub(crate) fn new(kind: UpdateFailure, detail: anyhow::Error) -> Self {
		Self { kind, detail }
	}

	#[cfg(feature = "official-release")]
	pub(crate) fn network(detail: anyhow::Error) -> Self {
		Self::new(UpdateFailure::Network, detail)
	}

	#[cfg(feature = "official-release")]
	pub(crate) fn rate_limited(detail: anyhow::Error) -> Self {
		Self::new(UpdateFailure::RateLimited, detail)
	}

	#[cfg(feature = "official-release")]
	pub(crate) fn not_writable(detail: anyhow::Error) -> Self {
		Self::new(UpdateFailure::NotWritable, detail)
	}

	#[cfg(feature = "official-release")]
	pub(crate) fn integrity(detail: anyhow::Error) -> Self {
		Self::new(UpdateFailure::Integrity, detail)
	}

	#[cfg(feature = "official-release")]
	pub(crate) fn apply_failed(detail: anyhow::Error) -> Self {
		Self::new(UpdateFailure::ApplyFailed, detail)
	}

	pub(crate) fn generic(detail: anyhow::Error) -> Self {
		Self::new(UpdateFailure::Generic, detail)
	}
}

impl fmt::Display for UpdateError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}", self.detail)
	}
}

impl std::error::Error for UpdateError {
	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		Some(self.detail.as_ref())
	}
}

#[cfg(feature = "official-release")]
#[path = "update_official.rs"]
mod imp;

#[cfg(feature = "official-release")]
pub use imp::{
	check_for_updates, cleanup_stale_updates, download_and_stage, launch_updater,
	maybe_run_updater_mode,
};

#[cfg(not(feature = "official-release"))]
pub fn check_for_updates() -> Result<CheckOutcome, UpdateError> {
	Ok(CheckOutcome::UpToDate)
}

#[cfg(not(feature = "official-release"))]
pub fn download_and_stage(
	_release: &ReleaseInfo,
	_on_progress: impl FnMut(UpdateProgress),
) -> Result<StagedUpdate, UpdateError> {
	Err(UpdateError::generic(anyhow::anyhow!(
		"self-update is only available in official Windows x64 release builds"
	)))
}

#[cfg(not(feature = "official-release"))]
pub fn launch_updater(_staged: &StagedUpdate) -> Result<(), UpdateError> {
	Err(UpdateError::generic(anyhow::anyhow!(
		"self-update is only available in official Windows x64 release builds"
	)))
}

#[cfg(not(feature = "official-release"))]
pub fn maybe_run_updater_mode() -> Option<i32> {
	None
}

#[cfg(not(feature = "official-release"))]
pub fn cleanup_stale_updates() {}
