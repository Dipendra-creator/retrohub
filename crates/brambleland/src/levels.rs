//! The twelve stages: four worlds of three, each ending in a keep with a
//! guardian. Coordinates are tiles; row 0 is the top of the screen and the
//! ground usually starts at row 12.

use crate::level::{BossKind, Foe::*, Level, Theme, B, ROWS, T};

pub struct LevelDef {
    pub name: &'static str,
    pub theme: Theme,
    pub time: i32,
    pub guardian: Option<&'static str>,
    pub build: fn() -> Level,
}

pub static LEVELS: [LevelDef; 12] = [
    LevelDef { name: "GREENVALE MEADOW", theme: Theme::Meadow, time: 300, guardian: None, build: l1_1 },
    LevelDef { name: "MOSSY BURROW", theme: Theme::Burrow, time: 300, guardian: None, build: l1_2 },
    LevelDef { name: "BRAMBLE KEEP", theme: Theme::Keep, time: 300, guardian: Some("MUDMAW"), build: l1_3 },
    LevelDef { name: "AMBER HILLS", theme: Theme::Dusk, time: 300, guardian: None, build: l2_1 },
    LevelDef { name: "CRYSTAL HOLLOW", theme: Theme::Crystal, time: 300, guardian: None, build: l2_2 },
    LevelDef { name: "THORNWALL FORT", theme: Theme::Fort, time: 300, guardian: Some("SHELLORD"), build: l2_3 },
    LevelDef { name: "CLOUDBERRY HEIGHTS", theme: Theme::Sky, time: 300, guardian: None, build: l3_1 },
    LevelDef { name: "TREETOP TRAIL", theme: Theme::Canopy, time: 300, guardian: None, build: l3_2 },
    LevelDef { name: "GALE TOWER", theme: Theme::Tower, time: 300, guardian: Some("STORMWING"), build: l3_3 },
    LevelDef { name: "EMBER WASTES", theme: Theme::Ash, time: 300, guardian: None, build: l4_1 },
    LevelDef { name: "MOLTEN DEPTHS", theme: Theme::Depths, time: 300, guardian: None, build: l4_2 },
    LevelDef { name: "GNARL'S CITADEL", theme: Theme::Citadel, time: 350, guardian: Some("BARON GNARL"), build: l4_3 },
];

/// Remove the ground (but not a ceiling) from columns `x0..x1`.
fn pit(b: &mut B, x0: i32, x1: i32) {
    b.fill(x0, 2, x1, ROWS, T::Empty);
}

fn lava_pit(b: &mut B, x0: i32, x1: i32) {
    pit(b, x0, x1);
    b.lava(x0, x1);
}

/// A stone pillar on the ground from `top` down.
fn pillar(b: &mut B, x0: i32, x1: i32, top: i32) {
    for x in x0..x1 {
        let base = b.top(x);
        b.fill(x, top, x + 1, base, T::Stone);
    }
}

/// The last stage of a world: a guardian waits in a 25-tile arena at `x`.
fn arena(b: &mut B, x: i32, kind: BossKind, floor: i32) {
    b.fill(x, 0, x + 25, ROWS, T::Empty);
    b.ground(x, x + 25, floor);
    b.boss(x, kind);
}

// ---------------------------------------------------------------- world 1

