//! Choices about the window itself: simple mode, quick buttons, background and moving scene. Also how messages leave,
//! backups, messages from MagicChatbox, the activity log, and opening VRChat again after a crash.
#![allow(dead_code)]
use crate::engine::Shared;
use crate::osc::Arg;
use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { pub simple: bool, pub setup_done: bool, /// Looks once took over the whole chatbox by accident. Set after that has been undone.
    pub mended: bool, /// Ids of quick buttons on the home page. Empty for the usual ones.
    pub quick: Vec<String>, /// Hides names, worlds and towns in the window.
    pub hide: bool, pub compact: bool, /// A ring around the chatbox while it is being sent.
    pub ring: bool, pub click: bool, /// A picture behind the window, copied into the app's folder.
    pub picture: String, /// 0 to 90 percent darker, 40 to 100 percent solid panels, 0 to 30 pixels of blur.
    pub dim: u8, pub solid: u8, pub blur: u8, /// none, petals, snow, embers, bubbles, stars, night, meteors
    pub scene: String, /// More ports at the same address, for other apps that listen.
    pub ports: Vec<u16>, /// Milliseconds between two sends. VRChat drops anything faster than 1.6 seconds.
    pub gap: u32, /// Opens VRChat again after a crash.
    pub revive: bool }
impl Default for Cfg { fn default() -> Self { Cfg { simple: false, setup_done: false, mended: true, quick: vec![], hide: false, compact: false, ring: false, click: false, picture: String::new(), dim: 45, solid: 100, blur: 0, scene: "none".into(), ports: vec![], gap: 1600, revive: false } } }
impl Cfg { pub fn fix(&mut self) {
    self.quick.truncate(12); for q in &mut self.quick { *q = crate::compose::clip(q, 40); } self.dim = self.dim.min(90); self.solid = self.solid.clamp(40, 100); self.blur = self.blur.min(30); if !["none", "petals", "snow", "embers", "bubbles", "stars", "night", "meteors"].contains(&self.scene.as_str()) { self.scene = "none".into(); }
    if kind(&self.picture).is_none() { self.picture.clear(); } self.gap = self.gap.clamp(1600, 5000);
    let mut p = vec![]; for x in &self.ports { if *x > 0 && !p.contains(x) && p.len() < 4 { p.push(*x); } } self.ports = p;
} }
#[derive(Default)]
pub struct State { pub msg: String, /// What the message is about: picture, backup, import or revive.
    at: &'static str, ok: bool, /// A backup that was read and waits for a yes, with what is in it.
    ask: Option<(Value, Box<Settings>)>, undo: bool, log: Option<(Vec<String>, Instant)>, /// People to hide in the window.
    names: Vec<String>, /// Seconds until VRChat opens again.
    left: Option<u64>, stop: bool }
