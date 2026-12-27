//! Whole chatboxes to switch between: by hand, by world, by person, by VR app or by the clock. And messages that send themselves.
use crate::engine::Shared;
use crate::live::Live;
use crate::settings::{Feature, Settings};
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Map, Value};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
#[derive(Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Preset { pub id: String, pub name: String, /// The part of the settings it brings back: features, sep, layout, status, and x.style, x.frame, x.looks, x.talk.
    pub data: Value, /// When it comes on by itself. Empty means never.
    pub world: String, pub person: String, pub app: String, /// 0 is Sunday. from and to are 22:00.
    pub days: Vec<u8>, pub from: String, pub to: String, /// Higher wins when two fit.
    pub first: u8 }
#[derive(Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Auto { pub id: String, pub on: bool, /// timed, idle
    pub kind: String, pub text: String, pub every: u32, pub secs: u32, pub first: u8 }
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { pub list: Vec<Preset>, pub auto: Vec<Auto>, pub by_world: bool, pub by_person: bool, pub by_app: bool, pub by_time: bool, /// Brings the person's own chatbox back when nothing fits any more.
    pub back: bool, /// The one in use, and what was there before it came by itself.
    pub now: String, pub before: Value, /// What put it on: world, person, app, time, or nothing when it was a hand.
    pub by: String, /// The chatbox right after it was put on, to tell later what somebody changed by hand.
    pub laid: Value, /// The preset picked by hand that one by itself came on top of: {now, laid, data}.
    pub under: Value }
impl Default for Cfg { fn default() -> Self { Cfg { list: vec![], auto: vec![], by_world: false, by_person: false, by_app: false, by_time: false, back: true, now: String::new(), before: Value::Null, by: String::new(), laid: Value::Null, under: Value::Null } } }
const MOST: usize = 40;
/// Letters one kept chatbox may take. All of them together still fit in one message from the window.
const BIG: usize = 45_000;
const CODE: &str = "PHX-P1-";
const CODE_MAX: usize = 16 * 1024;
/// So that walking through three worlds in a row does not change the chatbox three times.
const WAIT: Duration = Duration::from_secs(5);
impl Cfg { pub fn fix(&mut self) {
    let cut = |t: &mut String, n: usize| *t = crate::compose::clip(&t.replace(['\r', '\n'], " "), n);
    self.list.truncate(MOST); let mut seen = HashSet::new();
    for p in &mut self.list {
        for (t, n) in [(&mut p.id, 24), (&mut p.name, 40), (&mut p.world, 80), (&mut p.person, 80), (&mut p.app, 60), (&mut p.from, 5), (&mut p.to, 5)] { cut(t, n); }
        while p.id.is_empty() || !seen.insert(p.id.clone()) { p.id = id(); }
        p.days.retain(|d| *d < 7); p.days.sort(); p.days.dedup(); p.first = p.first.min(9); if !p.data.is_object() || p.data.to_string().len() > BIG { p.data = Value::Null; }
    }
    self.auto.truncate(20); let mut seen = HashSet::new();
    for a in &mut self.auto {
        cut(&mut a.id, 24); cut(&mut a.text, 144); while a.id.is_empty() || !seen.insert(a.id.clone()) { a.id = id(); }
        if !["timed", "idle"].contains(&a.kind.as_str()) { a.kind = "timed".into(); }
        a.every = if a.every == 0 { 30 } else { a.every.min(1440) }; a.secs = if a.secs == 0 { 10 } else { a.secs.clamp(3, 600) }; a.first = a.first.min(9);
    }
    cut(&mut self.now, 24); if !["world", "person", "app", "time"].contains(&self.by.as_str()) { self.by.clear(); }
    for v in [&mut self.before, &mut self.laid, &mut self.under] { if !v.is_object() { *v = Value::Null; } }
} }
fn id() -> String { format!("p{:08x}", rand::random::<u32>()) }

// The chatbox as a value: taking it, putting it on, and finding what changed.

