//! The library: top bar, featured banner, "continue playing", console strip,
//! the card grid and the details panel.

use crate::app::*;
use crate::theme::*;
use crate::widgets::*;
use gpui_kit::prelude::*;
use gpui_kit::*;
use retro_common::config::{CardSize, CardStyle};
use retro_common::library::GameEntry;
use retro_common::system::SystemId;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

/// Space between cards.
pub const GAP: f32 = 18.0;
/// Inner padding of the main panel.
pub const PAD: f32 = 28.0;
/// Space around the panels.
pub const OUTER: f32 = 12.0;
pub const DETAILS_W: f32 = 300.0;
/// Narrower windows hide the details panel.
const DETAILS_MIN_WINDOW: f32 = 1100.0;

/// The file manager's name in "Show in …".
pub const REVEAL_LABEL: &str = if cfg!(target_os = "macos") { "Show in Finder" } else { "Show in Explorer" };

/// Card geometry for the current width and appearance.
#[derive(Clone, Copy, PartialEq)]
pub struct Grid {
    pub cols: usize,
    pub card_w: f32,
    pub card_h: f32,
    pub art_h: f32,
    pub poster: bool,
}

/// What the header item (index 0 of the page list) shows.
struct Header {
    heading: String,
    /// Banner height: shorter on small windows.
    hero_h: f32,
    count: usize,
    featured: Option<GameEntry>,
    recent: Vec<GameEntry>,
    consoles: Vec<(SystemId, usize)>,
}

impl RetroHub {
    pub fn rail_w(&self) -> f32 {
        if self.config.appearance.rail_labels {
            212.0
        } else {
            84.0
        }
    }

    pub fn details_shown(&self, window: &Window) -> bool {
        self.screen == Screen::Library
            && self.config.appearance.show_details
            && f32::from(window.viewport_size().width) >= DETAILS_MIN_WINDOW
    }

    fn grid(&self, avail: f32) -> Grid {
        let a = &self.config.appearance;
        let min = match a.card_size {
            CardSize::Small => 140.0,
            CardSize::Medium => 178.0,
            CardSize::Large => 232.0,
        };
        let cols = (((avail + GAP) / (min + GAP)).floor() as usize).max(1);
        let card_w = ((avail - GAP * (cols - 1) as f32) / cols as f32).floor().max(100.0);
        let poster = a.card_style == CardStyle::Poster;
        let art_h = if poster { (card_w * 1.33).round() } else { (card_w * 0.78).round() };
        let card_h = if poster { art_h } else { art_h + 58.0 };
        Grid { cols, card_w, card_h, art_h, poster }
    }

    /// The game the banner features: the last one played, else the first.
    fn featured(&self) -> Option<GameEntry> {
        self.library
            .recent(1)
            .first()
            .map(|g| (*g).clone())
            .or_else(|| self.visible_games().first().map(|g| (*g).clone()))
    }

    /// The game shown in the details panel.
    pub fn focused_game(&self) -> Option<GameEntry> {
        self.selected.as_deref().and_then(|id| self.library.get(id)).cloned().or_else(|| self.featured())
    }

    pub fn select_game(&mut self, id: &str, cx: &mut Context<Self>) {
        self.selected = Some(id.to_string());
        cx.notify();
    }

    pub fn toggle_favorite(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(g) = self.library.get_mut(id) {
            g.favorite = !g.favorite;
        }
        self.mark_library_dirty();
        cx.notify();
    }

    pub fn open_game_menu(&mut self, id: &str, cx: &mut Context<Self>) {
        self.selected = Some(id.to_string());
        self.dialog = Some(Dialog::GameMenu { game_id: id.to_string() });
        cx.notify();
    }

