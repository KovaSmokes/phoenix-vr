//! Reading aloud, sound clips, talking instead of typing, and translating.
//! Voices, sounds and speech recognition all come from Windows itself. The microphone is open only between `Mic::open` and the
//! end of `listen`, what it hears stays in memory, and only a LibreTranslate address the person typed in ever gets any text.
#![allow(dead_code)]
use crate::compose::{clip, len, LIMIT};
use crate::engine::Shared;
use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
const QUEUE: usize = 5;
const SOUNDS: usize = 24;
const BIG: u64 = 20 * 1024 * 1024;
/// The longest anyone can talk in one go, in seconds.
const TALK: u64 = 60;
/// Sound samples a second from the microphone.
const RATE: usize = 16000;
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Sound { pub id: String, pub name: String, /// The copy's name in the sounds folder, never a path.
    pub file: String, pub volume: u32, pub keys: String }
impl Default for Sound { fn default() -> Self { Sound { id: String::new(), name: String::new(), file: String::new(), volume: 100, keys: String::new() } } }
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { /// Read aloud.
    pub on: bool, pub voice: String, pub out: String, /// 0.5 to 2 times the usual speed.
    pub rate: f64, pub volume: u32, /// What gets read.
    pub messages: bool, pub alerts: bool,
    /// The sound clips and their hotkeys.
    pub board: bool, pub sounds: Vec<Sound>, pub board_out: String, pub board_volume: u32, pub caption: bool, pub caption_text: String, pub caption_secs: u32, pub stop_keys: String,
    /// Talk to type.
    pub talk: bool, /// hold, tap
    pub talk_mode: String, pub talk_keys: String, pub mic: String, pub ear: String, /// Send without showing the text first.
    pub talk_send: bool, pub beep: bool, pub dots: bool, /// Translate what was said.
    pub talk_tr: bool,
    /// Translate, through the person's own LibreTranslate address.
    pub tr_on: bool, pub tr_url: String, pub tr_from: String, pub tr_to: String, /// Send what was typed as well.
    pub tr_both: bool }
impl Default for Cfg { fn default() -> Self { Cfg { on: false, voice: String::new(), out: String::new(), rate: 1.0, volume: 80, messages: true, alerts: true,
    board: false, sounds: vec![], board_out: String::new(), board_volume: 80, caption: false, caption_text: "Playing: {name}".into(), caption_secs: 5, stop_keys: String::new(),
    talk: false, talk_mode: "hold".into(), talk_keys: "F8".into(), mic: String::new(), ear: String::new(), talk_send: false, beep: true, dots: true, talk_tr: false,
    tr_on: false, tr_url: String::new(), tr_from: "auto".into(), tr_to: "es".into(), tr_both: true } } }
