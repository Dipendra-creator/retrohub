//! Keyboard / gamepad routing: game input, hotkeys, menu and grid navigation,
//! and capture for the controls mapping screen.

use crate::app::*;
use gpui_kit::*;
use retro_common::mods;
use retro_core::Command;
use retro_input::PadEvent;

struct Mods {
    shift: bool,
    ctrl: bool,
    alt: bool,
    cmd: bool,
}

impl Mods {
    fn from(m: Modifiers) -> Self {
        Self { shift: m.shift, ctrl: m.control, alt: m.alt, cmd: m.platform }
    }
    fn matches(&self, hk: &str, key: &str) -> bool {
        hotkey(hk).matches(key, self.shift, self.ctrl, self.alt, self.cmd)
    }
    fn has(&self, modifier: &str) -> bool {
        match modifier {
            "shift" => self.shift,
            "ctrl" | "control" => self.ctrl,
            "alt" | "option" => self.alt,
            "cmd" | "command" => self.cmd,
            _ => false,
        }
    }
}

fn pad_nav(button: &str) -> Option<Nav> {
    Some(match button {
        "DPadUp" => Nav::Up,
        "DPadDown" => Nav::Down,
        "DPadLeft" => Nav::Left,
        "DPadRight" => Nav::Right,
        "South" | "Start" => Nav::Confirm,
        "East" => Nav::Back,
        _ => return None,
    })
}

impl RetroHub {
    pub fn on_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.to_ascii_lowercase();
        let mods = Mods::from(window.modifiers());
        log::debug!("key down: {key:?} held={} mods={:?}", ev.is_held, window.modifiers());

        // Controls screen: waiting for a key.
        if let Some(target) = self.capture {
            cx.stop_propagation();
            if key == "escape" {
                self.capture = None;
                self.map_all = false;
            } else if let CaptureTarget::Gamepad(button) = target {
                // Delete clears the binding (and moves on during "Map all").
                if key == "backspace" || key == "delete" {
                    self.set_pad_binding(button, None);
                }
            } else if let CaptureTarget::Keyboard(button) = target {
                self.config.input.keyboard.insert(button.key().to_string(), key.clone());
                self.capture = None;
                self.apply_config();
            }
            cx.notify();
            return;
        }

        if mods.matches(&self.config.hotkeys.fullscreen, &key) || (key == "f" && mods.cmd && mods.ctrl) {
            window.toggle_fullscreen();
            return;
        }

        if self.dialog.is_some() {
            if key == "escape" {
                self.close_dialog();
                cx.notify();
            }
            return;
        }

        if self.game.is_some() && self.screen != Screen::Settings {
            self.game_key_down(&key, ev.is_held, &mods, window, cx);
            return;
        }

        if self.screen == Screen::Settings {
            if key == "escape" {
                self.leave_settings(window, cx);
            }
            return;
        }

