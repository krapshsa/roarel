use super::{
	CURRENT_VERSION, CheckOutcome, GITHUB_REPO, ReleaseInfo, StagedUpdate, UpdateError,
	UpdateProgress, supports_updates,
};
use anyhow::anyhow;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Once;
use std::time::Duration;
use url::Url;


const WINDOWS_ASSET_NAME: &str = "roarel-windows-x64.zip";
const CHECKSUM_ASSET_NAMES: [&str; 2] = ["roarel-windows-x64.zip.sha256", "SHA256SUMS"];
const PACKAGE_BINARIES: [&str; 5] = [
	"roarel.exe",
	"msvcp140.dll",
	"msvcp140_1.dll",
	"vcruntime140.dll",
	"vcruntime140_1.dll",
];
const MAX_PACKAGE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_CHECKSUM_BYTES: u64 = 64 * 1024;
const MAX_REDIRECTS: usize = 5;
const APPLY_UPDATE_FLAG: &str = "--apply-update";
const ACTIVE_PID_FILE: &str = ".active-pid";

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct SemVer {
	major: u64,
	minor: u64,
	patch: u64,
}

impl fmt::Display for SemVer {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
	}
}

fn parse_semver(raw: &str) -> Option<SemVer> {
	let trimmed = raw.trim();
	let body = trimmed
		.strip_prefix('v')
		.or_else(|| trimmed.strip_prefix('V'))
		.unwrap_or(trimmed);
	let mut parts = body.split('.');
	let major = parse_numeric_part(parts.next()?)?;
	let minor = parse_numeric_part(parts.next()?)?;
	let patch = parse_numeric_part(parts.next()?)?;
	if parts.next().is_some() {
		return None;
	}
	Some(SemVer {
		major,
		minor,
		patch,
	})
}

fn parse_numeric_part(part: &str) -> Option<u64> {
	if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
		return None;
	}
	part.parse::<u64>().ok()
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
	tag_name: String,
	#[serde(default)]
	draft: bool,
	#[serde(default)]
	prerelease: bool,
	html_url: String,
	#[serde(default)]
	body: Option<String>,
	#[serde(default)]
	assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
	name: String,
	browser_download_url: String,
	#[serde(default)]
	size: Option<u64>,
	#[serde(default)]
	digest: Option<String>,
}

fn ensure_rustls_provider() {
	static INIT: Once = Once::new();
	INIT.call_once(|| {
		#[allow(deprecated)]
		let _ = rustls::crypto::ring::default_provider().install_default();
	});
}

fn build_http_agent(for_download: bool) -> ureq::Agent {
	ensure_rustls_provider();
	let tls = ureq::tls::TlsConfig::builder()
		.provider(ureq::tls::TlsProvider::Rustls)
		.root_certs(ureq::tls::RootCerts::WebPki)
		.build();
	let mut builder = ureq::Agent::config_builder()
		.tls_config(tls)
		.max_redirects(0)
		.http_status_as_error(false);
	if for_download {
		builder = builder
			.timeout_connect(Some(Duration::from_secs(15)))
			.timeout_recv_response(Some(Duration::from_secs(30)))
			.timeout_recv_body(Some(Duration::from_secs(300)));
	} else {
		builder = builder.timeout_global(Some(Duration::from_secs(20)));
	}
	builder.build().into()
}

fn user_agent() -> String {
	format!("roarel/{CURRENT_VERSION}")
}

fn validate_https_url(raw: &str) -> Result<Url, UpdateError> {
	let parsed = Url::parse(raw)
		.map_err(|e| UpdateError::integrity(anyhow!("invalid URL '{raw}': {e}")))?;
	if parsed.scheme() != "https" {
		return Err(UpdateError::integrity(anyhow!(
			"refusing non-HTTPS URL '{raw}'"
		)));
	}
	if !parsed.username().is_empty() || parsed.password().is_some() {
		return Err(UpdateError::integrity(anyhow!(
			"refusing URL with embedded credentials"
		)));
	}
	if parsed.host().is_none() {
		return Err(UpdateError::integrity(anyhow!(
			"refusing URL without host '{raw}'"
		)));
	}
	Ok(parsed)
}

fn validate_repo_release_url(raw: &str) -> Result<Url, UpdateError> {
	let expected_prefix = format!("https://github.com/{GITHUB_REPO}/releases/");
	if !raw.starts_with(&expected_prefix) {
		return Err(UpdateError::integrity(anyhow!(
			"release URL '{raw}' does not belong to {expected_prefix}"
		)));
	}
	validate_https_url(raw)
}

fn http_get_https_only(
	agent: &ureq::Agent,
	initial_url: &str,
	github_api: bool,
) -> Result<(u16, ureq::http::Response<ureq::Body>), UpdateError> {
	let mut current_url = validate_https_url(initial_url)?;
	let ua = user_agent();

	for hop in 0..=MAX_REDIRECTS {
		let mut req = agent.get(current_url.as_str()).header("User-Agent", &ua);
		if github_api && current_url.host_str() == Some("api.github.com") {
			req = req
				.header("Accept", "application/vnd.github+json")
				.header("X-GitHub-Api-Version", "2022-11-28");
		}
		let resp = req
			.call()
			.map_err(|e| UpdateError::network(anyhow!("HTTP request failed: {e}")))?;
		let status = resp.status().as_u16();
		if matches!(status, 301 | 302 | 303 | 307 | 308) {
			if hop == MAX_REDIRECTS {
				return Err(UpdateError::network(anyhow!(
					"exceeded maximum redirects ({MAX_REDIRECTS})"
				)));
			}
			let location = resp
				.headers()
				.get("location")
				.and_then(|v| v.to_str().ok())
				.ok_or_else(|| {
					UpdateError::network(anyhow!("redirect {status} missing Location header"))
				})?;
			let next = current_url
				.join(location)
				.map_err(|e| UpdateError::network(anyhow!("invalid redirect URL: {e}")))?;
			current_url = validate_https_url(next.as_str())?;
			continue;
		}
		return Ok((status, resp));
	}

	Err(UpdateError::network(anyhow!("redirect loop detected")))
}

