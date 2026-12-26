//! The chatbox over the game on the PC's own screen, and a quick panel in the SteamVR dashboard.
//! The overlay is an ordinary window that clicks fall through. It never touches the game itself.
#![allow(dead_code)]
use crate::engine::Shared;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Cfg { pub on: bool, /// What it shows.
    pub chat: bool, pub song: bool, pub lyrics: bool, pub world: bool, pub people: bool, /// Names at most, 1 to 20.
    pub most: u32, /// top-left, top, top-right, bottom-left, bottom, bottom-right
    pub corner: String, /// From the sides and from the top or bottom, in pixels.
    pub gap_x: u32, pub gap_y: u32, /// 0.3 to 1, where 1 is solid.
    pub solid: f32, pub size: u32, pub bold: bool, pub wrap: bool, /// The widest it gets before lines wrap or end in dots.
    pub wide: u32, pub pad: u32, /// A dark box behind the words.
    pub panel: bool, /// Own colors in place of the theme's.
    pub own: bool, pub back: String, pub ink: String, pub accent: String, /// always, open (while VRChat runs), front (while VRChat is in front)
    pub when: String, /// game follows VRChat's window, main is the main screen.
    pub screen: String, /// The page in the SteamVR dashboard.
    pub dash: bool }
impl Default for Cfg { fn default() -> Self { Cfg { on: false, chat: true, song: false, lyrics: false, world: true, people: false, most: 8, corner: "top-left".into(), gap_x: 20, gap_y: 20, solid: 0.85, size: 13, bold: false, wrap: true, wide: 320, pad: 12, panel: true, own: false, back: "#17181b".into(), ink: "#ededf0".into(), accent: "#c9b8ff".into(), when: "always".into(), screen: "game".into(), dash: false } } }
pub const CORNERS: [&str; 6] = ["top-left", "top", "top-right", "bottom-left", "bottom", "bottom-right"];
fn color(h: &str) -> Option<[u8; 3]> { let b = h.strip_prefix('#')?; if b.len() != 6 || !b.bytes().all(|c| c.is_ascii_hexdigit()) { return None; } let n = u32::from_str_radix(b, 16).ok()?; Some([(n >> 16) as u8, (n >> 8) as u8, n as u8]) }
impl Cfg { pub fn fix(&mut self) {
    let d = Cfg::default(); self.most = self.most.clamp(1, 20); self.gap_x = self.gap_x.min(600); self.gap_y = self.gap_y.min(600); self.solid = if self.solid.is_finite() { self.solid.clamp(0.3, 1.0) } else { d.solid }; self.size = self.size.clamp(10, 32); self.wide = self.wide.clamp(160, 900); self.pad = self.pad.min(40);
    for (v, all, d) in [(&mut self.corner, &CORNERS[..], &d.corner), (&mut self.when, &["always", "open", "front"][..], &d.when), (&mut self.screen, &["game", "main"][..], &d.screen)] { if !all.contains(&v.as_str()) { *v = d.clone(); } }
    for (v, d) in [(&mut self.back, &d.back), (&mut self.ink, &d.ink), (&mut self.accent, &d.accent)] { if color(v).is_none() { *v = d.clone(); } }
} }
#[derive(Default)]
pub struct State { /// The message VRChat has now.
    pub sent: String, /// "" off, on, empty (nothing to show), away (waiting for VRChat), error
    pub word: &'static str, /// The dashboard page: "" not there, on, error
    pub dash: &'static str, pub bits: Vec<Bit> }
/// "state" and "dash" as in State; "bits": [{k, t}] with what the overlay says right now, also while it is off.
pub fn json(t: &State, _: &Cfg) -> Value { j!({"state": t.word, "dash": t.dash, "bits": t.bits.iter().map(|b| j!({"k": b.kind, "t": b.text})).collect::<Vec<_>>()}) }
pub fn command(_: &Shared, _: &str, _: &Value) {}
/// One piece of text on the overlay. kind: chat, song, artist, lyric, world, count, person, more
#[derive(Clone, PartialEq, Debug)]
pub struct Bit { pub kind: &'static str, pub text: String }
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Facts { pub chat: String, pub song: String, pub artist: String, pub lyric: String, pub world: String, pub people: Vec<String> }
/// Names of songs, worlds and people come from outside: one line, no signs that turn text around, and not too long.
fn clean(t: &str, n: usize) -> String { let t: String = t.chars().filter(|c| !c.is_control() && !matches!(*c as u32, 0x200e | 0x200f | 0x202a..=0x202e | 0x2066..=0x2069)).collect(); let t = t.trim(); if t.chars().count() > n { t.chars().take(n - 1).collect::<String>().trim_end().to_string() + "…" } else { t.to_string() } }
/// Everything the overlay says, from top to bottom.
pub fn bits(c: &Cfg, f: &Facts) -> Vec<Bit> {
    let mut v = vec![]; let mut add = |kind, text: String| if !text.trim().is_empty() { v.push(Bit { kind, text }); };
    if c.chat { add("chat", f.chat.lines().map(|l| clean(l, 144)).collect::<Vec<_>>().join("\n")); }
    if c.song { add("song", clean(&f.song, 80)); if !f.song.trim().is_empty() { add("artist", clean(&f.artist, 60)); } }
    if c.lyrics { add("lyric", clean(&f.lyric, 160)); }
    if c.world { add("world", clean(&f.world, 80)); }
    if c.people && !f.people.is_empty() {
        let n = f.people.len(); add("count", if n == 1 { "1 person here".into() } else { format!("{n} people here") });
        let mut p: Vec<String> = f.people.iter().map(|p| clean(p, 40)).filter(|p| !p.is_empty()).collect(); p.sort_by_key(|p| p.to_lowercase()); let left = p.len().saturating_sub(c.most as usize); p.truncate(c.most as usize);
        for x in p { add("person", x); } if left > 0 { add("more", format!("and {left} more")); }
    }
    v
}
/// The song that counts: Spotify's when it plays and nothing else does.
fn track(l: &crate::live::Live) -> (&crate::live::Media, bool) { let spot = !l.spot.title.is_empty() && (l.media.title.is_empty() || (l.spot.playing && !l.media.playing)); (if spot { &l.spot } else { &l.media }, spot) }
/// What the person hides elsewhere stays hidden here too.
#[derive(Clone, Copy, Default)]
struct Hush { names: bool, spot: bool, nudge: f64 }
fn hush(s: &crate::settings::Settings) -> Hush { let o = crate::opts::Opts(&s.opts); Hush { names: s.x.shell.hide, spot: o.b("sp_hide") || o.b("sp_ns"), nudge: o.n("l_ms") / 1000.0 } }
fn facts(c: &Cfg, l: &crate::live::Live, h: Hush, now: std::time::Instant) -> Facts {
    let (m, spot) = track(l); let sings = m.playing && !(spot && h.spot);
    Facts { chat: l.x.overlay.sent.clone(), song: if c.song && sings { crate::web::clean(&m.title) } else { String::new() }, artist: if c.song && sings { m.artist.trim_end_matches(" - Topic").into() } else { String::new() }, lyric: if c.lyrics && sings { m.line(now, h.nudge).unwrap_or_default() } else { String::new() }, world: if h.names { String::new() } else { l.radar.world.clone() }, people: if c.people && !h.names { l.radar.people.iter().cloned().collect() } else { vec![] } }
}
/// Where the overlay goes. area: left, top, width, height.
fn spot(area: [i32; 4], size: (i32, i32), corner: &str, gap: (i32, i32)) -> (i32, i32) {
    let [x, y, w, h] = area; let side = |a: i32, full: i32, own: i32, gap: i32, at: i32| { let most = (full - own).max(0); a + match at { 0 => gap.min(most), 1 => most / 2, _ => (most - gap).max(0) } };
    (side(x, w, size.0, gap.0, if corner.ends_with("left") { 0 } else if corner.ends_with("right") { 2 } else { 1 }), side(y, h, size.1, gap.1, if corner.starts_with("top") { 0 } else { 2 }))
}
fn wanted(when: &str, open: bool, front: bool) -> bool { match when { "open" => open, "front" => front, _ => true } }
/// Words for a song that started before lyrics were switched on.
fn look_up(sh: &Shared, asked: &mut String) {
    let (w, t, a) = { let l = sh.live.lock().unwrap(); let (m, spot) = track(&l); if m.title.is_empty() || m.title == *asked || !m.lyrics.is_empty() || !m.lyric_note.is_empty() { return; } (if spot { crate::song::Which::Spot } else { crate::song::Which::Main }, m.title.clone(), m.artist.clone()) };
    *asked = t.clone(); let sh = sh.clone(); std::thread::spawn(move || crate::song::find(sh, w, t, a));
}
pub fn run(sh: Shared) {
    if cfg!(feature = "quest") { return; }
    #[cfg(windows)] let mut desk = desk::Desk::new();
    let mut asked = String::new(); let mut wait = 250;
    loop {
        #[cfg(windows)] desk.pump(wait);
        #[cfg(not(windows))] std::thread::sleep(std::time::Duration::from_millis(wait));
        let (c, h, paint) = { let s = sh.settings.lock().unwrap(); let c = s.x.overlay.clone(); let t = &s.theme; let paint = if c.own { [color(&c.back), color(&c.ink), color(&c.accent)] } else { [color(&t.bg), color(&t.text), color(&t.accent)] }.map(|c| c.unwrap_or([200; 3])); (c, hush(&s), paint) };
        wait = if c.on { 250 } else { 500 }; if c.on && c.lyrics { look_up(&sh, &mut asked); } else { asked.clear(); }
        let (f, open) = { let l = sh.live.lock().unwrap(); (facts(&c, &l, h, std::time::Instant::now()), l.vrchat) }; let b = bits(&c, &f);
        #[cfg(windows)] let word = desk.turn(&c, &b, paint, open);
        #[cfg(not(windows))] let word = { let _ = paint; if !c.on { "" } else if !wanted(&c.when, open, open) { "away" } else if b.is_empty() { "empty" } else { "on" } };
        let mut l = sh.live.lock().unwrap(); let t = &mut l.x.overlay; t.word = word; if t.bits != b { t.bits = b; }
    }
}
/// The window, and drawing words with Windows' own fonts, which know emoji and every alphabet.
#[cfg(windows)]
mod desk {
    use super::{Bit, Cfg};
    use std::time::{Duration, Instant};
    use windows::core::{w, Result};
    use windows::Win32::{Foundation::*, Graphics::{Direct2D::{Common::*, *}, DirectWrite::*, Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM, Gdi::*}, System::LibraryLoader::GetModuleHandleW, UI::{HiDpi::*, WindowsAndMessaging::*}};
    type Rgb = [u8; 3];
    /// A picture in memory that Windows can draw on and show.
    pub struct Canvas { dc: HDC, map: HBITMAP, old: HGDIOBJ, bits: *mut u8, pub w: i32, pub h: i32 }
    impl Canvas {
        fn new(w: i32, h: i32) -> Option<Canvas> { unsafe {
            let dc = CreateCompatibleDC(None); if dc.is_invalid() { return None; }
            let i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() }; let mut bits = std::ptr::null_mut();
            match CreateDIBSection(Some(dc), &i, DIB_RGB_COLORS, &mut bits, None, 0) { Ok(map) if !bits.is_null() => Some(Canvas { dc, map, old: SelectObject(dc, map.into()), bits: bits as *mut u8, w, h }), _ => { let _ = DeleteDC(dc); None } }
        } }
        /// Blue, green, red and see-through, already multiplied, row by row.
        pub fn px(&self) -> &[u8] { unsafe { let _ = GdiFlush(); std::slice::from_raw_parts(self.bits, (self.w * self.h * 4) as usize) } }
    }
    impl Drop for Canvas { fn drop(&mut self) { unsafe { SelectObject(self.dc, self.old); let _ = DeleteObject(self.map.into()); let _ = DeleteDC(self.dc); } } }
    pub struct Pen { to: ID2D1DCRenderTarget, dw: IDWriteFactory }
    pub struct Put { pub lay: IDWriteTextLayout, pub x: f32, pub y: f32, pub c: Rgb }
    impl Pen {
        pub fn new() -> Result<Pen> { unsafe {
            let d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            // Drawn by the processor: it is little and rare, and the graphics card is the game's.
            let to = d.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES { r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, ..Default::default() })?;
            Ok(Pen { to, dw: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? })
        } }
        /// Text laid out in at most this much room, with the size it takes. side: 0 left, 1 middle, 2 right.
        pub fn lay(&self, t: &str, size: f32, bold: bool, wrap: bool, room: (f32, f32), side: u8) -> Result<(IDWriteTextLayout, f32, f32)> { unsafe {
            let f = self.dw.CreateTextFormat(w!("Segoe UI"), None, if bold { DWRITE_FONT_WEIGHT_SEMI_BOLD } else { DWRITE_FONT_WEIGHT_NORMAL }, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("en-us"))?;
            f.SetTextAlignment(match side { 1 => DWRITE_TEXT_ALIGNMENT_CENTER, 2 => DWRITE_TEXT_ALIGNMENT_TRAILING, _ => DWRITE_TEXT_ALIGNMENT_LEADING })?; f.SetWordWrapping(if wrap { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
            if let Ok(dots) = self.dw.CreateEllipsisTrimmingSign(&f) { let _ = f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, delimiter: 0, delimiterCount: 0 }, &dots); }
            let l = self.dw.CreateTextLayout(&t.encode_utf16().collect::<Vec<_>>(), &f, room.0.max(1.0), room.1.max(1.0))?; let mut m = DWRITE_TEXT_METRICS::default(); l.GetMetrics(&mut m)?;
            Ok((l, m.width.ceil().min(room.0), m.height.ceil()))
        } }
        pub fn draw(&self, c: &Canvas, back: Option<(Rgb, f32)>, all: &[Put], edge: bool) -> Result<()> { unsafe {
            let col = |c: Rgb, a: f32| D2D1_COLOR_F { r: c[0] as f32 / 255.0, g: c[1] as f32 / 255.0, b: c[2] as f32 / 255.0, a };
            self.to.BindDC(c.dc, &RECT { left: 0, top: 0, right: c.w, bottom: c.h })?; self.to.BeginDraw(); self.to.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE); self.to.Clear(Some(&col([0; 3], 0.0)));
            let mut go = || -> Result<()> {
                if let Some((b, r)) = back { let q = self.to.CreateSolidColorBrush(&col(b, 1.0), None)?; self.to.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: D2D_RECT_F { left: 0.0, top: 0.0, right: c.w as f32, bottom: c.h as f32 }, radiusX: r, radiusY: r }, &q); }
                let dark = self.to.CreateSolidColorBrush(&col([0; 3], 0.75), None)?;
                for p in all {
                    // Without a box behind them, letters get a dark edge so they can be read over anything.
                    if edge { for (x, y) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (1.0, 1.0)] { self.to.DrawTextLayout(at(p.x + x, p.y + y), &p.lay, &dark, D2D1_DRAW_TEXT_OPTIONS_NONE); } }
                    let q = self.to.CreateSolidColorBrush(&col(p.c, 1.0), None)?; self.to.DrawTextLayout(at(p.x, p.y), &p.lay, &q, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
                } Ok(())
            };
            let r = go(); self.to.EndDraw(None, None)?; r
        } }
        /// Words as a picture for the dashboard. It gets smaller until it fits.
        pub fn words(&self, t: &str, size: f32, bold: bool, wrap: bool, (w, h): (i32, i32), side: u8, c: Rgb) -> Option<Canvas> {
            let mut size = size; let (mut l, mut tall) = (None, 0.0); for _ in 0..6 { let (x, _, y) = self.lay(t, size, bold, wrap, (w as f32, h as f32), side).ok()?; l = Some(x); tall = y; if y <= h as f32 { break; } size *= 0.92; }
            let k = Canvas::new(w, h)?; self.draw(&k, None, &[Put { lay: l?, x: 0.0, y: ((h as f32 - tall) / 2.0).max(0.0).floor(), c }], false).ok()?; Some(k)
        }
    }
    fn at(x: f32, y: f32) -> windows_numerics::Vector2 { windows_numerics::Vector2 { X: x, Y: y } }
    fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb { std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8) }
    /// Clicks and the pointer belong to whatever is under it, and it can't become the active window.
    unsafe extern "system" fn events(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT { match m { WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize), WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATEANDEAT as isize), WM_CLOSE => LRESULT(0), _ => DefWindowProcW(h, m, a, b) } }
    pub struct Desk { win: Option<HWND>, pen: Option<Pen>, canvas: Option<Canvas>, drawn: Option<(Cfg, Vec<Bit>, [Rgb; 3], f32, (i32, i32))>, at: (i32, i32), shown: bool, front: HWND, top: Instant, rest: Option<Instant>, told: bool, count: (u32, Instant) }
    impl Desk {
        pub fn new() -> Desk { unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); } Desk { win: None, pen: None, canvas: None, drawn: None, at: (i32::MIN, 0), shown: false, front: HWND::default(), top: Instant::now(), rest: None, told: false, count: (0, Instant::now()) } }
        /// Waits, and lets Windows have a word with the window in the meantime.
        pub fn pump(&mut self, ms: u64) {
            if self.win.is_none() { std::thread::sleep(Duration::from_millis(ms)); return; }
            let end = Instant::now() + Duration::from_millis(ms);
            loop { let left = end.saturating_duration_since(Instant::now()).as_millis() as u32; if left == 0 { return; } unsafe { MsgWaitForMultipleObjects(None, false, left, QS_ALLINPUT); let mut m = MSG::default(); while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&m); } } }
        }
        fn hide(&mut self) { if self.shown { self.shown = false; if let Some(h) = self.win { unsafe { let _ = ShowWindow(h, SW_HIDE); } } } }
        fn close(&mut self) { self.shown = false; if let Some(h) = self.win.take() { unsafe { let _ = DestroyWindow(h); } } self.canvas = None; self.pen = None; self.drawn = None; self.told = false; self.rest = None; }
        fn open(&mut self) -> Option<HWND> {
            if self.win.is_some() { return self.win; }
            unsafe {
                let i: HINSTANCE = GetModuleHandleW(None).ok()?.into(); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(events), hInstance: i, lpszClassName: w!("PhoenixVROverlay"), ..Default::default() });
                self.win = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("PhoenixVROverlay"), w!("Phoenix VR game overlay"), WS_POPUP, 0, 0, 1, 1, None, None, Some(i), None).ok(); self.at = (i32::MIN, 0); self.win
            }
        }
        /// VRChat's window, found by its name like any other. Nothing is read from the game.
        fn game() -> Option<HWND> { unsafe { FindWindowW(w!("UnityWndClass"), w!("VRChat")).ok().filter(|h| !h.is_invalid()) } }
        /// The place to be in, and how much bigger things are there.
        fn area(game: Option<HWND>) -> ([i32; 4], f32) { unsafe {
            let scale = |m| { let (mut x, mut y) = (96, 96); let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y); (x as f32 / 96.0).clamp(0.5, 5.0) };
            if let Some(h) = game.filter(|h| !IsIconic(*h).as_bool() && IsWindowVisible(*h).as_bool()) { let (mut r, mut p) = (RECT::default(), POINT::default()); if GetClientRect(h, &mut r).is_ok() && ClientToScreen(h, &mut p).as_bool() && r.right >= 320 && r.bottom >= 200 { return ([p.x, p.y, r.right, r.bottom], scale(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST))); } }
            let m = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY); let mut i = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() }; let r = if GetMonitorInfoW(m, &mut i).as_bool() { i.rcMonitor } else { RECT { left: 0, top: 0, right: 1280, bottom: 720 } }; ([r.left, r.top, r.right - r.left, r.bottom - r.top], scale(m))
        } }
        /// One look. Draws only when something on it is different.
        pub fn turn(&mut self, c: &Cfg, b: &[Bit], paint: [Rgb; 3], open: bool) -> &'static str {
            if !c.on { self.close(); return ""; } if self.rest.map(|t| t > Instant::now()).unwrap_or(false) { return "error"; }
            let game = Desk::game(); let front = unsafe { GetForegroundWindow() }; if !super::wanted(&c.when, open || game.is_some(), game == Some(front)) { self.hide(); return "away"; } if b.is_empty() { self.hide(); return "empty"; }
            let (area, scale) = Desk::area(game.filter(|_| c.screen == "game")); let new = (c.clone(), b.to_vec(), paint, scale, (area[2], area[3])); let fresh = self.drawn.as_ref() != Some(&new);
            match self.show(c, b, paint, area, scale, fresh, front) {
                Ok(()) => { if fresh { self.drawn = Some(new); self.count.0 += 1; } if self.count.1.elapsed() > Duration::from_secs(600) { crate::log::write(&format!("game overlay, last 10 minutes: {} pictures", self.count.0)); self.count = (0, Instant::now()); } "on" }
                Err(e) => { if !self.told { self.told = true; crate::log::write(&format!("game overlay: {e}")); } let told = self.told; self.close(); self.told = told; self.rest = Some(Instant::now() + Duration::from_secs(10)); "error" }
            }
        }
        fn show(&mut self, c: &Cfg, b: &[Bit], paint: [Rgb; 3], area: [i32; 4], scale: f32, fresh: bool, front: HWND) -> Result<()> {
            let win = self.open().ok_or_else(windows::core::Error::from_win32)?; if fresh { self.canvas = Some(self.picture(c, b, paint, area, scale)?); }
            let k = self.canvas.as_ref().ok_or(windows::core::Error::from(E_FAIL))?; let at = super::spot(area, (k.w, k.h), &c.corner, ((c.gap_x as f32 * scale) as i32, (c.gap_y as f32 * scale) as i32));
            unsafe {
                if fresh || at != self.at { UpdateLayeredWindow(win, None, Some(&POINT { x: at.0, y: at.1 }), Some(&SIZE { cx: k.w, cy: k.h }), Some(k.dc), Some(&POINT::default()), COLORREF(0), Some(&BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (c.solid * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 }), ULW_ALPHA)?; self.at = at; }
                // Another window that also stays on top may have come in front.
                if !self.shown || front != self.front || self.top.elapsed() > Duration::from_secs(5) { let _ = SetWindowPos(win, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOSENDCHANGING); self.front = front; self.top = Instant::now(); }
                if !self.shown { let _ = ShowWindow(win, SW_SHOWNOACTIVATE); self.shown = true; }
            } Ok(())
        }
        fn picture(&mut self, c: &Cfg, b: &[Bit], [back, ink, accent]: [Rgb; 3], area: [i32; 4], scale: f32) -> Result<Canvas> {
            if self.pen.is_none() { self.pen = Some(Pen::new()?); } let pen = self.pen.as_ref().unwrap(); let (size, pad) = (c.size as f32 * scale, (c.pad as f32 * scale).round().max(2.0)); let dim = mix(back, ink, 0.66);
            let most = ((c.wide as f32 * scale).min(area[2] as f32) - pad * 2.0).max(40.0); let tall = area[3] as f32 - pad * 2.0; let side = if c.corner.ends_with("left") { 0 } else if c.corner.ends_with("right") { 2 } else { 1 };
            let (mut v, mut y, mut wide, mut last) = (vec![], 0.0f32, 0.0f32, ""); let group = |k: &str| match k { "song" | "artist" => 1, "world" => 3, "count" | "person" | "more" => 4, "lyric" => 2, _ => 0 };
            for x in b {
                let (s, bold, col, side) = match x.kind { "chat" => (1.0, c.bold, ink, 1), "lyric" => (1.0, c.bold, accent, side), "song" | "world" => (1.0, true, ink, side), "count" | "more" | "artist" => (0.92, c.bold, dim, side), _ => (1.0, c.bold, ink, side) };
                let gap = if last.is_empty() { 0.0 } else if group(last) == group(x.kind) { size * 0.1 } else { size * 0.6 }; let (l, w, h) = pen.lay(&x.text, (size * s).max(8.0), bold, c.wrap, (most, tall.max(size * 2.0)), side)?;
                if !v.is_empty() && y + gap + h > tall { break; } y += gap; v.push(Put { lay: l, x: pad, y: pad + y, c: col }); y += h; wide = wide.max(w); last = x.kind;
            }
            wide = (wide + 2.0).ceil().min(most); for p in &v { unsafe { p.lay.SetMaxWidth(wide)?; } }
            let k = Canvas::new((wide + pad * 2.0) as i32, ((y + pad * 2.0).ceil() as i32).min(area[3]).max(8)).ok_or(windows::core::Error::from(E_OUTOFMEMORY))?; if let Err(e) = pen.draw(&k, c.panel.then_some((back, 8.0 * scale)), &v, !c.panel) { self.pen = None; return Err(e); } Ok(k)
        }
    }
    impl Drop for Desk { fn drop(&mut self) { self.close(); } }
}
/// What this area does in SteamVR. See vrkit.rs.
#[cfg(not(feature = "quest"))]
pub fn guest() -> Option<Box<dyn crate::vrkit::Guest>> { Some(Box::<dash::Board>::default()) }
/// The quick panel in the SteamVR dashboard.
#[cfg(not(feature = "quest"))]
mod dash {
    use super::clean;
    use crate::engine::Shared;
    use crate::panel::{bright, font, mix, rgb, Paint, Rgb, S};
    use crate::vrkit::*;
    use serde_json::json as j;
    use std::time::{Duration, Instant};
    pub const W: f32 = 800.0; pub const H: f32 = 500.0;
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub enum Do { Send, Afk, Look, Mic, Clear, Prev, Play, Skip, More, Say(usize) }
    #[derive(Clone, Copy, PartialEq, Debug, Default)]
    pub enum Kind { #[default] Nothing, Title, Dim, Chat, Song, Button }
    /// One spot on the panel. The spots never move, so only the ones that changed are drawn again.
    #[derive(Clone, PartialEq, Debug, Default)]
    pub struct Tile { pub at: [f32; 4], pub kind: Kind, pub id: Option<Do>, pub text: String, pub sub: String, pub lit: bool, pub off: bool, pub over: bool }
    #[derive(Clone, Default, PartialEq)]
    pub struct Facts { pub sending: bool, pub open: bool, pub away: bool, pub auto: bool, pub said: bool, pub chat: String, pub song: String, pub artist: String, pub playing: bool, pub phrases: Vec<String> }
    pub fn facts(sh: &Shared) -> (Facts, Paint) {
        let (sending, phrases, h, paint) = { let s = sh.settings.lock().unwrap(); let c = |h: &str, d| rgb(h).unwrap_or(d); (s.sending, s.x.talk.phrases.iter().map(|p| p.text.clone()).filter(|t| !t.trim().is_empty()).take(60).collect(), super::hush(&s), Paint { back: c(&s.theme.bg, [23, 24, 27]), ink: c(&s.theme.text, [237, 237, 240]), accent: c(&s.theme.accent, [201, 184, 255]) }) };
        let l = sh.live.lock().unwrap(); let (m, spot) = super::track(&l); let hid = spot && h.spot;
        (Facts { sending, open: l.vrchat, away: l.away_since.is_some(), auto: l.away_since.is_some() && !l.away, said: l.say.is_some() || l.x.show.is_some(), chat: l.x.overlay.sent.lines().map(|t| clean(t, 144)).collect::<Vec<_>>().join("\n"), song: if hid { "A song".into() } else { clean(&crate::web::clean(&m.title), 80) }, artist: if hid { String::new() } else { clean(m.artist.trim_end_matches(" - Topic"), 60) }, playing: m.playing, phrases }, paint)
    }
    const EACH: usize = 6;
    pub fn view(f: &Facts, shelf: usize, over: Option<Do>, flash: Option<Do>) -> Vec<Tile> {
        let mut v = vec![]; let mut t = |at, kind, text: &str, sub: &str| v.push(Tile { at, kind, text: text.into(), sub: sub.into(), ..Default::default() });
        t([24.0, 24.0, 250.0, 40.0], Kind::Title, "Phoenix VR", ""); t([24.0, 76.0, 360.0, 232.0], Kind::Chat, if f.sending { &f.chat } else { "" }, if !f.sending { "Sending is off" } else { "Your chatbox is empty" });
        t([24.0, 320.0, 360.0, 68.0], Kind::Song, if f.song.is_empty() { "Nothing playing" } else { &f.song }, &f.artist); t([408.0, 222.0, 250.0, 40.0], Kind::Dim, if f.phrases.is_empty() { "Add quick phrases on your PC" } else { "Quick phrases" }, "");
        let mut b = |id, at, text: &str, sub: &str, lit, off, there: bool| v.push(if there { Tile { at, kind: Kind::Button, id: Some(id), text: if flash == Some(id) && matches!(id, Do::Say(_)) { "Sent".into() } else { text.into() }, sub: sub.into(), lit: lit || flash == Some(id), off, over: over == Some(id) && !off } } else { Tile { at, ..Default::default() } });
        b(Do::Clear, [284.0, 24.0, 100.0, 40.0], "Clear", "", false, false, f.said);
        b(Do::Send, [408.0, 24.0, 178.0, 86.0], if f.sending { "Sending" } else { "Paused" }, if !f.sending { "Tap to send" } else if f.open { "To VRChat" } else { "VRChat is closed" }, f.sending, false, true); b(Do::Afk, [598.0, 24.0, 178.0, 86.0], if f.away { "I'm back" } else { "Go AFK" }, if f.auto { "Turned on by itself" } else { "" }, f.away, f.auto, true);
        b(Do::Look, [408.0, 122.0, 178.0, 86.0], "Next look", "", false, false, true); b(Do::Mic, [598.0, 122.0, 178.0, 86.0], "Mute mic", "On or off", false, false, true);
        let no = f.song.is_empty(); b(Do::Prev, [24.0, 400.0, 112.0, 76.0], "Back", "", false, no, true); b(Do::Play, [148.0, 400.0, 112.0, 76.0], if f.playing { "Pause" } else { "Play" }, "", false, no, true); b(Do::Skip, [272.0, 400.0, 112.0, 76.0], "Skip", "", false, no, true);
        b(Do::More, [676.0, 222.0, 100.0, 40.0], "More", "", false, false, f.phrases.len() > EACH); let from = shelf % f.phrases.len().div_ceil(EACH).max(1) * EACH;
        for i in 0..EACH { let p = f.phrases.get(from + i); b(Do::Say(from + i), [408.0 + 190.0 * (i % 2) as f32, 270.0 + 72.0 * (i / 2) as f32, 178.0, 62.0], p.map(|p| p.as_str()).unwrap_or(""), "", false, false, p.is_some()); }
        v
    }
    pub fn hit(v: &[Tile], x: f32, y: f32) -> Option<Do> { v.iter().filter(|t| !t.off).find(|t| t.id.is_some() && x >= t.at[0] && y >= t.at[1] && x <= t.at[0] + t.at[2] && y <= t.at[1] + t.at[3]).and_then(|t| t.id) }
    /// The same things the window's own buttons do. On a thread of its own, so VR never waits for it.
    fn press(sh: &Shared, id: Do, f: &Facts) {
        let (sh, say) = (sh.clone(), if let Do::Say(i) = id { f.phrases.get(i).cloned() } else { None });
        std::thread::spawn(move || match id {
            Do::Send => sh.press("send"), Do::Mic => sh.press("mic"), Do::Play => sh.press("play"), Do::Skip => sh.press("skip"), Do::Afk => { let on = !sh.live.lock().unwrap().away; sh.live.lock().unwrap().away = on; }
            Do::Prev => { let spot = super::track(&sh.live.lock().unwrap()).1; sh.command(&j!({"cmd": if spot { "spot" } else { "media" }, "do": "prev"}).to_string()); }
            Do::Look => sh.command(&j!({"cmd": "x", "m": "looks", "do": "next"}).to_string()), Do::Clear => sh.command("{\"cmd\":\"clear\"}"), Do::Say(_) => if let Some(t) = say { sh.command(&j!({"cmd": "x", "m": "talk", "do": "say", "text": t}).to_string()); }, Do::More => {}
        });
    }
    #[cfg(windows)] type Pen = super::desk::Pen;
    #[cfg(not(windows))] type Pen = ();
    /// At most this many rows. What is left over ends in dots.
    pub fn fold(t: &str, size: f32, bold: bool, w: f32, rows: usize) -> Vec<String> {
        let fits = |t: &str| Pic::wide(t, size, bold) <= w; let mut v: Vec<String> = vec![];
        for x in t.split_whitespace() { let full = v.len() == rows; match v.last_mut() { Some(l) if full || fits(&format!("{l} {x}")) => { l.push(' '); l.push_str(x); } _ => v.push(x.into()) } }
        for l in &mut v { if fits(l) { continue; } while !l.is_empty() && !fits(&format!("{l}…")) { l.pop(); } *l = format!("{}…", l.trim_end()); } v
    }
    /// Words in a box. side: 0 left, 1 middle. The chatbox has nine rows. Windows' fonts take over for letters ours does not have.
    fn words(c: &mut Pic, pen: &mut Option<Pen>, t: &str, at: [f32; 4], size: f32, bold: bool, rows: usize, side: u8, col: Rgb) {
        let known = |c: char| font(bold).lookup_glyph_index(c) != 0; if t.is_empty() { return; } let [x, y, w, h] = at;
        #[cfg(windows)] if t.chars().any(|c| c != '\n' && !known(c)) || rows == 9 {
            if pen.is_none() { *pen = super::desk::Pen::new().ok(); }
            if let Some(k) = pen.as_ref().and_then(|p| p.words(t, size * S, bold, rows > 1, ((w * S) as i32, (h * S) as i32), side, col)) { blend(c, k.px(), k.w as usize, k.h as usize, (x * S) as usize, (y * S) as usize); return; }
        }
        let _ = pen; let t: String = t.chars().filter(|c| *c == '\n' || known(*c)).collect(); let l: Vec<String> = if rows == 9 { t.lines().map(|l| l.trim().to_string()).collect() } else { fold(&t, size, bold, w, rows) }; let step = (size * 1.25).min(h / l.len().max(1) as f32); let size = size.min(step / 1.1); let top = y + (h - step * l.len() as f32) / 2.0;
        for (i, l) in l.iter().enumerate() { c.text(l, if side == 1 { x + w / 2.0 } else { x }, top + step * i as f32 + step / 2.0 + size * 0.35, size, bold, col, if side == 1 { 0.5 } else { 0.0 }, w); }
    }
    /// Puts a picture whose colors are already multiplied over a solid one.
    fn blend(c: &mut Pic, px: &[u8], w: usize, h: usize, x: usize, y: usize) {
        for j in 0..h.min(c.h.saturating_sub(y)) { for i in 0..w.min(c.w.saturating_sub(x)) { let s = &px[(j * w + i) * 4..][..4]; if s[3] == 0 { continue; } let d = &mut c.px[((y + j) * c.w + x + i) * 4..][..4]; let k = 255 - s[3] as u32; for n in 0..3 { d[n] = (s[2 - n] as u32 + d[n] as u32 * k / 255).min(255) as u8; } d[3] = d[3].max(s[3]); } }
    }
    /// The empty panel with round corners.
    fn sheet(p: &Paint) -> Pic {
        let mut c = Pic::new(W, H); for q in c.px.chunks_exact_mut(4) { q.copy_from_slice(&[p.back[0], p.back[1], p.back[2], 255]); } let r = (28.0 * S) as usize; let (w, h) = (c.w, c.h);
        for y in 0..r { for x in 0..r { let far = (r as f32 - x as f32 - 0.5).hypot(r as f32 - y as f32 - 0.5) - r as f32; let a = ((0.5 - far).clamp(0.0, 1.0) * 255.0) as u8; for (x, y) in [(x, y), (w - 1 - x, y), (x, h - 1 - y), (w - 1 - x, h - 1 - y)] { c.px[(y * w + x) * 4 + 3] = a; } } } c
    }
    fn tile(c: &mut Pic, pen: &mut Option<Pen>, t: &Tile, p: &Paint) {
        // Back to an empty panel first.
        let [x, y, w, h] = t.at; for j in (y * S) as usize..((y + h) * S) as usize { let r = (j * c.w + (x * S) as usize) * 4; for q in c.px[r..r + (w * S) as usize * 4].chunks_exact_mut(4) { q.copy_from_slice(&[p.back[0], p.back[1], p.back[2], 255]); } }
        let (dim, field) = (mix(p.back, p.ink, 0.66), mix(p.back, p.ink, 0.12));
        match t.kind {
            Kind::Nothing => {} Kind::Title => words(c, pen, &t.text, t.at, 26.0, true, 1, 0, p.ink), Kind::Dim => words(c, pen, &t.text, t.at, 18.0, false, 1, 0, dim),
            Kind::Chat => { c.boxed(t.at, 20.0, [10, 10, 12], 1.0); let r = [x + 14.0, y + 10.0, w - 28.0, h - 20.0]; if t.text.is_empty() { words(c, pen, &t.sub, r, 19.0, false, 1, 1, [160, 160, 168]) } else { words(c, pen, &t.text, r, 21.0, false, 9, 1, [240, 240, 243]) } }
            Kind::Song => { let half = if t.sub.is_empty() { h } else { 38.0 }; words(c, pen, &t.text, [x, y, w, half], 22.0, true, 1, 0, if t.sub.is_empty() { dim } else { p.ink }); if !t.sub.is_empty() { words(c, pen, &t.sub, [x, y + 36.0, w, 28.0], 18.0, false, 1, 0, dim); } }
            Kind::Button => {
                let base = if t.lit { p.accent } else { field }; let base = if t.over { mix(base, if bright(base) > 128.0 { [0; 3] } else { [255; 3] }, 0.14) } else { base }; c.boxed(t.at, 18.0, base, 1.0);
                let ink = if bright(base) > 128.0 { [23, 24, 27] } else { [244, 244, 246] }; let ink = if t.off { mix(base, ink, if t.lit { 0.75 } else { 0.4 }) } else { ink }; let r = [x + 12.0, y, w - 24.0, h];
                if t.sub.is_empty() { words(c, pen, &t.text, r, if h > 70.0 { 23.0 } else { 18.0 }, true, 2, 1, ink); } else { words(c, pen, &t.text, [r[0], y + 12.0, r[2], 34.0], 23.0, true, 1, 1, ink); words(c, pen, &t.sub, [r[0], y + 46.0, r[2], 26.0], 17.0, false, 1, 1, mix(base, ink, 0.85)); }
            }
        }
    }
    #[derive(Default)]
    pub struct Board { sheet: Option<usize>, pen: Option<Pen>, pic: Option<Pic>, drawn: Vec<Tile>, paint: Option<Paint>, facts: Facts, asked: Option<Instant>, drew: Option<Instant>, shelf: usize, over: Option<Do>, down: Option<Do>, flash: Option<(Do, Instant)>, busy: Option<Instant>, failed: Option<Instant> }
    impl Board {
        /// Draws what changed. True when there is a new picture.
        fn draw(&mut self, p: Paint, now: Instant) -> bool {
            if self.paint != Some(p) || self.pic.is_none() { self.pic = Some(sheet(&p)); self.paint = Some(p); self.drawn.clear(); }
            if self.flash.map(|f| now.duration_since(f.1) > Duration::from_millis(900)).unwrap_or(false) { self.flash = None; }
            let v = view(&self.facts, self.shelf, self.over, self.flash.map(|f| f.0)); let c = self.pic.as_mut().unwrap(); let mut new = false;
            for (i, t) in v.iter().enumerate() { if self.drawn.get(i) != Some(t) { tile(c, &mut self.pen, t, &p); new = true; } } self.drawn = v; new
        }
        /// Half as big for SteamVR, which is plenty on a panel this size.
        fn half(&self) -> Pic {
            let c = self.pic.as_ref().unwrap(); let (w, h) = (c.w / 2, c.h / 2); let mut o = Pic { w, h, px: vec![0; w * h * 4] };
            for y in 0..h { let (a, b) = (&c.px[y * 2 * c.w * 4..], &c.px[(y * 2 + 1) * c.w * 4..]); for (x, q) in o.px[y * w * 4..(y + 1) * w * 4].iter_mut().enumerate() { let i = x / 4 * 8 + x % 4; *q = ((a[i] as u32 + a[i + 4] as u32 + b[i] as u32 + b[i + 4] as u32 + 2) / 4) as u8; } } o
        }
        /// Pointer events in, a press out. It counts when it is let go on the button it started on.
        fn point(&mut self, e: Vec<Mouse>) -> Option<Do> {
            let mut did = None;
            for e in e { match e { Mouse::Move(x, y) => self.over = hit(&self.drawn, x, y), Mouse::Down(x, y) => { self.over = hit(&self.drawn, x, y); self.down = self.over; } Mouse::Up(x, y) => { self.over = hit(&self.drawn, x, y); if self.over.is_some() && self.over == self.down.take() { did = self.over; } } Mouse::Scroll(_) => {} } } did
        }
    }
    impl Guest for Board {
        fn name(&self) -> &'static str { "quick panel" }
        fn wants(&self, sh: &Shared) -> bool { sh.settings.lock().unwrap().x.overlay.dash }
        fn tick(&mut self, k: &mut dyn Stage, s: &Snap, sh: &Shared) -> u64 {
            let sheet = match self.sheet { Some(i) => i, None => {
                if self.failed.map(|t| s.now.duration_since(t) < Duration::from_secs(30)).unwrap_or(false) { return 1000; }
                let icon = Pic { w: 64, h: 64, px: include_bytes!("../assets/icon64.rgba").to_vec() }; let got = k.dashboard("quick", "Phoenix VR", &icon); sh.live.lock().unwrap().x.overlay.dash = if got.is_some() { "on" } else { "error" };
                let Some(i) = got else { self.failed = Some(s.now); return 1000; }; k.mouse(i, W, H); self.sheet = Some(i); i } };
            let e = k.events(sheet);
            // Nobody looks at it: nothing to work out or draw.
            if !k.in_view(sheet) { self.over = None; self.down = None; self.busy = None; return 250; }
            if !e.is_empty() { self.busy = Some(s.now); }
            let did = self.point(e); let mut now = did.is_some();
            if let Some(id) = did {
                if id == Do::More { self.shelf += 1; } else { crate::log::write(&format!("quick panel: {}", if let Do::Say(_) = id { "phrase".into() } else { format!("{id:?}") })); if let Do::Look | Do::Mic | Do::Say(_) | Do::Prev | Do::Skip = id { self.flash = Some((id, s.now)); } press(sh, id, &self.facts); }
            }
            let mut p = self.paint; if p.is_none() || self.asked.map(|t| s.now.duration_since(t) >= Duration::from_millis(200)).unwrap_or(true) { let (f, q) = facts(sh); self.facts = f; self.asked = Some(s.now); p = Some(q); }
            // Moving over the buttons redraws at most five times a second, a press right away.
            now |= self.drew.map(|t| s.now.duration_since(t) >= Duration::from_millis(200)).unwrap_or(true);
            if now && self.draw(p.unwrap(), s.now) { self.drew = Some(s.now); k.paint(sheet, &self.half()); }
            if self.busy.map(|t| s.now.duration_since(t) < Duration::from_secs(1)).unwrap_or(false) { 30 } else { self.over = None; 120 }
        }
        fn leave(&mut self, k: &mut dyn Stage, sh: &Shared) { if let Some(i) = self.sheet { k.remove(i); } *self = Board::default(); sh.live.lock().unwrap().x.overlay.dash = ""; }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        fn some() -> Facts { Facts { sending: true, open: true, chat: "come say hi~\n12:39 AM".into(), song: "Night Drive".into(), artist: "Someone".into(), playing: true, phrases: (0..8).map(|i| format!("phrase {i}")).collect(), ..Default::default() } }
        fn sh() -> Shared { let mut s = crate::settings::Settings::default(); s.x.overlay.dash = true; Shared::new(s) }
        #[test] fn places() {
            for f in [some(), Facts::default(), Facts { said: true, away: true, auto: true, ..some() }] { for shelf in 0..3 { let v = view(&f, shelf, None, None); assert_eq!(v.len(), 19, "always the same spots"); for (n, a) in v.iter().enumerate() { assert!(a.at[0] >= 24.0 && a.at[0] + a.at[2] <= W - 24.0 && a.at[1] >= 24.0 && a.at[1] + a.at[3] <= H - 24.0, "{a:?}"); for c in &v[n + 1..] { assert!(a.at[0] + a.at[2] <= c.at[0] || c.at[0] + c.at[2] <= a.at[0] || a.at[1] + a.at[3] <= c.at[1] || c.at[1] + c.at[3] <= a.at[1], "{a:?} {c:?}"); } } } }
            let v = view(&some(), 1, None, None); assert_eq!(hit(&v, 420.0, 280.0), Some(Do::Say(6))); assert_eq!(hit(&v, 420.0, 350.0), None, "an empty spot"); assert_eq!(hit(&view(&Facts::default(), 0, None, None), 30.0, 420.0), None, "no song, no buttons"); assert_eq!(hit(&v, 5.0, 5.0), None);
        }
        #[test] fn taps() {
            let sh = sh(); let mut b = Board::default(); let mut k = Fake::default(); let mut s = snap(); assert!(b.wants(&sh));
            b.tick(&mut k, &s, &sh); assert_eq!((k.sheets.len(), k.sheets[0].2), (1, 1)); assert_eq!(sh.live.lock().unwrap().x.overlay.dash, "on");
            for _ in 0..5 { s.now += Duration::from_millis(250); b.tick(&mut k, &s, &sh); } assert_eq!(k.sheets[0].2, 1, "nothing changed, nothing drawn");
            k.mouse = vec![Mouse::Move(420.0, 40.0)]; s.now += Duration::from_millis(210); b.tick(&mut k, &s, &sh); assert_eq!(k.sheets[0].2, 2); k.mouse = vec![Mouse::Move(620.0, 40.0)]; s.now += Duration::from_millis(30); b.tick(&mut k, &s, &sh); assert_eq!(k.sheets[0].2, 2, "not that often"); assert!(sh.settings.lock().unwrap().sending);
            // Starting on one button and letting go on another does nothing.
            k.mouse = vec![Mouse::Down(420.0, 40.0), Mouse::Up(620.0, 40.0)]; b.tick(&mut k, &s, &sh); std::thread::sleep(Duration::from_millis(50)); assert!(sh.settings.lock().unwrap().sending && !sh.live.lock().unwrap().away);
            k.mouse = vec![Mouse::Down(420.0, 40.0), Mouse::Up(422.0, 41.0)]; b.tick(&mut k, &s, &sh); std::thread::sleep(Duration::from_millis(100)); assert!(!sh.settings.lock().unwrap().sending);
            k.mouse = vec![Mouse::Down(620.0, 40.0), Mouse::Up(620.0, 40.0)]; b.tick(&mut k, &s, &sh); std::thread::sleep(Duration::from_millis(100)); assert!(sh.live.lock().unwrap().away);
            k.mouse = vec![Mouse::Down(420.0, 290.0), Mouse::Up(420.0, 290.0)]; b.tick(&mut k, &s, &sh); std::thread::sleep(Duration::from_millis(100)); assert_eq!(sh.live.lock().unwrap().x.show.as_ref().unwrap().text, "brb"); assert!(b.drawn.iter().any(|t| t.text == "Sent"));
            b.leave(&mut k, &sh); assert_eq!(sh.live.lock().unwrap().x.overlay.dash, ""); assert!(!k.sheets[0].1); b.tick(&mut k, &s, &sh); assert_eq!(k.sheets.len(), 2, "it comes back as a new page");
        }
        #[test] fn pictures() {
            let p = Paint { back: [0x14, 0x15, 0x18], ink: [0xed, 0xed, 0xf0], accent: [0xc9, 0xb8, 0xff] }; let light = Paint { back: [0xf4, 0xf1, 0xea], ink: [0x20, 0x20, 0x24], accent: [0x6a, 0x4b, 0xd8] };
            for (n, f, p) in [("quick", some(), p), ("bare", Facts::default(), p), ("busy", Facts { said: true, away: true, auto: true, chat: "x\n".repeat(9), song: "A very long name for a song that never ends, does it".into(), phrases: vec!["love this song so much that it does not fit in here".into()], ..some() }, light)] {
                let mut b = Board { facts: f, over: Some(Do::Look), ..Default::default() }; let t = Instant::now(); assert!(b.draw(p, t)); let took = t.elapsed(); assert!(!b.draw(p, t)); b.over = None; let t = Instant::now(); assert!(b.draw(p, t)); println!("{n}: all {took:?}, one button {:?}", t.elapsed());
                // Drawing only what changed ends up the same as drawing it all.
                let mut c = Board { facts: b.facts.clone(), ..Default::default() }; c.draw(p, t); let (b, c) = (b.pic.unwrap(), c.pic.unwrap()); assert!(b.px == c.px); if let Ok(d) = std::env::var("PANEL_OUT") { std::fs::write(format!("{d}/{n}.{}x{}.rgba", c.w, c.h), &c.px).unwrap(); }
            }
        }
        #[test] fn folds() {
            assert_eq!(fold("brb", 18.0, true, 154.0, 2), ["brb"]); assert_eq!(fold("one two three", 18.0, true, 75.0, 2), ["one two", "three"]); let v = fold("love this song so much that it will never ever fit in here", 18.0, true, 154.0, 2); assert!(v.len() == 2 && v[1].ends_with('…') && v.iter().all(|l| Pic::wide(l, 18.0, true) <= 155.0), "{v:?}");
            assert!(fold(&"w".repeat(100), 18.0, true, 154.0, 2)[0].ends_with('…')); assert!(fold("  ", 18.0, true, 154.0, 2).is_empty());
        }
        #[test] fn blends() { let mut c = Pic { w: 2, h: 1, px: vec![100, 100, 100, 255, 100, 100, 100, 255] }; blend(&mut c, &[0, 0, 128, 128, 0, 0, 0, 0, 9, 9, 9, 9, 9, 9, 9, 9], 2, 2, 0, 0); assert_eq!(c.px, [177, 49, 49, 255, 100, 100, 100, 255]); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fixes() {
        let mut c: Cfg = serde_json::from_str(r##"{"on":true,"most":900,"corner":"moon","solid":0.0,"size":1,"wide":5,"pad":999,"back":"#12é","ink":"#ABCDEF","when":"x","gap_x":4000000000}"##).unwrap(); c.fix();
        assert_eq!((c.most, c.corner.as_str(), c.solid, c.size, c.wide, c.pad, c.gap_x, c.when.as_str()), (20, "top-left", 0.3, 10, 160, 40, 600, "always")); assert_eq!((c.back.as_str(), c.ink.as_str()), ("#17181b", "#ABCDEF")); c.solid = f32::NAN; c.fix(); assert_eq!(c.solid, 0.85); let d = Cfg::default(); assert!(!d.on && !d.dash); let mut e = d.clone(); e.fix(); assert!(e == d);
    }
    #[test] fn says() {
        let f = Facts { chat: "hi~\n12:39 AM".into(), song: "Night Drive".into(), artist: "Someone".into(), lyric: "la la".into(), world: "The \u{202e}Great\n Pug".into(), people: ["zoe", "Alex", "", "Mia", "ben"].map(String::from).to_vec() }; let kinds = |c: &Cfg| bits(c, &f).iter().map(|b| b.kind).collect::<Vec<_>>();
        let mut c = Cfg::default(); assert_eq!(kinds(&c), ["chat", "world"]); assert_eq!(bits(&c, &f)[1].text, "The Great Pug"); c.song = true; c.lyrics = true; c.people = true; c.most = 2;
        let b = bits(&c, &f); assert_eq!(b.iter().map(|b| b.text.as_str()).collect::<Vec<_>>(), ["hi~\n12:39 AM", "Night Drive", "Someone", "la la", "The Great Pug", "5 people here", "Alex", "ben", "and 2 more"]);
        assert!(bits(&c, &Facts::default()).is_empty()); c.chat = false; c.world = false; c.song = false; c.lyrics = false; assert_eq!(kinds(&c)[0], "count"); assert_eq!(clean(&"é".repeat(99), 10).chars().count(), 10);
    }
    #[test] fn corners() {
        let a = [1920, 0, 1000, 600]; let s = (200, 100); let g = (20, 30); let at = CORNERS.map(|c| spot(a, s, c, g)); assert_eq!(at, [(1940, 30), (2320, 30), (2700, 30), (1940, 470), (2320, 470), (2700, 470)]);
        assert_eq!(spot([0, 0, 100, 50], (200, 100), "bottom-right", g), (0, 0), "too big stays at the top left"); assert_eq!(spot([0, 0, 210, 110], s, "top-left", g), (10, 10), "a big gap never pushes it off the screen");
        assert!(wanted("always", false, false) && wanted("open", true, false) && !wanted("open", false, false) && !wanted("front", true, false) && wanted("front", true, true));
    }
    #[test] fn hidden() {
        let now = std::time::Instant::now(); let mut l = crate::live::Live::default(); l.radar.world = "Pug".into(); l.radar.people.insert("Alex".into()); l.spot = crate::live::Media { title: "Night Drive".into(), artist: "Someone - Topic".into(), playing: true, at: Some(now), lyrics: vec![(0.0, "la".into())], ..Default::default() }; let c = Cfg { song: true, lyrics: true, people: true, ..Default::default() };
        let f = facts(&c, &l, Hush::default(), now); assert_eq!((f.song.as_str(), f.artist.as_str(), f.lyric.as_str(), f.world.as_str(), f.people.len()), ("Night Drive", "Someone", "la", "Pug", 1)); assert_eq!(facts(&c, &l, Hush { names: true, spot: true, nudge: 0.0 }, now), Facts::default());
        l.media = crate::live::Media { title: "Video".into(), playing: true, at: Some(now), ..Default::default() }; assert_eq!(facts(&c, &l, Hush::default(), now).song, "Video"); l.media.playing = false; assert_eq!(facts(&c, &l, Hush::default(), now).song, "Night Drive");
    }
}
