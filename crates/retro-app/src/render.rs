//! Root view: layout, sidebar, toasts and dialogs.

use crate::app::*;
use crate::theme::*;
use crate::widgets::*;
use gpui_kit::prelude::*;
use gpui_kit::*;
use retro_common::system::SystemId;
use std::collections::BTreeMap;

/// The file manager's name in "Show in …".
const REVEAL_LABEL: &str = if cfg!(target_os = "macos") { "Show in Finder" } else { "Show in Explorer" };

pub const SIDEBAR_W: f32 = 232.0;

impl Render for RetroHub {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some((g, secs)) = self.pending_finish.take() {
            self.finish_game(g, secs, window, cx);
        }
        self.run_pending_nav(window, cx);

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
        let body = if in_game {
            self.render_game(window, cx).into_any_element()
        } else {
            let main = match self.screen {
                Screen::Library => self.render_library(window, cx).into_any_element(),
                Screen::Settings => self.render_settings(window, cx).into_any_element(),
            };
            div()
                .size_full()
                .flex()
                .child(self.render_sidebar(cx))
                .child(div().flex_1().h_full().min_w_0().child(main))
                .into_any_element()
        };

        div()
            .id("root")
            .size_full()
            .relative()
            .bg(c(BG))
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
            .child(body)
            .child(self.render_toasts(in_game))
            .children(self.render_dialog(cx))
    }
}

impl RetroHub {
    fn render_sidebar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut counts: BTreeMap<&'static str, (SystemId, usize)> = BTreeMap::new();
        for g in &self.library.games {
            counts.entry(g.system.name()).or_insert((g.system, 0)).1 += 1;
        }
        let total = self.library.games.len();
        let recent = self.library.games.iter().filter(|g| g.last_played.is_some()).count();
        let favs = self.library.games.iter().filter(|g| g.favorite).count();
        let on_library = self.screen == Screen::Library;

        let item = |id: SharedString, label: String, count: Option<usize>, dot: Option<u32>, active: bool| {
            div()
                .id(id)
                .flex()
                .items_center()
                .gap_2()
                .px_3()
                .py(px(6.))
                .mx_2()
                .rounded_md()
                .text_sm()
                .cursor_pointer()
                .when(active, |d| d.bg(c(PANEL_2)).text_color(c(TEXT)))
                .when(!active, |d| d.text_color(c(TEXT_DIM)).hover(|s| s.bg(c(PANEL_2))))
                .when_some(dot, |d, color| d.child(div().size(px(8.)).rounded_full().bg(c(color))))
                .child(div().flex_1().truncate().child(label))
                .when_some(count, |d, n| d.child(div().text_xs().text_color(c(TEXT_FAINT)).child(n.to_string())))
        };

        let mut systems = div().flex().flex_col().gap(px(1.));
        for (name, (sys, n)) in counts {
            let active = on_library && self.section == Section::System(sys);
            systems = systems.child(
                item(
                    SharedString::from(format!("sys-{}", sys.slug())),
                    name.to_string(),
                    Some(n),
                    Some(sys.def().color),
                    active,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.section = Section::System(sys);
                    this.selected = None;
                    this.leave_settings(window, cx);
                })),
            );
        }

        div()
            .w(px(SIDEBAR_W))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .bg(c(PANEL))
            .border_r_1()
            .border_color(c(BORDER))
            .child(
                div()
                    .px_5()
                    .pt_5()
                    .pb_4()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .size(px(26.))
                            .rounded_md()
                            .bg(c(ACCENT))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .child("R"),
                    )
                    .child(div().text_lg().font_weight(FontWeight::BOLD).child("RetroHub")),
            )
            .child(
                div()
                    .id("sidebar-scroll")
                    .flex_1()
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(section_title("Library").px_5())
                    .child(
                        item(
                            "nav-all".into(),
                            "All games".into(),
                            Some(total),
                            None,
                            on_library && self.section == Section::All,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.section = Section::All;
                            this.leave_settings(window, cx);
                        })),
                    )
                    .child(
                        item(
                            "nav-recent".into(),
                            "Recently played".into(),
                            Some(recent),
                            None,
                            on_library && self.section == Section::Recent,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.section = Section::Recent;
                            this.leave_settings(window, cx);
                        })),
                    )
                    .child(
                        item(
                            "nav-fav".into(),
                            "Favorites".into(),
                            Some(favs),
                            None,
                            on_library && self.section == Section::Favorites,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.section = Section::Favorites;
                            this.leave_settings(window, cx);
                        })),
                    )
                    .when(total > 0, |d| d.child(section_title("Consoles").px_5()).child(systems)),
            )
            .child(
                div()
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .border_t_1()
                    .border_color(c(BORDER))
                    .when(self.game.is_some(), |d| {
                        let title = self.game.as_ref().map(|g| g.title.clone()).unwrap_or_default();
                        d.child(
                            button(
                                "back-to-game",
                                format!("▶  Back to {title}"),
                                Kind::Primary,
                                cx.listener(|this, _, window, cx| {
                                    this.leave_settings(window, cx);
                                }),
                            )
                            .w_full()
                            .truncate(),
                        )
                    })
                    .child(
                        button(
                            "open-game",
                            "Open game…",
                            Kind::Secondary,
                            cx.listener(|this, _, window, cx| this.pick_and_open(window, cx)),
                        )
                        .w_full(),
                    )
                    .child(
                        item("nav-settings".into(), "⚙  Settings".into(), None, None, self.screen == Screen::Settings)
                            .mx_0()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.screen = Screen::Settings;
                                cx.notify();
                            })),
                    ),
            )
    }

    fn render_toasts(&self, in_game: bool) -> impl IntoElement {
        let mut col = div().absolute().right_4().bottom_4().flex().flex_col().items_end().gap_2().max_w(px(460.));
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
                    .gap_2()
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .bg(ca(0x1b1e29, 0.94))
                    .border_1()
                    .border_color(c(BORDER))
                    .border_l_4()
                    .shadow_lg()
                    .text_sm()
                    .text_color(c(TEXT))
                    .child(div().size(px(6.)).rounded_full().bg(c(accent)).flex_none())
                    .child(t.text.clone())
                    .border_color(ca(accent, 0.7)),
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
                    .child(format!("RetroHub {} — a native libretro frontend for macOS.", env!("CARGO_PKG_VERSION")))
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
                            .rounded_md()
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
                                    .rounded_md()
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
                let (g1, g2, g3) = (game_id.clone(), game_id.clone(), game_id.clone());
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
                        .w(px(520.))
                        .max_w(relative(0.9))
                        .flex()
                        .flex_col()
                        .gap_4()
                        .p_5()
                        .rounded_xl()
                        .bg(c(PANEL))
                        .border_1()
                        .border_color(c(BORDER))
                        .shadow_lg()
                        // Clicks inside the panel must not close it.
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child(title))
                        .child(body)
                        .child(div().flex().flex_wrap().justify_end().gap_2().children(buttons)),
                )
                .into_any_element(),
        )
    }
}
