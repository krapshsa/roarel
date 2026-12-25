use crate::config::UiLocale;
use crate::feedback_parser::contains_cjk;
use crate::learning::LocalizedText;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SprintPreset {
	Quick60_45_30,
	Classic120_90_60,
}

impl SprintPreset {
	pub fn round_seconds(self) -> [u32; 3] {
		match self {
			Self::Quick60_45_30 => [60, 45, 30],
			Self::Classic120_90_60 => [120, 90, 60],
		}
	}

	pub fn label(self) -> &'static str {
		match self {
			Self::Quick60_45_30 => "60s → 45s → 30s",
			Self::Classic120_90_60 => "2m → 1.5m → 1m",
		}
	}
}

#[derive(Debug, Clone, Copy)]
pub struct SprintTopic {
	pub id: &'static str,
	pub title: LocalizedText,
	pub prompt_en: &'static str,
	pub cue_zh: LocalizedText,
}

pub const SPRINT_TOPICS: &[SprintTopic] = &[
	SprintTopic {
		id: "island_intro",
		title: LocalizedText {
			zh_tw: "個人定位島（自我介紹與專長）",
			zh_cn: "个人定位岛（自我介绍与专长）",
			en: "Personal Island (Who You Are & What You Build)",
		},
		prompt_en: "Explain what you do, one project you're proud of, and what you're exploring next.",
		cue_zh: LocalizedText {
			zh_tw: "打造你的招牌 60 秒自我介紹，練熟後可直接存成「對話島嶼」隨時套用。",
			zh_cn: "打造你的招牌 60 秒自我介绍，练熟后可直接存成“对话岛屿”随时复用。",
			en: "Build a polished personal speaking island you can deploy effortlessly in real chats.",
		},
	},
	SprintTopic {
		id: "problem_solved",
		title: LocalizedText {
			zh_tw: "解決棘手問題的故事（STAR）",
			zh_cn: "解决棘手问题的故事（STAR）",
			en: "A Tricky Problem You Solved",
		},
		prompt_en: "Walk through a recent challenge: what went wrong, what trade-off you made, and how it turned out.",
		cue_zh: LocalizedText {
			zh_tw: "第一輪先完整講完，第二、三輪刪掉贅詞並加速銜接因果關係。",
			zh_cn: "第一轮先完整讲完，第二、三轮删掉赘词并加快衔接因果关系。",
			en: "Get the story out in Round 1, then tighten transitions and drop hesitations in Rounds 2–3.",
		},
	},
	SprintTopic {
		id: "daily_routine",
		title: LocalizedText {
			zh_tw: "高效率日常與放鬆習慣",
			zh_cn: "高效率日常与放松习惯",
			en: "Daily Habit That Keeps You Sharp",
		},
		prompt_en: "Describe a daily habit or routine that noticeably improves your focus, energy, or mood.",
		cue_zh: LocalizedText {
			zh_tw: "練習用具體細節取代籠統形容詞，感受語速與單次流暢長度（MLR）提升。",
			zh_cn: "练习用具体细节取代笼统形容词，感受语速与单次流畅长度（MLR）提升。",
			en: "Use vivid concrete details and watch your Mean Length of Run climb across rounds.",
		},
	},
	SprintTopic {
		id: "ai_work_opinion",
		title: LocalizedText {
			zh_tw: "觀點陳述（AI 與遠距協作）",
			zh_cn: "观点陈述（AI 与远程协作）",
			en: "Opinion on AI & Modern Work",
		},
		prompt_en: "Share your honest take on how AI tools are changing your field—both the upside and the hidden risk.",
		cue_zh: LocalizedText {
			zh_tw: "練習「立場 → 論據 → 反面權衡」結構，在時間壓力下保持清晰重音節奏。",
			zh_cn: "练习“立场 → 论据 → 反面权衡”结构，在时间压力下保持清晰重音节奏。",
			en: "Structure stance, evidence, and trade-off while keeping stress-timed rhythm under time pressure.",
		},
	},
	SprintTopic {
		id: "algorithm_walkthrough",
		title: LocalizedText {
			zh_tw: "演算法思路 60 秒快講",
			zh_cn: "算法思路 60 秒快讲",
			en: "Explain an Algorithm in 60s",
		},
		prompt_en: "Pick a classic algorithm or data structure you know well—explain the core intuition, why brute force is slow, and the time/space trade-off.",
		cue_zh: LocalizedText {
			zh_tw: "先講直覺核心再帶複雜度，第二、三輪把零散步驟壓縮成俐落的技術口語。",
			zh_cn: "先讲直觉核心再带复杂度，第二、三轮把零散步骤压缩成利落的技术口语。",
			en: "Lead with the core intuition before Big-O, then tighten transitions across Rounds 2–3.",
		},
	},
	SprintTopic {
		id: "architecture_tradeoff",
		title: LocalizedText {
			zh_tw: "系統設計權衡快講",
			zh_cn: "系统设计权衡快讲",
			en: "System Trade-off Pitch",
		},
		prompt_en: "Pitch one real architecture decision—such as caching, queues, or SQL vs. NoSQL—covering the bottleneck, your chosen design, and the downside you accepted.",
		cue_zh: LocalizedText {
			zh_tw: "練習「瓶頸 → 取捨方案 → 接受的代價」三段式快講，模擬白板面試與技術評審。",
			zh_cn: "练习“瓶颈 → 取舍方案 → 接受的代价”三段式快讲，模拟白板面试与技术评审。",
			en: "Hit bottleneck, chosen design, and accepted downside—just like a real design review.",
		},
	},
];

