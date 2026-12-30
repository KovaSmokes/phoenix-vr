//! Puffco parties: several people heating up at the same time. A small server (the party folder) passes messages
//! between them. It can only say "everybody is in, start in five seconds"; whether this Peak heats is decided here,
//! and only when the person pressed "I'm in" for this round, the Peak is connected, and nobody called it off.
use crate::engine::Shared;
use crate::opts::Opts;
use crate::peak::Do;
use serde_json::{json, Value};
#[cfg(not(feature = "quest"))] use std::net::ToSocketAddrs;
use std::net::TcpStream;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Error, Message, WebSocket};
/// Where parties meet. Empty means they are not switched on in this build.
const HOME: &str = "https://phoenix-party.kryptex-rigs.workers.dev";
/// The page that party links open. It hands the code to Phoenix VR and never sees who is in.
const PAGE: &str = "https://kovasmokes.github.io/phoenix-vr/party/#";
pub enum Ask { New, Join(String), /// A party from the list of open ones.
    Near(String), /// The answer to somebody at the door.
    Let(String, bool),
    Leave, Ready(bool), Preset(usize), Set(Value), NoLink }
fn hash(t: &str) -> String { use sha2::Digest; sha2::Sha256::digest(t.as_bytes())[..16].iter().map(|b| format!("{b:02x}")).collect() }
fn hex32(t: &str) -> bool { t.len() == 32 && t.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) }
/// An open party somebody can join from the list.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Near { pub id: String, pub name: String, pub count: u64, pub full: bool, pub path: String }
#[derive(Default)]
pub struct Party { /// off, joining, in or error.
    pub state: String, pub msg: String, pub code: String, pub room: Value, pub ready: bool, pub preset: Option<usize>, /// When this Peak starts, and when the countdown ends for everybody.
    pub start: Option<Instant>, pub zero: Option<Instant>, light: Option<Value>, ready_at: Option<Instant>, /// A code from a link that was clicked, waiting for a yes.
    pub asked: String, warm_from: Option<Instant>, /// Just started: still counts as in until the Peak says it is heating.
    fired: Option<Instant>, /// The dab count when this party began.
    base: u32, /// Open parties around, and when the Party tab was last on screen.
    pub near: Vec<Near>, pub look: Option<Instant>, again: bool, /// The VRChat name of whoever plays here, once VRChat said it.
    pub called: String }
