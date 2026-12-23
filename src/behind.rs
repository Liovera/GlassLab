//! What's behind a window, composed by us: no window attributes, so no screen capture (it would show the glass
//! itself). The scene is the whole screen as it is under our window: the desktop, then every window under ours, bottom
//! up. It's kept, frosted (frosted::Frosted): a frame only looks up our spot in it.
//! The first scene is drawn with PrintWindow, all of it, which takes some 100 ms. After that a thread of its own keeps
//! only the part around our window up to date, from the GPU (live.rs), as fast as it changes on screen. Where that can't
//! be had it goes on with PrintWindow: a few times a second, and all of the scene every REFRESH.
//! shortcut: other windows' shadows are missing; with PrintWindow, a window that can't draw itself off screen shows
//! black and one that isn't answering doesn't show.
use crate::{frosted::{Frosted, BEST}, live::{Live, Under}};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};
use windows_sys::Win32::{Foundation::{GetLastError, ERROR_ACCESS_DENIED, HWND, RECT}, Graphics::{Dwm::*, Gdi::*}, Storage::Xps::PrintWindow,
    UI::WindowsAndMessaging::*};

const REFRESH: Duration = Duration::from_secs(10);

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

/// The shown windows under ours with their bounds, top down
fn under(h: HWND) -> Vec<Under> {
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

/// Those seen in `area`: down to the first that covers all of it
fn seen(under: &[Under], [x, y, right, bottom]: [i32; 4]) -> Vec<Under> {
    let mut v = vec![];
    for &(win, at) in under {
        let [l, t, r, b] = at;
        if l >= right || r <= x || t >= bottom || b <= y { continue; }
        v.push((win, at));
        let see_through = unsafe { GetWindowLongPtrW(win as HWND, GWL_EXSTYLE) } & WS_EX_LAYERED as isize != 0;
        if !see_through && l <= x && t <= y && r >= right && b >= bottom { break; }
    }
    v
}

struct Scene { frosted: Frosted, area: [i32; 4], built: Instant }

/// All the screens: x, y, right, bottom
fn screens() -> [i32; 4] {
    unsafe {
        let (x, y) = (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN));
        [x, y, x + GetSystemMetrics(SM_CXVIRTUALSCREEN), y + GetSystemMetrics(SM_CYVIRTUALSCREEN)]
    }
}

/// The scene in `area` (left, top, right, bottom on screen), with PrintWindow
fn compose(under: &[Under], area: [i32; 4]) -> Option<Scene> {
    let bgra = printed(under, area)?;
    let (w, h) = ((area[2] - area[0]) as usize, (area[3] - area[1]) as usize);
    let frosted = Frosted::new(area[0], area[1], w, h, &BEST, |px, py| {
        let i = (py * w + px) * 4;
        [bgra[i + 2] as f32, bgra[i + 1] as f32, bgra[i] as f32]
    });
    Some(Scene { frosted, area, built: Instant::now() })
}

/// A window whose picture Windows gives nobody, the desktop or the taskbar, with PrintWindow: BGRA and its bounds.
/// None for the invisible helpers apps have, which clicks go through
pub(crate) fn printed_window(win: usize) -> Option<(Vec<u8>, [i32; 4])> {
    if unsafe { GetWindowLongPtrW(win as HWND, GWL_EXSTYLE) } & WS_EX_TRANSPARENT as isize != 0 { return None; }
    let r = rect(win as HWND)?;
    let at = [r.left, r.top, r.right, r.bottom];
    Some((printed(&[(win, at)], at)?, at))
}