    pub fn render_library(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let vw = f32::from(window.viewport_size().width);
        let vh = f32::from(window.viewport_size().height);
        let details = if self.details_shown(window) { DETAILS_W + OUTER } else { 0.0 };
        let avail = vw - self.rail_w() - OUTER - details - PAD * 2.0 - 2.0;
        let grid = self.grid(avail.max(120.0));
        self.grid_cols = grid.cols;

        let col = div().size_full().flex().flex_col().child(self.render_topbar(window, cx));
        if self.library.games.is_empty() && !self.scanning {
            return col.child(self.render_empty(cx));
        }

        let games: Rc<Vec<GameEntry>> = Rc::new(self.visible_games().into_iter().cloned().collect());
        let a = self.config.appearance.clone();
        let home = self.section == Section::All && self.query.is_empty();
        let mut consoles: BTreeMap<&'static str, (SystemId, usize)> = BTreeMap::new();
        for g in &self.library.games {
            consoles.entry(g.system.name()).or_insert((g.system, 0)).1 += 1;
        }
        let header = Rc::new(Header {
            heading: match self.section {
                Section::All if !self.query.is_empty() => "Search results".to_string(),
                Section::All => "All games".to_string(),
                Section::Recent => "Recently played".to_string(),
                Section::Favorites => "Favorites".to_string(),
                Section::System(s) => s.name().to_string(),
            },
            hero_h: (vh * 0.3).clamp(190.0, 272.0).round(),
            count: games.len(),
            featured: if home && a.show_hero { self.featured() } else { None },
            recent: if home && a.show_continue {
                self.library.recent(6).into_iter().cloned().collect()
            } else {
                Vec::new()
            },
            consoles: if home && a.show_consoles { consoles.into_values().collect() } else { Vec::new() },
        });

        let rows = games.len().div_ceil(grid.cols);
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (
            format!("{:?}{:?}", self.section, self.sort),
            &self.query,
            grid.cols,
            grid.card_h as u32,
            games.len(),
            header.featured.is_some(),
            header.hero_h as u32,
            header.recent.len(),
            header.consoles.len(),
            self.cores.cores.is_empty(),
        )
            .hash(&mut h);
        let key = h.finish();
        if key != self.page_key {
            self.page_key = key;
            self.page.reset(1 + rows);
        }

        let page = list(
            self.page.clone(),
            cx.processor(move |this, ix: usize, window, cx| {
                if ix == 0 {
                    return this.render_page_header(&header, window, cx).into_any_element();
                }
                let row = ix - 1;
                let mut r = div().flex().gap(px(GAP)).px(px(PAD)).pb(px(GAP));
                for g in games.iter().skip(row * grid.cols).take(grid.cols) {
                    r = r.child(this.render_card(g, grid, cx));
                }
                r.into_any_element()
            }),
        )
        .flex_1()
        .w_full();
        col.child(page)
    }

