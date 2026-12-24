use crate::theme::{self, StatusTone};
use roarel_pipeline::i18n;
use roarel_domain::articulation::{AirflowKind, ArticulatoryPose};
use roarel_domain::config::UiLocale;
use gpui::{
	AnyElement, FontWeight, PathBuilder, Pixels, Point, Rgba, Window, canvas, div, point,
	prelude::*, px, rgb, rgba,
};
use std::f32::consts::TAU;

const STAGE_W: f32 = 360.0;
const STAGE_H: f32 = 280.0;

const MOUTH_X0: f32 = 96.0;
const MOUTH_X1: f32 = 236.0;
const MOUTH_Y0: f32 = 110.0;
const MOUTH_Y1: f32 = 210.0;

#[derive(Clone, Copy)]
struct StageTransform {
	ox: f32,
	oy: f32,
	scale: f32,
}

impl StageTransform {
	fn pt(self, vx: f32, vy: f32) -> Point<Pixels> {
		point(px(self.ox + vx * self.scale), px(self.oy + vy * self.scale))
	}

	fn stroke(self, w: f32) -> Pixels {
		px((w * self.scale).max(0.75))
	}

	fn oral(self, nx: f32, ny: f32) -> (f32, f32) {
		(
			MOUTH_X0 + nx.clamp(0.0, 1.0) * (MOUTH_X1 - MOUTH_X0),
			MOUTH_Y0 + ny.clamp(0.0, 1.0) * (MOUTH_Y1 - MOUTH_Y0),
		)
	}
}

fn rgba_with_alpha(rgb_hex: u32, alpha: f32) -> Rgba {
	let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
	rgba((rgb_hex << 8) | a)
}

fn paint_circle_fill(window: &mut Window, tf: StageTransform, cx: f32, cy: f32, r: f32, color: Rgba) {
	let k = 0.552_284_8 * r;
	let mut pb = PathBuilder::fill();
	pb.move_to(tf.pt(cx + r, cy));
	pb.cubic_bezier_to(tf.pt(cx, cy + r), tf.pt(cx + r, cy + k), tf.pt(cx + k, cy + r));
	pb.cubic_bezier_to(tf.pt(cx - r, cy), tf.pt(cx - k, cy + r), tf.pt(cx - r, cy + k));
	pb.cubic_bezier_to(tf.pt(cx, cy - r), tf.pt(cx - r, cy - k), tf.pt(cx - k, cy - r));
	pb.cubic_bezier_to(tf.pt(cx + r, cy), tf.pt(cx + k, cy - r), tf.pt(cx + r, cy - k));
	pb.close();
	if let Ok(path) = pb.build() {
		window.paint_path(path, color);
	}
}

fn paint_circle_stroke(
	window: &mut Window,
	tf: StageTransform,
	cx: f32,
	cy: f32,
	r: f32,
	width: f32,
	color: Rgba,
) {
	let k = 0.552_284_8 * r;
	let mut pb = PathBuilder::stroke(tf.stroke(width));
	pb.move_to(tf.pt(cx + r, cy));
	pb.cubic_bezier_to(tf.pt(cx, cy + r), tf.pt(cx + r, cy + k), tf.pt(cx + k, cy + r));
	pb.cubic_bezier_to(tf.pt(cx - r, cy), tf.pt(cx - k, cy + r), tf.pt(cx - r, cy + k));
	pb.cubic_bezier_to(tf.pt(cx, cy - r), tf.pt(cx - r, cy - k), tf.pt(cx - k, cy - r));
	pb.cubic_bezier_to(tf.pt(cx + r, cy), tf.pt(cx + k, cy - r), tf.pt(cx + r, cy - k));
	pb.close();
	if let Ok(path) = pb.build() {
		window.paint_path(path, color);
	}
}

fn airflow_label(airflow: AirflowKind, velum_open: f32, locale: UiLocale) -> &'static str {
	let s = i18n::strings(locale);
	if velum_open > 0.30 || airflow == AirflowKind::Nasal {
		return s.pron_guide_airflow_nasal;
	}
	match airflow {
		AirflowKind::Burst => s.pron_guide_airflow_burst,
		AirflowKind::Frication => s.pron_guide_airflow_frication,
		AirflowKind::Nasal => s.pron_guide_airflow_nasal,
		AirflowKind::Lateral => s.pron_guide_airflow_lateral,
		AirflowKind::OpenOral => s.pron_guide_airflow_oral,
		AirflowKind::Glottal => s.pron_guide_airflow_glottal,
	}
}

