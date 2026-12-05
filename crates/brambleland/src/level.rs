//! Tiles, themes and the builder the levels are written with.

use serde::{Deserialize, Serialize};

/// Level height in tiles (the screen is 14 tiles tall).
pub const ROWS: i32 = 14;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum T {
    Empty = 0,
    Ground,
    Brick,
    RuneGem,
    RunePower,
    RuneComet,
    RuneLife,
    BrickGems,
    BrickPower,
    BrickComet,
    HiddenGem,
    HiddenLife,
    Used,
    Stone,
    Plank,
    Spikes,
    Lava,
    Gem,
    StumpTL,
    StumpTR,
    StumpL,
    StumpR,
}

impl T {
    pub fn from_u8(v: u8) -> T {
        use T::*;
        const ALL: [T; 22] = [
            Empty, Ground, Brick, RuneGem, RunePower, RuneComet, RuneLife, BrickGems, BrickPower, BrickComet,
            HiddenGem, HiddenLife, Used, Stone, Plank, Spikes, Lava, Gem, StumpTL, StumpTR, StumpL, StumpR,
        ];
        ALL.get(v as usize).copied().unwrap_or(Empty)
    }

    /// Blocks everything from every side.
    pub fn solid(self) -> bool {
        use T::*;
        matches!(
            self,
            Ground
                | Brick
                | RuneGem
                | RunePower
                | RuneComet
                | RuneLife
                | BrickGems
                | BrickPower
                | BrickComet
                | Used
                | Stone
                | Spikes
                | StumpTL
                | StumpTR
                | StumpL
                | StumpR
        )
    }

    /// Can be stood on from above but jumped through from below.
    pub fn semisolid(self) -> bool {
        self == T::Plank
    }

    pub fn hidden(self) -> bool {
        matches!(self, T::HiddenGem | T::HiddenLife)
    }