/// Tools and lists that belong to the person, not to one chatbox. A preset neither keeps nor changes them.
fn own(m: &str) -> &'static [&'static str] { match m { "talk" => &["phrases", "favs", "counters", "say_secs", "game_secs", "dots"], "frame" => &["big_look", "big_secs"], "looks" => &["was"], _ => &[] } }
const AREAS: [&str; 4] = ["style", "frame", "looks", "talk"];
fn val<T: Serialize>(t: &T) -> Value { serde_json::to_value(t).unwrap_or_default() }
/// The chatbox as it is set up now.
pub fn capture(s: &Settings) -> Value {
    let area = |m: &str, mut v: Value| { if let Some(o) = v.as_object_mut() { for k in own(m) { o.remove(*k); } if m == "frame" { let on = o["id"].clone(); if let Some(a) = o["mine"].as_array_mut() { a.retain(|f| f["id"] == on); } } } v };
    j!({"features": val(&s.features), "sep": s.sep, "layout": val(&s.layout), "status": val(&s.status), "x": {"style": area("style", val(&s.x.style)), "frame": area("frame", val(&s.x.frame)), "looks": area("looks", val(&s.x.looks)), "talk": area("talk", val(&s.x.talk))}})
}
/// Lays the named fields over what is there. Something of the wrong kind changes nothing.
fn over<T: Serialize + serde::de::DeserializeOwned>(t: &mut T, p: &Value) { let mut v = val(t); if let (Some(a), Some(b)) = (v.as_object_mut(), p.as_object()) { for (k, x) in b { if a.contains_key(k) { a.insert(k.clone(), x.clone()); } } } if let Ok(n) = serde_json::from_value(v) { *t = n; } }
/// Sets the chatbox up as kept. Whatever is not named stays, but parts that are not named are off.
fn apply(s: &mut Settings, d: &Value) {
    if let Some(want) = d["features"].as_array() {
        let mut left = std::mem::take(&mut s.features); let mut new: Vec<Feature> = vec![];
        for w in want.iter().take(200) { if let Some(i) = left.iter().position(|f| w["id"] == f.id.as_str()) { let mut f = left.remove(i); f.on = false; over(&mut f, w); new.push(f); } }
        for f in &mut left { f.on = false; }
        new.extend(left); s.features = new;
    }
    if let Some(t) = d["sep"].as_str() { s.sep = crate::compose::clip(t, 8); }
    if d["layout"].is_object() { over(&mut s.layout, &d["layout"]); }
    if d["status"].is_object() { over(&mut s.status, &d["status"]); }
    for m in AREAS {
        let Some(o) = d["x"][m].as_object() else { continue }; let mut o = o.clone(); for k in own(m) { o.remove(*k); }
        if m == "frame" { if let Some(Value::Array(a)) = o.remove("mine") { for f in a.into_iter().take(1) { if let Ok(f) = serde_json::from_value::<crate::frame::Mine>(f) { if !s.x.frame.mine.iter().any(|x| x.id == f.id) { s.x.frame.mine.push(f); } } } } }
        let _ = s.x.patch(m, &Value::Object(o));
    }
    if !s.status.sets.iter().any(|x| x.name == s.status.active) { s.status.active.clear(); }
    s.normalize();
}
fn key(v: &Value) -> Option<&str> { v["id"].as_str().or(v["name"].as_str()) }
/// What somebody changed between two moments, done to a third chatbox as well. Lists gain what was added and lose what was taken out.
fn carry(was: &Value, now: &Value, to: &mut Value) {
    if was == now { return; }
    match (was, now) {
        (Value::Object(a), Value::Object(b)) if to.is_object() => {
            let t = to.as_object_mut().unwrap();
            for (k, x) in b { match a.get(k) { Some(w) if t.contains_key(k) => carry(w, x, t.get_mut(k).unwrap()), Some(w) if w == x => {} _ => { t.insert(k.clone(), x.clone()); } } }
            for k in a.keys() { if !b.contains_key(k) { t.remove(k); } }
        }
        (Value::Array(a), Value::Array(b)) if to.is_array() => {
            let t = to.as_array_mut().unwrap(); let find = |l: &[Value], k: &str| l.iter().position(|x| key(x) == Some(k));
            for x in b { match key(x) {
                Some(k) => match (find(a, k), find(t, k)) { (Some(i), Some(n)) => carry(&a[i], x, &mut t[n]), (Some(i), None) if a[i] == *x => {}
                    // Messages added to a set the other chatbox does not have come along without the rest of that set.
                    (Some(i), None) => { let mut n = x.clone(); if let (Some(old), Some(m)) = (a[i]["messages"].as_array(), n["messages"].as_array_mut()) { m.retain(|y| !old.contains(y)); if m.is_empty() { continue; } } t.push(n); }
                    (None, Some(n)) => t[n] = x.clone(), (None, None) => t.push(x.clone()) },
                None => if !a.contains(x) && !t.contains(x) { t.push(x.clone()); }
            } }
            // Something taken out is only taken out there too when it was the same there.
            t.retain(|x| b.contains(x) || !a.contains(x) || key(x).map(|k| find(b, k).is_some()).unwrap_or(false));
            // The parts were put in another order.
            let ids = |l: &[Value]| l.iter().filter_map(|x| x["id"].as_str().map(String::from)).collect::<Vec<_>>();
            let o = ids(b); if o.len() == b.len() && ids(a) != o { t.sort_by_key(|x| o.iter().position(|k| x["id"] == k.as_str()).unwrap_or(usize::MAX)); }
        }
        _ => *to = now.clone(),
    }
}

// Which one is on.

/// Saves what was changed by hand into the chatbox that comes back later.
fn settle(s: &mut Settings) {
    let now = capture(s); let c = &mut s.x.preset; if c.now.is_empty() || !c.laid.is_object() { return; }
    carry(&c.laid, &now, if c.under.is_object() { &mut c.under["data"] } else { &mut c.before }); c.laid = now;
}
/// Lets go of the preset under the one that came by itself, keeping what was changed.
fn flat(s: &mut Settings) { settle(s); let c = &mut s.x.preset; if c.under.is_object() { let u = c.under.take(); carry(&u["laid"], &u["data"], &mut c.before); c.laid = Value::Null; } }
/// Puts a preset on. by is empty when somebody picked it.
fn wear(s: &mut Settings, id: &str, by: &str) -> bool {
    let Some(d) = s.x.preset.list.iter().find(|p| p.id == id).map(|p| p.data.clone()).filter(|d| d.is_object()) else { return false };
    let c = &s.x.preset;
    if !by.is_empty() && c.now == id { if !c.by.is_empty() { s.x.preset.by = by.into(); } return true; }
    if c.now.is_empty() { let b = capture(s); let c = &mut s.x.preset; c.before = b; c.under = Value::Null; }
    else if by.is_empty() { flat(s); }
    else if c.by.is_empty() { let b = capture(s); let c = &mut s.x.preset; c.under = j!({"now": c.now, "laid": c.laid, "data": b}); }
    else { settle(s); }
    apply(s, &d); let laid = capture(s); let c = &mut s.x.preset; c.now = id.into(); c.by = by.into(); c.laid = laid; true
}
/// Brings the person's own chatbox back.
fn off(s: &mut Settings) -> bool {
    if s.x.preset.now.is_empty() { return false; }
    flat(s); let b = s.x.preset.before.take(); let had = b.is_object(); if had { apply(s, &b); }
    let c = &mut s.x.preset; c.now.clear(); c.by.clear(); c.laid = Value::Null; had
}
/// Nothing fits any more: back to the preset picked by hand, or to the person's own chatbox.
fn gone(s: &mut Settings) {
    if s.x.preset.by.is_empty() || !s.x.preset.back { return; }
    if !s.x.preset.under.is_object() { off(s); return; }
    settle(s); let u = s.x.preset.under.take(); apply(s, &u["data"]);
    let c = &mut s.x.preset; c.now = u["now"].as_str().unwrap_or("").into(); c.laid = u["laid"].clone(); c.by.clear();
}

// When one comes on by itself.

