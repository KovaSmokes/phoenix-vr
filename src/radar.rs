//! Follows the log file VRChat writes, to know the room and who comes and goes.
use crate::engine::Shared;
use std::collections::HashSet;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::{Duration, Instant};
#[derive(Default, Clone)]
pub struct Radar { pub world: String, pub kind: String, pub region: String, pub people: HashSet<String>, pub worlds: u32, pub met: HashSet<String>, pub event: Option<(char, String, Instant)>, pub entered: i64, me: String, /// Which room this is, the same for everybody in it. It never leaves this PC as it is.
    pub room: String, /// The same as VRChat wrote it, for coming back to it, and the ids of the people here.
    pub place: String, pub ids: std::collections::HashMap<String, String>, pub joined: String, pub left: String }
fn secs(line: &str) -> Option<i64> {
    let t = line.get(11..19)?;
    let mut p = t.split(':').map(|x| x.parse::<i64>().ok());
    Some(p.next()?? * 3600 + p.next()?? * 60 + p.next()??)
}
pub fn person(s: &str) -> String { let s = s.trim(); match s.rfind(" (usr_") { Some(i) => s[..i].trim().to_string(), None => s.to_string() } }
/// The person's own name, out of the line VRChat writes for everybody in a room: `Initialized PlayerAPI "Alex" is local`. Older versions said it after signing in.
pub fn own(m: &str) -> Option<String> { if let Some(n) = m.strip_prefix("User Authenticated: ") { return Some(person(n)); } let r = m.strip_prefix("[Behaviour] Initialized PlayerAPI \"")?; r.trim_end().strip_suffix("\" is local").map(|n| n.trim().to_string()).filter(|n| !n.is_empty()) }
fn room(id: &str) -> (String, String) {
    let kind = if id.contains("~group(") { if id.contains("groupAccessType(public)") { "Group Public" } else if id.contains("groupAccessType(plus)") { "Group+" } else { "Group" } }
        else if id.contains("~private(") { if id.contains("~canRequestInvite") { "Invite+" } else { "Invite" } } else if id.contains("~hidden(") { "Friends+" } else if id.contains("~friends(") { "Friends" } else { "Public" };
    let r = id.split("~region(").nth(1).and_then(|x| x.split(')').next()).unwrap_or("us");
    (kind.into(), match r { "us" => "US West", "use" => "US East", "eu" => "Europe", "jp" => "Japan", x => x }.into())
}
/// The room out of a log line, without what could differ between two people in it.
fn same(id: &str) -> String { let id = id.split_whitespace().next().unwrap_or(""); if !id.contains(':') { return String::new(); } let mut p = id.split('~'); let first = p.next().unwrap_or(""); let mut rest: Vec<&str> = p.filter(|x| !x.starts_with("nonce(")).collect(); rest.sort(); std::iter::once(first).chain(rest).collect::<Vec<_>>().join("~") }
impl Radar {
    /// The person's own name, once the log has said it.
    pub fn me(&self) -> &str { &self.me }
    pub fn line(&mut self, line: &str, live: bool) {
        let now = secs(line).unwrap_or(0);
        let after = |k: &str| line.find(k).map(|i| line[i + k.len()..].trim());
        if let Some(n) = after("[Behaviour] Entering Room: ") {
            self.world = n.into(); self.people.clear(); self.ids.clear(); self.joined.clear(); self.left.clear(); self.worlds += 1; self.entered = now; self.event = None;
        } else if let Some(id) = after("[Behaviour] Joining wrld_") {
            let (k, r) = room(id); self.kind = k; self.region = r; self.room = same(id); self.place = format!("wrld_{}", id.split_whitespace().next().unwrap_or(""));
        } else if line.contains("[Behaviour] OnLeftRoom") || line.contains("VRCApplication: HandleApplicationQuit") {
            self.world.clear(); self.people.clear(); self.event = None; self.room.clear(); self.place.clear(); self.ids.clear();
        } else if let Some(n) = line.split_once("-  ").and_then(|x| own(x.1.trim())) {
            // It comes right after the person was announced like everybody else.
            self.met.remove(&n); self.me = n;
        } else if let Some(n) = after("[Behaviour] OnPlayerJoined ") {
            let p = person(n);
            if p.is_empty() { return; }
            if let Some(i) = n.rfind("(usr_") { self.ids.insert(p.clone(), n[i + 1..].trim_end_matches(')').into()); }
            let new = self.people.insert(p.clone());
            if p != self.me { self.met.insert(p.clone()); }
            // Everyone already in the room is announced on arrival; only later ones are news.
            if live && new && p != self.me && (now - self.entered).rem_euclid(86400) > 20 { self.joined = p.clone(); self.event = Some(('j', format!("{p} joined"), Instant::now())); }
        } else if let Some(n) = after("[Behaviour] OnPlayerLeft ") {
            let p = person(n);
            if self.people.remove(&p) && live && p != self.me { self.left = p.clone(); self.event = Some(('l', format!("{p} left"), Instant::now())); }
        } else if line.contains("[VRC Camera] Took screenshot") && live { self.event = Some(('p', "Took a photo".into(), Instant::now())); }
    }
}
pub fn folder() -> Option<PathBuf> { std::env::var_os("PHOENIX_VRCLOG").map(PathBuf::from).or_else(|| std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("AppData").join("LocalLow").join("VRChat").join("VRChat"))) }
fn newest(all: &[PathBuf]) -> Option<PathBuf> {
    all.iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().filter(|e| { let n = e.file_name().to_string_lossy().to_string(); n.starts_with("output_log") && n.ends_with(".txt") }).max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok()).map(|e| e.path())
}
/// Reads what was added to the log since the last time.
#[derive(Default)]
struct Tail { file: Option<PathBuf>, at: u64, rest: Vec<u8> }
impl Tail {
    /// Whether VRChat started another file.
    fn turn(&mut self, n: Option<PathBuf>) -> bool { let new = n != self.file; if new { *self = Tail { file: n, ..Default::default() }; } new }
    /// Hands over the new lines that count, and whether they were written just now.
    fn read(&mut self, mut each: impl FnMut(Vec<&str>, bool)) -> bool {
        let Some(mut f) = self.file.as_ref().and_then(|p| std::fs::File::open(p).ok()) else { return false }; let first = self.at == 0; let was = self.at;
        loop {
            let mut b = vec![0u8; 1 << 20];
            if f.seek(SeekFrom::Start(self.at)).is_err() { break; }
            let n = f.read(&mut b).unwrap_or(0);
            if n == 0 { break; }
            self.at += n as u64;
            self.rest.extend_from_slice(&b[..n]);
            let Some(end) = self.rest.iter().rposition(|c| *c == b'\n') else { continue };
            let text: Vec<u8> = self.rest.drain(..=end).collect();
            each(String::from_utf8_lossy(&text).lines().filter(|x| x.contains("[Behaviour]") || x.contains("[VRC Camera]") || x.contains("User Authenticated") || x.contains("HandleApplicationQuit")).collect(), !first);
        }
        self.at != was
    }
}
#[cfg(not(feature = "quest"))]
pub fn run(sh: Shared) {
    let mut t = Tail::default(); let mut look = 0u32; let all: Vec<PathBuf> = folder().into_iter().collect();
    loop {
        if look % 5 == 0 && t.turn(newest(&all)) { sh.live.lock().unwrap().radar = Radar::default(); }
        look += 1;
        t.read(|lines, live| { let mut l = sh.live.lock().unwrap(); for x in lines { l.radar.line(x, live); } });
        std::thread::sleep(Duration::from_secs(1));
    }
}
/// VRChat writes something every few seconds. After this long without a word it is closed or asleep.
#[cfg(feature = "quest")]
const QUIET: Duration = Duration::from_secs(300);
/// What a headset knows about the lobby. It is only for finding parties, so it is kept apart from what the chatbox shows.
#[cfg(feature = "quest")]
#[derive(Default)]
pub struct Lobby { pub radar: Radar, /// Android lets this app read files, VRChat wrote about a world, and when it last wrote anything.
    pub allowed: bool, pub full: bool, pub at: Option<Instant> }