    /// Reacts when hit from below.
    pub fn bumpable(self) -> bool {
        use T::*;
        matches!(
            self,
            Brick
                | RuneGem
                | RunePower
                | RuneComet
                | RuneLife
                | BrickGems
                | BrickPower
                | BrickComet
                | HiddenGem
                | HiddenLife
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Theme {
    Meadow,
    Burrow,
    Keep,
    Dusk,
    Crystal,
    Fort,
    Sky,
    Canopy,
    Tower,
    Ash,
    Depths,
    Citadel,
}

impl Theme {
    pub fn castle(self) -> bool {
        matches!(self, Theme::Keep | Theme::Fort | Theme::Tower | Theme::Citadel)
    }
    pub fn underground(self) -> bool {
        matches!(self, Theme::Burrow | Theme::Crystal | Theme::Depths)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum BossKind {
    Mudmaw,
    Shellord,
    Stormwing,
    Gnarl,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Foe {
    Mudlet,
    Snail,
    Flitter,
    Thornhog,
    Hopper,
    /// Jumps out of lava; the argument is the jump height in tiles.
    Cinder(i32),
    Dropstone,
    /// A spinning chain of spiked balls: links and speed (negative = counter-clockwise).
    Mace(i32, i32),
    /// Moving platform: range in tiles.
    PlatH(i32),
    PlatV(i32),
    PlatFall,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Spawn {
    pub x: i32,
    pub y: i32,
    pub foe: Foe,
}

pub struct Level {
    pub w: i32,
    pub tiles: Vec<u8>,
    pub spawns: Vec<Spawn>,
    pub start: (i32, i32),
    pub checkpoint: Option<(i32, i32)>,
    /// Goal gate: column and the row of the ground it stands on.
    pub goal: Option<(i32, i32)>,
    /// Boss arena: first column and the boss.
    pub boss: Option<(i32, BossKind)>,
}

/// Builder used by `levels.rs`. Coordinates are tiles; row 0 is the top,
/// row 13 the bottom. `ground(x0, x1, h)` fills the bottom `h` rows.
pub struct B {
    pub lv: Level,
}

impl B {
    pub fn new(w: i32) -> B {
        B {
            lv: Level {
                w,
                tiles: vec![0; (w * ROWS) as usize],
                spawns: Vec::new(),
                start: (2, 11),
                checkpoint: None,
                goal: None,
                boss: None,
            },
        }
    }

    pub fn finish(self) -> Level {
        self.lv
    }

    pub fn set(&mut self, x: i32, y: i32, t: T) {
        if (0..self.lv.w).contains(&x) && (0..ROWS).contains(&y) {
            self.lv.tiles[(y * self.lv.w + x) as usize] = t as u8;
        }
    }

    pub fn get(&self, x: i32, y: i32) -> T {
        if (0..self.lv.w).contains(&x) && (0..ROWS).contains(&y) {
            T::from_u8(self.lv.tiles[(y * self.lv.w + x) as usize])
        } else {
            T::Empty
        }
    }

    /// Fill a rectangle of columns `x0..x1` and rows `y0..y1`.
    pub fn fill(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, t: T) {
        for y in y0..y1 {
            for x in x0..x1 {
                self.set(x, y, t);
            }
        }
    }

    /// Ground `h` tiles high over columns `x0..x1`.
    pub fn ground(&mut self, x0: i32, x1: i32, h: i32) {
        self.fill(x0, ROWS - h, x1, ROWS, T::Ground);
    }

    /// Ceiling `h` tiles deep over columns `x0..x1`.
    pub fn ceiling(&mut self, x0: i32, x1: i32, h: i32) {
        self.fill(x0, 0, x1, h, T::Ground);
    }

    /// Place tiles from a string, left to right, starting at (x, y).
    /// `#` ground, `B` brick, `?` rune (gem), `P` rune (power), `C` rune (comet),
    /// `L` rune (clover), `M` brick (many gems), `p` brick (power),
    /// `c` brick (comet), `h` hidden gem, `l` hidden clover, `S` stone,
    /// `=` plank, `^` spikes, `~` lava, `o` gem, `_` clear. Spaces are skipped.
    pub fn row(&mut self, x: i32, y: i32, s: &str) {
        for (i, ch) in s.chars().enumerate() {
            let t = match ch {
                '#' => T::Ground,
                'B' => T::Brick,
                '?' => T::RuneGem,
                'P' => T::RunePower,
                'C' => T::RuneComet,
                'L' => T::RuneLife,
                'M' => T::BrickGems,
                'p' => T::BrickPower,
                'c' => T::BrickComet,
                'h' => T::HiddenGem,
                'l' => T::HiddenLife,
                'S' => T::Stone,
                '=' => T::Plank,
                '^' => T::Spikes,
                '~' => T::Lava,
                'o' => T::Gem,
                '_' => T::Empty,
                _ => continue,
            };
            self.set(x + i as i32, y, t);
        }
    }

    /// Top row of the solid stack rising from the bottom of column `x`
    /// (ROWS if the column is a pit).
    pub fn top(&self, x: i32) -> i32 {
        let mut y = ROWS - 1;
        if !self.get(x, y).solid() {
            return ROWS;
        }
        while y > 0 && self.get(x, y - 1).solid() {
            y -= 1;
        }
        y
    }

    /// Stone staircase of `n` steps rising to the right (or falling, if `down`),
    /// standing on the ground at column `x`.
    pub fn stairs(&mut self, x: i32, n: i32, down: bool) {
        let base = self.top(x);
        for i in 0..n {
            let h = if down { n - i } else { i + 1 };
            self.fill(x + i, base - h, x + i + 1, base, T::Stone);
        }
    }

    /// A tree stump two tiles wide and `h` tiles tall standing on the ground.
    pub fn stump(&mut self, x: i32, h: i32) {
        let base = self.top(x);
        let top = base - h;
        self.set(x, top, T::StumpTL);
        self.set(x + 1, top, T::StumpTR);
        for y in top + 1..base {
            self.set(x, y, T::StumpL);
            self.set(x + 1, y, T::StumpR);
        }
    }

    pub fn gems(&mut self, x: i32, y: i32, n: i32) {
        for i in 0..n {
            self.set(x + i, y, T::Gem);
        }
    }

    /// A gem arch over a gap: `n` gems, highest in the middle.
    pub fn gem_arc(&mut self, x: i32, y: i32, n: i32) {
        for i in 0..n {
            let d = (i - (n - 1) / 2).abs().min((i - n / 2).abs());
            self.set(x + i, y + d.min(2), T::Gem);
        }
    }

    /// Lava over columns `x0..x1` (a two-tile deep pool).
    pub fn lava(&mut self, x0: i32, x1: i32) {
        self.fill(x0, ROWS - 2, x1, ROWS, T::Lava);
    }

    pub fn spikes(&mut self, x0: i32, x1: i32) {
        for x in x0..x1 {
            let t = self.top(x);
            self.set(x, t - 1, T::Spikes);
        }
    }

    pub fn foe(&mut self, x: i32, y: i32, foe: Foe) {
        self.lv.spawns.push(Spawn { x, y, foe });
    }

    /// An enemy standing on the ground at column `x`.
    pub fn walker(&mut self, x: i32, foe: Foe) {
        let y = self.top(x) - 1;
        self.foe(x, y, foe);
    }

    pub fn start(&mut self, x: i32) {
        self.lv.start = (x, self.top(x) - 1);
    }

    pub fn checkpoint(&mut self, x: i32) {
        self.lv.checkpoint = Some((x, self.top(x) - 1));
    }

    pub fn goal(&mut self, x: i32) {
        self.lv.goal = Some((x, self.top(x)));
    }

    pub fn boss(&mut self, x: i32, kind: BossKind) {
        self.lv.boss = Some((x, kind));
    }
}
