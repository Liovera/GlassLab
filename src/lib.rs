//! Windows 7 Aero for Slint apps: the widgets in ui/aero.slint (the glass frame with its caption and buttons, command
//! buttons, checkboxes) and the window helpers they need. Using it from another crate:
//!   Cargo.toml   glass_lab = { git = "https://github.com/Liovera/GlassLab" }
//!   build.rs     let aero = std::env::var("DEP_GLASS_LAB_UI").unwrap();  // ui/aero.slint, from Cargo's checkout
//!                slint_build::CompilerConfiguration::new().with_library_paths([("aero".into(), aero.into())].into())
//!   .slint       import { AeroWindow, TButton } from "@aero";
//!   Cargo.toml   [profile.dev.package.glass_lab] opt-level = 3   (the glass's pixel loops crawl unoptimized, and a
//!                library's own profile settings don't reach the app that uses it)
//! Draw the window with no-frame and a transparent background, call round_corners on its HWND once it's shown,
//! own_glass to draw its glass, and its dragger when AeroWindow's caption is pressed.
pub mod behind;   // what's behind a window, composed by us
mod live;         // the same from the GPU, as it changes
pub mod frosted;  // our own glass backdrop, after Figma's Glass effect (fitted by the lab's --fit)
pub mod web;      // the same Aero, and its glass, for a web page in a window we don't own (VODKA's launcher)
pub mod shell32;  // Windows' own icons, all in here, by name
pub mod icons;  // more pictures of the time, in sets

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match w.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
        _ => None,
    }
}

/// Rounded corners for our own Windows 7 frame (its glass is own_glass's). Windows 11 rounds the window itself,
/// antialiased and with its shadow; earlier Windows get a window region with the same corners, sized to the window:
/// call again when its size changes.
pub fn round_corners(h: HWND) {
    use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
    use windows_sys::Win32::UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::GetWindowRect};
    unsafe {
        let round = 2i32;  // DWMWCP_ROUND
        if DwmSetWindowAttribute(h, 33, &round as *const i32 as _, 4) == 0 { return; }
        let mut r = std::mem::zeroed();
        if GetWindowRect(h, &mut r) == 0 { return; }
        let d = (16 * GetDpiForWindow(h).max(96) / 96) as i32;  // 8 px radius, like the frame's drawn border
        // The system owns the region once it's set
        SetWindowRgn(h, CreateRoundRectRgn(0, 0, r.right - r.left + 1, r.bottom - r.top + 1, d, d), 1);
    }
}

/// For a frameless window we don't own (a Tauri app's): with WS_SYSMENU left on, Windows still draws its own caption
/// buttons over the window's top right corner while the mouse is there. Takes WS_SYSMENU away (minimize, maximize and
/// snapping keep working; Alt+Space's menu goes) when it's on, as the app may set it again: cheap enough to call often.
pub fn no_native_caption(h: HWND) {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let style = GetWindowLongPtrW(h, GWL_STYLE);
        if style & WS_SYSMENU as isize == 0 { return; }
        SetWindowLongPtrW(h, GWL_STYLE, style & !(WS_SYSMENU as isize));
        SetWindowPos(h, std::ptr::null_mut(), 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    }
}

/// `round_corners` once a size change has reached the native window (Slint resizes it a moment after its layout)
pub fn round_corners_soon<C: slint::ComponentHandle + 'static>(c: &C) {
    let w = c.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(30), move || {
        if let Some(h) = w.upgrade().and_then(|c| hwnd(c.window())) { round_corners(h); }
    });
}

/// Whether Windows' animations are on (Ease of Access's "Turn off all unnecessary animations" is off): for the Aero
/// global's `animations`
pub fn animations() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION};
    let mut on = 1i32;  // stays on if Windows can't say
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &mut on as *mut i32 as _, 0); }
    on != 0
}

/// Our own caption was pressed: let Windows move the window (with snapping), like a press on a native caption.
/// Runs after the press is handled. Slint never sees the release once Windows runs the move, so its grab is ended
/// first, or every later click would go to the caption. Windows' move holds up our event loop: the glass isn't drawn
/// until the window is let go.
#[deprecated = "the glass stands still while the window moves: use OwnGlass::dragger"]
pub fn start_drag<C: slint::ComponentHandle + 'static>(c: &C) {
    let w = c.as_weak();
    slint::Timer::single_shot(std::time::Duration::ZERO, move || {
        let Some(c) = w.upgrade() else { return };
        let Some(h) = hwnd(c.window()) else { return };
        c.window().dispatch_event(slint::platform::WindowEvent::PointerReleased {
            position: slint::LogicalPosition::new(0.0, 0.0), button: slint::platform::PointerEventButton::Left });
        use windows_sys::Win32::{Foundation::POINT, UI::{Input::KeyboardAndMouse::ReleaseCapture, WindowsAndMessaging::*}};
        unsafe {
            let mut p = POINT { x: 0, y: 0 };
            GetCursorPos(&mut p);
            ReleaseCapture();
            PostMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as usize, ((p.y as isize & 0xFFFF) << 16) | (p.x as isize & 0xFFFF));
        }
    });
}

/// What own_glass keeps: what's behind, where the glass was last drawn, and where a drag step moves the window
#[derive(Default)]
struct Pane {
    behind: behind::Behind,
    drawn: Option<(slint::PhysicalPosition, slint::PhysicalSize)>,
    going: Option<slint::PhysicalPosition>,  // where the window moves once the frame drawn for it is rendered
}

