//! Our own glass backdrop, after Figma's Glass effect: what's behind the pane, refracted at its edges, color-split
//! and frosted. The tint and rim stay in Slint (ui/aero.slint's Glass); this is only the picture under them.
//!   refraction: the pane's height is its shape, blurred (`depth`); each pixel looks outward along the slope,
//!               `pull` px at the steepest, which bends what's beyond the edge into it, in arcs at the ends
//!   dispersion: red bends a little less and blue a little more (`split`)
//!   frost:      a gaussian blur (`frost` is its sigma)

#[derive(Clone, Copy, Debug)]
pub struct Params { pub frost: f32, pub frost_y: f32, pub depth: f32, pub pull: f32, pub split: f32 }

/// Extra pixels to capture around the pane, for what refraction and frost reach beyond its edge
pub const MARGIN: usize = 48;

pub struct Rgb { pub w: usize, pub h: usize, pub px: Vec<[f32; 3]> }

impl Rgb {
    pub fn from_rgba(w: usize, h: usize, rgba: &[u8]) -> Rgb {
        Rgb { w, h, px: rgba.chunks_exact(4).map(|c| [c[0] as f32, c[1] as f32, c[2] as f32]).collect() }
    }
}

fn kernel(sigma: f32) -> Vec<f32> {
    if sigma < 0.3 { return vec![1.0]; }
    let r = (sigma * 3.0).ceil() as i32;
    let k: Vec<f32> = (-r..=r).map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp()).collect();
    let s: f32 = k.iter().sum();
    k.into_iter().map(|v| v / s).collect()
}

/// Separable gaussian over a w x h grid of N-channel values, edges clamped
fn blur<const N: usize>(w: usize, h: usize, v: &[[f32; N]], sigma: f32) -> Vec<[f32; N]> { blur_xy(w, h, v, sigma, sigma) }

/// Radii of three box blurs that together approximate a gaussian of this sigma
fn boxes(sigma: f32) -> [usize; 3] {
    let n = 3.0;
    let mut wl = ((12.0 * sigma * sigma / n + 1.0).sqrt()).floor() as i32;
    if wl % 2 == 0 { wl -= 1; }
    let wl = wl.max(1);
    let m = ((12.0 * sigma * sigma - n * (wl * wl) as f32 - 4.0 * n * wl as f32 - 3.0 * n) / (-4.0 * wl as f32 - 4.0)).round() as i32;
    std::array::from_fn(|i| (if (i as i32) < m { wl } else { wl + 2 } as usize - 1) / 2)
}

/// The frost: three running-sum box blurs each way, close to a gaussian at a fraction of its cost (rows or
/// columns of the w x h image, edges clamped)
fn frost(w: usize, h: usize, v: &mut Vec<[f32; 3]>, sx: f32, sy: f32) {
    let mut line: Vec<[f32; 3]> = Vec::new();
    for (horiz, sigma) in [(true, sx), (false, sy)] {
        if sigma < 0.3 { continue; }
        let (len, count) = if horiz { (w, h) } else { (h, w) };
        let at = |i: usize, j: usize| if horiz { j * w + i } else { i * w + j };
        for r in boxes(sigma) {
            let norm = 1.0 / (2 * r + 1) as f32;
            for j in 0..count {
                line.clear();
                line.extend((0..len).map(|i| v[at(i, j)]));
                let px = |i: isize| line[i.clamp(0, len as isize - 1) as usize];
                let mut acc = [0.0f32; 3];
                for i in -(r as isize)..=r as isize { let p = px(i); for c in 0..3 { acc[c] += p[c]; } }
                for i in 0..len {
                    v[at(i, j)] = acc.map(|a| a * norm);
                    let (add, sub) = (px(i as isize + r as isize + 1), px(i as isize - r as isize));
                    for c in 0..3 { acc[c] += add[c] - sub[c]; }
                }
            }
        }
    }
}

/// The frost's three box blurs as one row of weights, for the GPU
pub(crate) fn frost_kernel(sigma: f32) -> Vec<f32> {
    boxes(sigma).into_iter().fold(vec![1.0], |k, r| {
        let mut out = vec![0.0; k.len() + 2 * r];
        for (i, v) in k.iter().enumerate() { for o in &mut out[i..=i + 2 * r] { *o += v / (2 * r + 1) as f32; } }
        out
    })
}

