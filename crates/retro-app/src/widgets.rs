//! Small reusable UI pieces built from plain GPUI elements.

use crate::theme::*;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    /// The main call to action ("Play", "Open Game").
    Hot,
    Secondary,
    Ghost,
    Danger,
    /// Translucent white, for use on artwork and banners.
    Glass,
}

/// Text colour that reads on `bg`.
pub fn text_on(bg: u32) -> u32 {
    if luminance(bg) > 0.55 {
        0x14161f
    } else {
        0xffffff
    }
}

/// A text button (pill shaped).
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: Kind,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap_1()
        .px(px(14.))
        .h(px(32.))
        .rounded(r_md())
        .border_1()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .on_click(on_click)
        .child(label.into());
    match kind {
        Kind::Primary => base
            .bg(c(ACCENT))
            .border_color(c(ACCENT))
            .text_color(c(ON_ACCENT))
            .shadow(glow(ACCENT, 0.35, 14.0, 0.0))
            .hover(|s| s.bg(c(ACCENT_HOVER))),
        Kind::Hot => base
            .bg(gradient(90.0, HOT, mix(HOT, ACCENT, 0.35)))
            .border_color(ca(HOT, 0.0))
            .text_color(c(text_on(resolve(HOT))))
            .font_weight(FontWeight::SEMIBOLD)
            .shadow(glow(HOT, 0.4, 16.0, 0.0))
            .hover(|s| s.bg(c(lighten(HOT, 0.1)))),
        Kind::Secondary => {
            base.bg(c(PANEL_2)).border_color(c(BORDER)).text_color(c(TEXT)).hover(|s| s.bg(c(CARD_HOVER)))
        }
        Kind::Ghost => base
            .bg(ca(PANEL_2, 0.0))
            .border_color(ca(BORDER, 0.0))
            .text_color(c(TEXT_DIM))
            .hover(|s| s.bg(c(PANEL_2)).text_color(c(TEXT))),
        Kind::Danger => {
            base.bg(ca(BAD, 0.14)).border_color(ca(BAD, 0.35)).text_color(c(BAD)).hover(|s| s.bg(ca(BAD, 0.24)))
        }
        Kind::Glass => base
            .bg(ca(0xffffff, 0.14))
            .border_color(ca(0xffffff, 0.22))
            .text_color(c(0xffffff))
            .hover(|s| s.bg(ca(0xffffff, 0.24))),
    }
}

/// A square button with a single glyph.
pub fn icon_button(
    id: impl Into<ElementId>,
    glyph: &'static str,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .size(px(34.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(r_md())
        .border_1()
        .cursor_pointer()
        .text_base()
        .when(active, |d| d.bg(ca(ACCENT, 0.18)).border_color(ca(ACCENT, 0.5)).text_color(c(ACCENT)))
        .when(!active, |d| {
            d.bg(c(PANEL_2))
                .border_color(c(BORDER))
                .text_color(c(TEXT_DIM))
                .hover(|s| s.bg(c(CARD_HOVER)).text_color(c(TEXT)))
        })
        .on_click(on_click)
        .child(glyph)
}

/// Switch.
pub fn toggle(
    id: impl Into<ElementId>,
    on: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .w(px(42.))
        .h(px(24.))
        .rounded_full()
        .p(px(3.))
        .flex()
        .when(on, |d| d.justify_end().bg(c(ACCENT)).shadow(glow(ACCENT, 0.4, 10.0, 0.0)))
        .when(!on, |d| d.bg(c(mix(PANEL_2, TEXT_FAINT, 0.35))))
        .cursor_pointer()
        .on_click(on_click)
        .child(div().size(px(18.)).rounded_full().bg(c(0xffffff)).shadow_md())
}

/// Callback of a [`segmented`] control: receives the chosen index.
pub type SelectFn = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A row of mutually exclusive pills.
pub fn segmented(id: &str, labels: &[&str], selected: usize, on_select: SelectFn) -> Div {
    let mut row = div()
        .flex()
        .flex_wrap()
        .gap(px(3.))
        .p(px(3.))
        .rounded(r_lg())
        .bg(c(PANEL_2))
        .border_1()
        .border_color(c(BORDER));
    for (i, label) in labels.iter().enumerate() {
        let f = on_select.clone();
        let active = i == selected;
        row = row.child(
            div()
                .id(SharedString::from(format!("{id}-{i}")))
                .px_3()
                .py(px(5.))
                .rounded(r_md())
                .text_sm()
                .cursor_pointer()
                .when(active, |d| {
                    d.bg(c(ACCENT))
                        .text_color(c(ON_ACCENT))
                        .font_weight(FontWeight::MEDIUM)
                        .shadow(glow(ACCENT, 0.3, 10.0, 0.0))
                })
                .when(!active, |d| d.text_color(c(TEXT_DIM)).hover(|s| s.bg(c(CARD_HOVER)).text_color(c(TEXT))))
                .on_click(move |_, w, cx| f(i, w, cx))
                .child(label.to_string()),
        );
    }
    row
}

