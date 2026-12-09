//! Settings: general, video, audio, controls (mapping with press-to-bind),
//! cores (preferred core per console, options) and BIOS status.

use crate::app::*;
use crate::theme::*;
use crate::widgets::*;
use gpui_kit::prelude::*;
use gpui_kit::*;
use retro_common::bios;
use retro_common::config::{
    AppearanceConfig, CardSize, CardStyle, CornerStyle, InputConfig, RetroButton, ScaleMode, ShaderMode,
};
use retro_common::system::{SystemId, BIOS};
use retro_input::{PadInfo, PadLive};
use std::collections::HashSet;
use std::rc::Rc;
use std::time::{Duration, Instant};

type Setter = SelectFn;

impl RetroHub {
    pub fn render_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut tabs = div()
            .flex()
            .flex_wrap()
            .gap(px(3.))
            .p(px(3.))
            .rounded(r_lg())
            .bg(c(PANEL_2))
            .border_1()
            .border_color(c(BORDER));
        for (i, tab) in SettingsTab::ALL.into_iter().enumerate() {
            let active = tab == self.settings_tab;
            tabs = tabs.child(
                div()
                    .id(("tab", i))
                    .px_3()
                    .py(px(6.))
                    .rounded(r_md())
                    .text_sm()
                    .cursor_pointer()
                    .when(active, |d| {
                        d.bg(c(ACCENT))
                            .text_color(c(ON_ACCENT))
                            .font_weight(FontWeight::MEDIUM)
                            .shadow(glow(ACCENT, 0.35, 12.0, 0.0))
                    })
                    .when(!active, |d| d.text_color(c(TEXT_DIM)).hover(|s| s.bg(c(CARD_HOVER)).text_color(c(TEXT))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings_tab = tab;
                        this.capture = None;
                        this.color_edit = None;
                        cx.notify();
                    }))
                    .child(tab.label()),
            );
        }

        let content = match self.settings_tab {
            SettingsTab::General => self.settings_general(cx).into_any_element(),
            SettingsTab::Appearance => self.settings_appearance(cx).into_any_element(),
            SettingsTab::Video => self.settings_video(cx).into_any_element(),
            SettingsTab::Audio => self.settings_audio(cx).into_any_element(),
            SettingsTab::Input => self.settings_input(window, cx).into_any_element(),
            SettingsTab::Cores => self.settings_cores(cx).into_any_element(),
            SettingsTab::Bios => self.settings_bios(cx).into_any_element(),
            SettingsTab::Updates => self.settings_updates(cx).into_any_element(),
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_4()
                    .px(px(28.))
                    .pt(px(22.))
                    .pb(px(16.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_2xl().font_weight(FontWeight::BOLD).child("Settings"))
                            .child(div().text_xs().text_color(c(TEXT_FAINT)).child("Changes apply right away")),
                    )
                    .child(tabs)
                    .child(div().flex_1())
                    .child(button(
                        "settings-done",
                        if self.game.is_some() { "Back to game" } else { "Done" },
                        Kind::Primary,
                        cx.listener(|this, _, window, cx| this.leave_settings(window, cx)),
                    )),
            )
            .child(
                div()
                    .id("settings-scroll")
                    .flex_1()
                    .overflow_y_scroll()
                    .px(px(28.))
                    .pb_8()
                    .child(div().max_w(px(860.)).child(content)),
            )
    }

    /// Edit the appearance and apply it.
    fn appearance(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut AppearanceConfig)) {
        f(&mut self.config.appearance);
        self.page_key = 0;
        self.apply_config();
        cx.notify();
    }

    fn settings_appearance(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let a = self.config.appearance.clone();

        // Themes.
        let mut presets = div().flex().flex_wrap().gap_3();
        for (i, p) in PRESETS.iter().enumerate() {
            let pal = p.palette;
            let at = |t: u32| pal[(t - BG) as usize];
            let active = a.theme == p.id && a.accent.is_none() && a.colors.is_empty();
            let current = a.theme == p.id;
            let id = p.id;
            presets = presets.child(
                div()
                    .id(("preset", i))
                    .w(px(196.))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p(px(8.))
                    .rounded(r_lg())
                    .bg(c(PANEL))
                    .border_2()
                    .border_color(if current { c(ACCENT) } else { ca(BORDER, 0.6) })
                    .when(current, |d| d.shadow(glow(ACCENT, 0.3, 14.0, 0.0)))
                    .cursor_pointer()
                    .hover(|s| s.border_color(ca(ACCENT, 0.6)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.color_edit = None;
                        this.appearance(cx, |a| {
                            a.theme = id.to_string();
                            a.accent = None;
                            a.colors.clear();
                        });
                    }))
                    // A miniature of the layout in the theme's colours.
                    .child(
                        div()
                            .h(px(92.))
                            .rounded(r_md())
                            .overflow_hidden()
                            .flex()
                            .gap(px(5.))
                            .p(px(5.))
                            .bg(rgb(at(BG)))
                            .child(
                                div()
                                    .w(px(16.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(div().size(px(16.)).rounded(px(4.)).bg(rgb(at(ACCENT))))
                                    .child(div().size(px(16.)).rounded(px(4.)).bg(rgb(at(PANEL_2))))
                                    .child(div().size(px(16.)).rounded(px(4.)).bg(rgb(at(PANEL_2)))),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .rounded(px(5.))
                                    .bg(rgb(at(SURFACE)))
                                    .p(px(5.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(
                                        div()
                                            .h(px(28.))
                                            .rounded(px(4.))
                                            .bg(linear_gradient(
                                                120.0,
                                                linear_color_stop(rgb(at(ACCENT)), 0.0),
                                                linear_color_stop(rgb(at(ACCENT_2)), 1.0),
                                            ))
                                            .flex()
                                            .items_end()
                                            .p(px(3.))
                                            .child(div().w(px(18.)).h(px(6.)).rounded_full().bg(rgb(at(HOT)))),
                                    )
                                    .child(div().flex().gap(px(4.)).children(
                                        (0..4).map(|_| div().flex_1().h(px(34.)).rounded(px(3.)).bg(rgb(at(CARD)))),
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(p.name))
                            .when(active, |d| d.child(chip("active", ACCENT)))
                            .when(current && !active, |d| d.child(chip("customized", ACCENT_2))),
                    ),
            );
        }

        // Accent.
        const ACCENTS: [u32; 14] = [
            0x4a7dff, 0x6366f1, 0x8b5cf6, 0xd946ef, 0xec4899, 0xf43f5e, 0xff6b35, 0xf5a524, 0xfacc15, 0x84cc16,
            0x22c55e, 0x14b8a6, 0x22b8e6, 0xe2e8f0,
        ];
        let theme_accent = preset(&a.theme).palette[(ACCENT - BG) as usize];
        let current_accent = a.accent.as_deref().and_then(parse_hex);
        let swatch = |id: (&'static str, usize), color: u32, active: bool| {
            div()
                .id(id)
                .size(px(30.))
                .rounded_full()
                .bg(rgb(color))
                .border_2()
                .border_color(if active { c(TEXT) } else { ca(0x000000, 0.0) })
                .when(active, |d| d.shadow(glow(color, 0.6, 12.0, 0.0)))
                .cursor_pointer()
                .hover(|s| s.border_color(ca(TEXT, 0.6)))
        };
        let mut accents = div().flex().flex_wrap().items_center().gap_2().child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .pr_2()
                .child(swatch(("accent-theme", 0), theme_accent, current_accent.is_none()).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.color_edit = None;
                        this.appearance(cx, |a| {
                            a.accent = None;
                            a.colors.remove("accent");
                        })
                    },
                )))
                .child(div().text_xs().text_color(c(TEXT_FAINT)).child("Theme")),
        );
        for (i, color) in ACCENTS.into_iter().enumerate() {
            accents = accents.child(swatch(("accent", i), color, current_accent == Some(color)).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.color_edit = None;
                    this.appearance(cx, |a| {
                        a.accent = Some(hex_string(color));
                        a.colors.remove("accent");
                    })
                },
            )));
        }

        // Every colour, editable.
        let mut colors = div().flex().flex_wrap().gap_2();
        for (i, (name, label)) in TOKENS.iter().enumerate() {
            let token = BG + i as u32;
            let value = resolve(token);
            let custom = a.colors.contains_key(*name) || (*name == "accent" && a.accent.is_some());
            let editing = self.color_edit.map(|e| e.token) == Some(i);
            colors = colors.child(
                div()
                    .id(("color", i))
                    .w(px(206.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .p(px(6.))
                    .rounded(r_md())
                    .bg(c(PANEL))
                    .border_1()
                    .border_color(if editing { c(ACCENT) } else { ca(BORDER, 0.6) })
                    .cursor_pointer()
                    .hover(|s| s.border_color(ca(ACCENT, 0.6)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.color_edit.map(|e| e.token) == Some(i) {
                            this.color_edit = None;
                        } else {
                            let (h, s, l) = hex_to_hsl(value);
                            this.color_edit = Some(ColorEdit { token: i, h, s, l });
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex_none()
                            .size(px(26.))
                            .rounded(r_sm())
                            .bg(rgb(value))
                            .border_1()
                            .border_color(ca(TEXT, 0.2)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().text_xs().truncate().child(*label))
                            .child(div().text_xs().text_color(c(TEXT_FAINT)).child(hex_string(value))),
                    )
                    .when(custom, |d| d.child(div().size(px(6.)).rounded_full().bg(c(ACCENT_2)))),
            );
        }
        let editor = self.color_edit.map(|e| self.color_editor(e, cx).into_any_element());

        // Shape and size.
        let corners = [CornerStyle::Sharp, CornerStyle::Rounded, CornerStyle::Round];
        let sizes = [CardSize::Small, CardSize::Medium, CardSize::Large];
        let styles = [CardStyle::Poster, CardStyle::Classic];
        let pick = |cx: &mut Context<Self>, f: fn(&mut AppearanceConfig, usize)| -> SelectFn {
            let weak = cx.weak_entity();
            Rc::new(move |i, _, cx| {
                let _ = weak.update(cx, |this, cx| this.appearance(cx, |a| f(a, i)));
            })
        };
        let scale = a.font_scale();
        let rail_labels = Self::flag(
            "ap-rail",
            "Labels in the side rail",
            "Show names next to the icons on the left.",
            a.rail_labels,
            cx,
            |a| a.rail_labels = !a.rail_labels,
        );
        let hero = Self::flag(
            "ap-hero",
            "Featured banner",
            "The large banner with your last played game.",
            a.show_hero,
            cx,
            |a| a.show_hero = !a.show_hero,
        );
        let cont =
            Self::flag("ap-cont", "Continue playing", "A row of recently played games.", a.show_continue, cx, |a| {
                a.show_continue = !a.show_continue
            });
        let cons = Self::flag(
            "ap-cons",
            "Console cards",
            "A row of the consoles in your library.",
            a.show_consoles,
            cx,
            |a| a.show_consoles = !a.show_consoles,
        );
        let det = Self::flag(
            "ap-det",
            "Details panel",
            "Selected game on the right (on wide windows).",
            a.show_details,
            cx,
            |a| a.show_details = !a.show_details,
        );
        let glow_row =
            Self::flag("ap-glow", "Background glow", "Soft coloured light behind the panels.", a.glow, cx, |a| {
                a.glow = !a.glow
            });

        div()
            .flex()
            .flex_col()
            .child(section_title("Theme"))
            .child(div().pb_2().text_xs().text_color(c(TEXT_FAINT)).child("Picking a theme clears custom colours."))
            .child(presets)
            .child(section_title("Accent colour"))
            .child(accents)
            .child(section_title("Colours"))
            .child(
                div()
                    .pb_2()
                    .text_xs()
                    .text_color(c(TEXT_FAINT))
                    .child("Click a colour to change it. A dot marks colours you changed."),
            )
            .child(colors)
            .children(editor)
            .child(section_title("Shape & size"))
            .child(setting_row(
                "Corners",
                None,
                segmented(
                    "ap-corners",
                    &["Sharp", "Rounded", "Round"],
                    corners.iter().position(|x| *x == a.corners).unwrap_or(1),
                    pick(cx, |a, i| a.corners = [CornerStyle::Sharp, CornerStyle::Rounded, CornerStyle::Round][i]),
                ),
            ))
            .child(setting_row(
                "Text size",
                None,
                stepper(
                    "ap-font",
                    format!("{}%", (scale * 100.0).round()),
                    cx.listener(|this, _, _, cx| {
                        this.appearance(cx, |a| {
                            a.font_scale = (a.font_scale() - 0.05).max(AppearanceConfig::FONT_SCALE_MIN)
                        })
                    }),
                    cx.listener(|this, _, _, cx| {
                        this.appearance(cx, |a| {
                            a.font_scale = (a.font_scale() + 0.05).min(AppearanceConfig::FONT_SCALE_MAX)
                        })
                    }),
                ),
            ))
            .child(setting_row(
                "Game cards",
                None,
                segmented(
                    "ap-card-size",
                    &["Small", "Medium", "Large"],
                    sizes.iter().position(|x| *x == a.card_size).unwrap_or(1),
                    pick(cx, |a, i| a.card_size = [CardSize::Small, CardSize::Medium, CardSize::Large][i]),
                ),
            ))
            .child(setting_row(
                "Card style",
                Some("Poster puts the title over the artwork."),
                segmented(
                    "ap-card-style",
                    &["Poster", "Classic"],
                    styles.iter().position(|x| *x == a.card_style).unwrap_or(0),
                    pick(cx, |a, i| a.card_style = [CardStyle::Poster, CardStyle::Classic][i]),
                ),
            ))
            .child(section_title("Layout"))
            .child(rail_labels)
            .child(hero)
            .child(cont)
            .child(cons)
            .child(det)
            .child(glow_row)
            .child(section_title("Share & reset"))
            .child(setting_row(
                "Copy or paste a theme",
                Some("Copies your whole appearance as text, to keep or share. Paste reads it back from the clipboard."),
                div()
                    .flex()
                    .gap_2()
                    .child(button(
                        "ap-copy",
                        "Copy",
                        Kind::Secondary,
                        cx.listener(|this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(this.config.appearance.to_text()));
                            this.toast("Theme copied to the clipboard", ToastKind::Success);
                            cx.notify();
                        }),
                    ))
                    .child(button(
                        "ap-paste",
                        "Paste",
                        Kind::Secondary,
                        cx.listener(|this, _, _, cx| {
                            let text = cx.read_from_clipboard().and_then(|c| c.text()).unwrap_or_default();
                            match AppearanceConfig::from_text(&text) {
                                Some(a) => {
                                    this.color_edit = None;
                                    this.appearance(cx, |cur| *cur = a);
                                    this.toast("Theme applied", ToastKind::Success);
                                }
                                None => this.toast("The clipboard doesn't hold a RetroHub theme", ToastKind::Error),
                            }
                            cx.notify();
                        }),
                    )),
            ))
            .child(setting_row(
                "Reset appearance",
                Some("Back to the Midnight theme with default sizes and sections."),
                button(
                    "ap-reset",
                    "Reset",
                    Kind::Danger,
                    cx.listener(|this, _, _, cx| {
                        this.color_edit = None;
                        this.appearance(cx, |a| *a = AppearanceConfig::default());
                    }),
                ),
            ))
    }

    /// An on/off appearance setting.
    fn flag(
        id: &'static str,
        title: &'static str,
        desc: &'static str,
        on: bool,
        cx: &mut Context<Self>,
        f: fn(&mut AppearanceConfig),
    ) -> Div {
        setting_row(title, Some(desc), toggle(id, on, cx.listener(move |this, _, _, cx| this.appearance(cx, f))))
    }

    /// Hue / saturation / lightness sliders for one colour.
    fn color_editor(&mut self, e: ColorEdit, cx: &mut Context<Self>) -> impl IntoElement {
        let (name, label) = TOKENS[e.token];
        let value = hsl_to_hex(e.h, e.s, e.l);
        let weak = cx.weak_entity();
        let set = move |f: fn(&mut ColorEdit, f32)| -> SlideFn {
            let weak = weak.clone();
            Rc::new(move |v, _, cx| {
                let _ = weak.update(cx, |this, cx| {
                    let Some(mut e) = this.color_edit else { return };
                    f(&mut e, v);
                    this.color_edit = Some(e);
                    let hex = hex_string(hsl_to_hex(e.h, e.s, e.l));
                    let name = TOKENS[e.token].0;
                    this.appearance(cx, |a| {
                        if name == "accent" {
                            a.accent = Some(hex);
                        } else {
                            a.colors.insert(name.to_string(), hex);
                        }
                    });
                });
            })
        };
        let hue_track = div().flex().children((0..6).map(|k| {
            let h0 = k as f32 * 60.0;
            div().flex_1().h_full().bg(linear_gradient(
                90.0,
                linear_color_stop(rgb(hsl_to_hex(h0, e.s.max(0.6), 0.5)), 0.0),
                linear_color_stop(rgb(hsl_to_hex(h0 + 60.0, e.s.max(0.6), 0.5)), 1.0),
            ))
        }));
        let sat_track = div().bg(linear_gradient(
            90.0,
            linear_color_stop(rgb(hsl_to_hex(e.h, 0.0, e.l)), 0.0),
            linear_color_stop(rgb(hsl_to_hex(e.h, 1.0, e.l)), 1.0),
        ));
        let light_track = div()
            .flex()
            .child(div().flex_1().h_full().bg(linear_gradient(
                90.0,
                linear_color_stop(rgb(0x000000), 0.0),
                linear_color_stop(rgb(hsl_to_hex(e.h, e.s, 0.5)), 1.0),
            )))
            .child(div().flex_1().h_full().bg(linear_gradient(
                90.0,
                linear_color_stop(rgb(hsl_to_hex(e.h, e.s, 0.5)), 0.0),
                linear_color_stop(rgb(0xffffff), 1.0),
            )));
        let line = |title: &'static str, slider: Stateful<Div>| {
            div()
                .flex()
                .items_center()
                .gap_3()
                .child(div().w(px(84.)).text_xs().text_color(c(TEXT_DIM)).child(title))
                .child(div().flex_1().child(slider))
        };
        let tok = e.token;
        panel()
            .mt_3()
            .p_4()
            .flex()
            .gap_4()
            .child(
                div()
                    .flex_none()
                    .size(px(96.))
                    .rounded(r_lg())
                    .bg(rgb(value))
                    .border_1()
                    .border_color(ca(TEXT, 0.2))
                    .shadow(glow(value, 0.45, 20.0, 0.0)),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).child(label))
                            .child(div().text_xs().text_color(c(TEXT_FAINT)).child(hex_string(value)))
                            .child(div().flex_1())
                            .child(button(
                                "ce-reset",
                                "Use theme colour",
                                Kind::Ghost,
                                cx.listener(move |this, _, _, cx| {
                                    this.appearance(cx, |a| {
                                        if name == "accent" {
                                            a.accent = None;
                                        }
                                        a.colors.remove(name);
                                    });
                                    let (h, s, l) = hex_to_hsl(resolve(BG + tok as u32));
                                    this.color_edit = Some(ColorEdit { token: tok, h, s, l });
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                "ce-done",
                                "Done",
                                Kind::Secondary,
                                cx.listener(|this, _, _, cx| {
                                    this.color_edit = None;
                                    cx.notify();
                                }),
                            )),
                    )
                    .child(line("Hue", slider("ce-h", e.h / 360.0, hue_track, set(|e, v| e.h = v * 360.0))))
                    .child(line("Saturation", slider("ce-s", e.s, sat_track, set(|e, v| e.s = v))))
                    .child(line("Lightness", slider("ce-l", e.l, light_track, set(|e, v| e.l = v)))),
            )
    }

    /// Helper: a closure that edits the config and re-applies it.
    fn setter(&self, cx: &mut Context<Self>, f: impl Fn(&mut RetroHub, usize) + 'static) -> Setter {
        let weak = cx.weak_entity();
        Rc::new(move |i, _, cx| {
            let _ = weak.update(cx, |this, cx| {
                f(this, i);
                this.apply_config();
                cx.notify();
            });
        })
    }

    fn settings_general(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let g = &self.config.general;
        let dirs = self.config.rom_dirs(&self.paths);
        let mut dir_list = div().flex().flex_col().gap_1();
        for (i, d) in dirs.iter().enumerate() {
            let d2 = d.clone();
            let d3 = d.clone();
            dir_list = dir_list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .rounded(r_md())
                    .bg(c(PANEL_2))
                    .child(div().flex_1().text_sm().truncate().child(d.display().to_string()))
                    .child(button(
                        ("dir-open", i),
                        "Open",
                        Kind::Ghost,
                        cx.listener(move |_, _, _, cx| cx.open_with_system(&d2)),
                    ))
                    .child(button(
                        ("dir-rm", i),
                        "Remove",
                        Kind::Ghost,
                        cx.listener(move |this, _, _, cx| {
                            if this.config.general.rom_dirs.is_empty() {
                                this.config.general.rom_dirs = this.config.rom_dirs(&this.paths);
                            }
                            this.config.general.rom_dirs.retain(|x| x != &d3);
                            this.mark_config_dirty();
                            this.rescan(true, cx);
                        }),
                    )),
            );
        }
        let root = self.paths.root.clone();
        let bios_dir = self.config.bios_dir(&self.paths);

        div()
            .flex()
            .flex_col()
            .child(section_title("Game folders"))
            .child(dir_list)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .pt_2()
                    .child(button(
                        "add-dir",
                        "Add folder…",
                        Kind::Secondary,
                        cx.listener(|this, _, _, cx| this.pick_rom_folder(cx)),
                    ))
                    .child(button(
                        "rescan-lib",
                        "Rescan library",
                        Kind::Secondary,
                        cx.listener(|this, _, _, cx| this.rescan(true, cx)),
                    )),
            )
            .child(section_title("Saves"))
            .child(setting_row(
                "Save game files next to the ROM",
                Some(
                    "Cartridge saves (.srm) go to a 'saves' folder beside each game. Off: RetroHub's own saves folder.",
                ),
                toggle(
                    "t-saves",
                    g.saves_next_to_rom,
                    cx.listener(|this, _, _, cx| {
                        this.config.general.saves_next_to_rom = !this.config.general.saves_next_to_rom;
                        this.apply_config();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "Save state automatically on quit",
                Some("Writes the 'auto' state when you leave a game."),
                toggle(
                    "t-autosave",
                    g.auto_save_state,
                    cx.listener(|this, _, _, cx| {
                        this.config.general.auto_save_state = !this.config.general.auto_save_state;
                        this.apply_config();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "Resume from the auto state on launch",
                Some("Continue exactly where you left off."),
                toggle(
                    "t-autoload",
                    g.auto_load_state,
                    cx.listener(|this, _, _, cx| {
                        this.config.general.auto_load_state = !this.config.general.auto_load_state;
                        this.apply_config();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "Pause when RetroHub loses focus",
                None,
                toggle(
                    "t-focus",
                    g.pause_on_focus_loss,
                    cx.listener(|this, _, _, cx| {
                        this.config.general.pause_on_focus_loss = !this.config.general.pause_on_focus_loss;
                        this.apply_config();
                        cx.notify();
                    }),
                ),
            ))
            .child(section_title("Folders"))
            .child(setting_row(
                "Data folder",
                Some(&root.display().to_string()),
                button(
                    "open-root",
                    "Open",
                    Kind::Secondary,
                    cx.listener(move |_, _, _, cx| cx.open_with_system(&root)),
                ),
            ))
            .child(setting_row(
                "BIOS folder",
                Some(&bios_dir.display().to_string()),
                div()
                    .flex()
                    .gap_2()
                    .child(button(
                        "pick-bios",
                        "Change…",
                        Kind::Ghost,
                        cx.listener(|this, _, _, cx| {
                            this.pick_folder("Use Folder", cx, |this, dir, cx| {
                                this.config.general.bios_dir = Some(dir);
                                this.bios_cache = None;
                                this.apply_config();
                                cx.notify();
                            });
                        }),
                    ))
                    .child(button(
                        "open-bios",
                        "Open",
                        Kind::Secondary,
                        cx.listener(move |_, _, _, cx| {
                            let _ = std::fs::create_dir_all(&bios_dir);
                            cx.open_with_system(&bios_dir)
                        }),
                    )),
            ))
    }

    fn settings_video(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let v = self.config.video.clone();
        let scale_idx = ScaleMode::ALL.iter().position(|m| *m == v.scale_mode).unwrap_or(1);
        let shader_idx = ShaderMode::ALL.iter().position(|m| *m == v.shader).unwrap_or(0);
        let on_scale = self.setter(cx, |this, i| this.config.video.scale_mode = ScaleMode::ALL[i]);
        let on_shader = self.setter(cx, |this, i| this.config.video.shader = ShaderMode::ALL[i]);
        let scale_labels = ScaleMode::ALL.map(|m| m.label());
        let shader_labels = ShaderMode::ALL.map(|m| m.label());
        div()
            .flex()
            .flex_col()
            .child(section_title("Picture"))
            .child(setting_row(
                "Scaling",
                Some("Integer: perfectly even pixels. Aspect-correct: as large as possible. Stretch: fill the window."),
                segmented("scale", &scale_labels, scale_idx, on_scale),
            ))
            .child(setting_row(
                "Filter",
                Some("CRT reproduces scanlines, phosphor mask and glow (best in fullscreen)."),
                segmented("shader", &shader_labels, shader_idx, on_shader),
            ))
            .child(setting_row(
                "Internal resolution (3D consoles)",
                Some(if cfg!(target_os = "macos") {
                    "Rendering scale for PlayStation, Dreamcast and PSP cores (N64 renders at native resolution). Applies from the next launch."
                } else {
                    "Rendering scale for N64 (Mupen64Plus-Next), PlayStation, Dreamcast and PSP cores. Applies from the next launch."
                }),
                stepper(
                    "upscale",
                    format!("{}×", v.hw_upscale.clamp(1, 8)),
                    cx.listener(|this, _, _, cx| {
                        this.config.video.hw_upscale = this.config.video.hw_upscale.saturating_sub(1).max(1);
                        this.apply_config();
                        cx.notify();
                    }),
                    cx.listener(|this, _, _, cx| {
                        this.config.video.hw_upscale = (this.config.video.hw_upscale + 1).min(8);
                        this.apply_config();
                        cx.notify();
                    }),
                ),
            ))
            .child(section_title("Display"))
            .child(setting_row(
                "Show FPS",
                Some("Also toggled in game with the FPS hotkey."),
                toggle("t-fps", v.show_fps, cx.listener(|this, _, _, cx| {
                    this.config.video.show_fps = !this.config.video.show_fps;
                    this.apply_config();
                    cx.notify();
                })),
            ))
            .child(setting_row(
                "Start games in fullscreen",
                None,
                toggle("t-fs", v.start_fullscreen, cx.listener(|this, _, _, cx| {
                    this.config.video.start_fullscreen = !this.config.video.start_fullscreen;
                    this.apply_config();
                    cx.notify();
                })),
            ))
    }

    fn settings_audio(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let a = self.config.audio.clone();
        let device = cpal_device_name();
        div()
            .flex()
            .flex_col()
            .child(section_title("Output"))
            .child(setting_row(
                "Output device",
                Some("System default output, resampled to 48 kHz."),
                div().text_sm().text_color(c(TEXT_DIM)).child(device),
            ))
            .child(setting_row(
                "Volume",
                None,
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .w(px(140.))
                            .h(px(6.))
                            .rounded_full()
                            .bg(c(PANEL_2))
                            .child(div().h_full().rounded_full().bg(c(ACCENT)).w(px(140.0 * a.volume.clamp(0.0, 1.0)))),
                    )
                    .child(stepper(
                        "volume",
                        format!("{:.0}%", a.volume * 100.0),
                        cx.listener(|this, _, _, cx| {
                            this.config.audio.volume =
                                ((this.config.audio.volume * 10.0).round() - 1.0).max(0.0) / 10.0;
                            this.apply_config();
                            cx.notify();
                        }),
                        cx.listener(|this, _, _, cx| {
                            this.config.audio.volume =
                                ((this.config.audio.volume * 10.0).round() + 1.0).min(10.0) / 10.0;
                            this.apply_config();
                            cx.notify();
                        }),
                    )),
            ))
            .child(setting_row(
                "Mute",
                Some("Also toggled in game with the mute hotkey."),
                toggle(
                    "t-mute",
                    a.muted,
                    cx.listener(|this, _, _, cx| {
                        this.config.audio.muted = !this.config.audio.muted;
                        this.apply_config();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "Latency",
                Some("Lower is more responsive; raise it if you hear crackling. Applies from the next launch."),
                stepper(
                    "latency",
                    format!("{} ms", a.latency_ms),
                    cx.listener(|this, _, _, cx| {
                        this.config.audio.latency_ms = this.config.audio.latency_ms.saturating_sub(8).max(24);
                        this.apply_config();
                        cx.notify();
                    }),
                    cx.listener(|this, _, _, cx| {
                        this.config.audio.latency_ms = (this.config.audio.latency_ms + 8).min(160);
                        this.apply_config();
                        cx.notify();
                    }),
                ),
            ))
    }

    fn settings_input(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.pads = self.input.connected_pads();
        // The profile of a game that has left the library: back to all games.
        if self.map_profile != "default"
            && !self.config.input.gamepad.contains_key(&self.map_profile)
            && self.profile_game(&self.map_profile).is_none()
        {
            self.map_profile = "default".into();
        }
        let key = self.map_profile.clone();
        let generic = key == "default";
        let own = self.config.input.gamepad.contains_key(&key);
        let pad = self.config.input.gamepad.get(&key).cloned().unwrap_or_else(|| self.inherited_profile(&key));
        let kb = self.config.input.keyboard.clone();
        let capture = self.capture;

        // Connected controllers, each with a live test.
        let live: Vec<(PadInfo, PadLive)> =
            self.pads.iter().filter_map(|p| Some((p.clone(), self.input.live(p.port)?))).collect();
        let held: HashSet<String> = live.iter().flat_map(|(_, l)| l.pressed.iter().cloned()).collect();
        let mut pads = div().flex().flex_col().gap_2();
        if live.is_empty() {
            pads = pads.child(div().text_sm().text_color(c(TEXT_FAINT)).child(
                "No controller connected. Plug one in or pair it over Bluetooth — it is picked up automatically.",
            ));
        }
        for (info, l) in &live {
            pads = pads.child(pad_tester(info, l));
        }

        // Profiles: all games, the game being played, then every saved one.
        let playing = self.game.as_ref().and_then(|g| g.game_id.as_deref()).map(InputConfig::game_key);
        let mut saved: Vec<(String, String)> = self
            .config
            .input
            .gamepad
            .keys()
            .chain(std::iter::once(&key))
            .filter(|k| *k != "default" && Some(*k) != playing.as_ref())
            .map(|k| (self.profile_label(k), k.clone()))
            .collect();
        saved.sort();
        saved.dedup();
        let mut keys = vec![("All games".to_string(), "default".to_string())];
        if let Some(k) = &playing {
            keys.push((format!("{} · playing", self.profile_label(k)), k.clone()));
        }
        keys.extend(saved);
        let mut profiles = div().flex().flex_wrap().gap_2();
        for (i, (label, k)) in keys.into_iter().enumerate() {
            let active = k == key;
            profiles = profiles.child(profile_chip(("profile", i), label, active).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.map_profile = k.clone();
                    this.capture = None;
                    this.map_all = false;
                    cx.notify();
                },
            )));
        }
        let inherited = self.profile_label(&self.inherited_key(&key));
        let about = if generic {
            "Used by every game that has no mapping of its own. The keyboard is player 1 in every game.".to_string()
        } else if own {
            format!("Only used by {}. Every other game keeps its own mapping.", self.profile_label(&key))
        } else {
            format!(
                "{} uses the {inherited} mapping. Change any button below to give it a mapping of its own.",
                self.profile_label(&key)
            )
        };

        // "Map all buttons": which button it is waiting for.
        let wizard = match capture {
            Some(CaptureTarget::Gamepad(b)) if self.map_all => Some(b),
            _ => None,
        };
        let banner = wizard.map(|b| {
            let n = RetroButton::ALL.iter().position(|x| *x == b).unwrap_or(0) + 1;
            div()
                .flex()
                .items_center()
                .gap_3()
                .mb_2()
                .p_3()
                .rounded(r_lg())
                .border_1()
                .border_color(ca(ACCENT, 0.6))
                .bg(ca(ACCENT, 0.1))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!("Press the controller button for {}", b.label())),
                        )
                        .child(div().text_xs().text_color(c(TEXT_DIM)).child(format!(
                            "Button {n} of {} · Delete: no button · Esc: stop",
                            RetroButton::ALL.len()
                        ))),
                )
                .child(button(
                    "wiz-skip",
                    "Skip",
                    Kind::Ghost,
                    cx.listener(move |this, _, _, cx| {
                        this.advance_capture(b);
                        cx.notify();
                    }),
                ))
                .child(button(
                    "wiz-stop",
                    "Stop",
                    Kind::Secondary,
                    cx.listener(|this, _, _, cx| {
                        this.capture = None;
                        this.map_all = false;
                        cx.notify();
                    }),
                ))
        });

        let mut table = div().flex().flex_col();
        table = table.child(
            div()
                .flex()
                .py_2()
                .px_2()
                .text_xs()
                .text_color(c(TEXT_FAINT))
                .child(div().w(px(200.)).child("RETROPAD BUTTON"))
                .when(generic, |d| d.child(div().w(px(220.)).child("KEYBOARD (PLAYER 1)")))
                .child(div().w(px(220.)).child("CONTROLLER")),
        );
        for (i, b) in RetroButton::ALL.into_iter().enumerate() {
            let key_label = kb.get(b.key()).map(|k| key_label(k)).unwrap_or_else(|| "—".into());
            let bound = pad.get(b.key());
            let pad_text = bound.map(|p| pad_label(p)).unwrap_or_else(|| "—".into());
            let lit = bound.is_some_and(|p| held.contains(p));
            let kb_capturing = capture == Some(CaptureTarget::Keyboard(b));
            let pad_capturing = capture == Some(CaptureTarget::Gamepad(b));
            table = table.child(
                div()
                    .flex()
                    .items_center()
                    .px_2()
                    .py(px(5.))
                    .border_b_1()
                    .border_color(c(BORDER))
                    .when(lit, |d| d.bg(ca(ACCENT, 0.12)))
                    .child(div().w(px(200.)).text_sm().child(b.label()))
                    .when(generic, |d| {
                        d.child(div().w(px(220.)).child(bind_button(("kb", i), &key_label, kb_capturing).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.capture = Some(CaptureTarget::Keyboard(b));
                                this.map_all = false;
                                cx.notify();
                            }),
                        )))
                    })
                    .child(div().w(px(220.)).child(bind_button(("pad", i), &pad_text, pad_capturing).on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.capture = Some(CaptureTarget::Gamepad(b));
                            this.map_all = false;
                            cx.notify();
                        }),
                    )))
                    .when(lit, |d| d.child(chip("pressed", ACCENT))),
            );
        }

        let mut actions = div().flex().flex_wrap().gap_2().pt_3().child(button(
            "map-all",
            "Map all buttons",
            Kind::Primary,
            cx.listener(|this, _, _, cx| {
                this.map_all = true;
                this.capture = Some(CaptureTarget::Gamepad(RetroButton::ALL[0]));
                cx.notify();
            }),
        ));
        if generic {
            actions = actions
                .child(button(
                    "reset-kb",
                    "Reset keyboard",
                    Kind::Ghost,
                    cx.listener(|this, _, _, cx| {
                        this.config.input.keyboard = InputConfig::default_keyboard();
                        this.apply_config();
                        cx.notify();
                    }),
                ))
                .child(button(
                    "reset-pad",
                    "Reset controller",
                    Kind::Ghost,
                    cx.listener(|this, _, _, cx| {
                        this.config.input.gamepad.insert("default".into(), InputConfig::default_gamepad());
                        this.capture = None;
                        this.map_all = false;
                        this.apply_config();
                        cx.notify();
                    }),
                ));
        } else if own {
            let k = key.clone();
            actions = actions.child(button(
                "use-inherited",
                format!("Use the {inherited} mapping"),
                Kind::Ghost,
                cx.listener(move |this, _, _, cx| {
                    this.config.input.gamepad.remove(&k);
                    this.capture = None;
                    this.map_all = false;
                    this.apply_config();
                    cx.notify();
                }),
            ));
        }

        let hk = self.config.hotkeys.clone();
        // macOS reserves F11 for Show Desktop unless the user turns that off.
        let (alt_fullscreen_name, alt_fullscreen_keys) = if cfg!(target_os = "macos") {
            ("Fullscreen (macOS standard)", "⌃⌘F")
        } else {
            ("Fullscreen (alternative)", "Alt+Enter")
        };
        let hotkeys = [
            ("Fullscreen", hk.fullscreen.clone()),
            (alt_fullscreen_name, alt_fullscreen_keys.to_string()),
            ("Pause menu", hk.pause_menu.clone()),
            ("Pause menu (alternative)", hk.menu_alt.clone()),
            ("Mods menu", hk.mods_menu.clone()),
            ("Save state", hk.save_state.clone()),
            ("Load state", hk.load_state.clone()),
            ("Pick save slot", format!("{}-1 … {}-9, {}-0 = 10", hk.slot_modifier, hk.slot_modifier, hk.slot_modifier)),
            ("Reset", hk.reset.clone()),
            ("Fast-forward (2×)", hk.fast_forward.clone()),
            ("Game speed: slower", hk.speed_down.clone()),
            ("Game speed: faster", hk.speed_up.clone()),
            ("Screenshot", hk.screenshot.clone()),
            ("Show FPS", hk.toggle_fps.clone()),
            ("Mute", hk.mute.clone()),
            ("Pause menu (controller)", "Select + Start, or the Home button".to_string()),
        ];
        let mut hk_list = div().flex().flex_col();
        for (name, keys) in hotkeys {
            let literal = keys.contains(' ') || keys.contains('…') || keys.contains('⌘') || keys.contains('+');
            let label = if literal { keys } else { hotkey(&keys).label() };
            hk_list = hk_list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .py(px(6.))
                    .border_b_1()
                    .border_color(c(BORDER))
                    .child(div().text_sm().child(name))
                    .child(kbd(label)),
            );
        }

        div()
            .flex()
            .flex_col()
            .child(section_title("Controllers"))
            .child(pads)
            .child(section_title("Mapping"))
            .child(div().text_xs().text_color(c(TEXT_FAINT)).pb_1().child("Profile"))
            .child(profiles)
            .child(div().text_sm().text_color(c(TEXT_DIM)).pt_2().pb_2().child(about))
            .children(banner)
            .child(div().text_xs().text_color(c(TEXT_FAINT)).pb_1().child(if generic {
                "Click a binding, then press the key or controller button to use. Delete clears a controller binding, Esc cancels. Players 2–4 use controllers."
            } else {
                "Click a binding, then press the controller button to use. Delete clears it, Esc cancels."
            }))
            .child(table)
            .child(actions)
            .child(section_title("Analog"))
            .child(setting_row(
                "Stick dead-zone",
                None,
                stepper(
                    "deadzone",
                    format!("{:.0}%", self.config.input.deadzone * 100.0),
                    cx.listener(|this, _, _, cx| {
                        this.config.input.deadzone = ((this.config.input.deadzone * 20.0).round() - 1.0).max(0.0) / 20.0;
                        this.apply_config();
                        cx.notify();
                    }),
                    cx.listener(|this, _, _, cx| {
                        this.config.input.deadzone = ((this.config.input.deadzone * 20.0).round() + 1.0).min(18.0) / 20.0;
                        this.apply_config();
                        cx.notify();
                    }),
                ),
            ))
            .child(setting_row(
                "Left stick works as D-pad",
                Some("For consoles without analog sticks (NES, SNES, Genesis, …)."),
                toggle("t-stick", self.config.input.stick_as_dpad, cx.listener(|this, _, _, cx| {
                    this.config.input.stick_as_dpad = !this.config.input.stick_as_dpad;
                    this.apply_config();
                    cx.notify();
                })),
            ))
            .child(section_title("Hotkeys"))
            .child(div().text_xs().text_color(c(TEXT_FAINT)).pb_1().child(format!(
                "Edit [hotkeys] in {} to change these.",
                self.paths.config_file.display()
            )))
            .child(hk_list)
    }

    fn settings_cores(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let cores_dir = self.paths.cores.clone();
        let mut systems = div().flex().flex_col();
        let mut any = false;
        for sys in SystemId::all() {
            let installed = self.cores.cores_for(sys);
            if installed.is_empty() {
                continue;
            }
            // The built-in core alone does not count as having cores.
            any |= installed.iter().any(|c| !c.is_builtin());
            let preferred = self.config.cores.preferred.get(sys.slug()).cloned();
            let current = self.cores.pick(sys, preferred.as_deref()).map(|c| c.id.clone());
            let ids: Vec<String> = installed.iter().map(|c| c.id.clone()).collect();
            let names: Vec<String> = installed.iter().map(|c| c.name.clone()).collect();
            let idx = current.as_ref().and_then(|c| ids.iter().position(|i| i == c)).unwrap_or(0);
            let ids2 = ids.clone();
            let slug = sys.slug().to_string();
            let on_pick = self.setter(cx, move |this, i| {
                this.config.cores.preferred.insert(slug.clone(), ids2[i].clone());
            });
            let labels: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
            systems = systems.child(setting_row(
                sys.name(),
                None,
                if ids.len() == 1 {
                    div().text_sm().text_color(c(TEXT_DIM)).child(names[0].clone())
                } else {
                    segmented(&format!("core-{}", sys.slug()), &labels, idx, on_pick)
                },
            ));
        }
        let missing: Vec<&str> =
            SystemId::all().filter(|s| self.cores.cores_for(*s).is_empty()).map(|s| s.short()).collect();

        let mut overrides = div().flex().flex_col();
        for (core, opts) in &self.config.cores.options {
            if opts.is_empty() {
                continue;
            }
            let core2 = core.clone();
            overrides = overrides.child(setting_row(
                self.core_display_name(core),
                Some(&format!("{} option(s) changed", opts.len())),
                button(
                    SharedString::from(format!("reset-opt-{core}")),
                    "Reset",
                    Kind::Ghost,
                    cx.listener(move |this, _, _, cx| {
                        this.config.cores.options.remove(&core2);
                        this.mark_config_dirty();
                        cx.notify();
                    }),
                ),
            ));
        }

        div()
            .flex()
            .flex_col()
            .child(section_title("Installed"))
            .child(setting_row(
                format!("{} core(s) installed", self.cores.cores.len()),
                Some(&cores_dir.display().to_string()),
                div()
                    .flex()
                    .gap_2()
                    .child(button(
                        "open-cores",
                        "Open folder",
                        Kind::Ghost,
                        cx.listener(move |_, _, _, cx| {
                            let _ = std::fs::create_dir_all(&cores_dir);
                            cx.open_with_system(&cores_dir)
                        }),
                    ))
                    .child(button(
                        "rescan-cores",
                        "Rescan",
                        Kind::Secondary,
                        cx.listener(|this, _, _, cx| this.rescan_cores(cx)),
                    )),
            ))
            .child(section_title("Core used for each console"))
            .child(if any {
                systems
            } else {
                div()
                    .text_sm()
                    .text_color(c(WARN))
                    .child("No cores found. Run ./scripts/download-cores.sh, then press Rescan.")
            })
            .when(!missing.is_empty(), |d| {
                d.child(div().pt_3().text_xs().text_color(c(TEXT_FAINT)).child(format!(
                    "No core installed for: {}. ./scripts/download-cores.sh --all installs the optional ones.",
                    missing.join(", ")
                )))
            })
            .child(section_title("Core options"))
            .child(div().text_xs().text_color(c(TEXT_FAINT)).pb_1().child(
                "Change options from the in-game pause menu (Esc → Core options). They are remembered per core.",
            ))
            .child(overrides)
    }

    fn settings_bios(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let bios_dir = self.config.bios_dir(&self.paths);
        let stale = self.bios_cache.as_ref().is_none_or(|(t, _)| t.elapsed() > Duration::from_secs(5));
        if stale {
            self.bios_cache = Some((Instant::now(), bios::check_all(&bios_dir)));
        }
        let statuses = &self.bios_cache.as_ref().expect("just filled").1;
        let installed = self.cores.ids();

        let mut list = div().flex().flex_col();
        let mut last_system = None;
        for st in statuses {
            let relevant = st.def.cores.iter().any(|c| installed.iter().any(|i| i == c));
            if !relevant && !st.present {
                continue;
            }
            if last_system != Some(st.def.system) {
                last_system = Some(st.def.system);
                list = list.child(section_title(st.def.system.name()));
            }
            let (label, color) = match (st.present, st.hash_ok) {
                (true, Some(true)) | (true, None) => ("✓ OK", GOOD),
                (true, Some(false)) => ("⚠ Unknown version", WARN),
                (false, _) if st.def.required => ("✗ Missing (required)", BAD),
                (false, _) => ("Missing (optional)", TEXT_FAINT),
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .py(px(6.))
                    .border_b_1()
                    .border_color(c(BORDER))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(div().text_sm().child(st.def.file))
                            .child(div().text_xs().text_color(c(TEXT_FAINT)).child(st.def.desc)),
                    )
                    .child(chip(label, color)),
            );
        }
        let total = BIOS.len();
        let open = bios_dir.clone();
        div()
            .flex()
            .flex_col()
            .child(section_title("BIOS files"))
            .child(setting_row(
                "BIOS folder",
                Some(&bios_dir.display().to_string()),
                div()
                    .flex()
                    .gap_2()
                    .child(button("bios-refresh", "Refresh", Kind::Ghost, cx.listener(|this, _, _, cx| {
                        this.bios_cache = None;
                        cx.notify();
                    })))
                    .child(button("bios-open2", "Open", Kind::Secondary, cx.listener(move |_, _, _, cx| {
                        let _ = std::fs::create_dir_all(&open);
                        cx.open_with_system(&open)
                    }))),
            ))
            .child(div().pt_2().text_xs().text_color(c(TEXT_FAINT)).child(format!(
                "Showing files used by your installed cores ({total} known). Dump them from consoles you own; names must match exactly. \
                 Checksums are listed in docs/bios.md."
            )))
            .child(list)
    }
}