fn blur_xy<const N: usize>(w: usize, h: usize, v: &[[f32; N]], sx: f32, sy: f32) -> Vec<[f32; N]> {
    let pass = |src: &[[f32; N]], horiz: bool| -> Vec<[f32; N]> {
        let k = kernel(if horiz { sx } else { sy });
        let r = (k.len() / 2) as isize;
        let mut out = vec![[0.0; N]; w * h];
        for y in 0..h {
            for x in 0..w {
                let mut acc = [0.0; N];
                for (i, kv) in k.iter().enumerate() {
                    let d = i as isize - r;
                    let (sx, sy) = if horiz { ((x as isize + d).clamp(0, w as isize - 1) as usize, y) }
                                   else { (x, (y as isize + d).clamp(0, h as isize - 1) as usize) };
                    let s = &src[sy * w + sx];
                    for c in 0..N { acc[c] += s[c] * kv; }
                }
                out[y * w + x] = acc;
            }
        }
        out
    };
    pass(&pass(v, true), false)
}

/// Where each pixel of a w x h pane looks, per px of pull: the height map's slope (the pane's shape, 1 inside and
/// 0 around it, blurred by depth), scaled so the steepest is 1. Only changes with the size, so it's kept.
fn slopes(w: usize, h: usize, depth: f32) -> std::rc::Rc<Vec<[f32; 2]>> {
    thread_local! { static KEPT: std::cell::RefCell<Option<((usize, usize, u32), std::rc::Rc<Vec<[f32; 2]>>)>> = Default::default(); }
    let key = (w, h, depth.to_bits());
    if let Some(s) = KEPT.with_borrow(|k| k.as_ref().filter(|k| k.0 == key).map(|k| k.1.clone())) { return s; }
    let m = MARGIN;
    let (hw, hh) = (w + 2 * m, h + 2 * m);
    let mask: Vec<[f32; 1]> = (0..hw * hh).map(|i| {
        let (x, y) = (i % hw, i / hw);
        [((m..m + w).contains(&x) && (m..m + h).contains(&y)) as u8 as f32]
    }).collect();
    let height = blur(hw, hh, &mask, depth);
    let hgt = |x: usize, y: usize| height[y * hw + x][0];
    let steep = (0..hh).flat_map(|y| (1..hw - 1).map(move |x| (x, y)))
        .map(|(x, y)| (hgt(x + 1, y) - hgt(x - 1, y)).abs() * 0.5).fold(1e-6f32, f32::max);
    // slope points inward; look the other way
    let s = std::rc::Rc::new((0..w * h).map(|i| {
        let (gx, gy) = (i % w + m, i / w + m);
        [-(hgt(gx + 1, gy) - hgt(gx - 1, gy)) * 0.5 / steep, -(hgt(gx, gy + 1) - hgt(gx, gy - 1)) * 0.5 / steep]
    }).collect::<Vec<_>>());
    KEPT.with_borrow_mut(|k| *k = Some((key, s.clone())));
    s
}

/// What's behind, already frosted, at half size: the frost is the same everywhere, so it's done once for the
/// whole picture (the screen, or the photo) instead of every frame; a frame then only looks things up in it.
/// The look-ups are in screen pixels, so the glass doesn't shimmer as it moves.
pub struct Frosted { x: i32, y: i32, img: Rgb }

impl Frosted {
    /// A w x h picture whose top left is at (x, y) on screen; `px(x, y)` gives its pixels
    pub fn new(x: i32, y: i32, w: usize, h: usize, p: &Params, px: impl Fn(usize, usize) -> [f32; 3]) -> Frosted {
        let (hw, hh) = (w.div_ceil(2), h.div_ceil(2));
        let mut half: Vec<[f32; 3]> = (0..hw * hh).map(|i| {
            let (x, y) = (i % hw * 2, i / hw * 2);
            let (x1, y1) = ((x + 1).min(w - 1), (y + 1).min(h - 1));
            let q = [px(x, y), px(x1, y), px(x, y1), px(x1, y1)];
            std::array::from_fn(|c| (q[0][c] + q[1][c] + q[2][c] + q[3][c]) * 0.25)
        }).collect();
        frost(hw, hh, &mut half, p.frost / 2.0, p.frost_y / 2.0);
        Frosted { x, y, img: Rgb { w: hw, h: hh, px: half } }
    }

