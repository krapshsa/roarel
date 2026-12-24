use std::f32::consts::PI;

pub fn resample_mono_linear(input: &[f32], from_hz: u32, to_hz: u32) -> Vec<f32> {
	if input.is_empty() || from_hz == 0 || to_hz == 0 {
		return Vec::new();
	}
	if from_hz == to_hz {
		return input.to_vec();
	}
	let ratio = (from_hz as f64) / (to_hz as f64);
	let out_len = ((input.len() as f64) / ratio).round().max(1.0) as usize;
	let mut out = Vec::with_capacity(out_len);
	for i in 0..out_len {
		let src_pos = (i as f64) * ratio;
		let idx = src_pos.floor() as usize;
		let frac = (src_pos - idx as f64) as f32;
		let s0 = input[idx.min(input.len() - 1)];
		let s1 = input[(idx + 1).min(input.len() - 1)];
		out.push(s0 + (s1 - s0) * frac);
	}
	out
}

pub fn resample_mono_sinc(input: &[f32], from_hz: u32, to_hz: u32) -> Vec<f32> {
	if input.is_empty() || from_hz == 0 || to_hz == 0 {
		return Vec::new();
	}
	if from_hz == to_hz {
		return input.to_vec();
	}
	if input.len() < 4 {
		return resample_mono_linear(input, from_hz, to_hz);
	}

	let ratio = (from_hz as f64) / (to_hz as f64);
	let out_len = ((input.len() as f64) / ratio).round().max(1.0) as usize;
	let cutoff = if to_hz < from_hz {
		0.92 * (to_hz as f32 / from_hz as f32)
	} else {
		0.96
	};
	let half_taps: isize = if to_hz < from_hz {
		((10.0 / cutoff).ceil() as isize).clamp(10, 24)
	} else {
		10
	};
	let half_taps_f = half_taps as f32;
	let last_idx = (input.len() - 1) as isize;

	let mut out = Vec::with_capacity(out_len);
	for i in 0..out_len {
		let src_pos = (i as f64) * ratio;
		let center = src_pos.floor() as isize;
		let frac = (src_pos - center as f64) as f32;

		let mut sum = 0.0f32;
		let mut weight_sum = 0.0f32;
		for tap in (-half_taps + 1)..=half_taps {
			let idx = (center + tap).clamp(0, last_idx) as usize;
			let dist = tap as f32 - frac;
			let window = if dist.abs() >= half_taps_f {
				0.0
			} else {
				0.5 * (1.0 + (PI * dist / half_taps_f).cos())
			};
			let x = dist * cutoff;
			let sinc = if x.abs() < 1e-6 {
				1.0
			} else {
				let px = PI * x;
				px.sin() / px
			};
			let w = sinc * window;
			sum += input[idx] * w;
			weight_sum += w;
		}
		let val = if weight_sum.abs() > 1e-6 {
			sum / weight_sum
		} else {
			input[center.clamp(0, last_idx) as usize]
		};
		out.push(val);
	}
	out
}

pub fn downmix_interleaved_to_mono(interleaved: &[f32], channels: usize) -> Vec<f32> {
	if channels <= 1 {
		return interleaved.to_vec();
	}
	let frames = interleaved.len() / channels;
	let inv = 1.0 / (channels as f32);
	let mut mono = Vec::with_capacity(frames);
	for frame in interleaved.chunks_exact(channels) {
		let sum: f32 = frame.iter().copied().sum();
		mono.push(sum * inv);
	}
	mono
}

pub fn compute_rms(samples: &[f32]) -> f32 {
	if samples.is_empty() {
		return 0.0;
	}
	let sum: f32 = samples.iter().map(|&s| s * s).sum();
	(sum / samples.len() as f32).sqrt()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn resamples_48k_to_16k_preserving_duration() {
		let input = vec![0.5f32; 4800];
		let out = resample_mono_linear(&input, 48_000, 16_000);
		assert_eq!(out.len(), 1600);
		assert!((out[800] - 0.5).abs() < 1e-5);
	}

	#[test]
	fn sinc_upsample_24k_to_48k_preserves_10khz_sibilant_clarity() {
		let n = 2400;
		let tone_10k: Vec<f32> = (0..n)
			.map(|i| (2.0 * PI * 10_000.0 * i as f32 / 24_000.0).sin())
			.collect();
		let upsampled = resample_mono_sinc(&tone_10k, 24_000, 48_000);
		assert_eq!(upsampled.len(), 4800);

		let mid = &upsampled[400..4400];
		let rms = compute_rms(mid);
		assert!(
			rms > 0.62,
			"10 kHz tone must preserve amplitude after 24k->48k sinc upsample, got rms={rms:.4}"
		);

		let corr: f32 = mid
			.iter()
			.enumerate()
			.map(|(k, &s)| {
				let i = k + 400;
				s * (2.0 * PI * 10_000.0 * i as f32 / 48_000.0).sin()
			})
			.sum::<f32>()
			/ mid.len() as f32;
		assert!(
			corr > 0.42,
			"upsampled signal must stay phase-locked at 10 kHz without aliasing, corr={corr:.4}"
		);
	}

	#[test]
	fn sinc_downsample_48k_to_16k_attenuates_out_of_band_aliasing() {
		let n = 4800;
		let tone_12k: Vec<f32> = (0..n)
			.map(|i| (2.0 * PI * 12_000.0 * i as f32 / 48_000.0).sin())
			.collect();
		let downsampled = resample_mono_sinc(&tone_12k, 48_000, 16_000);
		assert_eq!(downsampled.len(), 1600);
		let rms = compute_rms(&downsampled[100..1500]);
		assert!(
			rms < 0.05,
			"12 kHz out-of-band energy must be strongly attenuated below 8 kHz Nyquist, got rms={rms:.4}"
		);
	}
}
