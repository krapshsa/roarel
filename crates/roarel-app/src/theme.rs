use gpui::{Rgba, rgb, rgba};

const HEX_BG_RAIL: u32 = 0x0E1117;
const HEX_BG_CANVAS: u32 = 0x131720;
const HEX_BG_PANEL: u32 = 0x161B24;
const HEX_BG_CARD: u32 = 0x1C222D;
const HEX_BG_ELEVATED: u32 = 0x242B38;
const HEX_BG_HOVER: u32 = 0x2D3545;

const HEX_BORDER_SUBTLE: u32 = 0xFFFFFF12;
const HEX_BORDER_DEFAULT: u32 = 0xFFFFFF1F;
const HEX_BORDER_STRONG: u32 = 0xFFFFFF33;
const HEX_BORDER_FOCUS: u32 = 0x8AB4F88C;

const HEX_TEXT_PRIMARY: u32 = 0xE8EDF5;
const HEX_TEXT_SECONDARY: u32 = 0xA6B0C0;
const HEX_TEXT_MUTED: u32 = 0x8490A3;

const HEX_PRIMARY: u32 = 0x8AB4F8;
const HEX_ON_PRIMARY: u32 = 0x0B1D3A;
const HEX_PRIMARY_HOVER: u32 = 0xA8C7FA;
const HEX_PRIMARY_CONTAINER: u32 = 0x192B47;
const HEX_PRIMARY_CONTAINER_BORDER: u32 = 0x2F4F7F;
const HEX_ON_PRIMARY_CONTAINER: u32 = 0xD2E3FC;

const HEX_GOOD_BG: u32 = 0x132820;
const HEX_GOOD_BORDER: u32 = 0x224C3B;
const HEX_GOOD_FG: u32 = 0x81E6B3;
const HEX_GOOD_DOT: u32 = 0x34D399;

const HEX_WARN_BG: u32 = 0x292113;
const HEX_WARN_BORDER: u32 = 0x54401B;
const HEX_WARN_FG: u32 = 0xFBD38D;
const HEX_WARN_DOT: u32 = 0xFBBF24;

const HEX_BAD_BG: u32 = 0x2C171B;
const HEX_BAD_BORDER: u32 = 0x5E2832;
const HEX_BAD_FG: u32 = 0xFCA5A5;
const HEX_BAD_DOT: u32 = 0xF87171;

const HEX_INFO_BG: u32 = 0x152538;
const HEX_INFO_BORDER: u32 = 0x274A70;
const HEX_INFO_FG: u32 = 0x93C5FD;
const HEX_INFO_DOT: u32 = 0x60A5FA;

const HEX_MODAL_BACKDROP: u32 = 0x06080CC8;

const HEX_WAVE_IDLE: u32 = 0x3A4354;
const HEX_WAVE_ACTIVE: u32 = 0x34D399;
const HEX_WAVE_ASSISTANT: u32 = 0x8AB4F8;
const HEX_WAVE_THINKING: u32 = 0xFBBF24;

const HEX_PITCH_NATIVE: u32 = 0x8AB4F8;
const HEX_PITCH_LEARNER: u32 = 0xFBD38D;

