use crate::ProviderError;
use crate::traits::{LlmProvider, LlmRequest};
use async_trait::async_trait;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone)]
pub struct LlamaServerConfig {
	pub bin_path: PathBuf,
	pub model_path: PathBuf,
	pub mmproj_path: Option<PathBuf>,
	pub no_mmproj_offload: bool,
	pub device: Option<String>,
	pub host: String,
	pub port: u16,
	pub ctx_size: u32,
	pub gpu_layers: u32,
	pub kv_cache_quant: String,
	pub parallel_slots: Option<u32>,
	pub flash_attn: bool,
	pub cache_reuse: Option<u32>,
	pub tts_lang: Option<String>,
}

impl LlamaServerConfig {
	pub fn base_url(&self) -> String {
		format!("http://{}:{}", self.host, self.port)
	}
}

pub struct LlamaServerGuard {
	child: Child,
	base_url: String,
}

impl LlamaServerGuard {
	pub fn spawn(cfg: &LlamaServerConfig) -> Result<Self, ProviderError> {
		if !cfg.bin_path.exists() {
			return Err(ProviderError::MissingAsset {
				path: cfg.bin_path.display().to_string(),
				hint: "Run scripts/fetch-runtime.ps1 to download llama-server.exe into ./runtime/bin/"
					.into(),
			});
		}
		if !cfg.model_path.exists() {
			return Err(ProviderError::MissingAsset {
				path: cfg.model_path.display().to_string(),
				hint: "Download the GGUF model into ./models/ or switch active_profile = 'mock_dev'"
					.into(),
			});
		}
		if let Some(mm) = &cfg.mmproj_path
			&& !mm.exists()
		{
			return Err(ProviderError::MissingAsset {
				path: mm.display().to_string(),
				hint: "Download the matching mmproj GGUF file via scripts/fetch-models.ps1".into(),
			});
		}

		let mut cmd = Command::new(&cfg.bin_path);
		cmd.arg("-m").arg(&cfg.model_path);
		if let Some(mm) = &cfg.mmproj_path {
			cmd.arg("-mm").arg(mm);
			if cfg.no_mmproj_offload {
				cmd.arg("--no-mmproj-offload");
			}
		}
		if let Some(dev) = cfg.device.as_deref()
			&& !dev.trim().is_empty()
		{
			cmd.arg("--device").arg(dev.trim());
		}
		cmd.arg("--host")
			.arg(&cfg.host)
			.arg("--port")
			.arg(cfg.port.to_string())
			.arg("-c")
			.arg(cfg.ctx_size.to_string())
			.arg("-ngl")
			.arg(cfg.gpu_layers.to_string());
		if let Some(np) = cfg.parallel_slots {
			cmd.arg("-np").arg(np.to_string());
		}
		if !cfg.kv_cache_quant.trim().is_empty() {
			cmd.arg("-ctk")
				.arg(&cfg.kv_cache_quant)
				.arg("-ctv")
				.arg(&cfg.kv_cache_quant);
		}
		if cfg.flash_attn {
			cmd.arg("--flash-attn").arg("on");
		}
		if let Some(reuse) = cfg.cache_reuse {
			cmd.arg("--cache-reuse").arg(reuse.to_string());
		}
		if let Some(lang) = cfg.tts_lang.as_deref()
			&& !lang.trim().is_empty()
		{
			cmd.arg("--tts-lang").arg(lang.trim());
		}
		cmd.stdin(Stdio::null())
			.stdout(Stdio::null())
			.stderr(Stdio::null());
		#[cfg(windows)]
		{
			use std::os::windows::process::CommandExt;
			cmd.creation_flags(0x0800_0000);
		}
		let child = cmd.spawn()?;

		Ok(Self {
			child,
			base_url: cfg.base_url(),
		})
	}

	pub fn base_url(&self) -> &str {
		&self.base_url
	}

	pub async fn poll_health_url(base_url: &str, timeout_secs: u64) -> Result<(), ProviderError> {
		let client = reqwest::Client::new();
		let url = format!("{}/health", base_url.trim_end_matches('/'));
		let deadline = std::time::Instant::now() + std::time::Duration::from_secs(timeout_secs);
		while std::time::Instant::now() < deadline {
			if let Ok(resp) = client.get(&url).send().await
				&& resp.status().is_success()
			{
				return Ok(());
			}
			tokio::time::sleep(std::time::Duration::from_millis(300)).await;
		}
		Err(ProviderError::Runtime(format!(
			"llama-server did not become healthy at {url} within {timeout_secs}s"
		)))
	}