impl RetroHub {
    /// Name of a gamepad profile key for the Controls screen.
    pub fn profile_label(&self, key: &str) -> String {
        if key == "default" {
            return "All games".into();
        }
        if let Some(id) = key.strip_prefix("game:") {
            return self.library.get(id).map_or_else(|| "A removed game".into(), |g| g.title.clone());
        }
        match SystemId::from_slug(key) {
            Some(sys) => format!("{} games", sys.name()),
            None => format!("{} core", self.core_display_name(key)),
        }
    }
}

/// A profile choice on the Controls screen.
fn profile_chip(id: impl Into<ElementId>, label: String, active: bool) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .py(px(5.))
        .rounded_full()
        .border_1()
        .text_sm()
        .cursor_pointer()
        .when(active, |d| {
            d.bg(c(ACCENT)).border_color(c(ACCENT)).text_color(c(ON_ACCENT)).font_weight(FontWeight::MEDIUM)
        })
        .when(!active, |d| {
            d.bg(c(PANEL_2)).border_color(c(BORDER)).text_color(c(TEXT_DIM)).hover(|s| s.text_color(c(TEXT)))
        })
        .child(label)
}

/// gilrs button names the controller test has a place for.
const TESTED_BUTTONS: [&str; 17] = [
    "DPadUp",
    "DPadDown",
    "DPadLeft",
    "DPadRight",
    "South",
    "East",
    "West",
    "North",
    "LeftTrigger",
    "RightTrigger",
    "LeftTrigger2",
    "RightTrigger2",
    "Select",
    "Mode",
    "Start",
    "LeftThumb",
    "RightThumb",
];

