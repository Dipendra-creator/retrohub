//! Brambleland: an original side-scrolling platformer built into RetroHub.
//!
//! Juni the fox runs and jumps through four worlds of three stages each to
//! relight the Sun Lanterns that Baron Gnarl put out. The game is a plain
//! state machine: feed it one frame of buttons with [`Game::step`] and read
//! back a 400x224 0RGB picture and 735 stereo samples of 44.1 kHz audio.

pub mod art;
mod audio;
mod boss;
mod draw;
pub mod font;
pub mod gfx;
pub mod level;
pub mod levels;
mod music;
pub mod world;

use audio::{Mixer, Sfx};
use gfx::{Blit, Fb, H, W};
use level::Theme;
use music::Song;
use serde::{Deserialize, Serialize};
pub use world::Power;
use world::{Ctx, Outcome, Phase, World};

pub const WIDTH: usize = 400;
pub const HEIGHT: usize = 224;
pub const FPS: f64 = 60.0;
pub const SAMPLE_RATE: f64 = audio::RATE as f64;
/// Battery save: progress and high score.
pub const SRAM_SIZE: usize = 64;
/// Bytes reserved for a save state; a busy stage serialises to about 10 KB.
pub const STATE_SIZE: usize = 256 * 1024;

const START_LIVES: u8 = 5;
const SAVE_MAGIC: &[u8; 4] = b"BRM1";

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Buttons(pub u16);

impl Buttons {
    pub const UP: u16 = 1;
    pub const DOWN: u16 = 2;
    pub const LEFT: u16 = 4;
    pub const RIGHT: u16 = 8;
    pub const JUMP: u16 = 16;
    pub const RUN: u16 = 32;
    pub const START: u16 = 64;
    pub const SELECT: u16 = 128;

    pub fn has(self, b: u16) -> bool {
        self.0 & b != 0
    }
}

/// What carries over from stage to stage.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Run {
    pub lives: u8,
    pub gems: u16,
    pub score: u32,
    pub power: Power,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Card,
    Play,
    WorldClear,
    GameOver,
    Ending,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct State {
    screen: Screen,
    t: u32,
    sel: u8,
    level: usize,
    run: Run,
    world: Option<World>,
    paused: bool,
    checkpoint: bool,
    prev: Buttons,
    hiscore: u32,
}

pub struct Game {
    st: State,
    fb: Vec<u32>,
    mixer: Mixer,
    sfx: Vec<Sfx>,
    sram: [u8; SRAM_SIZE],
    scenery: World,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    pub fn new() -> Game {
        let mut scenery = World::new(0, Power::Small, false);
        scenery.p.y = 9999.0;
        Game {
            st: State {
                screen: Screen::Title,
                t: 0,
                sel: 0,
                level: 0,
                run: Run { lives: START_LIVES, gems: 0, score: 0, power: Power::Small },
                world: None,
                paused: false,
                checkpoint: false,
                prev: Buttons::default(),
                hiscore: 0,
            },
            fb: vec![0; WIDTH * HEIGHT],
            mixer: Mixer::new(),
            sfx: Vec::new(),
            sram: [0; SRAM_SIZE],
            scenery,
        }
    }

    /// Back to the title screen (the battery save is kept).
    pub fn reset(&mut self) {
        let sram = self.sram;
        *self = Game::new();
        self.sram = sram;
    }

    pub fn frame(&self) -> &[u32] {
        &self.fb
    }

    /// Interleaved stereo samples for the last frame.
    pub fn audio(&self) -> &[i16] {
        &self.mixer.out
    }

    pub fn sram(&mut self) -> &mut [u8] {
        &mut self.sram
    }

    pub fn screen(&self) -> Screen {
        self.st.screen
    }

    pub fn level(&self) -> usize {
        self.st.level
    }

    pub fn world(&self) -> Option<&World> {
        self.st.world.as_ref()
    }

    pub fn run(&self) -> &Run {
        &self.st.run
    }

    /// Furthest stage reached, from the battery save.
    pub fn best_level(&self) -> usize {
        if &self.sram[0..4] == SAVE_MAGIC {
            (self.sram[4] as usize).min(levels::LEVELS.len() - 1)
        } else {
            0
        }
    }

    fn saved_hiscore(&self) -> u32 {
        if &self.sram[0..4] == SAVE_MAGIC {
            u32::from_le_bytes([self.sram[8], self.sram[9], self.sram[10], self.sram[11]])
        } else {
            0
        }
    }

