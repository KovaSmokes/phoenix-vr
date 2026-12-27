//! What the areas may do in SteamVR, without knowing how. A guest gets a stage: flat pictures, hands, buzzes.
//! The real stage is in wrist.rs, and Fake is one for tests.
#![allow(dead_code)]
use crate::engine::Shared;
pub use crate::panel::{Pic, M};
use std::time::Instant;
pub const SYSTEM: u64 = 1; pub const MENU: u64 = 2; pub const GRIP: u64 = 4; pub const A: u64 = 1 << 7; pub const STICK: u64 = 1 << 32; pub const TRIGGER: u64 = 1 << 33;
#[derive(Clone, Copy, Default, Debug)]
pub struct Hand { /// Where it is in the room, in meters. Nothing when it is off.
    pub at: Option<M>, pub speed: [f32; 3], pub pressed: u64, pub touched: u64, pub stick: [f32; 2], pub trigger: f32, pub grip: f32 }
impl Hand { pub fn down(&self, b: u64) -> bool { self.pressed & b != 0 } }
/// One look at the room.
#[derive(Clone)]
pub struct Snap { pub now: Instant, pub head: Option<M>, pub head_speed: [f32; 3], pub left: Hand, pub right: Hand, /// The dashboard is open, so stay out of the way.
    pub dash: bool }
