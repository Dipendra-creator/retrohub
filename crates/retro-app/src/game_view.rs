//! In-game screen: the viewport, FPS overlay and the pause menu.

use crate::app::*;
use crate::theme::*;
use crate::viewport::game_viewport;
use crate::widgets::*;
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::time::SystemTime;

impl RetroHub {
    pub fn render_game(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let show_fps = self.config.video.show_fps;
        let muted = self.config.audio.muted;
        let Some(g) = &self.game else {
            return div().size_full();
        };
        let stats = g.session.stats.clone();
        let fps = stats.fps();
        let ff = g.fast_forward;
        let menu_open = g.menu_open;
        let waiting = self.viewport.borrow().image.is_none();
        let title = g.title.clone();

        let mut root = div().size_full().relative().bg(c(0x000000)).child(game_viewport(self.viewport.clone()));

        if waiting && !menu_open {
            root = root.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .child(div().text_lg().text_color(c(TEXT)).child(format!("Starting {title}…")))
                    .child(div().text_sm().text_color(c(TEXT_FAINT)).child(self.core_display_name(&g.core_id))),
            );
        }

        if show_fps || ff || muted {
            let mut bar = div().absolute().top_2().left_2().flex().gap_1();
            if show_fps {
                let info = g.info.as_ref();
                let res = info.map(|i| format!(" · {}×{}", i.base_size.0, i.base_size.1)).unwrap_or_default();
                bar = bar.child(osd(format!("{fps:.1} FPS{res} · audio {:.0} ms", stats.audio_ms())));
            }
            if ff {
                bar = bar.child(osd("▶▶ 2×".into()));
            }
            if muted {
                bar = bar.child(osd("Muted".into()));
            }
            root = root.child(bar);
        }

