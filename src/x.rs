//! Everything new since version 2, one file per area. Each area keeps its own choices (Cfg) and its own live state (State),
//! so they can grow without touching each other.
use crate::compose::{len, Built, LIMIT, LINES};
use crate::engine::Shared;
use crate::lines::Ctx;
use crate::live::Live;
use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::time::{Duration, Instant};
macro_rules! areas { ($($m:ident),* $(,)?) => {
    #[derive(Clone, Serialize, Deserialize, Default)] #[serde(default)]
    pub struct Cfgs { $(#[serde(deserialize_with = "gentle")] pub $m: crate::$m::Cfg),* }
    #[derive(Default)]
    pub struct States { $(pub $m: crate::$m::State,)* /// A message that takes the chatbox for a while: a dice roll, big text, something said out loud.
        pub show: Option<Show> }
    impl Cfgs {
        pub fn fix(&mut self) { $(self.$m.fix();)* }
        /// Changes only what is named, in one area.
        pub fn patch(&mut self, m: &str, p: &Value) -> Result<(), String> { match m { $(stringify!($m) => { let mut n: crate::$m::Cfg = merged(&self.$m, p)?; n.fix(); self.$m = n; })* _ => return Err(format!("no area {m}")) } Ok(()) }
    }
    pub fn json(l: &Live, s: &Settings) -> Value { let mut o = Map::new(); $(o.insert(stringify!($m).into(), crate::$m::json(&l.x.$m, &s.x.$m));)* Value::Object(o) }
    fn act(sh: &Shared, m: &str, what: &str, v: &Value) { match m { $(stringify!($m) => crate::$m::command(sh, what, v),)* _ => {} } }
    pub fn begin(sh: &Shared) { $({ let a = sh.clone(); std::thread::spawn(move || crate::$m::run(a)); })* }
} }
areas!(style, frame, looks, talk, preset, tunes, hub, watch, alert, glide, pose, voice, overlay, trips, shell, body);
/// One damaged area starts over by itself instead of taking every other setting with it.
fn gentle<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned + Default>(d: D) -> Result<T, D::Error> { let v = Value::deserialize(d)?; Ok(serde_json::from_value(v).unwrap_or_default()) }
fn merged<T: Serialize + serde::de::DeserializeOwned>(now: &T, p: &Value) -> Result<T, String> {
    let mut v = serde_json::to_value(now).map_err(|e| e.to_string())?;
    if let (Some(a), Some(b)) = (v.as_object_mut(), p.as_object()) { for (k, x) in b { if a.contains_key(k) { a.insert(k.clone(), x.clone()); } } }
    serde_json::from_value(v).map_err(|e| e.to_string())
}
/// {"cmd":"x","m":"talk","cfg":{…}} changes choices, {"cmd":"x","m":"talk","do":"roll",…} does something.
pub fn command(sh: &Shared, v: &Value) {
    let m = v["m"].as_str().unwrap_or("");
    // An example only borrows the choices it comes with.
    if v["cfg"].is_object() && v["do"] != "preview" {
        if v["cfg"].to_string().len() > 2_000_000 { crate::log::write(&format!("{m}: too much at once")); return; }
        let r = sh.settings.lock().unwrap().x.patch(m, &v["cfg"]);
        match r { Ok(()) => sh.save_soon(), Err(e) => { crate::log::write(&format!("{m}: {e}")); again(sh); } }
    }
    if let Some(w) = v["do"].as_str() { act(sh, m, w, v); }
}
/// Changes one area's choices from the program's side and tells the window about it. Takes the settings lock.
pub fn change(sh: &Shared, f: impl FnOnce(&mut Settings)) { { let mut s = sh.settings.lock().unwrap(); f(&mut s); s.x.fix(); s.rev.0 += 1; } sh.save_soon(); again(sh); }
/// Sends the settings to the window once more.
pub fn again(sh: &Shared) { *sh.refresh_ui.lock().unwrap() = true; }
#[derive(Clone)]
pub struct Show { pub text: String, pub at: Instant, pub secs: f64, /// As is, without frame or text style.
    pub raw: bool }
/// Puts a message in the chatbox for some seconds. Takes the live lock.
pub fn show(sh: &Shared, text: &str, secs: f64, raw: bool) {
    let t: String = text.lines().take(LINES).collect::<Vec<_>>().join("\n");
    let mut l = sh.live.lock().unwrap(); l.say = None;
    l.x.show = if t.trim().is_empty() { None } else { Some(Show { text: crate::compose::clip(&t, LIMIT), at: Instant::now(), secs: secs.clamp(1.0, 600.0), raw }) };
}
/// Room to keep free for the pinned line, the frame and the text style: letters and lines.
fn room(s: &Settings, l: &Live, now: Instant) -> (usize, usize) {
    let r = [crate::talk::room(s, l, now), crate::frame::room(s), crate::style::room(s)].iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    (r.0.min(LIMIT - 24), r.1.min(LINES - 1))
}
/// Lines for the parts that came with version 2.
pub fn line(id: &str, c: &Ctx) -> Option<String> { match id { "date" | "countdown" | "uptime" | "counter" | "blank" | "blank2" | "blank3" => crate::talk::line(id, c), "vrtime" => crate::hub::line(id, c), "posture" | "steps" => crate::pose::line(id, c), "lastfm" | "volume" => crate::tunes::line(id, c), _ => None } }
/// The whole way from the parts that are on to the finished message. With nothing new switched on it is exactly what 1.1.7 sent.
/// Order: parts, pinned line, look, frame, text style, then the limits.
pub fn everything(s: &Settings, l: &Live, now: Instant, vr: bool) -> Built {
    let free = room(s, l, now);
    let pin = |b| crate::talk::pin(b, s, l, now);
    let b = if crate::style::flows(s) { let v = crate::lines::whole(s, l, now, vr); let b = crate::style::flow(v, s, l, now, (LIMIT - free.0, LINES - free.1)); crate::looks::wear(pin(b), &Ctx { s, l, now, vr, short: false, song: 0, tight: 0 }) } else { crate::looks::whole(s, l, now, vr, free, pin) };
    dress(b, s, now)
}
/// The frame and the text style, for anything that is shown.
pub fn dress(b: Built, s: &Settings, now: Instant) -> Built { limits(crate::style::dress(crate::frame::wrap(b, s, now), s, now)) }
/// Whatever happens before, VRChat never gets more than it can show.
fn limits(mut b: Built) -> Built {
    if len(&b.text) <= LIMIT && crate::compose::rows(&b.text) <= LINES { return b; }
    let t: String = b.text.lines().take(LINES).collect::<Vec<_>>().join("\n"); b.text = crate::compose::clip(&t, LIMIT); b
}
pub fn show_now(l: &mut Live, now: Instant) -> Option<Show> { if l.x.show.as_ref().map(|x| now.duration_since(x.at) > Duration::from_secs_f64(x.secs)).unwrap_or(false) { l.x.show = None; } l.x.show.clone() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn patches() {
        let mut c = Cfgs::default();
        c.patch("talk", &serde_json::json!({"pin": "hey", "nonsense": 4})).unwrap(); assert_eq!(c.talk.pin, "hey"); assert!(!c.talk.pin_on);
        assert!(c.patch("talk", &serde_json::json!({"pin": 4})).is_err()); assert_eq!(c.talk.pin, "hey"); assert!(c.patch("nope", &serde_json::json!({})).is_err());
        let old: Cfgs = serde_json::from_str(r#"{"talk":{"pin":7},"style":{"bold":"bold"}}"#).unwrap(); assert_eq!(old.style.bold, "bold"); assert_eq!(old.talk.pin, "");
    }
    #[test] fn an_old_copy_changes_nothing() {
        let sh = Shared::new(Settings::default()); let send = |sep: &str, rev: u64| { let mut s = serde_json::to_value(sh.settings.lock().unwrap().clone()).unwrap(); s["sep"] = sep.into(); sh.command(&serde_json::json!({"cmd": "settings", "settings": s, "rev": rev, "n": 7}).to_string()); let s = sh.settings.lock().unwrap(); (s.sep.clone(), s.rev) };
        assert_eq!(send(" | ", 0), (" | ".to_string(), (0, 7))); change(&sh, |s| s.sep = " - ".into()); assert_eq!(send(" / ", 0), (" - ".to_string(), (1, 7))); assert_eq!(send(" / ", 1), (" / ".to_string(), (1, 7)));
    }
    #[test] fn who_comes_first() {
        let mut s = Settings::default(); s.normalize(); s.osc_port = 9; let sh = Shared::new(s); let mut t = crate::engine::Ticker::new(); let mut text = || t.tick(&sh)["text"].as_str().unwrap().to_string();
        sh.live.lock().unwrap().away = true; assert!(text().contains("AFK")); show(&sh, "back in five", 5.0, false); assert!(text().contains("back in five"));
        // An automation makes room for AFK, something said does not.
        sh.live.lock().unwrap().x.show = None; crate::preset::pretend(&sh, "by itself"); assert!(text().contains("AFK")); sh.live.lock().unwrap().x.show = None; sh.command(r#"{"cmd":"say","text":"typed it"}"#); assert!(text().contains("typed it"));
        // A party has the chatbox: the automation goes, and what somebody sent stays.
        #[cfg(not(feature = "quest"))] { { let mut l = sh.live.lock().unwrap(); l.away = false; l.say = None; l.party.state = "in".into(); l.party.ready = true; } sh.settings.lock().unwrap().peak.on = true; crate::preset::pretend(&sh, "by itself"); assert!(text().contains("Puffco party")); crate::preset::look(&sh); assert!(sh.live.lock().unwrap().x.show.is_none()); show(&sh, "hey", 5.0, false); assert!(text().contains("hey")); }
    }
    #[test] fn empty_rows_count() {
        let b = Built { text: "a\n".repeat(9), parts: vec![], dropped: vec![], close: false }; assert_eq!(crate::compose::rows(&b.text), 10); assert_eq!(limits(b).text.split('\n').count(), 9);
        let mut s = Settings::default(); s.normalize(); s.x.talk.pin_on = true; s.x.talk.pin = "pinned".into(); s.x.talk.pin_at = "bottom".into(); s.status.sets[0].messages = vec!["1\n2\n3\n4\n5\n6\n7".into()]; for f in &mut s.features { f.on = ["status", "blank", "blank2"].contains(&f.id.as_str()); } s.features.sort_by_key(|f| f.id.starts_with("blank"));
        let t = everything(&s, &Live::default(), Instant::now(), false).text; assert!(t.ends_with("pinned") && t.split('\n').count() <= LINES, "{t:?}");
        // A row that moves by does not count as empty because it starts at an empty part.
        s.x.style.long = "ticker".into(); s.x.talk.pin_on = false; s.status.sets[0].messages = vec!["a long one ".repeat(13)]; s.features.iter_mut().for_each(|f| f.on |= f.id == "app"); s.features.sort_by_key(|f| !f.id.starts_with("blank")); for k in 0..60 { let t = everything(&s, &Live::default(), Instant::now() + Duration::from_secs(k), false).text; assert!(!t.trim().is_empty(), "{k}"); }
    }
    #[test] fn never_too_long() { let b = limits(Built { text: "x\n".repeat(200), parts: vec![], dropped: vec![], close: false }); assert!(b.text.lines().count() <= LINES && len(&b.text) <= LIMIT); }
}
