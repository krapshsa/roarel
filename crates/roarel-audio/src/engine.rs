use crate::aec::Aec3Processor;
use crate::level::{
	AudioDeviceInfo, LiveInputLevel, ReplayNormalization, classify_level, linear_to_dbfs,
	normalize_for_replay_i16,
};
use crate::resample::{
	compute_rms, downmix_interleaved_to_mono, resample_mono_linear, resample_mono_sinc,
};
use crate::wav::{f32_to_i16_pcm, i16_to_f32_pcm};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use roarel_domain::models::STANDARD_SAMPLE_RATE_HZ;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

const WAVEFORM_HISTORY_BINS: usize = 64;
const VAD_RING_MAX_SAMPLES: usize = 1_024;
const DEFAULT_PLAYBACK_RATE_HZ: u32 = 48_000;

fn compute_peak(samples: &[f32]) -> f32 {
	samples
		.iter()
		.copied()
		.filter(|s| s.is_finite())
		.map(f32::abs)
		.fold(0.0f32, f32::max)
}

fn format_device_name(desc: &cpal::DeviceDescription) -> String {
	if let Some(ext) = desc.extended().first()
		&& !ext.trim().is_empty()
	{
		return ext.clone();
	}
	match desc.driver() {
		Some(driver) if !driver.trim().is_empty() => format!("{} ({driver})", desc.name()),
		_ => desc.name().to_string(),
	}
}

struct SharedAudioState {
	is_capturing: bool,
	captured_16k: Vec<f32>,
	recent_vad_ring_16k: VecDeque<f32>,
	playback_queue_out: VecDeque<f32>,
	output_sample_rate_hz: u32,
	waveform_bins: VecDeque<f32>,
	latest_rms: f32,
	latest_peak: f32,
	device_info: AudioDeviceInfo,
	aec: Option<Aec3Processor>,
}

impl Default for SharedAudioState {
	fn default() -> Self {
		Self {
			is_capturing: false,
			captured_16k: Vec::new(),
			recent_vad_ring_16k: VecDeque::new(),
			playback_queue_out: VecDeque::new(),
			output_sample_rate_hz: DEFAULT_PLAYBACK_RATE_HZ,
			waveform_bins: VecDeque::new(),
			latest_rms: 0.0,
			latest_peak: 0.0,
			device_info: AudioDeviceInfo::default(),
			aec: None,
		}
	}
}

impl SharedAudioState {
	fn drain_output_and_feed_aec(&mut self, frames: usize, output_sr: u32) -> Vec<f32> {
		if frames == 0 {
			return Vec::new();
		}

		let take = self.playback_queue_out.len().min(frames);
		let mut pulled = if take > 0 {
			let mut buf = Vec::with_capacity(frames);
			for _ in 0..take {
				if let Some(s) = self.playback_queue_out.pop_front() {
					buf.push(s);
				}
			}
			buf
		} else {
			Vec::new()
		};

		if let Some(aec) = self.aec.as_mut() {
			if pulled.is_empty() {
				let zero_len_16k = ((frames as u64 * STANDARD_SAMPLE_RATE_HZ as u64
					+ (output_sr as u64 / 2))
					/ output_sr.max(1) as u64)
					.max(1) as usize;
				let zeros = [0.0f32; 256];
				let mut remaining = zero_len_16k;
				while remaining > 0 {
					let chunk = remaining.min(zeros.len());
					aec.feed_render(&zeros[..chunk]);
					remaining -= chunk;
				}
			} else {
				if pulled.len() < frames {
					pulled.resize(frames, 0.0);
				}
				let render_16k =
					resample_mono_linear(&pulled, output_sr, STANDARD_SAMPLE_RATE_HZ);
				aec.feed_render(&render_16k);
			}
		}

		pulled
	}
}

/// Manages duplex WASAPI microphone capture, speaker playback, pure-Rust AEC3,
/// and instant playback flushing for Barge-in.
/// Safely degrades to headless mode if no audio hardware is attached.
pub struct AudioEngine {
	state: Arc<Mutex<SharedAudioState>>,
	_input_stream: Option<cpal::Stream>,
	_output_stream: Option<cpal::Stream>,
	has_hardware: bool,
}

