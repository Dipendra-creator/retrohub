//! Draw the library cover (3:4 box art) from the game's own art:
//! `cargo run -p brambleland --example cover -- assets/games/originals/Brambleland.png`
use brambleland::art::art;
use brambleland::font;
use brambleland::gfx::{mix, Blit, Fb, W};
use brambleland::world::World;
use brambleland::{Power, HEIGHT, WIDTH};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "cover.png".into());
    let a = art();
    // Bottom half: the first meadow, with Juni, a mudlet and blocks.
    let mut bottom = vec![0u32; WIDTH * HEIGHT];
    let mut w = World::new(0, Power::Small, false);
    w.cam = 150.0;
    w.p.y = 9999.0;
    w.t = 40;
    w.draw(&mut Fb::new(&mut bottom), Power::Small);
    {
        let mut fb = Fb::new(&mut bottom);
        let juni = a.get("juni_b_jump");
        fb.blit_scaled(juni, a.pal("juni"), 82, 36, 3, Blit::default());
        let m = a.get("mudlet_a");
        fb.blit_scaled(m, a.default_pal(m), 258, 160, 2, Blit::flip(true));
        let s = a.get("sparkle");
        for (x, y) in [(66, 52), (140, 40), (134, 104)] {
            fb.blit_scaled(s, a.default_pal(s), x, y, 2, Blit::default());
        }
    }
    // Top half: sky that continues the meadow's, the title and a lantern.
    let sky_join = bottom[2 * WIDTH + WIDTH / 2];
    let mut top = vec![0u32; WIDTH * HEIGHT];
    {
        let mut fb = Fb::new(&mut top);
        for y in 0..HEIGHT as i32 {
            fb.rect(0, y, W, 1, mix(0x2a4a9a, sky_join, (y * 256 / HEIGHT as i32) as u32));
        }
        fb.glow(W / 2, 176, 90, 64, 0xfff0b0, 150);
        let l = a.get("lantern_lit");
        fb.blit_scaled(l, a.default_pal(l), W / 2 - 24, 150, 3, Blit::default());
        font::title(&mut fb, W / 2, 62, "BRAMBLE", 0xffe27a, 0xf28a2e, 5);
        font::title(&mut fb, W / 2, 104, "LAND", 0xffe27a, 0xf28a2e, 5);
    }
    // Stack, crop to 3:4 and scale up 2x with crisp pixels.
    let (cw, ch) = (336usize, 448usize);
    let x0 = (WIDTH - cw) / 2;
    let scale = 2;
    let mut img = image::RgbImage::new((cw * scale) as u32, (ch * scale) as u32);
    for y in 0..ch {
        for x in 0..cw {
            let c = if y < HEIGHT { top[y * WIDTH + x0 + x] } else { bottom[(y - HEIGHT) * WIDTH + x0 + x] };
            let px = image::Rgb([(c >> 16) as u8, (c >> 8) as u8, c as u8]);
            for dy in 0..scale {
                for dx in 0..scale {
                    img.put_pixel((x * scale + dx) as u32, (y * scale + dy) as u32, px);
                }
            }
        }
    }
    img.save(&out).unwrap();
}
