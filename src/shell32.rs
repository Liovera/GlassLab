//! Windows' own icons, cursors and pictures, all in the library: named by the system file they come from and their
//! resource id there, as "shell32.dll/16.ico". Icons of the time from elsewhere are in it by folder, as
//! "communication/discord2.ico": windows_vista, gaming, browsers, utilities, communication and media.
//! `cargo run -p lab -- --shell32` shows them all with their names.
//!   ui.set_icon(glass_lab::shell32::image("shell32.dll/16.ico", 32).unwrap());   // an `in property <image> icon`
//! An app that calls this gets the whole pack (38 MB) in its exe; one that doesn't, none of it.
//! web/gen/genshell32.mjs makes the pack.

/// A set of pictures in the library, called by file name
pub struct Pack { pub(crate) bin: &'static [u8], pub(crate) index: &'static [(&'static str, usize, usize)] }

impl Pack {
    /// Every picture's name, sorted
    pub fn names(&self) -> impl Iterator<Item = &'static str> { self.index.iter().map(|e| e.0) }

    /// The file itself (.ico, .cur, .png, .svg or .gif); None: no such name
    pub fn file(&self, name: &str) -> Option<Vec<u8>> {
        let (_, at, len) = self.index[self.index.binary_search_by_key(&name, |e| e.0).ok()?];
        miniz_oxide::inflate::decompress_to_vec(&self.bin[at..at + len]).ok()
    }

    /// The picture for Slint. An icon holds a drawing per size: this takes the one for `px` physical pixels, or the next
    /// larger (the largest, if none is); a PNG or GIF has one size and an SVG any. Unpacks and decodes on each call: keep
    /// what it returns.
    pub fn image(&self, name: &str, px: u32) -> Option<slint::Image> {
        const PNG: &[u8] = b"\x89PNG";
        let b = self.file(name)?;
        // an icon or a cursor holds several drawings; the other formats are one
        if !(b.starts_with(&[0, 0, 1, 0]) || b.starts_with(&[0, 0, 2, 0])) {
            return slint::Image::load_from_data(&b, Some(name.rsplit('.').next()?)).ok();
        }
        let u16_at = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        let u32_at = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
        let best = (0..u16_at(4) as usize).map(|i| 6 + 16 * i).min_by_key(|&e| {
            let w = if b[e] == 0 { 256 } else { b[e] as u32 };
            let at = u32_at(e + 12);
            // the colours from the drawing itself: in a cursor's directory the hotspot is in their place
            let bits = if b[at..].starts_with(PNG) { 32 } else { u16_at(at + 14) };
            (w < px, w.abs_diff(px), std::cmp::Reverse(bits))
        })?;
        let drawing = &b[u32_at(best + 12)..][..u32_at(best + 8)];
        // read on its own, as an icon's may only be one with transparency
        if drawing.starts_with(PNG) { return slint::Image::load_from_data(drawing, Some("png")).ok(); }
        // the same file with that drawing alone, as Slint always takes the largest
        let mut one = vec![0, 0, 1, 0, 1, 0];
        one.extend(&b[best..best + 4]);
        one.extend([0; 4]);
        one.extend(&b[best + 8..best + 12]);
        one.extend(22u32.to_le_bytes());
        one.extend(drawing);
        slint::Image::load_from_data(&one, Some("ico")).ok()
    }
}

static ALL: Pack = Pack { bin: include_bytes!("shell32.bin"), index: include!("shell32_index.rs") };

/// Every picture's name, sorted
pub fn names() -> impl Iterator<Item = &'static str> { ALL.names() }

/// The .ico, .cur or .png file itself; None: no such name
pub fn file(name: &str) -> Option<Vec<u8>> { ALL.file(name) }

/// The picture for Slint, as [`Pack::image`]
pub fn image(name: &str, px: u32) -> Option<slint::Image> { ALL.image(name, px) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_loads() {
        assert_eq!(names().count(), 2143);
        for n in names() {
            for px in [16, 256] {
                let size = image(n, px).unwrap_or_else(|| panic!("{n} at {px} px")).size();
                assert!(size.width > 0 && size.height > 0, "{n}");
            }
        }
        assert!(image("shell32.dll/no.ico", 16).is_none());
    }

    #[test]
    fn takes_the_size_asked_for() {
        for (px, got) in [(16, 16), (17, 20), (32, 32), (256, 256), (999, 256)] {
            assert_eq!(image("shell32.dll/16.ico", px).unwrap().size().width, got, "{px}");
        }
    }
}
