//! Glass lab: every widget in every state, in the Aero glass window, to look at and to work on the effect. `cargo run -p lab`
//! No Windows window attributes (blur accent, corner rounding, window region, capture exclusion, native move):
//! the corners are our own transparent pixels, the drag follows the cursor ourselves, and the glass draws its own
//! backdrop (glass.rs) from what's behind it, composed by capture.rs.
//!   --compare   the Figma file's photo at the screen's top left, 1:1, with the glass where the file has it
//!               (370, 460, 361 x 114), read straight from the photo: compare.ps1 then diffs the screen against
//!               Figma's render
//!   --win7      the Windows 7 reference's lake photo at 125 %, the window where its Notepad is: win7.ps1 then diffs
//!               the caption against ref/win7.png
//!   --web       the web theme's gallery (web/gallery.html), in the browser
//!   --shell32 every icon in the library (glass_lab::shell32 and glass_lab::icons) with its name, in the browser
//!   --fit       search glass.rs's parameters against Figma's render, and time the costly parts (fit.rs)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use glass_lab::behind as capture;  // the glass itself lives in the library now
mod fit;
use glass_lab::frosted as glass;
use slint::{ComponentHandle, PhysicalPosition, PhysicalSize, SharedPixelBuffer};
use std::{cell::RefCell, rc::Rc, time::Duration};
use windows_sys::Win32::{Foundation::POINT, UI::{Input::KeyboardAndMouse::GetAsyncKeyState, WindowsAndMessaging::{GetCursorPos, GetSystemMetrics, SM_SWAPBUTTON}}};
slint::include_modules!();

/// Where the glass gets what's behind it: the photo (--compare) or the screen, and where it was last drawn
#[derive(Default)]
struct Source {
    photo: Option<glass::Frosted>,
    screen: capture::Behind,
    drawn: Option<(PhysicalPosition, PhysicalSize)>,
    going: Option<PhysicalPosition>,  // where the window moves once the frame drawn for it is rendered
}

impl Source {
    /// Draws the glass's backdrop for the window at `at`
    fn paint(&mut self, u: &LabWindow, at: PhysicalPosition) {
        let size = u.window().size();
        let Some(f) = self.photo.as_ref().or(self.screen.frosted()) else { return };
        // the photo test is small and checked pixel for pixel: every pixel; the screen, a quarter of them
        let step = if self.photo.is_some() { 1 } else { 2 };
        let b = glass::pane(f, at.x, at.y, size.width as usize, size.height as usize, &glass::BEST, step);
        let s = u.window().scale_factor();  // Slint places in logical px
        u.set_backdrop_x((b.x - at.x) as f32 / s);
        u.set_backdrop_y((b.y - at.y) as f32 / s);
        u.set_backdrop_width((b.w * step) as f32 / s);
        u.set_backdrop_height((b.h * step) as f32 / s);
        if self.photo.is_none() { u.set_bands(glass_lab::bands(at) / s); }  // the photo tests compare them as in Figma
        u.set_backdrop(slint::Image::from_rgba8(SharedPixelBuffer::clone_from_slice(&b.rgba, b.w as u32, b.h as u32)));
        self.drawn = Some((at, size));
    }
}

fn cursor() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p); }
    (p.x, p.y)
}

/// Our own window move: the window follows the cursor until the left button is let go. Our event loop keeps
/// running meanwhile (Windows' own move loop would stop it). Each step draws the glass for the spot the window
/// goes to, and the window only moves there as that frame is drawn (`moving` in main), so the glass and the
/// window change in the same frame: moving it apart from the frame showed the old glass for a frame at fast moves.
fn drag(ui: &LabWindow, mover: &slint::Timer, src: Rc<RefCell<Source>>) {
    let (start, at) = (cursor(), ui.window().position());
    let w = ui.as_weak();
    mover.start(slint::TimerMode::Repeated, Duration::from_millis(4), move || {
        let Some(u) = w.upgrade() else { return };
        let (x, y) = cursor();
        let to = PhysicalPosition::new(at.x + x - start.0, at.y + y - start.1);
        let mut s = src.borrow_mut();
        // a step waits for the frame that shows the last one: one per screen refresh
        if s.going.is_none() && s.drawn.map(|d| d.0) != Some(to) {
            s.paint(&u, to);
            s.going = Some(to);
            u.window().request_redraw();
        }
        drop(s);
        if unsafe { GetAsyncKeyState(if GetSystemMetrics(SM_SWAPBUTTON) != 0 { 2 } else { 1 }) } as u16 & 0x8000 == 0 { u.invoke_drag_end(); }  // the primary button up
    });
}

