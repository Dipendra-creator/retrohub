//! Render every sprite to a PNG contact sheet: `cargo run -p brambleland --example sheet -- out.png`
use brambleland::art::art;

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "sheet.png".into());
    let a = art();
    let names = a.names();
    let scale = 4u32;
    let cell = 34u32 * scale;
    let cols = 8u32;
    let rows = (names.len() as u32).div_ceil(cols);
    let mut img = image::RgbImage::from_pixel(cols * cell, rows * cell, image::Rgb([90, 140, 200]));
    for (i, n) in names.iter().enumerate() {
        let s = a.get(n);
        let pal = a.default_pal(s);
        let (ox, oy) = ((i as u32 % cols) * cell + 4, (i as u32 / cols) * cell + 4);
        // checker behind the sprite so transparency shows
        for y in 0..s.h as u32 * scale {
            for x in 0..s.w as u32 * scale {
                let p = s.px[((y / scale) * s.w as u32 + x / scale) as usize];
                let c = if p == 0 {
                    if ((x / scale) + (y / scale)).is_multiple_of(2) {
                        0x6a9ad0
                    } else {
                        0x5a8ac0
                    }
                } else {
                    pal[p as usize - 1]
                };
                img.put_pixel(ox + x, oy + y, image::Rgb([(c >> 16) as u8, (c >> 8) as u8, c as u8]));
            }
        }
        eprintln!("{i:3} {n}");
    }
    img.save(&out).unwrap();
}