fn l1_1() -> Level {
    let mut b = B::new(204);
    b.ground(0, 204, 2);
    pit(&mut b, 62, 64);
    pit(&mut b, 92, 95);
    pit(&mut b, 141, 144);
    b.start(3);
    b.row(13, 8, "?");
    b.row(18, 8, "B?BPB");
    b.row(20, 4, "?");
    b.walker(25, Mudlet);
    b.stump(28, 2);
    b.stump(36, 3);
    b.walker(40, Mudlet);
    b.walker(42, Mudlet);
    b.stump(47, 3);
    b.gems(51, 9, 4);
    b.row(55, 8, "B?B");
    b.walker(58, Mudlet);
    b.gem_arc(61, 8, 4);
    b.row(68, 8, "B?B");
    b.walker(72, Snail);
    b.row(76, 8, "BBBB");
    b.row(78, 4, "B?BB");
    b.walker(80, Mudlet);
    b.walker(82, Mudlet);
    b.checkpoint(87);
    b.gem_arc(91, 8, 5);
    b.row(99, 8, "?B?");
    b.row(104, 8, "l");
    b.stairs(108, 4, false);
    b.stairs(114, 4, true);
    b.gems(108, 5, 4);
    b.walker(121, Mudlet);
    b.walker(123, Mudlet);
    b.walker(125, Mudlet);
    b.row(127, 8, "BMB?");
    b.walker(133, Snail);
    b.stump(136, 2);
    b.gem_arc(140, 8, 5);
    b.stump(147, 3);
    b.row(151, 8, "BcB");
    b.walker(156, Mudlet);
    b.walker(158, Mudlet);
    b.stairs(163, 6, false);
    pillar(&mut b, 169, 170, 6);
    b.goal(178);
    b.finish()
}

fn l1_2() -> Level {
    let mut b = B::new(196);
    b.ceiling(0, 196, 2);
    b.ground(0, 196, 2);
    pit(&mut b, 58, 61);
    pit(&mut b, 92, 100);
    pit(&mut b, 150, 154);
    b.start(3);
    b.row(10, 8, "?P?");
    b.walker(16, Mudlet);
    b.walker(18, Mudlet);
    b.row(22, 8, "BBBBB");
    b.row(23, 5, "?B?");
    b.foe(29, 2, Dropstone);
    b.foe(33, 7, Flitter);
    // A low tunnel.
    b.fill(38, 2, 54, 8, T::Ground);
    b.gems(40, 10, 12);
    b.walker(47, Mudlet);
    b.gem_arc(57, 8, 4);
    b.row(64, 8, "B?B");
    b.walker(66, Snail);
    b.walker(72, Mudlet);
    b.walker(74, Mudlet);
    b.walker(76, Mudlet);
    b.foe(80, 2, Dropstone);
    b.checkpoint(86);
    b.row(93, 9, "===");
    b.row(97, 9, "===");
    b.gems(93, 7, 3);
    b.foe(104, 7, Flitter);
    b.foe(110, 6, Flitter);
    b.row(113, 8, "l");
    b.row(116, 8, "BcB");
    pillar(&mut b, 120, 122, 9);
    b.walker(124, Mudlet);
    pillar(&mut b, 127, 129, 9);
    b.walker(133, Thornhog);
    b.foe(138, 2, Dropstone);
    b.foe(143, 2, Dropstone);
    b.row(151, 9, "==");
    b.stairs(160, 4, false);
    b.walker(167, Snail);
    b.row(168, 8, "?B?B?");
    b.goal(178);
    b.finish()
}

fn l1_3() -> Level {
    let mut b = B::new(145);
    b.ceiling(0, 120, 2);
    b.ground(0, 145, 3);
    lava_pit(&mut b, 14, 17);
    lava_pit(&mut b, 30, 34);
    lava_pit(&mut b, 60, 66);
    lava_pit(&mut b, 104, 108);
    b.start(2);
    b.foe(15, 12, Cinder(4));
    b.row(20, 7, "?P?");
    b.row(25, 7, "S");
    b.foe(25, 7, Mace(4, 3));
    b.walker(28, Mudlet);
    b.foe(31, 12, Cinder(5));
    b.foe(33, 12, Cinder(3));
    pillar(&mut b, 38, 40, 8);
    b.walker(44, Mudlet);
    b.walker(46, Mudlet);
    b.row(48, 7, "BB?BBB");
    b.row(53, 4, "S");
    b.foe(53, 4, Mace(3, -4));
    b.row(61, 8, "==");
    b.row(64, 8, "==");
    b.foe(63, 12, Cinder(5));
    b.checkpoint(70);
    // A low corridor.
    b.fill(74, 2, 92, 7, T::Ground);
    b.gems(76, 9, 6);
    b.walker(80, Mudlet);
    b.walker(85, Mudlet);
    b.row(96, 7, "?B?");
    b.row(100, 7, "S");
    b.foe(100, 7, Mace(5, 3));
    b.foe(106, 12, Cinder(4));
    b.walker(112, Mudlet);
    b.row(115, 7, "P");
    arena(&mut b, 120, BossKind::Mudmaw, 3);
    b.finish()
}