/// A connected controller with a live view of its buttons, triggers and sticks.
fn pad_tester(info: &PadInfo, live: &PadLive) -> Div {
    let on = |name: &str| live.pressed.contains(name);
    let key = |name: &str, label: &str| pad_key(label, on(name));
    let group = |title: &str, items: Vec<Div>| {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().text_xs().text_color(c(TEXT_FAINT)).child(title.to_uppercase()))
            .child(div().flex().items_end().gap_1().children(items))
    };
    let a = live.axes;
    let mut other: Vec<&String> = live.pressed.iter().filter(|n| !TESTED_BUTTONS.contains(&n.as_str())).collect();
    other.sort();
    panel()
        .p_3()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(chip(format!("Player {}", info.port + 1), GOOD))
                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(info.name.clone())),
        )
        .child(div().text_xs().text_color(c(TEXT_DIM)).child("Press any button or move a stick to test it."))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_end()
                .gap_5()
                .child(group(
                    "D-pad",
                    vec![key("DPadUp", "↑"), key("DPadDown", "↓"), key("DPadLeft", "←"), key("DPadRight", "→")],
                ))
                .child(group("Face", vec![key("South", "A"), key("East", "B"), key("West", "X"), key("North", "Y")]))
                .child(group("Bumpers", vec![key("LeftTrigger", "LB"), key("RightTrigger", "RB")]))
                .child(group(
                    "Triggers",
                    vec![trigger_meter("LT", a[4], on("LeftTrigger2")), trigger_meter("RT", a[5], on("RightTrigger2"))],
                ))
                .child(group("Middle", vec![key("Select", "Back"), key("Mode", "Guide"), key("Start", "Start")]))
                .child(group(
                    "Sticks",
                    vec![stick_view("L3", a[0], a[1], on("LeftThumb")), stick_view("R3", a[2], a[3], on("RightThumb"))],
                ))
                .when(!other.is_empty(), |d| {
                    d.child(group("Other", other.into_iter().map(|n| pad_key(&pad_label(n), true)).collect()))
                }),
        )
}

