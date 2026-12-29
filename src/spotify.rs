//! The optional Spotify connection. It adds what Windows can't tell: liked songs, the queue, volume, the device
//! and songs playing on a phone. Each person uses the Client ID of an app they made on Spotify's developer page.
use crate::engine::Shared;
use crate::live::Media;
use crate::opts::Opts;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};
pub const RETURN: &str = "http://127.0.0.1:7391/callback";
const SCOPES: &str = "user-read-playback-state user-modify-playback-state user-library-read";
pub enum Ask { Connect(String), Disconnect, Do(String), Volume(u32) }
#[derive(Default, Clone)]
pub struct Info { pub state: &'static str, pub msg: String, pub title: String, pub liked: Option<bool>, pub explicit: bool, pub volume: Option<u32>, pub device: String, pub next: Vec<String> }
#[derive(Default)]
struct Key { id: String, refresh: String, access: String, until: Option<Instant> }
#[derive(Debug, PartialEq)]
enum Fail { Net(String), Status(u16), Slow(u64), Gone }
fn base(which: &str) -> String {
    // Lets the tests answer in Spotify's place. Never part of the public version.
    #[cfg(any(not(windows), feature = "spot-mock"))]
    if let Ok(b) = std::env::var("PHOENIX_SPOT") { return b; }
    if which == "api" { "https://api.spotify.com/v1".into() } else { "https://accounts.spotify.com".into() }
}
pub fn enc(t: &str) -> String { t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }
fn dec(t: &str) -> String {
    let b = t.as_bytes(); let (mut o, mut i) = (vec![], 0);
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() { if let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) { o.push(v); i += 3; continue; } }
        o.push(if b[i] == b'+' { b' ' } else { b[i] }); i += 1;
    }
    String::from_utf8_lossy(&o).into_owned()
}
fn agent() -> ureq::Agent { crate::web::builder().timeout(Duration::from_secs(10)).redirects(0).user_agent(concat!("PhoenixVR/", env!("CARGO_PKG_VERSION"))).build() }
fn answer(r: Result<ureq::Response, ureq::Error>) -> Result<Value, Fail> {
    match r {
        Ok(r) => Ok(r.into_string().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null)),
        Err(ureq::Error::Status(429, r)) => Err(Fail::Slow(r.header("Retry-After").and_then(|x| x.parse().ok()).unwrap_or(30).clamp(1, 86_400))),
        Err(ureq::Error::Status(c, _)) => Err(Fail::Status(c)),
        Err(e) => Err(Fail::Net(format!("{:?}", e.kind()))),
    }
}
impl Key {
    fn file() -> std::path::PathBuf { crate::log::dir().join("spotify.key") }
    fn load() -> Key {
        let v: Value = std::fs::read(Self::file()).ok().and_then(|b| crate::win::unlock(&b)).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        Key { id: s("id"), refresh: s("refresh"), ..Default::default() }
    }
    /// Locked with the Windows account, so the file is no use on another PC or to another person.
    fn save(&self) {
        let t = json!({"id": self.id, "refresh": self.refresh}).to_string();
        match crate::win::lock(t.as_bytes()) { Some(b) => { if std::fs::write(Self::file(), b).is_err() { crate::log::write("Spotify: could not save the sign-in"); } } None => crate::log::write("Spotify: could not lock the sign-in, so it was not saved") }
    }
    fn forget(&mut self) { let _ = std::fs::remove_file(Self::file()); *self = Key::default(); }
    fn token(&mut self, form: &[(&str, &str)]) -> Result<(), Fail> {
        let v = answer(agent().post(&format!("{}/api/token", base("accounts"))).send_form(form)).map_err(|e| if matches!(e, Fail::Status(400 | 401)) { Fail::Gone } else { e })?;
        self.access = v["access_token"].as_str().filter(|t| !t.is_empty()).ok_or(Fail::Gone)?.into();
        self.until = Some(Instant::now() + Duration::from_secs(v["expires_in"].as_u64().unwrap_or(3600).saturating_sub(60)));
        // The old one can stop working as soon as a new one arrives.
        if let Some(r) = v["refresh_token"].as_str() { if r != self.refresh { self.refresh = r.into(); self.save(); } }
        Ok(())
    }
    fn renew(&mut self) -> Result<(), Fail> {
        let (r, id) = (self.refresh.clone(), self.id.clone());
        self.token(&[("grant_type", "refresh_token"), ("refresh_token", &r), ("client_id", &id)])
    }
    fn call(&mut self, how: &str, path: &str) -> Result<Value, Fail> {
        if self.refresh.is_empty() { return Err(Fail::Gone); }
        for turn in 0..2 {
            if self.access.is_empty() || self.until.map(|t| Instant::now() >= t).unwrap_or(true) { self.renew()?; }
            let r = agent().request(how, &format!("{}{path}", base("api"))).set("Authorization", &format!("Bearer {}", self.access));
            match answer(if how == "GET" { r.call() } else { r.send_string("") }) { Err(Fail::Status(401)) if turn == 0 => self.access.clear(), x => return x }
        }
        Err(Fail::Gone)
    }
}
/// The song, its address at Spotify, and the extras, from Spotify's answer.
fn player(v: &Value) -> Option<(Media, String, bool, Option<u32>, String)> {
    let i = &v["item"];
    let title = i["name"].as_str().filter(|t| !t.is_empty())?;
    let who = i["artists"].as_array().map(|a| a.iter().filter_map(|x| x["name"].as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_else(|| i["show"]["name"].as_str().unwrap_or("").into());
    let m = Media { title: title.into(), artist: who, album: i["album"]["name"].as_str().unwrap_or("").into(), playing: v["is_playing"].as_bool().unwrap_or(false), pos: v["progress_ms"].as_f64().unwrap_or(0.0) / 1000.0, dur: i["duration_ms"].as_f64().unwrap_or(0.0) / 1000.0,
        shuffle: v["shuffle_state"].as_bool().unwrap_or(false), repeat: match v["repeat_state"].as_str() { Some("track") => 1, Some("context") => 2, _ => 0 }, at: Some(Instant::now()), from: "Spotify".into(), can: true, ..Default::default() };
    Some((m, i["uri"].as_str().unwrap_or("").into(), i["explicit"].as_bool().unwrap_or(false), v["device"]["volume_percent"].as_u64().map(|x| x.min(100) as u32), v["device"]["name"].as_str().unwrap_or("").into()))
}
fn say(sh: &Shared, state: &'static str, msg: &str) {
    let mut l = sh.live.lock().unwrap();
    if l.sp.state != state || l.sp.msg != msg { crate::log::write(&format!("Spotify: {}{}{msg}", match state { "on" => "connected", "opening" => "signing in", "error" => "problem", _ => "not connected" }, if msg.is_empty() { "" } else { ", " })); }
    if state != "on" { l.sp = Info::default(); l.spot_api = None; }
    l.sp.state = state; l.sp.msg = msg.into();
}
/// Opens Spotify's page in the browser and waits for the answer on this PC. The password never comes through here.
fn sign_in(sh: &Shared, rx: &Receiver<Ask>, id: &str) -> Result<Key, String> {
    if id.len() < 16 || !id.chars().all(|c| c.is_ascii_alphanumeric()) { return Err("That does not look like a Client ID. It is a long mix of letters and numbers.".into()); }
    let l = TcpListener::bind("127.0.0.1:7391").map_err(|_| "Another program is using the return address. Close it and try again.")?;
    l.set_nonblocking(true).map_err(|e| e.to_string())?;
    let secret = B64.encode(rand::random::<[u8; 48]>()); let state = B64.encode(rand::random::<[u8; 18]>());
    let proof = B64.encode(Sha256::digest(secret.as_bytes()));
    say(sh, "opening", "");
    crate::win::open(&format!("{}/authorize?client_id={id}&response_type=code&redirect_uri={}&scope={}&state={state}&code_challenge_method=S256&code_challenge={proof}", base("accounts"), enc(RETURN), enc(SCOPES)));
    let end = Instant::now() + Duration::from_secs(300);
    while Instant::now() < end {
        match rx.try_recv() { Ok(Ask::Connect(_) | Ask::Disconnect) => return Err(String::new()), Err(TryRecvError::Disconnected) => return Err(String::new()), _ => {} }
        let Ok((mut c, _)) = l.accept() else { std::thread::sleep(Duration::from_millis(100)); continue };
        let _ = c.set_nonblocking(false); let _ = c.set_read_timeout(Some(Duration::from_secs(2))); let _ = c.set_write_timeout(Some(Duration::from_secs(2)));
        let mut b = [0u8; 4096]; let mut n = 0;
        while n < b.len() { match c.read(&mut b[n..]) { Ok(0) | Err(_) => break, Ok(k) => { n += k; if b[..n].windows(4).any(|w| w == b"\r\n\r\n") { break; } } } }
        let line = String::from_utf8_lossy(&b[..n]).lines().next().unwrap_or("").to_string();
        let path = line.split(' ').nth(1).unwrap_or("");
        let (p, q) = path.split_once('?').unwrap_or((path, ""));
        let get = |k: &str| q.split('&').find_map(|x| x.split_once('=').filter(|x| x.0 == k).map(|x| dec(x.1))).unwrap_or_default();
        let mut reply = |code: &str, t: &str| { let h = format!("<!doctype html><meta charset=utf-8><title>Phoenix VR</title><body style=\"font:20px system-ui;background:#17181b;color:#ededf0;display:grid;place-items:center;height:90vh\"><p>{t}</p>"); let _ = write!(c, "HTTP/1.1 {code}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{h}", h.len()); let _ = c.flush(); };
        if p != "/callback" || get("state") != state { reply("404 Not Found", "Nothing here."); continue; }
        if !get("error").is_empty() { reply("200 OK", "Not connected. You can close this page."); return Err("You said no on Spotify's page.".into()); }
        let mut k = Key { id: id.into(), ..Default::default() };
        return match k.token(&[("grant_type", "authorization_code"), ("code", &get("code")), ("redirect_uri", RETURN), ("client_id", id), ("code_verifier", &secret)]) {
            Ok(()) if !k.refresh.is_empty() => { reply("200 OK", "Connected. You can close this page and go back to Phoenix VR."); Ok(k) }
            Ok(()) | Err(Fail::Gone) => { reply("200 OK", "That did not work. Go back to Phoenix VR and try again."); Err("Spotify did not accept the sign-in. Check the Client ID.".into()) }
            Err(e) => { reply("200 OK", "That did not work. Go back to Phoenix VR and try again."); Err(words(&e)) }
        };
    }
    Err("Nothing came back from Spotify in 5 minutes. Check that the return address is in your Spotify app.".into())
}
fn words(e: &Fail) -> String {
    match e {
        Fail::Net(_) => "No connection to Spotify right now.".into(), Fail::Gone => "Spotify signed you out. Connect again.".into(),
        Fail::Slow(s) => format!("Spotify asked for a break of {}.", if *s < 90 { format!("{s} seconds") } else { format!("{} minutes", s.div_ceil(60)) }),
        Fail::Status(403) => "Spotify said no. This needs Premium, and the account that made the Spotify app.".into(), Fail::Status(c) => format!("Spotify answered with error {c}."),
    }
}
struct Want { on: bool, auto: bool, busy: u64, idle: u64, liked: bool, queue: bool }
fn want(sh: &Shared) -> Want {
    let s = sh.settings.lock().unwrap(); let o = Opts(&s.opts);
    let f = s.features.iter().find(|f| f.id == "spotify"); let tpl = f.map(|f| f.tpl.clone()).unwrap_or_default() + if o.b("sp_party") { o.s("sp_pline") } else { "" };
    Want { on: f.map(|f| f.on).unwrap_or(false), auto: o.b("sp_auto"), busy: o.n("sp_ev").max(2.0) as u64, idle: o.n("sp_ei").max(5.0) as u64, liked: o.b("sp_like") || o.s("sp_ready") == "Artist - song, liked" || tpl.contains("{liked}"), queue: tpl.contains("{up next}") }
}
pub fn run(sh: Shared, rx: Receiver<Ask>) {
    let mut k = if want(&sh).auto { Key::load() } else { Key::default() };
    if !k.refresh.is_empty() { say(&sh, "on", ""); }
    let (mut next, mut uri, mut asked, mut checked, mut last) = (Instant::now(), String::new(), String::new(), None::<Instant>, Instant::now());
    loop {
        match rx.recv_timeout(Duration::from_millis(250)) {
            Ok(Ask::Connect(id)) => {
                let id = id.trim().to_string();
                // A sign-in from before still counts, unless it belongs to another Client ID.
                let old = Key::load();
                if k.refresh.is_empty() && !old.refresh.is_empty() && old.id == id { k = old; if k.renew().is_ok() { say(&sh, "on", ""); next = Instant::now(); continue; } }
                match sign_in(&sh, &rx, &id) { Ok(n) => { k = n; uri.clear(); say(&sh, "on", ""); } Err(e) => { k = Key::default(); say(&sh, if e.is_empty() { "" } else { "error" }, &e); } }
                next = Instant::now();
            }
            Ok(Ask::Disconnect) => { k.forget(); uri.clear(); say(&sh, "", ""); crate::song::spot(&sh); }
            Ok(Ask::Do(d)) => { let (on, mixed) = { let l = sh.live.lock().unwrap(); (l.spot.playing, l.spot.shuffle) }; let r = match d.as_str() { "next" => k.call("POST", "/me/player/next"), "prev" => k.call("POST", "/me/player/previous"), "shuffle" => k.call("PUT", &format!("/me/player/shuffle?state={}", !mixed)), _ => k.call("PUT", if on { "/me/player/pause" } else { "/me/player/play" }) }; if let Err(e) = r { crate::log::write(&format!("Spotify: button did not work, {}", words(&e))); } next = Instant::now() + Duration::from_millis(500); }
            Ok(Ask::Volume(v)) => { match k.call("PUT", &format!("/me/player/volume?volume_percent={}", v.min(100))) { Ok(_) => sh.live.lock().unwrap().sp.volume = Some(v.min(100)), Err(e) => crate::log::write(&format!("Spotify: volume did not change, {}", words(&e))) } next = Instant::now() + Duration::from_millis(700); }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
            _ => {}
        }
        if k.refresh.is_empty() { continue; }
        let w = want(&sh);
        if !w.on { let had = sh.live.lock().unwrap().spot_api.take().is_some(); if had { crate::song::spot(&sh); } next = Instant::now(); continue; }
        // Windows notices a new song first, so ask about it right away.
        let new = { let l = sh.live.lock().unwrap(); l.spot_win.as_ref().filter(|m| m.playing && m.title != l.sp.title && m.title != asked).map(|m| m.title.clone()) };
        if let Some(t) = new { if last.elapsed() > Duration::from_secs(2) { if next < Instant::now() + Duration::from_secs(w.idle + 1) { next = Instant::now(); } asked = t; } }
        if Instant::now() < next { continue; }
        last = Instant::now();
        let r = k.call("GET", "/me/player?additional_types=track,episode");
        let wait = match r {
            Ok(v) => {
                say(&sh, "on", "");
                match player(&v) {
                    Some((m, u, explicit, volume, device)) => {
                        let playing = m.playing;
                        { let mut l = sh.live.lock().unwrap(); if u != uri { l.sp.liked = None; l.sp.next.clear(); } l.sp.title = m.title.clone(); l.sp.explicit = explicit; l.sp.volume = volume; l.sp.device = device; l.spot_api = Some(m); }
                        crate::song::spot(&sh);
                        let (missing, stale) = { let l = sh.live.lock().unwrap(); ((w.liked && l.sp.liked.is_none()) || (w.queue && l.sp.next.is_empty()), checked.map(|t| t.elapsed() > Duration::from_secs(30)).unwrap_or(true)) };
                        if u != uri || stale || (missing && checked.map(|t| t.elapsed() > Duration::from_secs(10)).unwrap_or(true)) {
                            checked = Some(Instant::now());
                            if w.liked && u.starts_with("spotify:track:") { if let Ok(v) = k.call("GET", &format!("/me/library/contains?uris={}", enc(&u))) { sh.live.lock().unwrap().sp.liked = v[0].as_bool(); } }
                            if w.queue { if let Ok(v) = k.call("GET", "/me/player/queue") { sh.live.lock().unwrap().sp.next = v["queue"].as_array().map(|a| a.iter().filter_map(|x| x["name"].as_str().map(String::from)).take(2).collect()).unwrap_or_default(); } }
                        }
                        uri = u;
                        if playing { w.busy } else { w.idle }
                    }
                    None => { { let mut l = sh.live.lock().unwrap(); l.spot_api = None; l.sp.title.clear(); l.sp.device.clear(); l.sp.volume = None; } uri.clear(); crate::song::spot(&sh); w.idle }
                }
            }
            Err(Fail::Gone) => { k.forget(); uri.clear(); say(&sh, "error", &words(&Fail::Gone)); crate::song::spot(&sh); w.idle }
            Err(e) => {
                // A short hiccup doesn't take the song down.
                { let mut l = sh.live.lock().unwrap(); if matches!(e, Fail::Status(403)) || l.spot_api.as_ref().and_then(|m| m.at).map(|t| t.elapsed() > Duration::from_secs(30)).unwrap_or(true) { l.spot_api = None; l.sp.title.clear(); } }
                say(&sh, "on", &words(&e)); crate::song::spot(&sh); if let Fail::Slow(s) = e { s + 1 } else { w.idle } }
        };
        next = Instant::now() + Duration::from_secs(wait);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reads_player() {
        let (m, u, e, v, d) = player(&json!({"is_playing":true,"progress_ms":102000,"shuffle_state":true,"repeat_state":"context","device":{"name":"My PC","volume_percent":65},"item":{"name":"Night Drive","uri":"spotify:track:1","explicit":true,"duration_ms":198000,"album":{"name":"City Lights"},"artists":[{"name":"A"},{"name":"B"}]}})).unwrap();
        assert_eq!((m.title.as_str(), m.artist.as_str(), m.album.as_str(), m.pos, m.dur, m.shuffle, m.repeat, m.playing), ("Night Drive", "A, B", "City Lights", 102.0, 198.0, true, 2, true)); assert_eq!((u.as_str(), e, v, d.as_str()), ("spotify:track:1", true, Some(65), "My PC"));
        assert!(player(&Value::Null).is_none() && player(&json!({"item":null})).is_none()); assert_eq!(player(&json!({"item":{"name":"Ep","show":{"name":"Pod"}}})).unwrap().0.artist, "Pod");
        assert_eq!(enc("http://127.0.0.1:7391/callback a"), "http%3A%2F%2F127.0.0.1%3A7391%2Fcallback%20a"); assert_eq!(dec("a%2Fb+c%"), "a/b c%"); assert_eq!(dec("%4"), "%4"); assert_eq!(dec("x%41"), "xA");
        assert_eq!(B64.encode(Sha256::digest(b"dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk")), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }
}
