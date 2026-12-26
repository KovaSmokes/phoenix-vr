//! Moving and turning yourself by pulling the room, and the fly button.
//! The room is only moved for this session. Where it was is kept on disk while it is away, so it also comes back after a crash.
#![allow(dead_code)]
use crate::engine::Shared;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { pub on: bool, /// grip, trigger, stick or a.
    pub button: String, /// How far you go for each meter your hand moves.
    pub strength: f64, /// Seconds to hold before it starts.
    pub hold: f64, pub both: bool, pub lock_x: bool, pub lock_y: bool, pub lock_z: bool, pub fall: bool, pub gravity: f64, pub turn: bool, /// Degrees for each turn. 0 follows the hands.
    pub snap: u32, /// Two quick presses put you back: off, stick, a, menu, grip or trigger.
    pub back: String,
    pub fly_on: bool, pub fly_name: String, pub fly_yes: i32, pub fly_no: i32, /// press or hold.
    pub fly_mode: String, pub fly_right: bool, pub fly_button: String }
const NAME: &str = "Go/VRCEmote";
impl Default for Cfg { fn default() -> Self { Cfg { on: false, button: "grip".into(), strength: 1.0, hold: 0.0, both: false, lock_x: false, lock_y: false, lock_z: false, fall: false, gravity: 9.81, turn: false, snap: 0, back: "off".into(), fly_on: false, fly_name: NAME.into(), fly_yes: 123, fly_no: 0, fly_mode: "press".into(), fly_right: true, fly_button: "stick".into() } } }
impl Cfg { pub fn fix(&mut self) {
    let pick = |t: &mut String, of: &[&str]| if !of.contains(&t.as_str()) { *t = of[0].into(); };
    pick(&mut self.button, &["grip", "trigger", "stick", "a"]); pick(&mut self.back, &["off", "stick", "a", "menu", "grip", "trigger"]); pick(&mut self.fly_mode, &["press", "hold"]); pick(&mut self.fly_button, &["stick", "a", "grip", "trigger", "menu"]);
    // Pulling twice quickly must not put you back by accident.
    if self.back == self.button { self.back = "off".into(); }
    let num = |n: &mut f64, lo: f64, hi: f64, usual: f64| *n = if n.is_finite() { n.clamp(lo, hi) } else { usual };
    num(&mut self.strength, 0.5, 5.0, 1.0); num(&mut self.hold, 0.0, 1.0, 0.0); num(&mut self.gravity, 1.0, 20.0, 9.81);
    if ![0, 15, 30, 45, 90].contains(&self.snap) { self.snap = 0; }
    self.fly_yes = self.fly_yes.clamp(0, 255); self.fly_no = self.fly_no.clamp(0, 255);
    // The letters an address may not have.
    let n: String = self.fly_name.trim().trim_start_matches("/avatar/parameters/").chars().filter(|c| !c.is_control() && !"#*,?[]{}".contains(*c)).collect(); let n = crate::compose::clip(n.trim_matches('/'), 64); self.fly_name = if n.is_empty() { NAME.into() } else { n };
} }
#[derive(Default, Clone, PartialEq)]
pub struct State { /// "" off, steamvr, ready, moving, room (SteamVR gave no room), save (it could not be kept on disk).
    pub state: &'static str, pub moved: bool, /// Meters from where you started, to the side and up.
    pub far: f32, pub up: f32, pub flying: bool, /// Put back after the last run ended badly.
    pub rescued: bool }