fn is_rate_limited(status: u16, resp: &ureq::http::Response<ureq::Body>) -> bool {
	if status == 429 {
		return true;
	}
	if status == 403
		&& resp
			.headers()
			.get("x-ratelimit-remaining")
			.and_then(|v| v.to_str().ok())
			== Some("0")
	{
		return true;
	}
	false
}

fn read_bounded_string(
	mut reader: impl Read,
	max_bytes: u64,
) -> Result<String, UpdateError> {
	let mut limited = reader.by_ref().take(max_bytes + 1);
	let mut buf = Vec::new();
	limited
		.read_to_end(&mut buf)
		.map_err(|e| UpdateError::network(anyhow!("failed reading response body: {e}")))?;
	if buf.len() as u64 > max_bytes {
		return Err(UpdateError::integrity(anyhow!(
			"response body exceeded {max_bytes} byte limit"
		)));
	}
	String::from_utf8(buf)
		.map_err(|e| UpdateError::integrity(anyhow!("response body was not valid UTF-8: {e}")))
}

fn is_valid_sha256_hex(s: &str) -> bool {
	s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn parse_sha256_digest(digest: &str) -> Option<String> {
	let trimmed = digest.trim();
	let hex = trimmed
		.strip_prefix("sha256:")
		.or_else(|| trimmed.strip_prefix("SHA256:"))?;
	if is_valid_sha256_hex(hex) {
		Some(hex.to_ascii_lowercase())
	} else {
		None
	}
}

fn parse_sha256_from_checksum_text(text: &str, target_asset: &str) -> Option<String> {
	let lines: Vec<&str> = text
		.lines()
		.map(str::trim)
		.filter(|line| !line.is_empty() && !line.starts_with('#'))
		.collect();

	if lines.len() == 1 && is_valid_sha256_hex(lines[0]) {
		return Some(lines[0].to_ascii_lowercase());
	}

	for line in &lines {
		let mut parts = line.split_whitespace();
		let Some(first) = parts.next() else {
			continue;
		};
		if !is_valid_sha256_hex(first) {
			continue;
		}
		if let Some(raw_name) = parts.next() {
			let cleaned = raw_name
				.trim_start_matches('*')
				.trim_start_matches("./")
				.rsplit(['/', '\\'])
				.next()
				.unwrap_or(raw_name);
			if cleaned.eq_ignore_ascii_case(target_asset) {
				return Some(first.to_ascii_lowercase());
			}
		}
	}

	None
}

fn truncate_release_notes(raw: Option<&str>) -> Option<String> {
	let text = raw?.trim();
	if text.is_empty() {
		return None;
	}
	const MAX_LINES: usize = 8;
	const MAX_CHARS: usize = 600;

	let mut out = String::new();
	let mut truncated = false;
	let mut line_count = 0usize;

	for raw_line in text.lines() {
		let line = raw_line.trim_end();
		if line_count == 0 && line.trim().is_empty() {
			continue;
		}
		if line_count >= MAX_LINES {
			truncated = true;
			break;
		}
		if !out.is_empty() {
			if out.chars().count() + 1 > MAX_CHARS {
				truncated = true;
				break;
			}
			out.push('\n');
		}
		let remaining = MAX_CHARS.saturating_sub(out.chars().count());
		let line_chars = line.chars().count();
		if line_chars > remaining {
			out.extend(line.chars().take(remaining));
			truncated = true;
			break;
		}
		out.push_str(line);
		line_count += 1;
	}

	let trimmed = out.trim().to_string();
	if trimmed.is_empty() {
		return None;
	}
	if truncated {
		Some(format!("{trimmed}…"))
	} else {
		Some(trimmed)
	}
}

fn parse_release_check<F>(
	release: &GithubRelease,
	current_version: &str,
	fetch_checksum: F,
) -> Result<CheckOutcome, UpdateError>
where
	F: FnOnce(&str) -> Result<String, UpdateError>,
{
	if release.draft || release.prerelease {
		return Ok(CheckOutcome::UpToDate);
	}

	let current = parse_semver(current_version).ok_or_else(|| {
		UpdateError::generic(anyhow!(
			"invalid current package version '{current_version}'"
		))
	})?;
	let Some(latest) = parse_semver(&release.tag_name) else {
		return Ok(CheckOutcome::UpToDate);
	};
	if latest <= current {
		return Ok(CheckOutcome::UpToDate);
	}

	validate_repo_release_url(&release.html_url)?;

	let zip_asset = release
		.assets
		.iter()
		.find(|a| a.name == WINDOWS_ASSET_NAME)
		.ok_or_else(|| {
			UpdateError::integrity(anyhow!(
				"release v{latest} is missing expected asset {WINDOWS_ASSET_NAME}"
			))
		})?;
	validate_repo_release_url(&zip_asset.browser_download_url)?;
	if let Some(size) = zip_asset.size
		&& size > MAX_PACKAGE_BYTES
	{
		return Err(UpdateError::integrity(anyhow!(
			"release asset exceeds maximum package size ({size} bytes)"
		)));
	}

	let sha256 = if let Some(digest) = zip_asset.digest.as_deref().and_then(parse_sha256_digest) {
		digest
	} else if let Some(checksum_asset) = CHECKSUM_ASSET_NAMES
		.iter()
		.find_map(|name| release.assets.iter().find(|a| a.name == *name))
	{
		validate_repo_release_url(&checksum_asset.browser_download_url)?;
		let body = fetch_checksum(&checksum_asset.browser_download_url)?;
		parse_sha256_from_checksum_text(&body, WINDOWS_ASSET_NAME).ok_or_else(|| {
			UpdateError::integrity(anyhow!(
				"checksum asset '{}' did not contain a valid SHA-256 for {WINDOWS_ASSET_NAME}",
				checksum_asset.name
			))
		})?
	} else {
		return Err(UpdateError::integrity(anyhow!(
			"release v{latest} does not provide a SHA-256 digest or checksum file"
		)));
	};

	Ok(CheckOutcome::Available(Box::new(ReleaseInfo {
		version: latest.to_string(),
		html_url: release.html_url.clone(),
		download_url: zip_asset.browser_download_url.clone(),
		sha256,
		asset_size: zip_asset.size,
		notes: truncate_release_notes(release.body.as_deref()),
	})))
}

pub fn check_for_updates() -> Result<CheckOutcome, UpdateError> {
	if !supports_updates() || !cfg!(all(windows, target_arch = "x86_64")) {
		return Ok(CheckOutcome::UpToDate);
	}

	let agent = build_http_agent(false);
	let api_url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
	let (status, resp) = http_get_https_only(&agent, &api_url, true)?;

	if status == 404 {
		return Ok(CheckOutcome::UpToDate);
	}
	if is_rate_limited(status, &resp) {
		return Err(UpdateError::rate_limited(anyhow!(
			"GitHub API rate limit exceeded (HTTP {status})"
		)));
	}
	if status != 200 {
		return Err(UpdateError::network(anyhow!(
			"GitHub API returned unexpected HTTP {status}"
		)));
	}

	let body = read_bounded_string(resp.into_body().into_reader(), 1024 * 1024)?;
	let release: GithubRelease = serde_json::from_str(&body)
		.map_err(|e| UpdateError::integrity(anyhow!("failed to parse GitHub release JSON: {e}")))?;

	parse_release_check(&release, CURRENT_VERSION, |checksum_url| {
		let (cs_status, cs_resp) = http_get_https_only(&agent, checksum_url, false)?;
		if is_rate_limited(cs_status, &cs_resp) {
			return Err(UpdateError::rate_limited(anyhow!(
				"GitHub rate limit exceeded fetching checksum (HTTP {cs_status})"
			)));
		}
		if cs_status != 200 {
			return Err(UpdateError::network(anyhow!(
				"checksum download returned HTTP {cs_status}"
			)));
		}
		read_bounded_string(cs_resp.into_body().into_reader(), MAX_CHECKSUM_BYTES)
	})
}

fn current_exe_dir() -> Result<PathBuf, UpdateError> {
	let exe = std::env::current_exe()
		.map_err(|e| UpdateError::generic(anyhow!("failed to resolve current executable: {e}")))?;
	exe.parent()
		.map(Path::to_path_buf)
		.ok_or_else(|| UpdateError::generic(anyhow!("executable has no parent directory")))
}

fn verify_dir_writable(dir: &Path) -> Result<(), UpdateError> {
	let probe = tempfile::Builder::new()
		.prefix(".roarel-write-probe-")
		.tempfile_in(dir)
		.map_err(|e| {
			UpdateError::not_writable(anyhow!(
				"installation directory '{}' is not writable: {e}",
				dir.display()
			))
		})?;
	drop(probe);
	Ok(())
}

fn hex_encode_lower(bytes: &[u8]) -> String {
	const HEX: &[u8; 16] = b"0123456789abcdef";
	let mut out = String::with_capacity(bytes.len() * 2);
	for &b in bytes {
		out.push(HEX[(b >> 4) as usize] as char);
		out.push(HEX[(b & 0x0f) as usize] as char);
	}
	out
}

fn sha256_file(path: &Path) -> io::Result<String> {
	let mut file = File::open(path)?;
	let mut hasher = Sha256::new();
	let mut buf = [0u8; 64 * 1024];
	loop {
		let n = file.read(&mut buf)?;
		if n == 0 {
			break;
		}
		hasher.update(&buf[..n]);
	}
	Ok(hex_encode_lower(&hasher.finalize()))
}

fn has_pe_mz_header(path: &Path) -> io::Result<bool> {
	let mut file = File::open(path)?;
	let mut header = [0u8; 2];
	let n = file.read(&mut header)?;
	Ok(n == 2 && header == *b"MZ")
}

fn match_safe_package_binary(entry_name: &str) -> Result<Option<&'static str>, UpdateError> {
	if entry_name.contains('\0') {
		return Err(UpdateError::integrity(anyhow!(
			"ZIP entry contains NUL byte"
		)));
	}
	let normalized = entry_name.replace('\\', "/");
	if normalized.starts_with('/') || normalized.contains(':') {
		return Err(UpdateError::integrity(anyhow!(
			"ZIP entry has unsafe absolute path '{entry_name}'"
		)));
	}
	if normalized.ends_with('/') {
		return Ok(None);
	}

	let mut components = Vec::new();
	for part in normalized.split('/') {
		if part.is_empty() || part == "." || part == ".." {
			return Err(UpdateError::integrity(anyhow!(
				"ZIP entry has unsafe path component in '{entry_name}'"
			)));
		}
		components.push(part);
	}

	let candidate = match components.as_slice() {
		[file] => *file,
		[_top_dir, file] => *file,
		_ => return Ok(None),
	};

	Ok(PACKAGE_BINARIES
		.iter()
		.copied()
		.find(|&allowed| allowed.eq_ignore_ascii_case(candidate)))
}