// ---------------------------------------------------------------- world 2

fn l2_1() -> Level {
    let mut b = B::new(214);
    b.ground(0, 214, 2);
    pit(&mut b, 40, 44);
    b.ground(70, 92, 4);
    pit(&mut b, 100, 106);
    pit(&mut b, 129, 132);
    pit(&mut b, 150, 156);
    b.start(3);
    b.row(12, 8, "?P?");
    b.walker(18, Hopper);
    b.stump(22, 2);
    b.stump(30, 3);
    b.walker(34, Thornhog);
    b.gem_arc(39, 7, 6);
    b.walker(48, Mudlet);
    b.walker(50, Mudlet);
    b.row(52, 8, "BBMBB");
    b.walker(58, Snail);
    b.row(62, 8, "?");
    b.walker(75, Hopper);
    b.walker(80, Thornhog);
    b.row(84, 6, "B?B");
    b.foe(101, 9, PlatH(3));
    b.gems(102, 7, 3);
    b.checkpoint(110);
    b.walker(114, Mudlet);
    b.walker(116, Mudlet);
    b.walker(118, Mudlet);
    b.walker(121, Mudlet);
    b.row(117, 8, "BBpBB");
    b.stairs(126, 3, false);
    b.stairs(132, 3, true);
    b.walker(138, Hopper);
    b.walker(143, Thornhog);
    b.row(151, 9, "==");
    b.row(154, 7, "==");
    b.row(162, 8, "l");
    b.walker(165, Snail);
    b.walker(170, Mudlet);
    b.walker(172, Mudlet);
    b.stump(176, 3);
    b.stairs(182, 6, false);
    pillar(&mut b, 188, 189, 6);
    b.goal(196);
    b.finish()
}

fn l2_2() -> Level {
    let mut b = B::new(200);
    b.ceiling(0, 200, 2);
    b.ground(0, 200, 2);
    // A shallow spike trench.
    b.fill(28, 12, 34, 13, T::Empty);
    b.spikes(28, 34);
    pit(&mut b, 40, 46);
    b.ground(46, 72, 7);
    pit(&mut b, 110, 120);
    b.start(3);
    b.row(10, 8, "?P?");
    b.foe(14, 2, Dropstone);
    b.walker(19, Snail);
    b.gem_arc(28, 8, 6);
    // An elevator up to the crystal shelf.
    b.foe(40, 11, PlatV(-5));
    b.walker(52, Mudlet);
    b.walker(57, Thornhog);
    b.row(60, 3, "?B?");
    b.foe(65, 4, Flitter);
    b.checkpoint(76);
    b.walker(84, Snail);
    b.walker(88, Mudlet);
    b.walker(90, Mudlet);
    b.row(86, 8, "BBcBB");
    b.foe(95, 2, Dropstone);
    b.foe(99, 2, Dropstone);
    b.row(102, 8, "hh");
    b.foe(111, 9, PlatH(5));
    b.gems(112, 6, 5);
    b.fill(124, 2, 140, 8, T::Ground);
    b.gems(126, 10, 12);
    b.walker(131, Mudlet);
    b.walker(146, Hopper);
    b.walker(151, Hopper);
    b.spikes(156, 159);
    b.stairs(166, 4, false);
    b.row(172, 8, "?L?");
    b.goal(182);
    b.finish()
}

