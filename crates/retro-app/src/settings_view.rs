//! Settings: general, video, audio, controls (mapping with press-to-bind),
//! cores (preferred core per console, options) and BIOS status.

use crate::app::*;
use crate::theme::*;
use crate::widgets::*;
use gpui_kit::prelude::*;
use gpui_kit::*;
use retro_common::bios;
use retro_common::config::{InputConfig, RetroButton, ScaleMode, ShaderMode};
use retro_common::system::{SystemId, BIOS};
use std::rc::Rc;
use std::time::{Duration, Instant};

type Setter = SelectFn;

impl RetroHub {
    pub fn render_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut tabs = div().flex().gap_1();
        for (i, tab) in SettingsTab::ALL.into_iter().enumerate() {
            let active = tab == self.settings_tab;
            tabs = tabs.child(
                div()
                    .id(("tab", i))
                    .px_3()
                    .py(px(6.))
                    .rounded_md()
                    .text_sm()
                    .cursor_pointer()
                    .when(active, |d| d.bg(c(PANEL_2)).text_color(c(TEXT)))
                    .when(!active, |d| d.text_color(c(TEXT_DIM)).hover(|s| s.bg(c(PANEL_2))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings_tab = tab;
                        this.capture = None;
                        cx.notify();
                    }))
                    .child(tab.label()),
            );
        }

        let content = match self.settings_tab {
            SettingsTab::General => self.settings_general(cx).into_any_element(),
            SettingsTab::Video => self.settings_video(cx).into_any_element(),
            SettingsTab::Audio => self.settings_audio(cx).into_any_element(),
            SettingsTab::Input => self.settings_input(window, cx).into_any_element(),
            SettingsTab::Cores => self.settings_cores(cx).into_any_element(),
            SettingsTab::Bios => self.settings_bios(cx).into_any_element(),
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_6()
                    .pt_4()
                    .pb_3()
                    .border_b_1()
                    .border_color(c(BORDER))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child("Settings"))
                            .child(tabs),
                    )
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
                    .px_6()
                    .pb_8()
                    .child(div().max_w(px(820.)).child(content)),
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
                    .rounded_md()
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
        let kb = self.config.input.keyboard.clone();
        let pad = self.config.input.gamepad_profile("", "");
        let capture = self.capture;

        let mut pads = div().flex().flex_col().gap_1();
        if self.pads.is_empty() {
            pads = pads.child(div().text_sm().text_color(c(TEXT_FAINT)).child(
                "No controller connected. Plug one in or pair it over Bluetooth — it is picked up automatically.",
            ));
        }
        for p in &self.pads {
            pads = pads.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(chip(format!("Player {}", p.port + 1), GOOD))
                    .child(div().text_sm().child(p.name.clone())),
            );
        }

        let mut table = div().flex().flex_col();
        table = table.child(
            div()
                .flex()
                .py_2()
                .text_xs()
                .text_color(c(TEXT_FAINT))
                .child(div().w(px(200.)).child("RETROPAD BUTTON"))
                .child(div().w(px(220.)).child("KEYBOARD (PLAYER 1)"))
                .child(div().w(px(220.)).child("CONTROLLER")),
        );
        for (i, b) in RetroButton::ALL.into_iter().enumerate() {
            let key_label = kb.get(b.key()).map(|k| key_label(k)).unwrap_or_else(|| "—".into());
            let pad_label = pad.get(b.key()).cloned().unwrap_or_else(|| "—".into());
            let kb_capturing = capture == Some(CaptureTarget::Keyboard(b));
            let pad_capturing = capture == Some(CaptureTarget::Gamepad(b));
            table = table.child(
                div()
                    .flex()
                    .items_center()
                    .py(px(5.))
                    .border_b_1()
                    .border_color(c(BORDER))
                    .child(div().w(px(200.)).text_sm().child(b.label()))
                    .child(div().w(px(220.)).child(bind_button(("kb", i), &key_label, kb_capturing).on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.capture = Some(CaptureTarget::Keyboard(b));
                            cx.notify();
                        }),
                    )))
                    .child(div().w(px(220.)).child(bind_button(("pad", i), &pad_label, pad_capturing).on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.capture = Some(CaptureTarget::Gamepad(b));
                            cx.notify();
                        }),
                    ))),
            );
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
            ("Save state", hk.save_state.clone()),
            ("Load state", hk.load_state.clone()),
            ("Pick save slot", format!("{}-1 … {}-9, {}-0 = 10", hk.slot_modifier, hk.slot_modifier, hk.slot_modifier)),
            ("Reset", hk.reset.clone()),
            ("Fast-forward (2×)", hk.fast_forward.clone()),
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
            .child(
                div()
                    .text_xs()
                    .text_color(c(TEXT_FAINT))
                    .pb_1()
                    .child("Click a binding, then press the key or controller button to use. Esc cancels. Players 2–4 use controllers."),
            )
            .child(table)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .pt_3()
                    .child(button("reset-kb", "Reset keyboard", Kind::Ghost, cx.listener(|this, _, _, cx| {
                        this.config.input.keyboard = InputConfig::default_keyboard();
                        this.apply_config();
                        cx.notify();
                    })))
                    .child(button("reset-pad", "Reset controller", Kind::Ghost, cx.listener(|this, _, _, cx| {
                        this.config.input.gamepad.insert("default".into(), InputConfig::default_gamepad());
                        this.apply_config();
                        cx.notify();
                    }))),
            )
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
            any = true;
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

fn bind_button(id: impl Into<ElementId>, label: &str, capturing: bool) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(190.))
        .h(px(28.))
        .flex()
        .items_center()
        .px_2()
        .rounded_md()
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

fn key_label(k: &str) -> String {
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
