//! Time in VR: which app is running, how long, and reminders to stretch and drink. The history stays in vr.json on this PC.
#![allow(dead_code)]
use crate::engine::Shared;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
const DAY: i64 = 86400;
/// Entries in the history, and how long somebody can be away before the same app counts as a new session.
const KEEP: usize = 2000; const PAUSE: i64 = 300;
/// A single session never counts for longer than this.
const LONG: f64 = 172_800.0;
/// Seconds without anybody in the headset before the time stops.
const RESTING: u64 = 60;
/// Shorter than this is only an app that opened and closed again.
const BLIP: f64 = 15.0;
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { /// Keeps a history. Without it only the running session is counted, and nothing is written.
    pub on: bool, /// What the chatbox part says: both, app, time
    pub show: String, /// Minutes between reminders. 0 is never.
    pub rest: u32, pub water: u32 }
impl Default for Cfg { fn default() -> Self { Cfg { on: false, show: "both".into(), rest: 0, water: 0 } } }
impl Cfg { pub fn fix(&mut self) {
    if !["both", "app", "time"].contains(&self.show.as_str()) { self.show = "both".into(); }
    for m in [&mut self.rest, &mut self.water] { if *m > 0 { *m = (*m).clamp(10, 240); } }
} }
/// Times are seconds since 1970 by this PC's own clock and time zone, so a day is always the person's day.
#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Debug)]
#[serde(default)]
pub struct Session { pub app: String, pub start: i64, pub secs: f64, /// When it last counted.
    pub end: i64 }
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
struct Saved { sessions: Vec<Value> }
/// An app's name as somebody else wrote it: one line, not too long.
fn tidy(t: &str) -> String { crate::compose::clip(&t.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>(), 60).trim().to_string() }
impl Session {
    fn ok(mut self) -> Option<Session> {
        self.app = tidy(&self.app); if self.app.is_empty() || !self.secs.is_finite() || self.secs < 1.0 || !(0..4_102_444_800).contains(&self.start) { return None; }
        self.secs = self.secs.min(LONG); self.end = self.end.clamp(self.start, self.start + 3 * DAY); Some(self)
    }
    /// How much of it belongs to which day.
    fn days(&self) -> Vec<(i64, f64)> {
        let (mut at, mut left, mut v) = (self.start, self.secs, vec![]);
        while left > 0.0 && v.len() < 4 { let d = at.div_euclid(DAY); let n = left.min(((d + 1) * DAY - at) as f64); v.push((d, n)); at = (d + 1) * DAY; left -= n; }
        v
    }
}
#[derive(Default, Clone)]
pub struct Book { list: Vec<Session>, /// The running session, or the last one while it may still go on.
    cur: Option<Session>, live: bool }
