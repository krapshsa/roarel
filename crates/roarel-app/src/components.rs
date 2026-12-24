use crate::theme::{self, StatusTone};
use gpui::{
	AnyElement, App, ClickEvent, Div, ElementId, FontWeight, MouseButton, MouseDownEvent,
	SharedString, Stateful, Window, div, prelude::*, px,
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type MouseDownHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
	Primary,
	Tonal,
	Ghost,
	Subtle,
	Tinted(StatusTone),
}

pub struct ModalHeader {
	pub id: &'static str,
	pub width_px: f32,
	pub title: SharedString,
	pub subtitle: Option<SharedString>,
	pub close_label: &'static str,
	pub actions: Vec<AnyElement>,
}

pub fn action_button(
	id: impl Into<ElementId>,
	label: impl Into<SharedString>,
	variant: ButtonVariant,
	enabled: bool,
	on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
	action_button_inner(id.into(), label.into(), variant, enabled, Box::new(on_click))
}

fn action_button_inner(
	id: ElementId,
	label: SharedString,
	variant: ButtonVariant,
	enabled: bool,
	on_click: ClickHandler,
) -> Stateful<Div> {
	let base = div()
		.id(id)
		.rounded_lg()
		.text_sm()
		.flex()
		.items_center()
		.justify_center()
		.gap_2()
		.flex_shrink_0();

	let styled = match variant {
		ButtonVariant::Primary => base
			.px_4()
			.py(px(6.0))
			.bg(theme::primary())
			.text_color(theme::on_primary())
			.font_weight(FontWeight::SEMIBOLD)
			.when(enabled, |el| el.hover(|s| s.bg(theme::primary_hover()))),
		ButtonVariant::Tonal => base
			.px_3()
			.py(px(6.0))
			.bg(theme::primary_container())
			.border_1()
			.border_color(theme::primary_container_border())
			.text_color(theme::on_primary_container())
			.font_weight(FontWeight::MEDIUM)
			.when(enabled, |el| {
				el.hover(|s| s.border_color(theme::primary()))
			}),
		ButtonVariant::Ghost => base
			.px_3()
			.py(px(6.0))
			.text_color(theme::text_secondary())
			.font_weight(FontWeight::MEDIUM)
			.when(enabled, |el| {
				el.hover(|s| s.bg(theme::bg_hover()).text_color(theme::text_primary()))
			}),
		ButtonVariant::Subtle => base
			.px_3()
			.py(px(6.0))
			.bg(theme::bg_elevated())
			.border_1()
			.border_color(theme::border_subtle())
			.text_color(theme::text_secondary())
			.font_weight(FontWeight::MEDIUM)
			.when(enabled, |el| {
				el.hover(|s| {
					s.bg(theme::bg_hover())
						.border_color(theme::border_strong())
						.text_color(theme::text_primary())
				})
			}),
		ButtonVariant::Tinted(tone) => {
			let c = tone.colors();
			base.px_3()
				.py(px(6.0))
				.bg(c.bg)
				.border_1()
				.border_color(c.border)
				.text_color(c.fg)
				.font_weight(FontWeight::MEDIUM)
				.when(enabled, |el| el.hover(move |s| s.border_color(c.fg)))
		}
	};

	styled
		.when(enabled, |el| {
			el.cursor_pointer()
				.on_click(move |ev, window, cx| on_click(ev, window, cx))
		})
		.when(!enabled, |el| el.opacity(0.42))
		.child(label)
}

pub fn status_pill(
	label: impl Into<SharedString>,
	tone: StatusTone,
	show_dot: bool,
) -> Div {
	status_pill_inner(label.into(), tone, show_dot)
}

fn status_pill_inner(label: SharedString, tone: StatusTone, show_dot: bool) -> Div {
	let c = tone.colors();
	div()
		.px(px(9.0))
		.py(px(3.0))
		.rounded_full()
		.bg(c.bg)
		.text_color(c.fg)
		.text_xs()
		.font_weight(FontWeight::MEDIUM)
		.flex()
		.items_center()
		.gap(px(6.0))
		.flex_shrink_0()
		.when(show_dot, |el| {
			el.child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(c.dot))
		})
		.child(label)
}

pub fn sidebar_nav_item(
	id: impl Into<ElementId>,
	label: impl Into<SharedString>,
	trailing_badge: Option<(SharedString, StatusTone)>,
	shortcut: Option<&'static str>,
	active: bool,
	on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
	sidebar_nav_item_inner(
		id.into(),
		label.into(),
		trailing_badge,
		shortcut,
		active,
		Box::new(on_click),
	)
}

fn sidebar_nav_item_inner(
	id: ElementId,
	label: SharedString,
	trailing_badge: Option<(SharedString, StatusTone)>,
	shortcut: Option<&'static str>,
	active: bool,
	on_click: ClickHandler,
) -> Stateful<Div> {
	let mut row = div()
		.id(id)
		.w_full()
		.h(px(34.0))
		.px_3()
		.rounded_lg()
		.flex()
		.items_center()
		.justify_between()
		.gap_2()
		.text_sm()
		.cursor_pointer()
		.when(active, |el| {
			el.bg(theme::bg_elevated())
				.text_color(theme::text_primary())
				.font_weight(FontWeight::MEDIUM)
		})
		.when(!active, |el| {
			el.text_color(theme::text_secondary())
				.hover(|s| s.bg(theme::bg_hover()).text_color(theme::text_primary()))
		})
		.on_click(move |ev, window, cx| on_click(ev, window, cx))
		.child(
			div()
				.min_w(px(0.0))
				.overflow_hidden()
				.whitespace_nowrap()
				.text_ellipsis()
				.child(label),
		);

	if let Some((badge_text, tone)) = trailing_badge {
		let c = tone.colors();
		row = row.child(
			div()
				.px(px(7.0))
				.py(px(1.0))
				.rounded_full()
				.bg(c.bg)
				.text_color(c.fg)
				.text_xs()
				.font_weight(FontWeight::MEDIUM)
				.child(badge_text),
		);
	} else if let Some(sc) = shortcut {
		row = row.child(div().text_xs().text_color(theme::text_muted()).child(sc));
	}

	row
}