/// One button of the controller test, lit while held.
fn pad_key(label: &str, on: bool) -> Div {
    div()
        .min_w(px(30.))
        .h(px(26.))
        .px_2()
        .flex()
        .items_center()
        .justify_center()
        .rounded(r_md())
        .border_1()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .when(on, |d| {
            d.bg(c(ACCENT)).border_color(c(ACCENT)).text_color(c(ON_ACCENT)).shadow(glow(ACCENT, 0.35, 10.0, 0.0))
        })
        .when(!on, |d| d.bg(c(PANEL_2)).border_color(c(BORDER)).text_color(c(TEXT_DIM)))
        .child(label.to_string())
}

/// An analog trigger: its button, and how far it is pulled (0 ..= 1).
fn trigger_meter(label: &str, value: f32, on: bool) -> Div {
    const W: f32 = 56.0;
    div().flex().items_center().gap_1().child(pad_key(label, on)).child(
        div()
            .w(px(W))
            .h(px(8.))
            .rounded_full()
            .bg(c(PANEL_2))
            .border_1()
            .border_color(c(BORDER))
            .child(div().h_full().w(px((W - 2.0) * value.clamp(0.0, 1.0))).rounded_full().bg(c(ACCENT))),
    )
}

/// An analog stick: a dot at its position (-1 ..= 1, +Y up), and its click.
fn stick_view(label: &str, x: f32, y: f32, clicked: bool) -> Div {
    const SIZE: f32 = 52.0;
    const DOT: f32 = 12.0;
    let travel = SIZE - DOT - 2.0;
    let left = (x.clamp(-1.0, 1.0) + 1.0) / 2.0 * travel;
    let top = (1.0 - y.clamp(-1.0, 1.0)) / 2.0 * travel;
    let moved = x.abs() > 0.2 || y.abs() > 0.2;
    div()
        .flex()
        .items_end()
        .gap_1()
        .child(
            div()
                .relative()
                .size(px(SIZE))
                .rounded_full()
                .bg(c(PANEL_2))
                .border_1()
                .border_color(if moved { ca(ACCENT, 0.7) } else { c(BORDER) })
                .child(div().absolute().left(px(left)).top(px(top)).size(px(DOT)).rounded_full().bg(if moved {
                    c(ACCENT)
                } else {
                    c(TEXT_FAINT)
                })),
        )
        .child(pad_key(label, clicked))
}