/// The web theme's gallery: web/gallery.html with the library's own CSS and script in it and its glass drawn over the
/// lake, opened in the browser. One file, as a page loaded from disk can't read the rules of a linked stylesheet.
fn web_gallery() {
    let page = include_str!("../web/gallery.html")
        .replace("/*AERO_CSS*/", glass_lab::web::CSS)
        .replace("/*GLASS_JS*/", glass_lab::web::GLASS_JS)
        .replace("/*DRAW_GLASS*/", &glass_lab::web::draw_js(&fit::lake(), 0, 0, 2560, 1440));
    let out = std::env::temp_dir().join("glasslab-web-gallery.html");
    std::fs::write(&out, page).expect("can't write the gallery page");
    println!("{}", out.display());
    std::process::Command::new("explorer").arg(&out).spawn().expect("can't open the browser");
}

/// Every picture in glass_lab::shell32 and glass_lab::icons, unpacked to the temp folder, on a page that copies a clicked one's name
fn shell32_gallery() {
    use glass_lab::{icons, shell32};
    let dir = std::env::temp_dir().join("glasslab-shell32");
    let mut names = Vec::new();
    let mut unpack = |name: String, file: Vec<u8>| {
        let to = dir.join(&name);
        std::fs::create_dir_all(to.parent().unwrap()).expect("can't make the icons' folder");
        std::fs::write(to, file).expect("can't write an icon");
        names.push(name);
    };
    for n in shell32::names() { unpack(n.into(), shell32::file(n).unwrap()); }
    for (set, pack) in icons::sets() {
        for n in pack.names() { unpack(format!("{set}/{n}"), pack.file(n).unwrap()); }
    }
    let out = dir.join("index.html");
    std::fs::write(&out, include_str!("../web/shell32.html").replace("/*NAMES*/", &names.join("\n"))).expect("can't write the gallery page");
    println!("{}", out.display());
    std::process::Command::new("explorer").arg(&out).spawn().expect("can't open the browser");
}

