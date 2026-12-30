//! Aero for a web page in a window we don't own (VODKA's launcher, a WebView2 page), styled from outside: the app
//! puts CSS in the page and GLASS_JS before its scripts (DevTools' Page.addScriptToEvaluateOnNewDocument), then keeps
//! the glass drawn: a Behind for the page's window, and draw_js(...) evaluated in the page whenever the backdrop
//! changes or the window moves. The app's own branding stays in the app.
use crate::frosted::{self, Frosted};

/// web/aero.css: the page's look; its generated sections come from web/gen
pub const CSS: &str = include_str!("../web/aero.css");
/// web/glass.js: the glass canvas, --phx, aeroFrame(basic, color), the intro, the light ribbons (its header lists it all)
pub const GLASS_JS: &str = include_str!("../web/glass.js");
/// web/7.css: Khang Nguyen Duy's 7.css, Windows 7's light controls and windows for plain HTML. It styles only what is inside
/// an element with the class `win7`, so it can go in any page; the page's own general rules, as CSS has, still reach in
/// there. Its licence (MIT) is at its top: keep it there
pub const SEVEN_CSS: &str = include_str!("../web/7.css");

/// Every third screen pixel: the glass is frosted, so it looks the same for a ninth of the data
const STEP: usize = 3;

/// The script that draws the glass of a w x h client area whose top left is at (x, y) on screen. It evaluates to
/// true once drawn, false while the page has no canvas yet (as it reloads): draw again then.
pub fn draw_js(f: &Frosted, x: i32, y: i32, w: usize, h: usize) -> String {
    let b = frosted::pane(f, x, y, w, h, &frosted::BEST, STEP);
    format!("aeroGlass({},{},{},{},{STEP},'{}')", b.w, b.h, b.x - x, b.y - y, base64(&b.rgba))
}

fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { s.push(if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }); }
    }
    s
}

#[cfg(test)]
mod tests {
    #[test]
    fn base64_matches_rfc4648() {
        for (i, o) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")] {
            assert_eq!(super::base64(i.as_bytes()), o);
        }
    }

    /// 7.css's scoped build with its licence: the plain one would restyle the whole page it is put in
    #[test]
    fn seven_css_is_scoped_and_licensed() {
        let (licence, css) = super::SEVEN_CSS.split_once("*/").unwrap();
        assert!(licence.contains("MIT License") && licence.contains("Khang Nguyen Duy"));
        assert!(css.contains(".win7 button") && !css.contains(":root") && !css.contains("}button"));
    }

    #[test]
    fn page_code_is_glasslabs() {
        assert!(super::GLASS_JS.contains("window.aeroGlass") && super::GLASS_JS.contains("window.aeroFrame"));
        assert!(super::CSS.contains("#aero-glass") && super::CSS.contains(".aero-basic") && !super::CSS.contains("fvi"));
    }
}