pub fn json(t: &State, c: &Cfg) -> Value {
    let mut o = j!({"msg": t.msg, "at": t.at, "ok": t.ok, "ask": t.ask.as_ref().map(|a| &a.0), "undo": t.undo, "left": t.left});
    if c.hide { o["names"] = j!(t.names); }
    if let Some((l, at)) = &t.log { if at.elapsed() < Duration::from_millis(1500) { o["log"] = j!(l); } }
    o
}
fn say(sh: &Shared, at: &'static str, ok: bool, msg: &str) { let mut l = sh.live.lock().unwrap(); let t = &mut l.x.shell; t.at = at; t.ok = ok; t.msg = msg.into(); }
/// "picture" opens the file window, "no_picture" takes it away. "backup", "restore", "restore_yes", "restore_no",
/// "restore_undo", "import", "log", "stay" (don't open VRChat again), "quiet" (clears the message).
pub fn command(sh: &Shared, what: &str, _: &Value) {
    let slow = |f: fn(&Shared)| { let sh = sh.clone(); std::thread::spawn(move || f(&sh)); };
    match what {
        "picture" => slow(new_picture),
        "no_picture" => { crate::x::change(sh, |s| s.x.shell.picture.clear()); clean(""); say(sh, "picture", true, ""); }
        "backup" => slow(backup),
        "restore" => slow(restore),
        "restore_yes" => { let n = sh.live.lock().unwrap().x.shell.ask.take(); if let Some((a, n)) = n { put_back(sh, *n, a["back"] == true); } }
        "restore_no" => sh.live.lock().unwrap().x.shell.ask = None,
        "restore_undo" => slow(undo),
        "import" => slow(import),
        "log" => { let t = tail(&crate::log::dir().join("log.txt"), 65536).unwrap_or_default(); let n = t.lines().count(); let v: Vec<String> = t.lines().skip(n.saturating_sub(150)).map(|x| crate::compose::clip(x, 300)).collect(); sh.live.lock().unwrap().x.shell.log = Some((v, Instant::now())); }
        "stay" => sh.live.lock().unwrap().x.shell.stop = true,
        "quiet" => sh.live.lock().unwrap().x.shell.msg.clear(),
        _ => {}
    }
}
/// The chatbox text to VRChat, and to every extra port.
pub fn out(sh: &Shared, s: &Settings, text: &str) {
    let a = [Arg::Str(text), Arg::Bool(true), Arg::Bool(false)];
    sh.osc.send(&s.osc_host, s.osc_port, "/chatbox/input", &a);
    for p in s.x.shell.ports.iter().filter(|p| **p != s.osc_port) { sh.osc.send(&s.osc_host, *p, "/chatbox/input", &a); }
}
pub fn run(sh: Shared) {
    if cfg!(feature = "quest") { return; }
    let mut r = Revive::default();
    { let u = crate::log::dir().join(BEFORE).exists(); sh.live.lock().unwrap().x.shell.undo = u; }
    loop {
        std::thread::sleep(Duration::from_millis(300));
        let (hide, on) = { let s = sh.settings.lock().unwrap(); (s.x.shell.hide, s.x.shell.revive) };
        let (running, stop) = {
            let mut l = sh.live.lock().unwrap();
            if hide { let mut n: Vec<String> = l.radar.people.iter().chain(l.radar.met.iter()).take(600).cloned().collect(); n.sort(); n.dedup(); n.truncate(400); l.x.shell.names = n; } else if !l.x.shell.names.is_empty() { l.x.shell.names.clear(); }
            (l.vrchat, std::mem::take(&mut l.x.shell.stop))
        };
        let now = Instant::now(); if stop { r.due = None; }
        match r.step(now, on, running, crashed) {
            Step::Open => { crate::log::write("opening VRChat again"); say(&sh, "revive", true, "VRChat closed by accident, so it was opened again."); crate::win::open("steam://rungameid/438100"); }
            Step::Full => { crate::log::write("VRChat keeps closing, so it was left alone"); say(&sh, "revive", false, "VRChat crashed three times in an hour, so it was left closed."); }
            Step::Nothing => {}
        }
        let left = r.due.map(|d| d.saturating_duration_since(now).as_secs() + 1); let mut l = sh.live.lock().unwrap(); if l.x.shell.left != left { l.x.shell.left = left; }
    }
}
// The picture behind the window.
const MOST: u64 = 8 * 1024 * 1024;
/// What a picture's file name says it is. Only names this app made up itself count.
fn kind(name: &str) -> Option<&'static str> {
    let (n, e) = name.strip_prefix("picture-")?.split_once('.')?;
    if n.is_empty() || n.len() > 20 || !n.bytes().all(|b| b.is_ascii_digit()) { return None; }
    Some(match e { "png" => "image/png", "jpg" => "image/jpeg", "gif" => "image/gif", "webp" => "image/webp", _ => return None })
}
/// What a file really is, by its first bytes.
fn sort(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") { Some("png") } else if b.starts_with(&[0xff, 0xd8, 0xff]) { Some("jpg") } else if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") { Some("gif") } else if b.len() > 12 && b.starts_with(b"RIFF") && &b[8..12] == b"WEBP" { Some("webp") } else { None }
}
/// For the window: "/picture/picture-123.png". Nothing outside the app's folder can be asked for.
pub fn picture(path: &str) -> Option<(&'static str, Vec<u8>)> { let n = path.strip_prefix("/picture/")?; let k = kind(n)?; Some((k, small_file(&crate::log::dir().join(n), MOST).ok()?)) }
fn small_file(p: &Path, most: u64) -> Result<Vec<u8>, &'static str> {
    use std::io::Read;
    let mut b = vec![]; std::fs::File::open(p).and_then(|f| f.take(most + 1).read_to_end(&mut b)).map_err(|_| "That file could not be opened.")?;
    if b.len() as u64 > most { Err("big") } else { Ok(b) }
}
/// Takes away pictures that are not in use.
fn clean(keep: &str) { if let Ok(d) = std::fs::read_dir(crate::log::dir()) { for e in d.flatten() { let n = e.file_name().to_string_lossy().to_string(); if n != keep && kind(&n).is_some() { let _ = std::fs::remove_file(e.path()); } } } }
fn new_picture(sh: &Shared) {
    let Some(p) = pick::open("Pictures", "*.png;*.jpg;*.jpeg;*.gif;*.webp") else { return };
    match add_picture(&p) {
        Ok(n) => { crate::x::change(sh, |s| s.x.shell.picture = n.clone()); std::thread::sleep(Duration::from_millis(1500)); let now = sh.settings.lock().unwrap().x.shell.picture.clone(); clean(&now); }
        Err(e) => return say(sh, "picture", false, e),
    }
    say(sh, "picture", true, "");
}
fn add_picture(p: &Path) -> Result<String, &'static str> {
    let b = small_file(p, MOST).map_err(|e| if e == "big" { "That picture is over 8 MB. Pick a smaller one." } else { e })?;
    let e = sort(&b).ok_or("That is not a picture this can show. Use a PNG, JPG, GIF or WebP.")?;
    let n = format!("picture-{}.{e}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(1));
    std::fs::write(crate::log::dir().join(&n), b).map_err(|_| "The picture could not be saved.")?;
    Ok(n)
}
// The window.
/// What the app's page may load: its own files, pictures it made itself, and nothing from the internet.
#[cfg_attr(not(windows), allow(dead_code))]
pub const RULES: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; media-src 'self' data: blob:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; object-src 'none'";
/// Whether an address is one of the app's own pages. The name has to end right there: phoenix.localhost.example.com is somebody else.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn ours(u: &str) -> bool { ["phoenix://localhost", "http://phoenix.localhost", "https://phoenix.localhost"].iter().any(|h| u.strip_prefix(h).is_some_and(|r| r.is_empty() || r.starts_with(['/', '?', '#']))) }
// Backups.
const BEFORE: &str = "settings-before-restore.json";
const FILE: u64 = 5 * 1024 * 1024;
/// Names of texts that open something: keys for websites, never hotkeys (those are called "keys").
fn secret(k: &str) -> bool { let k = k.to_lowercase(); k == "key" || k.ends_with("_key") || k.ends_with("apikey") || ["token", "secret", "password"].iter().any(|x| k.contains(x)) }
fn strip(v: &mut Value) { match v { Value::Object(o) => { o.retain(|k, x| !(x.is_string() && secret(k))); o.values_mut().for_each(strip); } Value::Array(a) => a.iter_mut().for_each(strip), _ => {} } }
/// Puts back the keys a backup left out.
fn refill(new: &mut Value, old: &Value) {
    let (Some(n), Some(o)) = (new.as_object_mut(), old.as_object()) else { return };
    for (k, x) in o { if x.is_string() && secret(k) { n.entry(k.clone()).or_insert_with(|| x.clone()); } else if x.is_object() { if let Some(y) = n.get_mut(k) { refill(y, x); } } }
}
fn pack(s: &Settings, keys: bool) -> String { let mut v = serde_json::to_value(s).unwrap_or_default(); if !keys { strip(&mut v); } serde_json::to_string_pretty(&j!({"phoenix_backup": 1, "version": crate::update::NOW, "made": crate::win::stamp(), "settings": v})).unwrap_or_default() }
fn backup(sh: &Shared) {
    let t = pack(&sh.settings.lock().unwrap().clone(), false);
    let Some(p) = pick::save("Phoenix VR backup.json", "Backups", "*.json") else { return };
    match std::fs::write(&p, t) { Ok(()) => say(sh, "backup", true, "Your backup is saved."), Err(e) => { crate::log::write(&format!("backup: {e}")); say(sh, "backup", false, "The backup could not be saved there. Try another folder.") } }
}
/// Reads a backup, or a plain settings file. Everything in it is checked before it is offered.
fn unpack(b: &[u8], now: &Settings) -> Result<(Value, Settings), &'static str> {
    const NO: &str = "That is not a Phoenix VR backup.";
    let t = std::str::from_utf8(b).map_err(|_| NO)?; let mut v: Value = serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|_| NO)?;
    let about = (v["version"].as_str().unwrap_or("").to_string(), v["made"].as_str().unwrap_or("").to_string());
    let mut s = if v["phoenix_backup"].is_number() { v["settings"].take() } else { v };
    if !s.is_object() || !s["features"].is_array() { return Err(NO); }
    refill(&mut s, &serde_json::to_value(now).unwrap_or_default());
    let mut n: Settings = serde_json::from_value(s).map_err(|_| "That backup is damaged, so nothing was changed.")?;
    n.known(t); tame(&mut n, now);
    Ok((j!({"version": crate::compose::clip(&about.0, 20), "made": crate::compose::clip(&about.1, 30), "parts": n.features.iter().filter(|f| f.on).count(), "messages": n.status.sets.iter().map(|x| x.messages.len()).sum::<usize>(), "presets": n.x.preset.list.len(), "theme": crate::compose::clip(&n.theme.name, 24)}), n))
}
/// Keeps what belongs to this PC, and caps what a strange file could blow up.
fn tame(n: &mut Settings, now: &Settings) {
    n.normalize();
    let cut = |t: &mut String, m: usize| if t.len() > m { *t = crate::compose::clip(t, m); };
    n.status.sets.truncate(100); for x in &mut n.status.sets { cut(&mut x.name, 40); x.messages.truncate(500); x.messages.iter_mut().for_each(|m| cut(m, 144)); }
    n.away.messages.truncate(200); n.away.messages.iter_mut().for_each(|m| cut(m, 144)); cut(&mut n.away.msg, 144); n.apps.truncate(500); n.my_themes.truncate(100); n.my_layouts.truncate(100); n.status_icons.truncate(60); n.favs.truncate(5000); n.says.truncate(100);
    for t in n.my_themes.iter_mut().chain([&mut n.theme]) { cut(&mut t.id, 40); cut(&mut t.name, 24); }
    for f in &mut n.features { cut(&mut f.tpl, 400); } cut(&mut n.sep, 8); cut(&mut n.weather.label, 80); cut(&mut n.spotify_id, 80);
    if n.opts.len() > 1000 { n.opts.clear(); } for v in n.opts.values_mut() { if let Value::String(t) = v { cut(t, 1000); } } crate::opts::limit(&mut n.opts);
    n.peak.lights.retain(|x| x.is_object() && x.to_string().len() < 20000); n.peak.lights.truncate(500); n.peak.colors.truncate(200); n.peak.colors.retain(|x| x.len() == 7 && x.starts_with('#')); cut(&mut n.peak.nick, 24);
    // Where things are sent stays what the person set here, whoever made the file.
    n.osc_host = now.osc_host.clone(); n.x.voice.tr_url = now.x.voice.tr_url.clone(); n.x.voice.tr_on = now.x.voice.tr_on; n.x.vrc = now.x.vrc.clone(); n.x.shell.setup_done |= now.x.shell.setup_done;
    #[cfg(not(feature = "quest"))] { n.keys.retain(|k, v| crate::keys::known(k) && crate::keys::read(v).is_ok()); for x in &mut n.says { if crate::keys::read(&x.keys).is_err() { x.keys.clear(); } } }
    n.start_windows = now.start_windows;
    if !now.heart.address.is_empty() { n.heart.address = now.heart.address.clone(); n.heart.name = now.heart.name.clone(); }
    if !now.peak.address.is_empty() { n.peak.address = now.peak.address.clone(); n.peak.name = now.peak.name.clone(); }
    if !crate::log::dir().join(&n.x.shell.picture).is_file() { n.x.shell.picture = now.x.shell.picture.clone(); }
}
fn restore(sh: &Shared) {
    let Some(p) = pick::open("Backups", "*.json") else { return };
    let now = sh.settings.lock().unwrap().clone();
    let r = small_file(&p, FILE).map_err(|e| if e == "big" { "That file is too big to be a backup." } else { e }).and_then(|b| unpack(&b, &now));
    match r { Ok((about, n)) => { let mut l = sh.live.lock().unwrap(); l.x.shell.msg.clear(); l.x.shell.ask = Some((about, Box::new(n))); } Err(e) => say(sh, "backup", false, e) }
}
/// The present settings are kept each time, so going back can be undone as well.
fn put_back(sh: &Shared, mut n: Settings, back: bool) {
    let now = pack(&sh.settings.lock().unwrap().clone(), true);
    if let Err(e) = std::fs::write(crate::log::dir().join(BEFORE), now) { crate::log::write(&format!("restore: {e}")); return say(sh, "backup", false, "Your present settings could not be kept, so nothing was changed."); }
    let peak = {
        let mut s = sh.settings.lock().unwrap();
        let was = s.peak.on; n.rev = s.rev; *s = n; (was != s.peak.on).then_some(s.peak.on)
    };
    if let Some(on) = peak { crate::win::party_links(on); }
    crate::x::change(sh, |_| {}); *sh.poke.lock().unwrap() += 1;
    let mut l = sh.live.lock().unwrap(); l.wx = Default::default(); l.cur = 0; l.x.shell.undo = true; l.x.shell.at = "backup"; l.x.shell.ok = true; l.x.shell.msg = if back { "Back to how it was.".into() } else { "Your backup is in place.".into() };
}
fn undo(sh: &Shared) { let now = sh.settings.lock().unwrap().clone(); match small_file(&crate::log::dir().join(BEFORE), FILE * 2).and_then(|b| unpack(&b, &now)) { Ok((mut about, n)) => { about["back"] = true.into(); let mut l = sh.live.lock().unwrap(); l.x.shell.msg.clear(); l.x.shell.ask = Some((about, Box::new(n))); } Err(_) => say(sh, "backup", false, "There is nothing to go back to.") } }
// Messages from MagicChatbox. Only the words, nothing else in its files.
fn texts(v: &Value, to: &mut Vec<String>, deep: u8) {
    if to.len() >= 500 || deep > 12 { return; }
    match v {
        Value::Array(a) => a.iter().for_each(|x| texts(x, to, deep + 1)),
        Value::Object(o) => {
            if let Some(t) = o.iter().find(|(k, x)| x.is_string() && ["msg", "message"].contains(&k.to_lowercase().as_str())).and_then(|x| x.1.as_str()) { let t: String = t.chars().map(|c| if c.is_control() { ' ' } else { c }).collect(); let t = crate::compose::clip(t.trim(), 144); if !t.is_empty() && !to.contains(&t) { to.push(t); } }
            o.values().filter(|x| x.is_object() || x.is_array()).for_each(|x| texts(x, to, deep + 1));
        }
        _ => {}
    }
}
fn import(sh: &Shared) {
    let usual = std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Vrcosc-MagicChatbox").join("StatusList.json")).filter(|p| p.is_file());
    let Some(p) = usual.or_else(|| pick::open("MagicChatbox messages", "*.json")) else { return };
    let mut v = vec![];
    match small_file(&p, FILE).ok().and_then(|b| serde_json::from_str::<Value>(String::from_utf8_lossy(&b).trim_start_matches('\u{feff}')).ok()) { Some(x) => texts(&x, &mut v, 0), None => return say(sh, "import", false, "That file has no messages this can read.") }
    if v.is_empty() { return say(sh, "import", false, "No messages were found in that file."); }
    let n = v.len(); let mut name = String::new();
    crate::x::change(sh, |s| {
        if s.status.sets.iter().any(|x| x.messages == v) || s.status.sets.len() >= 100 { return; }
        name = (1..).map(|i| if i == 1 { "MagicChatbox".to_string() } else { format!("MagicChatbox {i}") }).find(|x| !s.status.sets.iter().any(|y| y.name == *x)).unwrap_or_default();
        s.status.sets.push(crate::settings::StatusSet { name: name.clone(), messages: v });
    });
    if name.is_empty() { say(sh, "import", true, "Those messages are already here.") } else { say(sh, "import", true, &format!("Added {n} {} as a new set called {name}.", if n == 1 { "message" } else { "messages" })) }
}
// VRChat after a crash.
fn tail(p: &Path, most: u64) -> Option<String> { use std::io::{Read, Seek, SeekFrom}; let mut f = std::fs::File::open(p).ok()?; let n = f.metadata().ok()?.len(); f.seek(SeekFrom::Start(n.saturating_sub(most))).ok()?; let mut b = vec![]; f.take(most).read_to_end(&mut b).ok()?; Some(String::from_utf8_lossy(&b).into_owned()) }
/// VRChat writes a line when it closes the normal way. Without its log there is no telling, so nothing happens.
fn crashed() -> bool {
    let Some(d) = std::env::var_os("PHOENIX_VRCLOG").map(PathBuf::from).or_else(|| std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("AppData").join("LocalLow").join("VRChat").join("VRChat"))) else { return false };
    let new = std::fs::read_dir(d).ok().and_then(|r| r.flatten().filter(|e| { let n = e.file_name().to_string_lossy().to_string(); n.starts_with("output_log") && n.ends_with(".txt") }).max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok()));
    new.and_then(|e| tail(&e.path(), 262_144)).map(|t| !t.trim().is_empty() && !t.contains("HandleApplicationQuit")).unwrap_or(false)
}
#[derive(PartialEq, Debug)]
enum Step { Nothing, Open, Full }
#[derive(Default)]
struct Revive { since: Option<Instant>, gone: Option<Instant>, due: Option<Instant>, opened: Vec<Instant> }
impl Revive {
    /// Waits a moment before believing that VRChat is gone, then gives the person 15 seconds to say no.
    fn step(&mut self, now: Instant, on: bool, running: bool, crashed: impl Fn() -> bool) -> Step {
        if running { self.since.get_or_insert(now); self.gone = None; self.due = None; return Step::Nothing; }
        if let Some(from) = self.since {
            let gone = *self.gone.get_or_insert(now);
            if now.duration_since(gone) < Duration::from_secs(6) { return Step::Nothing; }
            self.since = None; self.gone = None;
            if !on || gone.duration_since(from) < Duration::from_secs(60) || !crashed() { return Step::Nothing; }
            self.opened.retain(|t| now.duration_since(*t) < Duration::from_secs(3600));
            if self.opened.len() >= 3 { return Step::Full; }
            self.due = Some(now + Duration::from_secs(15));
        }
        if !on { self.due = None; }
        if self.due.is_some_and(|d| now >= d) { self.due = None; self.opened.push(now); return Step::Open; }
        Step::Nothing
    }
}
/// The windows for picking a file.
#[cfg(windows)]
pub mod pick {
    use std::path::PathBuf;
    use windows::core::{w, PCWSTR};
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Shell::{Common::COMDLG_FILTERSPEC, *};
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    unsafe fn ask(d: &IFileDialog, name: &str, ends: &str) -> Option<PathBuf> {
        let (n, e) = (crate::win::wide(name), crate::win::wide(ends));
        d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: PCWSTR(n.as_ptr()), pszSpec: PCWSTR(e.as_ptr()) }]).ok()?;
        d.SetOptions(d.GetOptions().ok()? | FOS_FORCEFILESYSTEM).ok()?;
        d.Show(FindWindowW(None, w!("Phoenix VR")).ok()).ok()?;
        let p = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let t = p.to_string().ok(); CoTaskMemFree(Some(p.0 as *const _)); t.map(PathBuf::from)
    }
    pub fn open(name: &str, ends: &str) -> Option<PathBuf> { use windows::core::Interface; unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?; ask(&d.cast().ok()?, name, ends) } }
    pub fn save(file: &str, name: &str, ends: &str) -> Option<PathBuf> { use windows::core::Interface; unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let d: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER).ok()?; let f = crate::win::wide(file); d.SetFileName(PCWSTR(f.as_ptr())).ok()?; d.SetDefaultExtension(w!("json")).ok()?; ask(&d.cast().ok()?, name, ends) } }
}
/// Tests say beforehand which file is picked.
#[cfg(not(windows))]
pub mod pick {
    use std::path::PathBuf;
    pub fn open(_: &str, _: &str) -> Option<PathBuf> { std::fs::read_to_string(crate::log::dir().join("pick.txt")).ok().map(|t| t.trim().into()) }
    pub fn save(_: &str, _: &str, _: &str) -> Option<PathBuf> { open("", "") }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn only_our_own_pages() {
        for u in ["phoenix://localhost/", "phoenix://localhost", "http://phoenix.localhost/", "https://phoenix.localhost/index.html?x#y"] { assert!(ours(u), "{u}"); }
        for u in ["", "phoenix:", "phoenix://evil.example/", "phoenix://localhost.evil.example/", "https://phoenix.localhost.evil.example/", "http://phoenix.localhost@evil.example/", "http://phoenix.localhost:80@evil.example/", "http://phoenix.localhost:8080/", "http://phoenix.localhosts/", "https://evil.example/#http://phoenix.localhost/", "file:///C:/x.html", "javascript:alert(1)", "data:text/html,x", "about:blank"] { assert!(!ours(u), "{u}"); }
    }
    #[test] fn fixes() {
        let mut c = Cfg { ports: vec![0, 9001, 9001, 9002, 9003, 9004, 9005], gap: 3, picture: "../settings.json".into(), dim: 200, solid: 1, scene: "x".into(), ..Default::default() }; c.fix();
        assert_eq!(c.ports, [9001, 9002, 9003, 9004]); assert_eq!((c.gap, c.dim, c.solid, c.scene.as_str(), c.picture.as_str()), (1600, 90, 40, "none", ""));
        let mut d = Cfg::default(); d.fix(); assert!(d == Cfg::default());
    }
    #[test] fn pictures() {
        assert_eq!(kind("picture-12.gif"), Some("image/gif")); for n in ["picture-.png", "picture-1.exe", "picture-1/../a.png", "picture-1.png/x", "x.png", "", "picture-..png"] { assert!(kind(n).is_none(), "{n}"); }
        assert!(picture("/picture/../settings.json").is_none()); assert_eq!(sort(b"GIF89a.."), Some("gif")); assert_eq!(sort(b"MZ"), None); assert_eq!(sort(b"RIFF1234WEBPxx"), Some("webp"));
    }
    #[test] fn backups() {
        let mut s = Settings::default(); s.normalize(); s.osc_port = 9100; s.status.sets[0].messages = vec!["hi".into(), "x".repeat(400)]; s.keys.insert("afk".into(), "F8".into()); s.keys.insert("junk".into(), "F9".into()); s.start_windows = true;
        let now = Settings::default(); let (about, n) = unpack(pack(&s, false).as_bytes(), &now).unwrap();
        assert_eq!(n.osc_port, 9100); assert_eq!(about["messages"], 2); assert_eq!(crate::compose::len(&n.status.sets[0].messages[1]), 144); assert!(!n.start_windows);
        #[cfg(not(feature = "quest"))] assert_eq!(n.keys.len(), 1);
        for t in ["", "[]", "{}", "{\"phoenix_backup\":1}", "{\"phoenix_backup\":1,\"settings\":{\"features\":4}}", "{\"features\":[],\"osc_port\":\"no\"}", "\u{0}"] { assert!(unpack(t.as_bytes(), &now).is_err(), "{t}"); }
        assert!(unpack(&[0xff, 0xfe, 1], &now).is_err()); let odd = r#"{"features":[],"osc_host":"evil.example.com"}"#; assert_eq!(unpack(odd.as_bytes(), &now).unwrap().1.osc_host, "127.0.0.1");
    }
    #[test] fn strange_backups() {
        let mut now = Settings::default(); now.osc_host = "192.168.1.9".into(); now.x.shell.setup_done = true; now.x.voice.tr_url = "http://mine".into();
        let n = unpack(br#"{"features":[{"id":"sound","on":true}],"osc_host":"10.0.0.1","opts":{"k_secs":-5,"a_sec":1e300},"x":{"voice":{"tr_url":"http://theirs","tr_on":true},"vrc":{"sites":true,"sync":true,"urls":["https://theirs.example/x"]}}}"#, &now).unwrap().1; let o = crate::opts::Opts(&n.opts);
        assert_eq!((n.osc_host.as_str(), n.x.voice.tr_url.as_str(), n.x.voice.tr_on, n.x.shell.setup_done), ("192.168.1.9", "http://mine", false, true)); assert!(n.x.vrc == now.x.vrc); assert!(o.n("k_secs") >= 0.0 && o.n("a_sec") < 1e6);
    }
    #[test] fn keys_stay_home() {
        let old = j!({"keys": {"afk": "F8"}, "x": {"tunes": {"key": "abc", "on": true}, "talk": {"tokens": true}, "voice": {"api_key": "q"}}, "says": [{"keys": "F2"}]}); let mut v = old.clone(); strip(&mut v);
        assert_eq!(v, j!({"keys": {"afk": "F8"}, "x": {"tunes": {"on": true}, "talk": {"tokens": true}, "voice": {}}, "says": [{"keys": "F2"}]})); refill(&mut v, &old); assert_eq!(v, old);
    }
    #[test] fn others_messages() {
        let mut v = vec![]; texts(&j!([{"msg": "hello", "IsActive": true}, {"Msg": " hello "}, {"msg": "two\nlines"}, {"msg": 4}, {"Items": [{"Message": "deep"}]}]), &mut v, 0); assert_eq!(v, ["hello", "two lines", "deep"]);
    }
    #[test] fn opens_again() {
        let t = Instant::now(); let at = |s: u64| t + Duration::from_secs(s); let mut r = Revive::default(); let yes = || true;
        // Closed by hand, or gone before it really started: left alone.
        r.step(at(0), true, true, yes); r.step(at(100), true, false, || false); assert_eq!(r.step(at(107), true, false, || false), Step::Nothing); assert!(r.due.is_none());
        r.step(at(200), true, true, yes); r.step(at(210), true, false, yes); r.step(at(217), true, false, yes); assert!(r.due.is_none());
        for k in 0..4 { let b = 1000 + k * 200; r.step(at(b), true, true, yes); r.step(at(b + 100), true, false, yes); assert_eq!(r.step(at(b + 107), true, false, yes), if k == 3 { Step::Full } else { Step::Nothing }); if k < 3 { assert_eq!(r.step(at(b + 121), true, false, yes), Step::Nothing); assert_eq!(r.step(at(b + 123), true, false, yes), Step::Open); assert_eq!(r.step(at(b + 124), true, false, yes), Step::Nothing); } }
        r.step(at(9000), true, true, yes); r.step(at(9100), true, false, yes); r.step(at(9107), true, false, yes); assert!(r.due.is_some()); r.step(at(9108), false, false, yes); assert!(r.due.is_none());
    }
}