/// "− value +" stepper.
pub fn stepper(
    id: &str,
    value: impl Into<SharedString>,
    on_minus: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_plus: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let small = |id: String, label: &'static str| {
        div()
            .id(SharedString::from(id))
            .size(px(30.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(r_md())
            .bg(c(PANEL_2))
            .border_1()
            .border_color(c(BORDER))
            .text_color(c(TEXT))
            .cursor_pointer()
            .hover(|s| s.bg(c(CARD_HOVER)))
            .child(label)
    };
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(small(format!("{id}-minus"), "−").on_click(on_minus))
        .child(div().min_w(px(64.)).flex().justify_center().text_sm().text_color(c(TEXT)).child(value.into()))
        .child(small(format!("{id}-plus"), "+").on_click(on_plus))
}

/// Callback of a [`slider`]: receives the new value, 0..1.
pub type SlideFn = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// A horizontal slider over a background (`track`, e.g. a gradient). Click or
/// drag to set the value.
pub fn slider(id: impl Into<ElementId>, value: f32, track: Div, on_change: SlideFn) -> Stateful<Div> {
    let bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
    let at = {
        let bounds = bounds.clone();
        move |pos: Point<Pixels>| -> Option<f32> {
            let b = bounds.get()?;
            let w = f32::from(b.size.width).max(1.0);
            Some(((f32::from(pos.x) - f32::from(b.origin.x)) / w).clamp(0.0, 1.0))
        }
    };
    let (at1, at2) = (at.clone(), at);
    let (f1, f2) = (on_change.clone(), on_change);
    let v = value.clamp(0.0, 1.0);
    div()
        .id(id)
        .relative()
        .h(px(22.))
        .w_full()
        .flex()
        .items_center()
        .cursor_pointer()
        .child(canvas(move |b, _, _| bounds.set(Some(b)), |_, _, _, _| {}).absolute().inset_0())
        .child(track.w_full().h(px(12.)).rounded_full().overflow_hidden().border_1().border_color(ca(0x000000, 0.25)))
        .child(
            div()
                .absolute()
                .top(px(1.))
                .left(relative(v))
                .ml(px(-10.))
                .size(px(20.))
                .rounded_full()
                .bg(c(0xffffff))
                .border_2()
                .border_color(ca(0x000000, 0.35))
                .shadow_md(),
        )
        .on_mouse_down(MouseButton::Left, move |e, w, cx| {
            if let Some(v) = at1(e.position) {
                f1(v, w, cx);
            }
        })
        .on_mouse_move(move |e, w, cx| {
            if e.pressed_button == Some(MouseButton::Left) {
                if let Some(v) = at2(e.position) {
                    f2(v, w, cx);
                }
            }
        })
}

/// A labelled settings row with a control on the right.
pub fn setting_row(title: impl Into<SharedString>, desc: Option<&str>, control: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .py_3()
        .border_b_1()
        .border_color(ca(BORDER, 0.7))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .flex_1()
                .child(div().text_sm().text_color(c(TEXT)).child(title.into()))
                .when_some(desc, |d, desc| d.child(div().text_xs().text_color(c(TEXT_FAINT)).child(desc.to_string()))),
        )
        .child(control)
}

pub fn section_title(title: impl Into<SharedString>) -> Div {
    div().pt_6().pb_1().text_xs().font_weight(FontWeight::BOLD).text_color(c(ACCENT)).child(title.into().to_uppercase())
}

/// A small rounded label.
pub fn chip(text: impl Into<SharedString>, color: u32) -> Div {
    div()
        .flex_none()
        .px_2()
        .py(px(2.))
        .rounded_full()
        .bg(ca(color, 0.16))
        .border_1()
        .border_color(ca(color, 0.3))
        .text_color(c(color))
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

/// Keyboard-key style label.
pub fn kbd(text: impl Into<SharedString>) -> Div {
    div()
        .px(px(6.))
        .py(px(1.))
        .rounded(r_sm())
        .border_1()
        .border_color(c(BORDER))
        .bg(c(PANEL_2))
        .text_xs()
        .text_color(c(TEXT))
        .child(text.into())
}

/// A raised, rounded block (settings groups, details panel sections).
pub fn panel() -> Div {
    div().rounded(r_lg()).bg(c(PANEL)).border_1().border_color(ca(BORDER, 0.8))
}

/// "3 days ago" style label for a unix timestamp.
pub fn ago(unix: u64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(unix);
    let s = now.saturating_sub(unix);
    let plural = |n: u64, unit: &str| format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" });
    match s {
        0..60 => "just now".into(),
        60..3600 => plural(s / 60, "minute"),
        3600..86_400 => plural(s / 3600, "hour"),
        86_400..2_592_000 => plural(s / 86_400, "day"),
        2_592_000..31_536_000 => plural(s / 2_592_000, "month"),
        _ => plural(s / 31_536_000, "year"),
    }
}

/// Up to three initials of a title, for games without cover art.
pub fn initials(title: &str) -> String {
    let words: Vec<&str> = title
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !matches!(w.to_ascii_lowercase().as_str(), "the" | "of" | "a" | "and"))
        .collect();
    let mut s: String = words.iter().take(3).filter_map(|w| w.chars().next()).collect();
    if s.is_empty() {
        s = title.chars().take(2).collect();
    }
    s.to_uppercase()
}