impl Snap { pub fn hand(&self, right: bool) -> &Hand { if right { &self.right } else { &self.left } } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot { Left, Right, Head, /// Fixed in the room.
    Room }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mouse { Move(f32, f32), Down(f32, f32), Up(f32, f32), Scroll(f32) }
pub trait Stage {
    /// A flat picture. The same key gives the same one again. order: higher is in front.
    fn sheet(&mut self, key: &str, name: &str, order: u32) -> Option<usize>;
    /// A page in the SteamVR dashboard with its own icon.
    fn dashboard(&mut self, key: &str, name: &str, icon: &Pic) -> Option<usize>;
    /// Keep one size per sheet: SteamVR sets a new size up from scratch.
    fn paint(&mut self, sheet: usize, p: &Pic);
    fn put(&mut self, sheet: usize, on: Spot, at: &M, meters: f32);
    fn alpha(&mut self, sheet: usize, a: f32);
    fn show(&mut self, sheet: usize, on: bool);
    /// Gone for good. Asking for the same key makes a new one.
    fn remove(&mut self, _sheet: usize) {}
    /// Pointer events on a sheet, in its own pixels from the top left. Only after mouse() was asked for.
    fn mouse(&mut self, sheet: usize, w: f32, h: f32);
    fn events(&mut self, sheet: usize) -> Vec<Mouse>;
    /// True while this dashboard page is the one in view.
    fn in_view(&self, sheet: usize) -> bool;
    fn buzz(&mut self, right: bool, micros: u16);
    /// The head, left and right hand in the headset's own space, which stays put when the room is moved.
    fn raw(&self) -> [Option<M>; 3] { [None; 3] }
    /// Where the room's middle is, and moving it. Only for this session: nothing is written to the person's room setup.
    fn room(&self) -> Option<M>;
    fn set_room(&mut self, m: &M);
    fn reset_room(&mut self);
}
pub trait Guest {
    fn name(&self) -> &'static str;
    /// Asked about twice a second. Take the settings lock only for a moment.
    fn wants(&self, sh: &Shared) -> bool;
    /// One turn. Says in how many milliseconds it wants the next one, 11 at the least.
    fn tick(&mut self, k: &mut dyn Stage, s: &Snap, sh: &Shared) -> u64;
    /// SteamVR is going away, or nobody wants this any more.
    fn leave(&mut self, _k: &mut dyn Stage, _sh: &Shared) {}
}
pub fn guests() -> Vec<Box<dyn Guest>> { [crate::watch::guest(), crate::alert::guest(), crate::glide::guest(), crate::pose::guest(), crate::body::guest(), crate::overlay::guest()].into_iter().flatten().collect() }
/// Everyone in SteamVR at the moment.
pub struct Party { list: Vec<(Box<dyn Guest>, bool, Instant)>, asked: Option<Instant> }
impl Party {
    pub fn new() -> Party { Party { list: guests().into_iter().map(|g| (g, false, Instant::now())).collect(), asked: None } }
    /// Whether anybody wants SteamVR to show something.
    pub fn wants(&mut self, sh: &Shared) -> bool { self.list.iter().any(|g| g.0.wants(sh)) }
    pub fn tick(&mut self, k: &mut dyn Stage, look: &mut dyn FnMut() -> Snap, sh: &Shared) -> u64 {
        let now = Instant::now(); let ask = self.asked.map(|t| now.duration_since(t).as_millis() > 500).unwrap_or(true); if ask { self.asked = Some(now); }
        let mut snap: Option<Snap> = None; let mut next = 200u64;
        for (g, on, due) in &mut self.list {
            if ask { let w = g.wants(sh); if *on && !w { g.leave(k, sh); } if w && !*on { *due = now; } *on = w; }
            if !*on { continue; }
            if *due <= now { let s = snap.get_or_insert_with(|| look()); let ms = g.tick(k, s, sh).clamp(11, 1000); *due = now + std::time::Duration::from_millis(ms); }
            next = next.min(due.saturating_duration_since(Instant::now()).as_millis() as u64);
        }
        next.max(5)
    }
    pub fn leave(&mut self, k: &mut dyn Stage, sh: &Shared) { for (g, on, _) in &mut self.list { if *on { g.leave(k, sh); *on = false; } } self.asked = None; }
}
pub fn still() -> M { [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]] }
#[cfg(test)]
pub fn snap() -> Snap { Snap { now: Instant::now(), head: Some([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 1.7], [0.0, 0.0, 1.0, 0.0]]), head_speed: [0.0; 3], left: Hand { at: Some(still()), ..Default::default() }, right: Hand { at: Some(still()), ..Default::default() }, dash: false } }
/// Remembers what was asked of it.
#[cfg(test)]
#[derive(Default)]
pub struct Fake { pub sheets: Vec<(String, bool, usize, Option<(Spot, M, f32)>, f32)>, pub buzzes: Vec<bool>, pub room: Option<M>, pub mouse: Vec<Mouse>, pub raw: [Option<M>; 3] }
#[cfg(test)]
impl Stage for Fake {
    fn sheet(&mut self, key: &str, _: &str, _: u32) -> Option<usize> { Some(self.sheets.iter().position(|s| s.0 == key).unwrap_or_else(|| { self.sheets.push((key.into(), false, 0, None, 1.0)); self.sheets.len() - 1 })) }
    fn dashboard(&mut self, key: &str, name: &str, _: &Pic) -> Option<usize> { self.sheet(key, name, 0) }
    fn paint(&mut self, i: usize, _: &Pic) { self.sheets[i].2 += 1; }
    fn put(&mut self, i: usize, on: Spot, at: &M, m: f32) { self.sheets[i].3 = Some((on, *at, m)); }
    fn alpha(&mut self, i: usize, a: f32) { self.sheets[i].4 = a; }
    fn show(&mut self, i: usize, on: bool) { self.sheets[i].1 = on; }
    fn remove(&mut self, i: usize) { self.sheets[i].0.clear(); self.sheets[i].1 = false; }
    fn mouse(&mut self, _: usize, _: f32, _: f32) {}
    fn events(&mut self, _: usize) -> Vec<Mouse> { std::mem::take(&mut self.mouse) }
    fn in_view(&self, _: usize) -> bool { true }
    fn buzz(&mut self, r: bool, _: u16) { self.buzzes.push(r); }
    fn raw(&self) -> [Option<M>; 3] { self.raw }
    fn room(&self) -> Option<M> { Some(self.room.unwrap_or(still())) }
    fn set_room(&mut self, m: &M) { self.room = Some(*m); }
    fn reset_room(&mut self) { self.room = None; }
}