fn extract_package_binaries(
	zip_path: &Path,
	staged_dir: &Path,
) -> Result<Vec<(String, String)>, UpdateError> {
	let zip_file = File::open(zip_path)
		.map_err(|e| UpdateError::integrity(anyhow!("failed to open downloaded ZIP: {e}")))?;
	let mut archive = zip::ZipArchive::new(zip_file)
		.map_err(|e| UpdateError::integrity(anyhow!("downloaded file is not a valid ZIP: {e}")))?;

	let mut extracted_hashes: HashMap<&'static str, String> = HashMap::new();
	let mut total_extracted: u64 = 0;

	for idx in 0..archive.len() {
		let mut entry = archive
			.by_index(idx)
			.map_err(|e| UpdateError::integrity(anyhow!("corrupt ZIP entry #{idx}: {e}")))?;
		let raw_name = entry.name().to_string();
		let Some(canonical_name) = match_safe_package_binary(&raw_name)? else {
			continue;
		};
		if entry.is_dir() {
			continue;
		}
		if extracted_hashes.contains_key(canonical_name) {
			return Err(UpdateError::integrity(anyhow!(
				"duplicate binary '{canonical_name}' in update archive"
			)));
		}
		if entry.size() > MAX_PACKAGE_BYTES {
			return Err(UpdateError::integrity(anyhow!(
				"entry '{canonical_name}' exceeds maximum allowed size"
			)));
		}

		let dest_path = staged_dir.join(canonical_name);
		let mut out = OpenOptions::new()
			.write(true)
			.create_new(true)
			.open(&dest_path)
			.map_err(|e| {
				UpdateError::apply_failed(anyhow!(
					"failed creating staged file '{}': {e}",
					dest_path.display()
				))
			})?;

		let mut hasher = Sha256::new();
		let mut buf = [0u8; 64 * 1024];
		let mut file_bytes: u64 = 0;
		let mut first_two = [0u8; 2];
		let mut header_filled = 0usize;

		loop {
			let n = entry.read(&mut buf).map_err(|e| {
				UpdateError::integrity(anyhow!("failed reading '{canonical_name}' from ZIP: {e}"))
			})?;
			if n == 0 {
				break;
			}
			file_bytes = file_bytes.saturating_add(n as u64);
			total_extracted = total_extracted.saturating_add(n as u64);
			if file_bytes > MAX_PACKAGE_BYTES || total_extracted > MAX_PACKAGE_BYTES {
				return Err(UpdateError::integrity(anyhow!(
					"extracted update exceeds maximum allowed size ({MAX_PACKAGE_BYTES} bytes)"
				)));
			}
			if header_filled < 2 {
				let need = (2 - header_filled).min(n);
				first_two[header_filled..header_filled + need].copy_from_slice(&buf[..need]);
				header_filled += need;
			}
			hasher.update(&buf[..n]);
			out.write_all(&buf[..n]).map_err(|e| {
				UpdateError::apply_failed(anyhow!(
					"failed writing staged file '{}': {e}",
					dest_path.display()
				))
			})?;
		}
		out.sync_all().map_err(|e| {
			UpdateError::apply_failed(anyhow!(
				"failed syncing staged file '{}': {e}",
				dest_path.display()
			))
		})?;

		if header_filled < 2 || first_two != *b"MZ" {
			return Err(UpdateError::integrity(anyhow!(
				"staged binary '{canonical_name}' does not have a valid Windows PE (MZ) header"
			)));
		}

		extracted_hashes.insert(canonical_name, hex_encode_lower(&hasher.finalize()));
	}

	let mut ordered = Vec::with_capacity(PACKAGE_BINARIES.len());
	for &required in &PACKAGE_BINARIES {
		let hash = extracted_hashes.remove(required).ok_or_else(|| {
			UpdateError::integrity(anyhow!(
				"update package is missing required binary '{required}'"
			))
		})?;
		ordered.push((required.to_string(), hash));
	}

	Ok(ordered)
}