/// Letters and digits only, so it is safe in a file name.
fn word(t: &str, max: usize) -> bool { !t.is_empty() && t.len() <= max && t.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) }
fn file_ok(f: &str) -> bool { f.split_once('.').map(|(a, b)| word(a, 24) && ["mp3", "wav", "ogg", "m4a"].contains(&b)).unwrap_or(false) }
fn code_ok(c: &str) -> bool { !c.is_empty() && c.len() <= 10 && c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') }
impl Cfg { pub fn fix(&mut self) {
    let cut = |t: &mut String, n: usize| *t = clip(&t.chars().filter(|c| !c.is_control()).collect::<String>(), n);
    for t in [&mut self.voice, &mut self.out, &mut self.board_out, &mut self.mic, &mut self.ear] { cut(t, 400); } for t in [&mut self.talk_keys, &mut self.stop_keys] { cut(t, 40); }
    self.rate = if self.rate.is_finite() { (self.rate.clamp(0.5, 2.0) * 20.0).round() / 20.0 } else { 1.0 }; self.volume = self.volume.min(100); self.board_volume = self.board_volume.min(100);
    let mut seen = std::collections::HashSet::new(); self.sounds.retain(|s| word(&s.id, 24) && file_ok(&s.file) && seen.insert(s.id.clone())); self.sounds.truncate(SOUNDS);
    for s in &mut self.sounds { cut(&mut s.name, 40); if s.name.trim().is_empty() { s.name = "Sound".into(); } cut(&mut s.keys, 40); s.volume = s.volume.min(100); }
    cut(&mut self.caption_text, 60); self.caption_secs = self.caption_secs.clamp(2, 30);
    if !["hold", "tap"].contains(&self.talk_mode.as_str()) { self.talk_mode = "hold".into(); }
    cut(&mut self.tr_url, 200); if !code_ok(&self.tr_from) { self.tr_from = "auto".into(); } if !code_ok(&self.tr_to) || self.tr_to == "auto" { self.tr_to = "es".into(); }
} }
/// Something to pick from: what Windows calls it, and its name.
#[derive(Clone, Default, Serialize)]
pub struct Item { pub id: String, pub name: String, pub lang: String }
#[derive(Default, Clone)]
pub struct Lists { pub voices: Vec<Item>, pub outs: Vec<Item>, pub mics: Vec<Item>, pub ears: Vec<Item> }
#[derive(Default)]
pub struct State { pub lists: Lists, /// Set once Windows has been asked for its voices and devices.
    pub looked: bool, /// Waiting to be read, and what is being read now.
    pub queue: VecDeque<String>, pub saying: String, /// Goes up to stop the reading.
    pub hush: u64, pub say_msg: String, /// The clips playing now.
    pub playing: Vec<String>, pub sound_msg: String, pub caption: String, /// "", listening, thinking
    pub ear: String, pub since: Option<Instant>, pub level: f32, /// What was heard, until it is sent or thrown away.
    pub heard: String, pub ear_msg: String, /// Counts the times someone talked, so a late answer to an old one is dropped.
    pub turn: u64, pub tr_busy: bool, pub tr_in: String, pub tr_out: String, pub tr_msg: String, pub tr_key: bool }
pub fn json(t: &State, _: &Cfg) -> Value {
    j!({ "looked": t.looked, "voices": t.lists.voices, "outs": t.lists.outs, "mics": t.lists.mics, "ears": t.lists.ears, "saying": t.saying, "waiting": t.queue.len(), "say_msg": t.say_msg, "playing": t.playing, "sound_msg": t.sound_msg,
        "ear": t.ear, "secs": t.since.map(|s| s.elapsed().as_secs()).unwrap_or(0), "level": (t.level * 100.0).round(), "heard": t.heard, "turn": t.turn, "ear_msg": t.ear_msg, "tr_busy": t.tr_busy, "tr_in": t.tr_in, "tr_out": t.tr_out, "tr_msg": t.tr_msg, "tr_key": t.tr_key })
}
#[derive(PartialEq, Debug)]
enum Board { Play(String), Stop(String), All }
#[derive(PartialEq, Debug, Clone, Copy)]
enum Ear { /// The hotkey or the button in the window.
    Key, Page, /// The button is still held down.
    Beat, Off, Drop }
static BOARD: OnceLock<Sender<Board>> = OnceLock::new();
static EAR: OnceLock<Sender<Ear>> = OnceLock::new();
static PICKING: AtomicBool = AtomicBool::new(false);
fn board(b: Board) { if let Some(t) = BOARD.get() { let _ = t.send(b); } }
fn ear(e: Ear) { if let Some(t) = EAR.get() { let _ = t.send(e); } }
fn cfg(sh: &Shared) -> Cfg { sh.settings.lock().unwrap().x.voice.clone() }
fn live<T>(sh: &Shared, f: impl FnOnce(&mut State) -> T) -> T { f(&mut sh.live.lock().unwrap().x.voice) }
/// "look", "test", "read" {text}, "hush", "sound_add", "sound_del" {id}, "sound" {id}, "sound_stop" {id}, "sounds_stop",
/// "talk" {on}, "talk_beat", "talk_drop", "heard_send" {text}, "heard_drop", "translate" {text}, "tr_send", "tr_key" {key}.
pub fn command(sh: &Shared, what: &str, v: &Value) {
    if cfg!(feature = "quest") { return; }
    let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
    match what {
        "look" => { let sh = sh.clone(); std::thread::spawn(move || { let l = imp::lists(); live(&sh, |s| { s.lists = l; s.looked = true; }); }); }
        "test" => push(sh, "Hello! This is how your messages will sound."),
        "read" => push(sh, &t("text")),
        "hush" => hush(sh),
        "sound_add" => { let sh = sh.clone(); std::thread::spawn(move || add(&sh)); }
        "sound_del" => remove(sh, &t("id")),
        "sound" => board(Board::Play(t("id"))), "sound_stop" => board(Board::Stop(t("id"))), "sounds_stop" => board(Board::All),
        "talk" => ear(if v["on"] == true { Ear::Page } else { Ear::Off }), "talk_beat" => ear(Ear::Beat), "talk_drop" => ear(Ear::Drop),
        "heard_send" => { live(sh, |s| { s.heard.clear(); s.ear_msg.clear(); }); send(sh, &t("text")); }
        "heard_drop" => live(sh, |s| { s.heard.clear(); s.ear_msg.clear(); }),
        "translate" => { let (sh, t) = (sh.clone(), clip(t("text").trim(), 500)); if t.is_empty() { return; }
            if live(&sh, |s| { let b = s.tr_busy; if !b { s.tr_busy = true; s.tr_msg.clear(); s.tr_out.clear(); } b }) { return; }
            std::thread::spawn(move || { let r = translate(&cfg(&sh), &t); live(&sh, |s| { s.tr_busy = false; match r { Ok(x) => { s.tr_in = t; s.tr_out = x; } Err(e) => s.tr_msg = e } }); }); }
        "tr_send" => { let both = cfg(sh).tr_both; let t = live(sh, |s| join(&s.tr_in, &s.tr_out, both)); send(sh, &t); }
        "tr_key" => { let (k, url) = (clip(t("key").trim(), 200), cfg(sh).tr_url); let ok = keep_key(&url, &k); live(sh, |s| { s.tr_key = ok && !k.is_empty(); s.tr_msg = if ok { String::new() } else { "The key could not be saved.".into() }; }); }
        _ => {}
    }
}
/// The same as Send beside the chatbox.
fn send(sh: &Shared, t: &str) { let t = t.trim(); if !t.is_empty() { crate::talk::command(sh, "say", &j!({ "text": clip(t, LIMIT) })); } }
// Hotkeys. keys.rs registers them, so another app or another action can't have the same ones.
/// What the person set, while the thing it belongs to is on.
pub fn hotkeys(s: &Settings) -> Vec<(String, String)> {
    let c = &s.x.voice; let mut v = vec![];
    if c.talk { v.push(("voice:talk".to_string(), c.talk_keys.clone())); } if c.board || c.on { v.push(("voice:stop".to_string(), c.stop_keys.clone())); }
    if c.board { v.extend(c.sounds.iter().map(|x| (format!("sound:{}", x.id), x.keys.clone()))); } v
}
/// Keeps a hotkey that Windows accepted. False when it belongs to something else.
pub fn put_key(s: &mut Settings, id: &str, keys: &str) -> bool {
    let c = &mut s.x.voice;
    match id { "voice:talk" => c.talk_keys = keys.into(), "voice:stop" => c.stop_keys = keys.into(), _ => { let Some(i) = id.strip_prefix("sound:") else { return false }; if let Some(x) = c.sounds.iter_mut().find(|x| x.id == i) { x.keys = keys.into(); } } } true
}
/// A hotkey was pressed. False when it belongs to something else.
pub fn press(sh: &Shared, id: &str) -> bool {
    match id { "voice:talk" => ear(Ear::Key), "voice:stop" => { board(Board::All); hush(sh); } _ => { let Some(i) = id.strip_prefix("sound:") else { return false }; board(Board::Play(i.into())); } } true
}
fn vk(_t: &str) -> Option<u32> { #[cfg(not(feature = "quest"))] return crate::keys::read(_t).ok().map(|x| x.1); #[cfg(feature = "quest")] None }
// Reading aloud.
/// For cards in the headset: reads the text when the person asked for that. Takes the settings lock, then the live lock.
pub fn alert(sh: &Shared, t: &str) { let c = cfg(sh); if c.on && c.alerts { push(sh, t); } }
/// Puts something in line to be read.
pub fn push(sh: &Shared, t: &str) { let t = spoken(t); if !t.is_empty() { live(sh, |s| queue(&mut s.queue, t)); } }
/// When too much comes at once the oldest waiting line goes, because the newest matters most.
fn queue(q: &mut VecDeque<String>, t: String) { if q.back() == Some(&t) { return; } while q.len() >= QUEUE { q.pop_front(); } q.push_back(t); }
fn hush(sh: &Shared) { live(sh, |s| { s.queue.clear(); s.hush += 1; }); }
/// Leaves out what a voice would stumble over: pictures, decoration and web addresses.
fn spoken(t: &str) -> String {
    let mut o = String::new();
    for w in t.split_whitespace() {
        let w: String = if w.contains("://") || w.starts_with("www.") { "a link".into() } else { w.chars().filter(|c| c.is_alphanumeric() || ".,!?:;'’\"()-+%°/&@#$€£".contains(*c) || ('\u{0900}'..='\u{0dff}').contains(c) || ('\u{0e00}'..='\u{0e7f}').contains(c)).collect() };
        if !w.chars().any(|c| c.is_alphanumeric()) { continue; }
        if !o.is_empty() { o.push(' '); } o.push_str(&w);
    }
    clip(&o, 300)
}
/// Watches for messages that take over the chatbox, and reads whatever is in line.
fn mouth(sh: Shared) {
    let mut now: Option<(imp::Player, u64)> = None; let mut seen: [Option<Instant>; 2] = [None, None]; let mut turn = 0;
    loop {
        std::thread::sleep(Duration::from_millis(200));
        let c = cfg(&sh);
        let mut old = None; let next = {
            let mut l = sh.live.lock().unwrap(); let said = [l.x.show.as_ref().filter(|x| !x.raw).map(|x| (x.at, x.text.clone())), l.say.as_ref().map(|x| (x.1, x.0.clone()))]; let v = &mut l.x.voice;
            for (i, s) in said.into_iter().enumerate() { if let Some((at, t)) = s { if seen[i] != Some(at) { seen[i] = Some(at); let t2 = spoken(&t); if c.on && c.messages && t != v.caption && !t2.is_empty() { queue(&mut v.queue, t2); } } } }
            let stop = v.hush != turn; turn = v.hush;
            if let Some((p, at)) = &now { if stop || p.done() || at + 90 < l.tick { old = now.take(); l.x.voice.saying.clear(); } }
            if now.is_none() { let t = l.x.voice.queue.pop_front(); if let Some(t) = &t { l.x.voice.saying = t.clone(); } t.map(|t| (t, l.tick)) } else { None }
        };
        // Letting go of a player can take a moment.
        drop(old); let Some((t, tick)) = next else { continue };
        match imp::speak(&t, &c) { Ok(p) => { let note = p.note(); now = Some((p, tick)); live(&sh, |s| s.say_msg = note); } Err(e) => { crate::log::write(&format!("read aloud: {e}")); live(&sh, |s| { s.saying.clear(); s.say_msg = e; }); } }
    }
}
// Sound clips.
fn folder() -> PathBuf { crate::log::dir().join("sounds") }
/// The kind of sound by what is in the file, whatever it is called.
fn kind(b: &[u8]) -> Option<&'static str> {
    if b.len() < 12 { return None; }
    if &b[..4] == b"RIFF" && &b[8..12] == b"WAVE" { Some("wav") } else if &b[..4] == b"OggS" { Some("ogg") } else if &b[4..8] == b"ftyp" { Some("m4a") }
    else if &b[..3] == b"ID3" || (b[0] == 0xff && b[1] & 0xe0 == 0xe0 && b[1] & 0x06 != 0) { Some("mp3") } else { None }
}
/// Copies one file into the sounds folder. The original is never changed.
fn copy_in(p: &Path, to: &Path) -> Result<Sound, String> {
    use std::io::Read;
    let name = clip(p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default().trim(), 40); let bad = |t: &str| format!("“{name}” {t}");
    let m = std::fs::metadata(p).map_err(|_| bad("could not be opened."))?; if !m.is_file() { return Err(bad("is not a file.")); } if m.len() > BIG { return Err(bad("is over 20 MB. Pick a shorter clip.")); }
    let mut b = vec![]; std::fs::File::open(p).and_then(|f| f.take(BIG + 1).read_to_end(&mut b)).map_err(|_| bad("could not be read."))?; if b.len() as u64 > BIG { return Err(bad("is over 20 MB. Pick a shorter clip.")); }
    let k = kind(&b).ok_or_else(|| bad("is not an mp3, wav, ogg or m4a sound."))?;
    let id = format!("s{:016x}", rand::random::<u64>()); let file = format!("{id}.{k}");
    std::fs::create_dir_all(to).and_then(|_| std::fs::write(to.join(&file), b)).map_err(|_| bad("could not be copied. Is the disk full?"))?;
    Ok(Sound { id, name, file, ..Default::default() })
}
fn add(sh: &Shared) {
    if PICKING.swap(true, SeqCst) { return; }
    let files = imp::pick(); PICKING.store(false, SeqCst); let mut room = SOUNDS.saturating_sub(cfg(sh).sounds.len()); let mut msg = String::new(); let mut got = vec![];
    for f in files { if room == 0 { msg = format!("You can keep {SOUNDS} sounds. Remove one to add another."); break; } match copy_in(&f, &folder()) { Ok(s) => { got.push(s); room -= 1; } Err(e) => msg = e } }
    live(sh, |s| s.sound_msg = msg);
    if !got.is_empty() { crate::x::change(sh, |s| { let v = &mut s.x.voice; if v.sounds.is_empty() { v.board = true; } v.sounds.extend(got); }); }
}
fn remove(sh: &Shared, id: &str) {
    board(Board::Stop(id.into())); let mut gone = None;
    crate::x::change(sh, |s| if let Some(i) = s.x.voice.sounds.iter().position(|x| x.id == id) { gone = Some(s.x.voice.sounds.remove(i)); });
    if let Some(g) = gone.filter(|g| file_ok(&g.file)) { std::thread::spawn(move || for _ in 0..10 { if std::fs::remove_file(folder().join(&g.file)).is_ok() { break; } std::thread::sleep(Duration::from_millis(500)); }); }
}
fn caption(c: &Cfg, name: &str) -> String { clip(&if c.caption_text.trim().is_empty() { name.to_string() } else { c.caption_text.replace("{name}", name) }, LIMIT) }
fn player(sh: Shared, rx: Receiver<Board>) {
    let mut on: Vec<(String, imp::Player)> = vec![];
    loop {
        // With nothing playing there is nothing to look after, so it just waits.
        let m = if on.is_empty() { rx.recv().map_err(|_| RecvTimeoutError::Disconnected) } else { rx.recv_timeout(Duration::from_millis(200)) };
        let before: Vec<String> = on.iter().map(|x| x.0.clone()).collect(); let mut msg = None;
        match m {
            Ok(Board::All) => on.clear(), Ok(Board::Stop(id)) => on.retain(|x| x.0 != id),
            Ok(Board::Play(id)) => {
                let c = cfg(&sh); let Some(s) = c.sounds.iter().find(|x| x.id == id).filter(|_| c.board) else { continue };
                on.retain(|x| x.0 != id); if on.len() >= 8 { on.remove(0); }
                match imp::play(&folder().join(&s.file), &c.board_out, s.volume * c.board_volume / 100) {
                    Ok(p) => { msg = Some(p.note()); on.push((id, p)); if c.caption { show_caption(&sh, &caption(&c, &s.name), c.caption_secs); } }
                    Err(e) => { crate::log::write(&format!("sound: {e}")); msg = Some(e); }
                }
            }
            Err(RecvTimeoutError::Disconnected) => return, Err(_) => {}
        }
        on.retain(|x| { let d = x.1.done(); if d && x.1.failed() { msg = Some("Windows could not play that sound. The file may be damaged.".into()); } !d });
        let now: Vec<String> = on.iter().map(|x| x.0.clone()).collect();
        if now != before || msg.is_some() { live(&sh, |s| { s.playing = now; if let Some(m) = msg { s.sound_msg = m; } }); }
    }
}
/// Never on top of something the person sent by hand.
fn show_caption(sh: &Shared, t: &str, secs: u32) {
    { let mut l = sh.live.lock().unwrap(); if l.say.is_some() || l.x.show.as_ref().map(|x| x.text != l.x.voice.caption && x.at.elapsed().as_secs_f64() < x.secs).unwrap_or(false) { return; } l.x.voice.caption = t.into(); }
    crate::x::show(sh, t, secs as f64, false);
}
// Talk to type.
/// Loudest moment, from 0 to 1.
fn peak(p: &[i16]) -> f32 { p.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0) as f32 / 32768.0 }
/// Why there is nothing to recognize, if so.
fn judge(p: &[i16]) -> Option<&'static str> { if p.len() < RATE * 3 / 10 { Some("That was too short. Keep it held while you talk.") } else if peak(p) < 0.004 { Some("The microphone was silent. Check that it isn’t muted, and that Windows lets apps use it (Settings, Privacy, Microphone).") } else { None } }
/// When to stop listening. Whatever goes wrong with a key or the window, it always ends.
fn over(from: Ear, hold: bool, down: bool, beat: Duration, all: Duration) -> bool { all >= Duration::from_secs(TALK) || (hold && match from { Ear::Key => !down, _ => beat > Duration::from_secs(3) }) }
fn typing(sh: &Shared, on: bool) { let (h, p) = { let s = sh.settings.lock().unwrap(); if !s.sending { return; } (s.osc_host.clone(), s.osc_port) }; sh.osc.send(&h, p, "/chatbox/typing", &[crate::osc::Arg::Bool(on)]); }
fn ears(sh: Shared, rx: Receiver<Ear>) { while let Ok(m) = rx.recv() { if matches!(m, Ear::Key | Ear::Page) { listen(&sh, &rx, m); } } }
fn listen(sh: &Shared, rx: &Receiver<Ear>, from: Ear) {
    let c = cfg(sh); if !c.talk { return; }
    let hold = c.talk_mode == "hold"; let key = vk(&c.talk_keys).unwrap_or(0); let t0 = Instant::now(); let mut beat = t0;
    // The sign goes up before the microphone opens, and comes down after it has closed.
    let turn = live(sh, |s| { s.turn += 1; s.ear = "listening".into(); s.since = Some(t0); s.level = 0.0; s.ear_msg.clear(); s.turn });
    let off = |msg: &str| live(sh, |s| { s.ear.clear(); s.since = None; s.level = 0.0; s.ear_msg = msg.into(); });
    let mut mic = match imp::Mic::open(&c.mic) { Ok(m) => m, Err(e) => { crate::log::write(&format!("microphone: {e}")); return off(&e); } };
    if c.beep { imp::beep(true); } if c.dots { typing(sh, true); }
    let (mut pcm, mut keep, mut look, mut dots): (Vec<i16>, bool, Instant, Instant) = (vec![], true, t0, t0);
    loop {
        match rx.recv_timeout(Duration::from_millis(30)) {
            Ok(Ear::Off) | Err(RecvTimeoutError::Disconnected) => break, Ok(Ear::Drop) => { keep = false; break; } Ok(Ear::Beat) => beat = Instant::now(),
            // Pressing again is how it ends in the other way of working.
            Ok(_) if !hold => break, _ => {}
        }
        let n = pcm.len(); mic.read(&mut pcm);
        if look.elapsed() > Duration::from_millis(250) { look = Instant::now(); let a = peak(&pcm[n.min(pcm.len().saturating_sub(RATE / 5))..]); live(sh, |s| s.level = a); if !cfg(sh).talk { keep = false; break; } }
        if c.dots && dots.elapsed() > Duration::from_secs(2) { dots = Instant::now(); typing(sh, true); }
        if over(from, hold, imp::down(key), beat.elapsed(), t0.elapsed()) { break; }
    }
    mic.close(&mut pcm); if c.beep { imp::beep(false); } if c.dots { typing(sh, false); }
    if !keep { return off(""); }
    // A quick tap says yes to the text that is waiting.
    if hold && from == Ear::Key && t0.elapsed() < Duration::from_millis(350) { let t = live(sh, |s| std::mem::take(&mut s.heard)); if !t.is_empty() { off(""); return send(sh, &t); } }
    if let Some(e) = judge(&pcm) { return off(e); }
    live(sh, |s| { s.ear = "thinking".into(); s.since = None; s.level = 0.0; });
    let sh = sh.clone();
    std::thread::spawn(move || {
        let r = imp::hear(&pcm, &c.ear); drop(pcm); if let Err(e) = &r { crate::log::write(&format!("talk to type: {e}")); }
        let (t, mut msg) = match r { Ok(t) => (clip(t.trim(), LIMIT), String::new()), Err(e) => (String::new(), e) }; let mut go = c.talk_send; let mut out = t.clone();
        if t.is_empty() { if msg.is_empty() { msg = "No words came through. Try again, a little closer to the microphone.".into(); } go = false; }
        else if c.talk_tr && c.tr_on { match translate(&c, &t) { Ok(x) => out = join(&t, &x, c.tr_both), Err(e) => { msg = format!("Not translated. {e}"); go = false; } } }
        let fresh = live(&sh, |s| { if s.turn != turn { return false; } s.ear.clear(); s.ear_msg = msg; if !go && !out.is_empty() { s.heard = out.clone(); } true });
        if fresh && go { send(&sh, &out); }
    });
}
// Translate.
/// Tidies the address and says no to anything that isn't one. Without https it has to be on this PC or the home network.
fn address(u: &str) -> Result<String, String> {
    let u = u.trim().trim_end_matches('/'); let u = u.strip_suffix("/translate").unwrap_or(u); if u.is_empty() { return Err("Type your LibreTranslate address first.".into()); }
    let (safe, rest) = if let Some(r) = u.strip_prefix("https://") { (true, r) } else if let Some(r) = u.strip_prefix("http://") { (false, r) } else { return Err("The address has to start with https:// or http://".into()) };
    if rest.is_empty() || rest.starts_with('/') || rest.contains(['@', '?', '#', '\\']) || rest.contains(char::is_whitespace) { return Err("That address doesn’t look right.".into()); }
    let host = rest.split('/').next().unwrap_or(""); let name = if host.starts_with('[') { host.split(']').next().unwrap_or("").trim_start_matches('[') } else { host.split(':').next().unwrap_or("") };
    let home = name.eq_ignore_ascii_case("localhost") || match name.parse::<std::net::IpAddr>() { Ok(std::net::IpAddr::V4(a)) => a.is_loopback() || a.is_private(), Ok(std::net::IpAddr::V6(a)) => a.is_loopback(), Err(_) => false };
    if !safe && !home { return Err("Use an https:// address. Without it, others on the way could read your text.".into()); } Ok(u.into())
}
fn key_file() -> PathBuf { crate::log::dir().join("translate.key") }
/// The key is locked to this Windows account, and to the address it was typed in for.
fn keep_key(url: &str, k: &str) -> bool { if k.is_empty() { return std::fs::remove_file(key_file()).is_ok() || !key_file().exists(); } let Ok(u) = address(url) else { return false }; crate::win::lock(j!({ "url": u, "key": k }).to_string().as_bytes()).map(|b| std::fs::write(key_file(), b).is_ok()).unwrap_or(false) }
fn key_for(url: &str) -> Option<String> { let v: Value = serde_json::from_slice(&crate::win::unlock(&std::fs::read(key_file()).ok()?)?).ok()?; if v["url"] != url { return None; } v["key"].as_str().map(String::from) }
/// The text goes to the typed address and nowhere else, so it never follows a page that sends it on.
fn translate(c: &Cfg, t: &str) -> Result<String, String> {
    use std::io::Read;
    if !c.tr_on { return Err("Translating is off.".into()); } let u = address(&c.tr_url)?; let t = clip(t, 500);
    let mut b = j!({ "q": t, "source": c.tr_from, "target": c.tr_to, "format": "text" }); if let Some(k) = key_for(&u) { b["api_key"] = k.into(); }
    let r = crate::web::builder().timeout(Duration::from_secs(15)).redirects(0).build().post(&format!("{u}/translate")).set("Content-Type", "application/json").send_string(&b.to_string());
    let read = |r: ureq::Response| { let mut s = String::new(); let _ = r.into_reader().take(64 * 1024).read_to_string(&mut s); s };
    match r { Ok(r) if r.status() == 200 => answer(&read(r)), Ok(_) => Err("That address sends you somewhere else. Use the final one.".into()), Err(ureq::Error::Status(n, r)) => Err(refusal(n, &read(r))), Err(_) => Err("Could not reach that address. Check it, and that the translator is running.".into()) }
}
fn answer(b: &str) -> Result<String, String> { let v: Value = serde_json::from_str(b).unwrap_or(Value::Null); let t: String = v["translatedText"].as_str().unwrap_or("").chars().filter(|c| !c.is_control() || *c == '\n').collect(); if t.trim().is_empty() { Err("The answer wasn’t a translation. Is this a LibreTranslate address?".into()) } else { Ok(clip(t.trim(), 1000)) } }
fn refusal(n: u16, b: &str) -> String { let e = serde_json::from_str::<Value>(b).ok().and_then(|v| v["error"].as_str().map(|e| clip(&e.replace(['\r', '\n'], " "), 120))).unwrap_or_default();
    match n { 403 | 401 => "The translator wants a key. Add yours below.".into(), 429 => "Too many translations at once. Wait a moment.".into(), 404 => "Nothing answers there. Is this a LibreTranslate address?".into(), _ if !e.is_empty() => format!("The translator said: {e}"), _ => format!("The translator answered with error {n}.") } }