fn main() {
    let arg = |f: &str| std::env::args().any(|a| a == f);
    if arg("--fit") { return fit::run(); }
    if arg("--web") { return web_gallery(); }
    if arg("--shell32") { return shell32_gallery(); }
    let (compare, win7) = (arg("--compare"), arg("--win7"));
    if compare { std::env::set_var("SLINT_SCALE_FACTOR", "1"); }  // Figma's pixels are screen pixels
    if win7 { std::env::set_var("SLINT_SCALE_FACTOR", "1.25"); }  // the Windows 7 reference was taken at 125 %
    let bg = Backdrop::new().unwrap();
    let ui = LabWindow::new().unwrap();
    let photo = if compare { Some(fit::photo()) } else if win7 { Some(fit::lake()) } else { None };
    let still = photo.is_some();  // behind is a photo: nothing to watch
    let src = Rc::new(RefCell::new(Source { photo, ..Default::default() }));
    let mover = Rc::new(slint::Timer::default());
    ui.on_drag({ let (w, m, s) = (ui.as_weak(), mover.clone(), src.clone()); move || drag(&w.unwrap(), &m, s.clone()) });
    ui.on_drag_end({ let m = mover.clone(); move || m.stop() });
    ui.on_minimize({ let w = ui.as_weak(); move || w.unwrap().window().set_minimized(true) });
    ui.on_web_gallery(web_gallery);
    ui.on_close_window(|| { let _ = slint::quit_event_loop(); });
    if compare {
        bg.window().set_position(PhysicalPosition::new(0, 0));
        bg.show().unwrap();
        ui.set_compare(true);
        ui.set_glass_only(true);
        ui.window().set_size(PhysicalSize::new(361, 114));
        ui.window().set_position(PhysicalPosition::new(370, 460));
        // after the photo is up, so the glass lands on top of it
        let w = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(300), move || { if let Some(u) = w.upgrade() { u.show().unwrap(); } });
    } else if win7 {
        // the lake photo and the window where the reference (ref/win7.png) has Notepad's
        bg.set_lake(true);
        bg.window().set_position(PhysicalPosition::new(1, 0));
        bg.show().unwrap();
        ui.set_title_text("Untitled - Notepad".into());
        ui.set_maximizable(true);
        // sizes again once shown: with a scale factor other than Windows' own, ones set before come out wrong
        let (w, b) = (ui.as_weak(), bg.as_weak());
        slint::Timer::single_shot(Duration::from_millis(300), move || {
            let (Some(u), Some(b)) = (w.upgrade(), b.upgrade()) else { return };
            b.window().set_size(PhysicalSize::new(1516, 1008));
            b.window().set_position(PhysicalPosition::new(1, 0));
            u.show().unwrap();
            u.window().set_size(PhysicalSize::new(822, 598));
            u.window().set_position(PhysicalPosition::new(109, 391));
        });
    } else {
        ui.show().unwrap();
    }
    // a drag step's move, as the frame with its glass is drawn: Windows shows both at the same screen refresh
    let (w, s) = (ui.as_weak(), src.clone());
    ui.window().set_rendering_notifier(move |state, _| {
        if !matches!(state, slint::RenderingState::BeforeRendering) { return; }
        let Some(to) = s.borrow_mut().going.take() else { return };
        if let Some(u) = w.upgrade() { u.window().set_position(to); }
    }).unwrap();
    // the rest: what's behind changed (screen only), or the window was moved or resized other than by our drag
    let refresh = slint::Timer::default();
    let (w, m) = (ui.as_weak(), mover.clone());
    refresh.start(slint::TimerMode::Repeated, Duration::from_millis(4), move || {
        let Some(u) = w.upgrade() else { return };
        let mut s = src.borrow_mut();
        let rebuilt = !still && glass_lab::hwnd(u.window()).is_some_and(|h| s.screen.refresh(h, m.running()));
        let now = (u.window().position(), u.window().size());
        if m.running() { if rebuilt { s.drawn = None; } return; }  // the drag's next step draws it, for where it goes
        if rebuilt || s.drawn != Some(now) { s.paint(&u, now.0); }
    });
    slint::run_event_loop().unwrap();
}

#[cfg(test)]
mod tests {
    /// Whatever the library gains shows up in the gallery too
    #[test]
    fn gallery_shows_every_widget_and_icon() {
        let (aero, lab) = (include_str!("../../ui/aero.slint"), include_str!("../ui/lab.slint"));
        let gallery = &lab[lab.find("component Section").unwrap()..];  // past the imports
        let mut names: Vec<&str> = aero.lines().filter_map(|l| l.strip_prefix("export component ")?.split(' ').next()).collect();
        for l in aero.lines().filter_map(|l| l.strip_prefix("export {")) {
            names.extend(l.split('}').next().unwrap().split(',').filter_map(|n| n.split_whitespace().last()));
        }
        assert!(names.contains(&"TSlider") && names.contains(&"TRadio") && names.contains(&"CaptionButtons"), "{names:?}");
        for n in names { assert!(gallery.contains(&format!("{n} {{")), "{n} isn't in lab.slint's gallery"); }

        let icons = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ref/aeroxp");
        for f in std::fs::read_dir(icons).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).filter(|f| f.ends_with(".png")) {
            assert!(gallery.contains(&format!("aeroxp/{f}")), "{f} isn't in lab.slint's gallery");
            let name = f.trim_end_matches(".png");
            assert!(include_str!("../web/gallery.html").contains(&format!("'{name}'")), "{name} isn't in gallery.html");
        }
    }
}