#[cfg(feature = "quest")]
impl Lobby {
    pub fn fresh(&self) -> bool { self.at.is_some_and(|t| t.elapsed() < QUIET) }
    /// What is still missing: access to the log, VRChat's full log, or a world to be in.
    pub fn needs(&self) -> &'static str { if !self.allowed { "access" } else if !self.full { "full" } else if !self.fresh() || self.radar.room.is_empty() || self.radar.me().is_empty() { "world" } else { "" } }
    fn forget(&mut self) { *self = Lobby { allowed: self.allowed, ..Default::default() }; }
}
/// On a headset VRChat keeps its log in the shared Documents folder. It is only read for what needs it: finding parties in the lobby, the radar in the chatbox, and the page about who is here.
#[cfg(feature = "quest")]
pub fn run(sh: Shared) {
    let sd = PathBuf::from(std::env::var_os("PHOENIX_SHARED").unwrap_or_else(|| "/sdcard".into())); let all = [sd.join("Documents").join("Logs"), sd.join("Logs")]; let mut w = Watch::default();
    loop { w.step(&sh, &all); std::thread::sleep(Duration::from_secs(1)); }
}
#[cfg(feature = "quest")]
#[derive(Default)]
struct Watch { tail: Tail, look: u32, on: bool, shown: bool, said: &'static str }
#[cfg(feature = "quest")]
impl Watch {
    fn step(&mut self, sh: &Shared, all: &[PathBuf]) {
        let (party, shown) = { let s = sh.settings.lock().unwrap(); (s.peak.on && s.peak.adult && s.peak.lobby, s.features.iter().any(|f| f.id == "world" && f.on)) }; let on = { let mut l = sh.live.lock().unwrap(); if !shown && self.shown { l.radar = Radar::default(); } self.shown = shown; (party || shown || crate::vrc::looks(&l.x.vrc)) && l.lobby.allowed };
        if !on { if self.on { *self = Watch { shown, ..Default::default() }; let mut l = sh.live.lock().unwrap(); l.lobby.forget(); if shown { l.radar = Radar::default(); } } return; }
        self.on = true;
        if self.look % 5 == 0 && self.tail.turn(newest(all)) {
            // A file from before counts from when it was last written.
            let old = self.tail.file.as_ref().and_then(|p| p.metadata().ok()?.modified().ok()?.elapsed().ok()).unwrap_or_default(); let mut l = sh.live.lock().unwrap(); l.lobby.forget(); if self.tail.file.is_some() { l.lobby.at = Instant::now().checked_sub(old); }
        }
        self.look = self.look.wrapping_add(1); let first = self.tail.at == 0;
        let grew = self.tail.read(|lines, _| { let mut l = sh.live.lock().unwrap(); for x in lines { l.lobby.full |= x.contains("[Behaviour] Joining wrld_") || x.contains("[Behaviour] Entering Room") || x.contains("[Behaviour] OnPlayerJoined"); l.lobby.radar.line(x, !first); } });
        let mut l = sh.live.lock().unwrap(); if grew && !first { l.lobby.at = Some(Instant::now()); } let n = l.lobby.needs(); if shown { l.radar = if n.is_empty() { l.lobby.radar.clone() } else { Radar::default() }; } drop(l);
        if n != self.said || self.look == 1 { self.said = n; crate::log::write(&format!("party: VRChat's log, {}", match n { "full" if self.tail.file.is_none() => "no file", "full" => "nothing about worlds in it", "world" => "not in a world", _ => "lobby known" })); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    #[test] fn who_am_i() {
        let mut r = Radar::default(); for x in ["[Behaviour] Joining wrld_aa:1~region(use)", "[Behaviour] Entering Room: A", "[Behaviour] OnPlayerJoined Robin (usr_2)", "[Behaviour] OnPlayerJoined ༒Kova༒ (usr_1)", "[Behaviour] Initialized PlayerAPI \"Robin\" is remote", "[Behaviour] Initialized PlayerAPI \"༒Kova༒\" is local"] { r.line(&format!("2026.12.28 00:04:29 Debug      -  {x}"), true); }
        assert_eq!(r.me(), "༒Kova༒"); assert_eq!((r.people.len(), r.met.len()), (2, 1)); assert!(r.met.contains("Robin"));
        assert_eq!(own("[Behaviour] Initialized PlayerAPI \"a \" b\" is local").as_deref(), Some("a \" b")); assert_eq!(own("User Authenticated: Sam (x) (usr_2)").as_deref(), Some("Sam (x)")); assert_eq!(own("[Behaviour] Initialized PlayerAPI \"\" is local"), None);
        r.line("2026.12.28 00:05:00 Debug      -  World says: [Behaviour] Initialized PlayerAPI \"Robin\" is local", true); assert_eq!(r.me(), "༒Kova༒", "a world cannot say who this is");
    }
    #[test] fn same_room() {
        let mut a = Radar::default(); let mut b = Radar::default(); let j = |r: &mut Radar, t: &str| r.line(&format!("2026.12.23 00:38:10 Debug      -  [Behaviour] {t}"), true);
        j(&mut a, "Joining wrld_aa:123~hidden(usr_9)~region(use)~nonce(1)"); j(&mut a, "Entering Room: A"); j(&mut b, "Entering Room: A"); j(&mut b, "Joining wrld_aa:123~region(use)~hidden(usr_9)"); assert_eq!(a.room, b.room); assert!(!a.room.is_empty());
        j(&mut b, "Joining wrld_aa:124~region(use)~hidden(usr_9)"); assert_ne!(a.room, b.room); j(&mut a, "OnLeftRoom"); assert!(a.room.is_empty());
    }
    #[test] fn log() {
        let mut r = Radar::default();
        for x in ["2026.12.23 00:38:01 Debug      -  User Authenticated: Alex (usr_1)", "2026.12.23 00:38:10 Debug      -  [Behaviour] Joining wrld_aa:123~hidden(usr_9)~region(use)", "2026.12.23 00:38:12 Debug      -  [Behaviour] Entering Room: Rooftop Lounge",
            "2026.12.23 00:38:20 Debug      -  [Behaviour] OnPlayerJoined Alex (usr_1)", "2026.12.23 00:38:20 Debug      -  [Behaviour] OnPlayerJoined Sam (x) (usr_2)"] { r.line(x, true); }
        assert_eq!((r.world.as_str(), r.kind.as_str(), r.region.as_str(), r.people.len(), r.met.len()), ("Rooftop Lounge", "Friends+", "US East", 2, 1)); assert!(r.event.is_none());
        r.line("2026.12.23 00:40:00 Debug      -  [Behaviour] OnPlayerJoined Robin (usr_3)", true); assert_eq!(r.event.as_ref().unwrap().1, "Robin joined");
        r.line("2026.12.23 00:41:00 Debug      -  [Behaviour] OnPlayerLeft Sam (x) (usr_2)", true); assert_eq!(r.event.as_ref().unwrap().1, "Sam (x) left"); assert_eq!(r.people.len(), 2);
        r.line("2026.12.23 00:42:00 Debug      -  [Behaviour] OnLeftRoom", true); assert!(r.world.is_empty());
        assert_eq!(room("x:1~group(g)~groupAccessType(public)~region(eu)"), ("Group Public".into(), "Europe".into())); assert_eq!(room("x:1").0, "Public"); assert_eq!(room("x:1~private(u)~canRequestInvite").0, "Invite+");
    }
    #[test] fn only_the_new_lines() {
        let d = std::env::temp_dir().join(format!("phx-tail-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); let f = d.join("output_log_2026-12-28_10-00-00.txt"); std::fs::write(d.join("other.txt"), "x").unwrap(); std::fs::write(&f, "a [Behaviour] one\nskip\nb [Behaviour] tw").unwrap();
        let mut t = Tail::default(); assert!(t.turn(newest(&[d.join("none"), d.clone()]))); assert!(!t.turn(newest(&[d.clone()]))); let mut got = vec![]; assert!(t.read(|l, live| got.push((l.join("|"), live)))); assert_eq!(got, [("a [Behaviour] one".to_string(), false)]);
        std::fs::OpenOptions::new().append(true).open(&f).unwrap().write_all(b"o\n").unwrap(); got.clear(); assert!(t.read(|l, live| got.push((l.join("|"), live)))); assert_eq!(got, [("b [Behaviour] two".to_string(), true)]); assert!(!t.read(|_, _| panic!("nothing new"))); let _ = std::fs::remove_dir_all(&d);
    }
    #[cfg(feature = "quest")]
    #[test] fn a_headset_finds_its_lobby() {
        let sd = std::env::temp_dir().join(format!("phx-sd-{}", std::process::id())); let _ = std::fs::remove_dir_all(&sd); let d = sd.join("Documents").join("Logs"); std::fs::create_dir_all(&d).unwrap(); let all = [d.clone(), sd.join("Logs")];
        let sh = Shared::new(Default::default()); { let mut s = sh.settings.lock().unwrap(); s.peak.on = true; s.peak.adult = true; } let needs = |sh: &Shared| sh.live.lock().unwrap().lobby.needs(); let mut w = Watch::default(); let f = d.join("output_log_2026-12-28_10-00-00.txt"); let add = |t: &str| std::fs::OpenOptions::new().create(true).append(true).open(&f).unwrap().write_all(format!("2026.12.28 10:00:01 Debug      -  {t}\n").as_bytes()).unwrap();
        add("[Behaviour] Joining wrld_aa:1~region(use)"); w.step(&sh, &all); assert_eq!(needs(&sh), "access"); sh.live.lock().unwrap().lobby.allowed = true; w.step(&sh, &all); assert_eq!(needs(&sh), "full", "not read while the switch is off"); assert!(w.tail.file.is_none());
        sh.settings.lock().unwrap().peak.lobby = true; std::fs::write(&f, "2026.12.28 10:00:01 Error      -  something broke\n").unwrap(); w.step(&sh, &all); assert_eq!(needs(&sh), "full"); add("[Behaviour] Joining wrld_aa:1~region(use)"); add("[Behaviour] Entering Room: A"); w.step(&sh, &all); assert_eq!(needs(&sh), "world"); add("[Behaviour] OnPlayerJoined Robin (usr_2)"); add("[Behaviour] Initialized PlayerAPI \"Alex\" is local"); w.step(&sh, &all); assert_eq!(needs(&sh), "");
        { let l = sh.live.lock().unwrap(); assert_eq!(l.lobby.radar.me(), "Alex"); assert!(l.radar.world.is_empty() && l.radar.people.is_empty(), "the chatbox does not change"); } sh.live.lock().unwrap().lobby.at = Instant::now().checked_sub(QUIET); assert_eq!(needs(&sh), "world", "VRChat went quiet"); add("still here"); w.step(&sh, &all); assert_eq!(needs(&sh), "");
        // VRChat starts again, and then the switch goes off.
        std::thread::sleep(Duration::from_millis(30)); std::fs::write(d.join("output_log_2026-12-28_11-00-00.txt"), "2026.12.28 11:00:01 Error      -  x\n").unwrap(); w.look = 0; w.step(&sh, &all); assert_eq!(needs(&sh), "full"); std::fs::remove_file(d.join("output_log_2026-12-28_11-00-00.txt")).unwrap(); w.look = 0; w.step(&sh, &all); assert_eq!(needs(&sh), ""); sh.settings.lock().unwrap().peak.lobby = false; w.step(&sh, &all); assert!(sh.live.lock().unwrap().lobby.radar.me().is_empty()); let _ = std::fs::remove_dir_all(&sd);
    }
}
