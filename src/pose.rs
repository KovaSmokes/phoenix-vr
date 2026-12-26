//! Standing, sitting, lying, and steps. All of it only from how the headset moves.
#![allow(dead_code)]
use crate::engine::Shared;
use crate::live::Live;
use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { pub on: bool, pub icons: bool, /// Eye height standing up, in meters. 0 takes the highest it has seen since the start.
    pub height: f64, /// Below these parts of the height it is crouching, and lying down.
    pub crouch: f64, pub lie: f64, /// Meters a second.
    pub walk: f64, /// Plays on a chair, so being low is not crouching.
    pub seated: bool, /// The person's own words. Empty for the usual ones.
    pub w_stand: String, pub w_walk: String, pub w_crouch: String, pub w_lie: String, pub w_sit: String, pub w_away: String }
impl Default for Cfg { fn default() -> Self { let e = String::new; Cfg { on: false, icons: true, height: 0.0, crouch: 0.85, lie: 0.4, walk: 0.3, seated: false, w_stand: e(), w_walk: e(), w_crouch: e(), w_lie: e(), w_sit: e(), w_away: e() } } }
impl Cfg { pub fn fix(&mut self) {
    let num = |n: &mut f64, lo: f64, hi: f64, usual: f64| *n = if n.is_finite() { n.clamp(lo, hi) } else { usual };
    if self.height != 0.0 { num(&mut self.height, 0.6, 2.4, 0.0); } num(&mut self.crouch, 0.6, 0.95, 0.85); num(&mut self.lie, 0.2, 0.55, 0.4); num(&mut self.walk, 0.1, 1.0, 0.3);
    for t in [&mut self.w_stand, &mut self.w_walk, &mut self.w_crouch, &mut self.w_lie, &mut self.w_sit, &mut self.w_away] { *t = crate::compose::clip(&t.replace(['\r', '\n'], " "), 30); }
} }
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Kind { #[default] None, Stand, Walk, Crouch, Lie, Sit, Away }
impl Kind {
    fn id(self) -> &'static str { match self { Kind::None => "", Kind::Stand => "stand", Kind::Walk => "walk", Kind::Crouch => "crouch", Kind::Lie => "lie", Kind::Sit => "sit", Kind::Away => "away" } }
    fn icon(self) -> &'static str { match self { Kind::None => "", Kind::Stand => "🧍", Kind::Walk => "🚶", Kind::Crouch => "🧎", Kind::Lie => "🛌", Kind::Sit => "🪑", Kind::Away => "💤" } }
    fn word(self, c: &Cfg) -> String { let (own, usual) = match self { Kind::None => return String::new(), Kind::Stand => (&c.w_stand, "Standing"), Kind::Walk => (&c.w_walk, "Walking"), Kind::Crouch => (&c.w_crouch, "Crouching"), Kind::Lie => (&c.w_lie, "Lying down"), Kind::Sit => (&c.w_sit, "Sitting"), Kind::Away => (&c.w_away, "Away") }; if own.trim().is_empty() { usual.into() } else { own.trim().into() } }
}
#[derive(Default, Clone, PartialEq)]
pub struct State { pub kind: Kind, /// Whether the headset is being watched right now.
    pub live: bool, /// Eyes above the floor, and what counts as standing tall, in centimeters.
    pub eyes: u16, pub tall: u16, pub steps: u32, /// Minutes on your feet today.
    pub feet: u32, /// Seconds until the height is measured. 0 when it is not.
    pub measure: u8, pub msg: String }
pub fn json(t: &State, c: &Cfg) -> Value { j!({"kind": t.kind.id(), "word": t.kind.word(c), "live": t.live, "eyes": t.eyes, "tall": t.tall, "steps": t.steps, "feet": t.feet, "measure": t.measure, "msg": t.msg}) }
/// The word for {posture}. Nothing while no headset is watched, or before the height is measured: it would be a guess.
pub fn word(s: &Settings, l: &Live) -> Option<String> { if s.x.pose.height <= 0.0 { return None; } let t = l.x.pose.kind.word(&s.x.pose); if t.is_empty() { None } else { Some(t) } }
/// The chatbox line of a part that belongs here. Nothing when there is nothing to say.
pub fn line(id: &str, c: &crate::lines::Ctx) -> Option<String> {
    let (g, t) = (&c.s.x.pose, &c.l.x.pose); let icon = |i: &str, t: String| if g.icons && !matches!(c.tight, 3..=5) { format!("{i} {t}") } else { t };
    let body = if t.live { None } else { crate::body::posture(c.l) }; let steps = t.steps.max(if t.live { 0 } else { c.l.x.body.steps });
    match id { "posture" => body.map(|(i, w)| icon(i, w.into())).or_else(|| word(c.s, c.l).map(|w| icon(t.kind.icon(), w))), "steps" if steps > 0 => Some(icon("👟", format!("{} {}", commas(steps), crate::opts::Opts(&c.s.opts).l(if steps == 1 { "step" } else { "steps" })))), _ => None }
}
fn commas(n: u32) -> String { let t = n.to_string(); let mut o = String::new(); for (i, c) in t.chars().enumerate() { if i > 0 && (t.len() - i) % 3 == 0 { o.push(','); } o.push(c); } o }
/// "measure" takes the height in a moment, "forget" drops it again, "zero" starts the steps over.
#[cfg(not(feature = "quest"))]
pub fn command(sh: &Shared, what: &str, _: &Value) { watch::command(sh, what) }
#[cfg(feature = "quest")]
pub fn command(_: &Shared, _: &str, _: &Value) {}
#[cfg(feature = "quest")]
pub fn run(_: Shared) {}
#[cfg(not(feature = "quest"))]
#[allow(unused_imports)] pub use watch::{bye, guest, run};
/// Works out what the body does from the height and speed of the head. Times are in seconds.
#[derive(Default)]
pub struct Body { pub kind: Kind, next: (Kind, f64), last: Option<f64>, since: Option<f64>, vx: f32, vz: f32, mid: f32, tall: f32, calm: Option<f64>, dipped: bool, stepped: f64, pub steps: u32, pub feet: f64 }
/// How long something has to last before it counts, how long to be still for sitting, and how far the head bobs in a step.
const WAIT: f64 = 1.5; const CALM: f64 = 6.0; const BOB: f32 = 0.007;
impl Body {
    /// What counts as standing tall, in meters.
    pub fn full(&self, c: &Cfg) -> f32 { if c.height > 0.0 { c.height as f32 } else { self.tall.max(1.0) } }
    pub fn look(&mut self, c: &Cfg, y: f32, v: [f32; 3], away: bool, now: f64) {
        if !y.is_finite() || v.iter().any(|x| !x.is_finite()) { return; }
        let dt = self.last.map(|t| (now - t).clamp(0.0, 1.0)).unwrap_or(0.0); let first = self.last.is_none(); self.last = Some(now); let d = dt as f32;
        let soft = |a: &mut f32, b: f32, over: f32| *a += (b - *a) * (d / over).min(1.0); if first { self.mid = y; }
        // Looking around swings the head back and forth, walking goes one way.
        soft(&mut self.vx, v[0], 0.5); soft(&mut self.vz, v[2], 0.5); soft(&mut self.mid, y, 0.5); let speed = self.vx.hypot(self.vz); 
        // Putting the headset on lifts it over the head, so the first seconds don't count. One wrong height wears off over some minutes.
        if away { self.since = None; } else if now - *self.since.get_or_insert(now) >= 5.0 && (0.5..2.4).contains(&self.mid) { if self.mid > self.tall { self.tall = self.mid; } else { let m = self.mid; soft(&mut self.tall, m, 600.0); } }
        let part = self.mid / self.full(c); let still = speed < 0.12 && v[1].abs() < 0.25;
        // A bit of slack around the edges, so it does not flip back and forth.
        let edge = |at: f64, under: bool| at as f32 + if under { 0.02 } else { -0.02 }; let lying = part < edge(c.lie, self.kind == Kind::Lie); let low = part < edge(c.crouch, matches!(self.kind, Kind::Crouch | Kind::Sit));
        if low && !lying && still { self.calm.get_or_insert(now); } else { self.calm = None; }
        let quick = speed > c.walk as f32 * if self.kind == Kind::Walk { 0.7 } else { 1.0 };
        let is = if away { Kind::Away } else if lying { Kind::Lie } else if c.seated { Kind::Sit } else if low { if self.calm.map(|t| now - t >= CALM).unwrap_or(false) || (self.kind == Kind::Sit && !quick) { Kind::Sit } else { Kind::Crouch } } else if quick { Kind::Walk } else { Kind::Stand };
        if self.next.0 != is { self.next = (is, now); } if self.kind != is && (self.kind == Kind::None || now - self.next.1 >= WAIT) { self.kind = is; }
        if matches!(self.kind, Kind::Stand | Kind::Walk) { self.feet += dt; }
        // Every step lifts the head a little once.
        let bob = y - self.mid; if bob < -BOB { self.dipped = true; }
        if bob > BOB && self.dipped { self.dipped = false; if speed > 0.18 && !lying && !away && !c.seated && now - self.stepped > 0.25 { self.steps = self.steps.saturating_add(1); } self.stepped = now; }
    }
    /// The headset went away.
    pub fn rest(&mut self) { self.last = None; self.since = None; self.kind = Kind::None; self.next = (Kind::None, 0.0); self.calm = None; self.vx = 0.0; self.vz = 0.0; self.dipped = false; }
}
/// The height out of some seconds of standing still: the middle one, so a nod does not count.
fn middle(mut v: Vec<f32>) -> Option<f64> { v.retain(|x| (0.6..=2.4).contains(x)); if v.len() < 10 { return None; } v.sort_by(|a, b| a.total_cmp(b)); let (lo, hi) = (v[v.len() / 10], v[v.len() * 9 / 10]); if hi - lo > 0.12 { None } else { Some((v[v.len() / 2] as f64 * 100.0).round() / 100.0) } }
#[cfg(not(feature = "quest"))]
mod watch {
    use super::*;
    use crate::vrkit::{Guest, Snap, Stage};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    /// What the VR thread saw, and what it should do. Held for a moment only, and never together with another lock.
    #[derive(Default)]
    struct Seen { at: Option<Instant>, kind: Kind, eyes: f32, tall: f32, steps: u32, feet: f64, away: bool, zero: bool, /// When measuring was asked for, and how it went.
        ask: Option<Instant>, got: Option<Option<f64>>, left: u8 }
    static SEEN: Mutex<Option<Seen>> = Mutex::new(None);
    fn seen<T>(f: impl FnOnce(&mut Seen) -> T) -> T { f(SEEN.lock().unwrap().get_or_insert_with(Seen::default)) }
    /// Time to stand up straight, then how long to look, in seconds.
    const READY: f64 = 3.0; const LOOK: f64 = 2.0;
    pub fn command(sh: &Shared, what: &str) {
        match what {
            "measure" => { let on = sh.live.lock().unwrap().vr_idle.is_some(); if on { seen(|s| { s.ask = Some(Instant::now()); s.got = None; s.left = READY as u8; }); } sh.live.lock().unwrap().x.pose.msg = if on { String::new() } else { "Start SteamVR and put your headset on first.".into() }; }
            "forget" => { crate::x::change(sh, |s| s.x.pose.height = 0.0); sh.live.lock().unwrap().x.pose.msg.clear(); }
            "zero" => { seen(|s| { s.zero = true; s.steps = 0; s.feet = 0.0; }); save(crate::win::day(), 0, 0.0); let mut l = sh.live.lock().unwrap(); l.x.pose.steps = 0; l.x.pose.feet = 0; }
            _ => {}
        }
    }
    fn file() -> std::path::PathBuf { crate::log::dir().join("steps.json") }
    fn save(day: i64, steps: u32, feet: f64) { let _ = std::fs::write(file(), j!({"day": day, "steps": steps, "feet": feet as u64}).to_string()); }
    pub(super) fn read(t: &str, day: i64) -> (u32, f64) { if t.len() > 4096 { return (0, 0.0); } let v: Value = serde_json::from_str(t).unwrap_or_default(); if v["day"].as_i64() != Some(day) { return (0, 0.0); } (v["steps"].as_u64().unwrap_or(0).min(1_000_000) as u32, v["feet"].as_u64().unwrap_or(0).min(86_400) as f64) }
    /// The app is closing.
    pub fn bye() { let (n, f) = seen(|s| (s.steps, s.feet)); if n > 0 || f >= 1.0 { save(crate::win::day(), n, f); } }
    pub fn run(sh: Shared) {
        let mut day = crate::win::day(); let (n, f) = read(&std::fs::read_to_string(file()).unwrap_or_default(), day); seen(|s| { s.steps = n; s.feet = f; }); let mut kept = (n, f as u64); let mut wrote = Instant::now(); let mut told = State::default();
        loop {
            std::thread::sleep(Duration::from_millis(300));
            let today = crate::win::day(); if today != day { day = today; seen(|s| { s.zero = true; s.steps = 0; s.feet = 0.0; }); }
            let (mut n, got, f) = seen(|s| {
                let live = s.at.map(|t| t.elapsed() < Duration::from_secs(3)).unwrap_or(false);
                // The headset went away while measuring.
                if s.ask.map(|t| t.elapsed() > Duration::from_secs(15)).unwrap_or(false) { s.ask = None; s.got = Some(None); }
                (State { kind: if live { s.kind } else { Kind::None }, live, eyes: if live { (s.eyes * 100.0).clamp(0.0, 999.0) as u16 } else { 0 }, tall: if live { (s.tall * 100.0) as u16 } else { 0 }, steps: s.steps, feet: (s.feet / 60.0) as u32, measure: if s.ask.is_some() { s.left.max(1) } else { 0 }, msg: String::new() }, s.got.take(), s.feet)
            });
            if let Some(Some(h)) = got { crate::x::change(&sh, |s| s.x.pose.height = h); }
            if n.live || n != told || got.is_some() {
                let away = { let mut l = sh.live.lock().unwrap(); n.msg = match got { Some(Some(_)) => "Got it.".into(), Some(None) => "That did not work. Stand up straight, look ahead and hold still.".into(), None => l.x.pose.msg.clone() }; l.x.pose = n.clone(); l.away_since.is_some() || l.vr_idle.unwrap_or(0) >= 30 };
                n.msg.clear(); told = n.clone(); seen(|s| s.away = away);
            }
            if wrote.elapsed() > Duration::from_secs(30) { wrote = Instant::now(); if (n.steps, f as u64) != kept { kept = (n.steps, f as u64); save(day, n.steps, f); } }
        }
    }
    pub fn guest() -> Option<Box<dyn Guest>> { Some(Box::new(Eyes::default())) }
    #[derive(Default)]
    struct Eyes { b: Body, c: Cfg, read: Option<Instant>, start: Option<Instant>, got: Vec<f32>, told: (u32, f64) }
    impl Guest for Eyes {
        fn name(&self) -> &'static str { "pose" }
        fn wants(&self, sh: &Shared) -> bool { seen(|s| s.ask.is_some()) || { let s = sh.settings.lock().unwrap(); s.x.pose.on || s.features.iter().any(|f| f.on && (f.id == "posture" || f.id == "steps")) } }
        fn tick(&mut self, _: &mut dyn Stage, s: &Snap, sh: &Shared) -> u64 {
            if self.read.map(|t| s.now.duration_since(t) > Duration::from_millis(500)).unwrap_or(true) { if let Ok(x) = sh.settings.try_lock() { self.c = x.x.pose.clone(); self.read = Some(s.now); } }
            let now = s.now.duration_since(*self.start.get_or_insert(s.now)).as_secs_f64(); let Some(h) = s.head else { self.b.rest(); seen(|x| x.kind = Kind::None); return 250 };
            // Gliding lifts the room, not the person.
            let y = h[1][3] - crate::glide::lift(); let away = seen(|x| x.away); self.b.look(&self.c, y, s.head_speed, away, now);
            let (more, feet) = (self.b.steps - self.told.0, self.b.feet - self.told.1); self.told = (self.b.steps, self.b.feet); let (kind, tall, got) = (self.b.kind, self.b.full(&self.c), &mut self.got);
            seen(|x| {
                x.at = Some(s.now); x.kind = kind; x.eyes = y; x.tall = tall; if x.zero { x.zero = false; } else { x.steps = x.steps.saturating_add(more); x.feet += feet; }
                if let Some(t) = x.ask { let t = s.now.saturating_duration_since(t).as_secs_f64(); if t < READY { got.clear(); x.left = (READY - t).ceil() as u8; } else if t < READY + LOOK { got.push(y); x.left = 1; } else { x.got = Some(middle(std::mem::take(got))); x.ask = None; } }
            });
            // Often enough for steps, and slower while nothing moves.
            if s.head_speed.iter().any(|v| v.abs() > 0.1) { 40 } else { 100 }
        }
        fn leave(&mut self, _: &mut dyn Stage, _: &Shared) { self.b.rest(); seen(|x| { x.at = None; x.kind = Kind::None; }); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Some seconds of the same thing, 25 looks a second.
    fn go(b: &mut Body, c: &Cfg, t: &mut f64, secs: f64, y: f32, v: f32) { for _ in 0..(secs * 25.0) as u32 { *t += 0.04; b.look(c, y, [v, 0.0, 0.0], false, *t); } }
    #[test] fn postures() {
        let (mut b, c, mut t) = (Body::default(), Cfg { height: 1.7, ..Cfg::default() }, 0.0);
        go(&mut b, &c, &mut t, 1.0, 1.7, 0.0); assert_eq!(b.kind, Kind::Stand);
        go(&mut b, &c, &mut t, 1.0, 1.7, 0.6); assert_eq!(b.kind, Kind::Stand, "not right away"); go(&mut b, &c, &mut t, 2.0, 1.7, 0.6); assert_eq!(b.kind, Kind::Walk); go(&mut b, &c, &mut t, 4.0, 1.7, 0.0); assert_eq!(b.kind, Kind::Stand);
        go(&mut b, &c, &mut t, 3.5, 1.1, 0.0); assert_eq!(b.kind, Kind::Crouch); go(&mut b, &c, &mut t, 6.0, 1.1, 0.0); assert_eq!(b.kind, Kind::Sit);
        go(&mut b, &c, &mut t, 4.0, 0.4, 0.0); assert_eq!(b.kind, Kind::Lie); go(&mut b, &c, &mut t, 4.0, 1.7, 0.0); assert_eq!(b.kind, Kind::Stand);
        for i in 0..50 { t += 0.04; b.look(&c, 1.7, [0.0; 3], true, t); assert!(i > 30 || b.kind == Kind::Stand); } assert_eq!(b.kind, Kind::Away);
        let s = Cfg { seated: true, ..c }; go(&mut b, &s, &mut t, 3.0, 1.2, 0.0); assert_eq!(b.kind, Kind::Sit); b.look(&s, f32::NAN, [0.0; 3], false, t); assert!(b.mid.is_finite());
    }
    #[test] fn unmeasured() { let (mut b, c, mut t) = (Body::default(), Cfg::default(), 0.0); go(&mut b, &c, &mut t, 3.0, 2.1, 0.0); go(&mut b, &c, &mut t, 6.0, 1.6, 0.0); assert!((b.full(&c) - 1.6).abs() < 0.01); go(&mut b, &c, &mut t, 5.0, 1.0, 0.0); assert_eq!(b.kind, Kind::Crouch); }
    #[test] fn steps() {
        let (mut b, c, mut t) = (Body::default(), Cfg { height: 1.7, ..Cfg::default() }, 0.0); let mut walk = |b: &mut Body, secs: f64, v: f32, bob: f32| for _ in 0..(secs * 25.0) as u32 { t += 0.04; b.look(&c, 1.7 + bob * (t * 1.8 * std::f64::consts::TAU).sin() as f32, [v, 0.0, 0.0], false, t); };
        walk(&mut b, 20.0, 0.8, 0.02); assert!((33..=36).contains(&b.steps), "{}", b.steps); let n = b.steps; walk(&mut b, 3.0, 0.0, 0.0); walk(&mut b, 10.0, 0.0, 0.02); assert_eq!(b.steps, n, "nodding is not walking"); assert!(b.feet > 30.0);
    }
    #[test] fn fixes() {
        let mut c = Cfg::default(); let was = c.clone(); c.fix(); assert!(c == was && !c.on); c = Cfg { height: 99.0, crouch: 0.0, lie: 5.0, walk: f64::NAN, w_sit: "x\n".repeat(99), ..c }; c.fix(); assert_eq!((c.height, c.crouch, c.lie, c.walk), (2.4, 0.6, 0.55, 0.3)); assert!(c.w_sit.chars().count() <= 30 && !c.w_sit.contains('\n'));
        assert!(c.lie < c.crouch); assert_eq!(commas(1234567), "1,234,567"); assert_eq!(commas(12), "12");
    }
    #[test] fn height() { assert_eq!(middle(vec![1.63; 40]), Some(1.63)); assert_eq!(middle(vec![1.63; 3]), None); assert_eq!(middle((0..40).map(|i| 1.0 + i as f32 * 0.02).collect()), None); assert_eq!(middle(vec![f32::NAN; 40]), None); }
    #[cfg(not(feature = "quest"))]
    #[test] fn days() { assert_eq!(watch::read(r#"{"day":5,"steps":44,"feet":70}"#, 5), (44, 70.0)); assert_eq!(watch::read(r#"{"day":4,"steps":44}"#, 5), (0, 0.0)); assert_eq!(watch::read("nope", 5), (0, 0.0)); }
    #[test] fn lines() {
        let mut s = Settings::default(); let mut l = Live::default(); let now = std::time::Instant::now(); macro_rules! say { ($id:expr, $t:expr) => { line($id, &crate::lines::Ctx { s: &s, l: &l, now, vr: true, short: false, song: 0, tight: $t }) } }
        assert_eq!((say!("posture", 0), say!("steps", 0)), (None, None)); l.x.pose.kind = Kind::Sit; l.x.pose.steps = 1204; assert_eq!(say!("posture", 0), None, "not measured"); s.x.pose.height = 1.6;
        assert_eq!(say!("posture", 0).unwrap(), "🪑 Sitting"); assert_eq!(say!("posture", 4).unwrap(), "Sitting"); assert!(say!("steps", 0).unwrap().starts_with("👟 1,204 ")); s.x.pose.w_sit = "chilling".into(); s.x.pose.icons = false; assert_eq!(say!("posture", 0).unwrap(), "chilling");
    }
}
