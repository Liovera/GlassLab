//! Windows 7 Aero for Slint apps: the widgets in ui/aero.slint (the glass frame with its caption and buttons, command
//! buttons, checkboxes) and the window helpers they need. Using it from another crate:
//!   Cargo.toml   glass_lab = { git = "https://github.com/Liovera/GlassLab" }
//!   build.rs     let aero = std::env::var("DEP_GLASS_LAB_UI").unwrap();  // ui/aero.slint, from Cargo's checkout
//!                slint_build::CompilerConfiguration::new().with_library_paths([("aero".into(), aero.into())].into())
//!   .slint       import { AeroWindow, TButton } from "@aero";
//! Draw the window with no-frame and a transparent background, call round_corners on its HWND once it's shown, and
//! start_drag when AeroWindow's caption is pressed.
pub mod behind;   // what's behind a window, composed by us
pub mod frosted;  // our own glass backdrop, after Figma's Glass effect (fitted by the lab's --fit)

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

pub fn hwnd(w: &slint::Window) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match w.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
        _ => None,
    }
}

/// Rounded corners and glass for our own Windows 7 frame (the frame is drawn translucent by the UI). Windows blurs
/// what's behind the window. Windows 11 rounds the window itself, antialiased and with its shadow; earlier Windows
/// get a window region with the same corners, sized to the window: call again when its size changes.
pub fn round_corners(h: HWND) {
    use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
    use windows_sys::Win32::UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::GetWindowRect};
    glass(h);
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

/// Windows blurs what's behind the window, under the glass the UI draws
pub fn glass(h: HWND) {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    // shortcut: SetWindowCompositionAttribute is undocumented (Windows 10 and 11); if it's missing the frame is just see-through
    #[repr(C)] struct Accent { state: u32, flags: u32, color: u32, anim: u32 }
    #[repr(C)] struct Data { attr: u32, data: *mut Accent, size: usize }
    unsafe {
        if let Some(f) = GetProcAddress(GetModuleHandleW(wide("user32.dll").as_ptr()), c"SetWindowCompositionAttribute".as_ptr() as _) {
            let f: unsafe extern "system" fn(HWND, *mut Data) -> i32 = std::mem::transmute(f);
            let mut a = Accent { state: 3, flags: 0, color: 0, anim: 0 };  // ACCENT_ENABLE_BLURBEHIND
            f(h, &mut Data { attr: 19, data: &mut a, size: std::mem::size_of::<Accent>() });  // WCA_ACCENT_POLICY
        }
    }
}

/// `round_corners` once a size change has reached the native window (Slint resizes it a moment after its layout)
pub fn round_corners_soon<C: slint::ComponentHandle + 'static>(c: &C) {
    let w = c.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(30), move || {
        if let Some(h) = w.upgrade().and_then(|c| hwnd(c.window())) { round_corners(h); }
    });
}

/// Our own caption was pressed: let Windows move the window (with snapping), like a press on a native caption.
/// Runs after the press is handled. Slint never sees the release once Windows runs the move, so its grab is ended
/// first, or every later click would go to the caption.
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

/// Our own glass, after Figma's (frosted.rs), for a window that stays put (moved only by Windows, not dragged
/// frame by frame like the lab's): keeps its Glass's backdrop drawn from what's behind it, redrawn as that changes
/// or the window moves. `set` gets the picture and where it goes (x, y, width, height in the window's logical px),
/// for Glass's backdrop properties. Use it instead of `round_corners`, whose Windows blur it replaces.
/// The timer drives it: keep it as long as the window.
pub fn own_glass<C: slint::ComponentHandle + 'static>(c: &C, set: impl Fn(&C, slint::Image, [f32; 4]) + 'static) -> slint::Timer {
    let w = c.as_weak();
    let mut behind = behind::Behind::default();
    let mut drawn = None;
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(16), move || {
        let Some(c) = w.upgrade() else { return };
        let Some(h) = hwnd(c.window()) else { return };
        let now = (c.window().position(), c.window().size());
        if !behind.refresh(h, false) && drawn == Some(now) { return; }
        let Some(f) = behind.frosted() else { return };
        // every other screen pixel, as the lab draws the screen: a quarter of the work, no visible difference
        let b = frosted::pane(f, now.0.x, now.0.y, now.1.width as usize, now.1.height as usize, &frosted::BEST, 2);
        let s = c.window().scale_factor();
        let img = slint::Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(&b.rgba, b.w as u32, b.h as u32));
        set(&c, img, [(b.x - now.0.x) as f32 / s, (b.y - now.0.y) as f32 / s, (b.w * 2) as f32 / s, (b.h * 2) as f32 / s]);
        drawn = Some(now);
    });
    timer
}
