use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MaterialParseError {
	#[error("no JSON object found in material warmup output")]
	NoJsonObject,
	#[error("failed to parse material warmup JSON: {0}")]
	InvalidJson(#[from] serde_json::Error),
	#[error("missing required warmup field: {0}")]
	MissingField(&'static str),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WarmupLlmPayload {
	pub title: String,
	pub summary_zh: String,
	#[serde(default)]
	pub collocations: Vec<String>,
	pub discussion_prompt: String,
}

pub fn warmup_json_schema() -> serde_json::Value {
	serde_json::json!({
		"type": "object",
		"additionalProperties": false,
		"required": ["title", "summary_zh", "collocations", "discussion_prompt"],
		"properties": {
			"title": { "type": "string" },
			"summary_zh": { "type": "string" },
			"collocations": { "type": "array", "items": { "type": "string" } },
			"discussion_prompt": { "type": "string" }
		}
	})
}

pub fn parse_warmup_llm_output(raw: &str) -> Result<WarmupLlmPayload, MaterialParseError> {
	let start = raw.find('{').ok_or(MaterialParseError::NoJsonObject)?;
	let end = raw.rfind('}').ok_or(MaterialParseError::NoJsonObject)?;
	if end < start {
		return Err(MaterialParseError::NoJsonObject);
	}
	let payload: WarmupLlmPayload = serde_json::from_str(&raw[start..=end])?;
	if payload.title.trim().is_empty() {
		return Err(MaterialParseError::MissingField("title"));
	}
	if payload.discussion_prompt.trim().is_empty() {
		return Err(MaterialParseError::MissingField("discussion_prompt"));
	}
	Ok(payload)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn parses_warmup_json_inside_markdown_fence() {
		let raw = "```json\n{\"title\":\"Remote Work Tradeoffs\",\"summary_zh\":\"探討遠距辦公對團隊協作與專注力的影響。\",\"collocations\":[\"cut down on commute\",\"work asynchronously\",\"strike a balance\"],\"discussion_prompt\":\"Should companies mandate 3 days in the office, or is full remote always better?\"}\n```";
		let parsed = parse_warmup_llm_output(raw).unwrap();
		assert_eq!(parsed.title, "Remote Work Tradeoffs");
		assert_eq!(parsed.collocations.len(), 3);
	}
}
