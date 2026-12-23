//! What's behind a window, composed by us: no window attributes, so no screen capture (it would show the glass
//! itself). The scene is the whole screen as it is under our window: the desktop wallpaper, then every window
//! under ours, bottom up, each drawn by itself (PrintWindow) and cut to its visible bounds. Composing it is
//! costly, so it's kept: rebuilt only when a window under ours appears, goes or moves, and every REFRESH for
//! what changes inside them, and kept frosted (frosted::Frosted): a frame only looks up our spot in it.
//! Composing takes about 100 ms, so after the first scene it runs on a thread of its own: the window keeps drawing
//! with the last scene until the new one is in, instead of stopping for it.
//! shortcut: desktop icons, other windows' shadows and anything drawn outside a window's own content are missing;
//! a window that can't draw itself off screen shows black, one that isn't answering doesn't show; changes inside windows (video, typing) show up to
//! REFRESH late.
use crate::frosted::{Frosted, BEST};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};
use windows_sys::Win32::{Foundation::{GetLastError, ERROR_ACCESS_DENIED, HWND, RECT}, Graphics::{Dwm::*, Gdi::*}, Storage::Xps::PrintWindow,
    UI::WindowsAndMessaging::*};

const REFRESH: Duration = Duration::from_secs(2);

fn rect(h: HWND) -> Option<RECT> {
    unsafe {
        // the visible bounds, without the invisible resize border Windows 10 and 11 add around windows
        let mut r: RECT = std::mem::zeroed();
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS as u32, &mut r as *mut RECT as _, 16) == 0 { return Some(r); }
        (GetWindowRect(h, &mut r) != 0).then_some(r)
    }
}

fn shown(h: HWND) -> bool {
    unsafe {
        let mut cloaked = 0u32;  // hidden by the shell, like windows on other virtual desktops
        DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, &mut cloaked as *mut u32 as _, 4);
        IsWindowVisible(h) != 0 && IsIconic(h) == 0 && cloaked == 0
    }
}

/// A window whose app isn't answering (some refuse the question, being elevated: those aren't hung)
fn hung(h: HWND) -> bool {
    let mut r = 0usize;
    unsafe { SendMessageTimeoutW(h, WM_NULL, 0, 0, SMTO_ABORTIFHUNG, 50, &mut r) == 0 && GetLastError() != ERROR_ACCESS_DENIED }
}

/// The shown windows under ours with their bounds, top down: when this changes, the scene has to be rebuilt
fn under(h: HWND) -> Vec<(usize, [i32; 4])> {
    let mut v = vec![];
    unsafe {
        let mut next = GetWindow(h, GW_HWNDNEXT);
        while !next.is_null() {
            if shown(next) { if let Some(r) = rect(next) { v.push((next as usize, [r.left, r.top, r.right, r.bottom])); } }
            next = GetWindow(next, GW_HWNDNEXT);
        }
    }
    v
}

struct Scene { frosted: Frosted, under: Vec<(usize, [i32; 4])>, built: Instant }

fn compose(under: Vec<(usize, [i32; 4])>) -> Option<Scene> {
    unsafe {
        let (x, y) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
        let (w, h) = (GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN));
        let screen = GetDC(std::ptr::null_mut());
        let dc = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(dc, bmp);
        // the wallpaper, placed as on screen
        SetWindowOrgEx(dc, x, y, std::ptr::null_mut());
        PaintDesktop(dc);
        SetWindowOrgEx(dc, 0, 0, std::ptr::null_mut());
        for &(win, [l, t, r, b]) in under.iter().rev() {
            let win = win as HWND;
            if hung(win) { continue; }  // PrintWindow would wait for it
            let mut full: RECT = std::mem::zeroed();
            if GetWindowRect(win, &mut full) == 0 { continue; }
            let (fw, fh) = (full.right - full.left, full.bottom - full.top);
            let wdc = CreateCompatibleDC(screen);
            let wbmp = CreateCompatibleBitmap(screen, fw, fh);
            let wold = SelectObject(wdc, wbmp);
            if PrintWindow(win, wdc, 2) != 0 {  // PW_RENDERFULLCONTENT: also windows drawn by the GPU
                BitBlt(dc, l - x, t - y, r - l, b - t, wdc, l - full.left, t - full.top, SRCCOPY);  // its visible part
            }
            SelectObject(wdc, wold);
            DeleteObject(wbmp);
            DeleteDC(wdc);
        }
        SelectObject(dc, old);
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;  // top-down
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        let ok = GetDIBits(dc, bmp, 0, h as u32, bgra.as_mut_ptr() as _, &mut info, DIB_RGB_COLORS);
        DeleteObject(bmp);
        DeleteDC(dc);
        ReleaseDC(std::ptr::null_mut(), screen);
        if ok == 0 { return None; }
        let frosted = Frosted::new(x, y, w as usize, h as usize, &BEST, |px, py| {
            let i = (py * w as usize + px) * 4;
            [bgra[i + 2] as f32, bgra[i + 1] as f32, bgra[i] as f32]
        });
        Some(Scene { frosted, under, built: Instant::now() })
    }
}

