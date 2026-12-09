//! Root view: layout, side rail, toasts and dialogs.

use crate::app::*;
use crate::library_view::{OUTER, REVEAL_LABEL};
use crate::theme::*;
use crate::widgets::*;
use gpui_kit::prelude::*;
use gpui_kit::*;
use retro_common::system::SystemId;
use std::collections::BTreeMap;

impl Render for RetroHub {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some((g, secs)) = self.pending_finish.take() {
            self.finish_game(g, secs, window, cx);
        }
        if let Some((game_id, core)) = self.pending_launch.take() {
            self.retrying = true;
            self.launch(&game_id, Some(&core), true, window, cx);
            self.retrying = false;
        }
        self.run_pending_nav(window, cx);
        window.set_rem_size(px(16.0 * self.config.appearance.font_scale()));

        if let Some(g) = &self.game {
            let mut latest = None;
            while let Ok(f) = g.session.frames.try_recv() {
                latest = Some(f);
            }
            if let Some(f) = latest {
                self.viewport.borrow_mut().set_frame(f);
            }
            window.request_animation_frame();
        }

        let in_game = self.game.is_some() && self.screen != Screen::Settings;
        let glow_on = self.config.appearance.glow && !in_game;
        let body = if in_game {
            self.render_game(window, cx).into_any_element()
        } else {
            let main = match self.screen {
                Screen::Library => self.render_library(window, cx).into_any_element(),
                Screen::Settings => self.render_settings(window, cx).into_any_element(),
            };
            let details = self.details_shown(window);
            div()
                .relative()
                .size_full()
                .flex()
                .child(self.render_rail(cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .flex()
                        .gap(px(OUTER))
                        .py(px(OUTER))
                        .pr(px(OUTER))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .h_full()
                                .rounded(r_xl())
                                .bg(c(SURFACE))
                                .border_1()
                                .border_color(ca(BORDER, 0.7))
                                .when(glow_on, |d| d.shadow(glow(GLOW, 0.18, 40.0, 0.0)))
                                .overflow_hidden()
                                .child(main),
                        )
                        .when(details, |d| d.child(self.render_details(cx))),
                )
                .into_any_element()
        };