impl Book {
    /// Counts `dt` more seconds. True when a session began or ended, so it is worth writing down.
    fn tick(&mut self, now: i64, app: Option<&str>, dt: f64, keep: bool) -> bool {
        let Some(app) = app else { return std::mem::take(&mut self.live) };
        let goes_on = |s: &Session| s.app == app && (0..=PAUSE).contains(&(now - s.end)) && s.secs < LONG;
        let mut new = !self.live;
        if !self.cur.as_ref().map(goes_on).unwrap_or(false) {
            // After Phoenix VR was closed for a moment, the last session goes on too.
            self.cur = Some(self.list.last().filter(|s| keep && goes_on(s)).cloned().unwrap_or(Session { app: app.into(), start: now, secs: 0.0, end: now })); new = true;
        }
        self.live = true;
        if let Some(c) = &mut self.cur {
            c.secs += dt; c.end = now;
            if keep && c.secs >= BLIP {
                match self.list.last_mut().filter(|s| s.app == c.app && s.start == c.start) { Some(s) => *s = c.clone(), None => { self.list.push(c.clone()); if self.list.len() > KEEP { let n = self.list.len() - KEEP; self.list.drain(..n); } } }
            }
        }
        new
    }
    fn read(text: &str) -> Result<Vec<Session>, String> {
        let s: Saved = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let mut v: Vec<Session> = s.sessions.into_iter().filter_map(|x| serde_json::from_value::<Session>(x).ok()).filter_map(Session::ok).collect();
        v.sort_by_key(|s| s.start); if v.len() > KEEP { v.drain(..v.len() - KEEP); } Ok(v)
    }
    fn text(list: &[Session]) -> String { j!({"sessions": list}).to_string() }
}
/// Everything the page shows about the history. today: days since 1970.
fn sum(list: &[Session], today: i64) -> Value {
    let (mut days, mut apps) = (BTreeMap::<i64, f64>::new(), BTreeMap::<&str, f64>::new());
    for s in list { for (d, n) in s.days() { *days.entry(d).or_default() += n; if d > today - 30 && d <= today { *apps.entry(&s.app).or_default() += n; } } }
    let of = |d: i64| days.get(&d).copied().unwrap_or(0.0); let week: Vec<i64> = (0..7).map(|i| of(today - 6 + i) as i64).collect();
    // Today only has to count once it is over.
    let mut d = if of(today) >= 600.0 { today } else { today - 1 }; let mut row = 0; while of(d) >= 600.0 { row += 1; d -= 1; }
    let mut top: Vec<(&str, f64)> = apps.into_iter().collect(); top.sort_by(|a, b| b.1.total_cmp(&a.1)); top.truncate(8);
    j!({ "day": today, "today": of(today) as i64, "week": week, "row": row, "longest": list.iter().map(|s| s.secs as i64).max().unwrap_or(0), "count": list.len(),
        "apps": top.iter().map(|(a, n)| j!({"app": a, "secs": *n as i64})).collect::<Vec<_>>(), "recent": list.iter().rev().take(30).map(|s| j!({"app": s.app, "start": s.start, "secs": s.secs as i64})).collect::<Vec<_>>() })
}
/// Year, month and day of a day number.
fn date(z: i64) -> (i64, i64, i64) { let z = z + 719468; let era = z.div_euclid(146097); let doe = z.rem_euclid(146097); let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let m = if mp < 10 { mp + 3 } else { mp - 9 }; (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1) }
fn csv(list: &[Session]) -> String {
    // A name that starts like a formula would be run by a spreadsheet.
    let cell = |t: &str| format!("\"{}{}\"", if t.starts_with(['=', '+', '-', '@']) { "'" } else { "" }, t.replace('"', "\"\""));
    let mut o = String::from("\u{feff}App,Started,Minutes\r\n");
    for s in list { let (y, m, d) = date(s.start.div_euclid(DAY)); let t = s.start.rem_euclid(DAY); o += &format!("{},{y}-{m:02}-{d:02} {:02}:{:02},{:.1}\r\n", cell(&s.app), t / 3600, t / 60 % 60, s.secs / 60.0); }
    o
}
/// One reminder.
#[derive(Default, Clone)]
pub struct Nudge { left: Option<f64>, due: Option<Instant>, every: u32 }
impl Nudge {
    /// True when it is time. every: minutes, 0 for never. fresh: they have been out of the headset for long enough.
    fn tick(&mut self, every: u32, here: bool, fresh: bool, dt: f64, now: Instant) -> bool {
        if every == 0 { *self = Nudge::default(); return false; }
        let full = every as f64 * 60.0; if fresh || self.every != every { self.every = every; self.took(every); }
        if self.due.map(|t| now.duration_since(t) > Duration::from_secs(600)).unwrap_or(false) { self.due = None; }
        let left = self.left.unwrap_or(full) - if here { dt } else { 0.0 };
        self.left = Some(if left > 0.0 { left } else { full }); if left <= 0.0 { self.due = Some(now); } left <= 0.0
    }
    fn took(&mut self, every: u32) { self.left = Some(every as f64 * 60.0); self.due = None; }
    fn later(&mut self) { self.left = Some(600.0); self.due = None; }
    fn json(&self) -> Value { j!({"left": self.left.map(|x| (x / 60.0).ceil() as i64), "due": self.due.is_some()}) }
}
const REST: (char, &str) = ('🙆', "Time to stretch"); const WATER: (char, &str) = ('💧', "Time for some water");
#[derive(Default)]
pub struct State { /// The VR app in front, as SteamVR calls it. Empty when there is none.
    pub app: String, pub key: String, pid: u32, seen: Option<Instant>, /// The kind of tracking SteamVR reports, and which streaming programs run.
    sys: String, pub progs: [bool; 5],
    pub book: Book, resting: bool, away: f64, rest: Nudge, water: Nudge, view: Value, save: bool, msg: String }