/// Readable name for a gilrs button name (Xbox labels; position for the face
/// buttons, which differ between pads).
pub fn pad_label(name: &str) -> String {
    let s = match name {
        "South" => "A (bottom)",
        "East" => "B (right)",
        "West" => "X (left)",
        "North" => "Y (top)",
        "LeftTrigger" => "LB",
        "RightTrigger" => "RB",
        "LeftTrigger2" => "LT",
        "RightTrigger2" => "RT",
        "LeftThumb" => "Left stick click",
        "RightThumb" => "Right stick click",
        "Select" => "Back / View",
        "Start" => "Start / Menu",
        "Mode" => "Guide / Home",
        "DPadUp" => "D-pad ↑",
        "DPadDown" => "D-pad ↓",
        "DPadLeft" => "D-pad ←",
        "DPadRight" => "D-pad →",
        other => {
            return match other.strip_prefix("Code(").and_then(|r| r.strip_suffix(')')) {
                Some(n) => format!("Button {n}"),
                None => other.to_string(),
            }
        }
    };
    s.to_string()
}

fn bind_button(id: impl Into<ElementId>, label: &str, capturing: bool) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(190.))
        .h(px(28.))
        .flex()
        .items_center()
        .px_2()
        .rounded(r_md())
        .border_1()
        .text_sm()
        .cursor_pointer()
        .when(capturing, |d| {
            d.border_color(c(ACCENT)).bg(ca(ACCENT, 0.15)).text_color(c(ACCENT_HOVER)).child("Press a button…")
        })
        .when(!capturing, |d| {
            d.border_color(c(BORDER)).bg(c(PANEL_2)).hover(|s| s.border_color(ca(ACCENT, 0.6))).child(label.to_string())
        })
}

