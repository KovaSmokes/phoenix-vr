//! Small cards in the headset and notes on the desktop: who came, a new world, time for a break, a battery that is running out.
#![cfg_attr(feature = "quest", allow(dead_code))]
use crate::engine::Shared;
use crate::radar::Radar;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::collections::{HashSet, VecDeque};
use std::time::{Duration, Instant};
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { pub on: bool, /// Where: a card in the headset or a Windows notification. Out loud is a choice of the voice area.
    pub vr: bool, pub desk: bool, /// What about. breaks is for the reminders from My VR.
    pub joins: bool, pub leaves: bool, pub world: bool, pub breaks: bool, pub battery: bool, /// Percent that counts as low.
    pub low: u8, pub secs: f32, /// Meters: away from the face, below the eyes, to the side, and how wide.
    pub dist: f32, pub below: f32, pub side: f32, pub wide: f32, /// 0 is solid.
    pub clear: f32, pub size: f32 }
impl Default for Cfg { fn default() -> Self { Cfg { on: false, vr: true, desk: false, joins: true, leaves: false, world: true, breaks: true, battery: true, low: 20, secs: 6.0, dist: 1.1, below: 0.32, side: 0.0, wide: 0.42, clear: 0.0, size: 26.0 } } }
impl Cfg { pub fn fix(&mut self) {
    let d = Cfg::default(); let c = |v: &mut f32, a: f32, b: f32, d: f32| *v = if v.is_finite() { v.clamp(a, b) } else { d }; self.low = self.low.clamp(5, 50);
    c(&mut self.secs, 2.0, 20.0, d.secs); c(&mut self.dist, 0.5, 3.0, d.dist); c(&mut self.below, 0.0, 1.0, d.below); c(&mut self.side, -1.0, 1.0, d.side); c(&mut self.wide, 0.2, 1.0, d.wide); c(&mut self.clear, 0.0, 0.8, d.clear); c(&mut self.size, 16.0, 48.0, d.size);
} }
/// What a card is about: j joined, l left, w new world, b battery, d water, r anything else worth a bell.
type Item = (char, String);
const WAIT: usize = 5;
#[derive(Default)]
pub struct State { /// Other areas push here: an icon and a short text. 'd' or a drop is water, everything else gets a bell.
    pub queue: Vec<(char, String)>, /// Waiting for the headset.
    cards: VecDeque<(char, String, Instant)>, /// The newest one, for the watch.
    pub last: Option<(char, String, Instant)>, recent: VecDeque<(char, String, Instant)>, test: bool }