/// What the rules look at. day counts from 1970, at is minutes since midnight.
struct Seen<'a> { world: &'a str, people: &'a HashSet<String>, app: &'a str, day: i64, at: u16 }
fn low(t: &str) -> String { t.trim().to_lowercase() }
fn holds(t: &str, want: &str) -> bool { let w = low(want); !w.is_empty() && low(t).contains(&w) }
fn minutes(t: &str) -> Option<u16> { let (h, m) = t.trim().split_once(':')?; let (h, m) = (h.parse::<u16>().ok()?, m.parse::<u16>().ok()?); (h < 24 && m < 60).then_some(h * 60 + m) }
/// A time past midnight belongs to the day it began on.
fn clock_fits(p: &Preset, day: i64, at: u16) -> bool {
    if p.days.is_empty() && p.from.is_empty() && p.to.is_empty() { return false; }
    let read = |t: &str| if t.trim().is_empty() { Some(0) } else { minutes(t) }; let (Some(from), Some(to)) = (read(&p.from), read(&p.to)) else { return false };
    let on = |d: i64| p.days.is_empty() || p.days.contains(&((d + 4).rem_euclid(7) as u8));
    if from < to { on(day) && at >= from && at < to } else { (on(day) && at >= from) || (on(day - 1) && at < to) }
}
#[derive(Clone, PartialEq, Debug)]
struct Pick { id: String, by: &'static str, why: String }
fn pick(c: &Cfg, n: &Seen) -> Option<Pick> {
    let mut best: Option<(u8, u8, Pick)> = None;
    for p in c.list.iter().filter(|p| p.data.is_object()) {
        let who = || n.people.iter().find(|x| !p.person.trim().is_empty() && low(x) == low(&p.person));
        let (k, by, why) = if let Some(w) = who().filter(|_| c.by_person) { (3, "person", format!("{w} is here")) } else if c.by_world && holds(n.world, &p.world) { (2, "world", format!("You are in {}", n.world)) }
            else if c.by_app && holds(n.app, &p.app) { (1, "app", format!("{} is running", n.app)) } else if c.by_time && clock_fits(p, n.day, n.at) { (0, "time", times(p)) } else { continue };
        if best.as_ref().map(|b| (p.first, k) > (b.0, b.1)).unwrap_or(true) { best = Some((p.first, k, Pick { id: p.id.clone(), by, why })); }
    }
    best.map(|b| b.2)
}
fn times(p: &Preset) -> String {
    let d: Vec<&str> = p.days.iter().filter_map(|d| ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"].get(*d as usize).copied()).collect();
    let t = match (p.from.is_empty(), p.to.is_empty()) { (true, true) => String::new(), (false, true) => format!("from {}", p.from), (true, false) => format!("until {}", p.to), _ => format!("{} to {}", p.from, p.to) };
    let d = if d.is_empty() || d.len() == 7 { "Every day".to_string() } else { d.join(", ") }; if t.is_empty() { d } else { format!("{d}, {t}") }
}
/// Acts once on every change, and only when it lasts. A choice made by hand stays until the next change.
#[derive(Default)]
struct Watch { want: Option<Pick>, since: Option<Instant>, done: Option<String>, awake: bool }
impl Watch {
    fn step(&mut self, want: Option<Pick>, now: Instant) -> Option<Option<Pick>> {
        let id = want.as_ref().map(|w| w.id.clone()); if self.since.is_none() || id != self.want.as_ref().map(|w| w.id.clone()) { self.since = Some(now); } self.want = want;
        if id == self.done || now.duration_since(self.since?) < WAIT { return None; }
        self.done = id; Some(self.want.clone())
    }
    /// Somebody chose by hand, so what fits right now has had its turn.
    fn hand(&mut self) { self.done = self.want.as_ref().map(|w| w.id.clone()); }
}
/// The VR app that runs, as My VR knows it.
fn vr_app(l: &Live, s: &Settings) -> String { let v = crate::hub::json(&l.x.hub, &s.x.hub); let a = &v["app"]; a.as_str().or(a["name"].as_str()).unwrap_or("").into() }
fn rules(sh: &Shared, now: Instant) {
    #[cfg(not(feature = "quest"))] let (h, m) = crate::win::clock(); #[cfg(feature = "quest")] let (h, m, _) = crate::win::clock_in(""); let day = crate::win::day();
    let act = {
        let mut l = sh.live.lock().unwrap(); let s = sh.settings.lock().unwrap(); let c = &s.x.preset;
        let want = if c.by_world || c.by_person || c.by_app || c.by_time { let app = if c.by_app { vr_app(&l, &s) } else { String::new() }; pick(c, &Seen { world: &l.radar.world, people: &l.radar.people, app: &app, day, at: h * 60 + m }) } else { None };
        l.x.preset.why = if c.now.is_empty() { String::new() } else if c.by.is_empty() { "You put it on".into() } else { want.as_ref().filter(|w| w.id == c.now).map(|w| w.why.clone()).unwrap_or_default() };
        let w = &mut l.x.preset.watch; if !w.awake { w.awake = true; if !c.by.is_empty() { w.done = Some(c.now.clone()); } }
        w.step(want, now)
    };
    match act { None => return, Some(Some(p)) => crate::x::change(sh, |s| { wear(s, &p.id, p.by); }), Some(None) => crate::x::change(sh, gone) }
    fresh(sh);
}
/// A new set of messages starts at its first one.
fn fresh(sh: &Shared) { let mut l = sh.live.lock().unwrap(); l.cur = 0; l.cur_at = Some(Instant::now()); }

// Messages that send themselves.

#[derive(Default)]
struct Timers { /// When each timed one was last sent, or first seen. And the ones already sent since the person went quiet.
    last: HashMap<String, (u32, Instant)>, quiet: HashSet<String>, /// The one showing now, and whether it was for being quiet.
    mine: Option<(Instant, bool)> }
/// Keeps count, and names the ones that are due with the most important first.
fn due<'a>(t: &mut Timers, all: &'a [Auto], quiet: u64, now: Instant) -> Vec<&'a Auto> {
    let on: Vec<&Auto> = all.iter().filter(|a| a.on && !a.text.trim().is_empty()).collect();
    t.last.retain(|k, _| on.iter().any(|a| a.id == *k && a.kind == "timed")); t.quiet.retain(|k| on.iter().any(|a| a.id == *k && a.kind == "idle" && quiet >= a.every as u64 * 60));
    let mut v: Vec<&Auto> = on.into_iter().filter(|a| if a.kind == "idle" { quiet >= a.every as u64 * 60 && !t.quiet.contains(&a.id) } else { let l = t.last.entry(a.id.clone()).or_insert((a.every, now)); if l.0 != a.every { *l = (a.every, now); } now.duration_since(l.1) >= Duration::from_secs(a.every as u64 * 60) }).collect();
    v.sort_by_key(|a| std::cmp::Reverse(a.first)); v
}
#[cfg(test)]
pub fn pretend(sh: &Shared, t: &str) { let at = Instant::now(); let mut l = sh.live.lock().unwrap(); l.x.show = Some(crate::x::Show { text: t.into(), at, secs: 9.0, raw: false }); l.x.preset.timers.mine = Some((at, false)); }
#[cfg(test)]
pub fn look(sh: &Shared) { autos(sh, Instant::now()); }
fn autos(sh: &Shared, now: Instant) {
    let mut g = sh.live.lock().unwrap(); let l = &mut *g; let s = sh.settings.lock().unwrap();
    if s.x.preset.auto.is_empty() && l.x.preset.timers.mine.is_none() { return; }
    // The same measure as for AFK. Unknown counts as busy.
    let quiet = if l.vr || s.force_vr { l.vr_idle.unwrap_or(0).min(l.idle) } else { l.idle }; let quiet = if quiet == u64::MAX { 0 } else { quiet };
    let mut t = std::mem::take(&mut l.x.preset.timers); let ready = due(&mut t, &s.x.preset.auto, quiet, now);
    // While heating, or in a party, the Peak has the chatbox.
    #[cfg(not(feature = "quest"))] let busy = s.peak.on && !s.peak.quiet && { let o = crate::opts::Opts(&s.opts); l.peak.session(&o, None, &s.peak.bars, 0.0).is_some() || (!s.peak.alone && l.party.lines(&o, now, &s.peak.bars, 0.0).is_some()) };
    #[cfg(feature = "quest")] let busy = false;
    if let Some((at, idle)) = t.mine {
        if l.x.show.as_ref().map(|x| x.at != at).unwrap_or(true) { t.mine = None; }
        // Somebody is back, or said something: it makes room.
        else if l.say.is_some() || !s.sending || busy || (idle && quiet < 5) { l.x.show = None; t.mine = None; }
    }
    if s.sending && !busy && l.say.is_none() && l.x.show.is_none() { for a in ready {
        // AFK only gives way to a message that is about being quiet.
        if a.kind != "idle" && (l.away || l.away_since.is_some()) { continue; }
        if a.kind == "idle" { t.quiet.insert(a.id.clone()); } else { t.last.insert(a.id.clone(), (a.every, now)); }
        let text = crate::talk::words(&a.text, &crate::lines::Ctx { s: &s, l, now, vr: l.vr || s.force_vr, short: false, song: 0, tight: 0 }); if text.trim().is_empty() { continue; }
        l.x.show = Some(crate::x::Show { text: crate::compose::clip(&text, crate::compose::LIMIT), at: now, secs: a.secs as f64, raw: false }); t.mine = Some((now, a.kind == "idle")); break;
    } }
    l.x.preset.timers = t;
}

