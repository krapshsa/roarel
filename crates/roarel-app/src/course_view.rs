use crate::theme;
use gpui::{AnyElement, PathBuilder, canvas, point, prelude::*, px};
use roarel_domain::config::TargetAccent;
use roarel_domain::course::{
	CourseDrillItem, CourseDrillProgress, CourseUnit, course_units_for_accent, find_course_drill,
	find_course_unit, next_drill_in_track,
};
use roarel_domain::models::Millis;
use roarel_pipeline::pipeline::CourseDrillOutcome;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CourseRecordingState {
	Idle,
	Listening,
	Scoring,
}

#[derive(Debug, Clone)]
pub struct CoursePageState {
	pub accent: TargetAccent,
	pub selected_unit_id: &'static str,
	pub selected_drill_id: &'static str,
	pub progress: HashMap<String, CourseDrillProgress>,
	pub recording_state: CourseRecordingState,
	pub last_outcome: Option<CourseDrillOutcome>,
	pub show_licenses: bool,
	pub confirm_reset: bool,
}

fn progress_map_from_rows(
	rows: Vec<CourseDrillProgress>,
) -> HashMap<String, CourseDrillProgress> {
	rows.into_iter()
		.map(|row| (row.drill_id.clone(), row))
		.collect()
}

fn first_unpassed_drill_id(
	unit: &'static CourseUnit,
	progress: &HashMap<String, CourseDrillProgress>,
) -> &'static str {
	unit.drills
		.iter()
		.find(|drill| !progress.get(drill.id).is_some_and(|p| p.passed))
		.unwrap_or(&unit.drills[0])
		.id
}

fn pick_default_position(
	accent: TargetAccent,
	progress: &HashMap<String, CourseDrillProgress>,
) -> (&'static str, &'static str) {
	let units = course_units_for_accent(accent);
	for unit in units {
		if let Some(drill) = unit
			.drills
			.iter()
			.find(|drill| !progress.get(drill.id).is_some_and(|p| p.passed))
		{
			return (unit.id, drill.id);
		}
	}
	let first_unit = &units[0];
	(first_unit.id, first_unit.drills[0].id)
}

impl CoursePageState {
	pub fn new(initial_accent: TargetAccent, progress_rows: Vec<CourseDrillProgress>) -> Self {
		let progress = progress_map_from_rows(progress_rows);
		let (selected_unit_id, selected_drill_id) = pick_default_position(initial_accent, &progress);
		Self {
			accent: initial_accent,
			selected_unit_id,
			selected_drill_id,
			progress,
			recording_state: CourseRecordingState::Idle,
			last_outcome: None,
			show_licenses: false,
			confirm_reset: false,
		}
	}

	pub fn sync_progress(&mut self, rows: Vec<CourseDrillProgress>) {
		self.progress = progress_map_from_rows(rows);
	}

	pub fn select_accent(&mut self, accent: TargetAccent) {
		if self.accent == accent {
			return;
		}
		self.accent = accent;
		let (unit_id, drill_id) = pick_default_position(accent, &self.progress);
		self.selected_unit_id = unit_id;
		self.selected_drill_id = drill_id;
		self.confirm_reset = false;
		self.last_outcome = None;
	}

	pub fn select_unit(&mut self, unit_id: &'static str) {
		let Some(unit) = find_course_unit(unit_id).filter(|u| u.accent == self.accent) else {
			return;
		};
		self.selected_unit_id = unit.id;
		self.selected_drill_id = first_unpassed_drill_id(unit, &self.progress);
		self.confirm_reset = false;
	}

	pub fn select_drill(&mut self, drill_id: &'static str) {
		let Some((unit, drill)) =
			find_course_drill(drill_id).filter(|(u, _)| u.accent == self.accent)
		else {
			return;
		};
		self.selected_unit_id = unit.id;
		self.selected_drill_id = drill.id;
		self.confirm_reset = false;
	}

	pub fn apply_outcome(&mut self, outcome: CourseDrillOutcome) {
		self.recording_state = CourseRecordingState::Idle;
		self.progress
			.insert(outcome.progress.drill_id.clone(), outcome.progress.clone());
		self.last_outcome = Some(outcome);
	}