/// `area` of the screen as BGRA
fn printed(under: &[Under], area: [i32; 4]) -> Option<Vec<u8>> {
    let [x, y, right, bottom] = area;
    let (w, h) = (right - x, bottom - y);
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let mut drawn = vec![];  // drawing one takes 5 to 50 ms
        for (win, [l, t, r, b]) in seen(under, area) {
            let win = win as HWND;
            if hung(win) { continue; }  // PrintWindow would wait for it
            let mut full: RECT = std::mem::zeroed();
            if GetWindowRect(win, &mut full) == 0 { continue; }
            let wdc = CreateCompatibleDC(screen);
            let wbmp = CreateCompatibleBitmap(screen, full.right - full.left, full.bottom - full.top);
            let wold = SelectObject(wdc, wbmp);
            let ok = PrintWindow(win, wdc, 2) != 0;  // PW_RENDERFULLCONTENT: also windows drawn by the GPU
            drawn.push((wdc, wbmp, wold, ok, [l, t, r, b], full));
        }
        let dc = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(dc, bmp);
        // the wallpaper, placed as on screen
        SetWindowOrgEx(dc, x, y, std::ptr::null_mut());
        PaintDesktop(dc);
        SetWindowOrgEx(dc, 0, 0, std::ptr::null_mut());
        for (wdc, wbmp, wold, ok, [l, t, r, b], full) in drawn.into_iter().rev() {
            if ok { BitBlt(dc, l - x, t - y, r - l, b - t, wdc, l - full.left, t - full.top, SRCCOPY); }  // its visible part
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
        (ok != 0).then_some(bgra)
    }
}

/// What the thread is asked: the scene in `area`, under this window; `all`: it's all of the scene
struct Ask { win: usize, area: [i32; 4], all: bool }
enum Got { All(Scene), Part(Frosted), Same }

/// The composing thread; it ends with its Behind. `live`: it has the GPU's pictures
struct Worker { ask: Sender<Ask>, got: Receiver<(Got, bool)>, busy: bool, live: bool }

impl Worker {
    fn new() -> Worker {
        let (ask, asked) = channel::<Ask>();
        let (give, got) = channel();
        std::thread::spawn(move || {
            let mut live = Live::new().ok();
            for Ask { win, area, all } in asked {
                let under = under(win as HWND);
                let part = if all { None } else { live.as_mut().map(|l| l.frosted(seen(&under, area), area)) };
                let got = match part {
                    Some(Ok(f)) => f.map_or(Got::Same, Got::Part),
                    lost => {
                        if lost.is_some() { live = Live::new().ok(); }  // the graphics driver restarted, say
                        match compose(&under, area) { Some(s) if all => Got::All(s), Some(s) => Got::Part(s.frosted), None => Got::Same }
                    }
                };
                if give.send((got, live.is_some())).is_err() { break; }
            }
        });
        Worker { ask, got, busy: false, live: false }
    }
}

#[derive(Default)]
pub struct Behind { scene: Option<Scene>, worker: Option<Worker>, asked: Option<Instant>, changing: bool }

impl Behind {
    /// Keeps the scene as it is on screen around our window. True when what's there changed. The first is composed here,
    /// so the window's first frame has its glass; later ones on the composing thread, coming in at a later call.
    pub fn refresh(&mut self, h: HWND, moving: bool) -> bool {
        const LEAD: i32 = 192;  // room for the window to move in while it's composed
        let mut new = false;
        let Some(scene) = &mut self.scene else { self.scene = compose(&under(h), screens()); return self.scene.is_some() };
        let w = self.worker.get_or_insert_with(Worker::new);
        if w.busy {
            let Ok((got, live)) = w.got.try_recv() else { return false };
            (w.busy, w.live) = (false, live);
            match got {
                Got::All(s) => { *scene = s; new = true; }
                Got::Part(f) => { new = scene.frosted.patch(&f); self.changing = new; }
                Got::Same => {}
            }
        }
        let (all, Some(o)) = (screens(), rect(h)) else { return new };
        let redo = scene.area != all || !w.live && !moving && scene.built.elapsed() > REFRESH;
        // PrintWindow costs too much to go on without a break
        let wait = Duration::from_millis(if w.live || moving || redo { 0 } else if self.changing { 100 } else { 250 });
        if self.asked.is_some_and(|t| t.elapsed() < wait) { return new; }
        // on the scene's grid of 2 x 2 pixels
        let part = [((o.left - LEAD).max(all[0]) - all[0]) / 2 * 2 + all[0], ((o.top - LEAD).max(all[1]) - all[1]) / 2 * 2 + all[1],
            (o.right + LEAD).min(all[2]), (o.bottom + LEAD).min(all[3])];
        if part[0] >= part[2] || part[1] >= part[3] { return new; }  // minimized, it's off every screen
        w.busy = w.ask.send(Ask { win: h as usize, area: if redo { all } else { part }, all: redo }).is_ok();
        self.asked = Some(Instant::now());
        new
    }

    /// What's behind, frosted
    pub fn frosted(&self) -> Option<&Frosted> { self.scene.as_ref().map(|s| &s.frosted) }
}