    /// One the GPU frosted: its half-size rows, RGBA
    pub(crate) fn ready<'a>(x: i32, y: i32, w: usize, h: usize, rows: impl Iterator<Item = &'a [u8]>) -> Frosted {
        let mut px = Vec::with_capacity(w * h);
        for r in rows { px.extend(r.chunks_exact(4).map(|c| [c[0] as f32, c[1] as f32, c[2] as f32])); }
        Frosted { x, y, img: Rgb { w, h, px } }
    }

    /// Puts in a newer picture of a part of this one (on the same 2 x 2 px grid), but for the edge its frost lacked
    /// the surroundings for; where that edge is this one's too, it's right and goes in.
    /// True when that changed anything.
    pub fn patch(&mut self, part: &Frosted) -> bool {
        const EDGE: usize = 12;  // the frost's reach, in our half-size pixels
        let (to, from) = (&mut self.img, &part.img);
        let (dx, dy) = (part.x - self.x, part.y - self.y);
        if dx < 0 || dy < 0 || dx as usize / 2 >= to.w || dy as usize / 2 >= to.h { return false; }  // the screens changed meanwhile
        // where the part starts, and which of its columns or rows go in
        let span = |at: i32, len: usize, all: usize| {
            let at = (at / 2) as usize;
            let end = len.min(all - at);
            (at, if at == 0 { 0 } else { EDGE }, if at + end == all { end } else { end.saturating_sub(EDGE) })
        };
        let ((ox, x0, x1), (oy, y0, y1)) = (span(dx, from.w, to.w), span(dy, from.h, to.h));
        if x0 >= x1 { return false; }
        let mut changed = false;
        for y in y0..y1 {
            let (a, b) = ((oy + y) * to.w + ox, y * from.w);
            let (old, new) = (&mut to.px[a + x0..a + x1], &from.px[b + x0..b + x1]);
            if old != new { old.copy_from_slice(new); changed = true; }
        }
        changed
    }
}

/// A pane's backdrop: RGBA, opaque, `w` x `h` pixels of `step` screen pixels each, its top left at (x, y) on
/// screen; with step 2 that can be 1 px left of and above the pane, and it reaches 1 px past it
pub struct Backdrop { pub x: i32, pub y: i32, pub w: usize, pub h: usize, pub rgba: Vec<u8> }

