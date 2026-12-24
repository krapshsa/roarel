use crate::aec::Aec3Processor;
use crate::resample::{
	compute_rms, downmix_interleaved_to_mono, resample_mono_linear, resample_mono_sinc,
};
use crate::wav::{f32_to_i16_pcm, i16_to_f32_pcm};
use roarel_domain::models::STANDARD_SAMPLE_RATE_HZ;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

const WAVEFORM_HISTORY_BINS: usize = 64;
const VAD_RING_MAX_SAMPLES: usize = 1_024;
const DEFAULT_PLAYBACK_RATE_HZ: u32 = 48_000;

struct SharedAudioState {
	is_capturing: bool,
	captured_16k: Vec<f32>,
	recent_vad_ring_16k: VecDeque<f32>,
	playback_queue_out: VecDeque<f32>,
	output_sample_rate_hz: u32,
	waveform_bins: VecDeque<f32>,
	latest_rms: f32,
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
			aec: None,
		}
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

	pub fn start_capture(&self) {
		let mut st = self.state.lock().unwrap();
		st.captured_16k.clear();
		st.is_capturing = true;
	}

	/// Injects synthetic 16 kHz PCM samples (used for automated tests and offline simulation).
	pub fn push_synthetic_capture_16k(&self, samples_16k: &[f32]) {
		let mut st = self.state.lock().unwrap();
		let rms = compute_rms(samples_16k);
		st.latest_rms = rms;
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
			let ch = cfg.channels() as usize;
			if let Ok(mut st) = state.lock() {
				st.output_sample_rate_hz = sr;
			}
			let st_out = Arc::clone(&state);
			let stream = dev
				.build_output_stream(
					&cfg.into(),
					move |data: &mut [f32], _| {
						let frames = data.len() / ch;
						let mut pulled = Vec::with_capacity(frames);
						if let Ok(mut st) = st_out.try_lock() {
							for _ in 0..frames {
								if let Some(s) = st.playback_queue_out.pop_front() {
									pulled.push(s);
								} else {
									break;
								}
							}
							if !pulled.is_empty()
								&& let Some(aec) = st.aec.as_mut()
							{
								let render_16k =
									resample_mono_linear(&pulled, sr, STANDARD_SAMPLE_RATE_HZ);
								aec.feed_render(&render_16k);
							}
						}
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
			Some(stream)
		});

		let input_stream = host.default_input_device().and_then(|dev| {
			let cfg = dev.default_input_config().ok()?;
			let sr = cfg.sample_rate();
			let ch = cfg.channels() as usize;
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
							st.latest_rms = rms;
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
			Some(stream)
		});

		(input_stream, output_stream)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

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
}
