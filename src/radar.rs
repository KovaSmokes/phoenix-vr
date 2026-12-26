//! Follows the log file VRChat writes, to know the room and who comes and goes.
use crate::engine::Shared;
use std::collections::HashSet;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::{Duration, Instant};
#[derive(Default)]
pub struct Radar { pub world: String, pub kind: String, pub region: String, pub people: HashSet<String>, pub worlds: u32, pub met: HashSet<String>, pub event: Option<(char, String, Instant)>, pub entered: i64, me: String }
fn secs(line: &str) -> Option<i64> {
    let t = line.get(11..19)?;
    let mut p = t.split(':').map(|x| x.parse::<i64>().ok());
    Some(p.next()?? * 3600 + p.next()?? * 60 + p.next()??)
}
pub fn person(s: &str) -> String { let s = s.trim(); match s.rfind(" (usr_") { Some(i) => s[..i].trim().to_string(), None => s.to_string() } }
fn room(id: &str) -> (String, String) {
    let kind = if id.contains("~group(") { if id.contains("groupAccessType(public)") { "Group Public" } else if id.contains("groupAccessType(plus)") { "Group+" } else { "Group" } }
        else if id.contains("~private(") { if id.contains("~canRequestInvite") { "Invite+" } else { "Invite" } } else if id.contains("~hidden(") { "Friends+" } else if id.contains("~friends(") { "Friends" } else { "Public" };
    let r = id.split("~region(").nth(1).and_then(|x| x.split(')').next()).unwrap_or("us");
    (kind.into(), match r { "us" => "US West", "use" => "US East", "eu" => "Europe", "jp" => "Japan", x => x }.into())
}
impl Radar {
    /// The person's own name, once the log has said it.
    pub fn me(&self) -> &str { &self.me }
    pub fn line(&mut self, line: &str, live: bool) {
        let now = secs(line).unwrap_or(0);
        let after = |k: &str| line.find(k).map(|i| line[i + k.len()..].trim());
        if let Some(n) = after("[Behaviour] Entering Room: ") {
            self.world = n.into(); self.people.clear(); self.worlds += 1; self.entered = now; self.event = None;
        } else if let Some(id) = after("[Behaviour] Joining wrld_") {
            let (k, r) = room(id); self.kind = k; self.region = r;
        } else if line.contains("[Behaviour] OnLeftRoom") || line.contains("VRCApplication: HandleApplicationQuit") {
            self.world.clear(); self.people.clear(); self.event = None;
        } else if let Some(n) = after("User Authenticated: ") { self.me = person(n);
        } else if let Some(n) = after("[Behaviour] OnPlayerJoined ") {
            let p = person(n);
            if p.is_empty() { return; }
            let new = self.people.insert(p.clone());
            if p != self.me { self.met.insert(p.clone()); }
            // Everyone already in the room is announced on arrival; only later ones are news.
            if live && new && p != self.me && (now - self.entered).rem_euclid(86400) > 20 { self.event = Some(('j', format!("{p} joined"), Instant::now())); }
        } else if let Some(n) = after("[Behaviour] OnPlayerLeft ") {
            let p = person(n);
            if self.people.remove(&p) && live && p != self.me { self.event = Some(('l', format!("{p} left"), Instant::now())); }
        } else if line.contains("[VRC Camera] Took screenshot") && live { self.event = Some(('p', "Took a photo".into(), Instant::now())); }
    }
}
pub fn folder() -> Option<PathBuf> { std::env::var_os("PHOENIX_VRCLOG").map(PathBuf::from).or_else(|| std::env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join("AppData").join("LocalLow").join("VRChat").join("VRChat"))) }
fn newest() -> Option<PathBuf> {
    std::fs::read_dir(folder()?).ok()?.flatten().filter(|e| { let n = e.file_name().to_string_lossy().to_string(); n.starts_with("output_log") && n.ends_with(".txt") }).max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok()).map(|e| e.path())
}
pub fn run(sh: Shared) {
    let (mut file, mut at, mut rest, mut look) = (None::<PathBuf>, 0u64, Vec::<u8>::new(), 0u32);
    loop {
        if look % 5 == 0 { let n = newest(); if n != file { file = n; at = 0; rest.clear(); sh.live.lock().unwrap().radar = Radar::default(); } }
        look += 1;
        if let Some(mut f) = file.as_ref().and_then(|p| std::fs::File::open(p).ok()) {
            let first = at == 0;
            loop {
                let mut b = vec![0u8; 1 << 20];
                if f.seek(SeekFrom::Start(at)).is_err() { break; }
                let n = f.read(&mut b).unwrap_or(0);
                if n == 0 { break; }
                at += n as u64;
                rest.extend_from_slice(&b[..n]);
                let Some(end) = rest.iter().rposition(|c| *c == b'\n') else { continue };
                let text: Vec<u8> = rest.drain(..=end).collect();
                let mut l = sh.live.lock().unwrap();
                for x in String::from_utf8_lossy(&text).lines() { if x.contains("[Behaviour]") || x.contains("[VRC Camera]") || x.contains("User Authenticated") || x.contains("HandleApplicationQuit") { l.radar.line(x, !first); } }
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
}
