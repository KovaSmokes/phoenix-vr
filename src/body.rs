//! Full body without trackers. VRChat tells us where the head and wrists are, bones.rs works out the rest, and VRChat gets it back
//! as trackers. Also the steps you take, kept on this device only.
use crate::bones::{self, Body, In, Kind, MOVES};
use crate::engine::Shared;
use crate::live::Live;
use crate::osc::{Arg, Got};
use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
#[derive(Clone, Serialize, Deserialize, Default)] #[serde(default)]
pub struct Own { pub id: String, pub name: String, pub base: String, /// All in centimeters, knees in percent.
    pub up: f64, pub fwd: f64, pub feet: f64, pub apart: f64, pub knees: f64 }
#[derive(Clone, Serialize, Deserialize, Default)] #[serde(default)]
pub struct Profile { pub id: String, pub name: String, pub avatar: String, pub cfg: Value }
#[derive(Clone, Serialize, Deserialize)] #[serde(default)]
pub struct Cfg { pub on: bool, /// How tall, in centimeters.
    pub height: f64, pub height_set: bool, /// The steps that nothing can check for the person.
    pub vr_height: bool, pub setup: bool, /// auto, the name of a pose, or own:id.
    pub pose: String, pub chair: String, pub bed: String, /// Low and still counts as sitting.
    pub spine: bool, pub stick: bool, /// Legs stay still with the stick while walking animations are off in VRChat.
    pub stick_vrc: bool, pub length: f64, pub lift: f64, pub speed: f64, pub send_knees: bool, pub send_chest: bool, /// Keeps the body lined up with the avatar's head all the time.
    pub follow: bool,
    /// Centimeters from the floor to the top of the bed, 0 for none.
    pub bed_h: f64, pub bed_auto: bool, pub bed_leave: bool, pub bed_tap: bool, pub bed_sit: String, /// Nothing goes below the floor or the bed.
    pub collide: bool, pub smooth: f64, /// How easily sitting down on a chair is noticed.
    pub seat_k: f64, pub push: bool,
    pub adv: bool, pub elbows: bool, pub walk: bool, pub walk_k: f64, pub walk_style: String, pub run: bool, pub dance: bool, pub dance_k: f64, pub leg: bool, pub leg_k: f64, pub leg_g: [i32; 2], pub jump: bool, pub jump_k: f64, pub idle: bool, pub idle_k: f64, pub sit_idle: String,
    pub hips: bool, pub hips_k: f64, pub bend: f64, pub twist: f64, pub lean: f64, pub knees: f64, pub stance: f64, pub angle: f64, pub moves: bool, pub moves_k: f64, /// Gesture and hand for each move.
    pub play: Vec<(i32, u8)>, pub lock_far: f64, pub lock_g: [i32; 2], /// Centimeters up for each sitting and lying pose.
    pub rise: Vec<f64>, pub move_all: [f64; 3], pub move_hips: [f64; 3], pub move_feet: [f64; 3], pub by_avatar: bool, pub profiles: Vec<Profile>, pub own: Vec<Own>, pub goal: u32, pub say_badge: bool }
impl Default for Cfg { fn default() -> Self { Cfg { on: false, height: 170.0, height_set: false, vr_height: false, setup: false, pose: "auto".into(), chair: "auto".into(), bed: "auto".into(), spine: true, stick: false, stick_vrc: true, length: 100.0, lift: 100.0, speed: 100.0, send_knees: true, send_chest: true, follow: false, bed_h: 0.0, bed_auto: true, bed_leave: true, bed_tap: false, bed_sit: "out".into(), collide: true, smooth: 40.0, seat_k: 50.0, push: false,
    adv: false, elbows: false, walk: true, walk_k: 80.0, walk_style: "natural".into(), run: true, dance: false, dance_k: 60.0, leg: false, leg_k: 50.0, leg_g: [0, 0], jump: true, jump_k: 70.0, idle: true, idle_k: 50.0, sit_idle: "still".into(), hips: false, hips_k: 100.0, bend: 50.0, twist: 50.0, lean: 50.0, knees: 0.0, stance: 50.0, angle: 50.0, moves: false, moves_k: 100.0, play: vec![(0, 1); 6], lock_far: 1.0, lock_g: [0, 0], rise: vec![0.0; 8], move_all: [0.0; 3], move_hips: [0.0; 3], move_feet: [0.0; 3], by_avatar: true, profiles: vec![], own: vec![], goal: 5000, say_badge: false } } }