fn home() -> String { std::env::var("PHOENIX_PARTY").ok().filter(|_| cfg!(any(debug_assertions, feature = "party-mock"))).unwrap_or(HOME.into()) }
/// A party code out of a link or something typed.
pub fn code(t: &str) -> Option<String> {
    let t = t.trim().trim_end_matches('/'); let c: String = t.rsplit(['/', '#']).next()?.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_uppercase();
    (c.len() == 6 && c.bytes().all(|b| b"ABCDEFGHJKMNPQRSTUVWXYZ23456789".contains(&b))).then_some(c)
}
fn file() -> std::path::PathBuf { crate::log::dir().join("join.txt") }
/// Windows starts another copy when a party link is clicked. That copy leaves the code here for the one that is open.
pub fn leave_link(args: impl Iterator<Item = String>) { for a in args { if let Some(c) = a.strip_prefix("phoenixvr://join/").and_then(code) { let _ = std::fs::write(file(), c); } } }
impl Party {
    fn people(&self) -> &[Value] { self.room["people"].as_array().map(|a| a.as_slice()).unwrap_or(&[]) }
    fn count(&self, what: impl Fn(&Value) -> bool) -> usize { self.people().iter().filter(|p| what(p)).count() }
    /// Who asks to be let in: what to answer with, the name they typed, and the name they have in this lobby.
    pub fn at_door(&self) -> impl Iterator<Item = (String, String, Option<String>)> + '_ { self.room["door"].as_array().into_iter().flatten().map(|d| (d["id"].as_str().unwrap_or("").into(), d["name"].as_str().unwrap_or("Someone").into(), d["seen"].as_str().map(String::from))) }
    /// How many are smoking this round and how many of them are hot, while there is more than one.
    pub fn size(&self) -> Option<(usize, usize)> { let n = self.count(|p| p["ready"] == true || matches!(p["state"].as_str(), Some("heat" | "ready" | "cool"))); (self.state == "in" && n > 1).then(|| (n, self.count(|p| p["state"] == "ready" || p["state"] == "cool"))) }
    /// Everybody's dabs together, once the server passes them along.
    pub fn dabs(&self) -> Option<u64> { if self.state != "in" { return None; } let v: Vec<u64> = self.people().iter().filter_map(|p| p["dabs"].as_u64()).collect(); (!v.is_empty()).then(|| v.iter().sum()) }
    /// What the chatbox says between "I'm in" and the start.
    pub fn lines(&self, o: &Opts, now: Instant, bars: &crate::settings::Bars, sides: f64) -> Option<Vec<String>> {
        if self.state != "in" || !self.ready { return None; } let n = self.people().len();
        if let Some(z) = self.zero { let left = z.saturating_duration_since(now).as_secs_f64().ceil() as u64; return Some(vec![format!("🔥 Puffco party of {n}"), if left > 0 { format!("starting in {left}") } else { "here we go".into() }]); }
        let late: Vec<&str> = self.people().iter().filter(|p| p["ready"] != true).filter_map(|p| p["name"].as_str()).collect();
        let mut v = vec![format!("🔥 Puffco party {}/{n} {}", n - late.len(), o.l("ready"))]; let b = crate::peak::draw(&bars.party, "none", (n - late.len()) as f64 / n.max(1) as f64, sides); if !b.is_empty() { v.push(b); }
        v.push(if n < 2 { "waiting for friends".into() } else if late.len() == 1 { format!("waiting for {}", crate::compose::clip(late[0], 24)) } else { format!("waiting for {}", late.len()) }); Some(v)
    }
    pub fn json(&self, now: Instant) -> Value {
        let h = home(); json!({ "setup": !h.is_empty(), "state": if self.state.is_empty() { "off" } else { &self.state }, "msg": self.msg, "code": self.code, "link": if self.code.is_empty() { String::new() } else { format!("{PAGE}{}", self.code) }, "room": self.room, "ready": self.ready, "preset": self.preset, "asked": self.asked, "vrc": self.called, "door": self.at_door().map(|(id, name, seen)| json!({"id": id, "name": name, "seen": seen})).collect::<Vec<_>>(),
            "near": self.near.iter().map(|n| json!({"id": n.id, "name": n.name, "count": n.count, "full": n.full})).collect::<Vec<_>>(),
            "zero": self.zero.map(|z| z.saturating_duration_since(now).as_secs_f64().ceil()), "start": self.start.map(|z| z.saturating_duration_since(now).as_secs_f64().ceil()) })
    }
}
fn with<T>(sh: &Shared, f: impl FnOnce(&mut Party) -> T) -> T { f(&mut sh.live.lock().unwrap().party) }
/// What the log says about it. While joining, the words can have somebody's name in them, and people send their log around.
fn said(s: &str, m: &str) -> String { if s == "joining" { format!("party: {s}") } else { format!("party: {s} {m}") } }
fn set(sh: &Shared, s: &str, m: &str) { crate::log::write(&said(s, m)); with(sh, |p| { p.state = s.into(); p.msg = m.into(); if s != "in" { p.ready = false; p.start = None; p.zero = None; p.room = Value::Null; } p.near.clear(); p.again = true; if s == "off" || s == "error" { p.code.clear(); } }); }
/// What this Peak is up to, in the words the others get.
fn mine(sh: &Shared) -> (&'static str, Option<f64>) { let l = sh.live.lock().unwrap(); match (&l.peak.now, l.peak.state.as_str()) { // While everything is being read again a heat would have to wait its turn, so it does not count as here.
        (Some(n), "on" | "reading") if l.peak.state == "on" || (7..=9).contains(&n.state) => (match n.state { 7 => "heat", 8 => "ready", 9 => "cool", _ => "idle" }, n.temp.map(|t| (t * 1.8 + 32.0).round())), _ => ("away", None) } }