    fn save_progress(&mut self) {
        let best = self.best_level().max(self.st.level).min(levels::LEVELS.len() - 1);
        let hi = self.saved_hiscore().max(self.st.hiscore).max(self.st.run.score);
        self.sram[0..4].copy_from_slice(SAVE_MAGIC);
        self.sram[4] = best as u8;
        self.sram[8..12].copy_from_slice(&hi.to_le_bytes());
    }

    pub fn save_state(&self) -> Vec<u8> {
        let json = serde_json::to_vec(&self.st).unwrap_or_default();
        let mut out = Vec::with_capacity(json.len() + 8);
        out.extend_from_slice(b"BRS1");
        out.extend_from_slice(&(json.len() as u32).to_le_bytes());
        out.extend_from_slice(&json);
        out
    }

    pub fn load_state(&mut self, data: &[u8]) -> bool {
        if data.len() < 8 || &data[0..4] != b"BRS1" {
            return false;
        }
        let n = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
        let Some(json) = data.get(8..8 + n) else { return false };
        match serde_json::from_slice::<State>(json) {
            Ok(st) => {
                self.st = st;
                self.mixer.play(None);
                true
            }
            Err(_) => false,
        }
    }

    /// Run one frame.
    pub fn step(&mut self, input: Buttons) {
        let prev = self.st.prev;
        let pressed = Buttons(input.0 & !prev.0);
        self.st.t = self.st.t.wrapping_add(1);
        match self.st.screen {
            Screen::Title => self.title(pressed),
            Screen::Card => {
                if self.st.t == 1 {
                    self.save_progress();
                }
                if self.st.t > 150 || (self.st.t > 40 && pressed.has(Buttons::START | Buttons::JUMP)) {
                    self.st.world = Some(World::new(self.st.level, self.st.run.power, self.st.checkpoint));
                    self.goto(Screen::Play);
                }
            }
            Screen::Play => self.play(input, prev, pressed),
            Screen::WorldClear => {
                if self.st.t > 330 || (self.st.t > 90 && pressed.has(Buttons::START | Buttons::JUMP)) {
                    self.next_level();
                }
            }
            Screen::GameOver => {
                if self.st.t > 360 || (self.st.t > 90 && pressed.has(Buttons::START | Buttons::JUMP)) {
                    self.st.sel = if self.best_level() > 0 { 1 } else { 0 };
                    self.st.world = None;
                    self.goto(Screen::Title);
                }
            }
            Screen::Ending => {
                if self.st.t > 1200 && pressed.has(Buttons::START | Buttons::JUMP) {
                    self.st.world = None;
                    self.st.sel = 0;
                    self.goto(Screen::Title);
                }
            }
        }
        self.st.prev = input;
        let hi = self.st.hiscore.max(self.st.run.score);
        self.st.hiscore = hi;

        self.music();
        for s in self.sfx.drain(..) {
            self.mixer.sfx(s);
        }
        self.render();
        self.mixer.render();
    }

    fn goto(&mut self, s: Screen) {
        self.st.screen = s;
        self.st.t = 0;
    }

    fn title(&mut self, pressed: Buttons) {
        let can_continue = self.best_level() > 0;
        if self.st.t == 1 {
            self.st.hiscore = self.st.hiscore.max(self.saved_hiscore());
        }
        if can_continue && pressed.has(Buttons::UP | Buttons::DOWN | Buttons::SELECT) {
            self.st.sel ^= 1;
            self.sfx.push(Sfx::Menu);
        }
        if !can_continue {
            self.st.sel = 0;
        }
        let max = self.scenery.max_cam();
        self.scenery.cam = (self.scenery.cam + 0.4) % max.max(1.0);
        self.scenery.t = self.scenery.t.wrapping_add(1);
        if self.st.t > 20 && pressed.has(Buttons::START | Buttons::JUMP) {
            self.sfx.push(Sfx::Confirm);
            self.st.run = Run { lives: START_LIVES, gems: 0, score: 0, power: Power::Small };
            self.st.level = if self.st.sel == 1 { self.best_level() } else { 0 };
            self.st.checkpoint = false;
            self.goto(Screen::Card);
        }
    }