fn l2_3() -> Level {
    let mut b = B::new(155);
    b.ceiling(0, 130, 2);
    b.ground(0, 155, 3);
    lava_pit(&mut b, 12, 16);
    lava_pit(&mut b, 40, 48);
    lava_pit(&mut b, 90, 96);
    b.start(2);
    b.foe(14, 12, Cinder(4));
    b.row(20, 7, "?P?");
    b.row(26, 7, "S");
    b.foe(26, 7, Mace(5, 4));
    b.spikes(30, 33);
    pillar(&mut b, 36, 38, 8);
    b.foe(41, 8, PlatFall);
    b.foe(44, 8, PlatFall);
    b.foe(43, 12, Cinder(3));
    b.walker(52, Snail);
    b.walker(56, Mudlet);
    b.row(60, 6, "S");
    b.foe(60, 6, Mace(4, -5));
    b.checkpoint(66);
    b.fill(70, 2, 86, 7, T::Ground);
    b.foe(78, 9, Mace(2, 4));
    b.gems(72, 9, 4);
    b.row(92, 8, "==");
    b.foe(95, 12, Cinder(5));
    b.spikes(100, 102);
    b.walker(106, Thornhog);
    b.walker(110, Snail);
    b.row(116, 7, "?P?");
    arena(&mut b, 130, BossKind::Shellord, 3);
    b.finish()
}

// ---------------------------------------------------------------- world 3

fn l3_1() -> Level {
    let mut b = B::new(212);
    // Cloud islands at different heights.
    b.ground(0, 20, 3);
    b.ground(24, 34, 4);
    b.ground(38, 46, 2);
    b.ground(50, 64, 3);
    b.ground(72, 84, 5);
    b.ground(88, 100, 3);
    b.ground(106, 118, 3);
    b.ground(124, 134, 4);
    b.ground(140, 150, 2);
    b.ground(162, 212, 3);
    b.start(3);
    b.row(8, 7, "?P?");
    b.row(21, 8, "==");
    b.walker(28, Hopper);
    b.gem_arc(34, 6, 4);
    b.foe(42, 6, Flitter);
    b.row(46, 9, "===");
    b.walker(56, Snail);
    b.row(58, 7, "B?B");
    b.foe(64, 8, PlatH(4));
    b.foe(68, 5, Flitter);
    b.walker(78, Hopper);
    b.row(76, 4, "?C?");
    b.checkpoint(92);
    b.walker(96, Mudlet);
    b.row(101, 8, "==");
    b.walker(112, Thornhog);
    b.row(110, 7, "BMB");
    b.row(119, 8, "===");
    b.foe(128, 5, Flitter);
    b.walker(130, Hopper);
    b.row(136, 8, "==");
    b.walker(146, Mudlet);
    b.foe(150, 9, PlatH(6));
    b.gems(151, 6, 6);
    b.foe(158, 4, Flitter);
    b.walker(168, Hopper);
    b.walker(172, Snail);
    b.row(174, 7, "l");
    b.stairs(178, 5, false);
    pillar(&mut b, 183, 184, 6);
    b.goal(192);
    b.finish()
}

fn l3_2() -> Level {
    let mut b = B::new(206);
    b.ground(0, 16, 2);
    // Treetops: tall stumps with plank bridges between them.
    b.stump(16, 5);
    b.stump(26, 6);
    b.stump(38, 4);
    pit(&mut b, 18, 26);
    pit(&mut b, 28, 38);
    pit(&mut b, 40, 50);
    b.row(18, 7, "========");
    b.row(28, 6, "==========");
    b.row(40, 8, "==========");
    b.start(3);
    b.row(6, 8, "?P?");
    b.foe(22, 6, Mudlet);
    b.foe(33, 5, Snail);
    b.foe(45, 7, Thornhog);
    b.ground(50, 70, 2);
    b.walker(56, Hopper);
    b.row(58, 8, "BBcBB");
    b.stump(64, 3);
    pit(&mut b, 70, 80);
    b.foe(71, 9, PlatFall);
    b.foe(74, 8, PlatFall);
    b.foe(77, 9, PlatFall);
    b.ground(80, 110, 2);
    b.checkpoint(84);
    b.walker(90, Snail);
    b.walker(94, Mudlet);
    b.walker(96, Mudlet);
    b.row(93, 8, "B?B?B");
    b.stump(102, 3);
    pit(&mut b, 110, 124);
    b.stump(110, 6);
    b.row(112, 6, "====");
    b.stump(116, 5);
    b.row(118, 7, "======");
    b.ground(124, 206, 2);
    b.foe(120, 4, Flitter);
    b.walker(128, Thornhog);
    b.walker(134, Hopper);
    b.row(138, 8, "?l?");
    b.stump(144, 3);
    b.foe(150, 6, Flitter);
    b.walker(156, Snail);
    b.walker(160, Mudlet);
    b.walker(162, Mudlet);
    b.stairs(168, 5, false);
    pillar(&mut b, 173, 174, 7);
    b.goal(182);
    b.finish()
}