    fn render_topbar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.search_focus.is_focused(window);
        let sort_idx = SortMode::ALL.iter().position(|s| *s == self.sort).unwrap_or(0);
        let weak = cx.weak_entity();
        let on_sort: SelectFn = Rc::new(move |i, _, cx| {
            let _ = weak.update(cx, |this, cx| {
                this.sort = SortMode::ALL[i];
                cx.notify();
            });
        });
        let search = div()
            .id("search")
            .track_focus(&self.search_focus)
            .on_key_down(cx.listener(Self::on_search_key))
            .on_click(cx.listener(|this, _, window, cx| {
                window.focus(&this.search_focus, cx);
                cx.notify();
            }))
            .w(px(400.))
            .min_w(px(150.))
            .flex_shrink(1.0)
            .h(px(38.))
            .flex()
            .items_center()
            .gap_2()
            .px_4()
            .rounded_full()
            .bg(c(PANEL_2))
            .border_1()
            .border_color(if focused { c(ACCENT) } else { c(BORDER) })
            .when(focused, |d| d.shadow(glow(ACCENT, 0.3, 14.0, 0.0)))
            .cursor_text()
            .child(div().text_color(c(if focused { ACCENT } else { TEXT_FAINT })).child("⌕"))
            .child(if self.query.is_empty() && !focused {
                div().text_sm().text_color(c(TEXT_FAINT)).truncate().child("Search games, consoles, genres…")
            } else {
                div()
                    .flex()
                    .items_center()
                    .text_sm()
                    .child(self.query.clone())
                    .when(focused, |d| d.child(div().w(px(1.5)).h(px(16.)).bg(c(ACCENT))))
            })
            .child(div().flex_1())
            .when(self.query.is_empty() && !focused, |d| d.child(kbd("/")))
            .when(!self.query.is_empty(), |d| {
                d.child(
                    div()
                        .id("search-clear")
                        .text_color(c(TEXT_FAINT))
                        .hover(|s| s.text_color(c(TEXT)))
                        .cursor_pointer()
                        .child("✕")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.query.clear();
                            cx.notify();
                        })),
                )
            });

        let details_on = self.config.appearance.show_details;
        div()
            .flex()
            .items_center()
            .gap_3()
            .px(px(PAD))
            .pt(px(20.))
            .pb(px(16.))
            .child(search)
            .child(div().flex_1())
            .child(segmented("sort", &SortMode::ALL.map(|s| s.label()), sort_idx, on_sort).flex_none().flex_nowrap())
            .child(icon_button(
                "rescan",
                if self.scanning { "◌" } else { "⟳" },
                self.scanning,
                cx.listener(|this, _, _, cx| this.rescan(true, cx)),
            ))
            .child(icon_button("add-folder", "＋", false, cx.listener(|this, _, _, cx| this.pick_rom_folder(cx))))
            .child(icon_button(
                "toggle-details",
                "◨",
                details_on,
                cx.listener(|this, _, _, cx| {
                    this.config.appearance.show_details = !this.config.appearance.show_details;
                    this.mark_config_dirty();
                    cx.notify();
                }),
            ))
            .when(self.update_to_offer().is_some(), |d| {
                d.child(button(
                    "update-top",
                    "⬆ Update",
                    Kind::Primary,
                    cx.listener(|this, _, _, cx| {
                        this.screen = Screen::Settings;
                        this.settings_tab = SettingsTab::Updates;
                        cx.notify();
                    }),
                ))
            })
            .child(button(
                "open-game-top",
                "Open Game",
                Kind::Hot,
                cx.listener(|this, _, window, cx| this.pick_and_open(window, cx)),
            ))
    }

    fn render_page_header(&mut self, h: &Header, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut col = div().w_full().flex().flex_col().gap(px(28.)).px(px(PAD)).pb(px(18.));
        if self.cores.cores.is_empty() {
            col = col.child(banner(
                WARN,
                "No emulator cores installed",
                &format!(
                    "Cores are the emulators that run games. Run {} in a terminal (cores go to {}), then Settings → Cores → Rescan.",
                    if cfg!(windows) { "scripts\\download-cores.ps1" } else { "./scripts/download-cores.sh" },
                    self.paths.cores.display()
                ),
            ));
        }
        if let Some(g) = &h.featured {
            col = col.child(self.render_hero(g, h.hero_h, cx));
        }
        if !h.recent.is_empty() {
            let mut row = div().id("continue-strip").flex().gap(px(14.)).overflow_x_scroll().pb_1();
            for (i, g) in h.recent.iter().enumerate() {
                row = row.child(self.render_continue_card(i, g, cx));
            }
            col = col.child(strip("Continue playing", None, row));
        }
        if !h.consoles.is_empty() {
            let mut row = div().id("console-strip").flex().gap(px(14.)).overflow_x_scroll().pb_1();
            for (i, (sys, n)) in h.consoles.iter().enumerate() {
                row = row.child(self.render_console_card(i, *sys, *n, cx));
            }
            col = col.child(strip("Consoles", Some(h.consoles.len()), row));
        }
        col = col.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().text_xl().font_weight(FontWeight::BOLD).child(h.heading.clone()))
                .child(chip(h.count.to_string(), ACCENT))
                .when(self.scanning, |d| d.child(chip("scanning…", ACCENT_2))),
        );
        if h.count == 0 {
            let msg = if self.query.is_empty() {
                "Nothing here yet.".to_string()
            } else {
                format!("No games match “{}”.", self.query)
            };
            col = col.child(div().py_6().text_color(c(TEXT_FAINT)).child(msg));
        }
        col
    }

    fn render_hero(&mut self, g: &GameEntry, height: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let sys = g.system.def();
        let color = sys.color;
        let cover = self.images.cover(&self.paths, g);
        let base = darken(mix(color, ACCENT, 0.25), 0.62);
        let (id_play, id_fav, id_menu, id_sel) = (g.id.clone(), g.id.clone(), g.id.clone(), g.id.clone());
        let mut meta = vec![sys.name.to_string()];
        if g.playtime_secs >= 60 {
            meta.push(format!("{} played", g.playtime_label()));
        }
        if let Some(t) = g.last_played {
            meta.push(format!("last played {}", ago(t)));
        }
        let label = if g.last_played.is_some() { "▶  CONTINUE PLAYING" } else { "★  FEATURED" };

        div()
            .id("hero")
            .relative()
            .w_full()
            .h(px(height))
            .flex_none()
            .rounded(r_xl())
            .overflow_hidden()
            .bg(gradient(120.0, base, mix(darken(color, 0.15), ACCENT, 0.5)))
            .border_1()
            .border_color(ca(0xffffff, 0.08))
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                this.select_game(&id_sel, cx);
                if e.click_count() >= 2 {
                    this.launch(&id_sel, None, false, window, cx);
                }
            }))
            .child(
                div()
                    .absolute()
                    .right(px(24.))
                    .bottom(px(-36.))
                    .text_size(px(190.))
                    .font_weight(FontWeight::BLACK)
                    .text_color(ca(0xffffff, 0.07))
                    .child(sys.short),
            )
            .when_some(cover, |d, img_data| {
                d.child(div().absolute().top_0().bottom_0().right_0().w(relative(0.58)).child(
                    img(ImageSource::Render(img_data)).size_full().rounded_r(r_xl()).object_fit(ObjectFit::Cover),
                ))
            })
            .child(div().absolute().inset_0().rounded(r_xl()).bg(linear_gradient(
                90.0,
                linear_color_stop(ca(base, 0.97), 0.38),
                linear_color_stop(ca(base, 0.0), 0.85),
            )))
            .child(
                div()
                    .absolute()
                    .left(r_xl())
                    .right(r_xl())
                    .bottom_0()
                    .h(px(3.))
                    .rounded_full()
                    .bg(gradient(90.0, color, ACCENT)),
            )
            .child(
                div()
                    .relative()
                    .size_full()
                    .max_w(relative(0.62))
                    .flex()
                    .flex_col()
                    .justify_end()
                    .gap_3()
                    .p(px(if height < 230.0 { 24. } else { 32. }))
                    .child(
                        div().flex().child(
                            div()
                                .px_3()
                                .py(px(3.))
                                .rounded_full()
                                .bg(ca(0xffffff, 0.14))
                                .border_1()
                                .border_color(ca(0xffffff, 0.2))
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(c(0xffffff))
                                .child(label),
                        ),
                    )
                    .child(
                        div()
                            .text_size(rems(2.2))
                            .line_height(relative(1.1))
                            .font_weight(FontWeight::BOLD)
                            .text_color(c(0xffffff))
                            .line_clamp(2)
                            .child(g.title.clone()),
                    )
                    .child(div().text_sm().text_color(ca(0xffffff, 0.72)).child(meta.join("  ·  ")))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .pt_1()
                            .child(button(
                                "hero-play",
                                "▶  Play",
                                Kind::Hot,
                                cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.launch(&id_play, None, false, window, cx);
                                }),
                            ))
                            .child(button(
                                "hero-fav",
                                if g.favorite { "★  Favorite" } else { "☆  Favorite" },
                                Kind::Glass,
                                cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.toggle_favorite(&id_fav, cx);
                                }),
                            ))
                            .child(button(
                                "hero-menu",
                                "⋯",
                                Kind::Glass,
                                cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.open_game_menu(&id_menu, cx);
                                }),
                            )),
                    ),
            )
    }

    fn render_continue_card(&mut self, i: usize, g: &GameEntry, cx: &mut Context<Self>) -> impl IntoElement {
        let sys = g.system.def();
        let selected = self.selected.as_deref() == Some(g.id.as_str());
        let cover = self.images.cover(&self.paths, g);
        let (id_sel, id_play, id_menu) = (g.id.clone(), g.id.clone(), g.id.clone());
        let meta = match g.last_played {
            Some(t) => format!("{} · {}", sys.short, ago(t)),
            None => sys.short.to_string(),
        };
        div()
            .id(("continue", i))
            .flex_none()
            .w(px(286.))
            .h(px(92.))
            .flex()
            .items_center()
            .gap_3()
            .p(px(10.))
            .rounded(r_lg())
            .bg(c(CARD))
            .border_1()
            .border_color(if selected { c(ACCENT) } else { ca(BORDER, 0.6) })
            .cursor_pointer()
            .hover(|s| s.bg(c(CARD_HOVER)).border_color(ca(ACCENT, 0.5)))
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                this.select_game(&id_sel, cx);
                if e.click_count() >= 2 {
                    this.launch(&id_sel, None, false, window, cx);
                }
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, _, _, cx| this.open_game_menu(&id_menu, cx)))
            .child(thumb(cover, g, 72.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).truncate().child(g.title.clone()))
                    .child(div().text_xs().text_color(c(TEXT_FAINT)).truncate().child(meta))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_xs()
                            .text_color(c(TEXT_DIM))
                            .child(div().size(px(6.)).rounded_full().bg(c(sys.color)))
                            .child(g.playtime_label()),
                    ),
            )
            .child(
                div()
                    .id(("continue-play", i))
                    .flex_none()
                    .size(px(36.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(c(ACCENT))
                    .text_color(c(ON_ACCENT))
                    .text_sm()
                    .shadow(glow(ACCENT, 0.45, 12.0, 0.0))
                    .hover(|s| s.bg(c(ACCENT_HOVER)))
                    .child("▶")
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.launch(&id_play, None, false, window, cx);
                    })),
            )
    }

    fn render_console_card(&mut self, i: usize, sys: SystemId, n: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let def = sys.def();
        let color = def.color;
        div()
            .id(("console", i))
            .relative()
            .flex_none()
            .w(px(178.))
            .h(px(100.))
            .rounded(r_lg())
            .overflow_hidden()
            .bg(gradient(135.0, lighten(color, 0.05), darken(color, 0.5)))
            .border_1()
            .border_color(ca(0xffffff, 0.1))
            .cursor_pointer()
            .hover(move |s| s.shadow(glow(color, 0.6, 22.0, 0.0)).border_color(ca(0xffffff, 0.35)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.section = Section::System(sys);
                this.selected = None;
                this.leave_settings(window, cx);
            }))
            .child(
                div()
                    .absolute()
                    .right(px(-6.))
                    .bottom(px(-18.))
                    .text_size(px(64.))
                    .font_weight(FontWeight::BLACK)
                    .text_color(ca(0xffffff, 0.14))
                    .child(def.short),
            )
            .child(
                div()
                    .relative()
                    .size_full()
                    .flex()
                    .flex_col()
                    .justify_between()
                    .p_3()
                    .child(div().text_lg().font_weight(FontWeight::BOLD).text_color(c(0xffffff)).child(def.short))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_xs().text_color(ca(0xffffff, 0.85)).truncate().child(def.name))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(ca(0xffffff, 0.6))
                                    .child(format!("{n} game{}", if n == 1 { "" } else { "s" })),
                            ),
                    ),
            )
    }

    pub fn render_card(&mut self, g: &GameEntry, grid: Grid, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.as_deref() == Some(g.id.as_str());
        let cover = self.images.cover(&self.paths, g);
        let sys = g.system.def();
        let color = sys.color;
        let group = SharedString::from(format!("card-{}", g.id));
        let (id_sel, id_play, id_menu, id_menu2) = (g.id.clone(), g.id.clone(), g.id.clone(), g.id.clone());
        let meta = if g.playtime_secs >= 60 {
            format!("{} · {}", sys.short, g.playtime_label())
        } else {
            sys.short.to_string()
        };

        // Inside the 2px border; GPUI clips children to rectangles, so each
        // layer gets its own rounding.
        let r = px(f32::from(r_lg()) - 2.0);
        let (art_top, art_bottom) = if grid.poster { (r, r) } else { (r, px(0.)) };
        let art_inner = match cover {
            Some(img_data) => img(ImageSource::Render(img_data))
                .size_full()
                .rounded_t(art_top)
                .rounded_b(art_bottom)
                .object_fit(ObjectFit::Cover)
                .into_any_element(),
            None => div()
                .size_full()
                .relative()
                .rounded_t(art_top)
                .rounded_b(art_bottom)
                .bg(gradient(150.0, mix(color, ACCENT, 0.2), darken(color, 0.62)))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .pb(px(if grid.poster { grid.card_h * 0.18 } else { 0.0 }))
                        .text_size(px((grid.card_w * 0.2).clamp(22.0, 56.0)))
                        .font_weight(FontWeight::BOLD)
                        .text_color(ca(0xffffff, 0.9))
                        .child(initials(&g.title)),
                )
                .into_any_element(),
        };

        let play = div()
            .id(SharedString::from(format!("play-{}", g.id)))
            .absolute()
            .top(px(grid.art_h / 2.0 - 26.0))
            .left(px(grid.card_w / 2.0 - 26.0))
            .size(px(52.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(c(ACCENT))
            .text_color(c(ON_ACCENT))
            .text_lg()
            .shadow(glow(ACCENT, 0.6, 18.0, 0.0))
            .opacity(0.0)
            .group_hover(group.clone(), |s| s.opacity(1.0))
            .hover(|s| s.bg(c(ACCENT_HOVER)))
            .child("▶")
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.selected = Some(id_play.clone());
                this.launch(&id_play, None, false, window, cx);
            }));
        let more = div()
            .id(SharedString::from(format!("more-{}", g.id)))
            .absolute()
            .top(px(8.))
            .right(px(8.))
            .size(px(28.))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(ca(0x000000, 0.55))
            .text_color(c(0xffffff))
            .text_sm()
            .opacity(0.0)
            .group_hover(group.clone(), |s| s.opacity(1.0))
            .hover(|s| s.bg(ca(0x000000, 0.8)))
            .child("⋯")
            .on_click(cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.open_game_menu(&id_menu, cx);
            }));
        let badge = div()
            .absolute()
            .top(px(8.))
            .left(px(8.))
            .flex()
            .items_center()
            .gap_1()
            .px(px(7.))
            .py(px(2.))
            .rounded_full()
            .bg(ca(0x000000, 0.55))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(c(0xffffff))
            .child(div().size(px(6.)).rounded_full().bg(c(color)))
            .child(sys.short);
        let star = div().absolute().top(px(40.)).right(px(12.)).text_color(c(WARN)).text_sm().child("★");

        let card = div()
            .id(SharedString::from(format!("card-{}", g.id)))
            .group(group)
            .relative()
            .flex_none()
            .w(px(grid.card_w))
            .h(px(grid.card_h))
            .rounded(r_lg())
            .overflow_hidden()
            .bg(c(CARD))
            .border_2()
            .border_color(if selected { c(ACCENT) } else { ca(BORDER, 0.5) })
            .when(selected, |d| d.shadow(glow(ACCENT, 0.45, 18.0, 0.0)))
            .cursor_pointer()
            .hover(|s| s.border_color(ca(ACCENT, 0.7)).shadow(glow(ACCENT, 0.25, 16.0, 0.0)))
            .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                this.select_game(&id_sel, cx);
                if e.click_count() >= 2 {
                    this.launch(&id_sel, None, false, window, cx);
                }
            }))
            .on_mouse_down(MouseButton::Right, cx.listener(move |this, _, _, cx| this.open_game_menu(&id_menu2, cx)));

        if grid.poster {
            card.child(div().absolute().inset_0().child(art_inner))
                .child(div().absolute().left_0().right_0().bottom_0().h(relative(0.55)).rounded_b(r).bg(
                    linear_gradient(
                        180.0,
                        linear_color_stop(ca(0x000000, 0.0), 0.0),
                        linear_color_stop(ca(0x000000, 0.88), 0.85),
                    ),
                ))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .p_3()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c(0xffffff))
                                .line_clamp(2)
                                .child(g.title.clone()),
                        )
                        .child(div().text_xs().text_color(ca(0xffffff, 0.65)).truncate().child(meta)),
                )
                .child(badge)
                .when(g.favorite, |d| d.child(star))
                .child(more)
                .child(play)
        } else {
            card.flex()
                .flex_col()
                .child(
                    div().relative().w_full().h(px(grid.art_h)).rounded_t(r).overflow_hidden().child(art_inner).child(
                        div().absolute().left_0().right_0().bottom_0().h(px(3.)).bg(gradient(90.0, color, ACCENT)),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .px_3()
                        .py(px(9.))
                        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).truncate().child(g.title.clone()))
                        .child(div().text_xs().text_color(c(TEXT_FAINT)).truncate().child(meta)),
                )
                .child(badge)
                .when(g.favorite, |d| d.child(star))
                .child(more)
                .child(play)
        }
    }

    /// The panel on the right: the selected game and library totals.
    pub fn render_details(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let shell = div()
            .id("details")
            .w(px(DETAILS_W))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded(r_xl())
            .bg(c(RAIL))
            .border_1()
            .border_color(ca(BORDER, 0.7))
            .overflow_y_scroll();
        let total_secs: u64 = self.library.games.iter().map(|g| g.playtime_secs).sum();
        let mut systems: Vec<SystemId> = self.library.games.iter().map(|g| g.system).collect();
        systems.sort_by_key(|s| s.slug());
        systems.dedup();
        let summary = panel()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_xs().font_weight(FontWeight::BOLD).text_color(c(ACCENT)).child("LIBRARY"))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(stat_tile(self.library.games.len().to_string(), "games", ACCENT))
                    .child(stat_tile(systems.len().to_string(), "consoles", ACCENT_2))
                    .child(stat_tile(hours(total_secs), "played", HOT)),
            );

        let Some(g) = self.focused_game() else {
            return shell
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_sm()
                        .text_color(c(TEXT_FAINT))
                        .child("Select a game"),
                )
                .child(summary);
        };
        let sys = g.system.def();
        let cover = self.images.cover(&self.paths, &g);
        let core = self.core_for(&g, None);
        let core_label = core.as_deref().map(|id| self.core_display_name(id));
        let (id_play, id_fav, id_menu, id_del) = (g.id.clone(), g.id.clone(), g.id.clone(), g.id.clone());
        let path = g.path.clone();
        let file_name = g.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();

        let art = div()
            .relative()
            .w_full()
            .h(px(164.))
            .flex_none()
            .rounded(r_lg())
            .overflow_hidden()
            .bg(gradient(150.0, mix(sys.color, ACCENT, 0.2), darken(sys.color, 0.6)))
            .child(match cover {
                Some(img_data) => img(ImageSource::Render(img_data))
                    .size_full()
                    .rounded(r_lg())
                    .object_fit(ObjectFit::Cover)
                    .into_any_element(),
                None => div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(48.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(ca(0xffffff, 0.9))
                    .child(initials(&g.title))
                    .into_any_element(),
            })
            .child(
                div()
                    .absolute()
                    .left(r_lg())
                    .right(r_lg())
                    .bottom_0()
                    .h(px(3.))
                    .rounded_full()
                    .bg(gradient(90.0, sys.color, ACCENT)),
            );

        let rows = div()
            .flex()
            .flex_col()
            .child(info_row("Played", g.playtime_label()))
            .child(info_row("Sessions", g.play_count.to_string()))
            .child(info_row("Last played", g.last_played.map(ago).unwrap_or_else(|| "never".into())))
            .child(info_row("Added", ago(g.added)))
            .child(info_row("Size", size_label(g.size)))
            .child(match core_label {
                Some(name) => info_row("Core", name),
                None => info_row("Core", "none installed".to_string()).text_color(c(WARN)),
            });

        shell
            .child(art)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_lg().font_weight(FontWeight::BOLD).line_clamp(2).child(g.title.clone()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_sm()
                            .text_color(c(TEXT_DIM))
                            .child(div().size(px(8.)).rounded_full().bg(c(sys.color)))
                            .child(sys.name)
                            .when(g.favorite, |d| d.child(div().text_color(c(WARN)).child("★"))),
                    ),
            )
            .child(
                button(
                    "details-play",
                    "▶  Play",
                    Kind::Hot,
                    cx.listener(move |this, _, window, cx| {
                        this.launch(&id_play, None, false, window, cx);
                    }),
                )
                .w_full()
                .h(px(40.)),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        button(
                            "details-fav",
                            if g.favorite { "★ Favorite" } else { "☆ Favorite" },
                            Kind::Secondary,
                            cx.listener(move |this, _, _, cx| this.toggle_favorite(&id_fav, cx)),
                        )
                        .flex_1(),
                    )
                    .child(button(
                        "details-menu",
                        "Cores…",
                        Kind::Secondary,
                        cx.listener(move |this, _, _, cx| this.open_game_menu(&id_menu, cx)),
                    ))
                    .child(button(
                        "details-del",
                        "🗑",
                        Kind::Danger,
                        cx.listener(move |this, _, _, cx| this.ask_delete(&id_del, cx)),
                    )),
            )
            .child(panel().px_3().py_1().child(rows))
            .child(
                div()
                    .id("details-file")
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .text_color(c(TEXT_FAINT))
                    .cursor_pointer()
                    .hover(|s| s.text_color(c(TEXT_DIM)))
                    .on_click(move |_, _, cx| cx.reveal_path(&path))
                    .child(div().flex_1().truncate().child(file_name))
                    .child(div().flex_none().child(REVEAL_LABEL)),
            )
            .child(div().flex_1())
            .child(summary)
    }

    fn render_empty(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let roms = self.paths.roms.clone();
        div().flex_1().flex().items_center().justify_center().p_6().child(
            div()
                .w(px(580.))
                .max_w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .p_8()
                .rounded(r_xl())
                .bg(gradient(160.0, mix(SURFACE, ACCENT, 0.1), SURFACE))
                .border_2()
                .border_dashed()
                .border_color(ca(ACCENT, 0.4))
                .child(
                    div()
                        .size(px(64.))
                        .rounded(r_lg())
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(30.))
                        .bg(gradient(135.0, ACCENT, ACCENT_2))
                        .shadow(glow(ACCENT, 0.5, 24.0, 0.0))
                        .child("🎮"),
                )
                .child(div().text_xl().font_weight(FontWeight::BOLD).child("Your library is empty"))
                .child(
                    div()
                        .text_sm()
                        .text_color(c(TEXT_DIM))
                        .text_center()
                        .child("Drop game files or folders onto this window, open a game, or add a folder that RetroHub should scan."),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap_2()
                        .pt_2()
                        .child(button("empty-open", "Open Game", Kind::Hot, cx.listener(|this, _, window, cx| {
                            this.pick_and_open(window, cx)
                        })))
                        .child(button("empty-folder", "Add folder", Kind::Secondary, cx.listener(|this, _, _, cx| {
                            this.pick_rom_folder(cx)
                        })))
                        .child(button("empty-roms", "Open games folder", Kind::Ghost, cx.listener(move |_, _, _, cx| {
                            let _ = std::fs::create_dir_all(&roms);
                            cx.open_with_system(&roms);
                        }))),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(c(TEXT_FAINT))
                        .child(format!("Default games folder: {}", self.paths.roms.display())),
                ),
        )
    }
}