pub fn download_and_stage(
	release: &ReleaseInfo,
	mut on_progress: impl FnMut(UpdateProgress),
) -> Result<StagedUpdate, UpdateError> {
	if !supports_updates() || !cfg!(all(windows, target_arch = "x86_64")) {
		return Err(UpdateError::generic(anyhow!(
			"self-update is only available in official Windows x64 release builds"
		)));
	}

	validate_repo_release_url(&release.download_url)?;
	if !is_valid_sha256_hex(&release.sha256) {
		return Err(UpdateError::integrity(anyhow!(
			"invalid expected SHA-256 digest"
		)));
	}

	let exe_dir = current_exe_dir()?;
	verify_dir_writable(&exe_dir)?;

	let updates_dir = exe_dir.join("data").join("updates");
	fs::create_dir_all(&updates_dir).map_err(|e| {
		UpdateError::not_writable(anyhow!(
			"failed creating updates directory '{}': {e}",
			updates_dir.display()
		))
	})?;

	let staged_dir = tempfile::Builder::new()
		.prefix("staged-")
		.tempdir_in(&updates_dir)
		.map_err(|e| {
			UpdateError::not_writable(anyhow!("failed creating staging directory: {e}"))
		})?;

	let pid_marker = staged_dir.path().join(ACTIVE_PID_FILE);
	fs::write(&pid_marker, std::process::id().to_string()).map_err(|e| {
		UpdateError::not_writable(anyhow!("failed writing active PID marker: {e}"))
	})?;

	let agent = build_http_agent(true);
	let (status, resp) = http_get_https_only(&agent, &release.download_url, false)?;
	if is_rate_limited(status, &resp) {
		return Err(UpdateError::rate_limited(anyhow!(
			"GitHub rate limit exceeded while downloading update (HTTP {status})"
		)));
	}
	if status != 200 {
		return Err(UpdateError::network(anyhow!(
			"update download failed with HTTP {status}"
		)));
	}

	let content_length = resp
		.headers()
		.get("content-length")
		.and_then(|v| v.to_str().ok())
		.and_then(|s| s.parse::<u64>().ok());
	if let Some(len) = content_length
		&& len > MAX_PACKAGE_BYTES
	{
		return Err(UpdateError::integrity(anyhow!(
			"download Content-Length ({len} bytes) exceeds limit ({MAX_PACKAGE_BYTES} bytes)"
		)));
	}
	let total = content_length.or(release.asset_size);

	let zip_path = staged_dir.path().join("package.zip");
	let mut zip_out = File::create(&zip_path).map_err(|e| {
		UpdateError::apply_failed(anyhow!("failed creating temporary package file: {e}"))
	})?;

	let mut reader = resp.into_body().into_reader();
	let mut hasher = Sha256::new();
	let mut buf = [0u8; 64 * 1024];
	let mut downloaded: u64 = 0;

	on_progress(UpdateProgress::Downloading { downloaded: 0, total });
	loop {
		let n = reader
			.read(&mut buf)
			.map_err(|e| UpdateError::network(anyhow!("download stream interrupted: {e}")))?;
		if n == 0 {
			break;
		}
		downloaded = downloaded.saturating_add(n as u64);
		if downloaded > MAX_PACKAGE_BYTES {
			return Err(UpdateError::integrity(anyhow!(
				"downloaded package exceeded {MAX_PACKAGE_BYTES} byte limit"
			)));
		}
		hasher.update(&buf[..n]);
		zip_out.write_all(&buf[..n]).map_err(|e| {
			UpdateError::apply_failed(anyhow!("failed writing downloaded package: {e}"))
		})?;
		on_progress(UpdateProgress::Downloading { downloaded, total });
	}
	zip_out
		.sync_all()
		.map_err(|e| UpdateError::apply_failed(anyhow!("failed syncing downloaded package: {e}")))?;
	drop(zip_out);

	let computed_sha256 = hex_encode_lower(&hasher.finalize());
	if !computed_sha256.eq_ignore_ascii_case(&release.sha256) {
		return Err(UpdateError::integrity(anyhow!(
			"SHA-256 mismatch: expected {}, got {computed_sha256}",
			release.sha256
		)));
	}

	on_progress(UpdateProgress::Extracting);
	let file_hashes = extract_package_binaries(&zip_path, staged_dir.path())?;
	let _ = fs::remove_file(&zip_path);

	let kept_dir = staged_dir.keep();
	Ok(StagedUpdate {
		version: release.version.clone(),
		html_url: release.html_url.clone(),
		staged_dir: kept_dir,
		file_hashes,
	})
}