/// The backdrop for a w x h pane at (px, py) on screen. `step` 1 draws every screen pixel; 2 draws a quarter as
/// many, on the screen's even grid, so moving the pane never shifts which screen pixels one of them covers.
pub fn pane(f: &Frosted, px: i32, py: i32, w: usize, h: usize, p: &Params, step: usize) -> Backdrop {
    let slope = slopes(w, h, p.depth);
    let s = step as i32;
    let (gx, gy) = (px.div_euclid(s) * s, py.div_euclid(s) * s);
    let (ow, oh) = (((px + w as i32 - gx) as usize).div_ceil(step), ((py + h as i32 - gy) as usize).div_ceil(step));
    let mut out = vec![255u8; ow * oh * 4];
    let img = &f.img;
    let (mx, my) = ((img.w - 1) as f32, (img.h - 1) as f32);
    // bilinear, clamped to the edge, all three channels at once
    let at = |x: f32, y: f32| -> [f32; 3] {
        let (x, y) = (x.clamp(0.0, mx), y.clamp(0.0, my));
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(img.w - 1), (y0 + 1).min(img.h - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let (a, b, c, d) = (img.px[y0 * img.w + x0], img.px[y0 * img.w + x1], img.px[y1 * img.w + x0], img.px[y1 * img.w + x1]);
        std::array::from_fn(|i| (a[i] + (b[i] - a[i]) * fx) * (1.0 - fy) + (c[i] + (d[i] - c[i]) * fx) * fy)
    };
    let half = step as f32 * 0.5;
    // drawing the frosted picture's own pixels: where the glass doesn't bend, nearly all of it, they're just copied
    let same = p.split == 0.0 && step == 2 && (gx - f.x) % 2 == 0 && (gy - f.y) % 2 == 0;
    for (row, orow) in out.chunks_exact_mut(ow * 4).enumerate() {
        let sy = (gy + row as i32 * s) as f32 + half;  // the centre on screen
        let ly = ((sy - py as f32) as usize).min(h - 1);
        for (col, o) in orow.chunks_exact_mut(4).enumerate() {
            let sx = (gx + col as i32 * s) as f32 + half;
            let lx = ((sx - px as f32) as usize).min(w - 1);
            let [dx, dy] = slope[ly * w + lx];
            if same && dx == 0.0 && dy == 0.0 {
                let (x, y) = ((gx - f.x) / 2 + col as i32, (gy - f.y) / 2 + row as i32);
                if x >= 0 && y >= 0 && (x as usize) < img.w && (y as usize) < img.h {
                    let v = img.px[y as usize * img.w + x as usize];
                    for c in 0..3 { o[c] = (v[c] + 0.5) as u8; }
                    continue;
                }
            }
            // the half-size frosted picture's pixel centres are 2 screen pixels apart
            let look = |k: f32| at((sx + dx * k - f.x as f32) * 0.5 - 0.5, (sy + dy * k - f.y as f32) * 0.5 - 0.5);
            let v = if p.split == 0.0 { look(p.pull) } else {
                [look(p.pull * (1.0 - p.split))[0], look(p.pull)[1], look(p.pull * (1.0 + p.split))[2]]
            };
            for c in 0..3 { o[c] = (v[c] + 0.5) as u8; }  // rounds; `as` saturates to 0..255
        }
    }
    Backdrop { x: gx, y: gy, w: ow, h: oh, rgba: out }
}

/// The closest match to Figma's render found by `lab --fit`
pub const BEST: Params = Params { frost: 5.5, frost_y: 5.5, depth: 11.0, pull: -44.0, split: 0.0 };

#[cfg(test)]
mod tests {
    use super::*;

    /// Copying what isn't bent gives what looking it up does (a color split, however small, is always looked up)
    #[test]
    fn copied_pixels_are_the_looked_up_ones() {
        let px = |x: usize, y: usize| [(x * 7 % 256) as f32, (y * 5 % 256) as f32, ((x + y) % 256) as f32];
        let f = Frosted::new(0, 0, 400, 300, &BEST, px);
        let (copied, looked) = (pane(&f, 41, 30, 240, 160, &BEST, 2), pane(&f, 41, 30, 240, 160, &Params { split: 1e-9, ..BEST }, 2));
        assert_eq!((copied.w, copied.h), (looked.w, looked.h));
        assert!(copied.rgba == looked.rgba);
    }

    /// A part composed later gives the same picture as composing all of it: right place, no seams
    #[test]
    fn patch_is_as_if_all_was_new() {
        let new = |x: usize, y: usize| [(x * 7 % 256) as f32, (y * 5 % 256) as f32, ((x + y) % 256) as f32];
        let (w, h) = (300, 200);
        let whole = Frosted::new(-100, 10, w, h, &BEST, new);
        for (x, y, pw, ph) in [(80, 60, 120, 100), (0, 0, 150, 120), (200, 120, 100, 80)] {
            let mut f = Frosted::new(-100, 10, w, h, &BEST, |_, _| [0.0; 3]);
            let part = Frosted::new(-100 + x as i32, 10 + y as i32, pw, ph, &BEST, |i, j| new(x + i, y + j));
            assert!(f.patch(&part) && !f.patch(&part), "only the first time changes it");
            let (cx, cy) = ((x + pw / 2) / 2, (y + ph / 2) / 2);
            let i = cy * f.img.w + cx;
            for c in 0..3 { assert!((f.img.px[i][c] - whole.img.px[i][c]).abs() < 0.1, "at the part's middle"); }
            for (i, p) in f.img.px.iter().enumerate() {
                assert!(*p == [0.0; 3] || (0..3).all(|c| (p[c] - whole.img.px[i][c]).abs() < 0.1), "{x},{y}: pixel {i} is neither old nor new");
            }
        }
    }
}
