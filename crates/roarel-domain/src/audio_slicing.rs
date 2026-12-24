use crate::models::{DEFAULT_SLICE_PADDING_MS, Millis, SampleRateHz};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SliceError {
	#[error("sample rate must be greater than zero")]
	InvalidSampleRate,
	#[error("end_ms ({end_ms}) cannot be less than start_ms ({start_ms})")]
	InvertedRange { start_ms: u32, end_ms: u32 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct SlicedAudio {
	pub samples: Vec<i16>,
	pub effective_start_ms: Millis,
	pub effective_end_ms: Millis,
}

pub fn slice_pcm_i16(
	samples: &[i16],
	sample_rate: SampleRateHz,
	start_ms: Millis,
	end_ms: Millis,
	padding_ms: u32,
) -> Result<SlicedAudio, SliceError> {
	if sample_rate.0 == 0 {
		return Err(SliceError::InvalidSampleRate);
	}
	if end_ms.0 < start_ms.0 {
		return Err(SliceError::InvertedRange {
			start_ms: start_ms.0,
			end_ms: end_ms.0,
		});
	}

	let total_ms = ((samples.len() as u64) * 1000) / (sample_rate.0 as u64);
	let padded_start_ms = start_ms.0.saturating_sub(padding_ms);
	let padded_end_ms = (end_ms.0 as u64 + padding_ms as u64).min(total_ms) as u32;

	let start_idx = ((padded_start_ms as u64) * (sample_rate.0 as u64) / 1000) as usize;
	let end_idx = (((padded_end_ms as u64) * (sample_rate.0 as u64)) / 1000) as usize;

	let clamped_start = start_idx.min(samples.len());
	let clamped_end = end_idx.min(samples.len()).max(clamped_start);

	Ok(SlicedAudio {
		samples: samples[clamped_start..clamped_end].to_vec(),
		effective_start_ms: Millis(padded_start_ms.min(total_ms as u32)),
		effective_end_ms: Millis(padded_end_ms),
	})
}

pub fn slice_word_with_default_padding(
	samples: &[i16],
	sample_rate: SampleRateHz,
	start_ms: Millis,
	end_ms: Millis,
) -> Result<SlicedAudio, SliceError> {
	slice_pcm_i16(samples, sample_rate, start_ms, end_ms, DEFAULT_SLICE_PADDING_MS)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn make_ramp_audio(duration_ms: u32, sr: u32) -> Vec<i16> {
		let count = (duration_ms as usize * sr as usize) / 1000;
		(0..count).map(|i| (i % 30_000) as i16).collect()
	}

	#[test]
	fn applies_120ms_padding_on_both_sides_in_middle() {
		let sr = SampleRateHz(16_000);
		let audio = make_ramp_audio(2_000, sr.0);
		let sliced = slice_word_with_default_padding(&audio, sr, Millis(500), Millis(900)).unwrap();

		assert_eq!(sliced.effective_start_ms, Millis(380));
		assert_eq!(sliced.effective_end_ms, Millis(1020));
		// 640 ms at 16 kHz = 10,240 samples.
		assert_eq!(sliced.samples.len(), 10_240);
		assert_eq!(sliced.samples[0], audio[(380 * 16) as usize]);
	}

	#[test]
	fn clamps_padding_at_audio_start_and_end() {
		let sr = SampleRateHz(16_000);
		let audio = make_ramp_audio(500, sr.0);
		let sliced = slice_word_with_default_padding(&audio, sr, Millis(50), Millis(450)).unwrap();

		assert_eq!(sliced.effective_start_ms, Millis(0));
		assert_eq!(sliced.effective_end_ms, Millis(500));
		assert_eq!(sliced.samples.len(), audio.len());
	}

	#[test]
	fn rejects_inverted_range_and_zero_sample_rate() {
		let audio = make_ramp_audio(500, 16_000);
		assert_eq!(
			slice_pcm_i16(&audio, SampleRateHz(16_000), Millis(300), Millis(100), 120),
			Err(SliceError::InvertedRange {
				start_ms: 300,
				end_ms: 100
			})
		);
		assert_eq!(
			slice_pcm_i16(&audio, SampleRateHz(0), Millis(100), Millis(200), 120),
			Err(SliceError::InvalidSampleRate)
		);
	}
}
