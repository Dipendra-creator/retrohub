//! Replay solver routes (`SOLVE_ENEMIES=1 SOLVE_OUT=<dir> ... --example solve`)
//! through the real game and save frames for the README:
//! `cargo run -p brambleland --example demo -- <path-dir> <out-dir> <stage>:<from>:<frames> ...`
//! Frames are saved at every second game frame, 2x size.
use brambleland::{Buttons, Game, Screen, HEIGHT, WIDTH};
use std::path::Path;

fn save(px: &[u32], path: &Path) {
    let mut img = image::RgbImage::new(WIDTH as u32 * 2, HEIGHT as u32 * 2);
    for (i, c) in px.iter().enumerate() {
        let (x, y) = ((i % WIDTH) as u32 * 2, (i / WIDTH) as u32 * 2);
        let p = image::Rgb([(c >> 16) as u8, (c >> 8) as u8, *c as u8]);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            img.put_pixel(x + dx, y + dy, p);
        }
    }
    img.save(path).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (paths, out) = (Path::new(&args[0]), Path::new(&args[1]));
    std::fs::create_dir_all(out).unwrap();
    let mut n = 0;
    for seg in &args[2..] {
        let v: Vec<usize> = seg.split(':').map(|x| x.parse().unwrap()).collect();
        let (stage, from, count) = (v[0], v[1], v[2]);
        let route: Vec<u16> = std::fs::read_to_string(paths.join(format!("path-{stage:02}.txt")))
            .unwrap()
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        let mut g = Game::new();
        // Start at the stage through the title screen's "continue".
        if stage > 1 {
            let s = g.sram();
            s[0..4].copy_from_slice(b"BRM1");
            s[4] = (stage - 1) as u8;
        }
        for _ in 0..30 {
            g.step(Buttons(0));
        }
        if stage > 1 {
            g.step(Buttons(Buttons::DOWN));
            g.step(Buttons(0));
        }
        g.step(Buttons(Buttons::START));
        g.step(Buttons(0));
        while g.screen() != Screen::Play {
            g.step(Buttons(0));
        }
        assert_eq!(g.level(), stage - 1);
        for (f, &b) in route.iter().enumerate().take(from + count) {
            g.step(Buttons(b));
            if f >= from && (f - from) % 2 == 0 {
                save(g.frame(), &out.join(format!("f{n:05}.png")));
                n += 1;
            }
        }
    }
    println!("{n} frames");
}
