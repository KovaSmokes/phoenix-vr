//! The real stage for vrkit.rs, on Valve's OpenVR library.
use crate::panel::{Pic, M};
use crate::vr::{f, Vr, P};
use crate::vrkit::*;
use crate::wrist::{card, Card, Pose, Sheet};
use std::ffi::{c_char, CString};
use std::time::Instant;
#[repr(C)] #[derive(Clone, Copy)]
struct Buttons { packet: u32, pressed: u64, touched: u64, axis: [[f32; 2]; 5] }
/// The working copy of the room setup, shown to everybody as a preview. It is never committed.
struct Room { setup: P, first: M, moved: bool }
unsafe fn role(sys: P, right: bool) -> u32 { let r: extern "system" fn(i32) -> u32 = f(sys, 18); r(if right { 2 } else { 1 }) }
/// What each axis of a controller is. That hardly ever changes, so SteamVR is only asked every two seconds.
#[derive(Default)]
pub struct Known { axes: [Option<(u32, Instant, [i32; 5])>; 2] }
/// Where everything is right now.
pub unsafe fn snap(v: &Vr, known: &mut Known) -> Snap {
    let mut p = [Pose { at: [[0.0; 4]; 3], speed: [0.0; 6], result: 0, valid: false, on: false }; 64]; let get: extern "system" fn(i32, f32, *mut Pose, u32) = f(v.sys, 12); get(1, 0.0, p.as_mut_ptr(), 64);
    let pose = |d: u32| p.get(d as usize).filter(|p| p.valid && p.on).copied(); let state: extern "system" fn(u32, *mut Buttons, u32) -> bool = f(v.sys, 37); let axis: extern "system" fn(u32, i32, *mut i32) -> i32 = f(v.sys, 24);
    let mut hand = |right: bool| { let d = role(v.sys, right); let Some(q) = pose(d) else { return Hand::default() }; let mut b = Buttons { packet: 0, pressed: 0, touched: 0, axis: [[0.0; 2]; 5] }; let ok = state(d, &mut b, std::mem::size_of::<Buttons>() as u32); if !ok { b.pressed = 0; b.touched = 0; b.axis = [[0.0; 2]; 5]; }
        // What each axis is differs per controller: 1 is a pad, 2 a stick, 3 a trigger. The first trigger is the trigger, the next one the grip.
        let mut h = Hand { at: Some(q.at), speed: [q.speed[0], q.speed[1], q.speed[2]], pressed: b.pressed, touched: b.touched, ..Default::default() }; let mut n = 0; let mut sticks = 0;
        let k = &mut known.axes[right as usize]; if !k.is_some_and(|k| k.0 == d && k.1.elapsed().as_secs() < 2) { let mut e = 0; *k = Some((d, Instant::now(), std::array::from_fn(|i| axis(d, 3002 + i as i32, &mut e)))); }
        for (i, a) in k.unwrap().2.into_iter().enumerate() { match a { 1 if sticks == 0 => h.stick = b.axis[i], 2 => { h.stick = b.axis[i]; sticks += 1; } 3 => { if n == 0 { h.trigger = b.axis[i][0]; } else if n == 1 { h.grip = b.axis[i][0]; } n += 1; } _ => {} } } h };
    let dash = v.over.map(|o| { let g: extern "system" fn() -> bool = f(o, 70); g() }).unwrap_or(false); let head = pose(0);
    Snap { now: Instant::now(), head: head.map(|h| h.at), head_speed: head.map(|h| [h.speed[0], h.speed[1], h.speed[2]]).unwrap_or_default(), left: hand(false), right: hand(true), dash }
}
pub struct Real { sys: P, over: P, card: Option<Card>, sheets: Vec<(String, Sheet, Option<(Spot, M, f32, u32)>, f32)>, room: Option<Room> }
impl Real {
    pub unsafe fn new(v: &Vr) -> Option<Real> { Some(Real { sys: v.sys, over: v.over?, card: card(v), sheets: vec![], room: v.face("IVRChaperoneSetup_007").ok().map(|setup| Room { setup, first: still(), moved: false }) }) }
    unsafe fn role(&self, right: bool) -> u32 { role(self.sys, right) }
    unsafe fn add(&mut self, key: &str, s: Sheet) -> usize { self.sheets.push((key.into(), s, None, 1.0)); self.sheets.len() - 1 }
}
impl Drop for Real { fn drop(&mut self) { self.reset_room(); for s in &self.sheets { unsafe { let d: extern "system" fn(u64) -> i32 = f(self.over, 3); d(s.1.id); } } } }
impl Stage for Real {
    fn sheet(&mut self, key: &str, name: &str, order: u32) -> Option<usize> {
        if let Some(i) = self.sheets.iter().position(|s| s.0 == key) { return Some(i); }
        let (k, n) = (CString::new(format!("kova.phoenixvr.x.{key}")).ok()?, CString::new(name).ok()?);
        unsafe { match Sheet::new(self.over, k.as_bytes_with_nul(), n.as_bytes_with_nul(), order) { Ok(s) => Some(self.add(key, s)), Err(e) => { crate::log::write(&format!("{key}: {e}")); None } } }
    }
    fn dashboard(&mut self, key: &str, name: &str, icon: &Pic) -> Option<usize> {
        if let Some(i) = self.sheets.iter().position(|s| s.0 == key) { return Some(i); }
        let (k, n) = (CString::new(format!("kova.phoenixvr.x.{key}")).ok()?, CString::new(name).ok()?); let (mut main, mut thumb) = (0u64, 0u64);
        unsafe {
            let make: extern "system" fn(*const c_char, *const c_char, *mut u64, *mut u64) -> i32 = f(self.over, 69); let e = make(k.as_ptr(), n.as_ptr(), &mut main, &mut thumb); if e != 0 { crate::log::write(&format!("{key}: no dashboard page ({e})")); return None; }
            let wide: extern "system" fn(u64, f32) -> i32 = f(self.over, 22); wide(main, 2.2); let mut t = Sheet::from(self.over, thumb); t.paint(None, icon); Some(self.add(key, Sheet::from(self.over, main)))
        }
    }
    fn paint(&mut self, i: usize, p: &Pic) { if let Some(s) = self.sheets.get_mut(i) { unsafe { s.1.paint(self.card.as_ref(), p); } } }
    fn put(&mut self, i: usize, on: Spot, at: &M, meters: f32) {
        // A hand can become another device, when a controller wakes up or they are swapped.
        let dev = unsafe { match on { Spot::Left => self.role(false), Spot::Right => self.role(true), Spot::Head => 0, Spot::Room => 64 } };
        let new = Some((on, *at, meters, dev)); if self.sheets.get(i).map(|s| s.2 == new).unwrap_or(true) { return; }
        unsafe {
            let id = self.sheets[i].1.id; if on != Spot::Room { if dev >= 64 { return; } self.sheets[i].1.put(dev, at, meters); } else { let w: extern "system" fn(u64, f32) -> i32 = f(self.over, 22); w(id, meters); let t: extern "system" fn(u64, i32, *const M) -> i32 = f(self.over, 33); t(id, 1, at); }
        }
        self.sheets[i].2 = new;
    }
    fn alpha(&mut self, i: usize, a: f32) { if let Some(s) = self.sheets.get_mut(i) { if (s.3 - a).abs() > 0.005 { s.3 = a; unsafe { let g: extern "system" fn(u64, f32) -> i32 = f(self.over, 16); g(s.1.id, a.clamp(0.0, 1.0)); } } } }
    fn show(&mut self, i: usize, on: bool) { if let Some(s) = self.sheets.get_mut(i) { unsafe { s.1.show(on); } if !on { s.2 = None; } } }
    fn remove(&mut self, i: usize) { if let Some(s) = self.sheets.get_mut(i) { unsafe { let d: extern "system" fn(u64) -> i32 = f(self.over, 3); d(s.1.id); } s.0.clear(); s.1 = Sheet::from(self.over, 0); s.2 = None; } }
    fn mouse(&mut self, i: usize, w: f32, h: f32) { if let Some(s) = self.sheets.get(i) { unsafe { let m: extern "system" fn(u64, i32) -> i32 = f(self.over, 51); m(s.1.id, 1); let z: extern "system" fn(u64, *const [f32; 2]) -> i32 = f(self.over, 53); z(s.1.id, &[w, h]); let g: extern "system" fn(u64, u32, bool) -> i32 = f(self.over, 11); g(s.1.id, 131072, true); } } }
    fn events(&mut self, i: usize) -> Vec<Mouse> {
        let Some(s) = self.sheets.get(i) else { return vec![] }; let mut out = vec![];
        unsafe {
            let poll: extern "system" fn(u64, *mut u64, u32) -> bool = f(self.over, 49); let size: extern "system" fn(u64, *mut [f32; 2]) -> i32 = f(self.over, 52); let mut z = [1.0f32; 2]; size(s.1.id, &mut z);
            let mut e = [0u64; 16];
            for _ in 0..64 { if !poll(s.1.id, e.as_mut_ptr(), 64) { break; } let (x, y) = (f32::from_bits(e[2] as u32), f32::from_bits((e[2] >> 32) as u32)); match e[0] as u32 { 300 => out.push(Mouse::Move(x, z[1] - y)), 301 => out.push(Mouse::Down(x, z[1] - y)), 302 => out.push(Mouse::Up(x, z[1] - y)), 305 | 309 => out.push(Mouse::Scroll(y)), _ => {} } }
        }
        out
    }
    fn in_view(&self, i: usize) -> bool { self.sheets.get(i).map(|s| unsafe { let a: extern "system" fn(u64) -> bool = f(self.over, 71); let d: extern "system" fn() -> bool = f(self.over, 70); d() && a(s.1.id) }).unwrap_or(false) }
    fn buzz(&mut self, right: bool, micros: u16) { unsafe { let d = self.role(right); if d < 64 { let b: extern "system" fn(u32, u32, u16) = f(self.sys, 39); b(d, 0, micros.min(3999)); } } }
    fn raw(&self) -> [Option<M>; 3] { unsafe { let mut p = [Pose { at: [[0.0; 4]; 3], speed: [0.0; 6], result: 0, valid: false, on: false }; 64]; let get: extern "system" fn(i32, f32, *mut Pose, u32) = f(self.sys, 12); get(2, 0.0, p.as_mut_ptr(), 64); [0, self.role(false), self.role(true)].map(|d| p.get(d as usize).filter(|p| p.valid && p.on).map(|p| p.at)) } }
    // Asked again each time, in case the person did their room setup in between.
    fn room(&self) -> Option<M> { let r = self.room.as_ref()?; unsafe { if !r.moved { let v: extern "system" fn() = f(r.setup, 1); v(); } let g: extern "system" fn(*mut M) -> bool = f(r.setup, 7); let mut m = still(); if g(&mut m) { Some(m) } else { None } } }
    fn set_room(&mut self, m: &M) {
        let now = self.room(); let Some(r) = self.room.as_mut() else { return };
        unsafe { if !r.moved { let v: extern "system" fn() = f(r.setup, 1); v(); r.first = now.unwrap_or(still()); r.moved = true; } let g: extern "system" fn(*const M) = f(r.setup, 12); g(m); let p: extern "system" fn() = f(r.setup, 18); p(); }
    }
    fn reset_room(&mut self) { if let Some(r) = self.room.as_mut().filter(|r| r.moved) { unsafe { let g: extern "system" fn(*const M) = f(r.setup, 12); g(&r.first); let p: extern "system" fn() = f(r.setup, 18); p(); let v: extern "system" fn() = f(r.setup, 1); v(); let h: extern "system" fn() = f(r.setup, 19); h(); } r.moved = false; } }
}