/// A window's own glass (own_glass): keep it as long as the window
pub struct OwnGlass {
    _redraw: slint::Timer,
    drag: std::rc::Rc<dyn Fn()>,
}

impl OwnGlass {
    /// For the window's caption press (`on_drag`): the window follows the cursor until the left button is let go,
    /// its glass drawn for every spot as it gets there, as the lab moves. Unlike start_drag (Windows' move), our
    /// event loop keeps running, so the glass is live all the way and Slint sees the button let go.
    pub fn dragger(&self) -> impl Fn() + 'static { let d = self.drag.clone(); move || d() }
}

fn cursor() -> slint::PhysicalPosition {
    let mut p = windows_sys::Win32::Foundation::POINT { x: 0, y: 0 };
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p); }
    slint::PhysicalPosition::new(p.x, p.y)
}

/// Glass's `bands`, in physical px, for a window at `at`
pub fn bands(at: slint::PhysicalPosition) -> f32 { at.x as f32 + at.y as f32 * 0.3057 }

/// Our own glass, after Figma's (frosted.rs): keeps its Glass's backdrop drawn from what's behind the window,
/// redrawn as that changes or the window moves. `set` gets the picture and where it goes (x, y, width, height in
/// the window's logical px) and the place of the glass's bands, for Glass's backdrop properties and `bands` (AeroWindow and AeroFrame have them). While the window
/// is hidden it draws nothing. Moved with OwnGlass::dragger, the glass is drawn frame by frame with the window.
pub fn own_glass<C: slint::ComponentHandle + 'static>(c: &C, set: impl Fn(&C, slint::Image, [f32; 5]) + 'static) -> OwnGlass {
    use std::{cell::RefCell, rc::Rc, time::Duration};
    let pane = Rc::new(RefCell::new(Pane::default()));
    // draws the glass for the window at `at`; false while there's nothing behind yet
    let paint = Rc::new(move |c: &C, p: &mut Pane, at: slint::PhysicalPosition| {
        let size = c.window().size();
        let Some(f) = p.behind.frosted() else { return false };
        // every other screen pixel, as the lab draws the screen: a quarter of the work, no visible difference
        let b = frosted::pane(f, at.x, at.y, size.width as usize, size.height as usize, &frosted::BEST, 2);
        let s = c.window().scale_factor();
        let img = slint::Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(&b.rgba, b.w as u32, b.h as u32));
        set(c, img, [(b.x - at.x) as f32 / s, (b.y - at.y) as f32 / s, (b.w * 2) as f32 / s, (b.h * 2) as f32 / s, bands(at) / s]);
        p.drawn = Some((at, size));
        true
    });
    let mover = Rc::new(slint::Timer::default());

    // a drag step's move, as the frame with its glass is drawn: Windows shows both at the same screen refresh
    let (w, p) = (c.as_weak(), pane.clone());
    let synced = c.window().set_rendering_notifier(move |state, _| {
        if !matches!(state, slint::RenderingState::BeforeRendering) { return; }
        let Some(to) = p.borrow_mut().going.take() else { return };
        if let Some(c) = w.upgrade() { c.window().set_position(to); }
    }).is_ok();  // false: the window has a notifier of its own, so steps move at once

    // the rest: what's behind changed, or the window was moved or resized other than by our drag
    let redraw = slint::Timer::default();
    let (w, p, m, pt) = (c.as_weak(), pane.clone(), mover.clone(), paint.clone());
    redraw.start(slint::TimerMode::Repeated, Duration::from_millis(4), move || {
        let Some(c) = w.upgrade() else { return };
        let mut p = p.borrow_mut();
        if !c.window().is_visible() { p.drawn = None; return; }  // hidden (a flyout between uses): nothing to draw
        let Some(h) = hwnd(c.window()) else { return };
        let rebuilt = p.behind.refresh(h, m.running());
        let now = (c.window().position(), c.window().size());
        if m.running() { if rebuilt { p.drawn = None; } return; }  // the drag's next step draws it, for where it goes
        if rebuilt || p.drawn != Some(now) { pt(&c, &mut p, now.0); }
    });

    let w = c.as_weak();
    let drag = Rc::new(move || {
        let Some(c) = w.upgrade() else { return };
        let (from, at) = (cursor(), c.window().position());
        let (w, p, pt, m) = (w.clone(), pane.clone(), paint.clone(), Rc::downgrade(&mover));
        // VK_LBUTTON, or VK_RBUTTON with the buttons swapped: GetAsyncKeyState reads the physical one
        let primary = if unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetSystemMetrics(windows_sys::Win32::UI::WindowsAndMessaging::SM_SWAPBUTTON) } != 0 { 2 } else { 1 };
        mover.start(slint::TimerMode::Repeated, Duration::from_millis(4), move || {
            let Some(c) = w.upgrade() else { return };
            let now = cursor();
            let to = slint::PhysicalPosition::new(at.x + now.x - from.x, at.y + now.y - from.y);
            let mut p = p.borrow_mut();
            // a step waits for the frame that shows the last one: one per screen refresh
            if p.going.is_none() && p.drawn.map(|d| d.0) != Some(to) {
                if synced && pt(&c, &mut p, to) {
                    p.going = Some(to);
                    c.window().request_redraw();
                } else {
                    c.window().set_position(to);
                }
            }
            drop(p);
            let up = unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(primary) } as u16 & 0x8000 == 0;
            if up { if let Some(m) = m.upgrade() { m.stop(); } }
        });
    });
    OwnGlass { _redraw: redraw, drag }
}