	pub fn advance_to_next_drill(&mut self) -> bool {
		let Some((next_unit, next_drill)) =
			next_drill_in_track(self.accent, self.selected_drill_id)
		else {
			return false;
		};
		self.selected_unit_id = next_unit.id;
		self.selected_drill_id = next_drill.id;
		self.last_outcome = None;
		self.confirm_reset = false;
		true
	}

	pub fn current_unit(&self) -> &'static CourseUnit {
		let units = course_units_for_accent(self.accent);
		units
			.iter()
			.find(|unit| unit.id == self.selected_unit_id)
			.unwrap_or(&units[0])
	}

	pub fn current_drill(&self) -> &'static CourseDrillItem {
		let unit = self.current_unit();
		unit.drills
			.iter()
			.find(|drill| drill.id == self.selected_drill_id)
			.unwrap_or(&unit.drills[0])
	}

	pub fn active_outcome_for_current_drill(&self) -> Option<&CourseDrillOutcome> {
		self.last_outcome
			.as_ref()
			.filter(|outcome| outcome.drill_id == self.selected_drill_id && outcome.accent == self.accent)
	}
}

pub fn render_course_pitch_canvas(pitch_semitones: Vec<(Millis, Option<f32>)>) -> AnyElement {
	canvas(
		|_bounds, _window, _cx| {},
		move |bounds, _prepaint, window, _cx| {
			let w = f32::from(bounds.size.width).max(1.0);
			let h = f32::from(bounds.size.height).max(1.0);
			let x0 = f32::from(bounds.origin.x);
			let y0 = f32::from(bounds.origin.y);

			let mut baseline = PathBuilder::stroke(px(1.0));
			baseline.move_to(point(px(x0), px(y0 + h * 0.5)));
			baseline.line_to(point(px(x0 + w), px(y0 + h * 0.5)));
			if let Ok(path) = baseline.build() {
				window.paint_path(path, theme::border_subtle());
			}

			if pitch_semitones.len() < 2 {
				return;
			}

			let min_t = pitch_semitones.first().map(|(t, _)| t.0).unwrap_or(0);
			let max_t = pitch_semitones.last().map(|(t, _)| t.0).unwrap_or(min_t);
			let span_t = max_t.saturating_sub(min_t);
			let total_pts = (pitch_semitones.len() - 1).max(1) as f32;
			let pad_x = 6.0_f32;
			let pad_y = 6.0_f32;
			let inner_w = (w - pad_x * 2.0).max(1.0);
			let inner_h = (h - pad_y * 2.0).max(1.0);

			let map_x = |idx: usize, t: Millis| -> f32 {
				let frac = if span_t > 0 {
					(t.0.saturating_sub(min_t) as f32 / span_t as f32).clamp(0.0, 1.0)
				} else {
					(idx as f32 / total_pts).clamp(0.0, 1.0)
				};
				x0 + pad_x + frac * inner_w
			};
			let map_y = |st: f32| -> f32 {
				let norm = ((st.clamp(-8.0, 8.0) + 8.0) / 16.0).clamp(0.0, 1.0);
				y0 + h - (pad_y + norm * inner_h)
			};

			let mut segment: Vec<(f32, f32)> = Vec::new();
			let paint_segment = |pts: &[(f32, f32)], window: &mut gpui::Window| {
				if pts.len() < 2 {
					return;
				}
				let mut path = PathBuilder::stroke(px(2.2));
				path.move_to(point(px(pts[0].0), px(pts[0].1)));
				for &(px_x, px_y) in &pts[1..] {
					path.line_to(point(px(px_x), px(px_y)));
				}
				if let Ok(built) = path.build() {
					window.paint_path(built, theme::pitch_learner());
				}
			};

			for (idx, &(t, st_opt)) in pitch_semitones.iter().enumerate() {
				if let Some(st) = st_opt {
					segment.push((map_x(idx, t), map_y(st)));
				} else {
					paint_segment(&segment, window);
					segment.clear();
				}
			}
			paint_segment(&segment, window);
		},
	)
	.w_full()
	.h(px(64.0))
	.bg(theme::bg_panel())
	.rounded_lg()
	.border_1()
	.border_color(theme::border_subtle())
	.into_any_element()
}

