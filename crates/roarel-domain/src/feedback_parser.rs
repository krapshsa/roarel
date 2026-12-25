use crate::models::{AnalysisStatus, CoachDiagnosis, ProsodySummary, TurnId, WordTiming};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoachParseError {
	#[error("no JSON object found in LLM output")]
	NoJsonObject,
	#[error("LLM output JSON was truncated before closing brace")]
	TruncatedJson,
	#[error("failed to deserialize coach JSON: {0}")]
	InvalidJson(#[from] serde_json::Error),
	#[error("missing required coach field: {0}")]
	MissingField(&'static str),
	#[error("field '{0}' must be written in English, not Chinese")]
	NonEnglishTargetField(&'static str),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CoachLlmPayload {
	pub grammar_corrected: String,
	#[serde(default)]
	pub grammar_explanation_zh: String,
	pub native_casual: String,
	#[serde(default)]
	pub native_workplace: String,
	#[serde(default)]
	pub chinglish_note_zh: String,
	#[serde(default)]
	pub accent_coaching_zh: Vec<String>,
	#[serde(default)]
	pub collocations_to_save: Vec<String>,
}

pub fn coach_json_schema() -> serde_json::Value {
	serde_json::json!({
		"type": "object",
		"additionalProperties": false,
		"required": [
			"grammar_corrected",
			"grammar_explanation_zh",
			"native_casual",
			"native_workplace",
			"chinglish_note_zh",
			"accent_coaching_zh",
			"collocations_to_save"
		],
		"properties": {
			"grammar_corrected": {
				"type": "string",
				"description": "ENGLISH ONLY. Minimal grammar-corrected English version of the learner's utterance. Never Chinese."
			},
			"grammar_explanation_zh": {
				"type": "string",
				"description": "Traditional Chinese (繁體中文) concise explanation (1-2 sentences) of the English grammar fix."
			},
			"native_casual": {
				"type": "string",
				"description": "ENGLISH ONLY. Natural everyday spoken American/British English rewrite. Never Chinese."
			},
			"native_workplace": {
				"type": "string",
				"description": "ENGLISH ONLY. Polished professional workplace English rewrite. Never Chinese."
			},
			"chinglish_note_zh": {
				"type": "string",
				"description": "Traditional Chinese (繁體中文) brief note (1-2 sentences) pointing out any literal Chinese-to-English phrasing."
			},
			"accent_coaching_zh": {
				"type": "array",
				"items": { "type": "string" },
				"description": "At most 3 concise Traditional Chinese (繁體中文) bullets grounded strictly in the provided acoustic metrics."
			},
			"collocations_to_save": {
				"type": "array",
				"items": { "type": "string" },
				"description": "2 to 4 short ENGLISH ONLY collocations or phrases to remember (no Chinese)."
			}
		}
	})
}

pub fn contains_cjk(s: &str) -> bool {
	s.chars().any(|c| {
		matches!(
			c as u32,
			0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x3000..=0x303F
		)
	})
}

fn strip_think_blocks(raw: &str) -> String {
	let mut out = raw.to_string();
	while let Some(start) = out.find("<think>") {
		if let Some(end_rel) = out[start..].find("</think>") {
			let end = start + end_rel + "</think>".len();
			out.replace_range(start..end, "");
		} else {
			out.truncate(start);
			break;
		}
	}
	out
}

enum ExtractOutcome<'a> {
	Found(&'a str),
	Truncated,
	NotFound,
}

fn extract_balanced_json_object(input: &str) -> ExtractOutcome<'_> {
	let Some(start) = input.find('{') else {
		return ExtractOutcome::NotFound;
	};
	let mut depth = 0usize;
	let mut in_string = false;
	let mut escaped = false;

	for (offset, ch) in input[start..].char_indices() {
		if in_string {
			if escaped {
				escaped = false;
			} else if ch == '\\' {
				escaped = true;
			} else if ch == '"' {
				in_string = false;
			}
			continue;
		}
		match ch {
			'"' => in_string = true,
			'{' => depth += 1,
			'}' => {
				depth = depth.saturating_sub(1);
				if depth == 0 {
					return ExtractOutcome::Found(&input[start..=start + offset]);
				}
			}
			_ => {}
		}
	}
	ExtractOutcome::Truncated
}

fn remove_trailing_commas(json: &str) -> String {
	let mut out = String::with_capacity(json.len());
	let chars: Vec<char> = json.chars().collect();
	let mut in_string = false;
	let mut escaped = false;
	let mut i = 0;

	while i < chars.len() {
		let ch = chars[i];
		if in_string {
			out.push(ch);
			if escaped {
				escaped = false;
			} else if ch == '\\' {
				escaped = true;
			} else if ch == '"' {
				in_string = false;
			}
			i += 1;
			continue;
		}
		if ch == '"' {
			in_string = true;
			out.push(ch);
			i += 1;
			continue;
		}
		if ch == ',' {
			let mut j = i + 1;
			while j < chars.len() && chars[j].is_whitespace() {
				j += 1;
			}
			if j < chars.len() && (chars[j] == '}' || chars[j] == ']') {
				i += 1;
				continue;
			}
		}
		out.push(ch);
		i += 1;
	}
	out
}

pub(crate) fn extract_repaired_json(raw: &str) -> Result<String, &'static str> {
	let cleaned = strip_think_blocks(raw);
	let candidate = match extract_balanced_json_object(&cleaned) {
		ExtractOutcome::Found(s) => s,
		ExtractOutcome::Truncated => return Err("truncated JSON object in LLM output"),
		ExtractOutcome::NotFound => return Err("no JSON object found in LLM output"),
	};
	Ok(remove_trailing_commas(candidate))
}

pub fn parse_coach_llm_output(raw: &str) -> Result<CoachLlmPayload, CoachParseError> {
	let cleaned = strip_think_blocks(raw);
	let candidate = match extract_balanced_json_object(&cleaned) {
		ExtractOutcome::Found(s) => s,
		ExtractOutcome::Truncated => return Err(CoachParseError::TruncatedJson),
		ExtractOutcome::NotFound => return Err(CoachParseError::NoJsonObject),
	};
	let repaired = remove_trailing_commas(candidate);
	let mut payload: CoachLlmPayload = serde_json::from_str(&repaired)?;

	if payload.grammar_corrected.trim().is_empty() {
		return Err(CoachParseError::MissingField("grammar_corrected"));
	}
	if payload.native_casual.trim().is_empty() {
		return Err(CoachParseError::MissingField("native_casual"));
	}
	if contains_cjk(&payload.grammar_corrected) {
		return Err(CoachParseError::NonEnglishTargetField("grammar_corrected"));
	}
	if contains_cjk(&payload.native_casual) {
		return Err(CoachParseError::NonEnglishTargetField("native_casual"));
	}
	if !payload.native_workplace.trim().is_empty() && contains_cjk(&payload.native_workplace) {
		return Err(CoachParseError::NonEnglishTargetField("native_workplace"));
	}

	// Strip any accidental Chinese parenthetical gloss from English collocations.
	payload.collocations_to_save = payload
		.collocations_to_save
		.into_iter()
		.map(|c| {
			c.split('(')
				.next()
				.unwrap_or(&c)
				.split('（')
				.next()
				.unwrap_or(&c)
				.trim()
				.to_string()
		})
		.filter(|c| !c.is_empty() && !contains_cjk(c))
		.collect();

	Ok(payload)
}

pub fn build_completed_diagnosis(
	turn_id: TurnId,
	verbatim_text: String,
	words: Vec<WordTiming>,
	prosody: Option<ProsodySummary>,
	payload: CoachLlmPayload,
) -> CoachDiagnosis {
	CoachDiagnosis {
		turn_id,
		status: AnalysisStatus::Completed,
		verbatim_text: verbatim_text.clone(),
		words,
		prosody,
		grammar_original: verbatim_text,
		grammar_corrected: payload.grammar_corrected,
		grammar_explanation_zh: payload.grammar_explanation_zh,
		native_casual: payload.native_casual,
		native_workplace: payload.native_workplace,
		chinglish_note_zh: payload.chinglish_note_zh,
		accent_coaching_zh: payload.accent_coaching_zh,
		collocations_to_save: payload.collocations_to_save,
		error_message: None,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn parses_fenced_json_with_think_tags_and_trailing_commas() {
		let raw = r#"
<think>Let me analyze the learner's utterance carefully.</think>
Here is the diagnosis:
```json
{
  "grammar_corrected": "I am looking forward to meeting you.",
  "grammar_explanation_zh": "look forward to 後接動名詞 V-ing。",
  "native_casual": "Can't wait to meet you!",
  "native_workplace": "I'm really looking forward to meeting with you.",
  "chinglish_note_zh": "避免將「期待見你」直譯成 expect to see you。",
  "accent_coaching_zh": ["think 的 /θ/ 舌尖輕觸上齒背。"],
  "collocations_to_save": ["look forward to + V-ing",],
}
```
"#;
		let parsed = parse_coach_llm_output(raw).expect("must repair and parse coach JSON");
		assert_eq!(
			parsed.grammar_corrected,
			"I am looking forward to meeting you."
		);
		assert_eq!(parsed.collocations_to_save, vec!["look forward to + V-ing"]);
	}

	#[test]
	fn rejects_truncated_or_missing_required_fields() {
		let truncated = r#"{"grammar_corrected": "Hi""#;
		assert!(matches!(
			parse_coach_llm_output(truncated),
			Err(CoachParseError::TruncatedJson)
		));

		let no_obj = "just plain text";
		assert!(matches!(
			parse_coach_llm_output(no_obj),
			Err(CoachParseError::NoJsonObject)
		));

		let empty_required = r#"{"grammar_corrected": "", "native_casual": "Hey there"}"#;
		assert!(matches!(
			parse_coach_llm_output(empty_required),
			Err(CoachParseError::MissingField("grammar_corrected"))
		));
	}

	#[test]
	fn rejects_chinese_in_english_rewrite_fields() {
		let bad = r#"{
			"grammar_corrected": "這是一個測試。",
			"grammar_explanation_zh": "測試說明",
			"native_casual": "This is a test.",
			"native_workplace": "This is a test."
		}"#;
		assert!(matches!(
			parse_coach_llm_output(bad),
			Err(CoachParseError::NonEnglishTargetField("grammar_corrected"))
		));

		let bad_casual = r#"{
			"grammar_corrected": "So this is a test.",
			"grammar_explanation_zh": "說明",
			"native_casual": "這是在做測試喔。",
			"native_workplace": "This is a quick test."
		}"#;
		assert!(matches!(
			parse_coach_llm_output(bad_casual),
			Err(CoachParseError::NonEnglishTargetField("native_casual"))
		));
	}
}
