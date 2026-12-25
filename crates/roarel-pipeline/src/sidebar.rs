use chrono::{DateTime, Local, NaiveDate};
use roarel_domain::config::UiLocale;
use roarel_domain::interview_rubric::parse_custom_scenario_tag;
use roarel_domain::learning::{ScenarioId, scenario_spec};
use roarel_domain::leetcode::parse_leetcode_scenario_tag;
use roarel_domain::models::{SessionId, SessionSummary};
use roarel_domain::scenarios::parse_sub_scenario_tag;
use roarel_domain::system_design::parse_system_design_scenario_tag;

const MAX_TITLE_CHARS: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeBucket {
	Today,
	Yesterday,
	Last7Days,
	Earlier,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRowView {
	pub session_id: SessionId,
	pub title: String,
	pub scenario_label: String,
	pub user_turn_count: usize,
}

pub fn infer_scenario_id(desc: &str) -> ScenarioId {
	if parse_leetcode_scenario_tag(desc).is_some() {
		return ScenarioId::LeetCode;
	}
	if parse_system_design_scenario_tag(desc).is_some() {
		return ScenarioId::SystemDesign;
	}
	if parse_custom_scenario_tag(desc).is_some() {
		return ScenarioId::Custom;
	}
	if let Some(sub) = parse_sub_scenario_tag(desc) {
		return sub.category;
	}
	let lower = desc.to_ascii_lowercase();
	for id in ScenarioId::ALL {
		if desc.eq_ignore_ascii_case(id.english_prompt_desc()) || lower.contains(id.slug()) {
			return id;
		}
	}
	ScenarioId::SmallTalk
}

pub fn parse_warmup_topic_title(scenario: &str) -> Option<&str> {
	let rest = scenario.strip_prefix("Warmup topic '")?;
	let end = rest.find("':")?;
	Some(rest[..end].trim())
}

pub fn time_bucket_for_date(created_date: NaiveDate, today: NaiveDate) -> TimeBucket {
	let days = today.signed_duration_since(created_date).num_days();
	if days <= 0 {
		TimeBucket::Today
	} else if days == 1 {
		TimeBucket::Yesterday
	} else if days <= 7 {
		TimeBucket::Last7Days
	} else {
		TimeBucket::Earlier
	}
}

fn collapse_and_truncate(text: &str, max_chars: usize) -> String {
	let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
	if collapsed.chars().count() <= max_chars {
		return collapsed;
	}
	let prefix: String = collapsed.chars().take(max_chars).collect();
	format!("{}...", prefix.trim_end())
}

pub fn format_session_row(
	summary: &SessionSummary,
	locale: UiLocale,
	empty_title: &str,
	warmup_label: &str,
) -> SessionRowView {
	if let Some(topic) = parse_warmup_topic_title(&summary.scenario) {
		let truncated = collapse_and_truncate(topic, MAX_TITLE_CHARS);
		let title = if truncated.is_empty() {
			empty_title.to_string()
		} else {
			truncated
		};
		return SessionRowView {
			session_id: summary.session_id,
			title,
			scenario_label: warmup_label.to_string(),
			user_turn_count: summary.user_turn_count,
		};
	}

	let scenario_label = if let Some((problem, _)) = parse_leetcode_scenario_tag(&summary.scenario) {
		format!("LeetCode · {}", problem.display_label())
	} else if let Some((problem, _)) = parse_system_design_scenario_tag(&summary.scenario) {
		format!(
			"{} · {}",
			scenario_spec(ScenarioId::SystemDesign).title.get(locale),
			problem.display_label()
		)
	} else if let Some(title) = parse_custom_scenario_tag(&summary.scenario) {
		format!(
			"{} · {}",
			scenario_spec(ScenarioId::Custom).title.get(locale),
			title
		)
	} else if let Some(sub) = parse_sub_scenario_tag(&summary.scenario) {
		format!(
			"{} · {}",
			scenario_spec(sub.category).title.get(locale),
			sub.title.get(locale)
		)
	} else {
		scenario_spec(infer_scenario_id(&summary.scenario))
			.title
			.get(locale)
			.to_string()
	};
	let preview = collapse_and_truncate(&summary.first_turn_preview, MAX_TITLE_CHARS);
	let title = if preview.is_empty() {
		empty_title.to_string()
	} else {
		preview
	};

	SessionRowView {
		session_id: summary.session_id,
		title,
		scenario_label,
		user_turn_count: summary.user_turn_count,
	}
}

pub fn group_sessions(
	sessions: &[SessionSummary],
	today: NaiveDate,
) -> Vec<(TimeBucket, Vec<&SessionSummary>)> {
	let mut today_items = Vec::new();
	let mut yesterday_items = Vec::new();
	let mut last_7_days_items = Vec::new();
	let mut earlier_items = Vec::new();

	for summary in sessions {
		let bucket = DateTime::from_timestamp_millis(summary.created_at_ms)
			.map(|dt| time_bucket_for_date(dt.with_timezone(&Local).date_naive(), today))
			.unwrap_or(TimeBucket::Earlier);
		match bucket {
			TimeBucket::Today => today_items.push(summary),
			TimeBucket::Yesterday => yesterday_items.push(summary),
			TimeBucket::Last7Days => last_7_days_items.push(summary),
			TimeBucket::Earlier => earlier_items.push(summary),
		}
	}

	[
		(TimeBucket::Today, today_items),
		(TimeBucket::Yesterday, yesterday_items),
		(TimeBucket::Last7Days, last_7_days_items),
		(TimeBucket::Earlier, earlier_items),
	]
	.into_iter()
	.filter(|(_, items)| !items.is_empty())
	.collect()
}

#[cfg(test)]
mod tests {
	use super::*;
	use chrono::{Duration, TimeZone};

	fn make_summary(created_at_ms: i64, scenario: &str, first_turn_preview: &str, user_turn_count: usize) -> SessionSummary {
		SessionSummary {
			session_id: SessionId::new_v7(),
			created_at_ms,
			scenario: scenario.to_string(),
			turn_count: user_turn_count * 2,
			last_preview: first_turn_preview.to_string(),
			user_turn_count,
			first_turn_preview: first_turn_preview.to_string(),
		}
	}

	fn local_noon_ms(date: NaiveDate) -> i64 {
		let naive = date.and_hms_opt(12, 0, 0).unwrap();
		Local
			.from_local_datetime(&naive)
			.earliest()
			.unwrap()
			.timestamp_millis()
	}

	#[test]
	fn time_buckets_classify_date_boundaries() {
		let today = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
		assert_eq!(time_bucket_for_date(today, today), TimeBucket::Today);
		assert_eq!(
			time_bucket_for_date(today + Duration::days(1), today),
			TimeBucket::Today
		);
		assert_eq!(
			time_bucket_for_date(today - Duration::days(1), today),
			TimeBucket::Yesterday
		);
		assert_eq!(
			time_bucket_for_date(today - Duration::days(2), today),
			TimeBucket::Last7Days
		);
		assert_eq!(
			time_bucket_for_date(today - Duration::days(7), today),
			TimeBucket::Last7Days
		);
		assert_eq!(
			time_bucket_for_date(today - Duration::days(8), today),
			TimeBucket::Earlier
		);
		assert_eq!(
			time_bucket_for_date(today - Duration::days(60), today),
			TimeBucket::Earlier
		);
	}

	#[test]
	fn infer_scenario_matches_prompt_slug_and_fallback() {
		assert_eq!(
			infer_scenario_id(ScenarioId::Interview.english_prompt_desc()),
			ScenarioId::Interview
		);
		assert_eq!(infer_scenario_id("Quick STANDUP check"), ScenarioId::Standup);
		assert_eq!(infer_scenario_id("debate practice"), ScenarioId::Debate);
		assert_eq!(infer_scenario_id("leetcode"), ScenarioId::LeetCode);
		assert_eq!(
			infer_scenario_id("[leetcode:146|standard] LeetCode #146 LRU Cache"),
			ScenarioId::LeetCode
		);
		assert_eq!(
			infer_scenario_id("[leetcode:custom|bar_raiser] LeetCode #560 Subarray Sum Equals K"),
			ScenarioId::LeetCode
		);
		assert_eq!(
			infer_scenario_id("[sysdesign:url_shortener|senior] System Design: URL Shortener (TinyURL)"),
			ScenarioId::SystemDesign
		);
		assert_eq!(
			infer_scenario_id("[sysdesign:custom|staff] System Design: Distributed Inference Gateway"),
			ScenarioId::SystemDesign
		);
		assert_eq!(
			infer_scenario_id("[custom] Airport Rebooking"),
			ScenarioId::Custom
		);
		assert_eq!(
			infer_scenario_id("[small_talk:lunch_food_spot] Lunch & Food Spots"),
			ScenarioId::SmallTalk
		);
		assert_eq!(
			infer_scenario_id("[interview:prod_outage] Production Outage"),
			ScenarioId::Interview
		);
		assert_eq!(infer_scenario_id("unrecognized mystery topic"), ScenarioId::SmallTalk);
	}

	#[test]
	fn format_session_row_formats_leetcode_system_design_custom_and_sub_scenario_badges() {
		let curated_lc = make_summary(
			1_000,
			"[leetcode:146|standard] LeetCode #146 LRU Cache",
			"I would combine a hash map with a doubly linked list.",
			2,
		);
		let curated_row = format_session_row(&curated_lc, UiLocale::ZhTw, "新對話", "熱身素材");
		assert_eq!(curated_row.scenario_label, "LeetCode · #146 LRU Cache");

		let custom_lc = make_summary(
			1_000,
			"[leetcode:custom|bar_raiser] LeetCode #560 Subarray Sum Equals K",
			"We can track prefix sum frequencies in a hash map.",
			1,
		);
		let custom_row = format_session_row(&custom_lc, UiLocale::En, "New chat", "Warmup");
		assert_eq!(
			custom_row.scenario_label,
			"LeetCode · #560 Subarray Sum Equals K"
		);

		let curated_sd = make_summary(
			1_000,
			"[sysdesign:url_shortener|senior] System Design: URL Shortener (TinyURL)",
			"Let's estimate read QPS and 5-year storage first.",
			2,
		);
		let sd_en = format_session_row(&curated_sd, UiLocale::En, "New chat", "Warmup");
		assert_eq!(
			sd_en.scenario_label,
			format!(
				"{} · URL Shortener (TinyURL)",
				scenario_spec(ScenarioId::SystemDesign).title.get(UiLocale::En)
			)
		);
		let sd_tw = format_session_row(&curated_sd, UiLocale::ZhTw, "新對話", "熱身素材");
		assert_eq!(
			sd_tw.scenario_label,
			format!(
				"{} · URL Shortener (TinyURL)",
				scenario_spec(ScenarioId::SystemDesign).title.get(UiLocale::ZhTw)
			)
		);

		let custom_scene = make_summary(
			1_000,
			"[custom] Overseas Client Pricing Negotiation",
			"Let me walk you through the phase-one milestones.",
			3,
		);
		let custom_en = format_session_row(&custom_scene, UiLocale::En, "New chat", "Warmup");
		assert_eq!(
			custom_en.scenario_label,
			format!(
				"{} · Overseas Client Pricing Negotiation",
				scenario_spec(ScenarioId::Custom).title.get(UiLocale::En)
			)
		);
		let custom_tw = format_session_row(&custom_scene, UiLocale::ZhTw, "新對話", "熱身素材");
		assert_eq!(
			custom_tw.scenario_label,
			format!(
				"{} · Overseas Client Pricing Negotiation",
				scenario_spec(ScenarioId::Custom).title.get(UiLocale::ZhTw)
			)
		);

		let sub_scene = make_summary(
			1_000,
			"[small_talk:lunch_food_spot] Lunch & Food Spots",
			"That noodle place down the street really hits the spot.",
			3,
		);
		let sub_tw = format_session_row(&sub_scene, UiLocale::ZhTw, "新對話", "熱身素材");
		assert_eq!(sub_tw.scenario_label, "日常寒暄 · 午餐與美食踩點");

		let sub_en = format_session_row(&sub_scene, UiLocale::En, "New chat", "Warmup");
		assert_eq!(
			sub_en.scenario_label,
			"Workplace Small Talk · Lunch & Food Spots"
		);
	}

	#[test]
	fn parses_warmup_topic_titles_including_apostrophes() {
		assert_eq!(
			parse_warmup_topic_title(
				"Warmup topic 'AI Agents in 2026': Discuss workflows. Encourage using collocations: wind down"
			),
			Some("AI Agents in 2026")
		);
		assert_eq!(
			parse_warmup_topic_title("Warmup topic 'What's next for Rust': Talk about tooling."),
			Some("What's next for Rust")
		);
		assert_eq!(
			parse_warmup_topic_title("Warmup topic '   ': Empty title."),
			Some("")
		);
		assert_eq!(
			parse_warmup_topic_title("Daily conversation and workplace small talk"),
			None
		);
	}

	#[test]
	fn format_session_row_handles_regular_warmup_truncation_and_fallbacks() {
		let regular = make_summary(
			1_000,
			ScenarioId::Interview.english_prompt_desc(),
			"  I   led a   migration\nfor our core billing pipeline last quarter.  ",
			3,
		);
		let row_en = format_session_row(&regular, UiLocale::En, "New chat", "Warmup");
		assert_eq!(
			row_en.scenario_label,
			scenario_spec(ScenarioId::Interview).title.get(UiLocale::En)
		);
		assert_eq!(row_en.user_turn_count, 3);
		assert_eq!(row_en.title, "I led a migration for our core billing p...");

		let row_tw = format_session_row(&regular, UiLocale::ZhTw, "新對話", "熱身素材");
		assert_eq!(
			row_tw.scenario_label,
			scenario_spec(ScenarioId::Interview).title.get(UiLocale::ZhTw)
		);

		let empty = make_summary(1_000, ScenarioId::Standup.english_prompt_desc(), "   \n ", 0);
		let empty_row = format_session_row(&empty, UiLocale::En, "New chat", "Warmup");
		assert_eq!(empty_row.title, "New chat");
		assert_eq!(empty_row.user_turn_count, 0);

		let warmup = make_summary(
			1_000,
			"Warmup topic 'Designing   Resilient Distributed Systems Under Load': Prompt.",
			"User preview ignored for warmup title",
			2,
		);
		let warmup_row = format_session_row(&warmup, UiLocale::ZhTw, "新對話", "熱身素材");
		assert_eq!(warmup_row.scenario_label, "熱身素材");
		assert_eq!(
			warmup_row.title,
			"Designing Resilient Distributed Systems..."
		);

		let empty_warmup = make_summary(1_000, "Warmup topic '  ': Prompt.", "ignored", 0);
		let empty_warmup_row =
			format_session_row(&empty_warmup, UiLocale::En, "New chat", "Warmup");
		assert_eq!(empty_warmup_row.title, "New chat");
		assert_eq!(empty_warmup_row.scenario_label, "Warmup");
	}

	#[test]
	fn group_sessions_preserves_order_and_omits_empty_buckets() {
		let today = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
		let s_today_1 = make_summary(local_noon_ms(today), "small_talk", "first", 1);
		let s_today_2 = make_summary(local_noon_ms(today) - 60_000, "small_talk", "second", 2);
		let s_week = make_summary(
			local_noon_ms(today - Duration::days(4)),
			"interview",
			"four days ago",
			1,
		);
		let s_earlier = make_summary(
			local_noon_ms(today - Duration::days(20)),
			"debate",
			"old chat",
			5,
		);

		let list = vec![
			s_today_1.clone(),
			s_today_2.clone(),
			s_week.clone(),
			s_earlier.clone(),
		];
		let grouped = group_sessions(&list, today);

		assert_eq!(grouped.len(), 3);
		assert_eq!(grouped[0].0, TimeBucket::Today);
		assert_eq!(grouped[0].1.len(), 2);
		assert_eq!(grouped[0].1[0].session_id, s_today_1.session_id);
		assert_eq!(grouped[0].1[1].session_id, s_today_2.session_id);

		assert_eq!(grouped[1].0, TimeBucket::Last7Days);
		assert_eq!(grouped[1].1.len(), 1);
		assert_eq!(grouped[1].1[0].session_id, s_week.session_id);

		assert_eq!(grouped[2].0, TimeBucket::Earlier);
		assert_eq!(grouped[2].1.len(), 1);
		assert_eq!(grouped[2].1[0].session_id, s_earlier.session_id);

		assert!(group_sessions(&[], today).is_empty());
	}
}