#[cfg(test)]
mod tests {
	use super::*;
	use roarel_domain::models::EndingContour;

	fn make_progress(
		drill_id: &str,
		accent: TargetAccent,
		unit_id: &str,
		score: f32,
		passed: bool,
	) -> CourseDrillProgress {
		CourseDrillProgress {
			drill_id: drill_id.to_string(),
			accent,
			unit_id: unit_id.to_string(),
			best_score: score,
			attempts: 1,
			passed,
			last_practiced_at_ms: 1_700_000_000_000,
		}
	}

	fn make_outcome(
		drill_id: &str,
		unit_id: &str,
		accent: TargetAccent,
		score: f32,
		passed: bool,
	) -> CourseDrillOutcome {
		CourseDrillOutcome {
			drill_id: drill_id.to_string(),
			unit_id: unit_id.to_string(),
			accent,
			target_text: "Sample prompt".to_string(),
			observed_text: "Sample prompt".to_string(),
			overall_score: score,
			pronunciation_score: score,
			contour_matched: Some(true),
			ending_contour: Some(EndingContour::Falling),
			passed,
			words: Vec::new(),
			prosody: None,
			progress: make_progress(drill_id, accent, unit_id, score, passed),
		}
	}

	#[test]
	fn new_picks_first_unpassed_unit_and_drill_and_falls_back_to_unit_zero() {
		let empty = CoursePageState::new(TargetAccent::GeneralAmerican, Vec::new());
		assert_eq!(empty.accent, TargetAccent::GeneralAmerican);
		assert_eq!(empty.current_unit().unit_number, 0);
		assert_eq!(empty.selected_drill_id, "us_u0_d1");
		assert_eq!(empty.recording_state, CourseRecordingState::Idle);

		let us_u0 = &course_units_for_accent(TargetAccent::GeneralAmerican)[0];
		let partial_rows: Vec<CourseDrillProgress> = us_u0
			.drills
			.iter()
			.map(|d| make_progress(d.id, TargetAccent::GeneralAmerican, us_u0.id, 0.88, true))
			.collect();
		let resumed = CoursePageState::new(TargetAccent::GeneralAmerican, partial_rows);
		assert_eq!(resumed.current_unit().unit_number, 1);
		assert_eq!(resumed.selected_drill_id, "us_u1_d1");

		let all_passed: Vec<CourseDrillProgress> =
			course_units_for_accent(TargetAccent::GeneralAmerican)
				.iter()
				.flat_map(|u| {
					u.drills.iter().map(move |d| {
						make_progress(d.id, TargetAccent::GeneralAmerican, u.id, 0.95, true)
					})
				})
				.collect();
		let finished = CoursePageState::new(TargetAccent::GeneralAmerican, all_passed);
		assert_eq!(finished.current_unit().unit_number, 0);
		assert_eq!(finished.selected_drill_id, "us_u0_d1");
	}

	#[test]
	fn select_accent_switches_track_picks_unpassed_drill_and_clears_transient_state() {
		let uk_u0 = &course_units_for_accent(TargetAccent::BritishRp)[0];
		let rows = vec![make_progress(
			uk_u0.drills[0].id,
			TargetAccent::BritishRp,
			uk_u0.id,
			0.85,
			true,
		)];
		let mut state = CoursePageState::new(TargetAccent::GeneralAmerican, rows);
		state.confirm_reset = true;
		state.apply_outcome(make_outcome(
			"us_u0_d1",
			"us_u0_diagnostic",
			TargetAccent::GeneralAmerican,
			0.80,
			true,
		));
		assert!(state.active_outcome_for_current_drill().is_some());

		state.select_accent(TargetAccent::GeneralAmerican);
		assert!(state.active_outcome_for_current_drill().is_some());

		state.select_accent(TargetAccent::BritishRp);
		assert_eq!(state.accent, TargetAccent::BritishRp);
		assert_eq!(state.selected_unit_id, uk_u0.id);
		assert_eq!(state.selected_drill_id, uk_u0.drills[1].id);
		assert!(!state.confirm_reset);
		assert!(state.last_outcome.is_none());
	}