impl SprintTopic {
	pub fn title_for(self, locale: UiLocale) -> &'static str {
		self.title.get(locale)
	}

	pub fn cue_for(self, locale: UiLocale) -> &'static str {
		self.cue_zh.get(locale)
	}
}

#[derive(Debug, Clone, PartialEq)]
pub struct SprintRoundResult {
	pub round_index: u8,
	pub target_seconds: u32,
	pub actual_duration_ms: u32,
	pub transcript: String,
	pub wpm: f32,
	pub articulation_rate_wpm: f32,
	pub mean_length_of_run: f32,
	pub phonation_time_ratio: f32,
	pub pause_count: usize,
	pub filler_count: u32,
	pub repetition_count: u32,
	pub pronunciation_pct: f32,
	pub ae_upgraded_text: String,
	pub ae_tips_zh: Vec<String>,
	pub ae_key_phrases: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FluencySprintProgression {
	pub rounds_completed: usize,
	pub wpm_delta: f32,
	pub mlr_delta: f32,
	pub filler_delta: i32,
	pub pronunciation_delta_pct: f32,
	pub island_draft: Option<String>,
}

pub fn compute_sprint_progression(rounds: &[SprintRoundResult]) -> FluencySprintProgression {
	let Some(first) = rounds.first() else {
		return FluencySprintProgression {
			rounds_completed: 0,
			wpm_delta: 0.0,
			mlr_delta: 0.0,
			filler_delta: 0,
			pronunciation_delta_pct: 0.0,
			island_draft: None,
		};
	};
	let last = rounds.last().unwrap_or(first);
	let island_draft = rounds
		.iter()
		.rev()
		.find_map(|r| {
			let upgraded = r.ae_upgraded_text.trim();
			if !upgraded.is_empty() && !contains_cjk(upgraded) {
				Some(upgraded.to_string())
			} else if !r.transcript.trim().is_empty() {
				Some(r.transcript.trim().to_string())
			} else {
				None
			}
		});

	FluencySprintProgression {
		rounds_completed: rounds.len(),
		wpm_delta: last.wpm - first.wpm,
		mlr_delta: last.mean_length_of_run - first.mean_length_of_run,
		filler_delta: last.filler_count as i32 - first.filler_count as i32,
		pronunciation_delta_pct: last.pronunciation_pct - first.pronunciation_pct,
		island_draft,
	}
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SprintAePayload {
	pub upgraded_text: String,
	#[serde(default)]
	pub tips_zh: Vec<String>,
	#[serde(default)]
	pub key_phrases: Vec<String>,
}

pub fn sprint_ae_json_schema() -> serde_json::Value {
	serde_json::json!({
		"type": "object",
		"additionalProperties": false,
		"required": ["upgraded_text", "tips_zh", "key_phrases"],
		"properties": {
			"upgraded_text": {
				"type": "string",
				"description": "ENGLISH ONLY. Tight, natural spoken English version of the learner's monologue (2-4 sentences) ready to retell faster in the next compressed round."
			},
			"tips_zh": {
				"type": "array",
				"items": { "type": "string" },
				"description": "1 to 2 ultra-concise coaching tips (grammar, chunking, or pace) to apply in the next faster round."
			},
			"key_phrases": {
				"type": "array",
				"items": { "type": "string" },
				"description": "2 to 3 short ENGLISH ONLY anchor phrases to reuse in the next round."
			}
		}
	})
}

pub fn parse_sprint_ae_output(raw: &str) -> Result<SprintAePayload, String> {
	let start = raw
		.find('{')
		.ok_or_else(|| "no JSON object in sprint AE output".to_string())?;
	let end = raw
		.rfind('}')
		.ok_or_else(|| "truncated JSON in sprint AE output".to_string())?;
	if end <= start {
		return Err("invalid JSON bounds in sprint AE output".into());
	}
	let mut payload: SprintAePayload = serde_json::from_str(&raw[start..=end])
		.map_err(|e| format!("failed parsing sprint AE JSON: {e}"))?;
	if payload.upgraded_text.trim().is_empty() || contains_cjk(&payload.upgraded_text) {
		return Err("upgraded_text must be non-empty English".into());
	}
	payload.tips_zh = payload
		.tips_zh
		.into_iter()
		.map(|t| t.trim().to_string())
		.filter(|t| !t.is_empty())
		.take(2)
		.collect();
	payload.key_phrases = payload
		.key_phrases
		.into_iter()
		.map(|p| p.trim().to_string())
		.filter(|p| !p.is_empty() && !contains_cjk(p))
		.take(3)
		.collect();
	Ok(payload)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn sample_round(idx: u8, wpm: f32, mlr: f32, fillers: u32, pron: f32, upgraded: &str) -> SprintRoundResult {
		SprintRoundResult {
			round_index: idx,
			target_seconds: SprintPreset::Quick60_45_30.round_seconds()[idx as usize],
			actual_duration_ms: 30_000,
			transcript: "sample transcript".into(),
			wpm,
			articulation_rate_wpm: wpm + 15.0,
			mean_length_of_run: mlr,
			phonation_time_ratio: 0.82,
			pause_count: 1,
			filler_count: fillers,
			repetition_count: 0,
			pronunciation_pct: pron,
			ae_upgraded_text: upgraded.into(),
			ae_tips_zh: vec!["Cut opening hesitation".into()],
			ae_key_phrases: vec!["in the long run".into()],
		}
	}

	#[test]
	fn preset_preserves_4_3_2_compression_ratio() {
		assert_eq!(SprintPreset::Quick60_45_30.round_seconds(), [60, 45, 30]);
		assert_eq!(SprintPreset::Classic120_90_60.round_seconds(), [120, 90, 60]);
	}

	#[test]
	fn progression_tracks_round1_to_round3_fluency_gains_and_island_draft() {
		let rounds = vec![
			sample_round(0, 102.0, 4.2, 5, 76.0, "Round 1 upgrade."),
			sample_round(1, 124.0, 6.8, 2, 81.0, "Round 2 upgrade."),
			sample_round(2, 146.0, 9.5, 1, 86.0, "Polished speaking island monologue."),
		];
		let prog = compute_sprint_progression(&rounds);
		assert_eq!(prog.rounds_completed, 3);
		assert!((prog.wpm_delta - 44.0).abs() < 1e-4);
		assert!((prog.mlr_delta - 5.3).abs() < 1e-4);
		assert_eq!(prog.filler_delta, -4);
		assert!((prog.pronunciation_delta_pct - 10.0).abs() < 1e-4);
		assert_eq!(
			prog.island_draft.as_deref(),
			Some("Polished speaking island monologue.")
		);
	}

	#[test]
	fn sprint_ae_parser_accepts_clean_english_and_rejects_cjk_upgrade() {
		let ok = r#"{"upgraded_text":"I build offline voice tools in Rust.","tips_zh":["去掉開頭的 uh"],"key_phrases":["build offline tools","中文略過","streamline workflow"]}"#;
		let parsed = parse_sprint_ae_output(ok).expect("valid AE JSON");
		assert_eq!(parsed.upgraded_text, "I build offline voice tools in Rust.");
		assert_eq!(parsed.key_phrases, vec!["build offline tools", "streamline workflow"]);

		let bad = r#"{"upgraded_text":"這是中文錯誤輸出","tips_zh":[],"key_phrases":[]}"#;
		assert!(parse_sprint_ae_output(bad).is_err());
	}
}
