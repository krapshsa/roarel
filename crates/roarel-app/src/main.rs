#![windows_subsystem = "windows"]

mod articulation_view;
mod avatars;
mod components;
mod theme;
mod ui;
mod update;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;
use roarel_audio::engine::AudioEngine;
use roarel_domain::config::AppConfig;
use roarel_pipeline::i18n;
use roarel_pipeline::pipeline::CoachOrchestrator;
use roarel_storage::CoachStore;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use ui::SpeakingCoachView;

fn locate_config_path() -> PathBuf {
	if let Ok(exe_path) = std::env::current_exe()
		&& let Some(exe_dir) = exe_path.parent()
	{
		let beside_exe = exe_dir.join("config.toml");
		if beside_exe.exists() {
			return beside_exe;
		}
	}
	let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
	let direct = cwd.join("config.toml");
	if direct.exists() {
		return direct;
	}
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("..")
		.join("config.toml")
}

fn configure_portable_runtime_env(config_path: &Path) {
	let Some(root) = config_path.parent() else {
		return;
	};
	let runtime_bin = root.join("runtime").join("bin");
	let ort_dll = runtime_bin.join("onnxruntime.dll");
	if !ort_dll.exists() {
		return;
	}

	if std::env::var_os("ORT_DYLIB_PATH").is_none() {
		// SAFETY: Called once at the very start of main() before spawning any threads.
		unsafe {
			std::env::set_var("ORT_DYLIB_PATH", &ort_dll);
		}
	}

	let existing = std::env::var_os("PATH").unwrap_or_default();
	let mut paths: Vec<PathBuf> = std::env::split_paths(&existing).collect();
	if !paths.iter().any(|p| p == &runtime_bin) {
		paths.insert(0, runtime_bin);
		if let Ok(joined) = std::env::join_paths(paths) {
			// SAFETY: Called once at the very start of main() before spawning any threads.
			unsafe {
				std::env::set_var("PATH", joined);
			}
		}
	}
}

fn main() -> anyhow::Result<()> {
	if let Some(code) = update::maybe_run_updater_mode() {
		std::process::exit(code);
	}

	let config_path = locate_config_path();
	configure_portable_runtime_env(&config_path);

	std::thread::spawn(update::cleanup_stale_updates);

	tracing_subscriber::fmt()
		.with_env_filter(
			tracing_subscriber::EnvFilter::try_from_default_env()
				.unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
		)
		.init();

	let config = AppConfig::load_from_file(&config_path)?;
	let active_profile = config.raw.active_profile.clone();

	let store = CoachStore::open(&config.sqlite_db_path())?;
	let audio = Arc::new(AudioEngine::new_with_fallback());
	let has_audio_hw = audio.has_hardware();

	let (orchestrator, event_rx) = CoachOrchestrator::new_async_bootstrap(config, audio, store)?;
	let initial_title = i18n::strings(orchestrator.settings().ui_locale).app_title;
	let orchestrator = Arc::new(orchestrator);

	application().run(move |cx: &mut App| {
		let bounds = Bounds::centered(None, size(px(1380.0), px(860.0)), cx);
		let mut rx_opt = Some(event_rx);
		let orch = Arc::clone(&orchestrator);
		let profile_name = active_profile.clone();

		cx.open_window(
			WindowOptions {
				window_bounds: Some(WindowBounds::Windowed(bounds)),
				window_min_size: Some(size(px(900.0), px(620.0))),
				titlebar: Some(TitlebarOptions {
					title: Some(initial_title.into()),
					appears_transparent: true,
					..Default::default()
				}),
				..Default::default()
			},
			move |window, cx| {
				let rx = rx_opt.take().expect("window opened once");
				cx.new(|cx| {
					SpeakingCoachView::new(orch, rx, profile_name, has_audio_hw, window, cx)
				})
			},
		)
		.detach_and_log_err(cx);
		cx.activate(true);
	});

	Ok(())
}
