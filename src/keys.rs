//! Hotkeys that work anywhere in Windows. The settings say what should be set, and this keeps Windows in step with them.
use crate::engine::Shared;
use crate::win::{hot, hot_wait, unhot};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
#[derive(Default, Clone)]
pub struct Keys { pub msg: String, pub at: String, pub bad: Vec<String> }
impl Keys { pub fn state(&self) -> Value { json!({ "msg": self.msg, "at": self.at, "bad": self.bad }) } }
pub const ACTIONS: [&str; 14] = ["afk", "mic", "next", "send", "play", "skip", "fav", "look", "clear", "body_next", "body_back", "body_auto", "body_lock", "body_bed"];
/// Things people make themselves can have hotkeys too, by their id.
const MADE: [&str; 3] = ["phrase", "preset", "sound"];
fn made(id: &str) -> Option<(&str, &str)> { id.split_once(':').filter(|(a, b)| MADE.contains(a) && !b.is_empty() && b.len() <= 40) }
pub fn known(id: &str) -> bool { ACTIONS.contains(&id) || made(id).is_some() }
/// Whether what a hotkey belongs to is still there.
fn there(s: &crate::settings::Settings, id: &str) -> bool { match made(id) { Some(("phrase", i)) => s.x.talk.phrases.iter().any(|p| p.id == i), Some(("preset", i)) => s.x.preset.list.iter().any(|p| p.id == i), Some(_) => true, None => ACTIONS.contains(&id) } }
/// The newer hotkeys. True when it was one of them.
pub fn press(sh: &Shared, id: &str) -> bool {
    match (id, made(id)) {
        ("body_next" | "body_back" | "body_auto" | "body_lock" | "body_bed", _) => crate::body::command(sh, &id[5..], &json!({})),
        ("look", _) => crate::looks::command(sh, "next", &json!({})),
        ("clear", _) => { let mut l = sh.live.lock().unwrap(); l.say = None; l.x.show = None; l.away = false; }
        (_, Some(("phrase", i))) => { let t = sh.settings.lock().unwrap().x.talk.phrases.iter().find(|p| p.id == i).map(|p| p.text.clone()); if let Some(t) = t { crate::talk::command(sh, "say", &json!({"text": t})); } }
        (_, Some(("preset", i))) => crate::preset::command(sh, "use", &json!({"id": i})),
        (_, Some(("sound", i))) => crate::voice::command(sh, "sound", &json!({"id": i})),
        _ => return false,
    }
    true
}
const ALT: u32 = 1; const CTRL: u32 = 2; const SHIFT: u32 = 4;
/// Set while someone is picking keys, so the hotkeys they already have don't go off.
static WAIT: Mutex<Option<Instant>> = Mutex::new(None);
static ASKED: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
pub fn wait(on: bool) { *WAIT.lock().unwrap() = on.then(Instant::now); }
pub fn ask(id: String, keys: String) { ASKED.lock().unwrap().push((id, keys)); }
fn key(n: &str) -> Option<u32> {
    let one = n.as_bytes();
    if one.len() == 1 && (one[0].is_ascii_uppercase() || one[0].is_ascii_digit()) { return Some(one[0] as u32); }
    if let Some(d) = n.strip_prefix("Num ").and_then(|d| d.parse::<u32>().ok()) { return (d < 10).then_some(96 + d); }
    if let Some(f) = n.strip_prefix('F').and_then(|d| d.parse::<u32>().ok()) { return (1..=24).contains(&f).then_some(111 + f); }
    Some(match n { "Space" => 32, "Page up" => 33, "Page down" => 34, "End" => 35, "Home" => 36, "Left" => 37, "Up" => 38, "Right" => 39, "Down" => 40, "Insert" => 45, "Delete" => 46, "Pause" => 19, "Scroll lock" => 145,
        "Num *" => 106, "Num +" => 107, "Num -" => 109, "Num ." => 110, "Num /" => 111, ";" => 186, "=" => 187, "," => 188, "-" => 189, "." => 190, "/" => 191, "`" => 192, "[" => 219, "\\" => 220, "]" => 221, "'" => 222, _ => return None })
}
/// "Ctrl + Shift + A" as what Windows wants, or why it can't be used.
pub fn read(t: &str) -> Result<(u32, u32), String> {
    let (mut m, mut k) = (0, None);
    for p in t.split(" + ") { match p { "Ctrl" => m |= CTRL, "Alt" => m |= ALT, "Shift" => m |= SHIFT, p => { if k.is_some() { return Err("Use one key with Ctrl, Alt or Shift.".into()); } k = Some(key(p).ok_or("That key can't be used. Try another one.")?); } } }
    let k = k.ok_or("Add another key to Ctrl, Alt or Shift.")?;
    let f = (112..=135).contains(&k); let types = !(f || (33..=46).contains(&k) && k != 32 || k == 19 || k == 145);
    if m == 0 && !f { return Err("Use Ctrl or Alt with it, or pick an F key, so it doesn't go off while you type.".into()); }
    if m == SHIFT && types { return Err("Shift with that key is needed for typing. Add Ctrl or Alt.".into()); }
    if m == CTRL && matches!(k, 65 | 67 | 86 | 88 | 90) { return Err(format!("{t} is used for things like copy and paste everywhere. Pick another one.")); }
    if m == ALT && k == 115 { return Err("Alt + F4 closes windows. Pick another one.".into()); }
    Ok((m, k))
}
fn wanted(sh: &Shared) -> Vec<(String, String)> {
    let s = sh.settings.lock().unwrap();
    s.keys.iter().filter(|(a, _)| there(&s, a)).take(100).map(|(a, k)| (a.clone(), k.clone())).chain(s.says.iter().map(|x| (format!("say:{}", x.id), x.keys.clone()))).chain(crate::voice::hotkeys(&s)).filter(|x| !x.1.is_empty()).collect()
}
fn put(sh: &Shared, id: &str, keys: &str) {
    { let mut s = sh.settings.lock().unwrap(); if let Some(i) = id.strip_prefix("say:") { if let Some(x) = s.says.iter_mut().find(|x| x.id == i) { x.keys = keys.into(); } } else if crate::voice::put_key(&mut s, id, keys) {} else if known(id) { if keys.is_empty() { s.keys.remove(id); } else { s.keys.insert(id.into(), keys.into()); } } }
    sh.save_soon(); *sh.refresh_ui.lock().unwrap() = true;
}
/// Tries new keys, and only keeps them when Windows accepts them.
fn change(sh: &Shared, id: &str, keys: &str) -> Result<(), String> {
    if !keys.is_empty() {
        let (m, k) = read(keys)?;
        if wanted(sh).iter().any(|x| x.0 != id && read(&x.1) == Ok((m, k))) { return Err(format!("You already use {keys} for something else here.")); }
        if !hot(1, m, k) { return Err(format!("Another app already uses {keys}. Pick another one.")); }
        unhot(1);
    }
    put(sh, id, keys);
    Ok(())
}
pub fn run(sh: Shared) {
    let mut have: HashMap<i32, (String, String)> = HashMap::new();
    let (mut next, mut retry, mut bad): (i32, Instant, Vec<(String, String)>) = (2, Instant::now(), vec![]);
    loop {
        if let Some(n) = hot_wait(150) { if let Some((id, _)) = have.get(&n) { sh.press(&id.clone()); } }
        let paused = { let mut w = WAIT.lock().unwrap(); if w.map(|t| t.elapsed() > Duration::from_secs(20)).unwrap_or(false) { *w = None; } w.is_some() };
        let asked = std::mem::take(&mut *ASKED.lock().unwrap());
        if !asked.is_empty() { for (n, _) in have.drain() { unhot(n); } bad.clear(); }
        for (id, keys) in asked {
            let r = change(&sh, &id, &keys);
            if let Err(e) = &r { crate::log::write(&format!("hotkey {keys} for {}: {e}", id.split(':').next().unwrap_or(""))); }
            let mut l = sh.live.lock().unwrap(); l.keys.msg = r.err().unwrap_or_default(); l.keys.at = id;
        }
        let want = if paused { vec![] } else { wanted(&sh) };
        let gone: Vec<i32> = have.iter().filter(|(_, v)| !want.contains(v)).map(|(n, _)| *n).collect();
        for n in gone { unhot(n); have.remove(&n); }
        // Another app may let go of its keys later.
        if retry.elapsed() > Duration::from_secs(10) { retry = Instant::now(); bad.clear(); }
        bad.retain(|b| want.contains(b));
        for w in &want {
            if bad.contains(w) || have.values().any(|v| v == w) { continue; }
            if read(&w.1).map(|(m, k)| hot(next, m, k)).unwrap_or(false) { have.insert(next, w.clone()); next = if next > 40000 { 2 } else { next + 1 }; } else { bad.push(w.clone()); }
        }
        if !paused { let b: Vec<String> = bad.iter().map(|x| x.0.clone()).collect(); let mut l = sh.live.lock().unwrap(); if l.keys.bad != b { if !b.is_empty() { crate::log::write("a hotkey is taken by another app"); } l.keys.bad = b; } }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn who() {
        assert!(known("look") && known("phrase:1") && known("sound:ab")); for t in ["", "phrase:", "phrase", "other:1", "say:1"] { assert!(!known(t), "{t}"); }
        let mut s = crate::settings::Settings::default(); assert!(there(&s, "phrase:1") && there(&s, "afk") && !there(&s, "preset:1")); s.x.talk.phrases.clear(); assert!(!there(&s, "phrase:1"));
    }
    #[test] fn reads() {
        assert_eq!(read("Ctrl + Shift + A"), Ok((6, 65))); assert_eq!(read("F8"), Ok((0, 119))); assert_eq!(read("Alt + Num 3"), Ok((1, 99))); assert_eq!(read("Ctrl + -"), Ok((2, 189))); assert_eq!(read("Shift + Home"), Ok((4, 36))); assert_eq!(read("Ctrl + Num +"), Ok((2, 107)));
        for t in ["A", "Shift + A", "Shift + Space", "Ctrl", "Ctrl + C", "Alt + F4", "Ctrl + Tab", "Ctrl + A + B", "", "F25"] { assert!(read(t).is_err(), "{t}"); }
    }
}