pub fn json(t: &State, _: &Cfg) -> Value { j!({"state": t.state, "moved": t.moved, "far": (t.far * 10.0).round() / 10.0, "up": (t.up * 10.0).round() / 10.0, "flying": t.flying, "rescued": t.rescued}) }
/// "back" puts you where you started, "fly" {on} flips the fly switch. Off is always sent, even when it was not on.
#[cfg(not(feature = "quest"))]
pub fn command(_: &Shared, what: &str, v: &Value) { use std::sync::atomic::Ordering::SeqCst; match what { "back" => link().home.store(true, SeqCst), "fly" => { link().fly(v["on"] == true); } _ => {} } }
#[cfg(feature = "quest")]
pub fn command(_: &Shared, _: &str, _: &Value) {}
#[cfg(feature = "quest")]
pub fn run(_: Shared) {}
#[cfg(not(feature = "quest"))]
#[allow(unused_imports)] pub use room::{bye, guest, lift, link, run};
#[cfg(not(feature = "quest"))]
mod room {
    use super::*;
    use crate::panel::{mul, point, seen};
    use crate::vrkit::{Guest, Hand, Snap, Stage, A, GRIP, M, MENU, STICK, TRIGGER};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
    use std::sync::mpsc::{channel, Sender};
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    /// Nobody moves faster than this, in meters and degrees a second.
    const TOP: f32 = 6.0; const SPIN: f32 = 120.0;
    /// And nobody gets further away than this.
    const FAR: f32 = 60.0;
    /// How long the fly button is held.
    const HOLD: Duration = Duration::from_millis(400);
    pub enum Msg { Save(M), Clear, Fly(bool) }
    /// What the VR thread and the rest of the program tell each other. The VR thread never waits for the disk or the network.
    pub struct Link { tx: Mutex<Option<Sender<Msg>>>, /// The room that is safely on disk.
        saved: Mutex<Option<M>>, failed: AtomicBool, stop: AtomicBool, pub home: AtomicBool, moved: AtomicBool, flying: AtomicBool, now: Mutex<State>, /// The name and off value that were used to start flying.
        used: Mutex<Option<(String, i32)>>, file: PathBuf }
    impl Link {
        pub fn new(file: PathBuf) -> Link { Link { tx: Mutex::new(None), saved: Mutex::new(None), failed: AtomicBool::new(false), stop: AtomicBool::new(false), home: AtomicBool::new(false), moved: AtomicBool::new(false), flying: AtomicBool::new(false), now: Mutex::new(State::default()), used: Mutex::new(None), file } }
        fn tell(&self, m: Msg) { if let Some(t) = self.tx.lock().unwrap().as_ref() { let _ = t.send(m); } }
        pub fn fly(&self, on: bool) { self.flying.store(on, SeqCst); self.tell(Msg::Fly(on)); }
    }
    pub fn link() -> &'static Link { static L: OnceLock<Link> = OnceLock::new(); L.get_or_init(|| Link::new(crate::log::dir().join("glide-room.json"))) }
    /// How high above the real floor you are at the moment, so posture is not fooled.
    pub fn lift() -> f32 { link().now.lock().unwrap().up }
    /// Straight, and not somewhere impossible.
    fn sane(m: &M) -> bool { m.iter().flatten().all(|x| x.is_finite()) && (0..3).all(|i| m[i][3].abs() < 1000.0 && ((0..3).map(|k| m[k][i] * m[k][i]).sum::<f32>() - 1.0).abs() < 0.05) }
    fn write(p: &Path, m: &M) -> std::io::Result<()> { use std::io::Write; let t = p.with_extension("tmp"); { let mut f = std::fs::File::create(&t)?; f.write_all(j!({"room": m}).to_string().as_bytes())?; f.sync_all()?; } std::fs::rename(t, p) }
    fn kept(p: &Path) -> Option<M> { if std::fs::metadata(p).ok()?.len() > 4096 { return None; } let v: Value = serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()?; serde_json::from_value::<M>(v["room"].clone()).ok().filter(sane) }
    fn send(sh: &Shared, l: &Link, on: bool) {
        let (h, p, c) = { let s = sh.settings.lock().unwrap(); (s.osc_host.clone(), s.osc_port, s.x.glide.clone()) }; let mut used = l.used.lock().unwrap();
        // Off goes to the same name that was switched on, even when the name was changed in between.
        let to = |n: &str, v: i32| sh.osc.send(&h, p, &format!("/avatar/parameters/{n}"), &[crate::osc::Arg::Int(v)]);
        if on { to(&c.fly_name, c.fly_yes); *used = Some((c.fly_name, c.fly_no)); } else { let (n, v) = used.take().unwrap_or((c.fly_name, c.fly_no)); to(&n, v); }
    }
    /// The disk and the network, away from the VR thread.
    pub fn run(sh: Shared) { serve(sh, link()) }
    fn serve(sh: Shared, l: &'static Link) {
        let (tx, rx) = channel(); *l.tx.lock().unwrap() = Some(tx); let mut told = State::default();
        loop {
            match rx.recv_timeout(Duration::from_millis(250)) {
                Ok(Msg::Save(m)) => match write(&l.file, &m) { Ok(()) => { l.failed.store(false, SeqCst); *l.saved.lock().unwrap() = Some(m); } Err(e) => { if !l.failed.swap(true, SeqCst) { crate::log::write(&format!("glide: could not keep the room: {e}")); } } },
                Ok(Msg::Clear) => { let _ = std::fs::remove_file(&l.file); }
                Ok(Msg::Fly(on)) => send(&sh, l, on),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(_) => return,
            }
            let mut n = l.now.lock().unwrap().clone(); n.flying = l.flying.load(SeqCst);
            if n.state.is_empty() { let c = sh.settings.lock().unwrap().x.glide.clone(); if c.on || c.fly_on { n.state = "steamvr"; } }
            if n != told { told = n.clone(); sh.live.lock().unwrap().x.glide = n; }
        }
    }
    /// The app is closing: the room goes back first and flying ends. Waits a moment for the VR thread. Call it holding nothing.
    pub fn bye(sh: &Shared) { leave_all(sh, link()) }
    fn leave_all(sh: &Shared, l: &Link) {
        l.stop.store(true, SeqCst); let t = Instant::now();
        while l.moved.load(SeqCst) && t.elapsed() < Duration::from_millis(1200) { std::thread::sleep(Duration::from_millis(10)); }
        if l.moved.load(SeqCst) { crate::log::write("glide: the room could not be put back in time, trying again next time"); } else if l.saved.lock().unwrap().take().is_some() { let _ = std::fs::remove_file(&l.file); }
        if l.flying.swap(false, SeqCst) { send(sh, l, false); }
    }
    pub fn guest() -> Option<Box<dyn Guest>> { Some(Box::new(Glide::new(link()))) }
    /// Whether a button is held. One that is held lets go a little later than it took hold.
    fn held(h: &Hand, b: &str, was: bool) -> bool { let t = if was { 0.4 } else { 0.65 }; h.at.is_some() && match b { "grip" => h.down(GRIP) || h.grip > t, "trigger" => h.down(TRIGGER) || h.trigger > t, "stick" => h.down(STICK), "a" => h.down(A), "menu" => h.down(MENU), _ => false } }
    fn at(m: &M) -> [f32; 3] { [m[0][3], m[1][3], m[2][3]] }
    fn add(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] { std::array::from_fn(|i| a[i] + b[i] * k) }
    fn long(a: [f32; 3]) -> f32 { a.iter().map(|x| x * x).sum::<f32>().sqrt() }
    /// Turns the arrow only, without moving it.
    fn arrow(m: &M, v: [f32; 3]) -> [f32; 3] { std::array::from_fn(|i| (0..3).map(|k| m[i][k] * v[k]).sum()) }
    fn unarrow(m: &M, v: [f32; 3]) -> [f32; 3] { std::array::from_fn(|i| (0..3).map(|k| m[k][i] * v[k]).sum()) }
    /// Where the room was and is, in the headset's own space, which never moves.
    #[derive(Clone)]
    pub struct Way { pub first: M, pub now: M, /// Which way you looked when you took hold.
        face: f32, drop: f32, turned: f32, /// All turns together, so small errors never add up.
        yaw: f32 }
    impl Way {
        pub fn new(first: M) -> Way { Way { first, now: first, face: 0.0, drop: 0.0, turned: 0.0, yaw: 0.0 } }
        fn up(&self) -> [f32; 3] { arrow(&self.first, [0.0, 1.0, 0.0]) }
        pub fn lift(&self) -> f32 { let (u, d) = (self.up(), add(at(&self.first), at(&self.now), -1.0)); (0..3).map(|i| u[i] * d[i]).sum() }
        fn away(&self) -> f32 { long(add(at(&self.first), at(&self.now), -1.0)) }
        pub fn side(&self) -> f32 { let d = self.away(); (d * d - self.lift().powi(2)).max(0.0).sqrt() }
        fn shift(&mut self, d: [f32; 3]) { for i in 0..3 { self.now[i][3] += d[i]; } }
        pub fn hold(&mut self, head: Option<M>) { self.drop = 0.0; self.turned = 0.0; if let Some(h) = head { let f = unarrow(&self.now, [-h[0][2], -h[1][2], -h[2][2]]); self.face = f[0].atan2(-f[2]); } }
        /// The hand moved this far. The room goes with it, so you go the other way.
        pub fn pull(&mut self, d: [f32; 3], c: &Cfg, dt: f32) {
            let v = unarrow(&self.now, d); let (s, k) = self.face.sin_cos(); let (mut x, mut z) = (v[0] * k + v[2] * s, v[2] * k - v[0] * s); let mut y = v[1];
            if c.lock_x { x = 0.0; } if c.lock_y { y = 0.0; } if c.lock_z { z = 0.0; }
            let v = [x * k - z * s, y, x * s + z * k].map(|x| x * c.strength as f32); let n = long(v); let most = TOP * dt; let v = if n > most { v.map(|x| x * most / n) } else { v };
            let (was, before) = (self.now, self.away()); self.shift(arrow(&was, v)); if self.away() > FAR && self.away() > before { self.now = was; }
        }
        /// Turns the room around you, so you stay on your spot.
        fn spin(&mut self, a: f32, head: [f32; 3]) {
            let me = seen(&self.now, head); self.yaw = (self.yaw + a).rem_euclid(std::f32::consts::TAU); let (s, k) = self.yaw.sin_cos(); let t: M = [[k, 0.0, s, 0.0], [0.0, 1.0, 0.0, 0.0], [-s, 0.0, k, 0.0]];
            let r = mul(&self.first, &t); for i in 0..3 { for j in 0..3 { self.now[i][j] = r[i][j]; } } let there = point(&self.now, me); self.shift(add(head, there, -1.0));
        }
        /// The line between the hands turned by this much. True when it made a step.
        pub fn twist(&mut self, a: f32, head: [f32; 3], c: &Cfg, dt: f32) -> bool {
            if c.snap == 0 { let most = SPIN.to_radians() * dt; self.spin(a.clamp(-most, most), head); return false; }
            self.turned += a; let step = (c.snap as f32).to_radians(); let need = step.min(30f32.to_radians());
            if self.turned.abs() < need { return false; } let way = self.turned.signum(); self.turned = 0.0; self.spin(step * way, head); true
        }
        /// Back down to the floor. False once you stand on it.
        pub fn fall(&mut self, g: f32, dt: f32) -> bool {
            let l = self.lift(); if l.abs() < 0.002 { self.drop = 0.0; return false; }
            self.drop = (self.drop + g * dt).min(TOP); let d = (self.drop * dt).min(l.abs()) * l.signum(); let u = self.up(); self.shift(u.map(|x| x * d)); true
        }
        fn there(&self) -> bool { self.now == self.first }
    }
    /// How the line between the hands turned, seen from above.
    fn turn_of(a: ([f32; 3], [f32; 3]), b: ([f32; 3], [f32; 3])) -> f32 { let l = |p: ([f32; 3], [f32; 3])| (p.1[0] - p.0[0], p.1[2] - p.0[2]); let ((ax, az), (bx, bz)) = (l(a), l(b)); if ax.hypot(az) < 0.08 || bx.hypot(bz) < 0.08 { return 0.0; } (az * bx - ax * bz).atan2(ax * bx + az * bz) }
    /// The fly button. Says when flying should begin or end.
    #[derive(Default)]
    struct Fly { since: Option<Instant>, done: bool, was: bool }
    impl Fly { fn step(&mut self, down: bool, hold: bool, flying: bool, now: Instant) -> Option<bool> {
        let was = std::mem::replace(&mut self.was, down); if !down { self.since = None; self.done = false; return (hold && was && flying).then_some(false); }
        let t = *self.since.get_or_insert(now); if self.done || now.duration_since(t) < HOLD { return None; } self.done = true; let to = hold || !flying; (to != flying).then_some(to)
    } }
    pub struct Glide { l: &'static Link, c: Cfg, read: Option<Instant>, way: Option<Way>, down: [bool; 2], since: [Option<Instant>; 2], act: [bool; 2], /// The button has to be let go once before it counts again.
        free: bool, prev: Option<([Option<[f32; 3]>; 2], Instant)>, asked: Option<M>, buzz: [u8; 2], back: ([bool; 2], Option<Instant>), fly: Fly, /// A room from a run that ended without putting it back, and how often that was tried.
        owed: Option<M>, tries: u8, trouble: &'static str }
    impl Glide {
        pub fn new(l: &'static Link) -> Glide { Glide { l, c: Cfg::default(), read: None, way: None, down: [false; 2], since: [None; 2], act: [false; 2], free: true, prev: None, asked: None, buzz: [0; 2], back: ([false; 2], None), fly: Fly::default(), owed: kept(&l.file), tries: 0, trouble: "" } }
        /// Everything back to where it was, at once: sliding back would be worse for the stomach.
        fn home(&mut self, k: &mut dyn Stage) {
            self.act = [false; 2]; self.prev = None; self.free = false; let gone = self.way.take(); if gone.is_none() && self.asked.is_none() { return; }
            if gone.is_some() { k.reset_room(); } self.asked = None; *self.l.saved.lock().unwrap() = None; self.l.tell(Msg::Clear); self.l.moved.store(false, SeqCst);
        }
        /// After a crash the room may still be where it was dragged to.
        fn rescue(&mut self, k: &mut dyn Stage) {
            let Some(m) = self.owed else { return }; self.tries += 1;
            if k.room().is_none() { if self.tries > 20 { self.owed = None; } return; }
            k.set_room(&m); k.reset_room(); self.owed = None; self.l.tell(Msg::Clear); self.l.now.lock().unwrap().rescued = true; crate::log::write("glide: put the room back after the last run");
        }
        fn show(&self) {
            let w = self.way.as_ref(); let state = if !self.trouble.is_empty() { self.trouble } else if self.act != [false; 2] { "moving" } else { "ready" };
            let mut n = self.l.now.lock().unwrap(); n.state = state; n.moved = w.is_some(); n.far = w.map(|w| w.side()).unwrap_or(0.0); n.up = w.map(|w| w.lift()).unwrap_or(0.0);
        }
        /// The room as it is, once it is safe on disk. Until then nothing moves.
        fn begin(&mut self, k: &mut dyn Stage) -> bool {
            if self.way.is_some() { return true; }
            let first = match self.asked { Some(m) => m, None => { let Some(m) = k.room().filter(sane) else { self.trouble = "room"; return false }; self.asked = Some(m); self.l.tell(Msg::Save(m)); m } };
            if *self.l.saved.lock().unwrap() != Some(first) { self.trouble = if self.l.failed.load(SeqCst) { "save" } else { "" }; return false; }
            self.trouble = ""; self.way = Some(Way::new(first)); self.l.moved.store(true, SeqCst); true
        }
        fn glide(&mut self, k: &mut dyn Stage, s: &Snap) -> u64 {
            let hands = [&s.left, &s.right]; for i in 0..2 { self.down[i] = held(hands[i], &self.c.button, self.down[i]); if !self.down[i] { self.since[i] = None; } else if self.since[i].is_none() { self.since[i] = Some(s.now); } }
            if self.down == [false; 2] { self.free = true; }
            let ripe = |t: Option<Instant>| t.map(|t| s.now.duration_since(t).as_secs_f64() >= self.c.hold).unwrap_or(false);
            let mut act = [ripe(self.since[0]) && self.free, ripe(self.since[1]) && self.free]; if self.c.both && act != [true; 2] { act = [false; 2]; }
            if act != [false; 2] {
                let raw = k.raw(); let spots = [raw[1].as_ref().map(at), raw[2].as_ref().map(at)]; if (0..2).any(|i| act[i] && spots[i].is_none()) { self.prev = None; self.act = [false; 2]; return 11; }
                if !self.begin(k) { return 11; } let c = self.c.clone(); let Some(w) = self.way.as_mut() else { return 11 };
                if act != self.act { for i in 0..2 { if act[i] && !self.act[i] { self.buzz[i] = 2; } } self.act = act; self.prev = None; w.hold(raw[0]); }
                if let Some((p, t)) = self.prev {
                    let dt = s.now.duration_since(t).as_secs_f32(); let went: Vec<[f32; 3]> = (0..2).filter(|i| act[*i]).filter_map(|i| Some(add(spots[i]?, p[i]?, -1.0))).collect();
                    // A long pause or a hand that jumps is a tracking hiccup, not a pull.
                    if dt < 0.25 && !went.is_empty() && went.iter().all(|d| long(*d) < 0.4) {
                        let was = w.now; w.pull(went.iter().fold([0.0; 3], |a, d| add(a, *d, 1.0 / went.len() as f32)), &c, dt);
                        if c.turn && act == [true; 2] { if let (Some(a), Some(b), Some(x), Some(y), Some(h)) = (p[0], p[1], spots[0], spots[1], raw[0].as_ref()) { if w.twist(turn_of((a, b), (x, y)), at(h), &c, dt) { self.buzz = [2; 2]; } } }
                        if sane(&w.now) { if w.now != was { k.set_room(&w.now); } } else { w.now = was; }
                    }
                }
                self.prev = Some((spots, s.now)); return 11;
            }
            self.act = [false; 2];
            let Some(w) = self.way.as_mut() else { self.prev = None; if self.asked.is_some() && self.down == [false; 2] { self.home(k); self.free = true; } return if self.down != [false; 2] { 11 } else { 30 } };
            // Only touched, never moved.
            if w.there() { self.home(k); self.free = true; return 30; }
            if self.c.fall { let dt = self.prev.map(|p| s.now.duration_since(p.1).as_secs_f32()).unwrap_or(0.011).clamp(0.0, 0.05); let g = self.c.gravity as f32; self.prev = Some(([None; 2], s.now)); if w.fall(g, dt) { k.set_room(&w.now); return 11; } }
            self.prev = None; 30
        }
    }
    impl Guest for Glide {
        fn name(&self) -> &'static str { "glide" }
        fn wants(&self, sh: &Shared) -> bool { if self.owed.is_some() { return true; } let s = sh.settings.lock().unwrap(); s.x.glide.on || s.x.glide.fly_on }
        fn tick(&mut self, k: &mut dyn Stage, s: &Snap, sh: &Shared) -> u64 {
            if self.owed.is_some() { self.rescue(k); }
            if self.l.stop.load(SeqCst) { self.home(k); self.show(); return 100; }
            if self.read.map(|t| s.now.duration_since(t) > Duration::from_millis(300)).unwrap_or(true) { if let Ok(x) = sh.settings.try_lock() { self.c = x.x.glide.clone(); self.read = Some(s.now); } }
            let c = self.c.clone(); let hands = [&s.left, &s.right];
            for i in 0..2 { if self.buzz[i] > 0 { self.buzz[i] -= 1; k.buzz(i == 1, 1500); } }
            let flying = self.l.flying.load(SeqCst); let hold = c.fly_mode == "hold";
            if !c.fly_on { if flying { self.l.fly(false); } self.fly = Fly::default(); }
            else { let down = !s.dash && held(s.hand(c.fly_right), &c.fly_button, self.fly.was); if let Some(to) = self.fly.step(down, hold, flying, s.now) { self.l.fly(to); self.buzz[c.fly_right as usize] = 3; } }
            // Two quick presses.
            let mut back = self.l.home.swap(false, SeqCst);
            for i in 0..2 { let d = c.back != "off" && !s.dash && held(hands[i], &c.back, self.back.0[i]); if d && !self.back.0[i] { if self.back.1.map(|t| s.now.duration_since(t) < Duration::from_millis(400)).unwrap_or(false) { back = true; self.buzz[i] = 3; self.back.1 = None; } else { self.back.1 = Some(s.now); } } self.back.0[i] = d; }
            if s.dash || !c.on || back { self.home(k); self.trouble = ""; self.since = [None; 2]; self.show(); return if c.fly_on && !s.dash { 40 } else { 100 }; }
            let n = self.glide(k, s); self.show(); if self.buzz != [0; 2] { 11 } else { n }
        }
        fn leave(&mut self, k: &mut dyn Stage, _: &Shared) {
            self.home(k); if self.l.flying.load(SeqCst) { self.l.fly(false); } self.fly = Fly::default(); self.read = None; self.trouble = ""; self.free = true;
            let mut n = self.l.now.lock().unwrap(); let r = n.rescued; *n = State { rescued: r, ..State::default() };
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::vrkit::{snap, still, Fake};
        fn spot(x: f32, y: f32, z: f32) -> M { let mut m = still(); m[0][3] = x; m[1][3] = y; m[2][3] = z; m }
        fn near(a: f32, b: f32) { assert!((a - b).abs() < 0.002, "{a} is not {b}"); }
        fn test_link(n: &str) -> &'static Link { let f = std::env::temp_dir().join(format!("phx-glide-{n}-{}.json", std::process::id())); let _ = std::fs::remove_file(&f); Box::leak(Box::new(Link::new(f))) }
        fn quiet() -> Shared { let mut s = crate::settings::Settings::default(); s.osc_port = 9; s.x.glide.on = true; Shared::new(s) }
        #[test] fn fixes() {
            let mut c = Cfg::default(); let was = c.clone(); c.fix(); assert!(c == was && !c.on && !c.fly_on);
            c = Cfg { button: "nose".into(), back: "grip".into(), strength: 900.0, hold: -4.0, gravity: f64::NAN, snap: 17, fly_yes: 9999, fly_no: -3, fly_name: "/avatar/parameters/Go\n/Fly#*".into(), fly_mode: "x".into(), ..c }; c.fix();
            assert_eq!((c.button.as_str(), c.back.as_str(), c.strength, c.hold, c.gravity, c.snap, c.fly_yes, c.fly_no, c.fly_name.as_str(), c.fly_mode.as_str()), ("grip", "off", 5.0, 0.0, 9.81, 0, 255, 0, "Go/Fly", "press"));
            c.fly_name = "é".repeat(900); c.fix(); assert!(c.fly_name.chars().count() <= 64); c.fly_name = " ## ".into(); c.fix(); assert_eq!(c.fly_name, NAME);
        }
        #[test] fn pulls() {
            // Start from a room that is turned and off to the side, like real ones.
            let mut w = Way::new(mul(&spot(1.0, -0.5, 2.0), &[[0.0, 0.0, 1.0, 0.0], [0.0, 1.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]])); let first = w.clone(); let c = Cfg::default();
            let hand = [0.3, 1.0, -0.4]; let before = seen(&w.now, hand); w.pull([0.02, -0.03, 0.01], &c, 0.011); let after = seen(&w.now, add(hand, [0.02, -0.03, 0.01], 1.0)); for i in 0..3 { near(before[i], after[i]); }
            near(w.lift(), 0.03); assert!(sane(&w.now));
            let mut w = first.clone(); w.pull([5.0, 0.0, 0.0], &c, 0.01); near(w.side(), TOP * 0.01);
            let mut w = first.clone(); w.pull([0.01, 0.01, 0.01], &Cfg { lock_y: true, ..c.clone() }, 0.02); near(w.lift(), 0.0); assert!(w.side() > 0.01);
            let mut w = first.clone(); w.pull([0.01, 0.01, 0.01], &Cfg { lock_x: true, lock_z: true, ..c.clone() }, 0.02); near(w.side(), 0.0); near(w.lift(), -0.01);
            // Sideways is sideways from where you look, not from the room.
            let mut w = Way::new(still()); let look: M = [[0.0, 0.0, -1.0, 0.0], [0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]]; w.hold(Some(look)); let x = Cfg { lock_x: true, ..c.clone() }; w.pull([0.0, 0.0, 0.03], &x, 0.02); near(w.side(), 0.0); w.pull([0.03, 0.0, 0.0], &x, 0.02); near(w.side(), 0.03);
            let mut w = Way::new(still()); for _ in 0..5000 { w.pull([0.1, 0.0, 0.0], &c, 0.05); } assert!(w.away() <= FAR + 0.01); let far = w.away(); w.pull([-0.1, 0.0, 0.0], &c, 0.05); assert!(w.away() < far);
        }
        #[test] fn turns() {
            let mut w = Way::new(spot(0.5, 0.0, 0.2)); let head = [1.0, 1.7, -1.0]; let me = seen(&w.now, head); let c = Cfg { turn: true, snap: 45, ..Cfg::default() };
            assert!(!w.twist(0.3, head, &c, 0.011)); assert!(w.twist(0.3, head, &c, 0.011)); let now = seen(&w.now, head); for i in 0..3 { near(me[i], now[i]); } near(w.now[0][0], 45f32.to_radians().cos()); near(w.lift(), 0.0);
            let c = Cfg { snap: 0, ..c }; let was = w.now; w.twist(3.0, head, &c, 0.01); let a = (w.now[0][0] * was[0][0] + w.now[2][0] * was[2][0]).acos().to_degrees(); assert!((a - SPIN * 0.01).abs() < 0.1, "{a}");
            for _ in 0..100_000 { w.twist(0.1, head, &c, 0.011); } assert!(sane(&w.now));
            // The room turns the same way as the hands, so both hands stay on it.
            let (a, b) = ([-0.3, 1.0, 0.0], [0.3, 1.0, 0.0]); let g = 0.02f32; let r = |p: [f32; 3]| [p[0] * g.cos() + p[2] * g.sin(), p[1], p[2] * g.cos() - p[0] * g.sin()]; near(turn_of((a, b), (r(a), r(b))), g);
            let mut w = Way::new(still()); let p = seen(&w.now, b); w.twist(turn_of((a, b), (r(a), r(b))), [0.0; 3], &c, 1.0); let q = seen(&w.now, r(b)); for i in 0..3 { near(p[i], q[i]); }
            assert_eq!(turn_of(([0.0; 3], [0.0, 1.0, 0.0]), (a, b)), 0.0);
        }
        #[test] fn falls() {
            for up in [1.0f32, -1.0] { let mut w = Way::new(still()); for _ in 0..100 { w.pull([0.0, -0.05 * up, 0.0], &Cfg::default(), 0.01); } near(w.lift(), 5.0 * up); let (mut n, mut last) = (0, w.lift().abs()); while w.fall(9.81, 0.011) { let l = w.lift().abs(); assert!(last - l <= TOP * 0.011 + 0.001); last = l; n += 1; assert!(n < 1000); } near(w.lift(), 0.0); assert!(n > 50); }
        }
        #[test] fn fly_button() {
            let t = Instant::now(); let at = |n: u64| t + Duration::from_millis(n); let mut f = Fly::default();
            assert_eq!(f.step(true, false, false, at(0)), None); assert_eq!(f.step(true, false, false, at(390)), None); assert_eq!(f.step(true, false, false, at(410)), Some(true)); assert_eq!(f.step(true, false, true, at(2000)), None); assert_eq!(f.step(false, false, true, at(2100)), None);
            assert_eq!(f.step(true, false, true, at(2200)), None); assert_eq!(f.step(true, false, true, at(2700)), Some(false));
            let mut f = Fly::default(); f.step(true, true, false, at(0)); assert_eq!(f.step(true, true, false, at(500)), Some(true)); assert_eq!(f.step(false, true, true, at(600)), Some(false)); assert_eq!(f.step(false, true, false, at(700)), None);
            f.step(true, true, false, at(800)); assert_eq!(f.step(false, true, false, at(900)), None);
        }
        /// Hands, a room and the disk together: it moves only once the old room is kept, and always comes back.
        #[test] fn there_and_back() {
            let l = test_link("back"); let sh = quiet(); { let s = sh.clone(); std::thread::spawn(move || serve(s, l)); } let t0 = Instant::now(); while l.tx.lock().unwrap().is_none() && t0.elapsed().as_secs() < 5 { std::thread::sleep(Duration::from_millis(5)); }
            let first = spot(0.4, 0.0, 0.0); let mut g = Glide::new(l); let mut k = Fake { room: Some(first), ..Fake::default() }; let mut s = snap(); let start = s.now; let mut ms = 0u64;
            let mut go = |g: &mut Glide, k: &mut Fake, s: &mut Snap, down: bool, y: f32| { ms += 11; s.now = start + Duration::from_millis(ms); s.right.pressed = if down { GRIP } else { 0 }; k.raw = [Some(spot(0.0, 1.7, 0.0)), None, Some(spot(0.0, y, 0.0))]; g.tick(k, s, &sh) };
            go(&mut g, &mut k, &mut s, false, 1.0);
            let pull = |g: &mut Glide, k: &mut Fake, s: &mut Snap, go: &mut dyn FnMut(&mut Glide, &mut Fake, &mut Snap, bool, f32) -> u64| { let t = Instant::now(); while !l.moved.load(SeqCst) && t.elapsed().as_secs() < 5 { go(g, k, s, true, 1.0); assert_eq!(k.room, Some(first)); std::thread::sleep(Duration::from_millis(2)); } assert_eq!(kept(&l.file), Some(first)); for i in 1..=20 { go(g, k, s, true, 1.0 - i as f32 * 0.02); } };
            pull(&mut g, &mut k, &mut s, &mut go); near(k.room.unwrap()[1][3], -0.4); near(g.way.as_ref().unwrap().lift(), 0.4); assert!(!k.buzzes.is_empty());
            // Let go and you stay up there. The dashboard puts you back, and a button that is still held does not start again.
            go(&mut g, &mut k, &mut s, false, 1.0); near(k.room.unwrap()[1][3], -0.4); s.right.pressed = GRIP; s.dash = true; go(&mut g, &mut k, &mut s, true, 1.0); assert_eq!(k.room, None); assert!(!l.moved.load(SeqCst)); s.dash = false; k.room = Some(first); for _ in 0..5 { go(&mut g, &mut k, &mut s, true, 0.5); } assert!(!l.moved.load(SeqCst)); assert_eq!(k.room, Some(first));
            let t = Instant::now(); while l.file.exists() && t.elapsed().as_secs() < 5 { std::thread::sleep(Duration::from_millis(5)); } assert!(!l.file.exists());
            // A hand that jumps does not throw you, and the button in the window works.
            go(&mut g, &mut k, &mut s, false, 1.0); pull(&mut g, &mut k, &mut s, &mut go); let was = k.room; go(&mut g, &mut k, &mut s, true, 9.0); assert_eq!(k.room, was); l.home.store(true, SeqCst); go(&mut g, &mut k, &mut s, false, 1.0); assert_eq!(k.room, None);
            // Closing the app waits for the room.
            k.room = Some(first); go(&mut g, &mut k, &mut s, false, 1.0); pull(&mut g, &mut k, &mut s, &mut go); let b = { let sh = sh.clone(); std::thread::spawn(move || leave_all(&sh, l)) }; while !l.stop.load(SeqCst) { std::thread::sleep(Duration::from_millis(1)); } go(&mut g, &mut k, &mut s, true, 0.2); b.join().unwrap(); assert_eq!(k.room, None); assert!(!l.file.exists());
            k.room = Some(first); for _ in 0..5 { go(&mut g, &mut k, &mut s, false, 0.2); go(&mut g, &mut k, &mut s, true, 0.4); } assert_eq!(k.room, Some(first), "nothing moves any more once the app is closing");
        }
        #[test] fn after_a_crash() {
            let l = test_link("crash"); let old = spot(0.0, 0.0, 3.0); write(&l.file, &old).unwrap(); let sh = quiet(); sh.settings.lock().unwrap().x.glide.on = false; let mut g = Glide::new(l); assert!(g.wants(&sh), "even when it is switched off by now");
            let mut k = Fake { room: Some(spot(7.0, 0.0, 0.0)), ..Fake::default() }; g.tick(&mut k, &snap(), &sh); assert_eq!(k.room, None); assert!(!g.wants(&sh)); assert!(l.now.lock().unwrap().rescued);
            for bad in ["", "{", "{\"room\":[[1,2],[3]]}", "{\"room\":[[9,0,0,0],[0,1,0,0],[0,0,1,0]]}", "{\"room\":[[1,0,0,1e30],[0,1,0,0],[0,0,1,0]]}"] { std::fs::write(&l.file, bad).unwrap(); assert_eq!(kept(&l.file), None, "{bad}"); } std::fs::write(&l.file, " ".repeat(9000)).unwrap(); assert_eq!(kept(&l.file), None); let _ = std::fs::remove_file(&l.file);
        }
        #[test] fn no_disk_no_glide() { let l: &'static Link = Box::leak(Box::new(Link::new(PathBuf::from("/nowhere/at/all.json")))); let sh = quiet(); { let s = sh.clone(); std::thread::spawn(move || serve(s, l)); } let mut g = Glide::new(l); let mut k = Fake { raw: [Some(still()); 3], ..Fake::default() }; let mut s = snap(); s.right.pressed = GRIP; for _ in 0..40 { s.now = Instant::now(); g.tick(&mut k, &s, &sh); std::thread::sleep(Duration::from_millis(5)); } assert_eq!(k.room, None); assert!(!l.moved.load(SeqCst)); }
    }
}