/// Learns how long this Peak takes to heat up, so slower ones can get a head start.
fn learn(sh: &Shared, state: &str) {
    let took = with(sh, |p| match state { "heat" => { p.warm_from.get_or_insert_with(Instant::now); None } "ready" => p.warm_from.take().map(|t| t.elapsed().as_secs_f64()), _ => { p.warm_from = None; None } });
    if let Some(t) = took.filter(|t| (3.0..90.0).contains(t)) { crate::log::write(&format!("party: this Peak took {t:.0} seconds to heat up")); sh.settings.lock().unwrap().peak.warm = Some(t); sh.save_soon(); }
}
fn link(sh: &Shared) {
    // Nothing leaves a code there on a headset, where people type it.
    if cfg!(feature = "quest") { return; }
    let Ok(t) = std::fs::read_to_string(file()) else { return }; let _ = std::fs::remove_file(file());
    if let Some(c) = code(&t) { crate::log::write("party: opened from a link"); if !sh.settings.lock().unwrap().peak.on { crate::log::write("party: My Puffco is off, so the link was ignored"); return; } with(sh, |p| if p.code != c { p.asked = c; }); }
}
type Socket = WebSocket<MaybeTlsStream<TcpStream>>;
fn dial(path: &str) -> Result<Socket, String> {
    let h = home(); let (tls, host) = match h.strip_prefix("https://") { Some(x) => (true, x), None => (false, h.trim_start_matches("http://")) }; let at = if host.contains(':') { host.to_string() } else { format!("{host}:{}", if tls { 443 } else { 80 }) };
    #[cfg(not(feature = "quest"))] let all = at.to_socket_addrs().map_err(|e| e.to_string())?; #[cfg(feature = "quest")] let all = crate::quest::find(&at).map_err(|e| e.to_string())?.into_iter();
    let s = { all }.find_map(|a| TcpStream::connect_timeout(&a, Duration::from_secs(6)).ok()).ok_or("no answer")?;
    let _ = s.set_nodelay(true); let _ = s.set_write_timeout(Some(Duration::from_secs(5))); let _ = s.set_read_timeout(Some(Duration::from_secs(8)));
    let (ws, _) = tungstenite::client_tls(format!("{}://{host}/{path}", if tls { "wss" } else { "ws" }), s).map_err(|e| e.to_string())?;
    let t = match ws.get_ref() { MaybeTlsStream::Plain(s) => Some(s), MaybeTlsStream::Rustls(s) => Some(s.get_ref()), _ => None }; if let Some(s) = t { let _ = s.set_read_timeout(Some(Duration::from_millis(120))); }
    Ok(ws)
}
fn make() -> Result<String, String> { let v: Value = crate::web::builder().build().post(&format!("{}/new", home())).timeout(Duration::from_secs(10)).call().map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())?; v["code"].as_str().and_then(code).ok_or("no code".into()) }
/// The name the others see: the one in VRChat, or the typed one where VRChat does not say it, like on a headset.
/// What VRChat's log said about the room. A headset keeps it only for this.
fn vrc(l: &crate::live::Live) -> &crate::radar::Radar { #[cfg(feature = "quest")] { &l.lobby.radar } #[cfg(not(feature = "quest"))] { &l.radar } }
/// Whether the lobby is known right now.
pub fn here(l: &crate::live::Live) -> bool { #[cfg(feature = "quest")] if !l.lobby.fresh() { return false; } let r = vrc(l); l.vrchat && !r.room.is_empty() && !r.me().is_empty() }
fn name(sh: &Shared) -> String { let (typed, lob) = { let s = sh.settings.lock().unwrap(); (s.peak.nick.trim().to_string(), s.peak.lobby) }; let mut l = sh.live.lock().unwrap(); let me = if cfg!(feature = "quest") && !lob { String::new() } else { crate::compose::clip(vrc(&l).me(), 24) }; if !me.is_empty() && l.party.called != me { l.party.called = me; } if l.party.called.is_empty() { typed } else { l.party.called.clone() } }
/// This lobby as the server knows it, and this person's own name in it. Both are scrambled, and empty while there is nothing to say.
fn lobby(sh: &Shared) -> Option<(String, String)> { if !sh.settings.lock().unwrap().peak.lobby { return None; } let l = sh.live.lock().unwrap(); if !here(&l) { return None; } let r = vrc(&l); let room = hash(&format!("phoenix lobby {}", r.room)); let me = hash(&format!("{room} {}", r.me())); Some((room, me)) }
/// Whose scrambled name that is, if they really are in this lobby.
fn seen(sh: &Shared, room: &str, who: &str) -> Option<String> { let l = sh.live.lock().unwrap(); vrc(&l).people.iter().find(|n| n.as_str() != vrc(&l).me() && hash(&format!("{room} {n}")) == who).cloned() }
/// Asks which parties are open in this lobby. None when the server does not know that question yet.
fn around(sh: &Shared, room: &str) -> Result<Option<Vec<Near>>, String> {
    let v: Value = match crate::web::builder().build().post(&format!("{}/near", home())).timeout(Duration::from_secs(10)).send_json(json!({"lobby": room})) { Ok(r) => r.into_json().map_err(|e| e.to_string())?, Err(ureq::Error::Status(404 | 405, _)) => return Ok(None), Err(e) => return Err(e.to_string()) };
    let base = |x: &Value| Near { count: x["count"].as_u64().unwrap_or(1), full: x["full"] == true, ..Default::default() }; let mut out: Vec<Near> = vec![];
    for x in v["lobby"].as_array().into_iter().flatten().take(40) { let (Some(d), Some(w)) = (x["door"].as_str().filter(|d| hex32(d)), x["who"].as_str()) else { continue }; if let Some(n) = seen(sh, room, w) { out.push(Near { id: d.into(), name: n, path: format!("knock/{room}/{d}"), ..base(x) }); } }
    Ok(Some(out))
}
/// Keeps the list of open parties fresh: often while the Party tab is on screen, now and then otherwise, and never during a party.
pub fn watch(sh: Shared) {
    let mut last = (None::<Instant>, String::new()); let mut count = None; let mut rest = Duration::ZERO;
    loop {
        std::thread::sleep(Duration::from_millis(400)); let ok = { let s = sh.settings.lock().unwrap(); s.peak.on && s.peak.adult } && !name(&sh).is_empty(); let room = if ok { lobby(&sh).map(|l| l.0).unwrap_or_default() } else { String::new() };
        let (busy, eyes, again) = with(&sh, |p| (p.state == "in" || p.state == "joining", p.look.is_some_and(|t| t.elapsed() < Duration::from_secs(12)), std::mem::take(&mut p.again)));
        if !ok || busy || room.is_empty() { with(&sh, |p| p.near.clear()); last.0 = None; continue; }
        if room != last.1 { with(&sh, |p| p.near.clear()); } let wait = rest.max(Duration::from_secs(if eyes { 10 } else { 60 }));
        if rest.is_zero() && (room != last.1 || again) { last.0 = None; } if last.0.is_some_and(|t| t.elapsed() < wait) { continue; }
        last = (Some(Instant::now()), room.clone());
        match around(&sh, &room) {
            Ok(Some(v)) => { rest = Duration::ZERO; if count != Some(v.len()) { count = Some(v.len()); crate::log::write(&format!("party: looked around, open here {}", v.len())); } let still = lobby(&sh).map(|l| l.0).unwrap_or_default() == room; with(&sh, |p| if still && !p.again && p.state != "in" && p.state != "joining" { p.near = v; }); }
            // An older server, or no internet: no hurry to ask again.
            r => { if rest.is_zero() { crate::log::write(&format!("party: could not look around, {}", r.err().unwrap_or("the server is older".into()))); } rest = Duration::from_secs(300); with(&sh, |p| p.near.clear()); }
        }
    }
}
enum Out { Shut(&'static str), Left, Gone, Full, Dropped(String), Closing }
/// Somebody steps out right after the start, before the page has caught up. Their Peak was only just told to heat, so it is told to stop.
fn late(sh: &Shared, secs: u64) { if with(sh, |p| p.fired.take_if(|t| t.elapsed() < Duration::from_secs(secs))).is_some() { if let Some(t) = sh.peak.lock().unwrap().as_ref() { let _ = t.send(Do::Act(json!({"do": "stop"}))); } } }
/// One visit to a party, until somebody leaves or the line drops.
fn visit(sh: &Shared, rx: &Receiver<Ask>, ws: &mut Socket) -> Out {
    let (mut heard, mut sent_at, mut ping) = (Instant::now(), None::<Instant>, Instant::now()); let mut last = (Value::Null, None::<f64>); let (began, mut told, mut told_at) = (Instant::now(), json!({}), None::<Instant>); let mut inside = false;
    loop {
        loop { match rx.try_recv() {
            Ok(Ask::Leave) => { late(sh, 2); let _ = ws.close(None); let _ = ws.flush(); return Out::Left; }
            Ok(Ask::Ready(on)) => { if !on { late(sh, 5); } with(sh, |p| { p.ready = on; p.ready_at = Some(Instant::now()); if !on { p.start = None; p.zero = None; } }) },
            Ok(Ask::Preset(i)) => with(sh, |p| if !p.ready { p.preset = Some(i.min(3)); }),
            Ok(Ask::Set(v)) => { let t = json!({"t": "set", "together": v["together"], "same": v["same"], "light": v["light"]}); let mut t = t; if let Some(m) = t.as_object_mut() { m.retain(|k, x| !x.is_null() || (k == "light" && v.get("light").is_some())); } if let Err(e) = ws.send(Message::text(t.to_string())) { return Out::Dropped(e.to_string()); } }
            Ok(Ask::Let(id, ok)) => { with(sh, |p| if let Some(d) = p.room["door"].as_array_mut() { d.retain(|x| x["id"] != id.as_str()); }); if let Err(e) = ws.send(Message::text(json!({"t": "let", "id": id, "ok": ok}).to_string())) { return Out::Dropped(e.to_string()); } }
            Ok(Ask::New | Ask::Join(_) | Ask::Near(_)) | Ok(Ask::NoLink) => with(sh, |p| p.asked.clear()), Err(std::sync::mpsc::TryRecvError::Empty) => break, Err(_) => return Out::Closing } }
        link(sh); let now = Instant::now(); let (state, f) = mine(sh); learn(sh, state);
        // "I'm in" only counts for a Peak that is here and at rest, and not for ever.
        let due = with(sh, |p| { if p.ready && (state != "idle" || p.ready_at.map(|t| t.elapsed() > Duration::from_secs(600)).unwrap_or(true)) { p.ready = false; p.start = None; p.zero = None; } if p.start.map(|t| now >= t).unwrap_or(false) { p.start = None; p.zero = None; p.ready_at = None; Some((std::mem::take(&mut p.ready), p.preset, p.light.take())) } else { None } });
        if let Some((true, i, light)) = due {
            if heard.elapsed() < Duration::from_secs(8) { crate::log::write("party: starting"); with(sh, |p| p.fired = Some(Instant::now())); if let Some(t) = sh.peak.lock().unwrap().as_ref() { let _ = t.send(Do::Act(json!({"do": "heat", "i": i.unwrap_or(0), "light": light}))); } }
            else { crate::log::write("party: the line went quiet, so this Peak stays off"); }
        }
        if !inside && began.elapsed() > Duration::from_secs(180) { return Out::Shut("Nobody answered. Ask them for a link, or try again later."); }
        // Whoever started it says where it can be found. A server that is older does not know this and lets it pass.
        if inside && told_at.is_none_or(|t: Instant| t.elapsed() > Duration::from_secs(3)) {
            let host = with(sh, |p| p.people().iter().any(|x| x["id"] == p.room["you"] && x["host"] == true)); let mut m = json!({"t": "open"}); if let Some((r, me)) = lobby(sh) { m["lobby"] = json!(r); m["who"] = json!(me); }
            if !host { told = json!({}); } else if m != told && !(told == json!({}) && m == json!({"t": "open"})) { if let Err(e) = ws.send(Message::text(m.to_string())) { return Out::Dropped(e.to_string()); } told = m; told_at = Some(now); }
        }
        // One lock at a time: the engine takes these two in the other order.
        let (name, need) = (name(sh), sh.settings.lock().unwrap().peak.warm);
        let (preset, goal) = { let l = sh.live.lock().unwrap(); let c = l.peak.copy.as_ref(); let i = l.party.preset.unwrap_or(0); let q = c.and_then(|c| c.profiles.get(i)); (q.map(|q| q.name.clone()).unwrap_or_default(), q.and_then(|q| q.temp).map(|t| (t * 1.8 + 32.0).round())) };
        let dabs = { let l = sh.live.lock().unwrap(); l.peak.run.saturating_sub(l.party.base) };
        let me = json!({"t": "me", "name": name, "preset": preset, "goal": goal, "need": need.unwrap_or(25.0), "dabs": dabs, "state": state, "ready": with(sh, |p| p.ready || (state == "idle" && p.fired.map(|t| t.elapsed() < Duration::from_secs(5)).unwrap_or(false)))});
        let gone = sent_at.map(|t| t.elapsed()).unwrap_or(Duration::from_secs(99)); let moved = match (f, last.1) { (Some(a), Some(b)) => (a - b).abs() >= 4.0, (a, b) => a != b };
        if (me != last.0 && gone > Duration::from_millis(250)) || (moved && gone > Duration::from_millis(if state == "idle" { 10000 } else { 1500 }))
            // The server only thinks when it hears something, and it has to notice that a round is over.
            || (gone > Duration::from_secs(4) && with(sh, |p| p.room["phase"] == "run")) {
            let mut m = me.clone(); m["f"] = json!(f); if !inside && with(sh, |p| p.code.is_empty()) { if let Some((_, w)) = lobby(sh) { m["who"] = json!(w); } } if let Err(e) = ws.send(Message::text(m.to_string())) { return Out::Dropped(e.to_string()); } last = (me, f); sent_at = Some(now);
        }
        let busy = with(sh, |p| p.start.is_some()); if ping.elapsed() > Duration::from_secs(if busy { 2 } else { 20 }) { ping = now; if let Err(e) = ws.send(Message::text("ping")) { return Out::Dropped(e.to_string()); } }
        if heard.elapsed() > Duration::from_secs(50) { return Out::Dropped("no answer".into()); }
        match ws.read() {
            Ok(Message::Text(t)) => { heard = Instant::now(); let Ok(v) = serde_json::from_str::<Value>(t.as_str()) else { continue };
                match v["t"].as_str() {
                    Some("wait") => with(sh, |p| if p.msg.is_empty() { p.msg = "Waiting to be let in".into(); }),
                    Some("room") => { let mut v = v; if let (Some(d), Some((r, _))) = (v["door"].as_array_mut(), lobby(sh)) { for x in d { x["seen"] = json!(x["who"].as_str().and_then(|w| seen(sh, &r, w))); } }
                        // Everything about this person is sent again once the door is open: at the door only the name counted.
                        if !inside { inside = true; last.0 = Value::Null; sent_at = None; }
                        with(sh, |p| { if p.code.is_empty() { p.code = v["code"].as_str().and_then(code).unwrap_or_default(); } if p.state != "in" { p.state = "in".into(); p.msg.clear(); } p.light = if v["same"] == true { Some(v["light"]["lamp"].clone()).filter(|x| x.is_object()) } else { None }; p.room = v; }) }
                    Some("go") => with(sh, |p| if p.ready { let n = |k: &str, hi: u64| Duration::from_millis(v[k].as_u64().unwrap_or(5000).min(hi)); let z = Instant::now() + n("in", 10000); p.zero = Some(z); p.start = Some(z + n("wait", 90000)); p.msg.clear(); }),
                    Some("stop") => with(sh, |p| { p.start = None; p.zero = None; p.msg = format!("{} stepped out, so the countdown stopped.", v["who"].as_str().unwrap_or("Somebody")); }),
                    Some("no") => return if v["why"] == "shut" { Out::Shut("Not this time. You can ask them for a link.") } else if v["why"] == "full" { Out::Full } else { Out::Gone }, _ => {}
                } }
            Ok(Message::Close(c)) => return if c.map(|c| u16::from(c.code) == 4000).unwrap_or(false) { Out::Gone } else { Out::Dropped("closed".into()) },
            Ok(_) => {} Err(Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {} Err(e) => return Out::Dropped(e.to_string()),
        }
    }
}
pub fn run(sh: Shared, rx: Receiver<Ask>) {
    { let a = sh.clone(); std::thread::spawn(move || watch(a)); }
    loop {
        let mut name = String::new(); let mut path = match rx.recv_timeout(Duration::from_millis(500)) {
            Err(RecvTimeoutError::Timeout) => { link(&sh); let s = mine(&sh).0; learn(&sh, s); continue; } Err(RecvTimeoutError::Disconnected) => return,
            Ok(Ask::NoLink) => { with(&sh, |p| p.asked.clear()); continue; } Ok(Ask::Preset(i)) => { with(&sh, |p| p.preset = Some(i.min(3))); continue; }
            Ok(Ask::New) => { set(&sh, "joining", ""); match make() { Ok(c) => format!("ws/{c}"), Err(e) => { crate::log::write(&format!("party: {e}")); set(&sh, "error", "The party server did not answer. Check your internet and try again."); continue; } } }
            Ok(Ask::Join(t)) => match code(&t) { Some(c) => format!("ws/{c}"), None => { set(&sh, "error", "That is not a party link or code. A code has 6 letters and numbers."); continue; } },
            Ok(Ask::Near(id)) => match with(&sh, |p| p.near.iter().find(|n| n.id == id).cloned()) { Some(n) => { name = n.name; n.path } None => { set(&sh, "error", "That party is not open any more."); continue; } }, Ok(_) => continue,
        };
        { let mut l = sh.live.lock().unwrap(); let on = l.peak.now.as_ref().and_then(|n| n.profile).and_then(|i| usize::try_from(i).ok()).filter(|i| *i < 4); let run = l.peak.run; let p = &mut l.party; p.base = run; p.asked.clear(); p.code = path.strip_prefix("ws/").unwrap_or("").into(); // The preset the Peak is on now, not the one from the last party.
            p.preset = Some(on.or(p.preset).unwrap_or(0)); } set(&sh, "joining", &if name.is_empty() { String::new() } else { format!("Asking {name} to let you in") }); let mut tries = 0; let mut inside = false;
        loop {
            let began = Instant::now(); let r = match dial(&path) { Ok(mut ws) => visit(&sh, &rx, &mut ws), Err(e) => Out::Dropped(e) }; inside |= with(&sh, |p| p.state == "in"); if inside { path = with(&sh, |p| format!("ws/{}", p.code)); }
            match r {
                Out::Closing => return, Out::Left => { set(&sh, "off", ""); break; }
                Out::Shut(why) => { set(&sh, "error", why); break; } Out::Gone => { set(&sh, "error", if inside { "The party is over." } else { "That party is over, or the code is wrong." }); break; } Out::Full => { set(&sh, "error", "That party is full."); break; }
                // After a dropped line nobody is "in" any more, so a Peak never starts because of an old promise.
                Out::Dropped(e) => { crate::log::write(&format!("party: dropped, {e}")); if began.elapsed() > Duration::from_secs(30) { tries = 0; } tries += 1; if tries > 4 || (!inside && !name.is_empty()) { set(&sh, "error", if inside { "Lost the party. Join again with the same link." } else { "The party server did not answer. Check your internet and try again." }); break; } set(&sh, "joining", if inside { "Lost the line, trying again" } else { "" }); with(&sh, |p| p.code = path.strip_prefix("ws/").unwrap_or("").into()); let end = Instant::now() + Duration::from_secs(tries); let mut left = false; while let Ok(a) = rx.recv_timeout(end.saturating_duration_since(Instant::now())) { match a { Ask::Leave => { left = true; break; } Ask::Preset(i) => with(&sh, |p| p.preset = Some(i.min(3))), _ => {} } } if left { set(&sh, "off", ""); break; } }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn no_names_in_the_log() { assert_eq!(said("joining", "Asking Robin to let you in"), "party: joining"); assert_eq!(said("error", "The party is over."), "party: error The party is over."); }
    /// The locked connection has to be built in, and a server that hangs up is an error, not a crash.
    #[test] fn locked_line() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); std::env::set_var("PHOENIX_PARTY", format!("https://localhost:{}", l.local_addr().unwrap().port()));
        std::thread::spawn(move || { for s in l.incoming() { drop(s); } }); #[cfg(feature = "quest")] looked_up("localhost"); let e = dial("ws/K7QF2M").err().unwrap(); std::env::remove_var("PHOENIX_PARTY"); assert!(!e.is_empty() && !e.to_lowercase().contains("url scheme"), "{e}");
        #[cfg(feature = "quest")] by_name();
    }
    /// Answers for Android, a little after it was asked.
    #[cfg(feature = "quest")]
    fn looked_up(host: &'static str) { std::thread::spawn(move || { let sh = Shared::new(Default::default()); for _ in 0..20 { std::thread::sleep(Duration::from_millis(50)); crate::quest::command(&sh, &json!({"cmd": "q_dns", "host": host, "ips": ["127.0.0.1"]})); } }); }
    /// Only Android knows this name, so both ways to the server have to ask it, and the server still has to hear the name.
    #[cfg(feature = "quest")]
    fn by_name() {
        use std::io::{Read, Write}; let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let port = l.local_addr().unwrap().port();
        let t = std::thread::spawn(move || { let mut b = [0; 4096]; let (mut s, _) = l.accept().unwrap(); let n = s.read(&mut b).unwrap(); let web = String::from_utf8_lossy(&b[..n]).to_lowercase(); s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 17\r\nConnection: close\r\n\r\n{\"code\":\"K7QF2M\"}").unwrap(); drop(s); let (mut s, _) = l.accept().unwrap(); let n = s.read(&mut b).unwrap(); (web, b[..n].to_vec()) });
        std::env::set_var("PHOENIX_PARTY", format!("http://party.test:{port}")); looked_up("party.test"); let c = make(); std::env::set_var("PHOENIX_PARTY", format!("https://party.test:{port}")); looked_up("party.test"); let e = dial("ws/K7QF2M"); std::env::remove_var("PHOENIX_PARTY");
        assert_eq!(c.as_deref(), Ok("K7QF2M")); assert!(e.is_err()); let (web, hello) = t.join().unwrap(); assert!(web.contains("host: party.test"), "{web}"); assert!(hello[0] == 22 && hello.windows(10).any(|w| w == b"party.test"), "the locked line names the server");
    }
    #[test] fn whose_name() {
        let sh = Shared::new(Default::default()); assert_eq!(name(&sh), ""); sh.settings.lock().unwrap().peak.nick = " Typed ".into(); assert_eq!(name(&sh), "Typed"); sh.settings.lock().unwrap().peak.lobby = true; fn log(l: &mut crate::live::Live) -> &mut crate::radar::Radar { #[cfg(feature = "quest")] { &mut l.lobby.radar } #[cfg(not(feature = "quest"))] { &mut l.radar } } log(&mut sh.live.lock().unwrap()).line("2026.12.28 00:04:29 Debug      -  [Behaviour] Initialized PlayerAPI \"༒Kova༒\" is local", true); assert_eq!(name(&sh), "༒Kova༒");
        // VRChat starting again says nothing for a while.
        *log(&mut sh.live.lock().unwrap()) = Default::default(); assert_eq!(name(&sh), "༒Kova༒");
    }
    #[test] fn no_code_in_the_window() {
        assert!(hex32(&hash("x")) && !hex32("ABCDEF0123456789abcdef0123456789") && !hex32("")); let q = Party { near: vec![Near { id: "a".into(), name: "Kova".into(), count: 2, path: "knock/x/secret".into(), ..Default::default() }], ..Default::default() }; let j = q.json(Instant::now()); assert_eq!(j["near"], json!([{"id": "a", "name": "Kova", "count": 2, "full": false}])); assert!(!j.to_string().contains("secret"));
    }
    #[test] fn codes_and_lines() {
        assert_eq!(code("https://phoenix-party.kova.workers.dev/k7qf2m/").as_deref(), Some("K7QF2M")); assert_eq!(code("https://kovasmokes.github.io/phoenix-vr/party/#K7QF2M").as_deref(), Some("K7QF2M")); assert_eq!(code(" K7Q-F2M ").as_deref(), Some("K7QF2M")); for bad in ["", "K7QF2", "K7QF2O", "https://x.dev/", "../../x"] { assert_eq!(code(bad), None, "{bad}"); }
        let m = serde_json::Map::new(); let o = Opts(&m); let now = Instant::now(); let mut p = Party { state: "in".into(), ready: true, room: json!({"people": [{"name": "Kova", "ready": true, "state": "ready"}, {"name": "Wraith", "ready": false, "state": "heat"}, {"name": "Stopped", "ready": false, "state": "idle"}]}), ..Default::default() };
        assert_eq!(p.lines(&o, now, &Default::default(), 0.0).unwrap(), ["🔥 Puffco party 1/3 ʳᵉᵃᵈʸ", "waiting for 2"]); { let mut b = crate::settings::Bars::default(); b.party.look = "hearts".into(); b.party.long = 6; assert_eq!(p.lines(&o, now, &b, 5.8).unwrap(), ["🔥 Puffco party 1/3 ʳᵉᵃᵈʸ", "♥♥♡♡♡♡", "waiting for 2"]); } assert_eq!(p.size(), Some((2, 1))); p.zero = Some(now + Duration::from_millis(2500)); assert_eq!(p.lines(&o, now, &Default::default(), 0.0).unwrap()[1], "starting in 3"); p.ready = false; assert_eq!(p.lines(&o, now, &Default::default(), 0.0), None);
    }
}