fn validate_updater_dirs(target_dir: &Path, staged_dir: &Path) -> Result<(PathBuf, PathBuf), UpdateError> {
	let canonical_target = fs::canonicalize(target_dir).map_err(|e| {
		UpdateError::apply_failed(anyhow!(
			"failed canonicalizing target dir '{}': {e}",
			target_dir.display()
		))
	})?;
	let updates_root = canonical_target.join("data").join("updates");
	let canonical_updates = fs::canonicalize(&updates_root).map_err(|e| {
		UpdateError::apply_failed(anyhow!(
			"updates directory '{}' is missing: {e}",
			updates_root.display()
		))
	})?;
	let canonical_staged = fs::canonicalize(staged_dir).map_err(|e| {
		UpdateError::apply_failed(anyhow!(
			"staged directory '{}' is missing: {e}",
			staged_dir.display()
		))
	})?;

	if !canonical_staged.is_dir() {
		return Err(UpdateError::apply_failed(anyhow!(
			"staged path '{}' is not a directory",
			canonical_staged.display()
		)));
	}
	if canonical_staged == canonical_updates || !canonical_staged.starts_with(&canonical_updates) {
		return Err(UpdateError::integrity(anyhow!(
			"staged directory '{}' must reside strictly inside '{}'",
			canonical_staged.display(),
			canonical_updates.display()
		)));
	}

	let rel = canonical_staged
		.strip_prefix(&canonical_updates)
		.map_err(|e| UpdateError::integrity(anyhow!("invalid staged dir relation: {e}")))?;
	if rel.components().next().is_none()
		|| !rel
			.components()
			.all(|c| matches!(c, Component::Normal(_)))
	{
		return Err(UpdateError::integrity(anyhow!(
			"staged directory has invalid relative path"
		)));
	}

	Ok((canonical_target, canonical_staged))
}

pub fn launch_updater(staged: &StagedUpdate) -> Result<(), UpdateError> {
	let exe_dir = current_exe_dir()?;
	let (canonical_target, canonical_staged) =
		validate_updater_dirs(&exe_dir, &staged.staged_dir)?;

	let mut verified = HashSet::new();
	for (name, expected_hash) in &staged.file_hashes {
		if !PACKAGE_BINARIES.contains(&name.as_str()) {
			return Err(UpdateError::integrity(anyhow!(
				"unexpected file '{name}' in staged update manifest"
			)));
		}
		if !is_valid_sha256_hex(expected_hash) {
			return Err(UpdateError::integrity(anyhow!(
				"invalid SHA-256 hash recorded for '{name}'"
			)));
		}
		let path = canonical_staged.join(name);
		let actual = sha256_file(&path).map_err(|e| {
			UpdateError::integrity(anyhow!(
				"failed hashing staged file '{}': {e}",
				path.display()
			))
		})?;
		if !actual.eq_ignore_ascii_case(expected_hash) {
			return Err(UpdateError::integrity(anyhow!(
				"staged file '{name}' hash mismatch before launch"
			)));
		}
		if !has_pe_mz_header(&path).unwrap_or(false) {
			return Err(UpdateError::integrity(anyhow!(
				"staged file '{name}' failed PE header verification"
			)));
		}
		verified.insert(name.as_str());
	}

	for &required in &PACKAGE_BINARIES {
		if !verified.contains(required) {
			return Err(UpdateError::integrity(anyhow!(
				"staged update is missing verified hash for '{required}'"
			)));
		}
	}

	let staged_exe = canonical_staged.join("roarel.exe");
	let mut cmd = Command::new(&staged_exe);
	cmd.arg(APPLY_UPDATE_FLAG)
		.arg("--pid")
		.arg(std::process::id().to_string())
		.arg("--target-dir")
		.arg(&canonical_target)
		.arg("--staged-dir")
		.arg(&canonical_staged)
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null());
	#[cfg(windows)]
	{
		use std::os::windows::process::CommandExt;
		cmd.creation_flags(CREATE_NO_WINDOW);
	}
	cmd.spawn().map_err(|e| {
		UpdateError::apply_failed(anyhow!(
			"failed spawning staged updater '{}': {e}",
			staged_exe.display()
		))
	})?;

	Ok(())
}

struct UpdaterArgs {
	parent_pid: u32,
	target_dir: PathBuf,
	staged_dir: PathBuf,
}