	pub async fn wait_until_healthy(&self, timeout_secs: u64) -> Result<(), ProviderError> {
		Self::poll_health_url(&self.base_url, timeout_secs).await
	}

	pub async fn warmup_llm_url(
		base_url: &str,
		sample_wav_path: Option<&Path>,
	) -> Result<(), ProviderError> {
		let client = reqwest::Client::builder()
			.connect_timeout(Duration::from_secs(5))
			.timeout(Duration::from_secs(45))
			.build()
			.unwrap_or_else(|_| reqwest::Client::new());
		let url = format!("{}/v1/chat/completions", base_url.trim_end_matches('/'));
		let warmup_sys = "You are a warm General American English conversation partner talking aloud with a learner practicing daily conversation and workplace small talk. Reply in 1 to 3 short natural spoken sentences using contractions and plain spoken phrasing without robotic openers or markdown. If the learner makes a noticeable grammar slip, mirror the natural form smoothly inside your reply without lecturing. Remember learner context naturally and end with one concrete follow-up question.";
		let user_content = if let Some(wav_path) = sample_wav_path {
			let p = wav_path.to_path_buf();
			if let Ok(Ok(bytes)) = tokio::task::spawn_blocking(move || std::fs::read(&p)).await
				&& bytes.len() >= 44
			{
				let b64 = encode_base64(&bytes);
				json!([
					{ "type": "input_audio", "input_audio": { "data": b64, "format": "wav" } },
					{ "type": "text", "text": "Warmup." }
				])
			} else {
				json!("Warmup.")
			}
		} else {
			json!("Warmup.")
		};
		let body = json!({
			"model": "local",
			"messages": [
				{ "role": "system", "content": warmup_sys },
				{ "role": "user", "content": user_content }
			],
			"stream": false,
			"max_tokens": 2,
			"temperature": 0.0,
			"chat_template_kwargs": {
				"enable_thinking": false
			}
		});
		let resp = client.post(&url).json(&body).send().await?;
		resp.error_for_status()?;
		Ok(())
	}
}

impl Drop for LlamaServerGuard {
	fn drop(&mut self) {
		let _ = self.child.kill();
		let _ = self.child.wait();
	}
}

pub fn encode_base64(input: &[u8]) -> String {
	const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
	let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
	let mut i = 0;
	while i < input.len() {
		let b0 = input[i];
		let b1 = if i + 1 < input.len() { input[i + 1] } else { 0 };
		let b2 = if i + 2 < input.len() { input[i + 2] } else { 0 };
		out.push(TABLE[(b0 >> 2) as usize] as char);
		out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
		if i + 1 < input.len() {
			out.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
		} else {
			out.push('=');
		}
		if i + 2 < input.len() {
			out.push(TABLE[(b2 & 0x3f) as usize] as char);
		} else {
			out.push('=');
		}
		i += 3;
	}
	out
}

pub struct LlamaServerLlm {
	client: reqwest::Client,
	base_url: String,
	native_audio_input: bool,
}

impl LlamaServerLlm {
	pub fn new(base_url: impl Into<String>) -> Self {
		Self {
			client: reqwest::Client::new(),
			base_url: base_url.into().trim_end_matches('/').to_string(),
			native_audio_input: false,
		}
	}

	pub fn with_native_audio(mut self, enabled: bool) -> Self {
		self.native_audio_input = enabled;
		self
	}

	fn serialize_messages(&self, request: &LlmRequest) -> serde_json::Value {
		let audio_b64 = if self.native_audio_input {
			request.input_audio_wav.as_deref().map(encode_base64)
		} else {
			None
		};
		let last_user_idx = if audio_b64.is_some() {
			request.messages.iter().rposition(|m| m.role == "user")
		} else {
			None
		};
		let items: Vec<serde_json::Value> = request
			.messages
			.iter()
			.enumerate()
			.map(|(idx, m)| {
				if Some(idx) == last_user_idx
					&& let Some(ref b64) = audio_b64
				{
					let mut parts = vec![json!({
						"type": "input_audio",
						"input_audio": {
							"data": b64,
							"format": "wav"
						}
					})];
					if !m.content.trim().is_empty() {
						parts.push(json!({
							"type": "text",
							"text": m.content
						}));
					}
					json!({
						"role": m.role,
						"content": parts
					})
				} else {
					json!({
						"role": m.role,
						"content": m.content
					})
				}
			})
			.collect();
		json!(items)
	}