/// Programs that bring the picture to a headset. Only the first two run just while one is connected.
pub fn progs(has: impl Fn(&str) -> bool) -> [bool; 5] { [has("VirtualDesktop.Server.exe"), has("OculusDash.exe"), has("ALVR Dashboard.exe") || has("alvr_dashboard.exe"), has("OVRServer_x64.exe"), has("VirtualDesktop.Streamer.exe")] }
fn link(sys: &str, p: &[bool; 5]) -> &'static str {
    let s = sys.to_lowercase();
    if s.contains("vrlink") { "Steam Link" } else if s.contains("alvr") { "ALVR" } else if s.contains("lighthouse") || s.contains("holographic") { "SteamVR" }
    else if p[0] { "Virtual Desktop" } else if p[2] { "ALVR" } else if p[1] { "Meta Link" } else if s.contains("oculus") && p[3] { "Meta Link" } else if s.contains("oculus") && p[4] { "Virtual Desktop" } else { "SteamVR" }
}
pub fn json(t: &State, c: &Cfg) -> Value {
    let cur = t.book.cur.as_ref().filter(|s| !t.app.is_empty() && s.app == t.app);
    j!({ "app": t.app, "key": t.key, "link": if t.app.is_empty() { "" } else { link(&t.sys, &t.progs) }, "start": cur.map(|s| s.start), "secs": cur.map(|s| s.secs as i64).unwrap_or(0), "resting": t.resting, "rest": t.rest.json(), "water": t.water.json(), "msg": t.msg, "sum": if c.on || t.view["count"].as_u64().unwrap_or(0) > 0 { t.view.clone() } else { Value::Null } })
}
/// "took" and "later" {what: rest or water}, "test" {what}, "export", "clear".
pub fn command(sh: &Shared, what: &str, v: &Value) {
    let water = v["what"] == "water";
    match what {
        "took" => { let every = { let s = sh.settings.lock().unwrap(); if water { s.x.hub.water } else { s.x.hub.rest } }; let mut l = sh.live.lock().unwrap(); if every > 0 { if water { l.x.hub.water.took(every) } else { l.x.hub.rest.took(every) } } }
        "later" => { let mut l = sh.live.lock().unwrap(); if water { l.x.hub.water.later() } else { l.x.hub.rest.later() } }
        "test" => card(&mut sh.live.lock().unwrap(), if water { WATER } else { REST }),
        "clear" => { let mut l = sh.live.lock().unwrap(); let t = &mut l.x.hub; t.book = Book::default(); t.view = Value::Null; t.save = true; t.msg = "History cleared".into(); }
        "export" => { let sh = sh.clone(); std::thread::spawn(move || {
            let list = sh.live.lock().unwrap().x.hub.book.list.clone(); let said = if list.is_empty() { "There is nothing to save yet".to_string() } else { match folder() { None => return, Some(d) => put(&d, &csv(&list)).unwrap_or_else(|e| { crate::log::write(&format!("time in VR, export: {e}")); "Could not write there. Pick another folder.".into() }) } };
            sh.live.lock().unwrap().x.hub.msg = said;
        }); }
        #[cfg(not(any(windows, feature = "quest")))]
        "test_app" => { let mut l = sh.live.lock().unwrap(); let t = &mut l.x.hub; t.app = tidy(v["app"].as_str().unwrap_or("")); t.key = v["key"].as_str().unwrap_or("").into(); t.sys = v["sys"].as_str().unwrap_or("").into(); t.pid = 0; t.seen = Instant::now().checked_add(Duration::from_secs(86400)); }
        _ => {}
    }
}
#[cfg(windows)]
fn folder() -> Option<std::path::PathBuf> { crate::win::pick_folder().map(Into::into) }
#[cfg(not(windows))]
fn folder() -> Option<std::path::PathBuf> { Some(crate::log::dir()) }
/// Never writes over a file that is already there.
fn put(d: &std::path::Path, text: &str) -> Result<String, String> {
    use std::io::Write;
    for i in 1..100 {
        let n = if i == 1 { "Time in VR.csv".to_string() } else { format!("Time in VR {i}.csv") };
        match std::fs::OpenOptions::new().write(true).create_new(true).open(d.join(&n)) { Ok(mut f) => { f.write_all(text.as_bytes()).map_err(|e| e.to_string())?; return Ok(format!("Saved as {n}")); } Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue, Err(e) => return Err(e.to_string()) }
    }
    Err("too many files with that name".into())
}
/// Alerts in the headset pick these up.
fn card(l: &mut crate::live::Live, c: (char, &str)) { let q = &mut l.x.alert.queue; if q.len() < 5 { q.push((c.0, c.1.into())); } }
/// Asks SteamVR which app is in front. Called once a second from vr.rs, asks every other time.
#[cfg(windows)]
pub unsafe fn look(apps: crate::vr::P, sys: String, sh: &Shared) {
    use crate::vr::f; use std::ffi::{c_char, CStr};
    let was = { let l = sh.live.lock().unwrap(); let t = &l.x.hub; if t.seen.map(|x| x.elapsed() < Duration::from_millis(1800)).unwrap_or(false) { return; } if t.app.is_empty() { 0 } else { t.pid } };
    let front: extern "system" fn() -> u32 = f(apps, 30); let pid = front();
    let found = if pid == 0 || pid == was { None } else {
        let key_of: extern "system" fn(u32, *mut c_char, u32) -> i32 = f(apps, 5); let prop: extern "system" fn(*const c_char, i32, *mut c_char, u32, *mut i32) -> u32 = f(apps, 14);
        let (mut k, mut n, mut e) = ([0 as c_char; 256], [0 as c_char; 256], 0i32); let mut name = String::new(); let mut key = String::new();
        if key_of(pid, k.as_mut_ptr(), 255) == 0 { k[255] = 0; key = CStr::from_ptr(k.as_ptr()).to_string_lossy().into(); prop(k.as_ptr(), 0, n.as_mut_ptr(), 255, &mut e); if e == 0 { n[255] = 0; name = CStr::from_ptr(n.as_ptr()).to_string_lossy().into(); } }
        if tidy(&name).is_empty() { name = crate::win::app_name(pid).unwrap_or_default(); } if key.starts_with("openvr.tool.steamvr_environments") { name = "SteamVR Home".into(); }
        Some((tidy(&name), key))
    };
    let mut l = sh.live.lock().unwrap(); let t = &mut l.x.hub; t.seen = Some(Instant::now()); t.sys = sys;
    if pid == 0 { t.app.clear(); t.key.clear(); t.pid = 0; } else if let Some((name, key)) = found { t.app = name; t.key = key; t.pid = pid; }
}
/// Seconds since 1970 by this PC's clock.
fn local() -> i64 {
    let utc = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    // Every time zone is a whole number of quarter hours away.
    #[cfg(windows)] { let (h, m) = crate::win::clock(); let here = crate::win::day() * DAY + h as i64 * 3600 + m as i64 * 60; return utc + ((here - utc) as f64 / 900.0).round() as i64 * 900; }
    #[cfg(not(windows))] utc
}
fn file() -> std::path::PathBuf { crate::log::dir().join("vr.json") }
/// Nothing when the file is there but cannot be opened, so it is not written over either.
fn load() -> Option<Vec<Session>> {
    let p = file(); let big = std::fs::metadata(&p).map(|m| m.len() > 4_000_000).unwrap_or(false);
    let r = if big { Err("too big".to_string()) } else { match std::fs::read(&p) { Ok(b) => Book::read(&String::from_utf8_lossy(&b)), Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(vec![]), Err(e) => { crate::log::write(&format!("time in VR: {e}")); return None; } } };
    match r { Ok(v) => Some(v), Err(e) => { crate::log::write(&format!("time in VR unreadable, starting fresh: {e}")); std::fs::rename(&p, crate::log::dir().join("vr-broken.json")).ok().map(|_| vec![]) } }
}
static WRITING: std::sync::Mutex<bool> = std::sync::Mutex::new(false);
/// WRITING is true once the old history has been read.
fn save(list: &[Session]) { let ok = WRITING.lock().unwrap(); if !*ok { return; } let tmp = crate::log::dir().join("vr.tmp"); if let Err(e) = std::fs::write(&tmp, Book::text(list)).and_then(|_| std::fs::rename(&tmp, file())) { crate::log::write(&format!("could not save time in VR: {e}")); } }
/// The last minute, on the way out.
pub fn bye(sh: &Shared) { if !sh.settings.lock().unwrap().x.hub.on { return; } let v = sh.live.lock().unwrap().x.hub.book.list.clone(); save(&v); }
pub fn run(sh: Shared) {
    if cfg!(feature = "quest") { return; }
    if let Some(v) = load() { sh.live.lock().unwrap().x.hub.book.list = v; *WRITING.lock().unwrap() = true; }
    let (mut last, mut saved, mut told) = (Instant::now(), Instant::now(), None::<Instant>);
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let c = sh.settings.lock().unwrap().x.hub.clone(); let (at, now) = (Instant::now(), local());
        // After the PC slept, the night does not count.
        let dt = at.duration_since(last).as_secs_f64().min(5.0); last = at;
        let list = {
            let mut l = sh.live.lock().unwrap(); let idle = l.vr_idle.unwrap_or(0);
            let t = &mut l.x.hub; let (changed, rest, water) = turn(t, &c, now, at, dt, idle);
            if changed || t.save || told.map(|x| at.duration_since(x) > Duration::from_secs(5)).unwrap_or(true) { told = Some(at); t.view = sum(&t.book.list, now.div_euclid(DAY)); }
            let due = t.save || (c.on && (changed || at.duration_since(saved) > Duration::from_secs(60))); t.save = false; let list = due.then(|| t.book.list.clone());
            if rest { card(&mut l, REST); } if water { card(&mut l, WATER); } list
        };
        if let Some(v) = list { saved = at; save(&v); }
    }
}
/// One second of everything. Says whether to write, and which reminders are due.
fn turn(t: &mut State, c: &Cfg, now: i64, at: Instant, dt: f64, idle: u64) -> (bool, bool, bool) {
    if t.seen.map(|x| at.saturating_duration_since(x) > Duration::from_secs(6)).unwrap_or(false) { t.app.clear(); t.key.clear(); t.pid = 0; }
    t.resting = !t.app.is_empty() && idle >= RESTING; let here = !t.app.is_empty() && !t.resting; t.away = if here { 0.0 } else { t.away + dt };
    let app = t.app.clone(); let changed = t.book.tick(now, here.then_some(app.as_str()), dt, c.on);
    (changed, t.rest.tick(c.rest, here, t.away >= 300.0, dt, at), t.water.tick(c.water, here, t.away >= 1800.0, dt, at))
}
/// 1h 12m, short enough for the chatbox.
fn span(secs: f64) -> String { let m = (secs / 60.0) as u64; if m < 60 { format!("{m}m") } else { format!("{}h {}m", m / 60, m % 60) } }
/// The chatbox line of a part that belongs here. Nothing when there is nothing to say.
pub fn line(id: &str, c: &crate::lines::Ctx) -> Option<String> {
    let t = &c.l.x.hub; if id != "vrtime" || t.app.is_empty() { return None; }
    let time = t.book.cur.as_ref().filter(|s| s.app == t.app).map(|s| span(s.secs)).unwrap_or("0m".into());
    let says = match c.s.x.hub.show.as_str() { "app" => t.app.clone(), "time" => format!("{time} in VR"), _ => format!("{} {time}", t.app) };
    Some(if matches!(c.tight, 3..=5) { says } else { format!("🎮 {says}") })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn s(app: &str, start: i64, secs: f64) -> Session { Session { app: app.into(), start, secs, end: start + secs as i64 } }
    #[test] fn sessions() {
        let mut b = Book::default(); let t0 = 20000 * DAY; for i in 0..20 { let new = b.tick(t0 + i, Some("VRChat"), 1.0, true); assert_eq!(new, i == 0); }
        assert_eq!((b.list.len(), b.list[0].secs), (1, 20.0)); assert!(b.tick(t0 + 20, None, 1.0, true)); assert!(!b.tick(t0 + 21, None, 1.0, true));
        // A short break or a crash carries on, a long one does not.
        b.tick(t0 + 200, Some("VRChat"), 1.0, true); assert_eq!((b.list.len(), b.list[0].secs), (1, 21.0)); for i in 0..20 { b.tick(t0 + 900 + i, Some("VRChat"), 1.0, true); } assert_eq!(b.list.len(), 2);
        // Another app is its own session, a blip is none.
        for i in 0..5 { b.tick(t0 + 930 + i, Some("Beat Saber"), 1.0, true); } assert_eq!(b.list.len(), 2);
        // The program was closed and opened again.
        let mut c = Book { list: b.list.clone(), ..Default::default() }; c.tick(t0 + 1000, Some("VRChat"), 1.0, true); assert_eq!((c.list.len(), c.list[1].secs), (2, 21.0));
        // Nothing is kept while it is off, but the time still runs.
        let mut d = Book::default(); for i in 0..30 { d.tick(t0 + i, Some("VRChat"), 1.0, false); } assert!(d.list.is_empty()); assert_eq!(d.cur.unwrap().secs, 30.0);
        let mut e = Book { list: (0..KEEP as i64).map(|i| s("a", i * 1000, 60.0)).collect(), ..Default::default() }; for i in 0..20 { e.tick(t0 + i, Some("b"), 1.0, true); } assert_eq!(e.list.len(), KEEP); assert_eq!(e.list[KEEP - 1].app, "b");
        // The clock was set back.
        let mut f = Book { list: vec![s("a", t0, 60.0)], ..Default::default() }; f.tick(t0 - 9000, Some("a"), 1.0, true); assert_eq!(f.cur.unwrap().start, t0 - 9000);
    }
    #[test] fn sums() {
        let d = 20000; let l = vec![s("Old", (d - 40) * DAY, 9000.0), s("VRChat", (d - 2) * DAY + 100, 700.0), s("Beat Saber", (d - 1) * DAY + DAY - 1200, 1500.0), s("VRChat", d * DAY + 5000, 100.0)];
        let v = sum(&l, d); assert_eq!(v["today"], 400); assert_eq!(v["week"], j!([0, 0, 0, 0, 700, 1200, 400])); assert_eq!(v["row"], 2); assert_eq!(v["longest"], 9000); assert_eq!(v["apps"][0]["app"], "Beat Saber"); assert_eq!(v["apps"].as_array().unwrap().len(), 2); assert_eq!(v["recent"][0]["secs"], 100);
        assert_eq!(sum(&[], d)["row"], 0); let v = sum(&[s("a", d * DAY, 600.0)], d); assert_eq!(v["row"], 1);
    }
    #[test] fn files() {
        assert!(Book::read("nope").is_err()); assert!(Book::read("[]").is_err() || Book::read("[]").unwrap().is_empty());
        let v = Book::read(r#"{"sessions":[{"app":"B","start":500,"secs":60,"end":560},{"app":"A\nx","start":5,"secs":1e300,"end":-4},{"app":"","start":5,"secs":9},{"app":"C","start":-99999999999999,"secs":9},7,{"app":4}]}"#).unwrap();
        assert_eq!(v.iter().map(|s| s.app.as_str()).collect::<Vec<_>>(), ["A x", "B"]); assert_eq!(v[0].secs, LONG); assert_eq!(v[0].end, 5); assert_eq!(Book::read(&Book::text(&v)).unwrap(), v); assert!(v[0].days().len() <= 4);
        let c = csv(&[s("=cmd \"x\"", 20810 * DAY + 3660, 90.0)]); assert_eq!(c, "\u{feff}App,Started,Minutes\r\n\"'=cmd \"\"x\"\"\",2026-12-23 01:01,1.5\r\n");
        assert_eq!(tidy(&"é".repeat(500)).chars().count(), 60);
    }
    #[test] fn nudges() {
        let now = Instant::now(); let mut n = Nudge::default(); assert!(!n.tick(0, true, false, 1.0, now)); assert_eq!(n.json()["left"], Value::Null);
        for _ in 0..599 { assert!(!n.tick(10, true, false, 1.0, now)); } assert!(!n.tick(10, false, false, 5.0, now)); assert!(n.tick(10, true, false, 1.0, now)); assert_eq!(n.json(), j!({"left": 10, "due": true}));
        n.took(10); assert!(n.due.is_none()); let mut n = Nudge::default(); n.tick(60, true, false, 1.0, now); n.later(); assert_eq!(n.json()["left"], 10); n.tick(60, true, true, 0.0, now); assert_eq!(n.json()["left"], 60); n.tick(20, true, false, 0.0, now); assert_eq!(n.json()["left"], 20); n.tick(90, true, false, 0.0, now); assert_eq!(n.json()["left"], 90);
    }
    #[test] fn turns() {
        let mut t = State { app: "VRChat".into(), seen: Some(Instant::now()), ..Default::default() }; let c = Cfg { on: true, rest: 10, ..Default::default() }; let at = Instant::now();
        assert_eq!(turn(&mut t, &c, 1000, at, 1.0, 0), (true, false, false)); assert!(!t.resting); turn(&mut t, &c, 1001, at, 1.0, 90); assert!(t.resting); assert_eq!(json(&t, &c)["secs"], 1);
        turn(&mut t, &c, 1010, at + Duration::from_secs(9), 1.0, 0); assert_eq!(t.app, ""); assert_eq!(json(&t, &c)["app"], "");
    }
    #[test] fn links() {
        let on = |i: usize| { let mut p = [false; 5]; p[i] = true; p }; let no = [false; 5];
        for (sys, p, want) in [("oculus", on(1), "Meta Link"), ("oculus", on(3), "Meta Link"), ("oculus", on(0), "Virtual Desktop"), ("lighthouse", on(3), "SteamVR"), ("vrlink", on(3), "Steam Link"), ("oculus", on(2), "ALVR"), ("", no, "SteamVR")] { assert_eq!(link(sys, &p), want, "{sys}"); }
    }
    #[test] fn says() {
        let mut st = crate::settings::Settings::default(); let mut l = crate::live::Live::default(); let go = |s: &crate::settings::Settings, l: &crate::live::Live, tight| line("vrtime", &crate::lines::Ctx { s, l, now: Instant::now(), vr: true, short: false, song: 0, tight });
        assert_eq!(go(&st, &l, 0), None); l.x.hub.app = "VRChat".into(); l.x.hub.book.cur = Some(s("VRChat", 0, 4360.0)); assert_eq!(go(&st, &l, 0).unwrap(), "🎮 VRChat 1h 12m"); assert_eq!(go(&st, &l, 3).unwrap(), "VRChat 1h 12m");
        st.x.hub.show = "time".into(); assert_eq!(go(&st, &l, 0).unwrap(), "🎮 1h 12m in VR"); st.x.hub.show = "app".into(); assert_eq!(go(&st, &l, 0).unwrap(), "🎮 VRChat"); st.x.hub.show = "x".into(); st.x.hub.rest = 3; st.x.hub.water = 0; st.x.hub.fix(); assert_eq!((st.x.hub.show.as_str(), st.x.hub.rest, st.x.hub.water), ("both", 10, 0));
    }
}
