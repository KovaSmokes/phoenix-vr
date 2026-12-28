//! Puts the Puffco panel on a wrist in SteamVR and follows the other controller's tip. What it shows and what a touch means are in panel.rs.
use crate::engine::Shared;
use crate::panel::{self, Id, Mem, Order, Paint, Pic, Said, Touch, M};
use crate::vr::{f, Vr, P};
use std::ffi::{c_char, c_void};
use std::time::{Duration, Instant};
use windows::core::Interface;
use windows::Win32::Graphics::{Direct3D::*, Direct3D11::*, Dxgi::{Common::*, CreateDXGIFactory1, IDXGIAdapter, IDXGIFactory1}};
#[repr(C)] #[derive(Clone, Copy)]
pub struct Pose { pub at: M, pub speed: [f32; 6], pub result: i32, pub valid: bool, pub on: bool }
#[repr(C)]
struct Texture { handle: *mut c_void, kind: i32, space: i32 }
pub struct Card { dev: ID3D11Device, ctx: ID3D11DeviceContext }
/// One flat picture in VR.
pub struct Sheet { over: P, pub id: u64, tex: Option<(ID3D11Texture2D, usize, usize)>, shown: bool, told: bool }
impl Sheet {
    /// One that already exists.
    pub fn from(over: P, id: u64) -> Sheet { Sheet { over, id, tex: None, shown: false, told: false } }
    pub unsafe fn new(over: P, key: &[u8], name: &[u8], order: u32) -> Result<Sheet, String> {
        let (mut id, mut e) = (0u64, -1); let find: extern "system" fn(*const c_char, *mut u64) -> i32 = f(over, 0); let make: extern "system" fn(*const c_char, *const c_char, *mut u64) -> i32 = f(over, 1);
        if find(key.as_ptr() as _, &mut id) != 0 { e = make(key.as_ptr() as _, name.as_ptr() as _, &mut id); if e != 0 { return Err(format!("could not make it ({e})")); } } let _ = e;
        let sort: extern "system" fn(u64, u32) -> i32 = f(over, 20); sort(id, order); Ok(Sheet { over, id, tex: None, shown: false, told: false })
    }
    pub unsafe fn paint(&mut self, card: Option<&Card>, c: &Pic) {
        let e = match card {
            Some(k) => {
                if self.tex.as_ref().map(|t| (t.1, t.2)) != Some((c.w, c.h)) {
                    let d = D3D11_TEXTURE2D_DESC { Width: c.w as u32, Height: c.h as u32, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_R8G8B8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32, CPUAccessFlags: 0, MiscFlags: D3D11_RESOURCE_MISC_SHARED.0 as u32 };
                    let mut t = None; if let Err(e) = k.dev.CreateTexture2D(&d, None, Some(&mut t)) { if !self.told { self.told = true; crate::log::write(&format!("wrist panel: no picture: {e}")); } return; } self.tex = t.map(|t| (t, c.w, c.h));
                }
                let Some(t) = &self.tex else { return }; k.ctx.UpdateSubresource(&t.0, 0, None, c.px.as_ptr() as _, (c.w * 4) as u32, 0); k.ctx.Flush();
                let set: extern "system" fn(u64, *const Texture) -> i32 = f(self.over, 61); set(self.id, &Texture { handle: t.0.as_raw(), kind: 0, space: 0 })
            }
            None => { let raw: extern "system" fn(u64, *const u8, u32, u32, u32) -> i32 = f(self.over, 63); raw(self.id, c.px.as_ptr(), c.w as u32, c.h as u32, 4) }
        };
        if e != 0 && !self.told { self.told = true; crate::log::write(&format!("wrist panel: SteamVR would not take the picture ({e})")); }
    }
    pub unsafe fn put(&self, hand: u32, at: &M, meters: f32) { let w: extern "system" fn(u64, f32) -> i32 = f(self.over, 22); w(self.id, meters); let t: extern "system" fn(u64, u32, *const M) -> i32 = f(self.over, 35); t(self.id, hand, at); }
    pub unsafe fn show(&mut self, on: bool) { if on == self.shown { return; } let g: extern "system" fn(u64) -> i32 = f(self.over, if on { 43 } else { 44 }); if g(self.id) == 0 { self.shown = on; } }
}
/// The tag and the open panel are two pictures that never change size, so SteamVR has nothing to set up again when it opens or folds.
pub struct Wrist { tag: Sheet, panel: Sheet, mark: Sheet, count: (u32, u32, Duration, Instant), spot: Option<M>, tag_drawn: Option<(String, bool, Paint)>, card: Option<Card>, touch: Touch, drawn: Option<(panel::View, Option<Id>, u32, Paint)>, marked: Option<Paint>, put: Option<(u32, M, f32)>, buzz: (u8, u32), mem: Mem, /// Trouble the Peak reported, shown for a few seconds.
    note: u32, bad: Option<(String, Instant)> }