pub fn key_label(k: &str) -> String {
    match k {
        "up" => "↑".into(),
        "down" => "↓".into(),
        "left" => "←".into(),
        "right" => "→".into(),
        "enter" => "Return".into(),
        "rshift" | "shift" => "Shift".into(),
        "space" => "Space".into(),
        "escape" => "Esc".into(),
        "backspace" => "Delete".into(),
        "ctrl" => "Control".into(),
        "alt" => "Option".into(),
        other if other.len() == 1 => other.to_uppercase(),
        other => {
            let mut s = other.to_string();
            if let Some(f) = s.get_mut(0..1) {
                f.make_ascii_uppercase();
            }
            s
        }
    }
}

fn cpal_device_name() -> String {
    retro_audio::default_output_name().unwrap_or_else(|| "No output device".into())
}

impl RetroHub {
    fn settings_updates(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = retro_common::update::Version::current();
        let u = self.config.updates.clone();
        let source = u.token_source();
        let repo = u.effective_repo().to_string();
        let can_update = crate::updater::can_self_update();

        let headline = |text: String| div().text_lg().font_weight(FontWeight::SEMIBOLD).child(text);
        let detail = |text: String| div().text_sm().text_color(c(TEXT_DIM)).child(text);
        let check_button = |label: &'static str| {
            button("upd-check", label, Kind::Secondary, cx.listener(|this, _, _, cx| this.check_for_updates(true, cx)))
        };

