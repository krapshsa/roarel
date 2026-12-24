use crate::feedback_parser::contains_cjk;
use crate::models::{FsrsState, ReviewItem, ReviewItemKind};
use std::collections::HashSet;

const MS_PER_DAY: f64 = 86_400_000.0;
const REQUEST_RETENTION: f64 = 0.90;
const AGAIN_RETRY_DELAY_DAYS: f64 = 15.0 / (24.0 * 60.0);

fn initial_stability_days(rating: FsrsRating) -> f64 {
	match rating {
		FsrsRating::Again => 0.40,
		FsrsRating::Hard => 1.18,
		FsrsRating::Good => 3.04,
		FsrsRating::Easy => 15.69,
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsrsRating {
	Again = 1,
	Hard = 2,
	Good = 3,
	Easy = 4,
}

pub fn retrievability(elapsed_days: f64, stability_days: f64) -> f64 {
	if stability_days <= 0.0 || elapsed_days <= 0.0 {
		return 1.0;
	}
	(1.0 + elapsed_days / (9.0 * stability_days)).powf(-1.0)
}

pub fn next_interval_days(stability_days: f64) -> f64 {
	let raw = 9.0 * stability_days * (1.0 / REQUEST_RETENTION - 1.0);
	raw.clamp(0.25, 3650.0)
}

pub fn schedule_review(item: &ReviewItem, rating: FsrsRating, now_ms: i64) -> ReviewItem {
	let mut next = item.clone();
	let elapsed_days = item
		.last_reviewed_at_ms
		.map(|prev| ((now_ms - prev).max(0) as f64) / MS_PER_DAY)
		.unwrap_or(0.0);

	if item.reps == 0 || item.state == FsrsState::New {
		next.stability = initial_stability_days(rating);
		next.difficulty = (5.0 - 0.8 * ((rating as i32 - 3) as f64)).clamp(1.0, 10.0);
		next.reps = 1;
		if rating == FsrsRating::Again {
			next.lapses += 1;
			next.state = FsrsState::Learning;
		} else {
			next.state = FsrsState::Review;
		}
	} else {
		let r = retrievability(elapsed_days, item.stability);
		next.reps += 1;
		next.difficulty = (item.difficulty - 0.5 * ((rating as i32 - 3) as f64)).clamp(1.0, 10.0);

		match rating {
			FsrsRating::Again => {
				next.lapses += 1;
				next.state = FsrsState::Relearning;
				next.stability = (item.stability * 0.35).max(0.25);
			}
			FsrsRating::Hard => {
				next.state = FsrsState::Review;
				let gain = 1.0 + 0.6 * (11.0 - next.difficulty) * (1.0 - r).max(0.15);
				next.stability = (item.stability * gain.max(1.15)).min(3650.0);
			}
			FsrsRating::Good => {
				next.state = FsrsState::Review;
				let gain = 1.0 + 1.2 * (11.0 - next.difficulty) * (1.0 - r).max(0.20);
				next.stability = (item.stability * gain.max(1.5)).min(3650.0);
			}
			FsrsRating::Easy => {
				next.state = FsrsState::Review;
				let gain = 1.0 + 1.8 * (11.0 - next.difficulty) * (1.0 - r).max(0.25);
				next.stability = (item.stability * gain.max(2.2)).min(3650.0);
			}
		}
	}

	let interval_days = match rating {
		FsrsRating::Again => AGAIN_RETRY_DELAY_DAYS,
		_ => next_interval_days(next.stability),
	};
	next.last_reviewed_at_ms = Some(now_ms);
	next.due_at_ms = now_ms + (interval_days * MS_PER_DAY) as i64;
	next
}

fn is_cjk_or_fullwidth(c: char) -> bool {
	matches!(
		c as u32,
		0x3000..=0x303F | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF
	)
}

fn trim_english_segment(seg: &str) -> &str {
	let trimmed = seg.trim_start_matches(|c: char| !c.is_ascii_alphanumeric());
	trimmed.trim_end_matches(|c: char| !(c.is_ascii_alphanumeric() || c == '?' || c == '!'))
}

fn extract_parenthesized_english(text: &str) -> Option<String> {
	let mut rest = text;
	while let Some(open) = rest.find('(') {
		let after_open = &rest[open + 1..];
		let Some(close) = after_open.find(')') else {
			break;
		};
		let inner = after_open[..close].trim();
		if !inner.is_empty()
			&& !contains_cjk(inner)
			&& !inner.chars().any(is_cjk_or_fullwidth)
			&& inner.chars().any(|c| c.is_ascii_alphabetic())
		{
			return Some(inner.to_string());
		}
		rest = &after_open[close + 1..];
	}
	None
}

fn extract_english_speakable(raw: &str) -> Option<String> {
	let trimmed = raw.trim();
	if trimmed.is_empty() || !trimmed.chars().any(|c| c.is_ascii_alphabetic()) {
		return None;
	}
	if !contains_cjk(trimmed) && !trimmed.chars().any(is_cjk_or_fullwidth) {
		return Some(trimmed.to_string());
	}
	if let Some(paren) = extract_parenthesized_english(trimmed) {
		return Some(paren);
	}
	trimmed
		.split(is_cjk_or_fullwidth)
		.map(trim_english_segment)
		.filter(|seg| seg.chars().filter(|c| c.is_ascii_alphabetic()).count() >= 2)
		.max_by_key(|seg| {
			(
				seg.chars().filter(|c| c.is_ascii_alphabetic()).count(),
				seg.len(),
			)
		})
		.map(str::to_string)
}

pub fn review_item_speakable_text(item: &ReviewItem) -> Option<String> {
	match item.kind {
		ReviewItemKind::Grammar => item
			.examples
			.iter()
			.rev()
			.find_map(|ex| extract_english_speakable(ex))
			.or_else(|| {
				let payload = item
					.key
					.strip_prefix("grammar:")
					.or_else(|| item.key.strip_prefix("sentence:"))
					.unwrap_or(&item.key);
				extract_english_speakable(payload)
			}),
		ReviewItemKind::Phoneme | ReviewItemKind::Collocation | ReviewItemKind::Hesitation => {
			let mut first_valid: Option<String> = None;
			for ex in &item.examples {
				if let Some(candidate) = extract_english_speakable(ex) {
					if candidate.split_whitespace().count() >= 2 {
						return Some(candidate);
					}
					if first_valid.is_none() {
						first_valid = Some(candidate);
					}
				}
			}
			first_valid.or_else(|| {
				let payload = item
					.key
					.strip_prefix("sentence:")
					.or_else(|| item.key.strip_prefix("expr:"))
					.or_else(|| item.key.strip_prefix("word:"))
					.or_else(|| item.key.strip_prefix("collocation:"))
					.or_else(|| item.key.strip_prefix("hesitation:"))
					.unwrap_or(&item.key);
				extract_english_speakable(payload)
			})
		}
	}
}

pub fn review_item_display_word(item: &ReviewItem) -> Option<String> {
	if item.kind != ReviewItemKind::Phoneme {
		return None;
	}
	let payload = item.key.strip_prefix("word:").unwrap_or(&item.key).trim();
	extract_english_speakable(payload)
		.map(|s| {
			s.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '\'' && c != '-')
				.to_string()
		})
		.filter(|s| !s.is_empty())
}

pub fn review_item_focus_words(item: &ReviewItem) -> Vec<String> {
	let mut seen = HashSet::new();
	let mut out = Vec::new();
	for raw in &item.focus_words {
		let trimmed = raw.trim();
		if trimmed.is_empty()
			|| contains_cjk(trimmed)
			|| trimmed.chars().any(is_cjk_or_fullwidth)
			|| !trimmed.chars().any(|c| c.is_ascii_alphabetic())
		{
			continue;
		}
		if seen.insert(trimmed.to_ascii_lowercase()) {
			out.push(trimmed.to_string());
		}
	}
	if out.is_empty()
		&& item.kind == ReviewItemKind::Phoneme
		&& let Some(word) = review_item_display_word(item)
	{
		out.push(word);
	}
	out
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::models::ReviewItemId;

	fn sample_item(key: &str, due_at_ms: i64) -> ReviewItem {
		ReviewItem {
			id: ReviewItemId::new_v7(),
			session_id: None,
			kind: ReviewItemKind::Phoneme,
			key: key.to_string(),
			prompt_hint: format!("Practice {}", key),
			examples: vec!["think".into()],
			focus_words: Vec::new(),
			stability: 0.0,
			difficulty: 5.0,
			reps: 0,
			lapses: 0,
			state: FsrsState::New,
			due_at_ms,
			last_reviewed_at_ms: None,
		}
	}

	#[test]
	fn good_reviews_expand_interval_and_again_resets_to_relearning() {
		let t0 = 1_700_000_000_000i64;
		let item = sample_item("/theta/", t0);

		let after_good = schedule_review(&item, FsrsRating::Good, t0);
		assert_eq!(after_good.state, FsrsState::Review);
		assert_eq!(after_good.reps, 1);
		assert!(after_good.due_at_ms > t0 + (MS_PER_DAY as i64 * 2));

		let t1 = after_good.due_at_ms;
		let after_second_good = schedule_review(&after_good, FsrsRating::Good, t1);
		assert!(after_second_good.stability > after_good.stability);
		assert!(after_second_good.due_at_ms - t1 > after_good.due_at_ms - t0);

		let after_lapse = schedule_review(&after_second_good, FsrsRating::Again, t1 + 1000);
		assert_eq!(after_lapse.state, FsrsState::Relearning);
		assert_eq!(after_lapse.lapses, 1);
		assert!(after_lapse.stability < after_second_good.stability);
	}

	fn make_review(kind: ReviewItemKind, key: &str, examples: &[&str]) -> ReviewItem {
		ReviewItem {
			id: ReviewItemId::new_v7(),
			session_id: None,
			kind,
			key: key.to_string(),
			prompt_hint: String::new(),
			examples: examples.iter().map(|s| s.to_string()).collect(),
			focus_words: Vec::new(),
			stability: 1.0,
			difficulty: 5.0,
			reps: 1,
			lapses: 0,
			state: FsrsState::Review,
			due_at_ms: 0,
			last_reviewed_at_ms: None,
		}
	}

	#[test]
	fn phoneme_review_prefers_english_sentence_and_falls_back_to_word_key() {
		let sentence_item = make_review(
			ReviewItemKind::Phoneme,
			"word:tech",
			&["tech", "I work in a tech startup downtown."],
		);
		assert_eq!(
			review_item_speakable_text(&sentence_item).as_deref(),
			Some("I work in a tech startup downtown.")
		);
		assert_eq!(
			review_item_display_word(&sentence_item).as_deref(),
			Some("tech")
		);

		let legacy_zh = make_review(
			ReviewItemKind::Phoneme,
			"word:tech",
			&["測試中（中文例句）"],
		);
		assert_eq!(
			review_item_speakable_text(&legacy_zh).as_deref(),
			Some("tech")
		);
		assert_eq!(review_item_display_word(&legacy_zh).as_deref(), Some("tech"));

		let ipa_key_item = make_review(ReviewItemKind::Phoneme, "/θ/", &["think"]);
		assert_eq!(
			review_item_speakable_text(&ipa_key_item).as_deref(),
			Some("think")
		);
		assert_eq!(review_item_display_word(&ipa_key_item), None);
	}

	#[test]
	fn focus_words_deduplicates_filters_and_falls_back_for_phoneme() {
		let mut item = make_review(
			ReviewItemKind::Collocation,
			"expr:wind down",
			&["I usually wind down with tea after work."],
		);
		item.focus_words = vec![
			"  wind down ".into(),
			"WIND DOWN".into(),
			"放鬆".into(),
			"123".into(),
			"".into(),
			"after work".into(),
		];
		assert_eq!(
			review_item_focus_words(&item),
			vec!["wind down".to_string(), "after work".to_string()]
		);

		let empty_collocation = make_review(ReviewItemKind::Collocation, "expr:wind down", &[]);
		assert!(review_item_focus_words(&empty_collocation).is_empty());

		let legacy_phoneme = make_review(ReviewItemKind::Phoneme, "word:maintainability", &[]);
		assert_eq!(
			review_item_focus_words(&legacy_phoneme),
			vec!["maintainability".to_string()]
		);
	}

	#[test]
	fn grammar_review_prefers_corrected_example_and_falls_back_to_key() {
		let item = make_review(
			ReviewItemKind::Grammar,
			"grammar:past-tense",
			&["I go yesterday.", "I went there yesterday."],
		);
		assert_eq!(
			review_item_speakable_text(&item).as_deref(),
			Some("I went there yesterday.")
		);
		assert_eq!(review_item_display_word(&item), None);

		let legacy = make_review(
			ReviewItemKind::Grammar,
			"grammar:I have been working here",
			&["中文舊資料", "測試說明"],
		);
		assert_eq!(
			review_item_speakable_text(&legacy).as_deref(),
			Some("I have been working here")
		);
	}

	#[test]
	fn collocation_and_hesitation_extract_english_from_mixed_cjk_or_fallback_to_key() {
		let paren = make_review(
			ReviewItemKind::Collocation,
			"collocation:under test",
			&["測試中 (under test)"],
		);
		assert_eq!(
			review_item_speakable_text(&paren).as_deref(),
			Some("under test")
		);

		let mixed_gloss = make_review(
			ReviewItemKind::Collocation,
			"collocation:you mean",
			&["You mean...?（常用於確認對方意思）"],
		);
		assert_eq!(
			review_item_speakable_text(&mixed_gloss).as_deref(),
			Some("You mean...?")
		);

		let legacy_zh = make_review(
			ReviewItemKind::Hesitation,
			"hesitation:let me think about it",
			&["只有中文提示，沒有英文"],
		);
		assert_eq!(
			review_item_speakable_text(&legacy_zh).as_deref(),
			Some("let me think about it")
		);

		let unrecoverable = make_review(
			ReviewItemKind::Collocation,
			"collocation:純中文",
			&["", "   ", "完全沒有英文"],
		);
		assert_eq!(review_item_speakable_text(&unrecoverable), None);
	}
}
