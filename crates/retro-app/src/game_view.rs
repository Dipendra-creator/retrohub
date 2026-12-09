//! In-game screen: the viewport, FPS overlay and the pause menu.

use crate::app::*;
use crate::theme::*;
use crate::viewport::game_viewport;
use crate::widgets::*;
use gpui_kit::prelude::*;
use gpui_kit::*;
use retro_common::config::RetroButton;
use retro_common::mods::ModKind;
use retro_common::system::SystemId;
use std::sync::atomic::Ordering;
use std::time::SystemTime;

/// How long the controls card stays up after a game appears.
const CONTROLS_CARD_SECS: f32 = 10.0;

impl RetroHub {
    pub fn render_game(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let show_fps = self.config.video.show_fps;
        let muted = self.config.audio.muted;
        if self.viewport.borrow().image.is_some() {
            if let Some(g) = self.game.as_mut().filter(|g| g.shown_at.is_none()) {
                g.shown_at = Some(std::time::Instant::now());
            }
        }
        let Some(g) = &self.game else {
            return div().size_full();
        };
        let stats = g.session.stats.clone();
        let fps = stats.fps();
        let ff = g.fast_forward;
        let speed = g.speed;
        let menu_open = g.menu_open;
        let waiting = self.viewport.borrow().image.is_none();
        let title = g.title.clone();
        let system = g.system;
        let card_visible = g.shown_at.is_none_or(|t| t.elapsed().as_secs_f32() < CONTROLS_CARD_SECS);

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

        if show_fps || ff || muted || speed != 1.0 {
            let mut bar = div().absolute().top_2().left_2().flex().gap_1();
            if show_fps {
                let info = g.info.as_ref();
                let res = info.map(|i| format!(" · {}×{}", i.base_size.0, i.base_size.1)).unwrap_or_default();
                bar = bar.child(osd(format!("{fps:.1} FPS{res} · audio {:.0} ms", stats.audio_ms())));
            }
            if speed != 1.0 {
                bar = bar.child(osd(format!("Speed {}", retro_core::speed_label(speed))));
            }
            if ff {
                bar = bar.child(osd("▶▶ 2×".into()));
            }
            if muted {
                bar = bar.child(osd("Muted".into()));
            }
            root = root.child(bar);
        }

        // Which key is which button, for a few seconds after the game appears.
        if !waiting && !menu_open && card_visible {
            root = root.child(
                div().absolute().bottom(px(28.)).left_0().right_0().flex().justify_center().px_6().child(
                    div()
                        .max_w(px(860.))
                        .px_4()
                        .py(px(10.))
                        .rounded(r_xl())
                        .bg(ca(0x0b0d14, 0.82))
                        .border_1()
                        .border_color(ca(0xffffff, 0.12))
                        .shadow_lg()
                        .child(self.controls_bar(system, true)),
                ),
            );
        }

        if menu_open {
            root = root.child(self.render_pause_menu(cx));
        }
        root
    }

    /// Keyboard keys for the console's buttons (named the console's way, e.g. ✕ ○ □ △).
    pub fn controls(&self, system: SystemId) -> Vec<(String, String)> {
        let kb = &self.config.input.keyboard;
        let key =
            |b: RetroButton| kb.get(b.key()).map(|k| crate::settings_view::key_label(k)).unwrap_or_else(|| "–".into());
        let dirs = [RetroButton::Up, RetroButton::Down, RetroButton::Left, RetroButton::Right].map(key).concat();
        let mut out = vec![(dirs, "Move".to_string())];
        for (b, name) in system.buttons() {
            out.push((key(b), name.to_string()));
        }
        out.push((key(RetroButton::Start), "Start".into()));
        let arcade = matches!(system, SystemId::Arcade | SystemId::NeoGeo);
        out.push((key(RetroButton::Select), if arcade { "Coin" } else { "Select" }.into()));
        out.push((hotkey(&self.config.hotkeys.pause_menu).label(), "Menu".into()));
        out
    }