        let mut card = panel().p_5().flex().flex_col().gap_3();
        match self.update.clone() {
            UpdateStatus::Idle => {
                card = card
                    .child(headline(format!("RetroHub {current}")))
                    .child(detail("RetroHub hasn't looked for a newer version yet.".into()))
                    .child(div().flex().child(button(
                        "upd-check",
                        "Check for updates",
                        Kind::Primary,
                        cx.listener(|this, _, _, cx| this.check_for_updates(true, cx)),
                    )));
            }
            UpdateStatus::Checking => {
                card = card.child(headline(format!("RetroHub {current}"))).child(detail("Checking GitHub…".into()));
            }
            UpdateStatus::UpToDate => {
                card = card
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(headline(format!("RetroHub {current}")))
                            .child(chip("up to date", GOOD)),
                    )
                    .child(detail("You have the latest version.".into()))
                    .child(div().flex().child(check_button("Check again")));
            }
            UpdateStatus::Failed(e) => {
                card = card
                    .child(headline(format!("RetroHub {current}")))
                    .child(div().text_sm().text_color(c(WARN)).child(format!("Couldn't check for updates: {e}")))
                    .child(div().flex().child(check_button("Try again")));
            }
            UpdateStatus::Available(r) => {
                let notes: String = r.notes.chars().take(1500).collect();
                let url = r.url.clone();
                let version = r.version.to_string();
                card = card
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(headline(format!("RetroHub {} is available", r.version)))
                            .child(chip("new", HOT)),
                    )
                    .child(detail(format!(
                        "You have {current}. Installing restarts RetroHub; a running game is saved first."
                    )))
                    .when(!notes.trim().is_empty(), |d| {
                        d.child(
                            div()
                                .id("upd-notes")
                                .max_h(px(200.))
                                .overflow_y_scroll()
                                .p_3()
                                .rounded(r_md())
                                .bg(c(PANEL_2))
                                .text_xs()
                                .text_color(c(TEXT_DIM))
                                .child(notes),
                        )
                    })
                    .when_some(can_update.as_ref().err(), |d, e| {
                        d.child(
                            div().text_sm().text_color(c(WARN)).child(format!("This copy can't update itself: {e:#}")),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .when(can_update.is_ok(), |d| {
                                d.child(button(
                                    "upd-install",
                                    "Download and install",
                                    Kind::Hot,
                                    cx.listener(|this, _, _, cx| this.install_update(cx)),
                                ))
                            })
                            .child(button(
                                "upd-skip",
                                "Skip this version",
                                Kind::Ghost,
                                cx.listener(move |this, _, _, cx| {
                                    this.config.updates.skip_version = version.clone();
                                    this.mark_config_dirty();
                                    cx.notify();
                                }),
                            ))
                            .child(button(
                                "upd-page",
                                "Release page",
                                Kind::Ghost,
                                cx.listener(move |_, _, _, cx| cx.open_url(&url)),
                            )),
                    );
            }
            UpdateStatus::Downloading(r) => {
                let done = r
                    .asset_for_this_platform()
                    .map(|a| {
                        let got = std::fs::metadata(crate::updater::partial_path(a)).map_or(a.size, |m| m.len());
                        if a.size > 0 {
                            (got as f32 / a.size as f32).clamp(0.0, 1.0)
                        } else {
                            0.0
                        }
                    })
                    .unwrap_or(0.0);
                card = card
                    .child(headline(format!("Downloading RetroHub {}…", r.version)))
                    .child(
                        div()
                            .w_full()
                            .h(px(8.))
                            .rounded_full()
                            .bg(c(PANEL_2))
                            .child(div().h_full().rounded_full().bg(c(ACCENT)).w(relative(done))),
                    )
                    .child(detail(format!("{:.0}% · RetroHub restarts by itself when it's done.", done * 100.0)));
            }
            UpdateStatus::Installing => {
                card = card.child(headline("Installing… RetroHub will restart.".into()));
            }
        }

