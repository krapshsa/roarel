use sonora_aec3::block::Block;
use sonora_aec3::block_processor::BlockProcessor;
use sonora_aec3::common::BLOCK_SIZE;
use sonora_aec3::config::EchoCanceller3Config;

const SCALE_TO_WEBRTC: f32 = 32768.0;
const SCALE_FROM_WEBRTC: f32 = 1.0 / 32768.0;

fn sanitize_sample(s: f32) -> f32 {
	if s.is_finite() {
		s.clamp(-1.0, 1.0)
	} else {
		0.0
	}
}

/// Pure-Rust WebRTC AEC3 wrapper for 16 kHz mono duplex audio.
/// Internally buffers arbitrary chunks into WebRTC's 64-sample (4 ms) blocks.
pub struct Aec3Processor {
	processor: BlockProcessor,
	render_pending: Vec<f32>,
	capture_pending: Vec<f32>,
}

impl Aec3Processor {
	pub fn new_16k_mono() -> Self {
		let cfg = EchoCanceller3Config::default();
		let processor = BlockProcessor::new(&cfg, 16_000, 1, 1);
		Self {
			processor,
			render_pending: Vec::with_capacity(BLOCK_SIZE * 4),
			capture_pending: Vec::with_capacity(BLOCK_SIZE * 4),
		}
	}

	fn reset_processor(&mut self) {
		let cfg = EchoCanceller3Config::default();
		self.processor = BlockProcessor::new(&cfg, 16_000, 1, 1);
		self.render_pending.clear();
	}

	/// Feeds far-end (speaker playback) normalized f32 [-1.0, 1.0] samples.
	pub fn feed_render(&mut self, samples: &[f32]) {
		self.render_pending
			.extend(samples.iter().map(|&s| sanitize_sample(s)));
		let mut block = Block::new(1, 1);
		while self.render_pending.len() >= BLOCK_SIZE {
			{
				let dst = block.view_mut(0, 0);
				for (d, s) in dst.iter_mut().zip(self.render_pending.drain(..BLOCK_SIZE)) {
					*d = s * SCALE_TO_WEBRTC;
				}
			}
			self.processor.buffer_render(&block);
		}
	}

	/// Processes near-end (microphone) normalized f32 [-1.0, 1.0] samples,
	/// returning echo-cancelled normalized f32 samples.
	pub fn process_capture(&mut self, samples: &[f32]) -> Vec<f32> {
		self.capture_pending
			.extend(samples.iter().map(|&s| sanitize_sample(s)));
		let mut out = Vec::with_capacity(self.capture_pending.len());
		let mut block = Block::new(1, 1);
		let mut raw_block = [0.0f32; BLOCK_SIZE];

		while self.capture_pending.len() >= BLOCK_SIZE {
			for (dst, s) in raw_block
				.iter_mut()
				.zip(self.capture_pending.drain(..BLOCK_SIZE))
			{
				*dst = s;
			}
			{
				let dst = block.view_mut(0, 0);
				for (d, &s) in dst.iter_mut().zip(raw_block.iter()) {
					*d = s * SCALE_TO_WEBRTC;
				}
			}
			self.processor
				.process_capture(false, false, None, &mut block);
			let processed = block.view(0, 0);
			if processed.iter().all(|v| v.is_finite()) {
				for &v in processed {
					out.push((v * SCALE_FROM_WEBRTC).clamp(-1.0, 1.0));
				}
			} else {
				self.reset_processor();
				out.extend_from_slice(&raw_block);
			}
		}
		out
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::resample::compute_rms;

	#[test]
	fn suppresses_synthetic_speaker_echo_leakage() {
		let mut aec = Aec3Processor::new_16k_mono();
		let total_samples = 16_000 * 3;
		let delay = 160usize;

		let mut state = 0x1234_5678u32;
		let mut render = Vec::with_capacity(total_samples);
		for _ in 0..total_samples {
			state = state.wrapping_mul(1664525).wrapping_add(1013904223);
			let n = ((state >> 9) as f32 / ((1u32 << 23) as f32)) * 2.0 - 1.0;
			render.push(n * 0.4);
		}

		let mut capture = vec![0.0f32; total_samples];
		for i in delay..total_samples {
			capture[i] = render[i - delay] * 0.6;
		}

		let mut cleaned = Vec::with_capacity(total_samples);
		for chunk_idx in 0..(total_samples / 160) {
			let start = chunk_idx * 160;
			let end = start + 160;
			aec.feed_render(&render[start..end]);
			let out = aec.process_capture(&capture[start..end]);
			cleaned.extend_from_slice(&out);
		}

		let tail_start = cleaned.len() - 16_000;
		let echo_in_rms = compute_rms(&capture[tail_start..cleaned.len()]);
		let residual_rms = compute_rms(&cleaned[tail_start..]);
		let suppression_db = 20.0 * (echo_in_rms / residual_rms.max(1e-7)).log10();
		assert!(
			suppression_db > 10.0,
			"expected > 10 dB echo suppression, got {suppression_db:.2} dB (in={echo_in_rms:.4}, out={residual_rms:.4})"
		);
	}

	#[test]
	fn recovers_cleanly_from_non_finite_render_and_capture_samples() {
		let mut aec = Aec3Processor::new_16k_mono();
		aec.feed_render(&vec![f32::NAN; 512]);
		aec.feed_render(&vec![f32::INFINITY; 512]);

		let speech: Vec<f32> = (0..1600)
			.map(|i| {
				if i < 16 {
					f32::NAN
				} else {
					(2.0 * std::f32::consts::PI * 220.0 * i as f32 / 16_000.0).sin() * 0.25
				}
			})
			.collect();
		let cleaned = aec.process_capture(&speech);
		assert!(!cleaned.is_empty());
		assert!(
			cleaned.iter().all(|s| s.is_finite()),
			"AEC3 output must remain finite after NaN/Inf render and capture inputs"
		);
		let rms = compute_rms(&cleaned);
		assert!(
			rms > 0.05,
			"speech energy must survive after NaN render sanitization, got rms={rms:.5}"
		);
	}
}