pub fn json(t: &State, _: &Cfg) -> Value { j!({"recent": t.recent.iter().map(|r| j!({"icon": r.0, "text": r.1, "ago": r.2.elapsed().as_secs() / 60})).collect::<Vec<_>>()}) }
/// "test" shows one the way it is set up, "forget" empties the list on the page.
pub fn command(sh: &Shared, what: &str, _: &Value) { let mut l = sh.live.lock().unwrap(); match what { "test" => l.x.alert.test = true, "forget" => { l.x.alert.recent.clear(); l.x.alert.last = None; } _ => {} } }
fn names(v: &[String], what: &str) -> String { match v { [a] => format!("{a} {what}"), [a, b] => format!("{a} and {b} {what}"), [a, b, r @ ..] => format!("{a}, {b} and {} more {what}", r.len()), [] => String::new() } }
/// Turns what VRChat's log and SteamVR say into news.
#[derive(Default)]
struct Seen { start: Option<Instant>, world: String, worlds: u32, at: Option<Instant>, me: Option<Instant>, people: HashSet<String>, came: Vec<String>, went: Vec<String>, since: Option<Instant>, low: HashSet<(char, String)> }
impl Seen {
    fn step(&mut self, r: &Radar, gear: &[(char, String, u8)], c: &Cfg, now: Instant) -> Vec<Item> {
        let mut out = vec![]; let old = |t: Option<Instant>, s: u64| t.map(|t| now.duration_since(t) >= Duration::from_secs(s)).unwrap_or(true);
        // Right after the start the whole log is read, and none of that is news.
        let start = *self.start.get_or_insert(now); let fresh = !old(Some(start), 6);
        if r.world != self.world || r.worlds != self.worlds { self.world = r.world.clone(); self.worlds = r.worlds; self.at = Some(now); self.me = None; self.people.clear(); self.came.clear(); self.went.clear(); self.since = None; if c.world && !fresh && !r.world.is_empty() { out.push(('w', crate::compose::clip(&r.world, 60))); } }
        // Everybody already in the room is named on the way in. The person's own name is among them, and nobody "meets" themselves.
        let new: Vec<String> = r.people.iter().filter(|p| !self.people.contains(*p)).cloned().collect(); let known = !r.met.is_empty() || r.people.len() == 1; for p in &new { if known && !r.met.contains(p) { self.me = Some(now); } }
        let quiet = fresh || !old(self.at, 20) || !old(self.me.or(Some(start)), 5);
        for p in new { self.people.insert(p.clone()); if quiet || !r.met.contains(&p) { continue; } if let Some(i) = self.went.iter().position(|x| *x == p) { self.went.remove(i); } else { self.came.push(p); } self.since.get_or_insert(now); }
        if self.people.len() != r.people.len() { let gone: Vec<String> = self.people.iter().filter(|p| !r.people.contains(*p)).cloned().collect(); for p in gone { self.people.remove(&p); if quiet || !r.met.contains(&p) { continue; } if let Some(i) = self.came.iter().position(|x| *x == p) { self.came.remove(i); } else { self.went.push(p); } self.since.get_or_insert(now); } }
        // Waits a moment, so a group arriving together is one card and leaving a world does not list everybody in it.
        if self.since.is_some() && old(self.since, 2) { self.since = None; let short = |v: &mut Vec<String>| { let mut v: Vec<String> = std::mem::take(v).iter().map(|n| crate::compose::clip(n, 24)).collect(); v.sort(); v }; let (came, went) = (short(&mut self.came), short(&mut self.went)); if c.joins && !came.is_empty() { out.push(('j', names(&came, "joined"))); } if c.leaves && !went.is_empty() { out.push(('l', names(&went, "left"))); } }
        let mut low = vec![]; for (k, n, p) in gear { let id = (*k, n.clone()); if *p >= c.low.saturating_add(10) { self.low.remove(&id); } else if *p <= c.low && self.low.insert(id) { low.push((match k { 'h' => "headset".into(), 'c' if n != "controller" => format!("{n} controller"), 't' if n != "tracker" => format!("{n} tracker"), _ => n.clone() }, p)); } }
        if c.battery && !low.is_empty() { let mut t: String = if let [(n, p)] = &low[..] { format!("{n} battery at {p}%") } else { format!("low battery: {}", low.iter().map(|(n, p)| format!("{n} {p}%")).collect::<Vec<_>>().join(", ")) }; if let Some(f) = t.get(..1).map(|f| f.to_uppercase()) { t.replace_range(..1, &f); } out.push(('b', t)); }
        out
    }
}
pub fn run(sh: Shared) {
    if cfg!(feature = "quest") { return; } let mut seen = Seen::default();
    loop {
        std::thread::sleep(Duration::from_millis(500)); let c = sh.settings.lock().unwrap().x.alert.clone(); let now = Instant::now(); let mut out: Vec<Item> = vec![];
        {
            let mut l = sh.live.lock().unwrap(); let queue = std::mem::take(&mut l.x.alert.queue); let test = std::mem::take(&mut l.x.alert.test);
            if !c.on { l.x.alert.cards.clear(); l.x.alert.last = None; drop(l); seen = Seen::default(); std::thread::sleep(Duration::from_millis(500)); continue; }
            out.extend(seen.step(&l.radar, &l.gear, &c, now)); if c.breaks { out.extend(queue.into_iter().filter(|q| !q.1.trim().is_empty()).take(WAIT).map(|(k, t)| (if matches!(k, 'd' | '💧' | '🥤' | '🚰') { 'd' } else { 'r' }, crate::compose::clip(&t, 100)))); } if test { out.push(('r', "This is how your alerts look".into())); }
            let vr = c.vr && l.vr_idle.is_some(); let a = &mut l.x.alert;
            for (k, t) in &out { if vr { a.cards.push_back((*k, t.clone(), now)); } a.last = Some((*k, t.clone(), now)); a.recent.push_front((*k, t.clone(), now)); } while a.cards.len() > WAIT { a.cards.pop_front(); } a.recent.truncate(12);
        }
        for (_, t) in out { if c.desk { desk(&t); } crate::voice::alert(&sh, &t); }
    }
}
/// A quiet Windows notification with the app's name on it.
#[cfg(windows)]
fn desk(t: &str) { let r = (|| -> windows::core::Result<()> {
    use windows::{core::{w, HSTRING}, Data::Xml::Dom::XmlDocument, Win32::System::{Com::*, Registry::*}, UI::Notifications::*};
    static ONCE: std::sync::Once = std::sync::Once::new(); ONCE.call_once(|| unsafe { let n = crate::win::wide("Phoenix VR"); let _ = RegSetKeyValueW(HKEY_CURRENT_USER, w!("Software\\Classes\\AppUserModelId\\Kova.PhoenixVR"), w!("DisplayName"), REG_SZ.0, Some(n.as_ptr() as _), (n.len() * 2) as u32); }); unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let x = XmlDocument::new()?; x.LoadXml(&HSTRING::from("<toast><visual><binding template=\"ToastGeneric\"><text/></binding></visual><audio silent=\"true\"/></toast>"))?; let text = x.SelectSingleNode(&HSTRING::from("//text"))?; text.AppendChild(&x.CreateTextNode(&HSTRING::from(t))?)?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from("Kova.PhoenixVR"))?.Show(&ToastNotification::CreateToastNotification(&x)?)?; Ok(()) })(); if let Err(e) = r { static TOLD: std::sync::Once = std::sync::Once::new(); TOLD.call_once(|| crate::log::write(&format!("alerts: Windows would not show a notification: {e}"))); } }
