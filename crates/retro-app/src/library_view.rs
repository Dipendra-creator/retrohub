//! The game library: search, sorting, "recently played" and the cover grid.

use crate::app::*;
use crate::render::SIDEBAR_W;
use crate::theme::*;
use crate::widgets::*;
use gpui_kit::prelude::*;
use gpui_kit::*;
use retro_common::library::GameEntry;
use std::rc::Rc;

const CARD_W: f32 = 176.0;
const ART_H: f32 = 132.0;
const CARD_H: f32 = ART_H + 54.0;
const GAP: f32 = 16.0;
const PAD: f32 = 24.0;

impl RetroHub {
    pub fn render_library(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let avail = f32::from(window.viewport_size().width) - SIDEBAR_W - PAD * 2.0;
        self.grid_cols = (((avail + GAP) / (CARD_W + GAP)).floor() as usize).max(1);

        let games: Vec<GameEntry> = self.visible_games().into_iter().cloned().collect();
        let show_recent = self.section == Section::All && self.query.is_empty();
        let recent: Vec<GameEntry> = if show_recent {
            self.library.recent(self.grid_cols.min(8)).into_iter().cloned().collect()
        } else {
            Vec::new()
        };
        let heading = match self.section {
            Section::All => "All games".to_string(),
            Section::Recent => "Recently played".to_string(),
            Section::Favorites => "Favorites".to_string(),
            Section::System(s) => s.name().to_string(),
        };

        let mut col = div().size_full().flex().flex_col().child(self.render_toolbar(window, cx));

        if self.cores.cores.is_empty() {
            col = col.child(banner(
                WARN,
                "No emulator cores installed",
                &format!(
                    "Run ./scripts/download-cores.sh in a terminal (cores go to {}), then Settings → Cores → Rescan.",
                    self.paths.cores.display()
                ),
            ));
        }

        if self.library.games.is_empty() && !self.scanning {
            return col.child(self.render_empty(cx));
        }

        if !recent.is_empty() {
            let mut row = div().flex().gap(px(GAP)).px(px(PAD));
            for g in &recent {
                row = row.child(self.render_card(g, "recent", cx));
            }
            col = col.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pt_2()
                    .child(
                        div()
                            .px(px(PAD))
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(TEXT_DIM))
                            .child("Recently played"),
                    )
                    .child(row),
            );
        }

        col = col.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .px(px(PAD))
                .pt_4()
                .pb_2()
                .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT_DIM)).child(heading))
                .child(div().text_xs().text_color(c(TEXT_FAINT)).child(format!("{}", games.len())))
                .when(self.scanning, |d| d.child(chip("scanning…", ACCENT))),
        );

        if games.is_empty() {
            let msg = if self.query.is_empty() {
                "Nothing here yet.".to_string()
            } else {
                format!("No games match \"{}\".", self.query)
            };
            return col.child(div().px(px(PAD)).py_8().text_color(c(TEXT_FAINT)).child(msg));
        }

        let cols = self.grid_cols;
        let rows = games.len().div_ceil(cols);
        let games = Rc::new(games);
        let list = uniform_list(
            "game-grid",
            rows,
            cx.processor(move |this, range: std::ops::Range<usize>, _window, cx| {
                range
                    .map(|row| {
                        let mut r = div().flex().gap(px(GAP)).px(px(PAD)).pb(px(GAP)).h(px(CARD_H + GAP));
                        for g in games.iter().skip(row * cols).take(cols) {
                            r = r.child(this.render_card(g, "grid", cx));
                        }
                        r
                    })
                    .collect()
            }),
        )
        .track_scroll(&self.grid_scroll)
        .flex_1();
        col.child(list)
    }

    fn render_toolbar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
            .flex_1()
            .max_w(px(420.))
            .h(px(32.))
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .rounded_md()
            .bg(c(PANEL_2))
            .border_1()
            .border_color(c(if focused { ACCENT } else { BORDER }))
            .cursor_text()
            .child(div().text_color(c(TEXT_FAINT)).text_sm().child("⌕"))
            .child(if self.query.is_empty() && !focused {
                div().text_sm().text_color(c(TEXT_FAINT)).child("Search games, consoles, genres…  ( / )")
            } else {
                div()
                    .flex()
                    .items_center()
                    .text_sm()
                    .child(self.query.clone())
                    .when(focused, |d| d.child(div().w(px(1.5)).h(px(16.)).bg(c(ACCENT))))
            })
            .when(!self.query.is_empty(), |d| {
                d.child(
                    div().id("search-clear").ml_auto().text_color(c(TEXT_FAINT)).cursor_pointer().child("✕").on_click(
                        cx.listener(|this, _, _, cx| {
                            this.query.clear();
                            cx.notify();
                        }),
                    ),
                )
            });

        div()
            .flex()
            .items_center()
            .gap_3()
            .px(px(PAD))
            .py_3()
            .border_b_1()
            .border_color(c(BORDER))
            .child(search)
            .child(div().flex_1())
            .child(segmented("sort", &SortMode::ALL.map(|s| s.label()), sort_idx, on_sort))
            .child(button(
                "rescan",
                if self.scanning { "Scanning…" } else { "Rescan" },
                Kind::Secondary,
                cx.listener(|this, _, _, cx| this.rescan(true, cx)),
            ))
            .child(button(
                "add-folder",
                "Add folder",
                Kind::Secondary,
                cx.listener(|this, _, _, cx| this.pick_rom_folder(cx)),
            ))
    }

    fn render_card(&mut self, g: &GameEntry, prefix: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected.as_deref() == Some(g.id.as_str());
        let cover = self.images.cover(&self.paths, g);
        let sys = g.system.def();
        let color = sys.color;
        let id_launch = g.id.clone();
        let id_menu = g.id.clone();
        let meta = if g.playtime_secs >= 60 {
            format!("{} · {}", sys.short, g.playtime_label())
        } else {
            sys.short.to_string()
        };

        let art = div()
            .relative()
            .w_full()
            .h(px(ART_H))
            .overflow_hidden()
            .bg(c(darken(color, 0.55)))
            .child(match cover {
                Some(img_data) => {
                    img(ImageSource::Render(img_data)).size_full().object_fit(ObjectFit::Cover).into_any_element()
                }
                None => div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(ca(0xffffff, 0.85))
                            .child(initials(&g.title)),
                    )
                    .child(div().text_xs().text_color(ca(0xffffff, 0.5)).child(sys.name))
                    .into_any_element(),
            })
            .child(
                div()
                    .absolute()
                    .top_2()
                    .left_2()
                    .px(px(6.))
                    .py(px(1.))
                    .rounded(px(4.))
                    .bg(ca(0x000000, 0.6))
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(0xffffff))
                    .child(sys.short),
            )
            .when(g.favorite, |d| d.child(div().absolute().top_2().right_2().text_color(c(WARN)).child("★")))
            .child(div().absolute().left_0().right_0().bottom_0().h(px(3.)).bg(c(color)));

        div()
            .id(SharedString::from(format!("{prefix}-{}", g.id)))
            .w(px(CARD_W))
            .h(px(CARD_H))
            .flex_none()
            .flex()
            .flex_col()
            .rounded_lg()
            .overflow_hidden()
            .bg(c(CARD))
            .border_2()
            .border_color(if selected { c(ACCENT) } else { ca(0x000000, 0.0) })
            .cursor_pointer()
            .hover(|s| s.bg(c(CARD_HOVER)).border_color(ca(ACCENT, 0.6)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.selected = Some(id_launch.clone());
                this.launch(&id_launch, None, false, window, cx);
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, _, _, cx| {
                    this.selected = Some(id_menu.clone());
                    this.dialog = Some(Dialog::GameMenu { game_id: id_menu.clone() });
                    cx.notify();
                }),
            )
            .child(art)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .px_2()
                    .py(px(7.))
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).truncate().child(g.title.clone()))
                    .child(div().text_xs().text_color(c(TEXT_FAINT)).truncate().child(meta)),
            )
    }

    fn render_empty(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let roms = self.paths.roms.clone();
        div().flex_1().flex().items_center().justify_center().child(
            div()
                .w(px(560.))
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .p_8()
                .rounded_xl()
                .border_2()
                .border_dashed()
                .border_color(c(BORDER))
                .child(div().text_3xl().child("🎮"))
                .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child("Your library is empty"))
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
                        .gap_2()
                        .pt_2()
                        .child(button("empty-open", "Open game…", Kind::Primary, cx.listener(|this, _, window, cx| {
                            this.pick_and_open(window, cx)
                        })))
                        .child(button("empty-folder", "Add folder", Kind::Secondary, cx.listener(|this, _, _, cx| {
                            this.pick_rom_folder(cx)
                        })))
                        .child(button("empty-roms", "Open ROMs folder", Kind::Ghost, cx.listener(move |_, _, _, cx| {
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

fn banner(color: u32, title: &str, body: &str) -> impl IntoElement {
    div()
        .mx(px(PAD))
        .mt_3()
        .p_3()
        .rounded_md()
        .bg(ca(color, 0.12))
        .border_1()
        .border_color(ca(color, 0.4))
        .flex()
        .flex_col()
        .gap_1()
        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(c(color)).child(title.to_string()))
        .child(div().text_xs().text_color(c(TEXT_DIM)).child(body.to_string()))
}

fn initials(title: &str) -> String {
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