    fn play(&mut self, input: Buttons, prev: Buttons, pressed: Buttons) {
        let Some(mut world) = self.st.world.take() else {
            self.goto(Screen::Title);
            return;
        };
        if pressed.has(Buttons::START) && world.phase == Phase::Play {
            self.st.paused = !self.st.paused;
            self.sfx.push(Sfx::Pause);
        }
        if !self.st.paused {
            let mut cx = Ctx { run: &mut self.st.run, sfx: &mut self.sfx };
            world.update(input, prev, &mut cx);
        }
        let outcome = match world.phase {
            Phase::Done(o) => Some(o),
            _ => None,
        };
        let got_checkpoint = world.got_checkpoint;
        self.st.world = Some(world);
        match outcome {
            Some(Outcome::Died) => {
                self.st.run.lives = self.st.run.lives.saturating_sub(1);
                self.st.run.power = Power::Small;
                self.st.checkpoint = got_checkpoint;
                if self.st.run.lives == 0 {
                    self.save_progress();
                    self.goto(Screen::GameOver);
                } else {
                    self.goto(Screen::Card);
                }
            }
            Some(Outcome::Cleared) => self.next_level(),
            Some(Outcome::WorldCleared) => self.goto(Screen::WorldClear),
            None => {}
        }
    }

    fn next_level(&mut self) {
        self.st.checkpoint = false;
        self.st.level += 1;
        if self.st.level >= levels::LEVELS.len() {
            self.st.level = levels::LEVELS.len() - 1;
            self.save_progress();
            self.goto(Screen::Ending);
        } else {
            self.goto(Screen::Card);
        }
    }

    fn music(&mut self) {
        let mut tempo = 1.0;
        let song = match self.st.screen {
            Screen::Title => Some(Song::Title),
            Screen::Card => None,
            Screen::WorldClear => Some(Song::WorldClear),
            Screen::GameOver => Some(Song::GameOver),
            Screen::Ending => Some(Song::Ending),
            Screen::Play => match &self.st.world {
                _ if self.st.paused => None,
                Some(w) => match w.phase {
                    Phase::Dying { .. } | Phase::Done(Outcome::Died) => Some(Song::Death),
                    Phase::Goal { .. } | Phase::Done(Outcome::Cleared) => Some(Song::Clear),
                    Phase::Lantern { .. } | Phase::Done(Outcome::WorldCleared) => Some(Song::WorldClear),
                    _ if w.boss_beaten => None,
                    _ if w.p.comet > 0 => Some(Song::Comet),
                    _ if w.boss_started => Some(Song::Boss),
                    _ => {
                        if w.time < 100 {
                            tempo = 1.25;
                        }
                        Some(theme_song(w.theme))
                    }
                },
                None => None,
            },
        };
        self.mixer.tempo = tempo;
        self.mixer.play(song);
    }

    // ------------------------------------------------------------ drawing

    fn render(&mut self) {
        let best = self.best_level();
        let mut fb = Fb::new(&mut self.fb);
        match self.st.screen {
            Screen::Title => {
                self.scenery.draw(&mut fb, Power::Small);
                draw_title(&mut fb, self.st.t, self.st.sel, best, self.st.hiscore);
            }
            Screen::Card => draw_card(&mut fb, self.st.level, self.st.run.lives),
            Screen::Play | Screen::WorldClear => {
                if let Some(w) = &self.st.world {
                    w.draw(&mut fb, self.st.run.power);
                    draw_hud(&mut fb, &self.st.run, w, self.st.level);
                }
                if self.st.paused {
                    fb.blend_rect(0, 0, W, H, 0x000000, 140);
                    font::center(&mut fb, W / 2, 96, "PAUSED", 0xffffff, 3);
                    font::center(&mut fb, W / 2, 130, "PRESS START TO GO ON", 0xd8d0e8, 1);
                }
                if self.st.screen == Screen::WorldClear {
                    draw_world_clear(&mut fb, self.st.level, self.st.t);
                }
            }
            Screen::GameOver => {
                fb.clear(0x0e0a16);
                font::center(&mut fb, W / 2, 84, "GAME OVER", 0xff6a5a, 4);
                let s = format!("SCORE {:07}", self.st.run.score);
                font::center(&mut fb, W / 2, 132, &s, 0xffffff, 1);
                font::center(&mut fb, W / 2, 150, "CONTINUE FROM THE TITLE SCREEN", 0xa8a0c0, 1);
            }
            Screen::Ending => draw_ending(&mut fb, &mut self.scenery, self.st.t, self.st.run.score),
        }
    }
}