	fn build_body(&self, request: &LlmRequest, stream: bool) -> serde_json::Value {
		// GBNF json_schema forces the first token to be '{', which conflicts with <think> blocks.
		let enable_thinking = request.thinking && request.json_schema.is_none();
		let mut body = json!({
			"model": "local",
			"messages": self.serialize_messages(request),
			"stream": stream,
			"max_tokens": request.max_tokens,
			"temperature": request.temperature,
			"chat_template_kwargs": {
				"enable_thinking": enable_thinking
			}
		});
		if let Some(schema) = &request.json_schema {
			body["response_format"] = json!({
				"type": "json_schema",
				"json_schema": {
					"name": "coach_diagnosis",
					"strict": true,
					"schema": schema
				}
			});
		}
		body
	}
}

#[async_trait]
impl LlmProvider for LlamaServerLlm {
	fn name(&self) -> &'static str {
		"llama_server_local"
	}

	fn supports_native_audio(&self) -> bool {
		self.native_audio_input
	}

	async fn stream_chat(
		&self,
		request: LlmRequest,
		token_tx: mpsc::Sender<String>,
		cancel: CancellationToken,
	) -> Result<String, ProviderError> {
		let url = format!("{}/v1/chat/completions", self.base_url);
		let body = self.build_body(&request, true);
		let resp = tokio::select! {
			_ = cancel.cancelled() => return Err(ProviderError::Cancelled),
			res = self.client.post(&url).json(&body).send() => res?,
		};
		let mut resp = resp.error_for_status()?;
		let mut full_text = String::new();
		let mut line_buf = String::new();

		loop {
			let next = tokio::select! {
				_ = cancel.cancelled() => return Err(ProviderError::Cancelled),
				item = resp.chunk() => item?,
			};
			let Some(chunk) = next else {
				break;
			};
			line_buf.push_str(&String::from_utf8_lossy(&chunk));

			while let Some(pos) = line_buf.find('\n') {
				let line = line_buf[..pos].trim().to_string();
				line_buf.drain(..=pos);
				let Some(data) = line.strip_prefix("data: ") else {
					continue;
				};
				if data == "[DONE]" {
					return Ok(full_text);
				}
				if let Ok(val) = serde_json::from_str::<serde_json::Value>(data)
					&& let Some(delta) = val["choices"][0]["delta"]["content"].as_str()
					&& !delta.is_empty()
				{
					full_text.push_str(delta);
					let _ = token_tx.send(delta.to_string()).await;
				}
			}
		}
		Ok(full_text)
	}

	async fn complete_json(
		&self,
		request: LlmRequest,
		cancel: CancellationToken,
	) -> Result<String, ProviderError> {
		let url = format!("{}/v1/chat/completions", self.base_url);
		let body = self.build_body(&request, false);
		let resp = tokio::select! {
			_ = cancel.cancelled() => return Err(ProviderError::Cancelled),
			res = self.client.post(&url).json(&body).send() => res?,
		};
		let resp = resp.error_for_status()?;
		let val: serde_json::Value = resp.json().await?;
		val["choices"][0]["message"]["content"]
			.as_str()
			.map(ToOwned::to_owned)
			.ok_or_else(|| ProviderError::Runtime("missing content in llama-server response".into()))
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::traits::ChatMessage;

	#[test]
	fn base64_encoder_matches_rfc4648_vectors() {
		assert_eq!(encode_base64(b""), "");
		assert_eq!(encode_base64(b"f"), "Zg==");
		assert_eq!(encode_base64(b"fo"), "Zm8=");
		assert_eq!(encode_base64(b"foo"), "Zm9v");
		assert_eq!(encode_base64(b"foobar"), "Zm9vYmFy");
	}

	#[test]
	fn native_audio_attaches_input_audio_part_to_last_user_message() {
		let llm = LlamaServerLlm::new("http://127.0.0.1:18080").with_native_audio(true);
		let req = LlmRequest {
			messages: vec![
				ChatMessage {
					role: "system".into(),
					content: "sys".into(),
				},
				ChatMessage {
					role: "user".into(),
					content: "hello".into(),
				},
			],
			thinking: false,
			json_schema: None,
			max_tokens: 64,
			temperature: 0.7,
			input_audio_wav: Some(b"RIFF".to_vec()),
		};
		let body = llm.build_body(&req, true);
		assert_eq!(body["messages"][1]["content"][0]["type"], "input_audio");
		assert_eq!(
			body["messages"][1]["content"][0]["input_audio"]["data"],
			"UklGRg=="
		);
		assert_eq!(body["messages"][1]["content"][1]["text"], "hello");
	}
}