/// What a profile keeps: how the body moves, not how tall somebody is or what is on.
const KEEP: [&str; 40] = ["stick_vrc", "bed_sit", "collide", "smooth", "seat_k", "push", "chair", "bed", "spine", "stick", "length", "lift", "speed", "send_knees", "send_chest", "adv", "elbows", "walk", "walk_k", "walk_style", "run", "dance", "dance_k", "jump", "jump_k", "idle", "idle_k", "sit_idle", "hips", "hips_k", "bend", "twist", "lean", "knees", "stance", "angle", "rise", "move_all", "move_hips", "move_feet"];
fn one(t: &mut String, of: &[&str]) { if !of.contains(&t.as_str()) { *t = of[0].into(); } }
impl Cfg { pub fn fix(&mut self) {
    let num = |n: &mut f64, lo: f64, hi: f64, usual: f64| *n = if n.is_finite() { n.clamp(lo, hi) } else { usual };
    num(&mut self.height, 100.0, 230.0, 170.0); for n in [&mut self.length, &mut self.lift, &mut self.speed] { num(n, 30.0, 300.0, 100.0); } for n in [&mut self.walk_k, &mut self.dance_k, &mut self.leg_k, &mut self.jump_k, &mut self.idle_k, &mut self.hips_k, &mut self.bend, &mut self.twist, &mut self.lean, &mut self.knees, &mut self.stance, &mut self.angle, &mut self.moves_k] { num(n, 0.0, 100.0, 50.0); }
    num(&mut self.bed_h, 0.0, 150.0, 0.0); if self.bed_h < 5.0 { self.bed_h = 0.0; } num(&mut self.smooth, 0.0, 100.0, 40.0); num(&mut self.seat_k, 0.0, 100.0, 50.0); one(&mut self.bed_sit, &["out", "cross"]);
    num(&mut self.lock_far, 0.2, 4.0, 1.0); one(&mut self.chair, &["auto", "flat", "out", "under", "crossed"]); one(&mut self.bed, &["auto", "straight", "bent"]); one(&mut self.walk_style, &["natural", "relaxed", "sporty", "sneaky", "confident", "stiff"]); one(&mut self.sit_idle, &["still", "bounce", "swing"]);
    for g in self.leg_g.iter_mut().chain(&mut self.lock_g) { *g = (*g).clamp(0, 7); } self.play.resize(6, (0, 1)); for p in &mut self.play { p.0 = p.0.clamp(0, 7); p.1 = p.1.min(1); }
    self.rise.resize(8, 0.0); for n in &mut self.rise { num(n, -40.0, 80.0, 0.0); } for m in [&mut self.move_all, &mut self.move_hips, &mut self.move_feet] { for n in m { num(n, -50.0, 50.0, 0.0); } }
    self.own.truncate(20); for o in &mut self.own { o.name = crate::compose::clip(o.name.trim(), 30); o.id.truncate(20); if !Kind::ALL.iter().any(|k| k.0 == o.base) { o.base = "auto".into(); } num(&mut o.up, -40.0, 40.0, 0.0); num(&mut o.fwd, -40.0, 40.0, 0.0); num(&mut o.feet, -50.0, 50.0, 0.0); num(&mut o.apart, -10.0, 60.0, 0.0); num(&mut o.knees, 0.0, 100.0, 0.0); }
    self.profiles.truncate(40); for p in &mut self.profiles { p.name = crate::compose::clip(p.name.trim(), 30); p.id.truncate(20); p.avatar.truncate(80); if let Some(o) = p.cfg.as_object_mut() { o.retain(|k, _| KEEP.contains(&k.as_str())); } else { p.cfg = j!({}); } }
    self.goal = self.goal.clamp(100, 100_000); if self.kind().is_none() { self.pose = "auto".into(); }
}
    /// The pose somebody picked. Stand means it finds out by itself.
    fn kind(&self) -> Option<Kind> { if let Some(i) = self.pose.strip_prefix("own:") { return self.own.iter().position(|o| o.id == i).map(Kind::Own); } Kind::ALL.iter().find(|k| k.0 == self.pose).map(|k| k.1) }
    fn poses(&self) -> Vec<String> { Kind::ALL[..8].iter().map(|k| k.0.to_string()).chain(self.own.iter().map(|o| format!("own:{}", o.id))).collect() }
}
/// One day of moving. Meters and seconds.
#[derive(Clone, Copy, Serialize, Deserialize, Default)] #[serde(default)]
pub struct Day { pub steps: u32, pub far: f64, pub stand: f64, pub sit: f64, pub lie: f64 }
#[derive(Clone, Serialize, Deserialize, Default)] #[serde(default)]
pub struct Days { pub days: BTreeMap<i64, Day>, pub best: u32, pub had: Vec<String> }
const BADGES: [&str; 8] = ["first", "goal", "three", "week", "month", "ten", "hundred", "marathon"];
impl Days {
    /// Days in a row that reached the goal, today counting once it has.
    fn streak(&self, today: i64, goal: u32) -> u32 { let ok = |d: i64| self.days.get(&d).is_some_and(|x| x.steps >= goal); let mut d = if ok(today) { today } else { today - 1 }; let mut n = 0; while ok(d) && n < 3000 { n += 1; d -= 1; } n }
    fn sum(&self, from: i64, to: i64) -> Day { let mut s = Day::default(); for d in from..=to { if let Some(x) = self.days.get(&d) { s.steps += x.steps; s.far += x.far; s.stand += x.stand; s.sit += x.sit; s.lie += x.lie; } } s }
    fn all(&self) -> Day { let mut s = Day::default(); for x in self.days.values() { s.steps = s.steps.saturating_add(x.steps); s.far += x.far; s.stand += x.stand; s.sit += x.sit; s.lie += x.lie; } s }
    /// Badges reached just now.
    fn earn(&mut self, today: i64, goal: u32) -> Vec<&'static str> {
        let t = self.days.get(&today).copied().unwrap_or_default(); let run = self.streak(today, goal); self.best = self.best.max(run);
        let ok = [t.steps >= 1000, t.steps >= goal, run >= 3, run >= 7, run >= 30, t.steps >= 10_000, self.all().far >= 100_000.0, self.sum(today - 6, today).far >= 42_195.0];
        let new: Vec<&str> = BADGES.iter().zip(ok).filter(|(b, o)| *o && !self.had.iter().any(|h| h == *b)).map(|x| *x.0).collect(); self.had.extend(new.iter().map(|b| b.to_string())); new
    }
    fn state(&self, today: i64, goal: u32) -> Value { let d = |x: Day| j!({"steps": x.steps, "far": x.far.round(), "stand": x.stand.round(), "sit": x.sit.round(), "lie": x.lie.round()}); let t = self.sum(today, today); let s = self.streak(today, goal);
        j!({"today": d(t), "week": d(self.sum(today - 6, today)), "before": d(self.sum(today - 13, today - 7)), "all": d(self.all()), "streak": s, "best": self.best.max(s), "had": self.had, "last": (today - 6..=today).map(|x| self.sum(x, x).steps).collect::<Vec<_>>()}) }
}
#[derive(Default)]
pub struct State { pub on: bool, /// VRChat asked who we are, and what arrives from it right now.
    pub found: bool, pub any: bool, pub head: bool, pub hands: bool, pub moving: bool, pub full: bool, pub rate: u32, pub sent: u32, pub port: u16, pub kind: String, pub crouch: bool, pub walking: bool, pub locked: bool, pub avatar: String, pub measure: u8, pub msg: String, pub abed: bool, pub glide: bool, pub bed_msg: String, pub err: String, pub was_on: bool, /// The last moments, for the mirror: 11 joints of 3 centimeters each, then where the body faces.
    pub film: Vec<Vec<i32>>, pub fit: Value, pub steps: u32 }