// Codes to hand to somebody else.

/// Leaves out everything that is about the person: rules are never in here, and names, dates and notes for messages that are gone go too.
fn open(d: &Value) -> Value {
    let mut d = d.clone(); if let Some(o) = d.pointer_mut("/x/looks").and_then(|x| x.as_object_mut()) { o.remove("name"); }
    let said: HashSet<String> = d["status"]["sets"].as_array().into_iter().flatten().flat_map(|s| s["messages"].as_array().into_iter().flatten()).filter_map(|m| m.as_str().map(String::from)).collect();
    if let Some(o) = d.pointer_mut("/x/talk").and_then(|x| x.as_object_mut()) { for k in ["until", "until_name", "until_done", "yearly"] { o.remove(k); } for k in own("talk") { o.remove(*k); } if let Some(e) = o.get_mut("extra").and_then(|e| e.as_object_mut()) { e.retain(|k, _| said.contains(k)); } }
    d
}
/// Only what differs from a new chatbox, so codes stay short.
fn less(v: &Value, d: &Value) -> Value { match (v, d) { (Value::Object(a), Value::Object(b)) => Value::Object(a.iter().filter(|(k, x)| b.get(*k) != Some(x)).map(|(k, x)| (k.clone(), less(x, b.get(k).unwrap_or(&Value::Null)))).collect()), _ => v.clone() } }
fn write(p: &Preset) -> Result<String, String> {
    use base64::Engine; if !p.data.is_object() { return Err("This preset is empty. Save it again first.".into()); }
    let full = open(&p.data); let mut d = less(&full, &capture(&Settings::default()));
    d["features"] = full["features"].as_array().into_iter().flatten().filter(|f| f["on"] == true).map(|f| { let mut o = less(f, &val(&Feature::default())); o["id"] = f["id"].clone(); o["on"] = true.into(); if let Some(o) = o.as_object_mut() { o.remove("hidden"); o.remove("flags"); } o }).collect();
    let c = format!("{CODE}{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(j!({"name": p.name, "data": d}).to_string()));
    if c.len() > CODE_MAX { return Err("This one is too big for a code. Take out some messages and try again.".into()); } Ok(c)
}
/// Text from somebody else: no hidden or turning letters, and never endless.
fn tame(v: &mut Value) { let t = |t: &str, n: usize| crate::compose::clip(&t.chars().filter(|c| !(c.is_control() && *c != '\n') && !matches!(*c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{200e}' | '\u{200f}' | '\u{feff}')).take(n * 2).collect::<String>(), n); match v { Value::String(s) => *s = t(s, 200), Value::Array(a) => { a.truncate(100); a.iter_mut().for_each(tame); } Value::Object(o) => { *o = std::mem::take(o).into_iter().take(200).map(|(k, mut x)| { tame(&mut x); (t(&k, 200), x) }).collect::<Map<_, _>>(); } _ => {} } }
fn read(code: &str) -> Result<Preset, String> {
    use base64::Engine; let bad = || "That code is damaged or not complete. Copy all of it and try again.".to_string();
    if code.len() > CODE_MAX * 2 { return Err("That is too long to be a preset code.".into()); }
    let c: String = code.chars().filter(|c| !c.is_whitespace()).collect(); if c.is_empty() { return Err("Paste a code first.".into()); }
    let Some(b) = c.strip_prefix(CODE) else { return Err(if c.starts_with("PHX-F") { "That is a code for a frame. Add it on the Appearance page.".into() } else if c.starts_with("PHX-P") { "That code is from a newer Phoenix VR. Update first.".to_string() } else { format!("Preset codes start with {CODE}") }) };
    if c.len() > CODE_MAX { return Err("That is too long to be a preset code.".into()); }
    let b = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(b.trim_end_matches('=')).map_err(|_| bad())?;
    let mut v: Value = serde_json::from_slice(&b).map_err(|_| bad())?; if !v["data"].is_object() || !(v["data"]["x"].is_object() || v["data"]["x"].is_null()) { return Err(bad()); } tame(&mut v);
    if !v["data"]["features"].is_array() { v["data"]["features"] = j!([]); }
    // Built on a new chatbox, so only choices Phoenix VR knows are left, each within its limits.
    let mut s = Settings::default(); apply(&mut s, &open(&v["data"])); for f in &mut s.features { f.hidden = false; f.flags.clear(); f.tpl = f.tpl.replace('\n', " "); }
    for x in &mut s.status.sets { x.name = crate::compose::clip(&x.name.replace('\n', " "), 40); for m in &mut x.messages { *m = crate::compose::clip(m, 144); } } s.status.every = s.status.every.min(3600);
    let data = open(&capture(&s)); if data.to_string().len() > BIG { return Err("There is too much in that code.".into()); }
    let name = v["name"].as_str().unwrap_or("").replace('\n', " "); Ok(Preset { id: id(), name: if name.trim().is_empty() { "Shared preset".into() } else { crate::compose::clip(name.trim(), 40) }, data, ..Default::default() })
}
/// What a preset shows, to look at before it is used: its parts and its first messages.
fn sight(p: &Preset) -> Value {
    let on: Vec<&str> = p.data["features"].as_array().into_iter().flatten().filter(|f| f["on"] == true).filter_map(|f| f["id"].as_str()).collect(); let st = &p.data["status"]; let a = st["active"].as_str().unwrap_or("");
    let m: Vec<&str> = st["sets"].as_array().into_iter().flatten().filter(|x| a.is_empty() || x["name"] == a).flat_map(|x| x["messages"].as_array().into_iter().flatten()).filter_map(|m| m.as_str()).take(5).collect();
    let t = &p.data["x"]["talk"]; j!({"id": p.id, "name": p.name, "parts": on, "messages": m, "pin": if t["pin_on"] == true { t["pin"].as_str().unwrap_or("") } else { "" }})
}

#[derive(Default)]
pub struct State { pub code: String, pub msg: String, why: String, got: Value, watch: Watch, timers: Timers }
impl State { /// Put there by an automation, not by a person.
    pub fn own(&self, at: Instant) -> bool { matches!(self.timers.mine, Some((t, _)) if t == at) }
    /// A message about being quiet shows even while AFK.
    pub fn over_away(&self, at: Option<Instant>) -> bool { matches!(self.timers.mine, Some((t, true)) if Some(t) == at) } }
/// "code", "msg", "why": what the current preset came on for, "by": world, person, app, time or empty,
/// "got": the preset that was just read from a code: {id, name, parts, messages, pin}, or null.
pub fn json(t: &State, c: &Cfg) -> Value { j!({"code": t.code, "msg": t.msg, "why": t.why, "by": c.by, "got": t.got}) }
/// "keep" {name} saves the current chatbox, "use" {id}, "back", "update" {id}, "copy" {id}, "share" {id} fills code, "read" {code}.
pub fn command(sh: &Shared, what: &str, v: &Value) {
    let i = v["id"].as_str().unwrap_or(""); let mut code = String::new(); let mut got = Value::Null; let mut turned = false;
    let name = |s: &Settings, t: &str| { let t = t.replace(['\r', '\n'], " "); if t.trim().is_empty() { format!("Preset {}", s.x.preset.list.len() + 1) } else { crate::compose::clip(t.trim(), 40) } };
    let full = |s: &Settings| if s.x.preset.list.len() >= MOST { Err(format!("You have {MOST} presets, which is the most. Delete one first.")) } else { Ok(()) };
    let small = |d: Value| if d.to_string().len() > BIG { Err("This chatbox is too big to keep. Take out some messages first.".to_string()) } else { Ok(d) };
    let lost = || "That preset is not there any more.".to_string();
    let mut act = |s: &mut Settings| -> Result<String, String> { let at = s.x.preset.list.iter().position(|p| p.id == i); match what {
        "keep" => { full(s)?; let data = small(capture(s))?; let name = name(s, v["name"].as_str().unwrap_or("")); s.x.preset.list.push(Preset { id: id(), name: name.clone(), data, ..Default::default() }); Ok(format!("Saved “{name}”")) }
        "use" => { let p = at.ok_or_else(lost)?; if !wear(s, i, "") { return Err("This preset is empty. Update it first.".into()); } turned = true; Ok(format!("“{}” is on", s.x.preset.list[p].name)) }
        "back" => { if s.x.preset.now.is_empty() { return Err("Your own chatbox is already on.".into()); } turned = true; if off(s) { Ok("Your own chatbox is back".into()) } else { Err("There was nothing to go back to, so nothing changed.".into()) } }
        "update" => { let p = at.ok_or_else(lost)?; let d = small(capture(s))?; let c = &mut s.x.preset; c.list[p].data = d.clone(); if c.now == i { c.laid = d; } Ok(format!("“{}” now matches your chatbox", c.list[p].name)) }
        "copy" => { full(s)?; let p = at.ok_or_else(lost)?; let o = &s.x.preset.list[p]; let n = Preset { id: id(), name: format!("{} copy", crate::compose::clip(&o.name, 35)), data: o.data.clone(), ..Default::default() }; let t = format!("Made “{}”. It has no rules yet", n.name); s.x.preset.list.insert(p + 1, n); Ok(t) }
        "read" => { full(s)?; let p = read(v["code"].as_str().unwrap_or(""))?; got = sight(&p); let t = format!("Added “{}”. Look at it, then press Use", p.name); s.x.preset.list.push(p); Ok(t) }
        _ => Err(String::new()) } };
    let r = if what == "share" { let p = sh.settings.lock().unwrap().x.preset.list.iter().find(|p| p.id == i).cloned(); p.ok_or_else(lost).and_then(|p| write(&p)).map(|c| { code = c; "Your code is ready. It has your messages, but not your rules, your name, dates or hotkeys".to_string() }) }
        else { let mut r = Err(String::new()); crate::x::change(sh, |s| r = act(s)); r };
    { let mut l = sh.live.lock().unwrap(); let t = &mut l.x.preset; t.msg = r.unwrap_or_else(|e| e); t.code = code; t.got = got; if turned { t.watch.hand(); } }
    if turned { fresh(sh); }
}
pub fn run(sh: Shared) { loop { std::thread::sleep(Duration::from_millis(500)); let now = Instant::now(); rules(&sh, now); autos(&sh, now); } }
#[cfg(test)]
mod tests {
    use super::*;
    fn on(s: &Settings) -> Vec<&str> { s.features.iter().filter(|f| f.on).map(|f| f.id.as_str()).collect() }
    /// One person with their own chatbox, and a preset "a" that shows only messages.
    fn some() -> Settings {
        let mut s = Settings::default(); s.normalize(); s.status.sets[0].messages = vec!["party time".into()]; for f in &mut s.features { f.on = f.id == "status"; } s.x.talk.pin = "in a".into(); let a = capture(&s);
        let mut s = Settings::default(); s.normalize(); s.x.talk.pin = "mine".into(); s.x.preset.list = vec![Preset { id: "a".into(), name: "A".into(), data: a, world: "rooftop".into(), ..Default::default() }]; s
    }
    fn said(s: &Settings) -> Vec<String> { s.status.sets.iter().flat_map(|x| x.messages.clone()).collect() }
    #[test] fn odd_codes() {
        assert!(read("PHX-P1-eyJkYXRhIjp7IngiOltdfX0").is_err()); for x in [j!([]), j!(4), j!({"looks": [], "talk": 4}), Value::Null] { let d = j!({"features": [], "x": x}); open(&d); let _ = write(&Preset { data: d, ..Default::default() }); }
    }
    #[test] fn on_and_back() {
        let mut s = some(); let was = capture(&s); assert!(wear(&mut s, "a", "")); assert_eq!((on(&s), said(&s), s.x.talk.pin.as_str()), (vec!["status"], vec!["party time".to_string()], "in a")); assert_eq!(s.x.preset.now, "a");
        assert!(off(&mut s)); assert!(capture(&s) == was); assert!(s.x.preset.now.is_empty() && s.x.preset.before.is_null() && s.x.preset.laid.is_null()); assert!(!off(&mut s)); assert!(!wear(&mut s, "nope", ""));
    }
    #[test] fn keeps_what_is_the_persons() {
        let mut s = some(); wear(&mut s, "a", "world"); s.x.talk.counters.push(Default::default()); s.x.talk.phrases.clear(); s.weather.label = "Town".into(); s.spotify_id = "x".into(); gone(&mut s);
        assert_eq!((s.x.talk.counters.len(), s.x.talk.phrases.len(), s.weather.label.as_str(), s.spotify_id.as_str()), (1, 0, "Town", "x")); let t = capture(&s).to_string(); for w in ["Town", "spotify_id", "osc", "keys", "phrases", "counters"] { assert!(!t.contains(w), "{w}"); }
    }
    #[test] fn hand_changes_are_never_lost() {
        let mut s = some(); let mine = said(&s); wear(&mut s, "a", "world"); s.status.sets[0].messages.push("typed just now".into()); s.x.style.bold = "bold".into(); s.features.iter_mut().find(|f| f.id == "weather").unwrap().on = true; s.x.talk.extra.insert("typed just now".into(), Default::default());
        gone(&mut s); let mut want = mine.clone(); want.push("typed just now".into()); assert_eq!(said(&s), want); assert_eq!(s.x.style.bold, "bold"); assert!(on(&s).contains(&"weather") && on(&s).contains(&"music") && s.x.talk.extra.len() == 1); assert_eq!(s.x.talk.pin, "mine");
        // Saved into the preset instead, they stay there.
        wear(&mut s, "a", ""); s.sep = " | ".into(); let d = capture(&s); s.x.preset.list[0].data = d.clone(); s.x.preset.laid = d; off(&mut s); assert_eq!(s.sep, "\n");
        // A set only the preset has brings just the new message.
        let mut p = some(); let mut d = p.x.preset.list[0].data.clone(); d["status"]["sets"][0]["name"] = "Party".into(); p.x.preset.list[0].data = d; wear(&mut p, "a", "time"); p.status.sets[0].messages.push("hey".into()); p.status.active = "Party".into(); gone(&mut p);
        assert_eq!(p.status.sets.iter().map(|x| (x.name.as_str(), x.messages.len())).collect::<Vec<_>>(), [("Main", 3), ("Party", 1)]);
        // Taking a message out and moving parts around works there too.
        let mut s = some(); let mut d = capture(&s); d["sep"] = " | ".into(); s.x.preset.list[0].data = d; wear(&mut s, "a", "app"); s.status.sets[0].messages.remove(0); s.features.swap(0, 3); let ids = |s: &Settings| s.features.iter().map(|f| f.id.clone()).collect::<Vec<_>>(); let o = ids(&s); gone(&mut s); assert_eq!((said(&s).len(), ids(&s), s.sep.as_str()), (2, o, "\n"));
    }
    #[test] fn by_itself_on_top_of_a_hand() {
        let mut s = some(); let was = capture(&s); let mut b = s.x.preset.list[0].clone(); b.id = "b".into(); b.data["sep"] = " | ".into(); b.data["x"]["talk"]["pin"] = "in b".into(); s.x.preset.list.push(b);
        wear(&mut s, "b", ""); wear(&mut s, "a", "world"); assert_eq!((s.x.talk.pin.as_str(), s.x.preset.by.as_str()), ("in a", "world")); s.x.frame.dots = true; gone(&mut s); assert_eq!((s.x.preset.now.as_str(), s.x.talk.pin.as_str(), s.sep.as_str(), s.x.frame.dots), ("b", "in b", " | ", true));
        gone(&mut s); assert_eq!(s.x.preset.now, "b", "one picked by hand stays"); off(&mut s); assert!(s.x.frame.dots); s.x.frame.dots = false; assert!(capture(&s) == was);
        // Straight from one that came by itself to the person's own, through both.
        wear(&mut s, "b", ""); wear(&mut s, "a", "world"); s.x.frame.dots = true; off(&mut s); assert!(s.x.frame.dots); s.x.frame.dots = false; assert!(capture(&s) == was); assert!(s.x.preset.under.is_null());
        s.x.preset.back = false; wear(&mut s, "a", "time"); gone(&mut s); assert_eq!(s.x.preset.now, "a"); assert!(off(&mut s) && capture(&s) == was);
    }
    #[test] fn ready_ones_can_be_short() { let mut s = some(); s.x.preset.list[0].data = j!({"features": [{"id": "music", "on": true}, {"id": "time", "on": true}, {"id": "junk"}, 5]}); wear(&mut s, "a", ""); assert_eq!(on(&s), ["music", "time"]); assert_eq!(s.x.talk.pin, "mine"); assert_eq!(said(&s).len(), 3); off(&mut s); assert!(on(&s).len() > 3); }
    #[test] fn own_frames_come_along() { let mut s = some(); s.x.frame.id = "f1".into(); s.x.frame.mine = vec![crate::frame::Mine { id: "f1".into(), kind: "banner".into(), top: "~~".into(), ..Default::default() }, crate::frame::Mine { id: "f2".into(), kind: "banner".into(), ..Default::default() }]; let d = capture(&s); assert_eq!(d["x"]["frame"]["mine"].as_array().unwrap().len(), 1); s.x.frame.mine.remove(0); apply(&mut s, &d); assert_eq!(s.x.frame.mine.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["f2", "f1"]); }
    #[test] fn rules_and_their_order() {
        let d = j!({}); let p = |id: &str| Preset { id: id.into(), data: d.clone(), ..Default::default() }; let none = HashSet::new(); let sam: HashSet<String> = ["Sam".to_string()].into();
        let mut c = Cfg { by_world: true, by_person: true, by_app: true, by_time: true, ..Default::default() }; c.list = vec![Preset { from: "20:00".into(), to: "02:00".into(), days: vec![5], ..p("t") }, Preset { app: "beat".into(), ..p("g") }, Preset { world: " ROOFtop".into(), ..p("w") }, Preset { person: "sam".into(), ..p("h") }, p("never")];
        let go = |c: &Cfg, world: &str, people: &HashSet<String>, app: &str, day: i64, at: u16| pick(c, &Seen { world, people, app, day, at }).map(|p| p.id).unwrap_or_default();
        // 2026-12-25 was a Friday.
        let fri = 20812; assert_eq!(go(&c, "", &none, "", fri, 1200), "t"); assert_eq!(go(&c, "", &none, "", fri, 1199), ""); assert_eq!(go(&c, "", &none, "", fri + 1, 119), "t"); assert_eq!(go(&c, "", &none, "", fri + 1, 120), ""); assert_eq!(go(&c, "", &none, "", fri, 60), "");
        assert_eq!(go(&c, "", &none, "Beat Saber", fri, 1200), "g"); assert_eq!(go(&c, "Night Rooftop", &none, "Beat Saber", fri, 1200), "w"); assert_eq!(go(&c, "Night Rooftop", &sam, "", fri, 1200), "h"); c.list[0].first = 2; assert_eq!(go(&c, "Night Rooftop", &sam, "", fri, 1200), "t"); c.by_time = false; assert_eq!(go(&c, "Night Rooftop", &sam, "", fri, 1200), "h"); c.by_person = false; c.by_world = false; assert_eq!(go(&c, "Night Rooftop", &sam, "", fri, 1200), "");
        let t = |days: Vec<u8>, a: &str, b: &str, at| clock_fits(&Preset { days, from: a.into(), to: b.into(), ..Default::default() }, fri, at); assert!(t(vec![5], "", "", 0) && t(vec![5], "", "", 1439) && !t(vec![4], "", "", 5) && t(vec![], "09:00", "", 600) && !t(vec![], "09:00", "", 500) && t(vec![], "", "09:00", 500) && !t(vec![], "", "09:00", 600)); assert!(!t(vec![], "9", "25:00", 600) && !t(vec![], "", "", 600)); assert!(t(vec![], "08:00", "08:00", 1));
        assert_eq!(times(&c.list[0]), "Fri, 20:00 to 02:00");
    }
    #[test] fn waits_and_respects_hands() {
        let p = |i: &str| Some(Pick { id: i.into(), by: "world", why: String::new() }); let t = Instant::now(); let at = |n: u64| t + Duration::from_secs(n); let mut w = Watch::default();
        assert!(w.step(None, at(0)).is_none() && w.step(p("a"), at(1)).is_none() && w.step(p("a"), at(5)).is_none()); assert_eq!(w.step(p("a"), at(6)), Some(p("a"))); assert!(w.step(p("a"), at(60)).is_none());
        assert!(w.step(p("b"), at(61)).is_none() && w.step(p("c"), at(64)).is_none() && w.step(p("a"), at(67)).is_none() && w.step(p("a"), at(90)).is_none(), "back in time");
        w.step(p("b"), at(91)); w.hand(); assert!(w.step(p("b"), at(99)).is_none()); assert!(w.step(None, at(100)).is_none()); assert_eq!(w.step(None, at(105)), Some(None));
    }
    #[test] fn messages_by_themselves() {
        let a = |id: &str, kind: &str, every, first| Auto { id: id.into(), on: true, kind: kind.into(), text: "hi".into(), every, secs: 5, first }; let now = Instant::now(); let at = |m: u64| now + Duration::from_secs(m * 60); let mut t = Timers::default();
        let mut v = vec![a("x", "timed", 10, 0), a("y", "timed", 5, 3), a("z", "idle", 7, 9)]; let mut go = |v: &[Auto], q, n| due(&mut t, v, q, n).iter().map(|a| a.id.clone()).collect::<Vec<_>>().join("");
        assert_eq!(go(&v, 0, at(0)), ""); assert_eq!(go(&v, 0, at(5)), "y"); assert_eq!(go(&v, 420, at(10)), "zyx"); v[1].on = false; assert_eq!(go(&v, 0, at(10)), "x"); v[1].on = true; assert_eq!(go(&v, 0, at(11)), "x"); v[0].every = 20; assert_eq!(go(&v, 0, at(12)), ""); assert_eq!(go(&v, 0, at(16)), "y");
        t.quiet.insert("z".into()); assert!(due(&mut t, &v[2..], 500, at(1)).is_empty()); assert!(due(&mut t, &v[2..], 3, at(1)).is_empty()); assert_eq!(due(&mut t, &v[2..], 500, at(1)).len(), 1);
        let mut c = Cfg { auto: vec![Auto { kind: "x".into(), ..Default::default() }; 30], ..Default::default() }; c.fix(); assert_eq!((c.auto.len(), c.auto[0].every, c.auto[0].secs, c.auto[0].kind.as_str()), (20, 30, 10, "timed")); assert_ne!(c.auto[0].id, c.auto[1].id);
    }
    #[test] fn codes() {
        let mut s = some(); s.status.sets[0].messages = vec!["hello ♥".into(), "two".into()]; s.weather.label = "Secretville".into(); s.spotify_id = "sp123".into(); s.osc_host = "10.1.2.3".into(); s.apps.push(crate::settings::AppRule { name: "diary".into(), ..Default::default() }); s.keys.insert("afk".into(), "Ctrl + F9".into());
        s.heart.address = "AA:BB".into(); s.x.looks.name = "Realname".into(); s.x.talk.until_name = "Birthday".into(); s.x.talk.until = "2027-01-02T00:00".into(); s.x.talk.counters.push(crate::talk::Counter { name: "falls".into(), ..Default::default() }); s.x.talk.extra.insert("deleted one".into(), crate::talk::Extra { secs: 5, weight: 2 }); s.x.talk.extra.insert("two".into(), crate::talk::Extra { secs: 5, weight: 2 }); s.x.style.bold = "bold".into(); s.sep = " | ".into();
        let p = Preset { id: "q".into(), name: "Chill ♥".into(), data: capture(&s), world: "Hideout".into(), person: "Robin".into(), ..Default::default() }; let c = write(&p).unwrap(); assert!(c.starts_with(CODE) && c.len() < 1500, "{}", c.len());
        let raw = { use base64::Engine; String::from_utf8(base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(&c[CODE.len()..]).unwrap()).unwrap() }; for w in ["Secretville", "sp123", "10.1.2.3", "diary", "F9", "AA:BB", "Realname", "Birthday", "2027", "falls", "deleted", "Hideout", "Robin"] { assert!(!raw.contains(w), "{w} in {raw}"); }
        let r = read(&format!(" {}\n{}  ", &c[..40], &c[40..])).unwrap(); assert_eq!((r.name.as_str(), r.world.as_str(), r.person.as_str()), ("Chill ♥", "", "")); assert_ne!(r.id, "q");
        let mut o = some(); o.x.looks.name = "Kept".into(); o.x.talk.until_name = "Kept too".into(); o.x.preset.list[0] = Preset { id: "a".into(), ..r.clone() }; assert!(wear(&mut o, "a", "")); assert_eq!((said(&o), on(&o), o.sep.as_str(), o.x.style.bold.as_str(), o.x.talk.extra.len()), (said(&s), on(&s), " | ", "bold", 1)); assert_eq!((o.x.looks.name.as_str(), o.x.talk.until_name.as_str()), ("Kept", "Kept too"));
        assert_eq!(sight(&r)["messages"], j!(["hello ♥", "two"])); s.status.sets[0].messages = (0..200).map(|i| format!("{i} {}", "long ".repeat(25))).collect(); assert!(write(&Preset { data: capture(&s), ..p }).is_err());
    }
    #[test] fn bad_codes() {
        use base64::Engine; let e = |t: &str| format!("{CODE}{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(t));
        for c in ["", "hello", "PHX-F1-abc", "PHX-P9-abc", CODE, "PHX-P1-!!!", "PHX-P1-abc♥", &e("[]"), &e("{}"), &e(r#"{"data":5}"#), &e(&"[".repeat(5000)), &e(&"x".repeat(20000)), &"PHX-P1-".repeat(9000)] { let r = read(c); assert!(r.is_err(), "{}", &c.chars().take(30).collect::<String>()); assert!(r.err().unwrap().len() > 10); }
        let r = read(&e(&j!({"name": "a\nb\u{202e}\u{7}", "world": "x", "data": {"weather": {"label": "Gotcha"}, "osc_host": "evil", "keys": {"afk": "A"}, "sep": 4, "layout": {"top": "x".repeat(500), "bot": 3}, "features": [{"id": "status", "on": true, "tpl": "y\n".repeat(400), "flags": ["q"], "hidden": true}, {"id": "status", "on": false}, {"id": "nope", "on": true}, {"id": "time", "on": "yes"}, 7],
            "status": {"sets": [{"name": "s", "messages": ["m".repeat(900), "ok"]}], "active": "gone", "cycle": true, "every": 4000000000u32}, "x": {"style": {"bold": "explode", "still": vec!["z"; 90]}, "frame": {"id": "q", "mine": [{"id": "q", "top": "t".repeat(900)}, {"id": "r"}]}, "looks": {"id": 7}, "talk": {"pin": "p".repeat(900), "phrases": [{"text": "sneaky"}], "counters": []}, "preset": {"by_world": true}, "shell": {"hide": false}}}}).to_string())).unwrap();
        assert_eq!(r.name, "a b"); let t = r.data.to_string(); for w in ["Gotcha", "evil", "afk", "sneaky", "nope\"", "by_world", "explode"] { assert!(!t.contains(w), "{w}"); } assert_eq!(sight(&r)["parts"], j!(["status"])); let mut s = some(); apply(&mut s, &r.data);
        assert!(s.status.every <= 3600 && s.status.active.is_empty() && said(&s).iter().all(|m| crate::compose::len(m) <= 144) && crate::compose::len(&s.x.talk.pin) <= 60 && crate::compose::len(&s.layout.top) <= 60 && s.x.style.bold == "off" && s.x.talk.phrases.len() == 4); assert_eq!(s.x.frame.mine.len(), 1);
        for f in [j!(null), j!([]), j!({"features": 3, "status": [], "x": 9})] { let mut s = some(); apply(&mut s, &f); let mut c = Cfg { before: f.clone(), laid: f.clone(), under: f, now: "a".into(), by: "world".into(), ..Default::default() }; c.list = s.x.preset.list.clone(); c.fix(); s.x.preset = c; gone(&mut s); off(&mut s); }
    }
}