pub fn segmented_tab(
	id: impl Into<ElementId>,
	label: impl Into<SharedString>,
	active: bool,
	on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
	segmented_tab_inner(id.into(), label.into(), active, Box::new(on_click))
}

fn segmented_tab_inner(
	id: ElementId,
	label: SharedString,
	active: bool,
	on_click: ClickHandler,
) -> Stateful<Div> {
	div()
		.id(id)
		.px(px(10.0))
		.py(px(4.0))
		.rounded_md()
		.text_xs()
		.cursor_pointer()
		.when(active, |el| {
			el.bg(theme::bg_elevated())
				.text_color(theme::text_primary())
				.font_weight(FontWeight::MEDIUM)
		})
		.when(!active, |el| {
			el.text_color(theme::text_muted())
				.hover(|s| s.text_color(theme::text_secondary()))
		})
		.on_click(move |ev, window, cx| on_click(ev, window, cx))
		.child(label)
}

pub fn option_pill(
	id: impl Into<ElementId>,
	label: impl Into<SharedString>,
	active: bool,
	on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
	option_pill_inner(id.into(), label.into(), active, Box::new(on_click))
}

fn option_pill_inner(
	id: ElementId,
	label: SharedString,
	active: bool,
	on_click: ClickHandler,
) -> Stateful<Div> {
	div()
		.id(id)
		.px_3()
		.py(px(6.0))
		.rounded_lg()
		.border_1()
		.text_xs()
		.cursor_pointer()
		.flex()
		.items_center()
		.justify_center()
		.flex_shrink_0()
		.when(active, |el| {
			el.bg(theme::primary_container())
				.border_color(theme::primary_container_border())
				.text_color(theme::on_primary_container())
				.font_weight(FontWeight::SEMIBOLD)
		})
		.when(!active, |el| {
			el.bg(theme::bg_elevated())
				.border_color(theme::border_subtle())
				.text_color(theme::text_secondary())
				.font_weight(FontWeight::MEDIUM)
				.hover(|s| {
					s.bg(theme::bg_hover())
						.border_color(theme::border_strong())
						.text_color(theme::text_primary())
				})
		})
		.on_click(move |ev, window, cx| on_click(ev, window, cx))
		.child(label)
}

pub fn section_label(title: impl Into<SharedString>) -> Div {
	section_label_inner(title.into())
}

fn section_label_inner(title: SharedString) -> Div {
	div()
		.text_xs()
		.font_weight(FontWeight::SEMIBOLD)
		.text_color(theme::text_muted())
		.child(title)
}

pub fn modal_shell(
	header: ModalHeader,
	body: AnyElement,
	on_backdrop_close: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
	on_close_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
	modal_shell_inner(
		header,
		body,
		Box::new(on_backdrop_close),
		Box::new(on_close_click),
	)
}

fn modal_shell_inner(
	header: ModalHeader,
	body: AnyElement,
	on_backdrop_close: MouseDownHandler,
	on_close_click: ClickHandler,
) -> AnyElement {
	let backdrop_id = SharedString::from(format!("modal-backdrop-{}", header.id));
	let card_id = SharedString::from(format!("modal-card-{}", header.id));
	let close_btn_id = SharedString::from(format!("btn-close-{}", header.id));

	let mut title_block = div()
		.flex_1()
		.min_w(px(0.0))
		.flex()
		.flex_col()
		.gap(px(2.0))
		.child(
			div()
				.text_base()
				.font_weight(FontWeight::SEMIBOLD)
				.text_color(theme::text_primary())
				.child(header.title),
		);
	if let Some(sub) = header.subtitle {
		title_block = title_block.child(
			div()
				.text_xs()
				.text_color(theme::text_muted())
				.child(sub),
		);
	}

	let mut actions_row = div().flex_shrink_0().flex().items_center().gap_2();
	for action in header.actions {
		actions_row = actions_row.child(action);
	}
	actions_row = actions_row.child(action_button_inner(
		close_btn_id.into(),
		header.close_label.into(),
		ButtonVariant::Ghost,
		true,
		on_close_click,
	));

	div()
		.id(backdrop_id)
		.absolute()
		.inset_0()
		.bg(theme::modal_backdrop())
		.flex()
		.items_center()
		.justify_center()
		.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
			on_backdrop_close(ev, window, cx);
		})
		.child(
			div()
				.id(card_id)
				.w(px(header.width_px))
				.rounded_2xl()
				.bg(theme::bg_card())
				.border_1()
				.border_color(theme::border_default())
				.flex()
				.flex_col()
				.on_mouse_down(MouseButton::Left, |_, _, cx| {
					cx.stop_propagation();
				})
				.child(
					div()
						.w_full()
						.px_5()
						.py_4()
						.border_b_1()
						.border_color(theme::border_subtle())
						.flex()
						.flex_wrap()
						.items_center()
						.justify_between()
						.gap_3()
						.child(title_block)
						.child(actions_row),
				)
				.child(body),
		)
		.into_any_element()
}
