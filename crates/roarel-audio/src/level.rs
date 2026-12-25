use crate::wav::i16_to_f32_pcm;

pub const SILENCE_FLOOR_DBFS: f32 = -96.0;
pub const REPLAY_TARGET_RMS_DBFS: f32 = -20.0;
pub const REPLAY_MAX_GAIN_LINEAR: f32 = 8.0;
pub const REPLAY_PEAK_CEILING: f32 = 0.89;

const ACTIVE_WINDOW_MS: usize = 50;
const ACTIVE_WINDOW_RMS_THRESHOLD: f32 = 0.001;
const REPLAY_MIN_PEAK_LINEAR: f32 = 0.002;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioLevelStatus {
	Silent,
	TooQuiet,
	Good,
	TooLoud,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioLevelMetrics {
	pub rms_dbfs: f32,
	pub active_rms_dbfs: f32,
	pub peak_dbfs: f32,
	pub linear_rms: f32,
	pub linear_peak: f32,
	pub status: AudioLevelStatus,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveInputLevel {
	pub rms_dbfs: f32,
	pub peak_dbfs: f32,
	pub linear_rms: f32,
	pub linear_peak: f32,
	pub status: AudioLevelStatus,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReplayNormalization {
	pub gain_linear: f32,
	pub gain_db: f32,
	pub input_metrics: AudioLevelMetrics,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AudioDeviceInfo {
	pub input_device_name: Option<String>,
	pub input_sample_rate_hz: Option<u32>,
	pub input_channels: Option<u16>,
	pub output_device_name: Option<String>,
	pub output_sample_rate_hz: Option<u32>,
	pub output_channels: Option<u16>,
}

pub fn linear_to_dbfs(linear: f32) -> f32 {
	if !linear.is_finite() || linear <= 0.0 {
		return SILENCE_FLOOR_DBFS;
	}
	(20.0 * linear.log10()).max(SILENCE_FLOOR_DBFS)
}

pub fn classify_level(active_rms_dbfs: f32, peak_dbfs: f32) -> AudioLevelStatus {
	if peak_dbfs >= -1.5 {
		AudioLevelStatus::TooLoud
	} else if peak_dbfs < -55.0 {
		AudioLevelStatus::Silent
	} else if active_rms_dbfs < -35.0 || peak_dbfs < -20.0 {
		AudioLevelStatus::TooQuiet
	} else {
		AudioLevelStatus::Good
	}
}

fn analyze_pcm_f32_internal(samples: &[f32], sample_rate_hz: u32) -> (AudioLevelMetrics, f32) {
	if samples.is_empty() {
		let metrics = AudioLevelMetrics {
			rms_dbfs: SILENCE_FLOOR_DBFS,
			active_rms_dbfs: SILENCE_FLOOR_DBFS,
			peak_dbfs: SILENCE_FLOOR_DBFS,
			linear_rms: 0.0,
			linear_peak: 0.0,
			status: classify_level(SILENCE_FLOOR_DBFS, SILENCE_FLOOR_DBFS),
		};
		return (metrics, 0.0);
	}

	let window_len = ((sample_rate_hz as usize).saturating_mul(ACTIVE_WINDOW_MS) / 1000).max(1);
	let mut total_sq_sum = 0.0f64;
	let mut linear_peak = 0.0f32;
	let mut active_sq_sum = 0.0f64;
	let mut active_windows = 0usize;

	for chunk in samples.chunks(window_len) {
		let mut chunk_sq_sum = 0.0f64;
		for &raw in chunk {
			let v = if raw.is_finite() { raw } else { 0.0 };
			linear_peak = linear_peak.max(v.abs());
			let vf = v as f64;
			chunk_sq_sum += vf * vf;
		}
		total_sq_sum += chunk_sq_sum;
		let window_rms = (chunk_sq_sum / chunk.len() as f64).sqrt() as f32;
		if window_rms >= ACTIVE_WINDOW_RMS_THRESHOLD {
			let wr = window_rms as f64;
			active_sq_sum += wr * wr;
			active_windows += 1;
		}
	}

	let linear_rms = (total_sq_sum / samples.len() as f64).sqrt() as f32;
	let active_rms = if active_windows > 0 {
		(active_sq_sum / active_windows as f64).sqrt() as f32
	} else {
		linear_rms
	};

	let rms_dbfs = linear_to_dbfs(linear_rms);
	let active_rms_dbfs = linear_to_dbfs(active_rms);
	let peak_dbfs = linear_to_dbfs(linear_peak);
	let status = classify_level(active_rms_dbfs, peak_dbfs);

	(
		AudioLevelMetrics {
			rms_dbfs,
			active_rms_dbfs,
			peak_dbfs,
			linear_rms,
			linear_peak,
			status,
		},
		active_rms,
	)
}

pub fn analyze_pcm_f32(samples: &[f32], sample_rate_hz: u32) -> AudioLevelMetrics {
	analyze_pcm_f32_internal(samples, sample_rate_hz).0
}

pub fn analyze_pcm_i16(samples: &[i16], sample_rate_hz: u32) -> AudioLevelMetrics {
	let f32s = i16_to_f32_pcm(samples);
	analyze_pcm_f32(&f32s, sample_rate_hz)
}

pub fn compute_replay_normalization(samples: &[f32], sample_rate_hz: u32) -> ReplayNormalization {
	let (input_metrics, active_rms) = analyze_pcm_f32_internal(samples, sample_rate_hz);
	if input_metrics.linear_peak < REPLAY_MIN_PEAK_LINEAR || active_rms < ACTIVE_WINDOW_RMS_THRESHOLD
	{
		return ReplayNormalization {
			gain_linear: 1.0,
			gain_db: 0.0,
			input_metrics,
		};
	}

	let target_rms = 10f32.powf(REPLAY_TARGET_RMS_DBFS / 20.0);
	let desired_gain = (target_rms / active_rms).clamp(1.0, REPLAY_MAX_GAIN_LINEAR);
	let gain_linear = desired_gain
		.min(REPLAY_PEAK_CEILING / input_metrics.linear_peak)
		.clamp(1.0, REPLAY_MAX_GAIN_LINEAR);
	let gain_db = 20.0 * gain_linear.log10();

	ReplayNormalization {
		gain_linear,
		gain_db,
		input_metrics,
	}
}

pub fn normalize_for_replay_f32(
	samples: &[f32],
	sample_rate_hz: u32,
) -> (Vec<f32>, ReplayNormalization) {
	let norm = compute_replay_normalization(samples, sample_rate_hz);
	let normalized = samples
		.iter()
		.map(|&s| {
			if s.is_finite() {
				(s * norm.gain_linear).clamp(-1.0, 1.0)
			} else {
				0.0
			}
		})
		.collect();
	(normalized, norm)
}

pub fn normalize_for_replay_i16(
	samples: &[i16],
	sample_rate_hz: u32,
) -> (Vec<f32>, ReplayNormalization) {
	let f32s = i16_to_f32_pcm(samples);
	normalize_for_replay_f32(&f32s, sample_rate_hz)
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::f32::consts::PI;

	fn sine_wave(sample_rate_hz: u32, duration_ms: usize, freq_hz: f32, peak: f32) -> Vec<f32> {
		let len = (sample_rate_hz as usize * duration_ms) / 1000;
		(0..len)
			.map(|i| (2.0 * PI * freq_hz * i as f32 / sample_rate_hz as f32).sin() * peak)
			.collect()
	}

	#[test]
	fn linear_to_dbfs_clamps_silence_and_non_finite_values() {
		assert_eq!(linear_to_dbfs(0.0), SILENCE_FLOOR_DBFS);
		assert_eq!(linear_to_dbfs(-0.5), SILENCE_FLOOR_DBFS);
		assert_eq!(linear_to_dbfs(f32::NAN), SILENCE_FLOOR_DBFS);
		assert_eq!(linear_to_dbfs(f32::INFINITY), SILENCE_FLOOR_DBFS);
		assert_eq!(linear_to_dbfs(1e-8), SILENCE_FLOOR_DBFS);
		assert!((linear_to_dbfs(1.0) - 0.0).abs() < 1e-4);
		assert!((linear_to_dbfs(0.1) - (-20.0)).abs() < 1e-3);
	}

	#[test]
	fn classify_and_analyze_cover_all_level_statuses() {
		let sr = 16_000;

		let silent = analyze_pcm_f32(&vec![0.0; 1600], sr);
		assert_eq!(silent.status, AudioLevelStatus::Silent);
		assert_eq!(silent.peak_dbfs, SILENCE_FLOOR_DBFS);

		let quiet = analyze_pcm_f32(&sine_wave(sr, 400, 300.0, 0.01414), sr);
		assert_eq!(quiet.status, AudioLevelStatus::TooQuiet);
		assert!((quiet.active_rms_dbfs - (-40.0)).abs() < 0.2);

		let good = analyze_pcm_f32(&sine_wave(sr, 400, 300.0, 0.1414), sr);
		assert_eq!(good.status, AudioLevelStatus::Good);
		assert!((good.active_rms_dbfs - (-20.0)).abs() < 0.2);

		let loud = analyze_pcm_f32(&sine_wave(sr, 400, 300.0, 0.90), sr);
		assert_eq!(loud.status, AudioLevelStatus::TooLoud);
		assert!(loud.peak_dbfs >= -1.5);
	}

	#[test]
	fn active_rms_ignores_leading_and_trailing_silence() {
		let sr = 16_000;
		let mut padded = vec![0.0f32; sr as usize * 2];
		padded.extend(sine_wave(sr, 500, 250.0, 0.1414));
		padded.extend(vec![0.0f32; sr as usize * 2]);

		let metrics = analyze_pcm_f32(&padded, sr);
		assert_eq!(metrics.status, AudioLevelStatus::Good);
		assert!(
			(metrics.active_rms_dbfs - (-20.0)).abs() < 0.5,
			"active_rms_dbfs should track speech segment (~-20 dBFS), got {:.2}",
			metrics.active_rms_dbfs
		);
		assert!(
			metrics.rms_dbfs < metrics.active_rms_dbfs - 6.0,
			"overall rms_dbfs ({:.2}) should be much lower than active_rms_dbfs ({:.2})",
			metrics.rms_dbfs,
			metrics.active_rms_dbfs
		);
	}

	#[test]
	fn replay_normalization_respects_silence_ceiling_and_gain_bounds() {
		let sr = 16_000;

		let (sil_out, sil_norm) = normalize_for_replay_f32(&vec![0.0005; 3200], sr);
		assert_eq!(sil_norm.gain_linear, 1.0);
		assert_eq!(sil_norm.gain_db, 0.0);
		assert!((sil_out[0] - 0.0005).abs() < 1e-6);

		let mut spiky = sine_wave(sr, 500, 300.0, 0.02);
		spiky[1000] = 0.45;
		let (spiky_out, spiky_norm) = normalize_for_replay_f32(&spiky, sr);
		let out_peak = spiky_out.iter().fold(0.0f32, |acc, &s| acc.max(s.abs()));
		assert!(spiky_norm.gain_linear > 1.5);
		assert!(
			out_peak <= REPLAY_PEAK_CEILING + 1e-4,
			"normalized peak {out_peak} must not exceed REPLAY_PEAK_CEILING ({REPLAY_PEAK_CEILING})"
		);

		let (san_out, _) = normalize_for_replay_f32(&[f32::NAN, f32::INFINITY, 0.1, -0.1], sr);
		assert!(san_out.iter().all(|s| s.is_finite()));
		assert_eq!(san_out[0], 0.0);
		assert_eq!(san_out[1], 0.0);
	}
}