fn parse_updater_args(args: &[OsString]) -> Option<Result<UpdaterArgs, anyhow::Error>> {
	if !args.iter().any(|a| a == APPLY_UPDATE_FLAG) {
		return None;
	}
	let mut parent_pid: Option<u32> = None;
	let mut target_dir: Option<PathBuf> = None;
	let mut staged_dir: Option<PathBuf> = None;

	let mut iter = args.iter().skip(1);
	while let Some(arg) = iter.next() {
		if arg == APPLY_UPDATE_FLAG {
			continue;
		} else if arg == "--pid" {
			let Some(val) = iter.next() else {
				return Some(Err(anyhow!("missing value for --pid")));
			};
			let parsed = val
				.to_str()
				.and_then(|s| s.parse::<u32>().ok())
				.ok_or_else(|| anyhow!("invalid --pid value"));
			match parsed {
				Ok(pid) => parent_pid = Some(pid),
				Err(err) => return Some(Err(err)),
			}
		} else if arg == "--target-dir" {
			let Some(val) = iter.next() else {
				return Some(Err(anyhow!("missing value for --target-dir")));
			};
			target_dir = Some(PathBuf::from(val));
		} else if arg == "--staged-dir" {
			let Some(val) = iter.next() else {
				return Some(Err(anyhow!("missing value for --staged-dir")));
			};
			staged_dir = Some(PathBuf::from(val));
		}
	}

	match (parent_pid, target_dir, staged_dir) {
		(Some(parent_pid), Some(target_dir), Some(staged_dir)) => Some(Ok(UpdaterArgs {
			parent_pid,
			target_dir,
			staged_dir,
		})),
		_ => Some(Err(anyhow!(
			"updater mode requires --pid, --target-dir, and --staged-dir"
		))),
	}
}

fn wait_for_process_exit(pid: u32, timeout_ms: u32) {
	#[cfg(windows)]
	{
		use windows_sys::Win32::Foundation::CloseHandle;
		use windows_sys::Win32::System::Threading::{
			OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
		};
		// SAFETY: Win32 handle is checked for null and always closed via CloseHandle.
		unsafe {
			let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
			if !handle.is_null() {
				let _ = WaitForSingleObject(handle, timeout_ms);
				let _ = CloseHandle(handle);
			}
		}
	}
	#[cfg(not(windows))]
	{
		let _ = (pid, timeout_ms);
	}
}

fn is_process_alive(pid: u32) -> bool {
	if pid == std::process::id() {
		return true;
	}
	#[cfg(windows)]
	{
		use windows_sys::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
		use windows_sys::Win32::System::Threading::{
			GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
		};
		// SAFETY: Win32 handle is checked for null and always closed via CloseHandle.
		unsafe {
			let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
			if handle.is_null() {
				return false;
			}
			let mut exit_code: u32 = 0;
			let ok = GetExitCodeProcess(handle, &mut exit_code);
			let _ = CloseHandle(handle);
			ok != 0 && exit_code == STILL_ACTIVE as u32
		}
	}
	#[cfg(not(windows))]
	{
		let _ = pid;
		false
	}
}

fn copy_and_sync_file(src: &Path, dst: &Path) -> io::Result<()> {
	let mut reader = File::open(src)?;
	let mut writer = OpenOptions::new()
		.write(true)
		.create(true)
		.truncate(true)
		.open(dst)?;
	io::copy(&mut reader, &mut writer)?;
	writer.sync_all()?;
	Ok(())
}

fn copy_and_sync_with_retry(
	src: &Path,
	dst: &Path,
	attempts: usize,
	retry_delay: Duration,
) -> io::Result<()> {
	let tries = attempts.max(1);
	let mut last_err = None;
	for attempt in 0..tries {
		match copy_and_sync_file(src, dst) {
			Ok(()) => return Ok(()),
			Err(err) => {
				last_err = Some(err);
				if attempt + 1 < tries && !retry_delay.is_zero() {
					std::thread::sleep(retry_delay);
				}
			}
		}
	}
	Err(last_err.unwrap_or_else(|| io::Error::other("copy failed")))
}

fn apply_staged_files_inner(
	target_dir: &Path,
	staged_dir: &Path,
	backup_dir: &Path,
	files: &[&str],
	retry_attempts: usize,
	retry_delay: Duration,
) -> Result<(), UpdateError> {
	fs::create_dir_all(backup_dir).map_err(|e| {
		UpdateError::apply_failed(anyhow!(
			"failed creating backup dir '{}': {e}",
			backup_dir.display()
		))
	})?;

	let mut backed_up: Vec<&str> = Vec::new();
	for &name in files {
		let target_path = target_dir.join(name);
		if target_path.is_file() {
			let backup_path = backup_dir.join(name);
			copy_and_sync_file(&target_path, &backup_path).map_err(|e| {
				UpdateError::apply_failed(anyhow!(
					"failed backing up '{}': {e}",
					target_path.display()
				))
			})?;
			backed_up.push(name);
		}
	}

	let mut applied: Vec<&str> = Vec::new();
	for &name in files {
		let src_path = staged_dir.join(name);
		let dst_path = target_dir.join(name);
		if let Err(err) = copy_and_sync_with_retry(&src_path, &dst_path, retry_attempts, retry_delay)
		{
			for &prev in applied.iter().rev() {
				let target_path = target_dir.join(prev);
				if backed_up.contains(&prev) {
					let backup_path = backup_dir.join(prev);
					let _ = copy_and_sync_with_retry(
						&backup_path,
						&target_path,
						retry_attempts,
						retry_delay,
					);
				} else {
					let _ = fs::remove_file(&target_path);
				}
			}
			return Err(UpdateError::apply_failed(anyhow!(
				"failed replacing '{}' (rolled back {} file(s)): {err}",
				dst_path.display(),
				applied.len()
			)));
		}
		applied.push(name);
	}

	Ok(())
}

fn append_update_log(target_dir: &Path, line: &str) {
	let logs_dir = target_dir.join("data").join("logs");
	if fs::create_dir_all(&logs_dir).is_err() {
		return;
	}
	let log_path = logs_dir.join("update.log");
	if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_path) {
		let ts = chrono::Utc::now().to_rfc3339();
		let _ = writeln!(file, "[{ts}] {line}");
	}
}

fn relaunch_target_app(target_dir: &Path) -> io::Result<()> {
	let app_exe = target_dir.join("roarel.exe");
	let mut cmd = Command::new(&app_exe);
	cmd.current_dir(target_dir)
		.stdin(Stdio::null())
		.stdout(Stdio::null())
		.stderr(Stdio::null());
	#[cfg(windows)]
	{
		use std::os::windows::process::CommandExt;
		cmd.creation_flags(CREATE_NEW_PROCESS_GROUP);
	}
	cmd.spawn()?;
	Ok(())
}

