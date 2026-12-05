//! Render every stage as one wide picture, plus the title and stage cards:
//! `cargo run -p brambleland --example preview -- <out-dir>`
use brambleland::gfx::Fb;
use brambleland::levels::LEVELS;
use brambleland::world::{Ctx, World};
use brambleland::Run;
use brambleland::{Buttons, Game, Power, HEIGHT, WIDTH};
use std::path::Path;

fn save(px: &[u32], w: usize, h: usize, path: &Path) {
    let mut img = image::RgbImage::new(w as u32, h as u32);
    for (i, c) in px.iter().enumerate() {
        img.put_pixel((i % w) as u32, (i / w) as u32, image::Rgb([(c >> 16) as u8, (c >> 8) as u8, *c as u8]));
    }
    img.save(path).unwrap();
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "preview".into());
    let out = Path::new(&out);
    std::fs::create_dir_all(out).unwrap();
    for (i, def) in LEVELS.iter().enumerate() {
        let mut w = World::new(i, Power::Big, false);
        w.spawn_all();
        let total = (w.w * 16) as usize;
        let mut wide = vec![0u32; total * HEIGHT];
        let mut buf = vec![0u32; WIDTH * HEIGHT];
        let mut x = 0usize;
        while x < total {
            w.cam = (x as f32).min(w.max_cam());
            let cam = w.cam as usize;
            w.p.x = w.cam - 100.0; // keep the hero out of the shot
            let mut fb = Fb::new(&mut buf);
            w.draw(&mut fb, Power::Big);
            for y in 0..HEIGHT {
                for sx in 0..WIDTH {
                    let gx = cam + sx;
                    if gx < total {
                        wide[y * total + gx] = buf[y * WIDTH + sx];
                    }
                }
            }
            x += WIDTH;
        }
        save(&wide, total, HEIGHT, &out.join(format!("level-{:02}.png", i + 1)));
        eprintln!("{} {} ({} tiles)", brambleland::stage_name(i), def.name, w.w);
    }
    // Each guardian fight: a few moments after it starts.
    for idx in [2usize, 5, 8, 11] {
        let mut w = World::new(idx, Power::Big, false);
        let (bx, _) = w.boss.unwrap();
        w.p.x = (bx + 6) as f32 * 16.0;
        w.p.y = 11.0 * 16.0 - 26.0;
        w.cam = (bx * 16) as f32 - 60.0;
        let mut run = Run { lives: 5, gems: 0, score: 0, power: Power::Big };
        let mut sfx = Vec::new();
        let mut buf = vec![0u32; WIDTH * HEIGHT];
        let mut sheet = vec![0u32; WIDTH * 2 * HEIGHT * 2];
        for (k, until) in [70usize, 200, 330, 420].iter().enumerate() {
            while (w.t as usize) < *until {
                let b = if w.t % 50 < 20 { Buttons::RIGHT } else { Buttons::LEFT };
                let mut cx = Ctx { run: &mut run, sfx: &mut sfx };
                w.update(Buttons(b), Buttons(b), &mut cx);
                w.p.inv = 100;
                sfx.clear();
            }
            w.p.inv = 0;
            let mut fb = Fb::new(&mut buf);
            w.draw(&mut fb, Power::Big);
            let (ox, oy) = ((k % 2) * WIDTH, (k / 2) * HEIGHT);
            for y in 0..HEIGHT {
                sheet[(oy + y) * WIDTH * 2 + ox..(oy + y) * WIDTH * 2 + ox + WIDTH]
                    .copy_from_slice(&buf[y * WIDTH..(y + 1) * WIDTH]);
            }
        }
        save(&sheet, WIDTH * 2, HEIGHT * 2, &out.join(format!("boss-{:02}.png", idx + 1)));
    }
    // Title, then the first stage card and a few seconds of play.
    let mut g = Game::new();
    for _ in 0..90 {
        g.step(Buttons(0));
    }
    save(g.frame(), WIDTH, HEIGHT, &out.join("title.png"));
    g.step(Buttons(Buttons::START));
    for _ in 0..30 {
        g.step(Buttons(0));
    }
    save(g.frame(), WIDTH, HEIGHT, &out.join("card.png"));
    for _ in 0..200 {
        g.step(Buttons(0));
    }
    for f in 0..90 {
        let b = Buttons::RIGHT | if f > 40 && f < 60 { Buttons::JUMP } else { 0 };
        g.step(Buttons(b));
    }
    save(g.frame(), WIDTH, HEIGHT, &out.join("play.png"));
}
