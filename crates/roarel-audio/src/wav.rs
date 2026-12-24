use crate::AudioError;
use roarel_domain::models::SampleRateHz;
use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use std::path::Path;

/// Writes a 16-bit mono PCM WAV file atomically (write temp file then rename)
/// so Slow Path readers never observe a partially written recording.
pub fn write_pcm_i16_wav_atomic(
	path: &Path,
	samples: &[i16],
	sample_rate: SampleRateHz,
) -> Result<(), AudioError> {
	if let Some(parent) = path.parent()
		&& !parent.as_os_str().is_empty()
	{
		std::fs::create_dir_all(parent)?;
	}
	let tmp_path = path.with_extension("wav.tmp");
	{
		let spec = WavSpec {
			channels: 1,
			sample_rate: sample_rate.0,
			bits_per_sample: 16,
			sample_format: SampleFormat::Int,
		};
		let mut writer = WavWriter::create(&tmp_path, spec)?;
		for &s in samples {
			writer.write_sample(s)?;
		}
		writer.finalize()?;
	}
	std::fs::rename(&tmp_path, path)?;
	Ok(())
}

pub fn read_pcm_i16_wav(path: &Path) -> Result<(Vec<i16>, SampleRateHz), AudioError> {
	let mut reader = WavReader::open(path)?;
	let spec = reader.spec();
	let samples: Result<Vec<i16>, _> = reader.samples::<i16>().collect();
	Ok((samples?, SampleRateHz(spec.sample_rate)))
}

pub fn f32_to_i16_pcm(samples: &[f32]) -> Vec<i16> {
	samples
		.iter()
		.map(|&s| (s.clamp(-1.0, 1.0) * 32767.0).round() as i16)
		.collect()
}

pub fn i16_to_f32_pcm(samples: &[i16]) -> Vec<f32> {
	samples.iter().map(|&s| (s as f32) / 32768.0).collect()
}

#[cfg(test)]
mod tests {
	use super::*;
	use roarel_domain::models::STANDARD_SAMPLE_RATE_HZ;

	#[test]
	fn atomic_wav_write_and_read_roundtrip_is_bit_exact() {
		let path = std::env::temp_dir().join(format!(
			"coach_wav_test_{}.wav",
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.unwrap()
				.as_nanos()
		));
		let input: Vec<i16> = (-1000..1000).map(|x| (x * 15) as i16).collect();
		write_pcm_i16_wav_atomic(&path, &input, SampleRateHz(STANDARD_SAMPLE_RATE_HZ)).unwrap();

		let (loaded, sr) = read_pcm_i16_wav(&path).unwrap();
		assert_eq!(sr.0, STANDARD_SAMPLE_RATE_HZ);
		assert_eq!(loaded, input);
		let _ = std::fs::remove_file(&path);
	}
}