/// The composing thread: takes the windows to compose, sends back their scene; it ends with its Behind
struct Worker { ask: Sender<Vec<(usize, [i32; 4])>>, got: Receiver<Option<Scene>>, busy: bool }

impl Worker {
    fn new() -> Worker {
        let (ask, asked) = channel::<Vec<(usize, [i32; 4])>>();
        let (give, got) = channel();
        std::thread::spawn(move || { for under in asked { if give.send(compose(under)).is_err() { break; } } });
        Worker { ask, got, busy: false }
    }
}

#[derive(Default)]
pub struct Behind { scene: Option<Scene>, worker: Option<Worker> }

impl Behind {
    /// Rebuilds the scene when a window under ours appeared, went or moved, or, unless `moving`, every REFRESH.
    /// True when a new scene is in. The first is composed here, so the window's first frame has its glass; later
    /// ones on the composing thread, coming in at a later call (about 100 ms on).
    /// A change far from our window (the taskbar sliding, a window moved elsewhere) waits for REFRESH; one near it
    /// rebuilds at once, but at most every SOON, as an animation under the glass would rebuild every frame.
    pub fn refresh(&mut self, h: HWND, moving: bool) -> bool {
        const SOON: Duration = Duration::from_millis(250);
        const REACH: i32 = 64;  // how far from its edge the glass's blur and bend take pixels from
        // a scene the thread finished
        let mut new = false;
        if let Some(w) = self.worker.as_mut().filter(|w| w.busy) {
            if let Ok(s) = w.got.try_recv() {
                w.busy = false;
                if let Some(s) = s { self.scene = Some(s); new = true; }
            }
        }
        if self.worker.as_ref().is_some_and(|w| w.busy) { return false; }
        let now = under(h);
        let stale = match (&self.scene, rect(h)) {
            (None, _) => true,
            (Some(s), ours) => {
                let age = s.built.elapsed();
                // the bounds of each window that appeared, went or moved: old or new
                let mut changed = s.under.iter().filter(|e| !now.contains(e)).chain(now.iter().filter(|e| !s.under.contains(e)));
                let near = |&&(_, [l, t, r, b]): &&(usize, [i32; 4])| ours.is_none_or(|o|
                    l < o.right + REACH && r > o.left - REACH && t < o.bottom + REACH && b > o.top - REACH);
                // same windows in another order: can't tell where it shows, so as if near
                let reordered = s.under != now && !changed.clone().any(|_| true);
                ((reordered || changed.any(|e| near(&e))) && age > SOON) || (s.under != now || !moving) && age > REFRESH
            }
        };
        if !stale { return new; }
        if self.scene.is_none() { self.scene = compose(now); return self.scene.is_some(); }
        // what it's composing counts as built now, so the checks above wait for it
        if let Some(s) = self.scene.as_mut() { s.under = now.clone(); s.built = Instant::now(); }
        let w = self.worker.get_or_insert_with(Worker::new);
        w.busy = w.ask.send(now).is_ok();
        new
    }

    /// What's behind, frosted
    pub fn frosted(&self) -> Option<&Frosted> { self.scene.as_ref().map(|s| &s.frosted) }
}
