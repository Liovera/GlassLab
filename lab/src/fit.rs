//! `lab --fit`: searches glass::Params for the closest match to Figma's render (ref/figma.png) of its glass
//! over ref/photo.png, with the tint and rim drawn the way theme.slint's Glass draws them. Prints the best few.
use crate::glass::{self, Frosted, Params, Rgb};

const PANE: (usize, usize, usize, usize) = (370, 460, 361, 114);  // where the file has the glass: x, y, w, h

// the pictures are in the exe, so it runs on its own, away from the repo
fn load(png: &[u8]) -> Rgb {
    let b = slint::Image::load_from_data(png, Some("png")).unwrap().to_rgba8().unwrap();
    Rgb::from_rgba(b.width() as usize, b.height() as usize, b.as_bytes())
}

/// theme.slint's Glass over a backdrop: the 20 % gradient (107°, hard stops) and the 1 px #ffffff48 rim
pub fn tint(bd: &mut [u8], w: usize, h: usize) {
    let stops: [(f32, [f32; 3]); 7] = [(0.0, [0., 178., 255.]), (0.117, [0., 178., 255.]), (0.427, [0., 86., 123.]),
        (0.427, [0., 178., 255.]), (0.827, [0., 86., 123.]), (0.827, [0., 178., 255.]), (1.0, [0., 178., 255.])];
    let a = 107f32.to_radians();
    let (sx, sy) = (a.sin(), -a.cos());
    let len = w as f32 * sx.abs() + h as f32 * sy.abs();
    for y in 0..h {
        for x in 0..w {
            let t = 0.5 + ((x as f32 + 0.5 - w as f32 / 2.0) * sx + (y as f32 + 0.5 - h as f32 / 2.0) * sy) / len;
            let i = stops.iter().rposition(|s| s.0 <= t).unwrap_or(0).min(stops.len() - 2);
            let (p0, c0) = stops[i];
            let (p1, c1) = stops[i + 1];
            let f = if p1 > p0 { ((t - p0) / (p1 - p0)).clamp(0.0, 1.0) } else { 0.0 };
            let rim = x == 0 || y == 0 || x == w - 1 || y == h - 1;
            for c in 0..3 {
                let px = &mut bd[(y * w + x) * 4 + c];
                let mut v = *px as f32 * 0.8 + (c0[c] + (c1[c] - c0[c]) * f) * 0.2;
                if rim { v = v * (1.0 - 72.0 / 255.0) + 255.0 * 72.0 / 255.0; }
                *px = v.round() as u8;
            }
        }
    }
}

fn frost_photo(photo: &Rgb, p: &Params) -> Frosted { Frosted::new(0, 0, photo.w, photo.h, p, |x, y| photo.px[y * photo.w + x]) }

/// The photo, frosted, at the screen's top left as the lab shows it
pub fn photo() -> Frosted { frost_photo(&load(include_bytes!("../ref/photo.png")), &glass::BEST) }

pub fn run() {
    let (photo, figma) = (load(include_bytes!("../ref/photo.png")), load(include_bytes!("../ref/figma.png")));
    let (px, py, w, h) = PANE;
    // the glass over the photo as the lab draws it (backdrop, then tint and rim), against Figma's render
    let score = |f: &Frosted, p: &Params| {
        let mut out = glass::pane(f, px as i32, py as i32, w, h, p, 1).rgba;
        tint(&mut out, w, h);
        let (mut abs, mut signed) = (0f64, [0f64; 3]);
        for y in 0..h { for x in 0..w { for c in 0..3 {
            let d = out[(y * w + x) * 4 + c] as f64 - figma.px[(py + y) * figma.w + px + x][c] as f64;
            abs += d.abs(); signed[c] += d;
        } } }
        let n = (w * h) as f64;
        (abs / n / 3.0, signed.map(|s| s / n))
    };
    let mut all = vec![];
    for frost in [5.0, 5.5, 6.0] {
        for frost_y in [5.0, 5.5, 6.0] {
            let f = frost_photo(&photo, &Params { frost, frost_y, ..glass::BEST });
            for depth in [10.0, 11.0, 12.0] {
                for pull in [-40.0, -44.0, -48.0] {
                    let p = Params { frost, frost_y, depth, pull, split: 0.0 };
                    all.push((score(&f, &p), p));
                }
            }
        }
    }
    all.sort_by(|a, b| a.0 .0.total_cmp(&b.0 .0));
    for ((s, bias), p) in all.iter().take(4) { println!("{s:6.2}  bias R{:+.1} G{:+.1} B{:+.1}  {p:?}", bias[0], bias[1], bias[2]); }
    let f = frost_photo(&photo, &glass::BEST);
    println!("BEST, as the lab draws it: {:.2}", score(&f, &glass::BEST).0);
    // costs: frosting the screen (1920 x 1080), once per rebuild; a frame of the lab's window (634 x 396 at 132 %)
    let t = std::time::Instant::now();
    std::hint::black_box(Frosted::new(0, 0, 1920, 1080, &glass::BEST, |x, y| photo.px[(y % photo.h) * photo.w + x % photo.w]));
    println!("frosting a 1920 x 1080 screen: {:.2?}", t.elapsed());
    for step in [1, 2] {
        let t = std::time::Instant::now();
        for i in 0..50 { std::hint::black_box(glass::pane(&f, 100 + i, 100, 634, 396, &glass::BEST, step)); }
        println!("a frame of the lab window, step {step}: {:.2?}", t.elapsed() / 50);
    }
}

/// The Windows 7 reference's lake photo, frosted, where --win7 shows it: 1 px right of the screen's left edge
pub fn lake() -> Frosted {
    let p = load(include_bytes!("../ref/lake.png"));
    Frosted::new(1, 0, p.w, p.h, &glass::BEST, |x, y| p.px[y * p.w + x])
}