impl AudioEngine {
	pub fn new_with_fallback() -> Self {
		let state = Arc::new(Mutex::new(SharedAudioState {
			waveform_bins: VecDeque::from(vec![0.0; WAVEFORM_HISTORY_BINS]),
			aec: Some(Aec3Processor::new_16k_mono()),
			..Default::default()
		}));

		let (input_stream, output_stream) = Self::try_open_wasapi_streams(Arc::clone(&state));
		let has_hardware = input_stream.is_some() || output_stream.is_some();

		Self {
			state,
			_input_stream: input_stream,
			_output_stream: output_stream,
			has_hardware,
		}
	}

	pub fn new_headless() -> Self {
		let state = Arc::new(Mutex::new(SharedAudioState {
			waveform_bins: VecDeque::from(vec![0.0; WAVEFORM_HISTORY_BINS]),
			aec: Some(Aec3Processor::new_16k_mono()),
			..Default::default()
		}));
		Self {
			state,
			_input_stream: None,
			_output_stream: None,
			has_hardware: false,
		}
	}

	pub fn has_hardware(&self) -> bool {
		self.has_hardware
	}

	pub fn device_info(&self) -> AudioDeviceInfo {
		self.state.lock().unwrap().device_info.clone()
	}

	pub fn live_input_level(&self) -> LiveInputLevel {
		let (linear_rms, linear_peak) = {
			let st = self.state.lock().unwrap();
			(st.latest_rms, st.latest_peak)
		};
		let rms_dbfs = linear_to_dbfs(linear_rms);
		let peak_dbfs = linear_to_dbfs(linear_peak);
		LiveInputLevel {
			rms_dbfs,
			peak_dbfs,
			linear_rms,
			linear_peak,
			status: classify_level(rms_dbfs, peak_dbfs),
		}
	}

	pub fn start_capture(&self) {
		let mut st = self.state.lock().unwrap();
		st.captured_16k.clear();
		st.is_capturing = true;
	}

	/// Injects synthetic 16 kHz PCM samples (used for automated tests and offline simulation).
	pub fn push_synthetic_capture_16k(&self, samples_16k: &[f32]) {
		let mut st = self.state.lock().unwrap();
		let rms = compute_rms(samples_16k);
		let peak = compute_peak(samples_16k);
		st.latest_rms = rms;
		st.latest_peak = peak;
		if st.waveform_bins.len() >= WAVEFORM_HISTORY_BINS {
			st.waveform_bins.pop_front();
		}
		st.waveform_bins.push_back(rms);
		if st.is_capturing {
			st.captured_16k.extend_from_slice(samples_16k);
		}
	}

	pub fn stop_capture_i16(&self) -> (Vec<i16>, u32) {
		let mut st = self.state.lock().unwrap();
		st.is_capturing = false;
		let samples = std::mem::take(&mut st.captured_16k);
		let duration_ms = ((samples.len() as u64) * 1000 / STANDARD_SAMPLE_RATE_HZ as u64) as u32;
		(f32_to_i16_pcm(&samples), duration_ms)
	}

	pub fn captured_duration_ms(&self) -> u32 {
		let st = self.state.lock().unwrap();
		((st.captured_16k.len() as u64) * 1000 / STANDARD_SAMPLE_RATE_HZ as u64) as u32
	}

	/// Returns up to the last `max_samples` of active 16 kHz capture for Smart Turn v3.2.
	pub fn captured_tail_f32(&self, max_samples: usize) -> Vec<f32> {
		let st = self.state.lock().unwrap();
		let len = st.captured_16k.len();
		let start = len.saturating_sub(max_samples);
		st.captured_16k[start..].to_vec()
	}

	pub fn enqueue_playback(&self, samples: &[f32], sample_rate_hz: u32) {
		let sanitized: Vec<f32> = samples
			.iter()
			.map(|&s| if s.is_finite() { s.clamp(-1.0, 1.0) } else { 0.0 })
			.collect();
		let target_sr = {
			let st = self.state.lock().unwrap();
			st.output_sample_rate_hz
		};
		let resampled = resample_mono_sinc(&sanitized, sample_rate_hz, target_sr);
		let mut st = self.state.lock().unwrap();
		st.playback_queue_out
			.extend(resampled.into_iter().map(|s| s.clamp(-1.0, 1.0)));
	}

	pub fn enqueue_playback_i16(&self, samples: &[i16], sample_rate_hz: u32) {
		let f32s = i16_to_f32_pcm(samples);
		self.enqueue_playback(&f32s, sample_rate_hz);
	}