        use retro_common::config::TokenSource;
        let token_state = match source {
            Some(TokenSource::Environment) => chip("from RETROHUB_GITHUB_TOKEN", GOOD),
            Some(TokenSource::Config) => chip("pasted", GOOD),
            None => chip("not needed", TEXT_FAINT),
        };
        let token_help = "Optional: the releases are public. A token is only needed for a private fork, \
             or if GitHub's limit of 60 checks an hour is reached. Copy it, then press Paste.";
        let releases_url = format!("https://github.com/{repo}/releases");

        div()
            .flex()
            .flex_col()
            .child(card)
            .child(section_title("Automatic"))
            .child(setting_row(
                "Check for updates when RetroHub starts",
                Some("At most every 6 hours. Nothing is downloaded until you choose Download and install."),
                toggle(
                    "upd-auto",
                    u.auto_check,
                    cx.listener(|this, _, _, cx| {
                        this.config.updates.auto_check = !this.config.updates.auto_check;
                        this.mark_config_dirty();
                        cx.notify();
                    }),
                ),
            ))
            .child(section_title("Source"))
            .child(setting_row(
                "Releases",
                Some(&format!("github.com/{repo}")),
                button("upd-releases", "Open", Kind::Ghost, cx.listener(move |_, _, _, cx| cx.open_url(&releases_url))),
            ))
            .child(setting_row(
                "GitHub token",
                Some(token_help),
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(token_state)
                    .child(button(
                        "upd-token-paste",
                        "Paste",
                        Kind::Secondary,
                        cx.listener(|this, _, _, cx| {
                            let text = cx.read_from_clipboard().and_then(|c| c.text()).unwrap_or_default();
                            let t = text.trim();
                            if (20..=400).contains(&t.len()) && t.chars().all(|c| c.is_ascii_graphic()) {
                                this.config.updates.token = t.to_string();
                                this.mark_config_dirty();
                                this.toast("GitHub token saved.", ToastKind::Success);
                                this.update = UpdateStatus::Idle;
                                this.check_for_updates(true, cx);
                            } else {
                                this.toast(
                                    "The clipboard doesn't hold a token. Copy the token first, then press Paste.",
                                    ToastKind::Info,
                                );
                            }
                            cx.notify();
                        }),
                    ))
                    .when(!u.token.is_empty(), |d| {
                        d.child(button(
                            "upd-token-clear",
                            "Remove",
                            Kind::Ghost,
                            cx.listener(|this, _, _, cx| {
                                this.config.updates.token.clear();
                                this.mark_config_dirty();
                                cx.notify();
                            }),
                        ))
                    }),
            ))
    }
}