        if menu_open {
            root = root.child(self.render_pause_menu(cx));
        }
        root
    }

    fn render_pause_menu(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let Some(g) = &self.game else {
            return div().into_any_element();
        };
        let page = g.page;
        let header = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child(g.title.clone()))
            .child(div().text_xs().text_color(c(TEXT_FAINT)).child(format!(
                "{} · {} · slot {}",
                g.system.name(),
                g.core_name,
                g.slot
            )));

        let (content, width, hint): (AnyElement, f32, &str) = match page {
            PausePage::Main => {
                (self.render_menu_main(cx).into_any_element(), 380.0, "↑↓ select · Enter confirm · Esc resume")
            }
            PausePage::Save | PausePage::Load => {
                (self.render_slots(cx).into_any_element(), 780.0, "Arrows select · Enter confirm · Esc back")
            }
            PausePage::Options => (
                self.render_options(cx).into_any_element(),
                620.0,
                "↑↓ select · ←→ change · Esc back · some options apply after restarting the game",
            ),
        };

        div()
            .id("pause-backdrop")
            .absolute()
            .inset_0()
            .bg(ca(0x05060a, 0.72))
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .child(
                div()
                    .w(px(width))
                    .max_w(relative(0.94))
                    .max_h(relative(0.92))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .p_5()
                    .rounded(r_xl())
                    .bg(ca(PANEL, 0.97))
                    .border_1()
                    .border_color(c(BORDER))
                    .shadow_lg()
                    .child(header)
                    .child(content)
                    .child(div().text_xs().text_color(c(TEXT_FAINT)).child(hint)),
            )
            .into_any_element()
    }

    fn render_menu_main(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let g = self.game.as_ref().expect("game running");
        let mut list = div().flex().flex_col().gap_1();
        for (i, item) in g.menu_items().into_iter().enumerate() {
            let active = i == g.index;
            let shortcut = match item {
                PauseItem::Resume => Some(hotkey(&self.config.hotkeys.pause_menu).label()),
                PauseItem::SaveState => Some(hotkey(&self.config.hotkeys.save_state).label()),
                PauseItem::LoadState => Some(hotkey(&self.config.hotkeys.load_state).label()),
                PauseItem::Reset => Some(hotkey(&self.config.hotkeys.reset).label()),
                PauseItem::Screenshot => Some(hotkey(&self.config.hotkeys.screenshot).label()),
                _ => None,
            };
            list = list.child(
                div()
                    .id(("menu", i))
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .py_2()
                    .rounded(r_md())
                    .cursor_pointer()
                    .when(active, |d| d.bg(c(ACCENT)).text_color(c(ON_ACCENT)))
                    .when(!active, |d| d.hover(|s| s.bg(c(PANEL_2))))
                    .when(item == PauseItem::Quit, |d| d.when(!active, |d| d.text_color(c(BAD))))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if let Some(g) = &mut this.game {
                            g.index = i;
                        }
                        this.activate_menu_item(item, window, cx);
                    }))
                    .child(div().text_sm().child(item.label()))
                    .when_some(shortcut, |d, s| d.child(kbd(s))),
            );
        }
        list
    }

    fn render_slots(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let (states_dir, index, saving, current) = {
            let g = self.game.as_ref().expect("game running");
            (g.states_dir.clone(), g.index, g.page == PausePage::Save, g.slot)
        };
        let mut grid = div().flex().flex_wrap().gap_3();
        for i in 0..SLOT_COUNT as usize {
            let slot = i as u8 + 1;
            let state = states_dir.join(format!("slot{slot}.state"));
            let thumb = states_dir.join(format!("slot{slot}.png"));
            let exists = state.exists();
            let when = std::fs::metadata(&state).and_then(|m| m.modified()).ok().map(ago);
            let image = if exists { self.images.get(&thumb) } else { None };
            let active = i == index;
            grid = grid.child(
                div()
                    .id(("slot", i))
                    .w(px(136.))
                    .flex()
                    .flex_col()
                    .rounded(r_lg())
                    .overflow_hidden()
                    .bg(c(CARD))
                    .border_2()
                    .border_color(if active { c(ACCENT) } else { ca(0, 0.0) })
                    .cursor_pointer()
                    .hover(|s| s.border_color(ca(ACCENT, 0.6)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(g) = &mut this.game {
                            g.index = i;
                        }
                        this.slot_action(slot, cx);
                    }))
                    .child(
                        div().w_full().h(px(102.)).bg(c(0x0b0c10)).flex().items_center().justify_center().child(
                            match image {
                                Some(data) => img(ImageSource::Render(data))
                                    .size_full()
                                    .object_fit(ObjectFit::Contain)
                                    .into_any_element(),
                                None => div()
                                    .text_xs()
                                    .text_color(c(TEXT_FAINT))
                                    .child(if exists { "no preview" } else { "empty" })
                                    .into_any_element(),
                            },
                        ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px_2()
                            .py(px(5.))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(format!("Slot {slot}{}", if slot == current { " •" } else { "" })),
                            )
                            .child(div().text_xs().text_color(c(TEXT_FAINT)).child(when.unwrap_or_default())),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().text_sm().text_color(c(TEXT_DIM)).child(if saving {
                "Save state — pick a slot"
            } else {
                "Load state — pick a slot"
            }))
            .child(grid)
    }

    fn render_options(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let g = self.game.as_ref().expect("game running");
        let opts = g.visible_options();
        if opts.is_empty() {
            return div()
                .text_sm()
                .text_color(c(TEXT_DIM))
                .child("This core has no options (or they have not been reported yet).");
        }
        let index = g.index.min(opts.len() - 1);
        let info = opts[index].0.info.clone();
        let mut list = div().flex().flex_col();
        for (i, (def, value)) in opts.iter().enumerate() {
            let active = i == index;
            let label = def
                .values
                .iter()
                .find(|(v, _)| v == value)
                .map(|(v, l)| if l.is_empty() { v.clone() } else { l.clone() })
                .unwrap_or_else(|| value.clone());
            list = list.child(
                div()
                    .id(("opt", i))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .px_3()
                    .py(px(6.))
                    .rounded(r_md())
                    .cursor_pointer()
                    .when(active, |d| d.bg(c(PANEL_2)))
                    .hover(|s| s.bg(c(PANEL_2)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(g) = &mut this.game {
                            g.index = i;
                        }
                        this.cycle_option(Some(i), 1);
                        cx.notify();
                    }))
                    .child(div().flex_1().text_sm().truncate().child(def.desc.clone()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_sm()
                            .text_color(c(if active { ACCENT_HOVER } else { TEXT_DIM }))
                            .child("‹")
                            .child(div().max_w(px(220.)).truncate().child(label))
                            .child("›"),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().id("options-scroll").max_h(px(380.)).overflow_y_scroll().child(list))
            .when(!info.is_empty(), |d| d.child(div().text_xs().text_color(c(TEXT_FAINT)).child(info)))
    }
}

fn osd(text: String) -> Div {
    div().px_2().py(px(2.)).rounded(px(4.)).bg(ca(0x000000, 0.65)).text_xs().text_color(c(0xffffff)).child(text)
}

fn ago(t: SystemTime) -> String {
    let secs = SystemTime::now().duration_since(t).map(|d| d.as_secs()).unwrap_or(0);
    match secs {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", secs / 60),
        3600..=86_399 => format!("{} h ago", secs / 3600),
        _ => format!("{} d ago", secs / 86_400),
    }
}