fn l3_3() -> Level {
    let mut b = B::new(165);
    b.ceiling(0, 140, 2);
    b.ground(0, 165, 3);
    lava_pit(&mut b, 16, 22);
    pit(&mut b, 44, 52);
    lava_pit(&mut b, 88, 96);
    b.start(2);
    b.row(8, 7, "?P?");
    b.foe(17, 10, PlatH(3));
    b.foe(19, 12, Cinder(5));
    b.row(26, 6, "S");
    b.foe(26, 6, Mace(4, 4));
    // Climb the tower wall with an elevator.
    b.fill(34, 2, 44, 3, T::Ground);
    pillar(&mut b, 40, 44, 5);
    b.foe(36, 10, PlatV(-5));
    b.foe(46, 5, PlatV(5));
    b.ground(52, 88, 3);
    b.fill(52, 6, 56, 11, T::Stone);
    b.walker(58, Snail);
    b.foe(62, 6, Flitter);
    b.checkpoint(66);
    b.row(70, 7, "BB?BB");
    b.row(78, 6, "S");
    b.foe(78, 6, Mace(5, -4));
    b.spikes(82, 85);
    b.foe(89, 8, PlatFall);
    b.foe(92, 8, PlatFall);
    b.foe(91, 12, Cinder(5));
    b.walker(100, Thornhog);
    b.foe(106, 5, Flitter);
    b.row(110, 7, "S");
    b.foe(110, 7, Mace(4, 5));
    b.walker(116, Snail);
    b.row(124, 7, "?P?");
    arena(&mut b, 140, BossKind::Stormwing, 3);
    b.finish()
}

// ---------------------------------------------------------------- world 4

fn l4_1() -> Level {
    let mut b = B::new(214);
    b.ground(0, 214, 2);
    lava_pit(&mut b, 20, 24);
    lava_pit(&mut b, 46, 52);
    lava_pit(&mut b, 80, 90);
    lava_pit(&mut b, 120, 126);
    lava_pit(&mut b, 150, 160);
    b.start(3);
    b.row(10, 8, "?P?");
    b.foe(22, 12, Cinder(4));
    b.walker(28, Thornhog);
    b.walker(34, Hopper);
    b.stump(38, 3);
    b.foe(48, 12, Cinder(5));
    b.foe(50, 12, Cinder(3));
    b.row(56, 8, "BMB");
    b.walker(60, Snail);
    b.walker(64, Thornhog);
    b.row(70, 5, "?");
    b.foe(81, 9, PlatFall);
    b.foe(84, 8, PlatFall);
    b.foe(87, 9, PlatFall);
    b.foe(83, 12, Cinder(6));
    b.checkpoint(94);
    b.walker(100, Hopper);
    b.walker(104, Hopper);
    b.row(106, 8, "BpB");
    b.walker(112, Thornhog);
    b.stump(116, 2);
    b.foe(122, 12, Cinder(4));
    b.walker(132, Mudlet);
    b.walker(134, Mudlet);
    b.walker(136, Mudlet);
    b.row(138, 8, "l");
    b.walker(144, Snail);
    b.foe(151, 9, PlatH(6));
    b.foe(155, 12, Cinder(5));
    b.walker(166, Thornhog);
    b.walker(172, Hopper);
    b.stairs(178, 6, false);
    pillar(&mut b, 184, 185, 6);
    b.goal(194);
    b.finish()
}