pub const FONT_UI: &str = "Noto Sans TC";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTone {
	Neutral,
	Primary,
	Good,
	Warn,
	Bad,
	Info,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatusColors {
	pub bg: Rgba,
	pub border: Rgba,
	pub fg: Rgba,
	pub dot: Rgba,
}

impl StatusTone {
	#[inline]
	pub fn colors(self) -> StatusColors {
		match self {
			Self::Neutral => StatusColors {
				bg: bg_elevated(),
				border: border_default(),
				fg: text_secondary(),
				dot: text_muted(),
			},
			Self::Primary => StatusColors {
				bg: primary_container(),
				border: primary_container_border(),
				fg: on_primary_container(),
				dot: primary(),
			},
			Self::Good => StatusColors {
				bg: rgb(HEX_GOOD_BG),
				border: rgb(HEX_GOOD_BORDER),
				fg: rgb(HEX_GOOD_FG),
				dot: rgb(HEX_GOOD_DOT),
			},
			Self::Warn => StatusColors {
				bg: rgb(HEX_WARN_BG),
				border: rgb(HEX_WARN_BORDER),
				fg: rgb(HEX_WARN_FG),
				dot: rgb(HEX_WARN_DOT),
			},
			Self::Bad => StatusColors {
				bg: rgb(HEX_BAD_BG),
				border: rgb(HEX_BAD_BORDER),
				fg: rgb(HEX_BAD_FG),
				dot: rgb(HEX_BAD_DOT),
			},
			Self::Info => StatusColors {
				bg: rgb(HEX_INFO_BG),
				border: rgb(HEX_INFO_BORDER),
				fg: rgb(HEX_INFO_FG),
				dot: rgb(HEX_INFO_DOT),
			},
		}
	}
}

#[inline]
pub fn bg_rail() -> Rgba {
	rgb(HEX_BG_RAIL)
}

#[inline]
pub fn bg_canvas() -> Rgba {
	rgb(HEX_BG_CANVAS)
}

#[inline]
pub fn bg_panel() -> Rgba {
	rgb(HEX_BG_PANEL)
}

#[inline]
pub fn bg_card() -> Rgba {
	rgb(HEX_BG_CARD)
}

#[inline]
pub fn bg_elevated() -> Rgba {
	rgb(HEX_BG_ELEVATED)
}

#[inline]
pub fn bg_hover() -> Rgba {
	rgb(HEX_BG_HOVER)
}

#[inline]
pub fn border_subtle() -> Rgba {
	rgba(HEX_BORDER_SUBTLE)
}

#[inline]
pub fn border_default() -> Rgba {
	rgba(HEX_BORDER_DEFAULT)
}

#[inline]
pub fn border_strong() -> Rgba {
	rgba(HEX_BORDER_STRONG)
}

#[inline]
pub fn border_focus() -> Rgba {
	rgba(HEX_BORDER_FOCUS)
}

#[inline]
pub fn text_primary() -> Rgba {
	rgb(HEX_TEXT_PRIMARY)
}

#[inline]
pub fn text_secondary() -> Rgba {
	rgb(HEX_TEXT_SECONDARY)
}

#[inline]
pub fn text_muted() -> Rgba {
	rgb(HEX_TEXT_MUTED)
}

#[inline]
pub fn primary() -> Rgba {
	rgb(HEX_PRIMARY)
}

#[inline]
pub fn on_primary() -> Rgba {
	rgb(HEX_ON_PRIMARY)
}

#[inline]
pub fn primary_hover() -> Rgba {
	rgb(HEX_PRIMARY_HOVER)
}

#[inline]
pub fn primary_container() -> Rgba {
	rgb(HEX_PRIMARY_CONTAINER)
}

#[inline]
pub fn primary_container_border() -> Rgba {
	rgb(HEX_PRIMARY_CONTAINER_BORDER)
}

#[inline]
pub fn on_primary_container() -> Rgba {
	rgb(HEX_ON_PRIMARY_CONTAINER)
}

#[inline]
pub fn modal_backdrop() -> Rgba {
	rgba(HEX_MODAL_BACKDROP)
}

#[inline]
pub fn wave_idle() -> Rgba {
	rgb(HEX_WAVE_IDLE)
}

#[inline]
pub fn wave_active() -> Rgba {
	rgb(HEX_WAVE_ACTIVE)
}

#[inline]
pub fn wave_assistant() -> Rgba {
	rgb(HEX_WAVE_ASSISTANT)
}

#[inline]
pub fn wave_thinking() -> Rgba {
	rgb(HEX_WAVE_THINKING)
}

#[inline]
pub fn pitch_native() -> Rgba {
	rgb(HEX_PITCH_NATIVE)
}

#[inline]
pub fn pitch_learner() -> Rgba {
	rgb(HEX_PITCH_LEARNER)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn rgb_channels(hex: u32) -> (u8, u8, u8) {
		(
			((hex >> 16) & 0xFF) as u8,
			((hex >> 8) & 0xFF) as u8,
			(hex & 0xFF) as u8,
		)
	}

	fn linearize(channel: u8) -> f64 {
		let s = channel as f64 / 255.0;
		if s <= 0.03928 {
			s / 12.92
		} else {
			((s + 0.055) / 1.055).powf(2.4)
		}
	}

	fn relative_luminance(hex: u32) -> f64 {
		let (r, g, b) = rgb_channels(hex);
		0.2126 * linearize(r) + 0.7152 * linearize(g) + 0.0722 * linearize(b)
	}

	fn contrast_ratio(fg_hex: u32, bg_hex: u32) -> f64 {
		let l1 = relative_luminance(fg_hex);
		let l2 = relative_luminance(bg_hex);
		let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
		(lighter + 0.05) / (darker + 0.05)
	}

	#[test]
	fn dark_surface_ladder_is_strictly_monotonic_and_cool_neutral() {
		let tiers = [
			("rail", HEX_BG_RAIL),
			("canvas", HEX_BG_CANVAS),
			("panel", HEX_BG_PANEL),
			("card", HEX_BG_CARD),
			("elevated", HEX_BG_ELEVATED),
			("hover", HEX_BG_HOVER),
		];

		for (name, hex) in tiers {
			let (r, _, b) = rgb_channels(hex);
			assert!(
				b >= r,
				"surface {name} (0x{hex:06X}) must stay cool-neutral (B >= R)"
			);
			assert_ne!(hex, 0x000000, "surface {name} must not be pure black");
		}

		for pair in tiers.windows(2) {
			let (lower_name, lower_hex) = pair[0];
			let (upper_name, upper_hex) = pair[1];
			let l_low = relative_luminance(lower_hex);
			let l_high = relative_luminance(upper_hex);
			assert!(
				l_low < l_high,
				"expected {lower_name} ({l_low:.6}) < {upper_name} ({l_high:.6})"
			);
		}
	}

	#[test]
	fn text_and_semantic_pairs_meet_wcag_aa_contrast() {
		let pairs = [
			("text_primary on bg_canvas", HEX_TEXT_PRIMARY, HEX_BG_CANVAS),
			("text_secondary on bg_canvas", HEX_TEXT_SECONDARY, HEX_BG_CANVAS),
			("text_muted on bg_canvas", HEX_TEXT_MUTED, HEX_BG_CANVAS),
			("text_primary on bg_card", HEX_TEXT_PRIMARY, HEX_BG_CARD),
			("text_secondary on bg_card", HEX_TEXT_SECONDARY, HEX_BG_CARD),
			("text_muted on bg_card", HEX_TEXT_MUTED, HEX_BG_CARD),
			("on_primary on primary", HEX_ON_PRIMARY, HEX_PRIMARY),
			(
				"on_primary_container on primary_container",
				HEX_ON_PRIMARY_CONTAINER,
				HEX_PRIMARY_CONTAINER,
			),
			("neutral fg on bg", HEX_TEXT_SECONDARY, HEX_BG_ELEVATED),
			("good fg on bg", HEX_GOOD_FG, HEX_GOOD_BG),
			("warn fg on bg", HEX_WARN_FG, HEX_WARN_BG),
			("bad fg on bg", HEX_BAD_FG, HEX_BAD_BG),
			("info fg on bg", HEX_INFO_FG, HEX_INFO_BG),
		];

		for (label, fg, bg) in pairs {
			let ratio = contrast_ratio(fg, bg);
			assert!(
				ratio >= 4.5,
				"{label} contrast {ratio:.2}:1 is below WCAG AA 4.5:1"
			);
		}
	}

	#[test]
	fn semantic_hues_preserve_distinct_dominance() {
		let (gr, gg, gb) = rgb_channels(HEX_GOOD_FG);
		assert!(gg > gr && gg > gb, "good_fg must be green-dominant");

		let (yr, yg, yb) = rgb_channels(HEX_WARN_FG);
		assert!(yr > yb && yg > yb, "warn_fg must be amber-dominant");

		let (rr, rg, rb) = rgb_channels(HEX_BAD_FG);
		assert!(rr > rg && rr > rb, "bad_fg must be red-dominant");

		let (pr, pg, pb) = rgb_channels(HEX_PRIMARY);
		assert!(pb > pr && pb > pg, "primary must be blue-dominant");

		let (ir, ig, ib) = rgb_channels(HEX_INFO_FG);
		assert!(ib > ir && ib > ig, "info_fg must be blue-dominant");
	}
}