        // Library.
        if mods.cmd || mods.ctrl {
            return;
        }
        match key.as_str() {
            "up" => self.nav(Nav::Up, window, cx),
            "down" => self.nav(Nav::Down, window, cx),
            "left" => self.nav(Nav::Left, window, cx),
            "right" => self.nav(Nav::Right, window, cx),
            "enter" => self.nav(Nav::Confirm, window, cx),
            "escape" => self.nav(Nav::Back, window, cx),
            // Delete (or Backspace / ⌫ on a Mac keyboard) asks to delete the selected game.
            "delete" | "backspace" => {
                if let Some(id) = self.selected.clone() {
                    self.ask_delete(&id, cx);
                }
            }
            "/" => {
                window.focus(&self.search_focus, cx);
                cx.notify();
            }
            _ => {
                // Typing anywhere in the library starts a search.
                if let Some(ch) = ev.keystroke.key_char.as_deref() {
                    if !ch.is_empty() && ch.chars().all(|c| !c.is_control()) && key != "space" {
                        self.query.push_str(ch);
                        self.selected = None;
                        window.focus(&self.search_focus, cx);
                        cx.notify();
                    }
                }
            }
        }
    }

    /// Keys typed into the search box.
    pub fn on_search_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.capture.is_some() || self.dialog.is_some() || self.game.is_some() {
            return;
        }
        let ks = &ev.keystroke;
        if ks.modifiers.platform || ks.modifiers.control {
            if ks.key == "v" && ks.modifiers.secondary() {
                if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    self.query.push_str(text.lines().next().unwrap_or(""));
                    cx.notify();
                }
                cx.stop_propagation();
            } else if ks.key == "backspace" || (ks.key == "a" && ks.modifiers.secondary()) {
                if ks.key == "backspace" {
                    self.query.clear();
                }
                cx.stop_propagation();
                cx.notify();
            }
            return;
        }
        match ks.key.as_str() {
            "backspace" => {
                self.query.pop();
            }
            "escape" => {
                if self.query.is_empty() {
                    window.focus(&self.focus, cx);
                } else {
                    self.query.clear();
                }
            }
            "enter" => {
                window.focus(&self.focus, cx);
                if self.selected.is_none() {
                    self.selected = self.visible_games().first().map(|g| g.id.clone());
                }
                self.nav(Nav::Confirm, window, cx);
            }
            "down" | "up" | "left" | "right" | "tab" => {
                window.focus(&self.focus, cx);
                if self.selected.is_none() {
                    self.selected = self.visible_games().first().map(|g| g.id.clone());
                }
            }
            _ => {
                let Some(ch) = ks.key_char.as_deref() else { return };
                if ch.chars().any(|c| c.is_control()) {
                    return;
                }
                self.query.push_str(ch);
            }
        }
        self.selected = self.selected.take().filter(|id| self.visible_games().iter().any(|g| &g.id == id));
        cx.stop_propagation();
        cx.notify();
    }

    fn game_key_down(&mut self, key: &str, is_held: bool, mods: &Mods, window: &mut Window, cx: &mut Context<Self>) {
        let hk = self.config.hotkeys.clone();
        if !is_held {
            // Shift+1..9 (and 0 for slot 10) picks the save slot.
            if mods.has(&hk.slot_modifier) && !mods.cmd {
                if let Some(slot) = shifted_digit(key) {
                    if let Some(g) = &mut self.game {
                        g.slot = slot;
                    }
                    self.toast(format!("Save slot {slot}"), ToastKind::Info);
                    return;
                }
            }
            if mods.matches(&hk.mods_menu, key) {
                self.open_mods(cx);
                return;
            }
            if mods.matches(&hk.pause_menu, key) || mods.matches(&hk.menu_alt, key) {
                let open = self.game.as_ref().is_some_and(|g| g.menu_open);
                if open {
                    self.menu_back(cx);
                } else {
                    self.open_menu(cx);
                }
                return;
            }
            if mods.matches(&hk.save_state, key) {
                self.game_cmd(|g| Command::SaveState(g.slot));
                return;
            }
            if mods.matches(&hk.load_state, key) {
                self.game_cmd(|g| Command::LoadState(g.slot));
                return;
            }
            if mods.matches(&hk.reset, key) {
                self.game_cmd(|_| Command::Reset);
                return;
            }
            if mods.matches(&hk.fast_forward, key) {
                self.toggle_fast_forward();
                return;
            }
            if mods.matches(&hk.speed_down, key) {
                self.step_speed(-1);
                return;
            }
            if mods.matches(&hk.speed_up, key) {
                self.step_speed(1);
                return;
            }
            if mods.matches(&hk.screenshot, key) {
                self.game_cmd(|_| Command::Screenshot);
                return;
            }
            if mods.matches(&hk.toggle_fps, key) {
                self.config.video.show_fps = !self.config.video.show_fps;
                self.mark_config_dirty();
                return;
            }
            if mods.matches(&hk.mute, key) {
                self.toggle_mute();
                return;
            }
        }

        if self.game.as_ref().is_some_and(|g| g.menu_open) {
            if is_held && !matches!(key, "up" | "down" | "left" | "right") {
                return;
            }
            let kb = &self.config.input.keyboard;
            let nav = match key {
                "up" => Some(Nav::Up),
                "down" => Some(Nav::Down),
                "left" => Some(Nav::Left),
                "right" => Some(Nav::Right),
                "enter" | "space" => Some(Nav::Confirm),
                "backspace" => Some(Nav::Back),
                k if kb.get("a").is_some_and(|v| v == k) => Some(Nav::Confirm),
                k if kb.get("b").is_some_and(|v| v == k) => Some(Nav::Back),
                _ => None,
            };
            if let Some(n) = nav {
                self.menu_nav(n, window, cx);
            }
            return;
        }

        if !mods.cmd {
            // Combo keys take the key from the controller while they are on.
            if self.combo_key_active(key) {
                if !is_held {
                    self.play_combo(key);
                }
                return;
            }
            self.input.set_key(key, true);
        }
    }

    pub fn on_key_up(&mut self, ev: &KeyUpEvent, _window: &mut Window, _cx: &mut Context<Self>) {
        self.input.set_key(&ev.keystroke.key.to_ascii_lowercase(), false);
    }

    pub fn on_modifiers(&mut self, ev: &ModifiersChangedEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let m = ev.modifiers;
        if let Some(CaptureTarget::Keyboard(button)) = self.capture {
            let key = if m.shift {
                Some("shift")
            } else if m.control {
                Some("ctrl")
            } else if m.alt {
                Some("alt")
            } else {
                None
            };
            if let Some(k) = key {
                self.config.input.keyboard.insert(button.key().to_string(), k.to_string());
                self.capture = None;
                self.apply_config();
                cx.notify();
                return;
            }
        }
        self.input.set_key("shift", m.shift);
        self.input.set_key("ctrl", m.control);
        self.input.set_key("alt", m.alt);
    }

    /// Returns true when the UI should refresh.
    pub fn handle_pad_event(&mut self, ev: PadEvent, cx: &mut Context<Self>) -> bool {
        match ev {
            PadEvent::Connected { port, name } => {
                self.pads = self.input.connected_pads();
                let who = port.map(|p| format!(" as player {}", p + 1)).unwrap_or_default();
                self.toast(format!("🎮 {name} connected{who}"), ToastKind::Info);
                true
            }
            PadEvent::Disconnected { name } => {
                self.pads = self.input.connected_pads();
                self.toast(format!("🎮 {name} disconnected"), ToastKind::Info);
                if self.game.as_ref().is_some_and(|g| !g.menu_open) {
                    self.open_menu(cx);
                }
                true
            }
            PadEvent::ButtonPressed { button, .. } => {
                if let Some(CaptureTarget::Gamepad(rb)) = self.capture {
                    self.set_pad_binding(rb, Some(button));
                    return true;
                }
                if self.dialog.is_some() {
                    if button == "East" {
                        self.close_dialog();
                    }
                    return true;
                }
                if let Some(g) = &mut self.game {
                    g.pad_held.insert(button.clone());
                    let combo = g.pad_held.contains("Select") && g.pad_held.contains("Start");
                    if g.menu_open {
                        if let Some(n) = pad_nav(&button) {
                            self.pending_nav.push(n);
                        }
                    } else if combo || button == "Mode" {
                        self.open_menu(cx);
                    }
                    return true;
                }
                if self.screen == Screen::Library {
                    self.lib_pad_held.insert(button.clone());
                    if let Some(n) = pad_nav(&button) {
                        self.pending_nav.push(n);
                    }
                }
                true
            }
            PadEvent::ButtonReleased { button, .. } => {
                if let Some(g) = &mut self.game {
                    g.pad_held.remove(&button);
                }
                self.lib_pad_held.remove(&button);
                // The controller test shows the release.
                self.controls_visible()
            }
            PadEvent::AxisMoved { .. } => false,
        }
    }

    fn game_cmd(&mut self, f: impl FnOnce(&RunningGame) -> Command) {
        if let Some(g) = &self.game {
            g.session.send(f(g));
        }
    }

    pub fn toggle_fast_forward(&mut self) {
        if let Some(g) = &mut self.game {
            g.fast_forward = !g.fast_forward;
            g.session.send(Command::SetFastForward(g.fast_forward));
        }
    }

    /// One step slower (`-1`) or faster (`1`) through [`retro_core::SPEEDS`].
    pub fn step_speed(&mut self, steps: i32) {
        if let Some(g) = &self.game {
            self.set_speed(retro_core::step_speed(g.speed, steps));
        }
    }

    /// Run the game at `speed` (1.0 = normal) and remember it for this game.
    pub fn set_speed(&mut self, speed: f32) {
        let Some(g) = &mut self.game else { return };
        if g.speed != speed {
            g.speed = speed;
            g.session.send(Command::SetSpeed(speed));
            let id = g.game_id.clone();
            if let Some(entry) = id.and_then(|id| self.library.get_mut(&id)) {
                entry.speed = (speed != 1.0).then_some(speed);
                self.mark_library_dirty();
            }
        }
        let note = if speed == 1.0 { " (normal)" } else { "" };
        self.toast(format!("Game speed {}{note}", retro_core::speed_label(speed)), ToastKind::Info);
    }

    pub fn toggle_mute(&mut self) {
        self.config.audio.muted = !self.config.audio.muted;
        if let Some(g) = &self.game {
            g.session.send(Command::SetMuted(self.config.audio.muted));
        }
        let text = if self.config.audio.muted { "Audio muted" } else { "Audio on" };
        self.toast(text, ToastKind::Info);
        self.mark_config_dirty();
    }

    // ------------------------------------------------------------ pause menu

    pub fn open_menu(&mut self, cx: &mut Context<Self>) {
        if let Some(g) = &mut self.game {
            g.menu_open = true;
            g.page = PausePage::Main;
            g.index = 0;
            g.session.send(Command::SetPaused(true));
        }
        self.input.release_all_keys();
        cx.notify();
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        if let Some(g) = &mut self.game {
            g.menu_open = false;
            g.page = PausePage::Main;
            g.session.send(Command::SetPaused(false));
        }
        self.input.release_all_keys();
        cx.notify();
    }

    /// Escape / B in the pause menu: back one page, or resume.
    pub fn menu_back(&mut self, cx: &mut Context<Self>) {
        let Some(g) = &mut self.game else { return };
        if g.page == PausePage::Main {
            self.close_menu(cx);
        } else {
            let item = match g.page {
                PausePage::Save => PauseItem::SaveState,
                PausePage::Load => PauseItem::LoadState,
                PausePage::Mods => PauseItem::Mods,
                _ => PauseItem::CoreOptions,
            };
            g.index = g.menu_items().iter().position(|i| *i == item).unwrap_or(0);
            g.page = PausePage::Main;
            cx.notify();
        }
    }

    pub fn menu_nav(&mut self, nav: Nav, window: &mut Window, cx: &mut Context<Self>) {
        let Some(g) = &mut self.game else { return };
        if nav == Nav::Back {
            self.menu_back(cx);
            return;
        }
        match g.page {
            PausePage::Main => {
                let items = g.menu_items();
                match nav {
                    Nav::Up => g.index = (g.index + items.len() - 1) % items.len(),
                    Nav::Down => g.index = (g.index + 1) % items.len(),
                    Nav::Confirm => {
                        let item = items[g.index.min(items.len() - 1)];
                        self.activate_menu_item(item, window, cx);
                        return;
                    }
                    Nav::Left | Nav::Right if items[g.index.min(items.len() - 1)] == PauseItem::Speed => {
                        self.step_speed(if nav == Nav::Left { -1 } else { 1 });
                    }
                    _ => {}
                }
            }
            PausePage::Save | PausePage::Load => {
                let n = SLOT_COUNT as usize;
                match nav {
                    Nav::Left => g.index = (g.index + n - 1) % n,
                    Nav::Right => g.index = (g.index + 1) % n,
                    Nav::Up => g.index = (g.index + n - 5) % n,
                    Nav::Down => g.index = (g.index + 5) % n,
                    Nav::Confirm => {
                        let slot = g.index as u8 + 1;
                        self.slot_action(slot, cx);
                        return;
                    }
                    Nav::Back => {}
                }
            }
            PausePage::Mods => {
                let count = g.mod_rows().len();
                if count == 0 {
                    return;
                }
                match nav {
                    Nav::Up => g.index = (g.index + count - 1) % count,
                    Nav::Down => g.index = (g.index + 1) % count,
                    Nav::Left => self.step_mod_choice(None, -1),
                    Nav::Right => self.step_mod_choice(None, 1),
                    Nav::Confirm => {
                        self.activate_mod(None, None);
                        return cx.notify();
                    }
                    Nav::Back => {}
                }
                self.reveal_mod_row();
            }
            PausePage::Options => {
                let count = g.visible_options().len();
                if count == 0 {
                    return;
                }
                match nav {
                    Nav::Up => g.index = (g.index + count - 1) % count,
                    Nav::Down => g.index = (g.index + 1) % count,
                    Nav::Left => self.cycle_option(None, -1),
                    Nav::Right | Nav::Confirm => self.cycle_option(None, 1),
                    Nav::Back => {}
                }
            }
        }
        cx.notify();
    }

    pub fn slot_action(&mut self, slot: u8, cx: &mut Context<Self>) {
        let Some(g) = &mut self.game else { return };
        g.slot = slot;
        let save = g.page == PausePage::Save;
        if save {
            g.session.send(Command::SaveState(slot));
            // Stay in the menu so the new thumbnail shows up.
        } else {
            let exists = g.states_dir.join(format!("slot{slot}.state")).exists();
            if !exists {
                self.toast(format!("Slot {slot} is empty"), ToastKind::Info);
                cx.notify();
                return;
            }
            g.session.send(Command::LoadState(slot));
            self.close_menu(cx);
        }
        cx.notify();
    }

    pub fn activate_menu_item(&mut self, item: PauseItem, window: &mut Window, cx: &mut Context<Self>) {
        let Some(g) = &mut self.game else { return };
        match item {
            PauseItem::Resume => self.close_menu(cx),
            PauseItem::Mods => {
                g.page = PausePage::Mods;
                g.index = 0;
                self.mods_scroll.scroll_to_item(0);
            }
            PauseItem::SaveState => {
                g.page = PausePage::Save;
                g.index = g.slot.saturating_sub(1) as usize;
            }
            PauseItem::LoadState => {
                g.page = PausePage::Load;
                g.index = g.slot.saturating_sub(1) as usize;
            }
            PauseItem::Reset => {
                g.session.send(Command::Reset);
                self.close_menu(cx);
            }
            PauseItem::Screenshot => g.session.send(Command::Screenshot),
            // Left / Right change it; Enter puts it back to normal.
            PauseItem::Speed => self.set_speed(1.0),
            PauseItem::CoreOptions => {
                g.page = PausePage::Options;
                g.index = 0;
            }
            PauseItem::NextDisc => {
                g.session.send(Command::NextDisc);
                self.close_menu(cx);
            }
            PauseItem::Controls => {
                let id = g.game_id.clone();
                self.open_mapping(id.as_deref());
            }
            PauseItem::Settings => {
                self.screen = Screen::Settings;
            }
            PauseItem::Quit => self.stop_game(window, cx),
        }
        cx.notify();
    }

    // ------------------------------------------------------------------ mods

    /// F2: the pause menu, straight on the Mods page.
    pub fn open_mods(&mut self, cx: &mut Context<Self>) {
        let Some(g) = &mut self.game else { return };
        if g.mods.is_none() {
            let folder = self.paths.mods.display().to_string();
            self.toast(format!("No mods for this game yet. Mod packs go in {folder}"), ToastKind::Info);
            cx.notify();
            return;
        }
        if g.menu_open && g.page == PausePage::Mods {
            self.close_menu(cx);
            return;
        }
        if !g.menu_open {
            self.open_menu(cx);
        }
        if let Some(g) = &mut self.game {
            g.page = PausePage::Mods;
            g.index = 0;
        }
        self.mods_scroll.scroll_to_item(0);
        cx.notify();
    }

    /// Keep the highlighted mod row in view (rows sit after one heading per category).
    fn reveal_mod_row(&mut self) {
        let Some(g) = &self.game else { return };
        let rows = g.mod_rows();
        let Some(row) = rows.get(g.index) else { return };
        let Some(pack) = &g.mods else { return };
        let cat = pack.categories().iter().position(|c| *c == row.category).unwrap_or(0);
        self.mods_scroll.scroll_to_item(g.index + cat + 1);
    }

    /// Choice mods: move the highlighted option.
    pub fn step_mod_choice(&mut self, index: Option<usize>, dir: i32) {
        let Some(g) = &mut self.game else { return };
        let i = index.unwrap_or(g.index);
        let Some(m) = g.mod_rows().get(i).map(|m| (*m).clone()) else { return };
        if m.kind != mods::ModKind::Choice || m.options.is_empty() {
            return;
        }
        let cur = g.mod_pending.get(&m.id).or(g.mod_state.picked.get(&m.id)).copied().unwrap_or(0) as i32;
        let next = (cur + dir).rem_euclid(m.options.len() as i32) as usize;
        g.mod_pending.insert(m.id, next);
    }

    /// Toggle a toggle, apply an action, or apply a choice (`option`, else the highlighted one).
    pub fn activate_mod(&mut self, index: Option<usize>, option: Option<usize>) {
        let Some(g) = &mut self.game else { return };
        if g.session.stats.ram_size.load(std::sync::atomic::Ordering::Relaxed) == 0 {
            self.toast("This core doesn't expose the console's memory, so mods can't run.", ToastKind::Error);
            return;
        }
        let i = index.unwrap_or(g.index);
        let Some(m) = g.mod_rows().get(i).map(|m| (*m).clone()) else { return };
        let Some(pack) = g.mods.clone() else { return };
        let message = match m.kind {
            mods::ModKind::Toggle | mods::ModKind::Combos => {
                let on = !g.mod_state.on.remove(&m.id);
                if on {
                    g.mod_state.on.insert(m.id.clone());
                }
                if m.kind == mods::ModKind::Combos {
                    // Keys that were down go to the combos now; let go of them on the pad.
                    self.input.release_all_keys();
                }
                format!("{}: {}", m.name, if on { "on" } else { "off" })
            }
            mods::ModKind::Action => {
                g.session.send(Command::Poke(m.set.clone()));
                format!("{} ✓", m.name)
            }
            mods::ModKind::Choice => {
                let pick = option
                    .or(g.mod_pending.get(&m.id).copied())
                    .or(g.mod_state.picked.get(&m.id).copied())
                    .unwrap_or(0)
                    .min(m.options.len().saturating_sub(1));
                g.mod_pending.insert(m.id.clone(), pick);
                g.mod_state.picked.insert(m.id.clone(), pick);
                g.session.send(Command::Poke(m.options[pick].set.clone()));
                format!("{}: {}", m.name, m.options[pick].label)
            }
        };
        g.session.send(Command::SetFreezes(g.mod_state.freezes(&pack)));
        log::info!("mod {}: {message}", m.id);
        self.toast(message, ToastKind::Info);
    }

    /// Is `key` one of the combo keys, with combo keys on?
    fn combo_key_active(&self, key: &str) -> bool {
        let Some(g) = &self.game else { return false };
        let Some(pack) = &g.mods else { return false };
        pack.combos_on(&g.mod_state) && pack.combos.as_ref().is_some_and(|c| c.slot(key).is_some())
    }

    /// Combo keys: play the current fighter's combo for `key` on the controller.
    pub(crate) fn play_combo(&mut self, key: &str) {
        let Some(g) = &self.game else { return };
        let Some(pack) = &g.mods else { return };
        let Some(set) = &pack.combos else { return };
        let Some(slot) = set.slot(key) else { return };
        // Let a combo finish: mashing a key would otherwise restart it over and over.
        if g.session.stats.playing_input.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        let values = g.session.stats.ram_watch.lock().clone();
        let (fighter_id, faces_left) = set.read(pack.combo_values(&values));
        let Some(fighter) = set.fighter(fighter_id) else {
            self.toast("No combos for this fighter", ToastKind::Info);
            return;
        };
        let Some(combo) = fighter.moves.get(slot) else {
            if !fighter.note.is_empty() {
                let note = fighter.note.clone();
                self.toast(note, ToastKind::Info);
            }
            return;
        };
        match set.frames(&combo.input, faces_left) {
            Ok(frames) => {
                g.session.send(Command::PlayInput { port: set.port, frames });
                // Set here too, so a second press before the next frame is ignored as well.
                g.session.stats.playing_input.store(true, std::sync::atomic::Ordering::Relaxed);
                let text = format!("{} · {}", key.to_uppercase(), combo.name);
                self.toast(text, ToastKind::Info);
            }
            Err(e) => log::error!("combo {:?}: {e:#}", combo.name),
        }
    }

    /// Turn every mod off.
    pub fn clear_mods(&mut self) {
        let Some(g) = &mut self.game else { return };
        g.mod_state = Default::default();
        g.mod_pending.clear();
        g.session.send(Command::SetFreezes(Vec::new()));
        self.toast("All mods off", ToastKind::Info);
    }

    /// Step a core option (the selected one, or `index`) by `dir` and remember it.
    pub fn cycle_option(&mut self, index: Option<usize>, dir: i32) {
        let Some(g) = &mut self.game else { return };
        let visible: Vec<(String, Vec<String>, String)> = g
            .visible_options()
            .iter()
            .map(|(d, v)| (d.key.clone(), d.values.iter().map(|(v, _)| v.clone()).collect(), v.clone()))
            .collect();
        let i = index.unwrap_or(g.index);
        let Some((key, values, current)) = visible.get(i) else { return };
        if values.is_empty() {
            return;
        }
        let pos = values.iter().position(|v| v == current).unwrap_or(0) as i32;
        let next = values[(pos + dir).rem_euclid(values.len() as i32) as usize].clone();
        if let Some(entry) = g.options.iter_mut().find(|(d, _)| &d.key == key) {
            entry.1 = next.clone();
        }
        g.session.send(Command::SetOption(key.clone(), next.clone()));
        let core = g.core_id.clone();
        self.config.cores.options.entry(core).or_default().insert(key.clone(), next);
        self.mark_config_dirty();
    }

    // -------------------------------------------------------------- library

    pub fn nav(&mut self, nav: Nav, window: &mut Window, cx: &mut Context<Self>) {
        let games: Vec<String> = self.visible_games().iter().map(|g| g.id.clone()).collect();
        if games.is_empty() {
            if nav == Nav::Back {
                self.query.clear();
                self.section = Section::All;
                cx.notify();
            }
            return;
        }
        let cols = self.grid_cols.max(1);
        let cur = self.selected.as_ref().and_then(|id| games.iter().position(|g| g == id));
        let next = match (nav, cur) {
            (Nav::Confirm, Some(i)) => {
                let id = games[i].clone();
                self.launch(&id, None, false, window, cx);
                return;
            }
            (Nav::Back, _) => {
                if !self.query.is_empty() {
                    self.query.clear();
                } else {
                    self.selected = None;
                }
                cx.notify();
                return;
            }
            (_, None) => 0,
            (Nav::Left, Some(i)) => i.saturating_sub(1),
            (Nav::Right, Some(i)) => (i + 1).min(games.len() - 1),
            (Nav::Up, Some(i)) => i.saturating_sub(cols),
            (Nav::Down, Some(i)) => (i + cols).min(games.len() - 1),
        };
        self.selected = Some(games[next].clone());
        // Item 0 of the page list is the header (banner and strips).
        self.page.scroll_to_reveal_item(1 + next / cols);
        cx.notify();
    }

    /// Games in the current section / search, in display order.
    pub fn visible_games(&self) -> Vec<&retro_common::library::GameEntry> {
        let system = match self.section {
            Section::System(s) => Some(s),
            _ => None,
        };
        let mut v = self.library.filter(&self.query, system);
        match self.section {
            Section::Recent => {
                v.retain(|g| g.last_played.is_some());
                v.sort_by_key(|g| std::cmp::Reverse(g.last_played));
                return v;
            }
            Section::Favorites => v.retain(|g| g.favorite),
            _ => {}
        }
        match self.sort {
            SortMode::Title => {}
            SortMode::LastPlayed => v.sort_by_key(|g| std::cmp::Reverse(g.last_played.unwrap_or(0))),
            SortMode::MostPlayed => v.sort_by_key(|g| std::cmp::Reverse(g.playtime_secs)),
        }
        v
    }

    pub fn close_dialog(&mut self) {
        if matches!(self.dialog, Some(Dialog::BiosReport(_))) {
            self.config.general.bios_report_shown = true;
            self.mark_config_dirty();
        }
        self.dialog = None;
    }

    pub fn leave_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.capture = None;
        self.screen = Screen::Library;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// Gamepad navigation queued by `tick` (it has no window).
    pub fn run_pending_nav(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pending = std::mem::take(&mut self.pending_nav);
        for n in pending {
            if self.game.as_ref().is_some_and(|g| g.menu_open) {
                self.menu_nav(n, window, cx);
            } else if self.game.is_none() && self.screen == Screen::Library && self.dialog.is_none() {
                self.nav(n, window, cx);
            }
        }
    }
}