    fn controls_bar(&self, system: SystemId, overlay: bool) -> Div {
        let mut row = div().flex().flex_wrap().items_center().justify_center().gap_x_4().gap_y_2();
        if overlay {
            row = row.child(div().text_xs().font_weight(FontWeight::BOLD).text_color(c(ACCENT)).child("CONTROLS"));
        }
        for (key, name) in self.controls(system) {
            row =
                row.child(div().flex().items_center().gap_1().child(kbd(key)).child(
                    div().text_xs().text_color(if overlay { ca(0xffffff, 0.85) } else { c(TEXT_DIM) }).child(name),
                ));
        }
        if overlay && !self.pads.is_empty() {
            row = row.child(div().text_xs().text_color(ca(0xffffff, 0.6)).child("· or your controller"));
        }
        row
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
                (self.render_menu_main(cx).into_any_element(), 440.0, "↑↓ select · Enter confirm · Esc resume")
            }
            PausePage::Save | PausePage::Load => {
                (self.render_slots(cx).into_any_element(), 780.0, "Arrows select · Enter confirm · Esc back")
            }
            PausePage::Mods => (
                self.render_mods(cx).into_any_element(),
                660.0,
                "↑↓ select · Enter switch / apply · ←→ pick an option · Esc back",
            ),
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
                    // Lets a long page (mods, options) shrink to fit and scroll.
                    .child(div().flex().flex_col().min_h(px(0.)).child(content))
                    .child(div().text_xs().text_color(c(TEXT_FAINT)).child(hint)),
            )
            .into_any_element()
    }

    fn render_menu_main(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let system = self.game.as_ref().expect("game running").system;
        let controls = self.controls_bar(system, false);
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
                PauseItem::Mods => Some(hotkey(&self.config.hotkeys.mods_menu).label()),
                _ => None,
            };
            let badge = match item {
                PauseItem::Mods if g.mods_active() > 0 => Some(format!("{} on", g.mods_active())),
                _ => None,
            };
            // Game speed: ◀ 1× ▶ (the arrows, Left / Right or the [ ] keys change it).
            let speed = (item == PauseItem::Speed).then(|| {
                let arrow = |id: &'static str, glyph: &'static str, steps: i32| {
                    div()
                        .id(id)
                        .px_2()
                        .rounded(r_md())
                        .cursor_pointer()
                        .hover(|s| s.bg(c(PANEL_2)).text_color(c(TEXT)))
                        .child(glyph)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.step_speed(steps);
                            cx.notify();
                        }))
                };
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_sm()
                    .child(arrow("speed-down", "◀", -1))
                    .child(div().min_w(px(44.)).flex().justify_center().child(retro_core::speed_label(g.speed)))
                    .child(arrow("speed-up", "▶", 1))
            });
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
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().text_sm().child(item.label()))
                            .when_some(badge, |d, b| d.child(chip(b, if active { ON_ACCENT } else { GOOD }))),
                    )
                    .when_some(shortcut, |d, s| d.child(kbd(s)))
                    .when_some(speed, |d, s| d.child(s)),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(list)
            .child(div().pt_3().border_t_1().border_color(c(BORDER)).child(controls))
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

    fn render_mods(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let g = self.game.as_ref().expect("game running");
        let Some(pack) = g.mods.as_ref() else {
            return div().text_sm().text_color(c(TEXT_DIM)).child("There are no mods for this game.");
        };
        let no_ram = g.session.stats.ram_size.load(Ordering::Relaxed) == 0;
        let watch = g.session.stats.ram_watch.lock().clone();
        let rows = g.mod_rows();
        let index = g.index.min(rows.len().saturating_sub(1));
        let active_count = g.mods_active();

        // Live values from the game's memory.
        let mut stats = div().flex().gap_2();
        for (label, value) in pack.format_watches(&watch) {
            stats = stats.child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .px_3()
                    .py_2()
                    .rounded(r_md())
                    .bg(c(PANEL_2))
                    .border_1()
                    .border_color(ca(BORDER, 0.7))
                    .child(div().text_xs().text_color(c(TEXT_FAINT)).child(label))
                    .child(div().text_base().font_weight(FontWeight::SEMIBOLD).truncate().child(value)),
            );
        }

        let mut list = div().flex().flex_col().gap(px(2.));
        let mut category = None;
        for (i, m) in rows.iter().enumerate() {
            if category != Some(&m.category) {
                category = Some(&m.category);
                list = list.child(
                    div()
                        .pt(px(if i == 0 { 2. } else { 12. }))
                        .pb_1()
                        .px_3()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(ACCENT))
                        .child(m.category.to_uppercase()),
                );
            }
            let selected = i == index;
            let on = match m.kind {
                ModKind::Toggle | ModKind::Combos => g.mod_state.on.contains(&m.id),
                _ => false,
            };
            let picked = g.mod_state.picked.get(&m.id).copied();
            let pending = g.mod_pending.get(&m.id).copied().or(picked).unwrap_or(0);

            let control: AnyElement = match m.kind {
                ModKind::Toggle | ModKind::Combos => toggle(
                    ("mod-toggle", i),
                    on,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(g) = &mut this.game {
                            g.index = i;
                        }
                        this.activate_mod(Some(i), None);
                        cx.notify();
                    }),
                )
                .into_any_element(),
                ModKind::Action => button(
                    ("mod-go", i),
                    "Apply",
                    Kind::Secondary,
                    cx.listener(move |this, _, _, cx| {
                        if let Some(g) = &mut this.game {
                            g.index = i;
                        }
                        this.activate_mod(Some(i), None);
                        cx.notify();
                    }),
                )
                .into_any_element(),
                ModKind::Choice if m.options.len() <= 4 => {
                    let mut pills = div().flex().flex_none().gap_1().p(px(3.)).rounded_full().bg(c(PANEL_2));
                    for (o, opt) in m.options.iter().enumerate() {
                        let is_picked = picked == Some(o);
                        let is_pending = selected && pending == o && !is_picked;
                        pills = pills.child(
                            div()
                                .id(SharedString::from(format!("mod-{i}-opt-{o}")))
                                .px_3()
                                .py(px(3.))
                                .rounded_full()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .cursor_pointer()
                                .when(is_picked, |d| d.bg(c(ACCENT)).text_color(c(ON_ACCENT)))
                                .when(is_pending, |d| d.bg(ca(ACCENT, 0.2)).text_color(c(TEXT)))
                                .when(!is_picked && !is_pending, |d| {
                                    d.text_color(c(TEXT_DIM)).hover(|s| s.bg(c(CARD_HOVER)).text_color(c(TEXT)))
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if let Some(g) = &mut this.game {
                                        g.index = i;
                                    }
                                    this.activate_mod(Some(i), Some(o));
                                    cx.notify();
                                }))
                                .child(opt.label.clone()),
                        );
                    }
                    pills.into_any_element()
                }
                ModKind::Choice => {
                    let label = m.options.get(pending).map(|o| o.label.clone()).unwrap_or_default();
                    let arrow = |id: &str, glyph: &'static str, dir: i32| {
                        div()
                            .id(SharedString::from(format!("mod-{i}-{id}")))
                            .size(px(26.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .text_color(c(TEXT_DIM))
                            .cursor_pointer()
                            .hover(|s| s.bg(c(CARD_HOVER)).text_color(c(TEXT)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(g) = &mut this.game {
                                    g.index = i;
                                }
                                this.step_mod_choice(Some(i), dir);
                                cx.notify();
                            }))
                            .child(glyph)
                    };
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .p(px(3.))
                                .rounded_full()
                                .bg(c(PANEL_2))
                                .child(arrow("prev", "‹", -1))
                                .child(
                                    div()
                                        .min_w(px(44.))
                                        .flex()
                                        .justify_center()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(label),
                                )
                                .child(arrow("next", "›", 1)),
                        )
                        .child(button(
                            ("mod-go", i),
                            "Go",
                            Kind::Primary,
                            cx.listener(move |this, _, _, cx| {
                                if let Some(g) = &mut this.game {
                                    g.index = i;
                                }
                                this.activate_mod(Some(i), None);
                                cx.notify();
                            }),
                        ))
                        .into_any_element()
                }
            };

            let tag = match m.kind {
                ModKind::Toggle if m.hold.is_some() => Some("HOLD"),
                ModKind::Action => Some("ONCE"),
                ModKind::Combos => Some("KEYS"),
                _ => None,
            };
            list = list.child(
                div()
                    .id(("mod-row", i))
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .py(px(8.))
                    .rounded(r_md())
                    .border_1()
                    .when(selected, |d| d.bg(ca(ACCENT, 0.1)).border_color(ca(ACCENT, 0.45)))
                    .when(!selected, |d| d.border_color(ca(BORDER, 0.0)).hover(|s| s.bg(c(PANEL_2))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(g) = &mut this.game {
                            g.index = i;
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(c(if on { ACCENT_HOVER } else { TEXT }))
                                            .child(m.name.clone()),
                                    )
                                    .when_some(tag, |d, t| d.child(chip(t, TEXT_FAINT))),
                            )
                            .when(!m.description.is_empty(), |d| {
                                d.child(div().text_xs().text_color(c(TEXT_FAINT)).child(m.description.clone()))
                            }),
                    )
                    .child(control),
            );
        }

        if let Some(set) = &pack.combos {
            list = list.child(combo_keys(set, pack.combos_on(&g.mod_state), set.read(pack.combo_values(&watch)).0));
        }

        let title = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child("Mods"))
                    .child(chip(
                        if active_count > 0 { format!("{active_count} on") } else { "all off".into() },
                        if active_count > 0 { GOOD } else { TEXT_FAINT },
                    )),
            )
            .when(active_count > 0, |d| {
                d.child(button(
                    "mods-clear",
                    "Turn all off",
                    Kind::Ghost,
                    cx.listener(|this, _, _, cx| {
                        this.clear_mods();
                        cx.notify();
                    }),
                ))
            });

        div()
            .flex()
            .flex_col()
            .min_h(px(0.))
            .gap_3()
            .child(title)
            .when(no_ram, |d| {
                d.child(
                    div()
                        .px_3()
                        .py_2()
                        .rounded(r_md())
                        .bg(ca(WARN, 0.14))
                        .text_xs()
                        .text_color(c(WARN))
                        .child("This core doesn't expose the console's memory, so these mods can't run with it."),
                )
            })
            .when(!pack.watches.is_empty() && !no_ram, |d| d.child(stats))
            .child(list.id("mods-scroll").max_h(px(400.)).overflow_y_scroll().track_scroll(&self.mods_scroll))
            .when(!pack.notes.is_empty(), |d| {
                d.child(div().text_xs().text_color(c(TEXT_FAINT)).child(pack.notes.clone()))
            })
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