impl Drop for Wrist { fn drop(&mut self) { for s in [&self.tag, &self.panel, &self.mark] { unsafe { let d: extern "system" fn(u64) -> i32 = f(s.over, 3); d(s.id); } } } }
/// SteamVR takes pictures from the graphics card the headset is on.
pub unsafe fn card(v: &Vr) -> Option<Card> {
    let which: extern "system" fn(*mut i32) = f(v.sys, 8); let mut n = -1; which(&mut n);
    let a: Option<IDXGIAdapter> = CreateDXGIFactory1::<IDXGIFactory1>().ok().and_then(|x| x.EnumAdapters(n.max(0) as u32).ok()); let (mut d, mut c) = (None, None);
    let r = D3D11CreateDevice(a.as_ref(), if a.is_some() { D3D_DRIVER_TYPE_UNKNOWN } else { D3D_DRIVER_TYPE_HARDWARE }, Default::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d), None, Some(&mut c));
    if let Err(e) = &r { crate::log::write(&format!("wrist panel: using plain pictures: {e}")); } Some(Card { dev: d?, ctx: c? })
}
impl Wrist {
    pub unsafe fn new(v: &Vr) -> Result<Wrist, String> {
        let o = v.over.ok_or("this SteamVR cannot show it")?; let tag = Sheet::new(o, b"kova.phoenixvr.tag\0", b"Phoenix VR tag\0", 9)?; let panel = Sheet::new(o, b"kova.phoenixvr.puffco\0", b"Phoenix VR Puffco\0", 10)?; let mark = Sheet::new(o, b"kova.phoenixvr.touch\0", b"Phoenix VR touch point\0", 11)?;
        Ok(Wrist { tag, panel, mark, count: (0, 0, Duration::ZERO, Instant::now()), spot: None, tag_drawn: None, card: card(v), touch: Touch::default(), drawn: None, marked: None, put: None, buzz: (0, 0), mem: Mem::default(), note: u32::MAX, bad: None })
    }
    /// One look at the hands. Says how long to wait until the next one: often only while the other hand is right there.
    pub unsafe fn tick(&mut self, v: &Vr, sh: &Shared) -> u64 {
        let began = Instant::now(); let w = self.look(v, sh); self.count.0 += 1; self.count.2 = self.count.2.max(began.elapsed());
        if self.count.3.elapsed() > Duration::from_secs(60) { let f = sh.live.lock().unwrap().fps; crate::log::write(&format!("wrist panel, last minute: {} looks, {} pictures, longest {:.1} ms, game {}", self.count.0, self.count.1, self.count.2.as_secs_f32() * 1000.0, f.map(|f| format!("{} of {} fps, {} dropped", f.0, f.2, f.1)).unwrap_or("not running".into()))); self.count = (0, 0, Duration::ZERO, Instant::now()); } w
    }
    unsafe fn look(&mut self, v: &Vr, sh: &Shared) -> u64 {
        let now = Instant::now(); let (set, setup, paint) = { let s = sh.settings.lock().unwrap(); let c = |h: &str, d| panel::rgb(h).unwrap_or(d); (s.peak.wrist.clone(), (s.peak.adult, !s.peak.nick.trim().is_empty()), Paint { back: c(&s.theme.bg, [23, 24, 27]), ink: c(&s.theme.text, [237, 237, 240]), accent: c(&s.theme.accent, [201, 184, 255]) }) };
        let role: extern "system" fn(i32) -> u32 = f(v.sys, 18); let (hand, other) = if set.right { (role(2), role(1)) } else { (role(1), role(2)) };
        let mut p = [Pose { at: [[0.0; 4]; 3], speed: [0.0; 6], result: 0, valid: false, on: false }; 64]; let get: extern "system" fn(i32, f32, *mut Pose, u32) = f(v.sys, 12); get(1, 0.0, p.as_mut_ptr(), 64);
        let pose = |d: u32| p.get(d as usize).filter(|p| p.valid && p.on).map(|p| p.at); let (Some(wrist), Some(head)) = (pose(hand), pose(0)) else { self.tag.show(false); self.panel.show(false); self.mark.show(false); self.touch.fold(); sh.live.lock().unwrap().peak.wrist = "controller"; return 250; };
        let place = panel::watch(&set); let there = panel::mul(&wrist, &place); let eyes = [head[0][3], head[1][3], head[2][3]]; let seen = panel::facing(&there, eyes) > if self.panel.shown || self.tag.shown { 0.15 } else { 0.3 };
        // Out of sight there is nothing to draw or touch, only the arm to watch for.
        if !seen { self.tag.show(false); self.panel.show(false); self.mark.show(false); self.buzz.0 = 0; let v = panel::View { hot: self.mem.hot(), ..Default::default() }; self.touch.step(&v, None, now); sh.live.lock().unwrap().peak.wrist = "on"; return 100; }
        let mut k = { let mut l = sh.live.lock().unwrap(); l.peak.wrist = "on"; if l.peak.note.0 != self.note { if self.note != u32::MAX && !l.peak.note.1 { self.bad = Some((l.peak.note.2.clone(), now)); panel::undo(&mut self.mem); } self.note = l.peak.note.0; } panel::facts(&l.peak, &l.party, setup.0 && (setup.1 || !l.party.called.is_empty()), &mut self.mem, now) };
        if let Some((t, at)) = &self.bad { if now.duration_since(*at) < Duration::from_secs(5) { k.trouble = t.clone(); } else { self.bad = None; } }
        let view = panel::view(&k, &self.mem); let big = set.wide / 100.0; let size = |open: bool| if open { ((panel::W, panel::H), big) } else { (panel::TAG, big * panel::TAG.0 / panel::W) };
        let (units, meters) = size(self.touch.open); let reach = [0.0, 0.0, -set.reach / 100.0]; let tip = pose(other).map(|o| panel::tip(&there, panel::point(&o, reach), meters, units));
        if let Some(s) = self.touch.step(&view, tip, now) {
            self.buzz = (match s { Said::Near(_) => 1, Said::Did(Id::Heat | Id::In) => 8, _ => 3 }, other);
            if let Said::Did(id) = s {
                crate::log::write(&format!("wrist panel: {id:?}")); let o = { let l = sh.live.lock().unwrap(); panel::press(id, &k, &mut self.mem, &l.peak, now) };
                for o in o { match o { Order::Peak(d) => { if let Some(t) = sh.peak.lock().unwrap().as_ref() { let _ = t.send(d); } } Order::Party(a) => { if let Some(t) = sh.party.lock().unwrap().as_ref() { let _ = t.send(a); } } } }
            }
        }
        if self.buzz.0 > 0 { self.buzz.0 -= 1; let b: extern "system" fn(u32, u32, u16) = f(v.sys, 39); b(self.buzz.1, 0, 3000); }
        let open = self.touch.open; let held = (self.touch.held(now) * 16.0) as u32;
        // A picture is only made when something on it is different.
        if open { let look = (view, self.touch.over, held, paint); if self.drawn.as_ref() != Some(&look) { let pic = sh.live.lock().unwrap().peak.pic.clone(); let c = panel::draw_with(&look.0, &self.touch, &paint, now, pic.as_ref().map(|p| &*p.1)); self.panel.paint(self.card.as_ref(), &c); self.count.1 += 1; self.drawn = Some(look); } }
        else { let look = (view.tag.clone(), view.hot, paint); if self.tag_drawn.as_ref() != Some(&look) { let c = panel::draw(&view, &self.touch, &paint, now); self.tag.paint(self.card.as_ref(), &c); self.count.1 += 1; self.tag_drawn = Some(look); } }
        let put = (hand, place, big); if self.put != Some(put) { self.panel.put(hand, &place, size(true).1); self.tag.put(hand, &place, size(false).1); self.put = Some(put); self.spot = None; } self.panel.show(open); self.tag.show(!open);
        // The mark only shows up close to the panel, so it is not in the way the rest of the time.
        let near = tip.map(|t| t.z > -0.06 && t.z < 0.12 && t.x > -150.0 && t.y > -150.0 && t.x < units.0 + 150.0 && t.y < units.1 + 150.0).unwrap_or(false);
        if near { if self.marked != Some(paint) { self.mark.paint(self.card.as_ref(), &panel::mark(&paint)); self.marked = Some(paint); }
            // It lies flat against the panel, right above the spot that would be touched.
            let t = tip.unwrap(); let u = meters / units.0; let spot = panel::mul(&place, &[[1.0, 0.0, 0.0, (t.x - units.0 / 2.0) * u], [0.0, 1.0, 0.0, (units.1 / 2.0 - t.y) * u], [0.0, 0.0, 1.0, t.z.max(0.0) + 0.002]]); if self.spot.map(|o| (0..3).any(|i| (o[i][3] - spot[i][3]).abs() > 0.0005)).unwrap_or(true) { self.mark.put(hand, &spot, 0.007); self.spot = Some(spot); } }
        self.mark.show(near); if near || self.buzz.0 > 0 { 11 } else { 40 }
    }
}