	pub fn enqueue_replay_i16(&self, samples: &[i16], sample_rate_hz: u32) -> ReplayNormalization {
		let (normalized, norm) = normalize_for_replay_i16(samples, sample_rate_hz);
		self.enqueue_playback(&normalized, sample_rate_hz);
		norm
	}

	/// Immediately clears speaker playback buffer for sub-50ms Barge-in response.
	pub fn flush_playback_immediately(&self) {
		let mut st = self.state.lock().unwrap();
		st.playback_queue_out.clear();
	}

	pub fn is_playing(&self) -> bool {
		let st = self.state.lock().unwrap();
		!st.playback_queue_out.is_empty()
	}

	pub fn output_sample_rate_hz(&self) -> u32 {
		self.state.lock().unwrap().output_sample_rate_hz
	}

	pub fn waveform_snapshot(&self) -> Vec<f32> {
		let st = self.state.lock().unwrap();
		st.waveform_bins.iter().copied().collect()
	}

	pub fn latest_rms(&self) -> f32 {
		self.state.lock().unwrap().latest_rms
	}

	/// Returns up to the most recent `len` AEC3-cleaned 16kHz mono samples for real-time Silero VAD.
	pub fn latest_vad_frame_16k(&self, len: usize) -> Vec<f32> {
		let st = self.state.lock().unwrap();
		let avail = st.recent_vad_ring_16k.len();
		if avail == 0 {
			return Vec::new();
		}
		let start = avail.saturating_sub(len);
		st.recent_vad_ring_16k.iter().skip(start).copied().collect()
	}