/// A titled horizontal strip.
fn strip(title: &str, count: Option<usize>, row: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().text_lg().font_weight(FontWeight::BOLD).child(title.to_string()))
                .when_some(count, |d, n| d.child(chip(n.to_string(), ACCENT_2))),
        )
        .child(row)
}

/// Square cover thumbnail (or a coloured tile with initials).
fn thumb(cover: Option<std::sync::Arc<RenderImage>>, g: &GameEntry, size: f32) -> impl IntoElement {
    let color = g.system.def().color;
    div()
        .flex_none()
        .size(px(size))
        .rounded(r_md())
        .overflow_hidden()
        .bg(gradient(135.0, mix(color, ACCENT, 0.2), darken(color, 0.55)))
        .child(match cover {
            Some(img_data) => img(ImageSource::Render(img_data))
                .size_full()
                .rounded(r_md())
                .object_fit(ObjectFit::Cover)
                .into_any_element(),
            None => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .font_weight(FontWeight::BOLD)
                .text_color(ca(0xffffff, 0.9))
                .child(initials(&g.title))
                .into_any_element(),
        })
}

fn info_row(label: &str, value: String) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .py(px(5.))
        .border_b_1()
        .border_color(ca(BORDER, 0.5))
        .text_sm()
        .child(div().text_color(c(TEXT_FAINT)).child(label.to_string()))
        .child(div().truncate().child(value))
}

fn stat_tile(value: String, label: &str, color: u32) -> Div {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.))
        .py_2()
        .rounded(r_md())
        .bg(ca(color, 0.12))
        .border_1()
        .border_color(ca(color, 0.25))
        .child(div().text_lg().font_weight(FontWeight::BOLD).text_color(c(color)).child(value))
        .child(div().text_xs().text_color(c(TEXT_DIM)).child(label.to_string()))
}

fn banner(color: u32, title: &str, body: &str) -> impl IntoElement {
    div()
        .p_4()
        .rounded(r_lg())
        .bg(ca(color, 0.12))
        .border_1()
        .border_color(ca(color, 0.4))
        .flex()
        .flex_col()
        .gap_1()
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(c(color)).child(title.to_string()))
        .child(div().text_xs().text_color(c(TEXT_DIM)).child(body.to_string()))
}

fn hours(secs: u64) -> String {
    let h = secs / 3600;
    if h > 0 {
        format!("{h}h")
    } else {
        format!("{}m", secs / 60)
    }
}

fn size_label(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= 1024.0 * MB {
        format!("{:.1} GB", b / (1024.0 * MB))
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else {
        format!("{} KB", (bytes / 1024).max(1))
    }
}