pub fn json(t: &State, _: &Cfg) -> Value { j!({"on": t.on, "found": t.found, "any": t.any, "head": t.head, "hands": t.hands, "moving": t.moving, "full": t.full, "rate": t.rate, "sent": t.sent, "port": t.port, "kind": t.kind, "crouch": t.crouch, "walking": t.walking, "locked": t.locked, "avatar": t.avatar, "measure": t.measure, "msg": t.msg, "abed": t.abed, "glide": t.glide, "bed_msg": t.bed_msg, "err": t.err, "was_on": t.was_on, "film": t.film, "fit": t.fit}) }
/// For {posture} and {steps} when nothing else watches the headset, like on a Quest.
pub fn posture(l: &Live) -> Option<(&'static str, &'static str)> { let t = &l.x.body; if !t.on || !t.head { return None; } Some(match t.kind.as_str() { "back" | "left" | "right" | "front" => ("🛌", "Lying down"), "chair" | "cross" | "kneel" | "lounge" => ("🪑", "Sitting"), _ if t.walking => ("🚶", "Walking"), _ if t.crouch => ("🧎", "Crouching"), _ => ("🧍", "Standing") }) }
static ASKS: Mutex<Vec<(String, Value)>> = Mutex::new(Vec::new());
fn pose(sh: &Shared, f: impl FnOnce(&Cfg) -> String) { crate::x::change(sh, |s| { let p = f(&s.x.body); s.x.body.pose = p; s.x.body.fix(); }); }
fn round(c: &Cfg, by: i64) -> String { let v = c.poses(); let i = v.iter().position(|p| *p == c.pose).unwrap_or(0) as i64; v[(i + by).rem_euclid(v.len() as i64) as usize].clone() }
pub fn command(sh: &Shared, what: &str, v: &Value) {
    let id = v["id"].as_str().unwrap_or("").to_string(); let name = crate::compose::clip(v["name"].as_str().unwrap_or("").trim(), 30);
    match what {
        "next" => pose(sh, |c| round(c, 1)), "back" => pose(sh, |c| round(c, -1)), "auto" => pose(sh, |_| "auto".into()), "pose" => pose(sh, |_| id),
        "save_pose" if !name.is_empty() => { let i = format!("{:08x}", rand::random::<u32>()); let base = v["base"].as_str().unwrap_or("auto").to_string(); crate::x::change(sh, |s| if s.x.body.own.len() < 20 { s.x.body.own.push(Own { id: i.clone(), name, base, ..Default::default() }); s.x.body.pose = format!("own:{i}"); }) }
        "drop_pose" => crate::x::change(sh, |s| { s.x.body.own.retain(|o| o.id != id); s.x.body.fix(); }),
        "save_profile" if !name.is_empty() => { let a = if v["avatar"] == true { sh.live.lock().unwrap().x.body.avatar.clone() } else { String::new() }; crate::x::change(sh, |s| { let mut cfg = serde_json::to_value(&s.x.body).unwrap_or_default(); if let Some(o) = cfg.as_object_mut() { o.retain(|k, _| KEEP.contains(&k.as_str())); } let b = &mut s.x.body; b.profiles.retain(|p| p.name != name); if !a.is_empty() { for p in &mut b.profiles { if p.avatar == a { p.avatar.clear(); } } } b.profiles.push(Profile { id: format!("{:08x}", rand::random::<u32>()), name, avatar: a, cfg }); }) }
        "use_profile" => crate::x::change(sh, |s| wear(s, |p| p.id == id)),
        "drop_profile" => crate::x::change(sh, |s| s.x.body.profiles.retain(|p| p.id != id)),
        "zero" => { crate::x::change(sh, |_| {}); ASKS.lock().unwrap().push((what.into(), v.clone())); }
        "feet" | "lock" | "play" | "measure" | "bed" | "bed_set" | "again" => ASKS.lock().unwrap().push((what.into(), v.clone())),
        _ => {}
    }
}
fn wear(s: &mut Settings, f: impl Fn(&Profile) -> bool) { if let Some(p) = s.x.body.profiles.iter().find(|p| f(p)) { let c = p.cfg.clone(); let _ = s.x.patch("body", &c); } }
fn file() -> std::path::PathBuf { crate::log::dir().join("body-days.json") }
fn keep(d: &Days) { let p = file(); let t = p.with_extension("tmp"); if let Ok(v) = serde_json::to_vec(d) { if std::fs::write(&t, v).is_ok() { let _ = std::fs::rename(&t, &p); } } }
/// Everything heard from VRChat so far.
#[derive(Default)]
struct Heard { any: Option<Instant>, head: Option<(Instant, bones::V, bones::Q)>, hands: [Option<(Instant, bones::V, bones::Q)>; 2], vel: bones::V, vel_at: Option<Instant>, air: bool, gest: [i32; 2], full: bool, avatar: Option<String>, asks: Vec<String>, pose_was: i32, next_was: bool }
impl Heard {
    fn bed(&self, r: Room, now: Instant) -> Result<f64, String> { let apart = match (self.head, r.head) { (Some(a), Some(b)) if fresh(Some(a.0), now, 1500) && fresh(Some(b.0), now, 1500) => Some(a.1[1] - b.1), _ => None }; bed_at(r.left, self.hands[0].map(|h| h.1[1]), apart) }
    fn take(&mut self, a: &str, v: &[Got], now: Instant) {
    self.any = Some(now); let n = v.first().map(Got::num).unwrap_or(0.0);
    if let Some(p) = a.strip_prefix("/tracking/vrsystem/") {
        if v.len() < 6 { return; } let f: Vec<f64> = v.iter().map(Got::num).collect(); let at = [f[0], f[1], f[2]]; if at.iter().any(|x| x.abs() > 1000.0) { return; } let x = Some((now, at, bones::euler([f[3], f[4], f[5]])));
        // All zeros means VRChat has no headset.
        if f.iter().all(|x| *x == 0.0) { return; } match p { "head/pose" => self.head = x, "leftwrist/pose" => self.hands[0] = x, "rightwrist/pose" => self.hands[1] = x, _ => {} } return;
    }
    if a == "/avatar/change" { if let Some(Got::S(s)) = v.first() { self.avatar = Some(s.chars().take(80).collect()); self.pose_was = 0; self.next_was = false; } return; }
    let Some(p) = a.strip_prefix("/avatar/parameters/") else { return };
    match p { "VelocityX" => { self.vel[0] = n.clamp(-20.0, 20.0); self.vel_at = Some(now); } "VelocityY" => self.vel[1] = n.clamp(-50.0, 50.0), "VelocityZ" => { self.vel[2] = n.clamp(-20.0, 20.0); self.vel_at = Some(now); } "Grounded" => self.air = n == 0.0, "GestureLeft" => self.gest[0] = n as i32, "GestureRight" => self.gest[1] = n as i32, "TrackingType" => self.full = n >= 4.0,
        "PhoenixPose" => { let n = n as i32; if n != self.pose_was { self.pose_was = n; self.asks.push(match n { 1..=7 => Kind::ALL[n as usize].0.into(), _ => "auto".into() }); } } "PhoenixPoseNext" => { let b = n != 0.0; if b && !self.next_was { self.asks.push("+".into()); } self.next_was = b; } "PhoenixPoseAuto" if n != 0.0 => self.asks.push("auto".into()), _ => {} }
} }
/// How high the left controller and the headset are, as SteamVR last saw them. A controller that has gone to sleep stays where it was.
#[derive(Clone, Copy, Default)]
struct Room { left: Option<f64>, head: Option<(Instant, f64)> }
static ROOM: Mutex<Room> = Mutex::new(Room { left: None, head: None });
#[cfg(not(feature = "quest"))]
struct Look;
#[cfg(not(feature = "quest"))]
impl crate::vrkit::Guest for Look {
    fn name(&self) -> &'static str { "bed" }
    fn wants(&self, sh: &Shared) -> bool { sh.settings.lock().unwrap().x.body.on }
    fn tick(&mut self, _: &mut dyn crate::vrkit::Stage, s: &crate::vrkit::Snap, _: &Shared) -> u64 { let mut r = ROOM.lock().unwrap(); if let Some(m) = s.left.at { r.left = Some(m[1][3] as f64); } if let Some(m) = s.head { r.head = Some((s.now, m[1][3] as f64)); } 100 }
}
#[cfg(not(feature = "quest"))]
pub fn guest() -> Option<Box<dyn crate::vrkit::Guest>> { Some(Box::new(Look)) }
/// The bed's height from the left controller lying on it, right away. SteamVR knows the controller itself, VRChat only the wrist.
/// `apart` is how much higher VRChat counts than SteamVR, when their floors differ. Both points sit a little above the bed.
fn bed_at(steam: Option<f64>, vrchat: Option<f64>, apart: Option<f64>) -> Result<f64, String> {
    let y = match (steam, vrchat) { (Some(y), _) => y + apart.filter(|d| (0.05..0.8).contains(&d.abs())).unwrap_or(0.0), (None, Some(y)) => y, _ => return Err("Your left controller has not been seen yet. Wake it up, lay it on your bed and press again.".into()) };
    let cm = (y * 100.0 - 3.0).round(); if (10.0..=150.0).contains(&cm) { Ok(cm) } else { Err(format!("Your left controller is {} cm above the floor. Lay it on your bed and press again.", cm.max(0.0))) }
}
fn fresh(t: Option<Instant>, now: Instant, ms: u64) -> bool { t.is_some_and(|t| now.duration_since(t) < Duration::from_millis(ms)) }
/// The trackers as messages. VRChat works out by itself which one is which.
fn trackers(b: &Body, c: &Cfg, hands: bool) -> (Vec<Vec<u8>>, u32) {
    let mut v = vec![]; let mut n = 0; let mut put = |id: usize, k: usize| { n += 1; let (p, r) = (b.at[k], bones::degrees(b.rot[k])); for (w, x) in [("position", p), ("rotation", r)] { v.push(crate::osc::packet(&format!("/tracking/trackers/{id}/{w}"), &[Arg::Float(x[0] as f32), Arg::Float(x[1] as f32), Arg::Float(x[2] as f32)])); } };
    put(1, bones::HIP); put(2, bones::FOOT); put(3, bones::FOOT + 1); if c.send_knees { put(4, bones::KNEE); put(5, bones::KNEE + 1); } if c.send_chest { put(6, bones::CHEST); } if c.adv && c.elbows && hands { put(7, bones::ELBOW); put(8, bones::ELBOW + 1); }
    if c.follow { let p = b.at[bones::NECK]; v.push(crate::osc::packet("/tracking/trackers/head/position", &[Arg::Float(p[0] as f32), Arg::Float(p[1] as f32), Arg::Float(p[2] as f32)])); } (v, n)
}
pub fn run(sh: Shared) {
    let mut days: Days = std::fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(); let mut today = crate::win::day(); let mut kept = Instant::now(); let mut dirty = false;
    { let g = sh.settings.lock().unwrap().x.body.goal; sh.live.lock().unwrap().x.body.fit = days.state(today, g); }
    let (mut net, mut sock) = (None::<crate::find::Net>, None::<std::net::UdpSocket>); let mut tried = None::<Instant>; let (mut heard, mut b) = (Heard::default(), Body::default()); let mut last = Instant::now(); let (mut count, mut second) = (0u32, Instant::now()); let mut film: Vec<Vec<i32>> = vec![]; let mut frame = 0u64; let mut had = (0u32, 0.0f64); let mut tall: Option<(Instant, Vec<f64>)> = None; let mut buf = vec![0u8; 65536]; let mut cfg = Cfg::default(); let mut to = (String::new(), 0u16); let mut walks = None; let mut avatar = String::new();
    loop {
        if frame % 120 == 0 { walks = crate::win::vrc_walks(); }
        if frame % 6 == 0 { let s = sh.settings.lock().unwrap(); cfg = s.x.body.clone(); to = (s.osc_host.clone(), s.osc_port); }
        let glide = cfg.stick_vrc && walks == Some(false); if glide { cfg.stick = false; }
        let asks = std::mem::take(&mut *ASKS.lock().unwrap()); let mut msg = None;
        for (a, v) in &asks { match a.as_str() { "feet" => b.plant(), "lock" => b.lock(), "play" => if let Some(m) = MOVES.iter().position(|m| v["id"] == *m) { b.play(m, if v["left"] == true { 0 } else { 1 }); }, "measure" => tall = Some((Instant::now(), vec![])), "bed_set" => { let r = *ROOM.lock().unwrap(); let t = match heard.bed(r, Instant::now()) { Ok(cm) => { crate::x::change(&sh, |s| s.x.body.bed_h = cm); cfg.bed_h = cm; format!("Your bed is {cm} cm high.{}", if cm > 70.0 { " That is a lot for a bed. Lay the controller down on it, let go and press again." } else { "" }) } Err(e) => e }; crate::log::write(&format!("bed: {t} SteamVR {:?}, VRChat {:?}", r.left, heard.hands[0].map(|h| h.1[1]))); sh.live.lock().unwrap().x.body.bed_msg = t; } "bed" => b.sleep(v["on"].as_bool().unwrap_or(!b.abed)), "again" => { net = None; tried = None; heard = Heard::default(); } "zero" => { days = Days::default(); had = (b.steps, b.far); keep(&days); sh.live.lock().unwrap().x.body.fit = days.state(today, cfg.goal); } _ => {} } }
        if !cfg.on {
            if net.is_some() { net = None; sock = None; if dirty { keep(&days); dirty = false; } let mut l = sh.live.lock().unwrap(); let t = &mut l.x.body; let fit = std::mem::take(&mut t.fit); let was = t.sent > 0 && t.full; *t = State { fit, was_on: was, steps: t.steps, ..Default::default() }; heard = Heard::default(); b = Body::default(); had = (0, 0.0); film.clear(); }
            frame = 0; tall = None; std::thread::sleep(Duration::from_millis(250)); continue;
        }
        if net.is_none() && tried.is_none_or(|t| t.elapsed() > Duration::from_secs(5)) { tried = Some(Instant::now()); match crate::find::Net::open() { Ok(n) => { sock = std::net::UdpSocket::bind("0.0.0.0:0").ok(); net = Some(n); } Err(e) => { crate::log::write(&format!("full body: {e}")); let mut l = sh.live.lock().unwrap(); l.x.body.on = true; l.x.body.err = "Could not start. Another app may be in the way. It tries again by itself.".into(); } } last = Instant::now(); }
        let Some(n) = &net else { std::thread::sleep(Duration::from_millis(250)); continue };
        let now = Instant::now(); let mut got = vec![]; for _ in 0..400 { match n.ears.recv(&mut buf) { Ok(k) => crate::osc::read(&buf[..k], &mut got, 0), Err(_) => break } } for (a, v) in &got { heard.take(a, v, now); }
        for a in std::mem::take(&mut heard.asks) { pose(&sh, |c| if a == "+" { round(c, 1) } else { a }); }
        if let Some(a) = heard.avatar.take() { avatar = a; if cfg.by_avatar && cfg.profiles.iter().any(|p| !p.avatar.is_empty() && p.avatar == avatar) { let a = avatar.clone(); crate::x::change(&sh, move |s| wear(s, |p| p.avatar == a)); } }
        let head = heard.head.filter(|h| fresh(Some(h.0), now, 1500)); let hand = |k: usize| heard.hands[k].filter(|h| fresh(Some(h.0), now, 1500)).map(|h| (h.1, h.2)); let hands = [hand(0), hand(1)]; let both = hands[0].is_some() && hands[1].is_some();
        let dt = now.duration_since(last).as_secs_f64(); last = now;
        // VRChat only sends speed when it changes, so an old one still counts.
        let input = In { dt, head: head.map(|h| (h.1, h.2)), hands, vel: if fresh(heard.vel_at, now, 60_000) { heard.vel } else { [0.0; 3] }, air: heard.air, gest: heard.gest };
        if let Some((_, p, q)) = head { let was = (b.kind, b.abed); b.step(&input, &cfg, cfg.kind().unwrap_or_default()); if was != (b.kind, b.abed) { let (u, s) = (bones::turn(q, [0.0, 1.0, 0.0])[1], bones::turn(q, [1.0, 0.0, 0.0])[1]); crate::log::write(&format!("pose: {} -> {}{}, head {:.0} cm, level {u:.2}, side {s:.2}", was.0.id(), b.kind.id(), if b.abed { " in bed" } else { "" }, p[1] * 100.0)); } } else if !fresh(heard.head.map(|h| h.0), now, 5000) { b.ready = false; }
        let mut sent = 0; if b.ready && head.is_some() { let (v, k) = trackers(&b, &cfg, both); sent = k; if let Some(s) = &sock { if s.send_to(&crate::osc::bundle(&v), (to.0.as_str(), to.1)).is_ok() { count += 1; } } }
        // Height: stand straight for three seconds.
        let mut measure = 0; if let Some((t, v)) = &mut tall { let e = t.elapsed().as_secs_f64(); measure = (5.0 - e).ceil().max(0.0) as u8; if let Some(h) = head { if e > 2.0 { v.push(h.1[1]); } } if e >= 5.0 { let mut v = std::mem::take(v); tall = None; v.sort_by(|a, b| a.total_cmp(b)); let ok = v.len() > 30 && v[v.len() * 9 / 10] - v[v.len() / 10] < 0.08; let cm = if ok { (v[v.len() / 2] / 0.936 * 100.0).round() } else { 0.0 }; if (100.0..=230.0).contains(&cm) { crate::x::change(&sh, |s| { if s.x.body.height != cm { s.x.body.vr_height = false; } s.x.body.height = cm; s.x.body.height_set = true; }); msg = Some(String::from("Measured. Set the same height in VRChat.")); b.plant(); } else { msg = Some(String::from("That did not work. Put your headset on, stand straight and look ahead.")); } } }
        // Days: only steps taken in the room, and only time with the headset sending.
        if head.is_some() { let d = crate::win::day(); if d != today { today = d; } let e = days.days.entry(today).or_default(); let (s, f) = (b.steps.wrapping_sub(had.0), (b.far - had.1).max(0.0)); had = (b.steps, b.far); if s < 100 { e.steps += s; e.far += f.min(50.0); } let t = dt.min(0.2); match b.kind { k if k.lies() => e.lie += t, Kind::Chair | Kind::Cross | Kind::Kneel | Kind::Lounge => e.sit += t, _ => e.stand += t } dirty = true; while days.days.len() > 800 { days.days.pop_first(); } }
        if frame % 3 == 0 { if b.ready && head.is_some() { film.push(b.at.iter().flatten().map(|x| (x * 100.0).round() as i32).chain([b.yaw.round() as i32]).collect()); if film.len() > 12 { film.remove(0); } } else { film.clear(); } }
        if second.elapsed() > Duration::from_secs(1) { let r = (count as f64 / second.elapsed().as_secs_f64()).round() as u32; second = Instant::now(); count = 0; let new = days.earn(today, cfg.goal); let mut l = sh.live.lock().unwrap(); l.x.body.rate = r; l.x.body.fit = days.state(today, cfg.goal); l.x.body.steps = days.sum(today, today).steps; drop(l); if cfg.say_badge { if let Some(b) = new.first() { let t = match *b { "first" => "👟 1,000 steps today", "goal" => "🏅 Step goal reached", "three" => "🔥 3 days in a row", "week" => "🔥 7 days in a row", "month" => "🔥 30 days in a row", "ten" => "👟 10,000 steps today", "hundred" => "🌍 100 km walked in VR", _ => "🏃 A marathon this week" }; crate::x::show(&sh, t, 8.0, false); } } if !new.is_empty() || dirty && kept.elapsed() > Duration::from_secs(120) { keep(&days); kept = Instant::now(); dirty = false; } }
        if frame % 6 == 0 || msg.is_some() || !asks.is_empty() { let mut l = sh.live.lock().unwrap(); let t = &mut l.x.body; t.on = true; t.err.clear(); t.was_on = false; t.any = fresh(heard.any, now, 10_000); t.found = n.asked.load(std::sync::atomic::Ordering::Relaxed) > 0 || heard.any.is_some(); t.head = head.is_some(); t.hands = both; t.moving = heard.vel_at.is_some(); t.full = heard.full; t.sent = sent; t.port = n.port; t.kind = b.kind.id().into(); t.crouch = b.crouch; t.walking = b.walking; t.locked = b.locked.is_some(); t.avatar = avatar.clone(); t.measure = measure; t.abed = b.abed; t.glide = glide; t.film = film.clone(); if let Some(m) = msg { t.msg = m; } else if measure > 0 { t.msg.clear(); } }
        frame += 1; let used = now.elapsed(); if used < Duration::from_micros(16_000) { std::thread::sleep(Duration::from_micros(16_000) - used); }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn listens() { let n = Instant::now(); let mut h = Heard::default(); let f = |v: &[f64]| v.iter().map(|x| Got::F(*x)).collect::<Vec<_>>(); h.take("/tracking/vrsystem/head/pose", &f(&[0.0, 1.6, 0.0, 0.0, 90.0, 0.0]), n); assert!(h.head.is_some()); h.take("/avatar/parameters/PhoenixPose", &f(&[2.0]), n); h.take("/avatar/parameters/PhoenixPose", &f(&[0.0]), n); h.take("/avatar/parameters/PhoenixPoseNext", &[Got::B(true)], n); assert_eq!(h.asks, ["cross", "auto", "+"]); h.take("/tracking/vrsystem/leftwrist/pose", &f(&[0.0; 6]), n); assert!(h.hands[0].is_none()); h.take("/avatar/parameters/Grounded", &[Got::B(false)], n); assert!(h.air); }
    #[test] fn fixes_itself() { let mut c: Cfg = serde_json::from_value(j!({"height": 900, "play": [[9, 9]], "rise": [], "pose": "own:x", "chair": "sofa", "profiles": [{"name": "a", "cfg": {"on": true, "bend": 3}}], "own": [{"base": "nope"}]})).unwrap(); c.fix(); assert_eq!((c.height, c.play.len(), c.rise.len(), c.pose.as_str(), c.chair.as_str()), (230.0, 6, 8, "auto", "auto")); assert_eq!(c.profiles[0].cfg, j!({"bend": 3})); assert_eq!(c.own[0].base, "auto"); let mut d = Cfg::default(); let t = serde_json::to_string(&d).unwrap(); d.fix(); assert_eq!(serde_json::to_string(&d).unwrap(), t); assert_eq!(KEEP.iter().filter(|k| serde_json::to_value(&d).unwrap().get(**k).is_none()).count(), 0); let mut e = Cfg { own: vec![Own { id: "z".into(), base: "chair".into(), ..Default::default() }], ..Default::default() }; e.pose = round(&e, -1); assert_eq!(e.pose, "own:z"); assert_eq!(round(&e, 1), "auto"); }
    #[test] fn finds_the_bed() {
        assert_eq!(bed_at(Some(0.55), Some(0.9), None), Ok(52.0)); assert_eq!(bed_at(None, Some(0.55), Some(0.3)), Ok(52.0)); assert_eq!(bed_at(Some(0.55), None, Some(0.02)), Ok(52.0)); assert_eq!(bed_at(Some(0.55), None, Some(-0.1)), Ok(42.0)); assert!(bed_at(None, None, None).unwrap_err().contains("not been seen")); assert!(bed_at(Some(0.04), None, None).unwrap_err().contains("1 cm above"));
        // VRChat going quiet after the controller is put down doesn't lose it, and zeros don't either.
        let n = Instant::now(); let f = |v: &[f64]| v.iter().map(|x| Got::F(*x)).collect::<Vec<_>>(); let mut h = Heard::default(); h.take("/tracking/vrsystem/leftwrist/pose", &f(&[0.1, 0.55, 0.2, 10.0, 0.0, 0.0]), n); h.take("/tracking/vrsystem/leftwrist/pose", &f(&[0.0; 6]), n + Duration::from_secs(60)); assert_eq!(h.bed(Room::default(), n + Duration::from_secs(120)), Ok(52.0));
        // Floors that differ by 20 cm are evened out through the headset, but only while both are heard.
        h.take("/tracking/vrsystem/head/pose", &f(&[0.0, 1.8, 0.0, 1.0, 0.0, 0.0]), n); let r = Room { left: Some(0.4), head: Some((n, 1.6)) }; assert_eq!(h.bed(r, n), Ok(57.0)); assert_eq!(h.bed(r, n + Duration::from_secs(9)), Ok(37.0));
        let mut c: Cfg = serde_json::from_value(j!({"bed_h": 900, "bed_sit": "x", "smooth": -4})).unwrap(); c.fix(); assert_eq!((c.bed_h, c.bed_sit.as_str(), c.smooth), (150.0, "out", 0.0));
    }
    #[cfg(not(feature = "quest"))]
    #[test] fn remembers_a_sleeping_controller() {
        use crate::vrkit::{snap, still, Fake, Guest}; let sh = Shared::new(Settings::default()); let mut k = Fake::default(); let mut s = snap(); let mut m = still(); m[1][3] = 0.61; s.left.at = Some(m); Look.tick(&mut k, &s, &sh); s.left.at = None; Look.tick(&mut k, &s, &sh); let y = ROOM.lock().unwrap().left.unwrap(); assert!((y - 0.61).abs() < 1e-4);
    }
    #[test] fn counts_days() { let mut d = Days::default(); let t = 20_000; for k in 0..4 { d.days.insert(t - k, Day { steps: 6000, far: 4000.0, ..Default::default() }); } assert_eq!(d.streak(t, 5000), 4); assert_eq!(d.earn(t, 5000), ["first", "goal", "three"]); assert!(d.earn(t, 5000).is_empty()); assert_eq!(d.state(t, 5000)["week"]["steps"], 24000); }
}