fn theme_song(t: Theme) -> Song {
    match t {
        Theme::Meadow | Theme::Dusk => Song::Meadow,
        Theme::Burrow | Theme::Crystal | Theme::Depths => Song::Cave,
        Theme::Keep | Theme::Fort | Theme::Tower | Theme::Citadel => Song::Castle,
        Theme::Sky | Theme::Canopy => Song::Sky,
        Theme::Ash => Song::Ash,
    }
}

pub fn stage_name(idx: usize) -> String {
    format!("{}-{}", idx / 3 + 1, idx % 3 + 1)
}

fn draw_hud(fb: &mut Fb, run: &Run, w: &World, level: usize) {
    let a = art::art();
    fb.blend_rect(0, 0, W, 14, 0x0a0614, 110);
    fb.blit(a.get("juni_head"), a.pal("juni"), 6, 3, Blit::default());
    font::text(fb, 17, 4, &format!("*{}", run.lives), 0xffffff, 1);
    // A small gem.
    let gx = 52;
    fb.tri([(gx, 6), (gx + 8, 6), (gx + 4, 11)], 0x1a4ac8);
    fb.rect(gx + 1, 3, 7, 3, 0x3a8aff);
    fb.rect(gx + 2, 3, 2, 2, 0xa8dcff);
    font::text(fb, gx + 11, 4, &format!("*{:02}", run.gems), 0xffffff, 1);
    font::center(fb, W / 2, 4, &format!("{:07}", run.score), 0xffffff, 1);
    font::text(fb, W - 118, 4, &stage_name(level), 0xffe08a, 1);
    let tc = if w.time < 100 && (w.t / 15).is_multiple_of(2) { 0xff6a5a } else { 0xffffff };
    font::text(fb, W - 72, 4, &format!("TIME {:03}", w.time.max(0)), tc, 1);
}

fn draw_title(fb: &mut Fb, t: u32, sel: u8, best: usize, hiscore: u32) {
    let a = art::art();
    fb.blend_rect(0, 0, W, H, 0x10203a, 50);
    let bob = ((t as f32 * 0.05).sin() * 2.0) as i32;
    font::title(fb, W / 2, 30 + bob, "BRAMBLELAND", 0xffe27a, 0xf28a2e, 4);
    font::center(fb, W / 2, 70, "JUNI AND THE SUN LANTERNS", 0xfff6d8, 1);
    // Juni and friends on the grass.
    let s = a.get("juni_s_stand");
    fb.blit_scaled(s, a.pal("juni"), 40, 140, 3, Blit::default());
    let m = a.get(if (t / 12).is_multiple_of(2) { "mudlet_a" } else { "mudlet_b" });
    fb.blit_scaled(m, a.default_pal(m), 330, 164, 2, Blit::default());
    let l = a.get("lantern_lit");
    fb.blit_scaled(l, a.default_pal(l), 290, 100 + bob, 2, Blit::default());
    let items: Vec<String> = if best > 0 {
        vec!["NEW GAME".into(), format!("CONTINUE  {}", stage_name(best))]
    } else {
        vec!["PRESS START".into()]
    };
    for (i, it) in items.iter().enumerate() {
        let y = 112 + i as i32 * 16;
        let on = best == 0 || i as u8 == sel;
        let c = if on { 0xffffff } else { 0x9a94b0 };
        if best == 0 && (t / 30) % 2 == 1 {
            continue;
        }
        font::center(fb, W / 2, y, it, c, 1);
        if on && best > 0 {
            let wdt = font::width(it, 1);
            font::text(fb, W / 2 - wdt / 2 - 12 - ((t / 8) % 2) as i32, y, ">", 0xffe08a, 1);
        }
    }
    font::center(fb, W / 2, 196, &format!("HI {hiscore:07}"), 0xffe08a, 1);
    font::center(fb, W / 2, 210, "A RETROHUB ORIGINAL", 0xc8d8f0, 1);
}

fn draw_card(fb: &mut Fb, level: usize, lives: u8) {
    let a = art::art();
    let def = &levels::LEVELS[level];
    let lk = draw::look(def.theme);
    fb.clear(0x0c0814);
    fb.blend_rect(0, 70, W, 84, lk.sky.0, 120);
    fb.rect(0, 70, W, 1, gfx::shade(lk.sky.1, -40));
    fb.rect(0, 153, W, 1, gfx::shade(lk.sky.1, -40));
    font::center(fb, W / 2, 82, &format!("WORLD {}", stage_name(level)), 0xffffff, 3);
    font::center(fb, W / 2, 112, def.name, 0xffe08a, 1);
    if let Some(boss) = def.guardian {
        font::center(fb, W / 2, 128, &format!("GUARDIAN: {boss}"), 0xff9a8a, 1);
    }
    let s = a.get("juni_s_stand");
    fb.blit(s, a.pal("juni"), W / 2 - 26, 168, Blit::default());
    font::text(fb, W / 2 - 4, 174, &format!("* {lives}"), 0xffffff, 1);
}