/// The mods page's list of combo keys for the fighter player 1 is using.
fn combo_keys(set: &retro_common::combos::ComboSet, on: bool, fighter_id: Option<u8>) -> Div {
    let fighter = set.fighter(fighter_id);
    let heading = match fighter {
        Some(f) => format!("COMBO KEYS · {}", f.name.to_uppercase()),
        None => "COMBO KEYS".to_string(),
    };
    let mut out = div().flex().flex_col().gap(px(2.)).child(
        div().pt(px(12.)).pb_1().px_3().text_xs().font_weight(FontWeight::BOLD).text_color(c(ACCENT)).child(heading),
    );
    let note = |text: &str| div().px_3().py_1().text_xs().text_color(c(TEXT_FAINT)).child(text.to_string());
    let Some(fighter) = fighter else {
        return out.child(note("Start a fight: the keys follow the fighter player 1 is using."));
    };
    if !fighter.note.is_empty() {
        out = out.child(note(&fighter.note));
    }
    if !on && !fighter.moves.is_empty() {
        out = out.child(note("Turn on Combo assign, then press a key during a fight."));
    }
    for (key, m) in set.keys.iter().zip(&fighter.moves) {
        let hits = match m.hits {
            0 => String::new(),
            1 => "1 hit".to_string(),
            h => format!("{h} hits"),
        };
        let stats = match m.damage {
            0 => hits,
            d if hits.is_empty() => format!("{d} dmg"),
            d => format!("{hits} · {d} dmg"),
        };
        out = out.child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .px_3()
                .py(px(5.))
                .when(!on, |d| d.opacity(0.55))
                .child(
                    div()
                        .flex_none()
                        .w(px(26.))
                        .h(px(24.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(5.))
                        .bg(c(PANEL_2))
                        .border_1()
                        .border_color(c(BORDER))
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(if on { ACCENT_HOVER } else { TEXT_DIM }))
                        .child(key.to_uppercase()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .child(div().text_sm().truncate().child(m.name.clone()))
                        .child(
                            div()
                                .text_xs()
                                .text_color(c(TEXT_FAINT))
                                .truncate()
                                .child(retro_common::combos::display(&m.input)),
                        ),
                )
                .child(div().flex_none().text_xs().text_color(c(TEXT_DIM)).child(stats)),
        );
    }
    out
}