#[cfg(not(windows))]
fn desk(t: &str) { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(crate::log::dir().join("notes.txt")) { let _ = writeln!(f, "{t}"); } }
/// What this area does in SteamVR. See vrkit.rs.
#[cfg(not(feature = "quest"))]
pub fn guest() -> Option<Box<dyn crate::vrkit::Guest>> { Some(Box::new(shown::Cards::default())) }
#[cfg(not(feature = "quest"))]
pub use shown::tidy;
#[cfg(not(feature = "quest"))]
mod shown {
    use super::*;
    use crate::panel::{mix, place, Paint, Pic, Rgb, HEART, M};
    use crate::vrkit::{Guest, Snap, Spot, Stage};
    use crate::watch::{colors, plain, Shape};
    /// One size for every card. What is not used stays see-through.
    const W: f32 = 400.0; const H: f32 = 148.0;
    /// In front of the head and turned to face the eyes.
    pub fn spot(c: &Cfg) -> M { let far = c.dist.hypot(c.side); place([c.side * 100.0, -c.below * 100.0, -c.dist * 100.0], [-c.below.atan2(far).to_degrees(), (-c.side).atan2(c.dist).to_degrees(), 0.0]) }
    /// Two lines at most, cut with dots.
    pub fn lines(t: &str, size: f32, room: f32) -> Vec<String> {
        let fits = |t: &str| Pic::wide(t, size, true) <= room; let mut v: Vec<String> = vec![]; let mut now = String::new(); let mut left: VecDeque<String> = t.split_whitespace().map(String::from).collect();
        while let Some(w) = left.pop_front() {
            let next = if now.is_empty() { w.clone() } else { format!("{now} {w}") }; if fits(&next) { now = next; continue; }
            if now.is_empty() { let mut c: Vec<char> = w.chars().collect(); let mut rest = vec![]; while c.len() > 1 && !fits(&c.iter().collect::<String>()) { if let Some(x) = c.pop() { rest.insert(0, x); } } now = c.iter().collect(); if !rest.is_empty() { left.push_front(rest.iter().collect()); } } else { left.push_front(w); }
            if v.len() == 1 && !left.is_empty() { let mut c: Vec<char> = now.chars().collect(); while !c.is_empty() && !fits(&(c.iter().collect::<String>() + "…")) { c.pop(); } v.push(c.iter().collect::<String>().trim_end().to_string() + "…"); return v; }
            if !left.is_empty() { v.push(std::mem::take(&mut now)); }
        }
        if !now.is_empty() { v.push(now); } v
    }
    /// What can be written with the letters there are. A name that cannot becomes somebody.
    pub fn tidy(icon: char, t: &str) -> String {
        let who = matches!(icon, 'j' | 'l'); let v: Vec<String> = t.split_whitespace().map(|w| { let p = plain(w); if p.is_empty() && who { "somebody".into() } else { p } }).filter(|w| !w.is_empty()).collect(); let mut v = v; v.dedup();
        let mut t = v.join(" "); if t.is_empty() { t = if icon == 'w' { "A new world" } else { "Something new" }.into(); } if t.starts_with("somebody") { t.replace_range(..1, "S"); } t
    }
    pub fn card(icon: char, t: &str, size: f32, p: &Paint) -> Pic {
        let mut c = Pic::new(W, H); let t = tidy(icon, t); let z = (size * 1.35).clamp(30.0, 46.0); let l = lines(&t, size, W - z - 56.0); let step = size * 1.24;
        let wide = l.iter().map(|x| Pic::wide(x, size, true)).fold(0.0, f32::max) + z + 52.0; let tall = (step * l.len() as f32).max(z) + 24.0; let (x, y) = ((W - wide) / 2.0, (H - tall) / 2.0); let edge = mix(p.back, p.ink, 0.22); c.boxed([x, y, wide, tall], 22.0, edge, 1.0); c.boxed([x + 1.5, y + 1.5, wide - 3.0, tall - 3.0], 20.5, p.back, 1.0);
        let col: Rgb = match icon { 'j' => [0x6f, 0xd1, 0x9f], 'l' => mix(p.back, p.ink, 0.66), 'b' => HEART, 'd' => [0x7a, 0xbd, 0xf2], _ => p.accent }; let shape = match icon { 'j' => Shape::Person(true), 'l' => Shape::Person(false), 'w' => Shape::World, 'b' => Shape::Battery(15), 'd' => Shape::Drop, _ => Shape::Bell };
        shape.draw(&mut c, x + 18.0, y + tall / 2.0 - z / 2.0 + if icon == 'b' { z * 0.15 } else { 0.0 }, z, col, p.back); let mut b = y + tall / 2.0 - step * l.len() as f32 / 2.0 + size * 0.96; for t in &l { c.text(t, x + z + 32.0, b, size, true, p.ink, 0.0, W); b += step; } c
    }
    #[derive(Default)]
    pub struct Cards { pub now: Option<(Instant, Cfg, f32)>, up: bool }
    impl Cards { fn hide(&mut self, k: &mut dyn Stage) { self.now = None; if self.up { if let Some(i) = k.sheet("alert", "Phoenix VR alerts", 20) { k.show(i, false); } self.up = false; } } }
    impl Guest for Cards {
        fn name(&self) -> &'static str { "alerts" }
        fn wants(&self, sh: &Shared) -> bool { let s = sh.settings.lock().unwrap(); s.x.alert.on && s.x.alert.vr }
        fn tick(&mut self, k: &mut dyn Stage, s: &Snap, sh: &Shared) -> u64 {
            if s.dash { self.hide(k); return 300; }
            if self.now.is_none() {
                let next = { let mut l = sh.live.lock().unwrap(); let a = &mut l.x.alert; while a.cards.front().map(|c| s.now.saturating_duration_since(c.2) > Duration::from_secs(60)).unwrap_or(false) { a.cards.pop_front(); } let more = a.cards.len() > 1; a.cards.pop_front().map(|c| (c, more)) };
                let Some(((icon, text, _), more)) = next else { if self.up { self.hide(k); } return 250 }; let (c, p) = { let t = sh.settings.lock().unwrap(); (t.x.alert.clone(), colors(&t)) }; let Some(i) = k.sheet("alert", "Phoenix VR alerts", 20) else { return 1000 };
                k.alpha(i, 0.0); k.paint(i, &card(icon, &text, c.size, &p)); k.put(i, Spot::Head, &spot(&c), c.wide); k.show(i, true); self.up = true; let secs = if more { c.secs.min(3.0) } else { c.secs }; self.now = Some((s.now, c, secs));
            }
            let Some((at, c, secs)) = &self.now else { return 250 }; let t = s.now.saturating_duration_since(*at).as_secs_f32(); let full = 1.0 - c.clear; let Some(i) = k.sheet("alert", "Phoenix VR alerts", 20) else { return 1000 };
            if t >= *secs { self.hide(k); return 100; } k.alpha(i, full * (t / 0.15).min((secs - t) / 0.3).clamp(0.0, 1.0));
            // Only the way in and out is smooth. In between there is nothing to do.
            if t < 0.15 || secs - t <= 0.3 { 22 } else { (((secs - t - 0.3) * 1000.0) as u64).clamp(11, 200) }
        }
        fn leave(&mut self, k: &mut dyn Stage, _: &Shared) { self.hide(k); }
    }
}
#[cfg(all(test, not(feature = "quest")))]
mod tests {
    use super::{shown::*, *};
    use crate::{panel::{facing, Paint}, settings::Settings, vrkit::{snap, Fake, Guest, Spot}};
    fn join(r: &mut Radar, p: &str, t: &str) { r.line(&format!("2026.12.23 {t} Debug      -  [Behaviour] OnPlayerJoined {p} (usr_{p})"), true); }
    fn left(r: &mut Radar, p: &str) { r.line(&format!("2026.12.23 00:50:00 Debug      -  [Behaviour] OnPlayerLeft {p} (usr_{p})"), true); }
    fn enter(r: &mut Radar, w: &str) { r.line(&format!("2026.12.23 00:38:12 Debug      -  [Behaviour] Entering Room: {w}"), true); }
    #[test] fn news() {
        let c = Cfg { leaves: true, ..Default::default() }; let mut r = Radar::default(); r.line("2026.12.23 00:38:01 Debug      -  User Authenticated: Kova (usr_1)", true); let mut s = Seen::default(); let t = Instant::now(); let at = |n: u64| t + Duration::from_secs(n);
        enter(&mut r, "First"); join(&mut r, "Kova", "00:38:13"); join(&mut r, "Old", "00:38:13"); assert!(s.step(&r, &[], &c, t).is_empty(), "the log so far is not news"); assert!(s.step(&r, &[], &c, at(8)).is_empty());
        enter(&mut r, "Rooftop"); assert_eq!(s.step(&r, &[], &c, at(30)), [('w', "Rooftop".into())]); for p in ["A", "B", "Kova"] { join(&mut r, p, "00:38:20"); } assert!(s.step(&r, &[], &c, at(32)).is_empty()); assert!(s.step(&r, &[], &c, at(60)).is_empty(), "already there");
        for p in ["Robin", "Sam", "Alex", "Zoe"] { join(&mut r, p, "00:40:00"); } assert!(s.step(&r, &[], &c, at(61)).is_empty()); assert_eq!(s.step(&r, &[], &c, at(63)), [('j', "Alex, Robin and 2 more joined".into())]);
        left(&mut r, "Sam"); s.step(&r, &[], &c, at(70)); assert_eq!(s.step(&r, &[], &c, at(72)), [('l', "Sam left".into())]);
        // Everybody "leaves" when the person does. That is not news.
        for p in ["A", "B", "Robin"] { left(&mut r, p); } s.step(&r, &[], &c, at(80)); r.line("2026.12.23 00:51:00 Debug      -  [Behaviour] OnLeftRoom", true); assert!(s.step(&r, &[], &c, at(81)).is_empty()); assert!(s.step(&r, &[], &c, at(90)).is_empty());
        // The same world again counts as new, and a slow load does not announce the room.
        enter(&mut r, "Rooftop"); assert_eq!(s.step(&r, &[], &c, at(100)).len(), 1); for p in ["A", "B", "Kova"] { join(&mut r, p, "00:39:20"); } s.step(&r, &[], &c, at(140)); assert!(s.step(&r, &[], &c, at(150)).is_empty());
        let g = |n: u8| vec![('h', "headset".to_string(), n), ('c', "left".to_string(), 90)]; assert_eq!(s.step(&r, &g(20), &c, at(200)), [('b', "Headset battery at 20%".into())]); assert!(s.step(&r, &g(19), &c, at(201)).is_empty()); s.step(&r, &g(40), &c, at(202)); assert_eq!(s.step(&r, &g(12), &c, at(203)).len(), 1);
        let off = Cfg { joins: false, world: false, battery: false, ..Default::default() }; enter(&mut r, "Else"); assert!(s.step(&r, &g(5), &off, at(300)).is_empty());
    }
    #[test] fn words() { assert_eq!(names(&["A".into()], "joined"), "A joined"); assert_eq!(names(&["A".into(), "B".into()], "left"), "A and B left"); assert_eq!(lines("Robin joined", 26.0, 300.0), ["Robin joined"]); let l = lines(&"word ".repeat(80), 26.0, 300.0); assert!(l.len() == 2 && l[1].ends_with('…')); for s in [16.0, 48.0] { for l in lines(&"W".repeat(200), s, 280.0) { assert!(crate::panel::Pic::wide(&l, s, true) <= 281.0, "{l}"); } } assert!(lines("", 20.0, 300.0).is_empty()); assert_eq!(lines("one two", 26.0, crate::panel::Pic::wide("one two", 26.0, true) - 1.0), ["one", "two"]); }
    #[test] fn letters() { assert_eq!(tidy('j', "日本 joined"), "Somebody joined"); assert_eq!(tidy('j', "Sam and 日本 語 joined"), "Sam and somebody joined"); assert_eq!(tidy('w', "日本"), "A new world"); assert_eq!(tidy('w', "Cozy 🌙 Room"), "Cozy Room"); }
    #[test] fn in_front() { for side in [-1.0, 0.0, 0.6] { let m = spot(&Cfg { side, ..Default::default() }); assert!(facing(&m, [0.0; 3]) > 0.999, "{side} {m:?}"); assert!(m[1][1] > 0.8 && m[2][3] < 0.0 && m[0][0] > 0.5, "upright, {m:?}"); } }
    #[test] fn cards() {
        let mut set = Settings::default(); set.x.alert.on = true; set.x.alert.clear = 0.2; let sh = Shared::new(set); let mut g = Cards::default(); let mut k = Fake::default(); let mut s = snap(); assert!(g.wants(&sh)); assert!(g.tick(&mut k, &s, &sh) >= 200); assert!(k.sheets.is_empty(), "nothing is made until there is something to show");
        for n in ["one", "two"] { sh.live.lock().unwrap().x.alert.cards.push_back(('j', n.into(), s.now)); } let (mut ticks, mut top) = (0, 0.0f32); let from = s.now;
        while g.now.is_some() || !sh.live.lock().unwrap().x.alert.cards.is_empty() { let ms = g.tick(&mut k, &s, &sh); s.now += Duration::from_millis(ms); ticks += 1; if k.sheets[0].1 { top = top.max(k.sheets[0].4); } assert!(ticks < 200); }
        let took = s.now.duration_since(from).as_secs_f32(); assert!((8.9..10.0).contains(&took), "3 s for the first because one waits, then 6: {took}"); assert_eq!(k.sheets[0].2, 2, "one picture each"); assert!(!k.sheets[0].1); assert!((top - 0.8).abs() < 0.01); assert!(matches!(k.sheets[0].3, Some((Spot::Head, _, w)) if w == 0.42));
        sh.live.lock().unwrap().x.alert.cards.push_back(('j', "old".into(), s.now)); s.now += Duration::from_secs(90); g.tick(&mut k, &s, &sh); assert_eq!(k.sheets[0].2, 2, "old news is dropped");
        sh.live.lock().unwrap().x.alert.cards.push_back(('w', "x".into(), s.now)); g.tick(&mut k, &s, &sh); assert!(k.sheets[0].1); s.dash = true; g.tick(&mut k, &s, &sh); assert!(!k.sheets[0].1);
    }
    #[test] fn numbers() { let mut c = Cfg { secs: f32::INFINITY, dist: 0.0, size: 900.0, low: 0, ..Default::default() }; c.fix(); assert_eq!((c.secs, c.dist, c.size, c.low), (6.0, 0.5, 48.0, 5)); }
    #[test] fn pictures() {
        let p = Paint { back: [0x14, 0x15, 0x18], ink: [0xed, 0xed, 0xf0], accent: [0xc9, 0xb8, 0xff] }; for (n, (i, t, z)) in [('j', "Robin joined", 26.0), ('l', "Sam left", 26.0), ('w', "The Great Pug and a long world name that goes on", 26.0), ('b', "Low battery: headset 15%, left controller 12%", 26.0), ('d', "Time for some water", 16.0), ('r', "Time for a break, stretch a little", 48.0), ('j', "日本 joined", 26.0)].into_iter().enumerate() { let c = card(i, t, z, &p); assert_eq!((c.w, c.h), (800, 296)); if let Ok(d) = std::env::var("PANEL_OUT") { std::fs::write(format!("{d}/a{n}.{}x{}.rgba", c.w, c.h), &c.px).unwrap(); } }
    }
}