	#[test]
	fn select_unit_and_drill_respect_active_accent_and_pick_first_unpassed() {
		let us_units = course_units_for_accent(TargetAccent::GeneralAmerican);
		let u2 = &us_units[2];
		let rows = vec![
			make_progress(u2.drills[0].id, TargetAccent::GeneralAmerican, u2.id, 0.80, true),
			make_progress(u2.drills[1].id, TargetAccent::GeneralAmerican, u2.id, 0.65, false),
		];
		let mut state = CoursePageState::new(TargetAccent::GeneralAmerican, rows);
		state.confirm_reset = true;

		state.select_unit(u2.id);
		assert_eq!(state.selected_unit_id, u2.id);
		assert_eq!(state.selected_drill_id, u2.drills[1].id);
		assert!(!state.confirm_reset);

		state.select_drill(u2.drills[3].id);
		assert_eq!(state.selected_drill_id, u2.drills[3].id);

		let uk_u0 = &course_units_for_accent(TargetAccent::BritishRp)[0];
		state.select_unit(uk_u0.id);
		assert_eq!(state.selected_unit_id, u2.id);
		state.select_drill(uk_u0.drills[0].id);
		assert_eq!(state.selected_drill_id, u2.drills[3].id);
	}

	#[test]
	fn apply_outcome_updates_progress_and_scopes_active_outcome_to_current_drill() {
		let mut state = CoursePageState::new(TargetAccent::GeneralAmerican, Vec::new());
		state.recording_state = CourseRecordingState::Scoring;

		let outcome = make_outcome(
			"us_u0_d1",
			"us_u0_diagnostic",
			TargetAccent::GeneralAmerican,
			0.84,
			true,
		);
		state.apply_outcome(outcome);

		assert_eq!(state.recording_state, CourseRecordingState::Idle);
		assert!(state.progress.get("us_u0_d1").is_some_and(|p| p.passed));
		assert_eq!(
			state
				.active_outcome_for_current_drill()
				.map(|o| o.drill_id.as_str()),
			Some("us_u0_d1")
		);

		state.select_drill("us_u0_d2");
		assert!(state.active_outcome_for_current_drill().is_none());

		state.select_drill("us_u0_d1");
		assert!(state.active_outcome_for_current_drill().is_some());
	}

	#[test]
	fn advance_to_next_drill_crosses_unit_boundaries_and_stops_at_track_end() {
		let mut state = CoursePageState::new(TargetAccent::GeneralAmerican, Vec::new());
		state.select_drill("us_u0_d4");
		state.apply_outcome(make_outcome(
			"us_u0_d4",
			"us_u0_diagnostic",
			TargetAccent::GeneralAmerican,
			0.81,
			true,
		));

		assert!(state.advance_to_next_drill());
		assert_eq!(state.current_unit().unit_number, 1);
		assert_eq!(state.selected_drill_id, "us_u1_d1");
		assert!(state.last_outcome.is_none());

		let last_unit = course_units_for_accent(TargetAccent::GeneralAmerican)
			.last()
			.expect("last unit exists");
		let last_drill = last_unit.drills.last().expect("last drill exists");
		state.select_drill(last_drill.id);
		state.apply_outcome(make_outcome(
			last_drill.id,
			last_unit.id,
			TargetAccent::GeneralAmerican,
			0.90,
			true,
		));

		assert!(!state.advance_to_next_drill());
		assert_eq!(state.selected_drill_id, last_drill.id);
		assert!(state.active_outcome_for_current_drill().is_some());
	}

	#[test]
	fn sync_progress_replaces_existing_map() {
		let mut state = CoursePageState::new(
			TargetAccent::GeneralAmerican,
			vec![make_progress(
				"us_u0_d1",
				TargetAccent::GeneralAmerican,
				"us_u0_diagnostic",
				0.78,
				true,
			)],
		);
		assert_eq!(state.progress.len(), 1);

		state.sync_progress(Vec::new());
		assert!(state.progress.is_empty());
	}
}