fn draw_world_clear(fb: &mut Fb, level: usize, t: u32) {
    let world = level / 3 + 1;
    let name = ["MEADOW", "AMBER", "SKY", "EMBER"][(world - 1).min(3)];
    let k = (t * 6).min(140);
    fb.blend_rect(0, 60, W, 80, 0x0a0614, k);
    if t > 20 {
        font::center(fb, W / 2, 74, &format!("WORLD {world} CLEAR!"), 0xffe27a, 3);
        font::center(fb, W / 2, 106, &format!("THE {name} LANTERN SHINES AGAIN"), 0xffffff, 1);
        let left = 4usize.saturating_sub(world);
        let line = if left == 0 {
            "BRAMBLELAND IS BRIGHT ONCE MORE".to_string()
        } else {
            format!("{left} LANTERN{} STILL DARK", if left == 1 { " IS" } else { "S ARE" })
        };
        font::center(fb, W / 2, 122, &line, 0xc8c0e0, 1);
    }
}

fn draw_ending(fb: &mut Fb, scenery: &mut World, t: u32, score: u32) {
    scenery.cam = (t as f32 * 0.3) % scenery.max_cam().max(1.0);
    scenery.t = t;
    scenery.theme = Theme::Dusk;
    scenery.draw(fb, Power::Small);
    fb.blend_rect(0, 0, W, H, 0x1a0a20, 90);
    let lines = [
        "THE FOUR SUN LANTERNS SHINE AGAIN.",
        "BARON GNARL HAS RUN OFF TO SULK",
        "IN HIS EMPTY CITADEL.",
        "",
        "BRAMBLELAND IS BRIGHT ONCE MORE.",
        "THANK YOU, JUNI!",
        "",
        "BRAMBLELAND",
        "A RETROHUB ORIGINAL",
        "STORY, CODE, ART AND MUSIC MADE FOR RETROHUB",
    ];
    let y0 = (H + 10 - t as i32 / 2).max(24);
    for (i, l) in lines.iter().enumerate() {
        let y = y0 + i as i32 * 13;
        if (-10..H - 40).contains(&y) {
            let c = if i == 7 { 0xffe27a } else { 0xffffff };
            font::center(fb, W / 2, y, l, c, 1);
        }
    }
    if t > 700 {
        font::center(fb, W / 2, 196, &format!("FINAL SCORE {score:07}"), 0xffe08a, 1);
    }
    if t > 1200 && (t / 30).is_multiple_of(2) {
        font::center(fb, W / 2, 210, "PRESS START", 0xffffff, 1);
    }
    let a = art::art();
    for i in 0..4 {
        let l = a.get("lantern_lit");
        let x = 70 + i * 80;
        let bob = ((t as f32 * 0.05 + i as f32).sin() * 3.0) as i32;
        fb.glow(x + 8, 166 + bob, 20, 20, 0xffe08a, 110);
        fb.blit(l, a.default_pal(l), x, 158 + bob, Blit::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(g: &mut Game, b: u16) {
        g.step(Buttons(b));
        g.step(Buttons(0));
    }

    fn until(g: &mut Game, s: Screen, max: usize) {
        for _ in 0..max {
            if g.screen() == s {
                return;
            }
            g.step(Buttons(0));
        }
        assert_eq!(g.screen(), s, "never reached {s:?}");
    }

    fn start(g: &mut Game) {
        for _ in 0..30 {
            g.step(Buttons(0));
        }
        press(g, Buttons::START);
        assert_eq!(g.screen(), Screen::Card);
        until(g, Screen::Play, 200);
    }

    fn finish_stage(g: &mut Game) {
        let w = g.st.world.as_mut().unwrap();
        w.phase = Phase::Done(if w.boss.is_some() { Outcome::WorldCleared } else { Outcome::Cleared });
        g.step(Buttons(0));
    }

    #[test]
    fn a_whole_game_runs_from_title_to_ending() {
        let mut g = Game::new();
        start(&mut g);
        for level in 0..levels::LEVELS.len() {
            assert_eq!(g.level(), level);
            assert_eq!(g.screen(), Screen::Play);
            for _ in 0..60 {
                g.step(Buttons(Buttons::RIGHT));
            }
            finish_stage(&mut g);
            if levels::LEVELS[level].guardian.is_some() {
                assert_eq!(g.screen(), Screen::WorldClear);
                until(&mut g, if level + 1 == levels::LEVELS.len() { Screen::Ending } else { Screen::Card }, 400);
            }
            if g.screen() == Screen::Card {
                until(&mut g, Screen::Play, 200);
            }
        }
        assert_eq!(g.screen(), Screen::Ending);
        for _ in 0..1300 {
            g.step(Buttons(0));
        }
        press(&mut g, Buttons::START);
        assert_eq!(g.screen(), Screen::Title);
        // The battery save remembers the furthest stage.
        assert_eq!(g.best_level(), levels::LEVELS.len() - 1);
    }

    #[test]
    fn losing_every_life_ends_the_game_and_continue_resumes_the_stage() {
        let mut g = Game::new();
        start(&mut g);
        finish_stage(&mut g);
        until(&mut g, Screen::Play, 200);
        assert_eq!(g.level(), 1);
        for life in (0..START_LIVES).rev() {
            g.st.world.as_mut().unwrap().phase = Phase::Done(Outcome::Died);
            g.step(Buttons(0));
            assert_eq!(g.run().lives, life);
            if life > 0 {
                assert_eq!(g.screen(), Screen::Card);
                until(&mut g, Screen::Play, 200);
            }
        }
        assert_eq!(g.screen(), Screen::GameOver);
        until(&mut g, Screen::Title, 400);
        // Keep the battery save across a reset, as the frontend does.
        let sram = g.sram().to_vec();
        let mut g = Game::new();
        g.sram().copy_from_slice(&sram);
        for _ in 0..30 {
            g.step(Buttons(0));
        }
        press(&mut g, Buttons::DOWN);
        press(&mut g, Buttons::START);
        until(&mut g, Screen::Play, 200);
        assert_eq!(g.level(), 1);
        assert_eq!(g.run().lives, START_LIVES);
    }

    #[test]
    fn save_states_round_trip() {
        let mut g = Game::new();
        start(&mut g);
        for f in 0..300 {
            g.step(Buttons(if f % 40 < 20 { Buttons::RIGHT | Buttons::JUMP } else { Buttons::RIGHT }));
        }
        let saved = g.save_state();
        assert!(saved.len() * 16 < STATE_SIZE, "states stay far below the reserved size");
        let inputs: Vec<u16> = (0..200).map(|f| if f % 30 < 10 { Buttons::JUMP } else { Buttons::RIGHT }).collect();
        for &b in &inputs {
            g.step(Buttons(b));
        }
        let after = g.frame().to_vec();
        assert!(g.load_state(&saved));
        for &b in &inputs {
            g.step(Buttons(b));
        }
        assert_eq!(g.frame(), &after[..], "replaying from a state gives the same picture");
        assert!(!g.load_state(b"nonsense"));
    }

    #[test]
    fn every_stage_survives_random_play() {
        let mut seed = 0x1234_5678u32;
        for level in 0..levels::LEVELS.len() {
            for power in [Power::Small, Power::Ember] {
                let mut w = World::new(level, power, level % 2 == 1);
                let mut run = Run { lives: 99, gems: 0, score: 0, power };
                let mut sfx = Vec::new();
                let mut prev = Buttons(0);
                let mut b = 0;
                for f in 0..6000 {
                    if f % 9 == 0 {
                        seed ^= seed << 13;
                        seed ^= seed >> 17;
                        seed ^= seed << 5;
                        b = [
                            Buttons::RIGHT,
                            Buttons::RIGHT | Buttons::JUMP,
                            Buttons::RIGHT | Buttons::RUN,
                            Buttons::LEFT,
                            Buttons::DOWN,
                            Buttons::JUMP | Buttons::RUN,
                        ][(seed % 6) as usize];
                    }
                    let mut cx = Ctx { run: &mut run, sfx: &mut sfx };
                    w.update(Buttons(b), prev, &mut cx);
                    sfx.clear();
                    prev = Buttons(b);
                    if let Phase::Done(_) = w.phase {
                        break;
                    }
                }
                let mut fb = vec![0u32; WIDTH * HEIGHT];
                w.draw(&mut Fb::new(&mut fb), run.power);
            }
        }
    }
}