pub fn render_vocal_tract_stage(
	pose: ArticulatoryPose,
	active_ipa: &str,
	active_arpabet: &str,
	place_label: &str,
	anim_clock_ms: u32,
	locale: UiLocale,
) -> AnyElement {
	let s = i18n::strings(locale);
	let ipa_badge = if active_ipa.is_empty() && active_arpabet.is_empty() {
		String::new()
	} else if active_arpabet.is_empty() {
		format!("/{active_ipa}/")
	} else {
		format!("/{active_ipa}/ · {active_arpabet}")
	};
	let place_badge = place_label.to_string();
	let airflow_badge = airflow_label(pose.airflow, pose.velum_open, locale);
	let airflow_tone = match pose.airflow {
		AirflowKind::Nasal => StatusTone::Info,
		AirflowKind::Burst => StatusTone::Warn,
		AirflowKind::Frication => StatusTone::Primary,
		AirflowKind::Lateral | AirflowKind::OpenOral | AirflowKind::Glottal => StatusTone::Neutral,
	};
	let voice_tone = if pose.voiced {
		StatusTone::Good
	} else {
		StatusTone::Neutral
	};
	let voice_colors = voice_tone.colors();
	let airflow_colors = airflow_tone.colors();
	let primary_colors = StatusTone::Primary.colors();

	let stage_canvas = canvas(
		|_bounds, _window, _cx| {},
		move |bounds, _prepaint, window, _cx| {
			let bw = f32::from(bounds.size.width).max(1.0);
			let bh = f32::from(bounds.size.height).max(1.0);
			let scale = (bw / STAGE_W).min(bh / STAGE_H);
			let tf = StageTransform {
				ox: f32::from(bounds.origin.x) + (bw - STAGE_W * scale) * 0.5,
				oy: f32::from(bounds.origin.y) + (bh - STAGE_H * scale) * 0.5,
				scale,
			};

			let phase = ((anim_clock_ms % 1400) as f32) / 1400.0;
			let pulse = 0.5 + 0.5 * (phase * TAU).sin();

			let jaw_shift_y = pose.jaw_open * 18.0;
			let jaw_shift_x = pose.jaw_open * 4.0;
			let lip_protrude = pose.lip_round * 11.0;
			let effective_open = (pose.jaw_open * (1.0 - pose.lip_close)).clamp(0.0, 1.0);
			let lip_gap = effective_open * 15.0;

			let upper_lip_x = 97.0 - lip_protrude;
			let upper_lip_y = 148.0 - pose.lip_round * 1.5 + pose.lip_close * 4.0;
			let lower_lip_x = 98.0 - lip_protrude + pose.lower_lip_to_teeth * 13.0 + jaw_shift_x * 0.3;
			let lower_lip_y = (158.0 + lip_gap - pose.lip_close * 4.0 - pose.lower_lip_to_teeth * 6.0)
				.max(upper_lip_y + 3.5);
			let chin_x = 104.0 + jaw_shift_x;
			let chin_y = 198.0 + jaw_shift_y;

			paint_circle_fill(window, tf, 198.0, 144.0, 126.0, rgba(0x8AB4F80A));
			paint_circle_fill(window, tf, 198.0, 144.0, 88.0, rgba(0x8AB4F812));

			let build_head_outline = |dx: f32, dy: f32| {
				let mut pb = PathBuilder::fill();
				pb.move_to(tf.pt(216.0 + dx, 18.0 + dy));
				pb.cubic_bezier_to(
					tf.pt(126.0 + dx, 42.0 + dy),
					tf.pt(166.0 + dx, 16.0 + dy),
					tf.pt(140.0 + dx, 24.0 + dy),
				);
				pb.cubic_bezier_to(
					tf.pt(108.0 + dx, 84.0 + dy),
					tf.pt(113.0 + dx, 58.0 + dy),
					tf.pt(108.0 + dx, 70.0 + dy),
				);
				pb.cubic_bezier_to(
					tf.pt(84.0 + dx, 121.0 + dy),
					tf.pt(100.0 + dx, 99.0 + dy),
					tf.pt(88.0 + dx, 113.0 + dy),
				);
				pb.cubic_bezier_to(
					tf.pt(99.0 + dx, 134.0 + dy),
					tf.pt(81.0 + dx, 128.0 + dy),
					tf.pt(89.0 + dx, 134.0 + dy),
				);
				pb.line_to(tf.pt(102.0 + dx, 141.0 + dy));
				pb.curve_to(
					tf.pt(upper_lip_x + dx, upper_lip_y + dy),
					tf.pt(upper_lip_x + 3.0 + dx, upper_lip_y - 4.0 + dy),
				);
				pb.line_to(tf.pt(110.0 + dx, (upper_lip_y + lower_lip_y) * 0.5 + dy));
				pb.line_to(tf.pt(lower_lip_x + dx, lower_lip_y + dy));
				pb.cubic_bezier_to(
					tf.pt(chin_x + dx, chin_y + dy),
					tf.pt(lower_lip_x - 1.0 + dx, lower_lip_y + 15.0 + dy),
					tf.pt(chin_x - 5.0 + dx, chin_y - 12.0 + dy),
				);
				pb.cubic_bezier_to(
					tf.pt(158.0 + dx, 226.0 + jaw_shift_y * 0.65 + dy),
					tf.pt(110.0 + dx, chin_y + 16.0 + dy),
					tf.pt(132.0 + dx, 224.0 + jaw_shift_y * 0.75 + dy),
				);
				pb.cubic_bezier_to(
					tf.pt(178.0 + dx, 274.0 + dy),
					tf.pt(174.0 + dx, 232.0 + jaw_shift_y * 0.3 + dy),
					tf.pt(180.0 + dx, 250.0 + dy),
				);
				pb.line_to(tf.pt(268.0 + dx, 274.0 + dy));
				pb.cubic_bezier_to(
					tf.pt(282.0 + dx, 206.0 + dy),
					tf.pt(266.0 + dx, 246.0 + dy),
					tf.pt(274.0 + dx, 224.0 + dy),
				);
				pb.cubic_bezier_to(
					tf.pt(314.0 + dx, 114.0 + dy),
					tf.pt(308.0 + dx, 180.0 + dy),
					tf.pt(318.0 + dx, 148.0 + dy),
				);
				pb.cubic_bezier_to(
					tf.pt(216.0 + dx, 18.0 + dy),
					tf.pt(308.0 + dx, 54.0 + dy),
					tf.pt(268.0 + dx, 20.0 + dy),
				);
				pb.close();
				pb
			};

			if let Ok(path) = build_head_outline(4.0, 5.0).build() {
				window.paint_path(path, rgba(0x06091099));
			}
			if let Ok(path) = build_head_outline(0.0, 0.0).build() {
				window.paint_path(path, rgba(0x283852E6));
			}

			let mut cranium_hl = PathBuilder::fill();
			cranium_hl.move_to(tf.pt(216.0, 26.0));
			cranium_hl.cubic_bezier_to(
				tf.pt(132.0, 52.0),
				tf.pt(172.0, 24.0),
				tf.pt(146.0, 34.0),
			);
			cranium_hl.cubic_bezier_to(
				tf.pt(194.0, 74.0),
				tf.pt(130.0, 72.0),
				tf.pt(158.0, 74.0),
			);
			cranium_hl.cubic_bezier_to(
				tf.pt(284.0, 86.0),
				tf.pt(232.0, 74.0),
				tf.pt(264.0, 76.0),
			);
			cranium_hl.cubic_bezier_to(
				tf.pt(216.0, 26.0),
				tf.pt(288.0, 50.0),
				tf.pt(258.0, 28.0),
			);
			cranium_hl.close();
			if let Ok(path) = cranium_hl.build() {
				window.paint_path(path, rgba(0x60A5FA1C));
			}

			let mut front_rim = PathBuilder::stroke(tf.stroke(2.0));
			front_rim.move_to(tf.pt(216.0, 18.0));
			front_rim.cubic_bezier_to(tf.pt(126.0, 42.0), tf.pt(166.0, 16.0), tf.pt(140.0, 24.0));
			front_rim.cubic_bezier_to(tf.pt(108.0, 84.0), tf.pt(113.0, 58.0), tf.pt(108.0, 70.0));
			front_rim.cubic_bezier_to(tf.pt(84.0, 121.0), tf.pt(100.0, 99.0), tf.pt(88.0, 113.0));
			front_rim.cubic_bezier_to(tf.pt(99.0, 134.0), tf.pt(81.0, 128.0), tf.pt(89.0, 134.0));
			front_rim.line_to(tf.pt(102.0, 141.0));
			front_rim.curve_to(
				tf.pt(upper_lip_x, upper_lip_y),
				tf.pt(upper_lip_x + 3.0, upper_lip_y - 4.0),
			);
			if let Ok(path) = front_rim.build() {
				window.paint_path(path, rgba(0x93C5FD99));
			}

			let mut jaw_rim = PathBuilder::stroke(tf.stroke(2.0));
			jaw_rim.move_to(tf.pt(lower_lip_x, lower_lip_y));
			jaw_rim.cubic_bezier_to(
				tf.pt(chin_x, chin_y),
				tf.pt(lower_lip_x - 1.0, lower_lip_y + 15.0),
				tf.pt(chin_x - 5.0, chin_y - 12.0),
			);
			jaw_rim.cubic_bezier_to(
				tf.pt(158.0, 226.0 + jaw_shift_y * 0.65),
				tf.pt(110.0, chin_y + 16.0),
				tf.pt(132.0, 224.0 + jaw_shift_y * 0.75),
			);
			jaw_rim.cubic_bezier_to(
				tf.pt(178.0, 274.0),
				tf.pt(174.0, 232.0 + jaw_shift_y * 0.3),
				tf.pt(180.0, 250.0),
			);
			if let Ok(path) = jaw_rim.build() {
				window.paint_path(path, rgba(0x93C5FD88));
			}

			let mut nasal_cav = PathBuilder::fill();
			nasal_cav.move_to(tf.pt(94.0, 128.0));
			nasal_cav.cubic_bezier_to(tf.pt(142.0, 88.0), tf.pt(102.0, 108.0), tf.pt(120.0, 90.0));
			nasal_cav.cubic_bezier_to(tf.pt(214.0, 92.0), tf.pt(166.0, 84.0), tf.pt(194.0, 84.0));
			nasal_cav.cubic_bezier_to(tf.pt(236.0, 134.0), tf.pt(230.0, 100.0), tf.pt(236.0, 114.0));
			nasal_cav.line_to(tf.pt(212.0, 130.0));
			nasal_cav.cubic_bezier_to(tf.pt(120.0, 126.0), tf.pt(182.0, 118.0), tf.pt(144.0, 122.0));
			nasal_cav.line_to(tf.pt(98.0, 132.0));
			nasal_cav.close();
			if let Ok(path) = nasal_cav.build() {
				window.paint_path(path, rgba(0x0B0F18FA));
			}

			if pose.velum_open > 0.30 {
				let glow_alpha = 0.16 + 0.16 * pulse * pose.velum_open;
				let mut nasal_glow = PathBuilder::fill();
				nasal_glow.move_to(tf.pt(100.0, 126.0));
				nasal_glow.cubic_bezier_to(
					tf.pt(148.0, 92.0),
					tf.pt(108.0, 108.0),
					tf.pt(126.0, 94.0),
				);
				nasal_glow.cubic_bezier_to(
					tf.pt(212.0, 96.0),
					tf.pt(170.0, 89.0),
					tf.pt(194.0, 90.0),
				);
				nasal_glow.cubic_bezier_to(
					tf.pt(230.0, 132.0),
					tf.pt(224.0, 104.0),
					tf.pt(230.0, 118.0),
				);
				nasal_glow.line_to(tf.pt(124.0, 122.0));
				nasal_glow.close();
				if let Ok(path) = nasal_glow.build() {
					window.paint_path(path, rgba_with_alpha(0x60A5FA, glow_alpha));
				}
			}

			let mut oral_cav = PathBuilder::fill();
			oral_cav.move_to(tf.pt(104.0, upper_lip_y + 2.0));
			oral_cav.line_to(tf.pt(122.0, 134.0));
			oral_cav.cubic_bezier_to(tf.pt(182.0, 126.0), tf.pt(140.0, 124.0), tf.pt(164.0, 122.0));
			oral_cav.cubic_bezier_to(tf.pt(236.0, 136.0), tf.pt(204.0, 126.0), tf.pt(228.0, 124.0));
			oral_cav.line_to(tf.pt(234.0, 270.0));
			oral_cav.line_to(tf.pt(200.0, 270.0));
			oral_cav.cubic_bezier_to(
				tf.pt(186.0, 204.0 + jaw_shift_y * 0.45),
				tf.pt(198.0, 236.0),
				tf.pt(192.0, 218.0),
			);
			oral_cav.cubic_bezier_to(
				tf.pt(122.0, 192.0 + jaw_shift_y * 0.7),
				tf.pt(166.0, 204.0 + jaw_shift_y * 0.6),
				tf.pt(138.0, 200.0 + jaw_shift_y * 0.7),
			);
			oral_cav.line_to(tf.pt(104.0, lower_lip_y - 2.0));
			oral_cav.close();
			if let Ok(path) = oral_cav.build() {
				window.paint_path(path, rgba(0x0B0F18FA));
			}

			let mut palate_fill = PathBuilder::fill();
			palate_fill.move_to(tf.pt(115.0, 136.0));
			palate_fill.cubic_bezier_to(
				tf.pt(134.0, 133.0),
				tf.pt(122.0, 139.0),
				tf.pt(129.0, 138.0),
			);
			palate_fill.cubic_bezier_to(
				tf.pt(182.0, 125.0),
				tf.pt(146.0, 124.0),
				tf.pt(166.0, 122.0),
			);
			palate_fill.line_to(tf.pt(182.0, 118.0));
			palate_fill.cubic_bezier_to(
				tf.pt(116.0, 124.0),
				tf.pt(160.0, 114.0),
				tf.pt(134.0, 118.0),
			);
			palate_fill.close();
			if let Ok(path) = palate_fill.build() {
				window.paint_path(path, rgba(0x475569EE));
			}

			let mut palate_rim = PathBuilder::stroke(tf.stroke(1.75));
			palate_rim.move_to(tf.pt(116.0, 136.0));
			palate_rim.cubic_bezier_to(
				tf.pt(134.0, 133.0),
				tf.pt(122.0, 139.0),
				tf.pt(129.0, 138.0),
			);
			palate_rim.cubic_bezier_to(
				tf.pt(182.0, 125.0),
				tf.pt(146.0, 124.0),
				tf.pt(166.0, 122.0),
			);
			if let Ok(path) = palate_rim.build() {
				window.paint_path(path, rgba(0xCBD5E199));
			}

			let vo = pose.velum_open.clamp(0.0, 1.0);
			let velum_mid_x = 204.0 - vo * 4.0;
			let velum_mid_y = 128.0 + vo * 10.0;
			let uvula_x = 232.0 - vo * 18.0;
			let uvula_y = 126.0 + vo * 30.0;

			let mut velum = PathBuilder::fill();
			velum.move_to(tf.pt(180.0, 120.0));
			velum.cubic_bezier_to(
				tf.pt(uvula_x, uvula_y - 3.0),
				tf.pt(velum_mid_x, velum_mid_y - 7.0),
				tf.pt(uvula_x - 6.0, uvula_y - 8.0),
			);
			velum.cubic_bezier_to(
				tf.pt(uvula_x - 5.0, uvula_y + 5.0),
				tf.pt(uvula_x + 3.0, uvula_y + 2.0),
				tf.pt(uvula_x - 1.0, uvula_y + 6.0),
			);
			velum.cubic_bezier_to(
				tf.pt(180.0, 127.0),
				tf.pt(velum_mid_x - 4.0, velum_mid_y + 5.0),
				tf.pt(194.0, 130.0),
			);
			velum.close();
			if let Ok(path) = velum.build() {
				window.paint_path(path, rgba(0x9D657AE6));
			}

			let mut velum_rim = PathBuilder::stroke(tf.stroke(1.4));
			velum_rim.move_to(tf.pt(180.0, 127.0));
			velum_rim.cubic_bezier_to(
				tf.pt(uvula_x - 4.0, uvula_y + 4.0),
				tf.pt(194.0, 130.0),
				tf.pt(velum_mid_x - 2.0, velum_mid_y + 5.0),
			);
			if let Ok(path) = velum_rim.build() {
				window.paint_path(path, rgba(0xFBCFE899));
			}

			let mut upper_tooth = PathBuilder::fill();
			upper_tooth.move_to(tf.pt(113.0, 138.0));
			upper_tooth.line_to(tf.pt(120.5, 138.0));
			upper_tooth.cubic_bezier_to(
				tf.pt(116.0, 154.0),
				tf.pt(120.5, 148.0),
				tf.pt(119.0, 154.0),
			);
			upper_tooth.cubic_bezier_to(
				tf.pt(113.0, 138.0),
				tf.pt(113.0, 153.5),
				tf.pt(112.5, 146.0),
			);
			upper_tooth.close();
			if let Ok(path) = upper_tooth.build() {
				window.paint_path(path, rgba(0xF1F5F9F0));
			}

			let lt_x = 114.5 + jaw_shift_x * 0.9;
			let lt_y = 158.0 + jaw_shift_y * 0.92;
			let mut lower_tooth = PathBuilder::fill();
			lower_tooth.move_to(tf.pt(lt_x, lt_y + 13.0));
			lower_tooth.line_to(tf.pt(lt_x + 7.0, lt_y + 13.0));
			lower_tooth.cubic_bezier_to(
				tf.pt(lt_x + 3.0, lt_y),
				tf.pt(lt_x + 6.5, lt_y + 4.0),
				tf.pt(lt_x + 5.5, lt_y),
			);
			lower_tooth.cubic_bezier_to(
				tf.pt(lt_x, lt_y + 13.0),
				tf.pt(lt_x + 0.5, lt_y + 0.5),
				tf.pt(lt_x, lt_y + 6.0),
			);
			lower_tooth.close();
			if let Ok(path) = lower_tooth.build() {
				window.paint_path(path, rgba(0xE2E8F0EB));
			}

			let (mut tip_x, mut tip_y) = tf.oral(pose.tongue_tip.0, pose.tongue_tip.1);
			let (blade_x, blade_y) = tf.oral(pose.tongue_blade.0, pose.tongue_blade.1);
			let (body_x, body_y) = tf.oral(pose.tongue_body.0, pose.tongue_body.1);
			let (root_x, root_y) = tf.oral(pose.tongue_root.0, pose.tongue_root.1);

			if pose.tongue_curl > 0.05 {
				tip_x += pose.tongue_curl * 8.0;
				tip_y -= pose.tongue_curl * 7.5;
			}
			let floor_y = (196.0 + jaw_shift_y * 0.65).min(214.0);

			let build_tongue_body = |dy: f32| {
				let mut pb = PathBuilder::fill();
				pb.move_to(tf.pt(126.0, floor_y + dy));
				pb.cubic_bezier_to(
					tf.pt(tip_x, tip_y + dy),
					tf.pt(tip_x - 3.0, (floor_y + tip_y) * 0.55 + dy),
					tf.pt(tip_x - 5.0, tip_y + 5.0 + dy),
				);
				pb.cubic_bezier_to(
					tf.pt(blade_x, blade_y + dy),
					tf.pt(tip_x + 5.0, tip_y - 4.0 + dy),
					tf.pt((tip_x + blade_x) * 0.5, blade_y - 3.0 + dy),
				);
				pb.cubic_bezier_to(
					tf.pt(body_x, body_y + dy),
					tf.pt((blade_x + body_x) * 0.5, blade_y.min(body_y) - 3.0 + dy),
					tf.pt(body_x - 10.0, body_y - 2.0 + dy),
				);
				pb.cubic_bezier_to(
					tf.pt(root_x, root_y + dy),
					tf.pt(body_x + 14.0, body_y + 4.0 + dy),
					tf.pt(root_x + 2.0, root_y - 12.0 + dy),
				);
				pb.cubic_bezier_to(
					tf.pt(202.0, 224.0 + dy),
					tf.pt(root_x - 4.0, root_y + 18.0 + dy),
					tf.pt(208.0, 214.0 + dy),
				);
				pb.line_to(tf.pt(166.0, 212.0 + jaw_shift_y * 0.5 + dy));
				pb.line_to(tf.pt(126.0, floor_y + dy));
				pb.close();
				pb
			};

			if let Ok(path) = build_tongue_body(4.5).build() {
				window.paint_path(path, rgba(0x881337CC));
			}
			if let Ok(path) = build_tongue_body(0.0).build() {
				window.paint_path(path, rgba(0xFB7185EA));
			}
			let mut dorsal_hl = PathBuilder::stroke(tf.stroke(3.0));
			dorsal_hl.move_to(tf.pt(tip_x + 2.0, tip_y + 2.0));
			dorsal_hl.cubic_bezier_to(
				tf.pt(blade_x, blade_y + 2.5),
				tf.pt(tip_x + 6.0, tip_y - 1.0),
				tf.pt((tip_x + blade_x) * 0.5, blade_y),
			);
			dorsal_hl.cubic_bezier_to(
				tf.pt(body_x, body_y + 2.5),
				tf.pt((blade_x + body_x) * 0.5, blade_y.min(body_y)),
				tf.pt(body_x - 10.0, body_y + 1.0),
			);
			if let Ok(path) = dorsal_hl.build() {
				window.paint_path(path, rgba(0xFFE4E6B8));
			}

			let mut tongue_rim = PathBuilder::stroke(tf.stroke(1.5));
			tongue_rim.move_to(tf.pt(tip_x, tip_y));
			tongue_rim.cubic_bezier_to(
				tf.pt(blade_x, blade_y),
				tf.pt(tip_x + 5.0, tip_y - 4.0),
				tf.pt((tip_x + blade_x) * 0.5, blade_y - 3.0),
			);
			tongue_rim.cubic_bezier_to(
				tf.pt(body_x, body_y),
				tf.pt((blade_x + body_x) * 0.5, blade_y.min(body_y) - 3.0),
				tf.pt(body_x - 10.0, body_y - 2.0),
			);
			tongue_rim.cubic_bezier_to(
				tf.pt(root_x, root_y),
				tf.pt(body_x + 14.0, body_y + 4.0),
				tf.pt(root_x + 2.0, root_y - 12.0),
			);
			if let Ok(path) = tongue_rim.build() {
				window.paint_path(path, rgba(0xFDA4AFEE));
			}

			let mut upper_lip = PathBuilder::fill();
			upper_lip.move_to(tf.pt(108.0, upper_lip_y - 5.0));
			upper_lip.cubic_bezier_to(
				tf.pt(upper_lip_x, upper_lip_y),
				tf.pt(upper_lip_x + 6.0, upper_lip_y - 6.0),
				tf.pt(upper_lip_x - 1.5, upper_lip_y - 3.0),
			);
			upper_lip.cubic_bezier_to(
				tf.pt(110.0, upper_lip_y + 4.5),
				tf.pt(upper_lip_x + 1.0, upper_lip_y + 5.0),
				tf.pt(upper_lip_x + 8.0, upper_lip_y + 5.0),
			);
			upper_lip.close();
			if let Ok(path) = upper_lip.build() {
				window.paint_path(path, rgba(0xD9778A99));
			}

			let mut upper_lip_rim = PathBuilder::stroke(tf.stroke(1.3));
			upper_lip_rim.move_to(tf.pt(106.0, upper_lip_y - 4.5));
			upper_lip_rim.curve_to(
				tf.pt(upper_lip_x, upper_lip_y),
				tf.pt(upper_lip_x + 3.0, upper_lip_y - 5.0),
			);
			if let Ok(path) = upper_lip_rim.build() {
				window.paint_path(path, rgba(0xFDA4AFCC));
			}

			let mut lower_lip = PathBuilder::fill();
			lower_lip.move_to(tf.pt(110.0, lower_lip_y - 3.5));
			lower_lip.cubic_bezier_to(
				tf.pt(lower_lip_x, lower_lip_y),
				tf.pt(lower_lip_x + 7.0, lower_lip_y - 4.5),
				tf.pt(lower_lip_x - 1.0, lower_lip_y - 2.5),
			);
			lower_lip.cubic_bezier_to(
				tf.pt(110.0, lower_lip_y + 6.5),
				tf.pt(lower_lip_x + 1.0, lower_lip_y + 6.0),
				tf.pt(lower_lip_x + 8.0, lower_lip_y + 7.0),
			);
			lower_lip.close();
			if let Ok(path) = lower_lip.build() {
				window.paint_path(path, rgba(0xD9778A99));
			}

			let mut lower_lip_rim = PathBuilder::stroke(tf.stroke(1.3));
			lower_lip_rim.move_to(tf.pt(lower_lip_x, lower_lip_y));
			lower_lip_rim.curve_to(
				tf.pt(108.0, lower_lip_y + 6.0),
				tf.pt(lower_lip_x + 3.0, lower_lip_y + 5.0),
			);
			if let Ok(path) = lower_lip_rim.build() {
				window.paint_path(path, rgba(0xFDA4AFCC));
			}

			let larynx_x = 217.0;
			let larynx_y = 240.0;
			if pose.voiced {
				let r1 = 8.0 + phase * 14.0;
				let r2 = 8.0 + ((phase + 0.5) % 1.0) * 14.0;
				let a1 = (1.0 - phase) * 0.65;
				let a2 = (1.0 - ((phase + 0.5) % 1.0)) * 0.65;
				paint_circle_stroke(
					window,
					tf,
					larynx_x,
					larynx_y,
					r1,
					1.8,
					rgba_with_alpha(0x34D399, a1),
				);
				paint_circle_stroke(
					window,
					tf,
					larynx_x,
					larynx_y,
					r2,
					1.8,
					rgba_with_alpha(0x34D399, a2),
				);
				paint_circle_fill(window, tf, larynx_x, larynx_y, 7.5, rgba(0x34D39944));

				let vib = ((phase * TAU * 3.0).sin()) * 1.4;
				let mut folds = PathBuilder::stroke(tf.stroke(2.4));
				folds.move_to(tf.pt(larynx_x - 8.5, larynx_y + vib));
				folds.curve_to(tf.pt(larynx_x + 8.5, larynx_y - vib), tf.pt(larynx_x, larynx_y - 3.0 + vib));
				if let Ok(path) = folds.build() {
					window.paint_path(path, rgba(0x34D399EE));
				}
			} else {
				let mut glottis = PathBuilder::stroke(tf.stroke(1.8));
				glottis.move_to(tf.pt(larynx_x - 7.5, larynx_y - 2.5));
				glottis.line_to(tf.pt(larynx_x + 7.5, larynx_y - 2.5));
				glottis.move_to(tf.pt(larynx_x - 7.5, larynx_y + 2.5));
				glottis.line_to(tf.pt(larynx_x + 7.5, larynx_y + 2.5));
				if let Ok(path) = glottis.build() {
					window.paint_path(path, rgba(0x64748B77));
				}
			}

			let (hs_x, hs_y) = tf.oral(pose.hotspot.0, pose.hotspot.1);
			let ring_r = 7.0 + phase * 11.0;
			let ring_a = (1.0 - phase) * 0.72;
			paint_circle_fill(window, tf, hs_x, hs_y, 9.0, rgba(0xFBBF2426));
			paint_circle_stroke(
				window,
				tf,
				hs_x,
				hs_y,
				ring_r,
				1.7,
				rgba_with_alpha(0xFBBF24, ring_a),
			);
			paint_circle_stroke(window, tf, hs_x, hs_y, 5.5, 1.5, rgba(0xFBBF24DD));
			paint_circle_fill(window, tf, hs_x, hs_y, 2.8, rgba(0xFEF3C7F5));

			let mouth_exit_x = upper_lip_x.min(lower_lip_x) - 6.0;
			let mouth_exit_y = (upper_lip_y + lower_lip_y) * 0.5;
			match pose.airflow {
				AirflowKind::Burst => {
					paint_circle_fill(
						window,
						tf,
						hs_x,
						hs_y,
						6.0 + pulse * 4.5,
						rgba_with_alpha(0x38BDF8, 0.25 + 0.2 * pulse),
					);
					for k in 0..3 {
						let p = (phase + k as f32 * 0.33) % 1.0;
						let dist = 8.0 + p * 34.0;
						let spread = 6.0 + p * 15.0;
						let alpha = (1.0 - p) * 0.82;
						let mut arc = PathBuilder::stroke(tf.stroke(2.0));
						arc.move_to(tf.pt(mouth_exit_x - dist + 5.0, mouth_exit_y - spread));
						arc.curve_to(
							tf.pt(mouth_exit_x - dist + 5.0, mouth_exit_y + spread),
							tf.pt(mouth_exit_x - dist - 6.0, mouth_exit_y),
						);
						if let Ok(path) = arc.build() {
							window.paint_path(path, rgba_with_alpha(0x7DD3FC, alpha));
						}
					}
				}
				AirflowKind::Frication => {
					let dash_a = tf.stroke(6.0);
					let dash_b = tf.stroke(5.0);
					let mut stream = PathBuilder::stroke(tf.stroke(2.2))
						.dash_array(&[dash_a, dash_b]);
					stream.move_to(tf.pt(214.0, 224.0));
					stream.cubic_bezier_to(
						tf.pt(hs_x, hs_y),
						tf.pt(212.0, 178.0),
						tf.pt((hs_x + 210.0) * 0.5, hs_y + 12.0),
					);
					stream.line_to(tf.pt(mouth_exit_x - 32.0, mouth_exit_y));
					if let Ok(path) = stream.build() {
						window.paint_path(path, rgba(0x38BDF8CC));
					}
					for k in 0..4 {
						let p = (phase + k as f32 * 0.25) % 1.0;
						let px_pos = hs_x + (mouth_exit_x - 30.0 - hs_x) * p;
						let py_pos = hs_y
							+ (mouth_exit_y - hs_y) * p
							+ ((p * TAU * 2.0).sin()) * 2.4;
						paint_circle_fill(
							window,
							tf,
							px_pos,
							py_pos,
							2.5,
							rgba_with_alpha(0x7DD3FC, (1.0 - p * 0.65) * 0.9),
						);
					}
				}
				AirflowKind::Nasal => {
					let dash_a = tf.stroke(6.0);
					let dash_b = tf.stroke(5.0);
					let mut nasal_flow = PathBuilder::stroke(tf.stroke(2.2))
						.dash_array(&[dash_a, dash_b]);
					nasal_flow.move_to(tf.pt(220.0, 224.0));
					nasal_flow.cubic_bezier_to(
						tf.pt(220.0, 118.0),
						tf.pt(226.0, 180.0),
						tf.pt(228.0, 146.0),
					);
					nasal_flow.cubic_bezier_to(
						tf.pt(142.0, 102.0),
						tf.pt(204.0, 98.0),
						tf.pt(170.0, 96.0),
					);
					nasal_flow.cubic_bezier_to(
						tf.pt(68.0, 134.0),
						tf.pt(112.0, 110.0),
						tf.pt(92.0, 128.0),
					);
					if let Ok(path) = nasal_flow.build() {
						window.paint_path(path, rgba(0x60A5FAD8));
					}
					for k in 0..3 {
						let p = (phase + k as f32 * 0.33) % 1.0;
						let nx = 92.0 - p * 34.0;
						let ny = 130.0 + p * 8.0;
						paint_circle_fill(
							window,
							tf,
							nx,
							ny,
							2.6,
							rgba_with_alpha(0x93C5FD, (1.0 - p) * 0.9),
						);
					}
				}
				AirflowKind::Lateral => {
					let dash_a = tf.stroke(5.0);
					let dash_b = tf.stroke(4.5);
					for offset in [-7.0_f32, 7.0_f32] {
						let mut side = PathBuilder::stroke(tf.stroke(1.9))
							.dash_array(&[dash_a, dash_b]);
						side.move_to(tf.pt(214.0, 214.0));
						side.cubic_bezier_to(
							tf.pt(152.0, 152.0 + offset),
							tf.pt(200.0, 174.0 + offset),
							tf.pt(176.0, 154.0 + offset),
						);
						side.cubic_bezier_to(
							tf.pt(mouth_exit_x - 24.0, mouth_exit_y + offset * 0.5),
							tf.pt(128.0, 150.0 + offset),
							tf.pt(110.0, mouth_exit_y + offset * 0.7),
						);
						if let Ok(path) = side.build() {
							window.paint_path(path, rgba(0x38BDF8B8));
						}
					}
				}
				AirflowKind::OpenOral => {
					let arch_y = (blade_y.min(body_y) - 16.0).max(132.0);
					let mut resonance = PathBuilder::stroke(tf.stroke(2.4));
					resonance.move_to(tf.pt(214.0, 224.0));
					resonance.cubic_bezier_to(
						tf.pt(152.0, arch_y),
						tf.pt(212.0, 178.0),
						tf.pt(190.0, arch_y + 4.0),
					);
					resonance.cubic_bezier_to(
						tf.pt(mouth_exit_x - 24.0, mouth_exit_y),
						tf.pt(128.0, arch_y),
						tf.pt(112.0, mouth_exit_y - 2.0),
					);
					if let Ok(path) = resonance.build() {
						window.paint_path(path, rgba_with_alpha(0x93C5FD, 0.45 + 0.30 * pulse));
					}
					for k in 0..3 {
						let p = (phase + k as f32 * 0.33) % 1.0;
						let cx = 160.0 + (mouth_exit_x - 26.0 - 160.0) * p;
						let cy = arch_y + (mouth_exit_y - arch_y) * p;
						paint_circle_fill(
							window,
							tf,
							cx,
							cy,
							2.5,
							rgba_with_alpha(0xBFDBFE, (1.0 - p * 0.7) * 0.85),
						);
					}
				}
				AirflowKind::Glottal => {
					let dash_a = tf.stroke(7.0);
					let dash_b = tf.stroke(6.0);
					let mut breath = PathBuilder::stroke(tf.stroke(2.0))
						.dash_array(&[dash_a, dash_b]);
					breath.move_to(tf.pt(217.0, 234.0));
					breath.cubic_bezier_to(
						tf.pt(mouth_exit_x - 26.0, mouth_exit_y),
						tf.pt(210.0, 174.0),
						tf.pt(164.0, 152.0),
					);
					if let Ok(path) = breath.build() {
						window.paint_path(path, rgba(0xCBD5E1B0));
					}
				}
			}
		},
	)
	.size_full();

	div()
		.relative()
		.w_full()
		.h(px(304.0))
		.rounded_xl()
		.bg(rgb(0x0D121B))
		.border_1()
		.border_color(theme::border_subtle())
		.overflow_hidden()
		.child(stage_canvas)
		.child(
			div()
				.absolute()
				.top(px(10.0))
				.left(px(10.0))
				.flex()
				.items_center()
				.gap(px(6.0))
				.when(!ipa_badge.is_empty(), |el| {
					el.child(
						div()
							.px_2()
							.py(px(3.0))
							.rounded_md()
							.bg(primary_colors.bg)
							.border_1()
							.border_color(primary_colors.border)
							.text_xs()
							.font_weight(FontWeight::SEMIBOLD)
							.text_color(primary_colors.fg)
							.child(ipa_badge),
					)
				})
				.when(!place_badge.is_empty(), |el| {
					el.child(
						div()
							.px_2()
							.py(px(3.0))
							.rounded_md()
							.bg(rgba(0x161B24D8))
							.border_1()
							.border_color(theme::border_subtle())
							.text_xs()
							.text_color(theme::text_secondary())
							.child(place_badge),
					)
				}),
		)
		.child(
			div()
				.absolute()
				.top(px(10.0))
				.right(px(10.0))
				.px_2()
				.py(px(3.0))
				.rounded_full()
				.bg(airflow_colors.bg)
				.border_1()
				.border_color(airflow_colors.border)
				.text_xs()
				.font_weight(FontWeight::MEDIUM)
				.text_color(airflow_colors.fg)
				.child(airflow_badge),
		)
		.child(
			div()
				.absolute()
				.bottom(px(10.0))
				.left(px(10.0))
				.px_2()
				.py(px(3.0))
				.rounded_full()
				.bg(voice_colors.bg)
				.border_1()
				.border_color(voice_colors.border)
				.flex()
				.items_center()
				.gap(px(6.0))
				.text_xs()
				.font_weight(FontWeight::MEDIUM)
				.text_color(voice_colors.fg)
				.child(
					div()
						.w(px(6.0))
						.h(px(6.0))
						.rounded_full()
						.bg(voice_colors.dot),
				)
				.child(if pose.voiced {
					s.pron_guide_voiced_pill
				} else {
					s.pron_guide_voiceless_pill
				}),
		)
		.child(
			div()
				.absolute()
				.bottom(px(10.0))
				.right(px(10.0))
				.px_2()
				.py(px(3.0))
				.rounded_md()
				.bg(rgba(0x161B24CC))
				.text_xs()
				.text_color(theme::text_muted())
				.child(s.pron_guide_stage_legend),
		)
		.into_any_element()
}