	fn try_open_wasapi_streams(
		state: Arc<Mutex<SharedAudioState>>,
	) -> (Option<cpal::Stream>, Option<cpal::Stream>) {
		let host = cpal::default_host();

		let output_stream = host.default_output_device().and_then(|dev| {
			let cfg = dev.default_output_config().ok()?;
			let sr = cfg.sample_rate();
			let ch_u16 = cfg.channels();
			let ch = ch_u16 as usize;
			let dev_name = dev.description().ok().map(|d| format_device_name(&d));
			if let Ok(mut st) = state.lock() {
				st.output_sample_rate_hz = sr;
			}
			let st_out = Arc::clone(&state);
			let stream = dev
				.build_output_stream(
					&cfg.into(),
					move |data: &mut [f32], _| {
						let frames = data.len() / ch;
						let pulled = if let Ok(mut st) = st_out.try_lock() {
							st.drain_output_and_feed_aec(frames, sr)
						} else {
							Vec::new()
						};
						if pulled.is_empty() {
							data.fill(0.0);
							return;
						}
						for (i, frame) in data.chunks_exact_mut(ch).enumerate() {
							let raw = pulled.get(i).copied().unwrap_or(0.0);
							let v = if raw.is_finite() {
								raw.clamp(-1.0, 1.0)
							} else {
								0.0
							};
							frame.fill(v);
						}
					},
					|err| tracing::warn!("WASAPI output stream error: {err}"),
					None,
				)
				.ok()?;
			stream.play().ok()?;
			if let Ok(mut st) = state.lock() {
				st.device_info.output_device_name = dev_name;
				st.device_info.output_sample_rate_hz = Some(sr);
				st.device_info.output_channels = Some(ch_u16);
			}
			Some(stream)
		});

		let input_stream = host.default_input_device().and_then(|dev| {
			let cfg = dev.default_input_config().ok()?;
			let sr = cfg.sample_rate();
			let ch_u16 = cfg.channels();
			let ch = ch_u16 as usize;
			let dev_name = dev.description().ok().map(|d| format_device_name(&d));
			let st_in = Arc::clone(&state);
			let stream = dev
				.build_input_stream(
					&cfg.into(),
					move |data: &[f32], _| {
						let mono = downmix_interleaved_to_mono(data, ch);
						let pcm_16k = resample_mono_sinc(&mono, sr, STANDARD_SAMPLE_RATE_HZ);
						if let Ok(mut st) = st_in.try_lock() {
							let clean = if let Some(aec) = st.aec.as_mut() {
								let c = aec.process_capture(&pcm_16k);
								if c.is_empty() { pcm_16k } else { c }
							} else {
								pcm_16k
							};
							let rms = compute_rms(&clean);
							let peak = compute_peak(&clean);
							st.latest_rms = rms;
							st.latest_peak = peak;
							if st.waveform_bins.len() >= WAVEFORM_HISTORY_BINS {
								st.waveform_bins.pop_front();
							}
							st.waveform_bins.push_back(rms);
							for &s in &clean {
								if st.recent_vad_ring_16k.len() >= VAD_RING_MAX_SAMPLES {
									st.recent_vad_ring_16k.pop_front();
								}
								st.recent_vad_ring_16k.push_back(s);
							}
							if st.is_capturing {
								st.captured_16k.extend_from_slice(&clean);
							}
						}
					},
					|err| tracing::warn!("WASAPI input stream error: {err}"),
					None,
				)
				.ok()?;
			stream.play().ok()?;
			if let Ok(mut st) = state.lock() {
				st.device_info.input_device_name = dev_name;
				st.device_info.input_sample_rate_hz = Some(sr);
				st.device_info.input_channels = Some(ch_u16);
			}
			Some(stream)
		});

		(input_stream, output_stream)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::level::{AudioLevelStatus, REPLAY_PEAK_CEILING, analyze_pcm_f32};
	use std::f32::consts::PI;

	fn make_sine_i16(sample_rate_hz: u32, duration_ms: usize, freq_hz: f32, peak: f32) -> Vec<i16> {
		let len = (sample_rate_hz as usize * duration_ms) / 1000;
		(0..len)
			.map(|i| {
				let s = (2.0 * PI * freq_hz * i as f32 / sample_rate_hz as f32).sin() * peak;
				(s.clamp(-1.0, 1.0) * 32767.0).round() as i16
			})
			.collect()
	}

	#[test]
	fn barge_in_flush_clears_playback_queue_immediately() {
		let engine = AudioEngine::new_headless();
		engine.enqueue_playback(&vec![0.25; 16_000], 16_000);
		assert!(engine.is_playing());

		engine.flush_playback_immediately();
		assert!(!engine.is_playing());
	}

	#[test]
	fn capture_records_duration_and_updates_waveform() {
		let engine = AudioEngine::new_headless();
		engine.start_capture();
		engine.push_synthetic_capture_16k(&vec![0.5; 8_000]);
		assert_eq!(engine.captured_duration_ms(), 500);
		assert!(engine.latest_rms() > 0.49);

		let (pcm, dur) = engine.stop_capture_i16();
		assert_eq!(dur, 500);
		assert_eq!(pcm.len(), 8_000);
	}

	#[test]
	fn enqueue_playback_sanitizes_non_finite_samples() {
		let engine = AudioEngine::new_headless();
		engine.enqueue_playback(&[0.2, f32::NAN, f32::INFINITY, -3.0], 16_000);
		let st = engine.state.lock().unwrap();
		assert!(st.playback_queue_out.iter().all(|s| s.is_finite()));
		assert!(st.playback_queue_out.iter().all(|s| (-1.0..=1.0).contains(s)));
		assert_eq!(st.output_sample_rate_hz, DEFAULT_PLAYBACK_RATE_HZ);
		assert_eq!(st.playback_queue_out.len(), 12);
	}

	#[test]
	fn idle_output_callbacks_keep_aec3_unattenuated_after_playback_ends() {
		let engine = AudioEngine::new_headless();
		let output_sr = DEFAULT_PLAYBACK_RATE_HZ;
		let frames_per_cb = 480;
		let samples_16k_per_cb = 160;

		let mut rng = 0x9E37_79B9u32;
		let playback_48k: Vec<f32> = (0..(output_sr as usize * 3 / 2))
			.map(|_| {
				rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
				let n = ((rng >> 9) as f32 / ((1u32 << 23) as f32)) * 2.0 - 1.0;
				n * 0.35
			})
			.collect();
		engine.enqueue_playback(&playback_48k, output_sr);

		{
			let mut st = engine.state.lock().unwrap();
			let silent_mic = vec![0.0f32; samples_16k_per_cb];
			for _ in 0..100 {
				let pulled = st.drain_output_and_feed_aec(frames_per_cb, output_sr);
				assert!(!pulled.is_empty());
				let _ = st.aec.as_mut().unwrap().process_capture(&silent_mic);
			}
		}

		engine.flush_playback_immediately();
		assert!(!engine.is_playing());

		let quiet_peak = 0.01 * std::f32::consts::SQRT_2;
		let total_idle_cbs = 100;
		let mut quiet_input = Vec::with_capacity(total_idle_cbs * samples_16k_per_cb);
		let mut cleaned_output = Vec::with_capacity(total_idle_cbs * samples_16k_per_cb);
		let mut sample_idx = 0usize;

		{
			let mut st = engine.state.lock().unwrap();
			for _ in 0..total_idle_cbs {
				let pulled = st.drain_output_and_feed_aec(frames_per_cb, output_sr);
				assert!(pulled.is_empty());

				let mut mic_chunk = Vec::with_capacity(samples_16k_per_cb);
				for _ in 0..samples_16k_per_cb {
					let t = sample_idx as f32 / 16_000.0;
					let s = (2.0 * PI * 260.0 * t).sin() * quiet_peak;
					mic_chunk.push(s);
					sample_idx += 1;
				}
				quiet_input.extend_from_slice(&mic_chunk);
				let clean = st.aec.as_mut().unwrap().process_capture(&mic_chunk);
				cleaned_output.extend_from_slice(&clean);
			}
		}

		let start_idx = 4_000;
		let in_rms = compute_rms(&quiet_input[start_idx..]);
		let out_rms = compute_rms(&cleaned_output[start_idx..]);
		let diff_db = 20.0 * (out_rms / in_rms.max(1e-7)).log10();
		assert!(
			diff_db.abs() <= 1.5,
			"quiet -40 dBFS capture must pass within +-1.5 dB when speakers are idle, got {diff_db:+.2} dB (in_rms={in_rms:.5}, out_rms={out_rms:.5})"
		);
	}

	#[test]
	fn enqueue_replay_i16_normalizes_quiet_speech_and_leaves_silence_or_loud_at_unity() {
		let engine = AudioEngine::new_headless();
		let sr = 16_000;

		let quiet_i16 = make_sine_i16(sr, 500, 300.0, 0.01414);
		let quiet_norm = engine.enqueue_replay_i16(&quiet_i16, sr);
		assert!(
			quiet_norm.gain_linear > 5.0,
			"expected significant boost for -40 dBFS recording, got {:.2}x",
			quiet_norm.gain_linear
		);
		let queued_quiet: Vec<f32> = engine.state.lock().unwrap().playback_queue_out.iter().copied().collect();
		let queued_metrics = analyze_pcm_f32(&queued_quiet, engine.output_sample_rate_hz());
		assert!(
			queued_metrics.linear_peak <= REPLAY_PEAK_CEILING + 0.03,
			"replayed audio must not clip, peak={:.3}",
			queued_metrics.linear_peak
		);
		assert!(
			queued_metrics.active_rms_dbfs > -24.0,
			"replayed quiet speech should be clearly audible, got {:.2} dBFS",
			queued_metrics.active_rms_dbfs
		);

		engine.flush_playback_immediately();
		let silence_i16 = vec![0i16; 8_000];
		let sil_norm = engine.enqueue_replay_i16(&silence_i16, sr);
		assert_eq!(sil_norm.gain_linear, 1.0);
		assert_eq!(sil_norm.gain_db, 0.0);

		engine.flush_playback_immediately();
		let loud_i16 = make_sine_i16(sr, 500, 300.0, 0.178);
		let loud_norm = engine.enqueue_replay_i16(&loud_i16, sr);
		assert_eq!(loud_norm.gain_linear, 1.0);
		assert_eq!(loud_norm.gain_db, 0.0);
	}

	#[test]
	fn live_input_level_reflects_synthetic_capture_rms_peak_and_status() {
		let engine = AudioEngine::new_headless();
		assert_eq!(engine.live_input_level().status, AudioLevelStatus::Silent);
		assert_eq!(engine.device_info(), AudioDeviceInfo::default());

		let good_samples: Vec<f32> = (0..1600)
			.map(|i| (2.0 * PI * 300.0 * i as f32 / 16_000.0).sin() * 0.1414)
			.collect();
		engine.push_synthetic_capture_16k(&good_samples);
		let level = engine.live_input_level();
		assert_eq!(level.status, AudioLevelStatus::Good);
		assert!((level.linear_peak - 0.1414).abs() < 0.002);
		assert!((level.rms_dbfs - (-20.0)).abs() < 0.3);
		assert!((level.peak_dbfs - (-17.0)).abs() < 0.3);

		let loud_samples: Vec<f32> = (0..1600)
			.map(|i| (2.0 * PI * 300.0 * i as f32 / 16_000.0).sin() * 0.92)
			.collect();
		engine.push_synthetic_capture_16k(&loud_samples);
		let loud_level = engine.live_input_level();
		assert_eq!(loud_level.status, AudioLevelStatus::TooLoud);
		assert!(loud_level.linear_peak > 0.90);
	}
}