        div()
            .id("root")
            .size_full()
            .relative()
            .overflow_hidden()
            .when(in_game, |d| d.bg(c(0x000000)))
            .when(!in_game && glow_on, |d| d.bg(gradient(150.0, mix(BG, GLOW, 0.2), BG)))
            .when(!in_game && !glow_on, |d| d.bg(c(BG)))
            .text_color(c(TEXT))
            .track_focus(&self.focus)
            .key_context("RetroHub")
            .on_key_down(cx.listener(Self::on_key_down))
            .on_key_up(cx.listener(Self::on_key_up))
            .on_modifiers_changed(cx.listener(Self::on_modifiers))
            .on_action(cx.listener(|this, _: &OpenGame, window, cx| this.pick_and_open(window, cx)))
            .on_action(cx.listener(|_, _: &ToggleFullscreen, window, _| window.toggle_fullscreen()))
            .on_action(cx.listener(|this, _: &ShowLibrary, window, cx| {
                this.leave_settings(window, cx);
                if this.game.is_some() {
                    this.stop_game(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ShowSettings, _, cx| {
                if let Some(g) = &this.game {
                    if !g.menu_open {
                        this.open_menu(cx);
                    }
                }
                this.screen = Screen::Settings;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &RescanLibrary, _, cx| this.rescan(true, cx)))
            .on_action(cx.listener(|this, _: &FocusSearch, window, cx| {
                if this.game.is_none() {
                    this.screen = Screen::Library;
                    window.focus(&this.search_focus, cx);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &About, _, cx| {
                this.dialog = Some(Dialog::About);
                cx.notify();
            }))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                let paths = paths.paths().to_vec();
                this.open_paths(&paths, window, cx);
            }))
            .drag_over::<ExternalPaths>(|style, _, _, _| style.border_2().border_color(c(ACCENT)))
            // A soft second glow in the lower right.
            .when(glow_on, |d| {
                d.child(
                    div()
                        .absolute()
                        .right(px(-160.))
                        .bottom(px(-160.))
                        .size(px(320.))
                        .rounded_full()
                        .shadow(glow(ACCENT_2, 0.16, 220.0, 40.0)),
                )
            })
            .child(body)
            .child(self.render_toasts(in_game))
            .children(self.render_dialog(cx))
    }
}

/// One entry of the side rail.
struct RailItem {
    id: SharedString,
    glyph: &'static str,
    label: String,
    count: Option<usize>,
    active: bool,
    /// Console colour: the tile is tinted with it.
    tint: Option<u32>,
}

impl RetroHub {
    fn rail_item(&self, it: RailItem) -> Stateful<Div> {
        let labels = self.config.appearance.rail_labels;
        let tile = {
            let t = div()
                .flex_none()
                .size(px(if labels { 34. } else { 48. }))
                .rounded(r_lg())
                .flex()
                .items_center()
                .justify_center()
                .font_weight(FontWeight::BOLD);
            let t = if it.tint.is_some() { t.text_xs() } else { t.text_lg() };
            match (it.tint, it.active) {
                (Some(color), true) => t
                    .bg(gradient(135.0, lighten(color, 0.1), darken(color, 0.35)))
                    .text_color(c(0xffffff))
                    .shadow(glow(color, 0.55, 16.0, 0.0)),
                (Some(color), false) => {
                    t.bg(ca(color, 0.16)).border_1().border_color(ca(color, 0.35)).text_color(c(mix(color, TEXT, 0.45)))
                }
                (None, true) => t
                    .bg(gradient(135.0, ACCENT, mix(ACCENT, ACCENT_2, 0.6)))
                    .text_color(c(ON_ACCENT))
                    .shadow(glow(ACCENT, 0.5, 16.0, 0.0)),
                (None, false) => t.bg(c(PANEL_2)).border_1().border_color(ca(BORDER, 0.8)).text_color(c(TEXT_DIM)),
            }
            .child(it.glyph)
        };
        let row = div().id(it.id).flex_none().cursor_pointer();
        if labels {
            row.w_full()
                .flex()
                .items_center()
                .gap_3()
                .px_2()
                .py(px(5.))
                .rounded(r_lg())
                .when(it.active, |d| d.bg(ca(ACCENT, 0.12)))
                .when(!it.active, |d| d.hover(|s| s.bg(c(PANEL_2))))
                .child(tile)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_sm()
                        .text_color(c(if it.active { TEXT } else { TEXT_DIM }))
                        .font_weight(if it.active { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                        .child(it.label),
                )
                .when_some(it.count, |d, n| d.child(div().text_xs().text_color(c(TEXT_FAINT)).child(n.to_string())))
        } else {
            row.relative().rounded(r_lg()).hover(|s| s.opacity(0.85)).child(tile).when(it.active, |d| {
                d.child(div().absolute().left(px(-18.)).top(px(12.)).w(px(4.)).h(px(24.)).rounded_full().bg(c(ACCENT)))
            })
        }
    }

    fn render_rail(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let labels = self.config.appearance.rail_labels;
        let mut counts: BTreeMap<&'static str, (SystemId, usize)> = BTreeMap::new();
        for g in &self.library.games {
            counts.entry(g.system.name()).or_insert((g.system, 0)).1 += 1;
        }
        let total = self.library.games.len();
        let recent = self.library.games.iter().filter(|g| g.last_played.is_some()).count();
        let favs = self.library.games.iter().filter(|g| g.favorite).count();
        let on_library = self.screen == Screen::Library;
        let nav = |id: &'static str, glyph, label: &str, count, section: Section| RailItem {
            id: id.into(),
            glyph,
            label: label.into(),
            count: Some(count),
            active: on_library && self.section == section,
            tint: None,
        };

        let mut systems = div().flex().flex_col().gap_2().when(!labels, |d| d.items_center());
        for (name, (sys, n)) in counts {
            let def = sys.def();
            systems = systems.child(
                self.rail_item(RailItem {
                    id: SharedString::from(format!("sys-{}", sys.slug())),
                    glyph: def.short,
                    label: name.to_string(),
                    count: Some(n),
                    active: on_library && self.section == Section::System(sys),
                    tint: Some(def.color),
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.section = Section::System(sys);
                    this.selected = None;
                    this.leave_settings(window, cx);
                })),
            );
        }

        let logo = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .size(px(48.))
                    .rounded(r_lg())
                    .bg(gradient(135.0, ACCENT, ACCENT_2))
                    .shadow(glow(ACCENT, 0.55, 20.0, 0.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xl()
                    .font_weight(FontWeight::BLACK)
                    .text_color(c(ON_ACCENT))
                    .child("R"),
            )
            .when(labels, |d| {
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .child(div().text_lg().font_weight(FontWeight::BOLD).child("RetroHub"))
                        .child(div().text_xs().text_color(c(TEXT_FAINT)).child(format!("{total} games"))),
                )
            });

        let mut bottom = div().flex().flex_col().gap_2().when(!labels, |d| d.items_center());
        if let Some(g) = &self.game {
            let title = g.title.clone();
            bottom = bottom.child(
                self.rail_item(RailItem {
                    id: "back-to-game".into(),
                    glyph: "▶",
                    label: format!("Back to {title}"),
                    count: None,
                    active: true,
                    tint: Some(resolve(HOT)),
                })
                .on_click(cx.listener(|this, _, window, cx| this.leave_settings(window, cx))),
            );
        }
        bottom = bottom
            .child(
                self.rail_item(RailItem {
                    id: "open-game".into(),
                    glyph: "＋",
                    label: "Open game…".into(),
                    count: None,
                    active: false,
                    tint: None,
                })
                .on_click(cx.listener(|this, _, window, cx| this.pick_and_open(window, cx))),
            )
            .child(
                self.rail_item(RailItem {
                    id: "nav-settings".into(),
                    glyph: "⚙",
                    label: "Settings".into(),
                    count: None,
                    active: self.screen == Screen::Settings,
                    tint: None,
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.screen = Screen::Settings;
                    cx.notify();
                })),
            );

        div()
            .w(px(self.rail_w()))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .gap_4()
            .py(px(OUTER + 6.))
            .when(labels, |d| d.px_3())
            .when(!labels, |d| d.items_center())
            .child(logo)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .w_full()
                    .when(!labels, |d| d.items_center())
                    .child(self.rail_item(nav("nav-all", "⌂", "Home", total, Section::All)).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.section = Section::All;
                            this.query.clear();
                            this.leave_settings(window, cx);
                        },
                    )))
                    .child(self.rail_item(nav("nav-recent", "◷", "Recently played", recent, Section::Recent)).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.section = Section::Recent;
                            this.leave_settings(window, cx);
                        }),
                    ))
                    .child(self.rail_item(nav("nav-fav", "★", "Favorites", favs, Section::Favorites)).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.section = Section::Favorites;
                            this.leave_settings(window, cx);
                        }),
                    )),
            )
            .child(div().mx_auto().w(px(if labels { 172. } else { 32. })).h(px(1.)).bg(ca(BORDER, 0.9)).flex_none())
            .when(labels && total > 0, |d| {
                d.child(
                    div().px_2().text_xs().font_weight(FontWeight::BOLD).text_color(c(TEXT_FAINT)).child("CONSOLES"),
                )
            })
            .child(
                div()
                    .id("rail-scroll")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .when(!labels, |d| d.flex().flex_col().items_center())
                    .child(systems),
            )
            .child(bottom)
    }

    fn render_toasts(&self, in_game: bool) -> impl IntoElement {
        let mut col = div().absolute().right_5().bottom_5().flex().flex_col().items_end().gap_2().max_w(px(460.));
        if in_game {
            col = col.right_3().bottom_3();
        }
        for (i, t) in self.toasts.iter().enumerate() {
            let accent = match t.kind {
                ToastKind::Info => ACCENT,
                ToastKind::Success => GOOD,
                ToastKind::Error => BAD,
            };
            col = col.child(
                div()
                    .id(("toast", i))
                    .flex()
                    .items_center()
                    .gap_3()
                    .pl_3()
                    .pr_4()
                    .py(px(10.))
                    .rounded(r_lg())
                    .bg(ca(PANEL, 0.97))
                    .border_1()
                    .border_color(ca(accent, 0.45))
                    .shadow(glow(accent, 0.3, 24.0, 0.0))
                    .text_sm()
                    .text_color(c(TEXT))
                    .child(div().w(px(4.)).h(px(18.)).rounded_full().bg(c(accent)).flex_none())
                    .child(t.text.clone()),
            );
        }
        col
    }

    fn render_dialog(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let dialog = self.dialog.clone()?;
        let (title, body, buttons): (String, AnyElement, Vec<AnyElement>) = match dialog {
            Dialog::About => (
                "About RetroHub".into(),
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .text_sm()
                    .text_color(c(TEXT_DIM))
                    .child(format!("RetroHub {} — a native libretro frontend for macOS and Windows.", env!("CARGO_PKG_VERSION")))
                    .child(format!("{} core(s) installed · {} game(s) in the library.", self.cores.cores.len(), self.library.games.len()))
                    .child(format!("Data folder: {}", self.paths.root.display()))
                    .child(
                        "RetroHub is an emulator frontend. It does not include or distribute any copyrighted ROMs, BIOS files, or games.",
                    )
                    .into_any_element(),
                vec![button("about-ok", "Close", Kind::Primary, cx.listener(|this, _, _, cx| {
                    this.close_dialog();
                    cx.notify();
                }))
                .into_any_element()],
            ),
            Dialog::BiosReport(missing) => {
                let mut list = div().flex().flex_col().gap_2();
                for m in &missing {
                    let files: Vec<String> = m.files.iter().map(|f| f.file.to_string()).collect();
                    list = list.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .p_2()
                            .rounded(r_md())
                            .bg(c(PANEL_2))
                            .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(m.system.name()))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(c(TEXT_DIM))
                                    .child(if files.len() > 1 {
                                        format!("any one of: {}", files.join(", "))
                                    } else {
                                        files.join(", ")
                                    }),
                            ),
                    );
                }
                let bios_dir = self.config.bios_dir(&self.paths);
                (
                    "Some consoles need BIOS files".into(),
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(div().text_sm().text_color(c(TEXT_DIM)).child(
                            "These installed cores need a BIOS dumped from your own console before they can run games. \
                             Copy the files into the BIOS folder (exact file names), then check Settings → BIOS.",
                        ))
                        .child(div().id("bios-list").max_h(px(300.)).overflow_y_scroll().child(list))
                        .child(div().text_xs().text_color(c(TEXT_FAINT)).child(format!("BIOS folder: {}", bios_dir.display())))
                        .into_any_element(),
                    vec![
                        button("bios-open", "Open BIOS folder", Kind::Secondary, cx.listener(move |_, _, _, cx| {
                            let _ = std::fs::create_dir_all(&bios_dir);
                            cx.open_with_system(&bios_dir);
                        }))
                        .into_any_element(),
                        button("bios-ok", "Got it", Kind::Primary, cx.listener(|this, _, _, cx| {
                            this.close_dialog();
                            cx.notify();
                        }))
                        .into_any_element(),
                    ],
                )
            }
            Dialog::MissingBios {
                game_id,
                core_id,
                files,
                alternatives,
            } => {
                let core_name = self.core_display_name(&core_id);
                let names: Vec<String> = files.iter().map(|f| format!("{} — {}", f.file, f.desc)).collect();
                let mut btns = vec![button("mb-cancel", "Cancel", Kind::Ghost, cx.listener(|this, _, _, cx| {
                    this.close_dialog();
                    cx.notify();
                }))
                .into_any_element()];
                for (i, alt) in alternatives.iter().take(2).enumerate() {
                    let label = format!("Use {}", self.core_display_name(alt));
                    let (gid, alt) = (game_id.clone(), alt.clone());
                    btns.push(
                        button(("mb-alt", i), label, Kind::Secondary, cx.listener(move |this, _, window, cx| {
                            this.dialog = None;
                            this.launch(&gid, Some(&alt), false, window, cx);
                        }))
                        .into_any_element(),
                    );
                }
                let gid = game_id.clone();
                let cid = core_id.clone();
                btns.push(
                    button("mb-anyway", "Launch anyway", Kind::Primary, cx.listener(move |this, _, window, cx| {
                        this.dialog = None;
                        this.launch(&gid, Some(&cid), true, window, cx);
                    }))
                    .into_any_element(),
                );
                (
                    "BIOS file missing".into(),
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .text_sm()
                        .text_color(c(TEXT_DIM))
                        .child(format!("{core_name} needs one of these files in the BIOS folder:"))
                        .children(names.into_iter().map(|n| div().text_color(c(TEXT)).child(n)))
                        .child(div().text_xs().child(format!(
                            "BIOS folder: {}  ·  See docs/bios.md for checksums.",
                            self.config.bios_dir(&self.paths).display()
                        )))
                        .into_any_element(),
                    btns,
                )
            }
            Dialog::CoreFailed {
                game_id,
                message,
                alternatives,
            } => {
                let mut btns = vec![button("cf-close", "Close", Kind::Ghost, cx.listener(|this, _, _, cx| {
                    this.close_dialog();
                    cx.notify();
                }))
                .into_any_element()];
                for (i, alt) in alternatives.iter().take(3).enumerate() {
                    let label = format!("Try {}", self.core_display_name(alt));
                    let (gid, alt) = (game_id.clone(), alt.clone());
                    btns.push(
                        button(("cf-alt", i), label, Kind::Primary, cx.listener(move |this, _, window, cx| {
                            this.dialog = None;
                            this.launch(&gid, Some(&alt), false, window, cx);
                        }))
                        .into_any_element(),
                    );
                }
                (
                    "The game stopped".into(),
                    div().text_sm().text_color(c(TEXT_DIM)).child(message).into_any_element(),
                    btns,
                )
            }
            Dialog::DeleteGame { game_id, files } => {
                let game = self.library.get(&game_id)?.clone();
                let (g1, g2) = (game_id.clone(), game_id.clone());
                const SHOWN: usize = 6;
                let mut list = div().flex().flex_col().gap(px(2.)).text_xs().text_color(c(TEXT_FAINT));
                for f in files.iter().take(SHOWN) {
                    list = list.child(div().truncate().child(f.display().to_string()));
                }
                if files.len() > SHOWN {
                    list = list.child(format!("… and {} more", files.len() - SHOWN));
                }
                let mut btns = vec![
                    button("dg-cancel", "Cancel", Kind::Ghost, cx.listener(|this, _, _, cx| {
                        this.close_dialog();
                        cx.notify();
                    }))
                    .into_any_element(),
                    button("dg-remove", "Remove from Library", Kind::Secondary, cx.listener(move |this, _, window, cx| {
                        this.delete_game(&g1, false, window, cx);
                    }))
                    .into_any_element(),
                ];
                if !files.is_empty() {
                    btns.push(
                        button("dg-trash", format!("Move to {TRASH_NAME}"), Kind::Danger, cx.listener(move |this, _, window, cx| {
                            this.delete_game(&g2, true, window, cx);
                        }))
                        .into_any_element(),
                    );
                }
                (
                    format!("Delete “{}”?", game.title),
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .text_sm()
                        .text_color(c(TEXT_DIM))
                        .child("Remove from Library hides the game in RetroHub and keeps the file.")
                        .when(!files.is_empty(), |d| {
                            d.child(format!(
                                "Move to {TRASH_NAME} also moves {} to the {TRASH_NAME}, where you can restore {}:",
                                if files.len() == 1 { "its file" } else { "its files" },
                                if files.len() == 1 { "it" } else { "them" },
                            ))
                            .child(list)
                        })
                        .child(div().text_xs().child("Cartridge saves, save states and screenshots are kept."))
                        .into_any_element(),
                    btns,
                )
            }
            Dialog::GameMenu { game_id } => {
                let game = self.library.get(&game_id)?.clone();
                let current = self.core_for(&game, None);
                let mut cores = div().flex().flex_col().gap_1();
                for (i, core) in self.cores.cores_for(game.system).into_iter().enumerate() {
                    let id = core.id.clone();
                    let is_override = game.core_override.as_deref() == Some(id.as_str());
                    let active = current.as_deref() == Some(id.as_str());
                    let gid = game_id.clone();
                    let gid2 = game_id.clone();
                    let id2 = id.clone();
                    cores = cores.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id(("gm-core", i))
                                    .flex_1()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_2()
                                    .py(px(5.))
                                    .rounded(r_md())
                                    .cursor_pointer()
                                    .when(active, |d| d.bg(ca(ACCENT, 0.2)))
                                    .hover(|s| s.bg(c(PANEL_2)))
                                    .child(div().text_sm().child(core.name.clone()))
                                    .when(is_override, |d| d.child(chip("this game", ACCENT)))
                                    .when(active && !is_override, |d| d.child(chip("default", TEXT_DIM)))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if let Some(g) = this.library.get_mut(&gid) {
                                            g.core_override = Some(id.clone());
                                        }
                                        this.mark_library_dirty();
                                        cx.notify();
                                    })),
                            )
                            .child(button(("gm-play", i), "Play", Kind::Secondary, cx.listener(move |this, _, window, cx| {
                                this.dialog = None;
                                this.launch(&gid2, Some(&id2), false, window, cx);
                            }))),
                    );
                }
                let fav = game.favorite;
                let (g1, g2, g3, g4) = (game_id.clone(), game_id.clone(), game_id.clone(), game_id.clone());
                let path = game.path.clone();
                (
                    game.title.clone(),
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(c(TEXT_DIM))
                                .child(format!(
                                    "{} · played {} time(s) · {}",
                                    game.system.name(),
                                    game.play_count,
                                    game.playtime_label()
                                )),
                        )
                        .child(div().text_xs().text_color(c(TEXT_FAINT)).truncate().child(game.path.display().to_string()))
                        .child(section_title("Run with"))
                        .child(if self.cores.cores_for(game.system).is_empty() {
                            div()
                                .text_sm()
                                .text_color(c(WARN))
                                .child("No core installed for this console. Run ./scripts/download-cores.sh")
                        } else {
                            cores
                        })
                        .into_any_element(),
                    vec![
                        button("gm-fav", if fav { "★ Unfavorite" } else { "☆ Favorite" }, Kind::Ghost, cx.listener(move |this, _, _, cx| {
                            if let Some(g) = this.library.get_mut(&g1) {
                                g.favorite = !g.favorite;
                            }
                            this.mark_library_dirty();
                            cx.notify();
                        }))
                        .into_any_element(),
                        button("gm-reveal", REVEAL_LABEL, Kind::Ghost, cx.listener(move |_, _, _, cx| cx.reveal_path(&path)))
                            .into_any_element(),
                        button("gm-controls", "Controls…", Kind::Ghost, cx.listener(move |this, _, _, cx| {
                            this.open_mapping(Some(&g4));
                            cx.notify();
                        }))
                        .into_any_element(),
                        button("gm-remove", "Delete…", Kind::Danger, cx.listener(move |this, _, _, cx| {
                            this.ask_delete(&g2, cx);
                        }))
                        .into_any_element(),
                        button("gm-play-default", "Play", Kind::Primary, cx.listener(move |this, _, window, cx| {
                            this.dialog = None;
                            this.launch(&g3, None, false, window, cx);
                        }))
                        .into_any_element(),
                    ],
                )
            }
        };

        Some(
            div()
                .id("dialog-backdrop")
                .absolute()
                .inset_0()
                .bg(ca(0x000000, 0.6))
                .flex()
                .items_center()
                .justify_center()
                .occlude()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.close_dialog();
                    cx.notify();
                }))
                .child(
                    div()
                        .id("dialog")
                        .w(px(540.))
                        .max_w(relative(0.9))
                        .flex()
                        .flex_col()
                        .gap_4()
                        .p_6()
                        .rounded(r_xl())
                        .bg(gradient(170.0, mix(PANEL, ACCENT, 0.06), PANEL))
                        .border_1()
                        .border_color(ca(ACCENT, 0.3))
                        .shadow(glow(ACCENT, 0.22, 48.0, 0.0))
                        // Clicks inside the panel must not close it.
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(div().text_xl().font_weight(FontWeight::BOLD).child(title))
                        .child(body)
                        .child(div().flex().flex_wrap().justify_end().gap_2().children(buttons)),
                )
                .into_any_element(),
        )
    }
}
