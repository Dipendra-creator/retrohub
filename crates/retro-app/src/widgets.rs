//! Small reusable UI pieces built from plain GPUI elements.

use crate::theme::*;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

/// A text button.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: Kind,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (bg, hover, fg, border) = match kind {
        Kind::Primary => (ACCENT, ACCENT_HOVER, 0xffffff, ACCENT),
        Kind::Secondary => (PANEL_2, CARD_HOVER, TEXT, BORDER),
        Kind::Ghost => (PANEL, PANEL_2, TEXT_DIM, PANEL),
        Kind::Danger => (0x3a1f26, 0x4a2630, BAD, 0x5a2d38),
    };
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap_1()
        .px_3()
        .h(px(30.))
        .rounded_md()
        .border_1()
        .border_color(c(border))
        .bg(c(bg))
        .text_color(c(fg))
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .hover(move |s| s.bg(c(hover)))
        .on_click(on_click)
        .child(label.into())
}

/// iOS-style switch.
pub fn toggle(
    id: impl Into<ElementId>,
    on: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .w(px(40.))
        .h(px(22.))
        .rounded_full()
        .p(px(2.))
        .flex()
        .when(on, |d| d.justify_end())
        .bg(c(if on { ACCENT } else { 0x3a4055 }))
        .cursor_pointer()
        .on_click(on_click)
        .child(div().size(px(18.)).rounded_full().bg(c(0xffffff)))
}

/// Callback of a [`segmented`] control: receives the chosen index.
pub type SelectFn = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A row of mutually exclusive options.
pub fn segmented(id: &str, labels: &[&str], selected: usize, on_select: SelectFn) -> Div {
    let mut row =
        div().flex().flex_wrap().gap(px(2.)).p(px(2.)).rounded_md().bg(c(PANEL_2)).border_1().border_color(c(BORDER));
    for (i, label) in labels.iter().enumerate() {
        let f = on_select.clone();
        let active = i == selected;
        row = row.child(
            div()
                .id(SharedString::from(format!("{id}-{i}")))
                .px_3()
                .py(px(5.))
                .rounded(px(5.))
                .text_sm()
                .cursor_pointer()
                .when(active, |d| d.bg(c(ACCENT)).text_color(c(0xffffff)))
                .when(!active, |d| d.text_color(c(TEXT_DIM)).hover(|s| s.bg(c(CARD_HOVER))))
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
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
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

/// A labelled settings row with a control on the right.
pub fn setting_row(title: impl Into<SharedString>, desc: Option<&str>, control: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .py_3()
        .border_b_1()
        .border_color(c(BORDER))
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
    div()
        .pt_5()
        .pb_1()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(TEXT_FAINT))
        .child(title.into().to_uppercase())
}

/// A small rounded label.
pub fn chip(text: impl Into<SharedString>, color: u32) -> Div {
    div()
        .px_2()
        .py(px(1.))
        .rounded(px(4.))
        .bg(ca(color, 0.18))
        .text_color(c(color))
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .child(text.into())
}

/// Keyboard-key style label.
pub fn kbd(text: impl Into<SharedString>) -> Div {
    div()
        .px(px(6.))
        .py(px(1.))
        .rounded(px(4.))
        .border_1()
        .border_color(c(BORDER))
        .bg(c(PANEL_2))
        .text_xs()
        .text_color(c(TEXT))
        .child(text.into())
}