/// Both languages when they fit, or only the translation.
fn join(a: &str, b: &str, both: bool) -> String { let (a, b) = (a.trim(), b.trim()); if both && !a.is_empty() && a != b && len(a) + 1 + len(b) <= LIMIT { format!("{a}\n{b}") } else { clip(b, LIMIT) } }
pub fn run(sh: Shared) {
    if cfg!(feature = "quest") { return; }
    let k = key_file().exists(); live(&sh, |s| s.tr_key = k);
    let (tx, rx) = channel(); let _ = BOARD.set(tx); let a = sh.clone(); std::thread::spawn(move || { imp::begin(); player(a, rx) });
    let (tx, rx) = channel(); let _ = EAR.set(tx); let a = sh.clone(); std::thread::spawn(move || ears(a, rx));
    imp::begin(); mouth(sh)
}
/// A short soft tone as a sound file in memory.
fn tone(hz: f32) -> Vec<u8> {
    let n = RATE / 11; let mut b = b"RIFF".to_vec(); b.extend((36 + n as u32 * 2).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes());
    for x in [1u16, 1] { b.extend(x.to_le_bytes()); } b.extend((RATE as u32).to_le_bytes()); b.extend((RATE as u32 * 2).to_le_bytes()); for x in [2u16, 16] { b.extend(x.to_le_bytes()); } b.extend(b"data"); b.extend((n as u32 * 2).to_le_bytes());
    for i in 0..n { let t = i as f32 / n as f32; let v = (i as f32 * hz * std::f32::consts::TAU / RATE as f32).sin() * (t * std::f32::consts::PI).sin() * 3500.0; b.extend((v as i16).to_le_bytes()); } b
}
#[cfg(windows)]
mod imp {
    use super::*;
    use windows::core::{Interface, GUID, HSTRING, PCWSTR, PWSTR};
    use windows::Devices::Enumeration::{DeviceClass, DeviceInformation};
    use windows::Foundation::TypedEventHandler;
    use windows::Media::{Core::MediaSource, Playback::*, SpeechSynthesis::*};
    use windows::Storage::StorageFile;
    use windows::Win32::Media::{Audio::*, Speech::*};
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Shell::{Common::COMDLG_FILTERSPEC, *};
    use std::sync::Arc;
    pub fn begin() { unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); } }
    /// One sound that Windows is playing. It stops when this is dropped.
    pub struct Player { p: MediaPlayer, end: Arc<AtomicBool>, bad: Arc<AtomicBool>, note: String }
    impl Player {
        fn new(out: &str, volume: u32) -> windows::core::Result<Player> {
            let p = MediaPlayer::new()?;
            // Otherwise Windows shows it with the music players, and it would end up in the chatbox as a song.
            if let Ok(m) = p.CommandManager() { let _ = m.SetIsEnabled(false); }
            let mut note = String::new();
            if !out.is_empty() && DeviceInformation::CreateFromIdAsync(&HSTRING::from(out)).and_then(|d| d.get()).and_then(|d| p.SetAudioDevice(&d)).is_err() { note = "The speaker you picked isn’t connected, so this plays on the usual one.".into(); }
            p.SetVolume(volume.min(100) as f64 / 100.0)?;
            let (end, bad) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
            let e = end.clone(); p.MediaEnded(&TypedEventHandler::new(move |_, _| { e.store(true, SeqCst); Ok(()) }))?;
            let (e, b) = (end.clone(), bad.clone()); p.MediaFailed(&TypedEventHandler::new(move |_, _| { b.store(true, SeqCst); e.store(true, SeqCst); Ok(()) }))?;
            Ok(Player { p, end, bad, note })
        }
        pub fn done(&self) -> bool { self.end.load(SeqCst) }
        pub fn failed(&self) -> bool { self.bad.load(SeqCst) }
        pub fn note(&self) -> String { self.note.clone() }
    }
    impl Drop for Player { fn drop(&mut self) { let _ = self.p.Pause(); let _ = self.p.Close(); } }
    pub fn speak(t: &str, c: &Cfg) -> Result<Player, String> {
        let go = || -> windows::core::Result<Player> {
            let s = SpeechSynthesizer::new()?; if !c.voice.is_empty() { let all = SpeechSynthesizer::AllVoices()?; if let Some(v) = (0..all.Size()?).filter_map(|i| all.GetAt(i).ok()).find(|v| v.Id().map(|i| i.to_string() == c.voice).unwrap_or(false)) { s.SetVoice(&v)?; } }
            let _ = s.Options().and_then(|o| o.SetSpeakingRate(c.rate)); let a = s.SynthesizeTextToStreamAsync(&HSTRING::from(t))?.get()?;
            let p = Player::new(&c.out, c.volume)?; p.p.SetSource(&MediaSource::CreateFromStream(&a, &a.ContentType()?)?)?; p.p.Play()?; Ok(p)
        };
        go().map_err(|e| format!("Windows could not read that aloud ({:08X}).", e.code().0))
    }
    pub fn play(f: &Path, out: &str, volume: u32) -> Result<Player, String> {
        if !f.is_file() { return Err("That sound’s file is gone. Remove it and add it again.".into()); }
        let go = || -> windows::core::Result<Player> { let s = StorageFile::GetFileFromPathAsync(&HSTRING::from(f.as_os_str()))?.get()?; let p = Player::new(out, volume)?; p.p.SetSource(&MediaSource::CreateFromStorageFile(&s)?)?; p.p.Play()?; Ok(p) };
        go().map_err(|e| format!("Windows could not play that sound ({:08X}).", e.code().0))
    }
    pub fn beep(up: bool) {
        // Windows reads from this memory while it plays, so it stays for good.
        static T: OnceLock<[Vec<u8>; 2]> = OnceLock::new(); let t = T.get_or_init(|| [tone(520.0), tone(780.0)]);
        unsafe { let _ = PlaySoundW(PCWSTR(t[up as usize].as_ptr() as _), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); }
    }
    pub fn down(vk: u32) -> bool { vk != 0 && unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(vk as i32) } < 0 }
    fn text(p: windows::core::Result<PWSTR>) -> String { unsafe { p.map(|p| { let t = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); t }).unwrap_or_default() } }
    fn mic_name(i: u32) -> Option<String> { let mut c = WAVEINCAPSW::default(); if unsafe { waveInGetDevCapsW(i as usize, &mut c, std::mem::size_of::<WAVEINCAPSW>() as u32) } != 0 { return None; } let n = c.szPname; Some(String::from_utf16_lossy(&n[..n.iter().position(|x| *x == 0).unwrap_or(n.len())])) }
    /// The recognizers that work without the internet, with their Windows names.
    unsafe fn tokens() -> windows::core::Result<Vec<(ISpObjectToken, Item)>> {
        let c: ISpObjectTokenCategory = CoCreateInstance(&SpObjectTokenCategory, None, CLSCTX_ALL)?; c.SetId(SPCAT_RECOGNIZERS, false)?;
        let l = c.EnumTokens(PCWSTR::null(), PCWSTR::null())?; let mut n = 0; l.GetCount(&mut n)?;
        Ok((0..n.min(20)).filter_map(|i| { let t = l.Item(i).ok()?; let id = text(t.GetId()); let name = text(t.GetStringValue(PCWSTR::null())); Some((t, Item { id, name, lang: String::new() })) }).collect())
    }
    pub fn lists() -> Lists {
        begin(); let mut l = Lists::default();
        if let Ok(v) = SpeechSynthesizer::AllVoices() { l.voices = (0..v.Size().unwrap_or(0).min(60)).filter_map(|i| v.GetAt(i).ok()).filter_map(|v| Some(Item { id: v.Id().ok()?.to_string(), name: clip(&v.DisplayName().ok()?.to_string(), 60), lang: v.Language().ok()?.to_string() })).collect(); l.voices.sort_by(|a, b| (&a.lang, &a.name).cmp(&(&b.lang, &b.name))); }
        if let Ok(v) = DeviceInformation::FindAllAsyncDeviceClass(DeviceClass::AudioRender).and_then(|o| o.get()) { l.outs = (0..v.Size().unwrap_or(0).min(30)).filter_map(|i| v.GetAt(i).ok()).filter_map(|d| Some(Item { id: d.Id().ok()?.to_string(), name: clip(&d.Name().ok()?.to_string(), 60), lang: String::new() })).collect(); }
        l.mics = (0..unsafe { waveInGetNumDevs() }.min(30)).filter_map(mic_name).map(|n| Item { id: n.clone(), name: n, lang: String::new() }).collect();
        match unsafe { tokens() } { Ok(t) => l.ears = t.into_iter().map(|t| t.1).collect(), Err(e) => crate::log::write(&format!("speech recognizers: {e}")) } l
    }
    const PART: usize = RATE / 20;
    /// The microphone, open for as long as this lives.
    pub struct Mic { h: HWAVEIN, parts: Vec<(Box<WAVEHDR>, Vec<i16>)>, at: usize }
    impl Mic {
        pub fn open(name: &str) -> Result<Mic, String> {
            unsafe {
                let n = if name.is_empty() { WAVE_MAPPER } else { (0..waveInGetNumDevs()).find(|i| mic_name(*i).as_deref() == Some(name)).ok_or("The microphone you picked isn’t connected.")? };
                let f = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 1, nSamplesPerSec: RATE as u32, nAvgBytesPerSec: RATE as u32 * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
                let mut h = HWAVEIN::default(); let r = waveInOpen(Some(&mut h), n, &f, None, None, CALLBACK_NULL);
                if r != 0 { return Err(match r { 2 | 6 => "Windows found no microphone.".into(), 4 => "Another app is holding the microphone.".to_string(), _ => format!("Windows did not open the microphone (error {r}). Check Settings, Privacy, Microphone.") }); }
                let mut m = Mic { h, parts: vec![], at: 0 };
                for _ in 0..12 { let mut b = vec![0i16; PART]; let mut p = Box::new(WAVEHDR { lpData: windows::core::PSTR(b.as_mut_ptr() as _), dwBufferLength: (PART * 2) as u32, ..Default::default() }); if waveInPrepareHeader(h, &mut *p, SIZE) != 0 { return Err("Windows did not start the microphone.".into()); } m.parts.push((p, b)); if waveInAddBuffer(h, &mut *m.parts.last_mut().unwrap().0, SIZE) != 0 { return Err("Windows did not start the microphone.".into()); } }
                if waveInStart(h) != 0 { return Err("Windows did not start the microphone.".into()); } Ok(m)
            }
        }
        /// Takes what is finished, oldest first, and hands the memory back.
        fn take(&mut self, to: &mut Vec<i16>, again: bool) {
            for _ in 0..self.parts.len() {
                let (p, b) = &mut self.parts[self.at]; let flags = unsafe { std::ptr::read_volatile(std::ptr::addr_of!(p.dwFlags)) }; if flags & WHDR_DONE == 0 { break; }
                let n = (p.dwBytesRecorded as usize / 2).min(PART); if to.len() < RATE * (TALK as usize + 2) { to.extend((0..n).map(|i| unsafe { std::ptr::read_volatile(b.as_ptr().add(i)) })); }
                p.dwBytesRecorded = 0; if again { unsafe { waveInAddBuffer(self.h, &mut **p, SIZE); } } else { p.dwFlags &= !WHDR_DONE; } self.at = (self.at + 1) % self.parts.len();
            }
        }
        pub fn read(&mut self, to: &mut Vec<i16>) { self.take(to, true); }
        /// Lets go of the microphone and hands over the last bit.
        pub fn close(mut self, to: &mut Vec<i16>) { unsafe { waveInReset(self.h); } self.take(to, false); }
    }
    const SIZE: u32 = std::mem::size_of::<WAVEHDR>() as u32;
    impl Drop for Mic { fn drop(&mut self) { unsafe { waveInReset(self.h); for p in &mut self.parts { waveInUnprepareHeader(self.h, &mut *p.0, SIZE); } waveInClose(self.h); } } }
    /// Turns speech into text with the recognizer that comes with Windows. Nothing leaves this PC.
    pub fn hear(pcm: &[i16], ear: &str) -> Result<String, String> {
        begin(); let all = unsafe { tokens() }.unwrap_or_default(); if all.is_empty() { return Err("Windows has no offline speech recognition for your language on this PC. You can add it in Windows Settings, Time and language, Speech.".into()); }
        unsafe { listen(pcm, all.into_iter().find(|t| !ear.is_empty() && t.1.id == ear).map(|t| t.0)) }.map_err(|e| format!("Windows speech recognition did not work ({:08X}).", e.code().0))
    }
    const WAVE: GUID = GUID::from_u128(0xc31adbae_527f_4ff5_a230_f62bb61ff70c);
    unsafe fn listen(pcm: &[i16], ear: Option<ISpObjectToken>) -> windows::core::Result<String> {
        let r: ISpRecognizer = CoCreateInstance(&SpInprocRecognizer, None, CLSCTX_ALL)?; if let Some(e) = ear { r.SetRecognizer(&e)?; }
        let mem = SHCreateMemStream(Some(std::slice::from_raw_parts(pcm.as_ptr() as *const u8, pcm.len() * 2))).ok_or_else(windows::core::Error::from_win32)?;
        let f = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 1, nSamplesPerSec: RATE as u32, nAvgBytesPerSec: RATE as u32 * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
        let s: ISpStream = CoCreateInstance(&SpStream, None, CLSCTX_ALL)?; s.SetBaseStream(&mem, &WAVE, &f)?; r.SetInput(&s, true)?;
        let c = r.CreateRecoContext()?; c.SetNotifyWin32Event()?; let want = (1u64 << 30) | (1 << 33) | (1 << SPEI_RECOGNITION.0) | (1 << SPEI_END_SR_STREAM.0); c.SetInterest(want, want)?;
        let g = c.CreateGrammar(1)?; g.LoadDictation(PCWSTR::null(), SPLO_STATIC)?; g.SetDictationState(SPRS_ACTIVE)?;
        let (mut t, end) = (String::new(), Instant::now() + Duration::from_secs(10 + 2 * (pcm.len() / RATE) as u64));
        'all: while Instant::now() < end {
            let _ = c.WaitForNotifyEvent(300);
            loop {
                let mut e = SPEVENT::default(); let mut n = 0; if c.GetEvents(1, &mut e, &mut n).is_err() || n == 0 { break; }
                let (id, kind) = (e._bitfield & 0xffff, (e._bitfield >> 16) & 0xffff);
                // The event owns what it points to, so taking it here also lets it go.
                let got = if kind == SPET_LPARAM_IS_OBJECT.0 && e.lParam.0 != 0 { Some(windows::core::IUnknown::from_raw(e.lParam.0 as _)) } else { None };
                if id == SPEI_RECOGNITION.0 { if let Some(p) = got.and_then(|g| g.cast::<ISpPhrase>().ok()) { let mut w = PWSTR::null(); if p.GetText(u32::MAX, u32::MAX, true, &mut w, None).is_ok() && !w.is_null() { let x = text(Ok(w)); if !t.is_empty() { t.push(' '); } t.push_str(x.trim()); } } }
                else if id == SPEI_END_SR_STREAM.0 { break 'all; }
            }
        }
        let _ = g.SetDictationState(SPRS_INACTIVE); Ok(t)
    }
    pub fn pick() -> Vec<PathBuf> {
        let go = || -> windows::core::Result<Vec<PathBuf>> { unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: windows::core::w!("Sounds"), pszSpec: windows::core::w!("*.mp3;*.wav;*.ogg;*.m4a") }])?; d.SetOptions(d.GetOptions()? | FOS_ALLOWMULTISELECT | FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST)?;
            d.Show(windows::Win32::UI::WindowsAndMessaging::FindWindowW(None, windows::core::w!("Phoenix VR")).ok())?; let r = d.GetResults()?;
            Ok((0..r.GetCount()?.min(SOUNDS as u32 + 1)).filter_map(|i| r.GetItemAt(i).ok()).map(|i| PathBuf::from(text(i.GetDisplayName(SIGDN_FILESYSPATH)))).collect())
        } }; go().unwrap_or_default()
    }
}
/// A pretend Windows for tests.
#[cfg(not(windows))]
mod imp {
    use super::*;
    use std::sync::Mutex;
    pub fn begin() {}
    pub struct Player { at: Instant, ms: u64 }
    impl Player { pub fn done(&self) -> bool { self.at.elapsed() > Duration::from_millis(self.ms) } pub fn failed(&self) -> bool { false } pub fn note(&self) -> String { String::new() } }
    pub fn speak(t: &str, _: &Cfg) -> Result<Player, String> { Ok(Player { at: Instant::now(), ms: 400 + 60 * t.len() as u64 }) }
    pub fn play(f: &Path, _: &str, _: u32) -> Result<Player, String> { if f.is_file() { Ok(Player { at: Instant::now(), ms: 2500 }) } else { Err("That sound’s file is gone. Remove it and add it again.".into()) } }
    pub fn beep(_: bool) {}
    static HELD: Mutex<Option<Instant>> = Mutex::new(None);
    pub fn down(_: u32) -> bool { HELD.lock().unwrap().map(|t| t.elapsed() < Duration::from_millis(1200)).unwrap_or(false) }
    pub fn lists() -> Lists { let i = |a: &str, b: &str, l: &str| Item { id: a.into(), name: b.into(), lang: l.into() }; Lists { voices: vec![i("v1", "Test voice one", "en-US"), i("v2", "Test voice two", "en-GB")], outs: vec![i("o1", "Test headphones", ""), i("o2", "Test cable", "")], mics: vec![i("Test microphone", "Test microphone", "")], ears: vec![i("e1", "Test recognizer (English)", "")] } }
    pub struct Mic { at: Instant, given: usize }
    impl Mic {
        pub fn open(_: &str) -> Result<Mic, String> { *HELD.lock().unwrap() = Some(Instant::now()); if std::env::var_os("PHOENIX_NO_MIC").is_some() { Err("Windows found no microphone.".into()) } else { Ok(Mic { at: Instant::now(), given: 0 }) } }
        pub fn read(&mut self, to: &mut Vec<i16>) { let n = (self.at.elapsed().as_secs_f64() * RATE as f64) as usize; for i in self.given..n { to.push(((i / 40 % 200) * 60) as i16); } self.given = n; }
        pub fn close(mut self, to: &mut Vec<i16>) { self.read(to); }
    }
    pub fn hear(_: &[i16], _: &str) -> Result<String, String> { std::thread::sleep(Duration::from_millis(500)); Ok("hello from the test".into()) }
    pub fn pick() -> Vec<PathBuf> { std::env::var("PHOENIX_PICK").unwrap_or_default().split(':').filter(|x| !x.is_empty()).map(PathBuf::from).collect() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn off_by_default() { let c = Cfg::default(); assert!(!c.on && !c.board && !c.talk && !c.talk_send && !c.tr_on && !c.caption); let mut f = c.clone(); f.fix(); assert!(f == c); assert!(hotkeys(&Settings::default()).is_empty()); }
    #[test] fn fixes() {
        let s = |id: &str, file: &str| Sound { id: id.into(), file: file.into(), volume: 900, ..Default::default() };
        let mut c = Cfg { rate: f64::NAN, volume: 500, talk_mode: "always".into(), tr_from: "../x".into(), tr_to: "auto".into(), caption_secs: 0, sounds: vec![s("a", "a.mp3"), s("a", "b.mp3"), s("b", "../../b.mp3"), s("c", "c.exe"), s("d", "C:\\x.wav"), s("", "e.wav"), s("e", "e.wav.exe")], ..Default::default() }; c.fix();
        assert_eq!((c.rate, c.volume, c.talk_mode.as_str(), c.tr_from.as_str(), c.tr_to.as_str(), c.caption_secs), (1.0, 100, "hold", "auto", "es", 2)); assert_eq!(c.sounds.len(), 1); assert_eq!((c.sounds[0].volume, c.sounds[0].name.as_str()), (100, "Sound"));
        c.sounds = (0..60).map(|i| s(&format!("a{i}"), "a.wav")).collect(); c.fix(); assert_eq!(c.sounds.len(), SOUNDS); c.rate = 1.13; c.fix(); assert_eq!(c.rate, 1.15);
    }
    #[test] fn says() {
        assert_eq!(spoken("♪ Night Drive ♥ 🎵"), "Night Drive"); assert_eq!(spoken("look https://x.y/z\nnow!"), "look a link now!"); assert_eq!(spoken("🌙･☆･🌙 ～"), ""); assert_eq!(spoken("こんにちは 你好"), "こんにちは 你好"); assert!(len(&spoken(&"word ".repeat(400))) <= 300);
        let mut q = VecDeque::new(); for i in 0..9 { queue(&mut q, i.to_string()); } queue(&mut q, "8".into()); assert_eq!(q, ["4", "5", "6", "7", "8"]);
    }
    #[test] fn kinds() {
        assert_eq!(kind(b"RIFF1234WAVEfmt "), Some("wav")); assert_eq!(kind(b"OggS12345678"), Some("ogg")); assert_eq!(kind(b"0000ftypM4A "), Some("m4a")); assert_eq!(kind(b"ID3000000000"), Some("mp3")); assert_eq!(kind(&[0xff, 0xfb, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]), Some("mp3"));
        assert_eq!(kind(b"MZ0000000000"), None); assert_eq!(kind(b"RIFF"), None); assert_eq!(kind(&[]), None); assert_eq!(kind(&tone(500.0)), Some("wav"));
        let d = std::env::temp_dir().join(format!("phx-voice-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); let (a, b) = (d.join("My clip.mp3"), d.join("bad.wav")); std::fs::write(&a, tone(500.0)).unwrap(); std::fs::write(&b, "hello there, not a sound").unwrap();
        let s = copy_in(&a, &d.join("to")).unwrap(); assert_eq!(s.name, "My clip"); assert!(s.file.ends_with(".wav") && file_ok(&s.file) && word(&s.id, 24)); assert!(copy_in(&b, &d.join("to")).is_err()); assert!(copy_in(&d, &d.join("to")).is_err()); assert!(copy_in(&d.join("none.mp3"), &d.join("to")).is_err());
        let f = std::fs::File::create(&b).unwrap(); f.set_len(BIG + 1).unwrap(); assert!(copy_in(&b, &d.join("to")).err().unwrap().contains("20 MB")); let _ = std::fs::remove_dir_all(d);
    }
    #[test] fn always_stops() {
        let s = Duration::from_secs; assert!(!over(Ear::Key, true, true, s(9), s(9))); assert!(over(Ear::Key, true, false, s(0), s(1))); assert!(!over(Ear::Page, true, false, s(1), s(9))); assert!(over(Ear::Page, true, true, s(4), s(9))); assert!(!over(Ear::Page, false, false, s(30), s(30)));
        for (e, h, d) in [(Ear::Key, true, true), (Ear::Page, true, true), (Ear::Key, false, true), (Ear::Page, false, false)] { assert!(over(e, h, d, s(0), s(TALK))); }
        assert!(judge(&vec![9000; 1000]).is_some()); assert!(judge(&vec![3; RATE]).unwrap().contains("silent")); assert!(judge(&vec![-9000; RATE]).is_none()); assert_eq!(peak(&[i16::MIN]), 1.0); assert_eq!(peak(&[]), 0.0);
    }
    #[test] fn addresses() {
        assert_eq!(address(" https://tr.example.org/translate/ ").unwrap(), "https://tr.example.org"); assert_eq!(address("http://localhost:5000/").unwrap(), "http://localhost:5000"); assert!(address("http://192.168.1.4:5000").is_ok() && address("http://[::1]:5000").is_ok());
        for u in ["", "tr.example.org", "http://tr.example.org", "file:///c:/x", "https://", "https://a b", "https://me:pw@x.org", "http://127.0.0.1.evil.com", "http://10.evil.com", "https://x.org/?a=1", "http://localhost@evil.com"] { assert!(address(u).is_err(), "{u}"); }
    }
    #[test] fn answers() {
        assert_eq!(answer(r#"{"translatedText":" hola "}"#).unwrap(), "hola"); for b in ["", "<html>", "[]", r#"{"translatedText":4}"#, r#"{"translatedText":""}"#] { assert!(answer(b).is_err()); }
        assert!(refusal(403, "").contains("key")); assert_eq!(refusal(400, r#"{"error":"xx is not supported"}"#), "The translator said: xx is not supported"); assert!(refusal(500, "x").contains("500"));
        assert_eq!(join("hi", "hola", true), "hi\nhola"); assert_eq!(join("hi", "hola", false), "hola"); assert_eq!(join("ok", "ok", true), "ok"); assert_eq!(join(&"a".repeat(100), &"b".repeat(60), true), "b".repeat(60)); assert_eq!(len(&join("", &"b".repeat(600), true)), LIMIT);
    }
    #[test] fn captions() { let c = Cfg::default(); assert_eq!(caption(&c, "Airhorn"), "Playing: Airhorn"); assert_eq!(caption(&Cfg { caption_text: " ".into(), ..c }, "Airhorn"), "Airhorn"); }
    #[test] fn keys() {
        let mut s = Settings::default(); s.x.voice.sounds.push(Sound { id: "a".into(), file: "a.mp3".into(), ..Default::default() }); assert!(put_key(&mut s, "sound:a", "Ctrl + F2") && put_key(&mut s, "voice:stop", "F9") && !put_key(&mut s, "say:a", "F1") && !put_key(&mut s, "afk", "F1"));
        s.x.voice.board = true; assert_eq!(hotkeys(&s), [("voice:stop".to_string(), "F9".to_string()), ("sound:a".into(), "Ctrl + F2".into())]); s.x.voice.talk = true; assert_eq!(hotkeys(&s)[0].1, "F8");
    }
}