fn run_updater_flow(args: UpdaterArgs) -> i32 {
	let (canonical_target, canonical_staged) =
		match validate_updater_dirs(&args.target_dir, &args.staged_dir) {
			Ok(pair) => pair,
			Err(err) => {
				append_update_log(&args.target_dir, &format!("ERROR validation failed: {err}"));
				return 1;
			}
		};

	for &name in &PACKAGE_BINARIES {
		let staged_file = canonical_staged.join(name);
		let meta = match fs::symlink_metadata(&staged_file) {
			Ok(m) => m,
			Err(err) => {
				append_update_log(
					&canonical_target,
					&format!("ERROR missing staged binary '{name}': {err}"),
				);
				return 1;
			}
		};
		if !meta.file_type().is_file()
			|| meta.len() == 0
			|| meta.len() > MAX_PACKAGE_BYTES
			|| !has_pe_mz_header(&staged_file).unwrap_or(false)
		{
			append_update_log(
				&canonical_target,
				&format!("ERROR invalid staged binary '{name}'"),
			);
			return 1;
		}
	}

	let _ = fs::write(
		canonical_staged.join(ACTIVE_PID_FILE),
		std::process::id().to_string(),
	);

	wait_for_process_exit(args.parent_pid, 15_000);

	let backup_dir = canonical_target
		.join("data")
		.join("updates")
		.join(format!("backup-{}", args.parent_pid));
	let _ = fs::create_dir_all(&backup_dir);
	let _ = fs::write(
		backup_dir.join(ACTIVE_PID_FILE),
		std::process::id().to_string(),
	);

	let result = apply_staged_files_inner(
		&canonical_target,
		&canonical_staged,
		&backup_dir,
		&PACKAGE_BINARIES,
		20,
		Duration::from_millis(250),
	);

	let exit_code = match result {
		Ok(()) => {
			append_update_log(
				&canonical_target,
				&format!(
					"OK applied update from '{}' into '{}'",
					canonical_staged.display(),
					canonical_target.display()
				),
			);
			0
		}
		Err(err) => {
			append_update_log(&canonical_target, &format!("ERROR {err}"));
			1
		}
	};

	let _ = fs::remove_file(canonical_staged.join(ACTIVE_PID_FILE));
	let _ = fs::remove_file(backup_dir.join(ACTIVE_PID_FILE));

	if let Err(err) = relaunch_target_app(&canonical_target) {
		append_update_log(
			&canonical_target,
			&format!("WARN failed to relaunch roarel.exe: {err}"),
		);
	}

	exit_code
}

pub fn maybe_run_updater_mode() -> Option<i32> {
	let args: Vec<OsString> = std::env::args_os().collect();
	let parsed = parse_updater_args(&args)?;
	match parsed {
		Ok(updater_args) => Some(run_updater_flow(updater_args)),
		Err(err) => {
			tracing::error!("invalid updater arguments: {err}");
			Some(2)
		}
	}
}