fn l4_2() -> Level {
    let mut b = B::new(204);
    b.ceiling(0, 204, 2);
    b.ground(0, 204, 2);
    lava_pit(&mut b, 24, 30);
    lava_pit(&mut b, 56, 66);
    lava_pit(&mut b, 100, 112);
    lava_pit(&mut b, 140, 146);
    b.start(3);
    b.row(8, 8, "?P?");
    b.foe(14, 2, Dropstone);
    b.walker(18, Thornhog);
    b.row(25, 9, "==");
    b.row(28, 8, "==");
    b.foe(27, 12, Cinder(5));
    b.foe(34, 2, Dropstone);
    b.foe(37, 2, Dropstone);
    b.walker(40, Snail);
    b.fill(44, 2, 54, 7, T::Ground);
    b.gems(45, 9, 8);
    b.foe(57, 10, PlatV(-4));
    b.foe(61, 6, PlatH(2));
    b.foe(60, 12, Cinder(6));
    b.foe(64, 12, Cinder(4));
    b.checkpoint(70);
    b.walker(76, Hopper);
    b.foe(82, 6, Flitter);
    b.row(84, 8, "BcB");
    b.walker(90, Thornhog);
    b.foe(94, 2, Dropstone);
    b.foe(101, 9, PlatFall);
    b.foe(104, 8, PlatFall);
    b.foe(107, 9, PlatFall);
    b.foe(110, 10, PlatFall);
    b.foe(106, 12, Cinder(5));
    b.walker(118, Snail);
    b.walker(122, Mudlet);
    b.walker(124, Mudlet);
    b.row(128, 8, "?l?");
    b.foe(133, 7, Flitter);
    b.row(141, 9, "====");
    b.foe(147, 12, Cinder(4));
    b.foe(152, 2, Dropstone);
    b.walker(158, Thornhog);
    b.walker(163, Hopper);
    b.stairs(170, 4, false);
    b.goal(184);
    b.finish()
}

fn l4_3() -> Level {
    let mut b = B::new(175);
    b.ceiling(0, 150, 2);
    b.ground(0, 175, 3);
    lava_pit(&mut b, 12, 18);
    lava_pit(&mut b, 34, 42);
    lava_pit(&mut b, 70, 80);
    lava_pit(&mut b, 112, 120);
    b.start(2);
    b.row(6, 7, "?P?");
    b.foe(13, 8, PlatFall);
    b.foe(16, 12, Cinder(5));
    b.row(22, 7, "S");
    b.foe(22, 7, Mace(5, 5));
    b.spikes(26, 29);
    b.walker(31, Thornhog);
    b.foe(35, 9, PlatH(4));
    b.foe(37, 12, Cinder(6));
    b.foe(40, 12, Cinder(4));
    b.row(46, 6, "S");
    b.foe(46, 6, Mace(4, -5));
    b.walker(50, Snail);
    b.fill(54, 2, 66, 7, T::Ground);
    b.foe(60, 9, Mace(2, 5));
    b.checkpoint(67);
    b.foe(71, 8, PlatFall);
    b.foe(74, 7, PlatFall);
    b.foe(77, 8, PlatFall);
    b.foe(73, 12, Cinder(6));
    b.foe(76, 12, Cinder(5));
    b.row(84, 7, "?C?");
    b.walker(88, Thornhog);
    b.walker(92, Thornhog);
    b.row(96, 6, "S");
    b.foe(96, 6, Mace(5, 4));
    b.spikes(100, 103);
    b.walker(106, Hopper);
    b.foe(113, 8, PlatH(4));
    b.foe(116, 12, Cinder(5));
    b.row(126, 7, "S");
    b.foe(126, 7, Mace(4, -5));
    b.walker(132, Snail);
    b.row(138, 7, "?P?");
    arena(&mut b, 150, BossKind::Gnarl, 3);
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_builds_with_a_start_and_an_end() {
        for (i, def) in LEVELS.iter().enumerate() {
            let lv = (def.build)();
            assert_eq!(lv.tiles.len(), (lv.w * ROWS) as usize);
            assert!(lv.goal.is_some() || lv.boss.is_some(), "level {i} has no end");
            if let Some((bx, _)) = lv.boss {
                assert_eq!(bx + 25, lv.w, "level {i}: the arena must end the level");
            }
            let (sx, sy) = lv.start;
            assert!(sy < ROWS - 1 && sx < lv.w, "level {i}: bad start");
            assert!(lv.spawns.iter().all(|s| s.x < lv.w), "level {i}: spawn outside");
        }
    }
}