pub fn cleanup_stale_updates() {
	let Ok(exe_dir) = current_exe_dir() else {
		return;
	};
	let updates_dir = exe_dir.join("data").join("updates");
	let Ok(entries) = fs::read_dir(&updates_dir) else {
		return;
	};

	for entry in entries.flatten() {
		let path = entry.path();
		let Ok(ft) = entry.file_type() else {
			continue;
		};
		if ft.is_dir() {
			let pid_file = path.join(ACTIVE_PID_FILE);
			let is_active = fs::read_to_string(&pid_file)
				.ok()
				.and_then(|s| s.trim().parse::<u32>().ok())
				.is_some_and(is_process_alive);
			if !is_active {
				let _ = fs::remove_dir_all(&path);
			}
		} else {
			let _ = fs::remove_file(&path);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::super::UpdateFailure;
	use super::*;

	fn sample_release(tag: &str, draft: bool, prerelease: bool) -> GithubRelease {
		GithubRelease {
			tag_name: tag.to_string(),
			draft,
			prerelease,
			html_url: format!("https://github.com/{GITHUB_REPO}/releases/tag/{tag}"),
			body: Some("Line 1\nLine 2\n".to_string()),
			assets: vec![GithubAsset {
				name: WINDOWS_ASSET_NAME.to_string(),
				browser_download_url: format!(
					"https://github.com/{GITHUB_REPO}/releases/download/{tag}/{WINDOWS_ASSET_NAME}"
				),
				size: Some(12_345_678),
				digest: Some(format!("sha256:{}", "a".repeat(64))),
			}],
		}
	}

	#[test]
	fn semver_parses_and_orders_correctly() {
		let v010 = parse_semver("0.1.0").unwrap();
		let v011 = parse_semver("v0.1.1").unwrap();
		let v020 = parse_semver("V0.2.0").unwrap();
		let v100 = parse_semver("v1.0.0").unwrap();
		let v110 = parse_semver("v1.10.0").unwrap();
		let v120 = parse_semver("v1.2.0").unwrap();

		assert!(v010 < v011);
		assert!(v011 < v020);
		assert!(v020 < v100);
		assert!(v120 < v110);
		assert_eq!(v011.to_string(), "0.1.1");

		assert!(parse_semver("v1.2").is_none());
		assert!(parse_semver("v1.2.3.4").is_none());
		assert!(parse_semver("v1.2.3-rc.1").is_none());
		assert!(parse_semver("not-a-version").is_none());
	}

	#[test]
	fn parse_release_check_detects_newer_up_to_date_and_draft() {
		let newer = sample_release("v0.2.0", false, false);
		let outcome = parse_release_check(&newer, "0.1.0", |_| {
			panic!("should not fetch checksum when digest is present")
		})
		.unwrap();
		match outcome {
			CheckOutcome::Available(info) => {
				assert_eq!(info.version, "0.2.0");
				assert_eq!(info.sha256, "a".repeat(64));
				assert_eq!(info.asset_size, Some(12_345_678));
				assert_eq!(info.notes.as_deref(), Some("Line 1\nLine 2"));
			}
			CheckOutcome::UpToDate => panic!("expected newer release to be available"),
		}

		let same = sample_release("v0.1.0", false, false);
		assert_eq!(
			parse_release_check(&same, "0.1.0", |_| unreachable!()).unwrap(),
			CheckOutcome::UpToDate
		);

		let older = sample_release("v0.0.9", false, false);
		assert_eq!(
			parse_release_check(&older, "0.1.0", |_| unreachable!()).unwrap(),
			CheckOutcome::UpToDate
		);

		let draft = sample_release("v9.0.0", true, false);
		assert_eq!(
			parse_release_check(&draft, "0.1.0", |_| unreachable!()).unwrap(),
			CheckOutcome::UpToDate
		);

		let prerelease = sample_release("v9.0.0", false, true);
		assert_eq!(
			parse_release_check(&prerelease, "0.1.0", |_| unreachable!()).unwrap(),
			CheckOutcome::UpToDate
		);
	}

	#[test]
	fn parse_sha256_supports_digest_and_checksum_file() {
		let upper_hex = "ABCDEF0123456789".repeat(4);
		let lower_hex = upper_hex.to_ascii_lowercase();

		assert_eq!(
			parse_sha256_digest(&format!("sha256:{upper_hex}")),
			Some(lower_hex.clone())
		);
		assert_eq!(parse_sha256_digest("md5:deadbeef"), None);
		assert_eq!(parse_sha256_digest("sha256:tooshort"), None);

		assert_eq!(
			parse_sha256_from_checksum_text(&format!("  {upper_hex}\n"), WINDOWS_ASSET_NAME),
			Some(lower_hex.clone())
		);

		let other_hex = "1".repeat(64);
		let sums = format!(
			"# release checksums\n\
			 {other_hex}  other-file.tar.gz\n\
			 {upper_hex} *{WINDOWS_ASSET_NAME}\n"
		);
		assert_eq!(
			parse_sha256_from_checksum_text(&sums, WINDOWS_ASSET_NAME),
			Some(lower_hex.clone())
		);

		let mut release = sample_release("v0.3.0", false, false);
		release.assets[0].digest = None;
		release.assets.push(GithubAsset {
			name: "SHA256SUMS".to_string(),
			browser_download_url: format!(
				"https://github.com/{GITHUB_REPO}/releases/download/v0.3.0/SHA256SUMS"
			),
			size: Some(128),
			digest: None,
		});
		let outcome = parse_release_check(&release, "0.1.0", |_url| Ok(sums.clone())).unwrap();
		match outcome {
			CheckOutcome::Available(info) => assert_eq!(info.sha256, lower_hex),
			CheckOutcome::UpToDate => panic!("expected available release"),
		}
	}

	#[test]
	fn apply_staged_files_replaces_and_rolls_back_on_error() {
		let root = tempfile::tempdir().unwrap();
		let target_dir = root.path().join("target");
		let staged_dir = root.path().join("staged");
		let backup_dir = root.path().join("backup");
		fs::create_dir_all(&target_dir).unwrap();
		fs::create_dir_all(&staged_dir).unwrap();

		let files = ["roarel.exe", "msvcp140.dll"];
		fs::write(target_dir.join("roarel.exe"), b"MZ-old-exe").unwrap();
		fs::write(target_dir.join("msvcp140.dll"), b"MZ-old-dll").unwrap();
		fs::write(staged_dir.join("roarel.exe"), b"MZ-new-exe").unwrap();
		fs::write(staged_dir.join("msvcp140.dll"), b"MZ-new-dll").unwrap();

		apply_staged_files_inner(
			&target_dir,
			&staged_dir,
			&backup_dir,
			&files,
			1,
			Duration::ZERO,
		)
		.unwrap();

		assert_eq!(
			fs::read(target_dir.join("roarel.exe")).unwrap(),
			b"MZ-new-exe"
		);
		assert_eq!(
			fs::read(target_dir.join("msvcp140.dll")).unwrap(),
			b"MZ-new-dll"
		);

		let target_rb = root.path().join("target_rb");
		let staged_rb = root.path().join("staged_rb");
		let backup_rb = root.path().join("backup_rb");
		fs::create_dir_all(&target_rb).unwrap();
		fs::create_dir_all(&staged_rb).unwrap();

		fs::write(target_rb.join("roarel.exe"), b"MZ-original-exe").unwrap();
		fs::create_dir(target_rb.join("msvcp140.dll")).unwrap();
		fs::write(staged_rb.join("roarel.exe"), b"MZ-updated-exe").unwrap();
		fs::write(staged_rb.join("msvcp140.dll"), b"MZ-updated-dll").unwrap();

		let err = apply_staged_files_inner(
			&target_rb,
			&staged_rb,
			&backup_rb,
			&files,
			1,
			Duration::ZERO,
		)
		.unwrap_err();
		assert_eq!(err.kind, UpdateFailure::ApplyFailed);
		assert_eq!(
			fs::read(target_rb.join("roarel.exe")).unwrap(),
			b"MZ-original-exe",
			"first file must be rolled back to its original bytes on error"
		);
	}

	#[test]
	fn validate_updater_dirs_rejects_outside_updates_dir() {
		let root = tempfile::tempdir().unwrap();
		let target_dir = root.path().join("install");
		let updates_dir = target_dir.join("data").join("updates");
		let valid_staged = updates_dir.join("staged-1234");
		let outside_dir = root.path().join("outside");
		let sibling_dir = target_dir.join("data").join("other");

		fs::create_dir_all(&valid_staged).unwrap();
		fs::create_dir_all(&outside_dir).unwrap();
		fs::create_dir_all(&sibling_dir).unwrap();

		assert!(validate_updater_dirs(&target_dir, &valid_staged).is_ok());

		assert_eq!(
			validate_updater_dirs(&target_dir, &updates_dir)
				.unwrap_err()
				.kind,
			UpdateFailure::Integrity
		);
		assert_eq!(
			validate_updater_dirs(&target_dir, &outside_dir)
				.unwrap_err()
				.kind,
			UpdateFailure::Integrity
		);
		assert_eq!(
			validate_updater_dirs(&target_dir, &sibling_dir)
				.unwrap_err()
				.kind,
			UpdateFailure::Integrity
		);
		let traversal = updates_dir.join("..").join("other");
		assert_eq!(
			validate_updater_dirs(&target_dir, &traversal)
				.unwrap_err()
				.kind,
			UpdateFailure::Integrity
		);
	}
}
