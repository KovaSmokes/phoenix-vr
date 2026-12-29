//! The optional VRChat sign-in: friends, groups, avatars, worlds and the status text. Nothing here goes online before
//! somebody signs in. The password is used once and never kept; what stays is VRChat's own pass, locked like the Spotify one.
use crate::engine::Shared;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
/// Rows on a page, avatars kept, stars kept, and how long VRChat's status text may be.
const PAGE: usize = 48;
const KEEP: usize = 5000;
const STARS: usize = 500;
const LONG: usize = 32;
/// Never faster than this between two questions to VRChat, and between two changes of the status.
const GAP: Duration = Duration::from_millis(350);
const CALM: Duration = Duration::from_secs(15);
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { /// Keep the VRChat status text in step with the music.
    pub sync: bool, pub say: String, /// When nothing plays. Empty brings the person's own text back.
    pub none: String, pub busy: bool, /// Ask community sites for avatars too.
    pub sites: bool, pub urls: Vec<String> }
impl Default for Cfg { fn default() -> Self { Cfg { sync: false, say: "Listening to {song}".into(), none: String::new(), busy: false, sites: true, urls: vec!["https://vrcx.vrcdb.com/avatars/Avatar/VRCX".into(), "https://paw-api.amelia.fun/vrcx_search".into()] } } }
impl Cfg { pub fn fix(&mut self) {
    self.say = tidy(&self.say, 100); self.none = tidy(&self.none, LONG);
    let mut had = HashSet::new(); self.urls = self.urls.iter().map(|u| u.trim().to_string()).filter(|u| site(u) && had.insert(u.clone())).take(8).collect();
} }
fn site(u: &str) -> bool { u.len() < 300 && u.strip_prefix("https://").is_some_and(|r| r.len() > 3 && r.split('/').next().is_some_and(|h| h.contains('.') && !h.contains('@'))) && u.chars().all(|c| c.is_ascii_graphic() && !"\"'<>\\#?".contains(c)) }
/// Names from elsewhere without anything that could upset the page or a spreadsheet.
fn tidy(s: &str, max: usize) -> String { s.chars().map(|c| if c == '\n' || c == '\t' { ' ' } else { c }).filter(|c| !c.is_control() && !matches!(*c as u32, 0x200e | 0x200f | 0x202a..=0x202e | 0x2066..=0x2069 | 0xfeff)).take(max).collect::<String>().trim().to_string() }
fn words(s: &str, max: usize) -> String { s.replace("\r\n", "\n").chars().filter(|c| *c == '\n' || !c.is_control()).take(max).collect() }
/// usr_, avtr_, wrld_, grp_ and the rest are always followed by plain letters, numbers and dashes.
fn id(s: &str, kind: &str) -> Option<String> { let s = s.trim(); let r = s.strip_prefix(kind)?; if (4..=60).contains(&r.len()) && r.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') { Some(s.into()) } else { None } }
fn person_id(s: &str) -> Option<String> { id(s, "usr_").or_else(|| if s.len() == 10 && s.chars().all(|c| c.is_ascii_alphanumeric()) { Some(s.into()) } else { None }) }
/// A room to go to: wrld_…:12345~region(eu). Also taken out of a pasted link.
fn place(s: &str) -> Option<String> { let (w, i) = s.trim().split_once(':')?; id(w, "wrld_")?; if !i.is_empty() && i.len() < 300 && i.chars().all(|c| c.is_ascii_alphanumeric() || "_-~()".contains(c)) { Some(s.trim().into()) } else { None } }
/// The world, and the room when there is one, in whatever somebody pasted.
fn pasted(t: &str) -> Option<(String, String)> {
    let t = t.replace("%3A", ":").replace("%7E", "~").replace("%28", "(").replace("%29", ")"); let at = t.find("wrld_")?; let end = t[at..].find(|c: char| !(c.is_ascii_alphanumeric() || "_-:~()".contains(c))).map(|e| at + e).unwrap_or(t.len());
    let s = &t[at..end]; if let Some(p) = place(s) { return Some((p.split(':').next()?.into(), p)); }
    let w = id(s, "wrld_")?; let p = t.split("instanceId=").nth(1).and_then(|r| place(&format!("{w}:{}", r.split('&').next().unwrap_or("")))).unwrap_or_default(); Some((w, p))
}
fn s(v: &Value, k: &str) -> String { tidy(v[k].as_str().unwrap_or(""), 300) }
fn first(v: &Value, k: &[&str]) -> String { k.iter().map(|k| v[*k].as_str().unwrap_or("")).find(|t| !t.is_empty()).unwrap_or("").to_string() }
/// VRChat answers with a list, or with a list inside something.
fn rows(v: &Value) -> Vec<Value> { v.as_array().or_else(|| ["results", "data", "posts", "instances", "members"].iter().find_map(|k| v[*k].as_array())).cloned().unwrap_or_default() }

// What the page gets to see of each thing: n is the name, d the line under it.
fn person(v: &Value) -> Value { j!({"id": first(v, &["id", "userId"]), "n": tidy(&first(v, &["displayName"]), 80), "d": tidy(v["statusDescription"].as_str().unwrap_or(""), 80), "st": s(v, "status"), "loc": s(v, "location"), "img": first(v, &["userIcon", "profilePicOverrideThumbnail", "profilePicOverride", "currentAvatarThumbnailImageUrl", "thumbnailUrl", "iconUrl"]), "alt": first(v, &["currentAvatarThumbnailImageUrl"]), "plat": s(v, "last_platform"), "fr": v["isFriend"] == true}) }
const AID: &[&str] = &["id", "avatarId", "avatar_id", "avatarID", "AvatarId"];
fn avatar(v: &Value) -> Value { j!({"id": AID.iter().filter_map(|k| id(v[*k].as_str()?, "avtr_")).next().unwrap_or_default(), "n": tidy(&first(v, &["name", "avatarName", "n"]), 100), "d": tidy(&first(v, &["authorName", "author", "d"]), 80), "img": bare(&first(v, &["thumbnailImageUrl", "imageUrl", "img"])), "rel": s(v, "releaseStatus"), "up": first(v, &["updated_at"]).chars().take(10).collect::<String>()}) }
/// An emoji that moves is one picture with all its frames in rows.
fn moves(f: &Value) -> bool { f["frames"].as_u64().unwrap_or(0) > 1 || f["tags"].as_array().is_some_and(|t| t.iter().any(|x| x == "emojianimated")) }
fn file(f: &Value) -> Value {
    let v = f["versions"].as_array().and_then(|v| v.iter().rev().find(|x| x["status"] == "complete" && x["version"].as_u64().unwrap_or(0) > 0)).cloned().unwrap_or_default(); let i = s(f, "id"); let play = moves(f); let img = if v.is_null() { String::new() } else { format!("https://api.vrchat.cloud/api/1/image/{i}/{}/{}", v["version"], if play { 1024 } else { 256 }) };
    // Without a name VRChat gives the number of the file, which tells nobody anything.
    let n = s(f, "name"); let mut o = j!({"id": i, "n": if n.starts_with("file_") { String::new() } else { n }, "at": first(&v, &["created_at"]).chars().take(10).collect::<String>(), "img": img}); if play { o["play"] = j!([f["frames"].as_u64().unwrap_or(1).clamp(1, 64), f["framesOverTime"].as_u64().unwrap_or(10).clamp(1, 64), s(f, "loopStyle") == "pingpong"]); } o
}
/// An invite, a question to be let in, or a friend request.
fn note(v: &Value) -> Option<Value> {
    let kind = s(v, "type"); if !["invite", "requestInvite", "friendRequest"].contains(&kind.as_str()) { return None; } let d = match &v["details"] { Value::String(t) => serde_json::from_str(t).unwrap_or_default(), d => d.clone() }; let loc = place(&first(&d, &["worldId"])).unwrap_or_default(); if kind == "invite" && loc.is_empty() { return None; }
    Some(j!({"id": s(v, "id"), "k": kind, "who": first(v, &["senderUserId"]), "n": tidy(v["senderUsername"].as_str().unwrap_or(""), 80), "d": tidy(&first(&d, &["inviteMessage", "requestMessage"]), 120), "w": tidy(d["worldName"].as_str().unwrap_or(""), 80), "loc": loc, "at": first(v, &["created_at"])}))
}
/// The number of a message goes into an address, so only what such a number can have.
fn note_id(t: &str) -> Option<String> { (t.len() > 4 && t.len() < 80 && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')).then(|| t.to_string()) }
fn world(v: &Value) -> Value { j!({"id": s(v, "id"), "n": tidy(v["name"].as_str().unwrap_or(""), 100), "d": tidy(v["authorName"].as_str().unwrap_or(""), 80), "img": first(v, &["thumbnailImageUrl", "imageUrl"]), "cap": v["capacity"].as_u64().unwrap_or(0), "occ": v["occupants"].as_u64().unwrap_or(0), "fav": v["favorites"].as_u64().unwrap_or(0)}) }
fn member(v: &Value) -> Value { let mut p = person(&v["user"]); p["id"] = j!(first(v, &["userId"])); if p["n"] == "" { p["n"] = j!("Unknown person"); } p["st"] = j!(""); p["roles"] = v["roleIds"].as_array().map(|a| j!(a)).unwrap_or(j!([])); p["at"] = j!(first(v, &["bannedAt", "joinedAt", "createdAt"]).chars().take(10).collect::<String>()); p }
/// Some search sites hand pictures through themselves. The real address is behind that.
fn bare(u: &str) -> String { u.split_once("?url=").map(|x| x.1.to_string()).filter(|x| x.starts_with("https://")).unwrap_or_else(|| u.into()) }

#[derive(Debug, PartialEq)]
enum Fail { Net, Out, Slow(u64), Status(u16, String) }
impl Fail { fn say(&self) -> String { match self {
    Fail::Net => "VRChat could not be reached. Check your connection.".into(), Fail::Out => "VRChat signed you out. Sign in again.".into(), Fail::Slow(n) => format!("VRChat asked for a break. It goes on in {} min.", n.div_ceil(60)),
    Fail::Status(403, _) => "VRChat says you are not allowed to do that.".into(), Fail::Status(404, _) => "VRChat does not have that any more.".into(), Fail::Status(c, m) if m.is_empty() => format!("VRChat said no ({c})."), Fail::Status(_, m) => format!("VRChat said: {m}") } } }
fn base() -> String { std::env::var("PHOENIX_VRCAPI").ok().filter(|_| cfg!(any(test, debug_assertions, feature = "party-mock"))).unwrap_or("https://api.vrchat.cloud/api/1".into()) }
fn agent() -> ureq::Agent { crate::web::builder().timeout(Duration::from_secs(15)).redirects(0).user_agent(concat!("PhoenixVR/", env!("CARGO_PKG_VERSION"), " github.com/KovaSmokes/phoenix-vr")).build() }
/// The same connections again and again, so only the first question waits for a new one.
fn kept() -> ureq::Agent { static A: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new(); A.get_or_init(|| crate::web::builder().timeout(Duration::from_secs(15)).redirects(0).max_idle_connections(30).max_idle_connections_per_host(HANDS + 1).user_agent(concat!("PhoenixVR/", env!("CARGO_PKG_VERSION"), " github.com/KovaSmokes/phoenix-vr")).build()).clone() }
/// How many pictures come in at once.
const HANDS: usize = if cfg!(feature = "quest") { 4 } else { 8 };
use crate::spotify::enc;

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
struct Own { text: String, status: String, /// What was last sent, to tell a change of the person's own from ours.
    sent: String, sent_st: String }
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Pass { id: String, name: String, auth: String, two: String, own: Option<Own> }
/// Written next to it first, so a power cut leaves the old one or the new one.
fn keep(p: &std::path::Path, b: &[u8]) -> bool { use std::io::Write; let t = p.with_extension("tmp"); std::fs::File::create(&t).and_then(|mut f| { f.write_all(b)?; f.sync_all() }).is_ok() && std::fs::rename(&t, p).is_ok() }
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Keys { all: Vec<Pass>, on: String }
impl Keys {
    fn file() -> std::path::PathBuf { crate::log::dir().join("vrchat.key") }
    fn load() -> Keys { std::fs::read(Self::file()).ok().and_then(|b| crate::win::unlock(&b)).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    fn save(&self) { if self.all.is_empty() { let _ = std::fs::remove_file(Self::file()); return; } let ok = serde_json::to_vec(self).ok().and_then(|b| crate::win::lock(&b)).is_some_and(|b| keep(&Self::file(), &b)); if !ok { crate::log::write("VRChat: the sign-in could not be kept"); } }
    fn put(&mut self, p: &Pass) { match self.all.iter_mut().find(|x| x.id == p.id) { Some(x) => *x = p.clone(), None => self.all.push(p.clone()) } self.on = p.id.clone(); self.save(); }
}
/// VRChat asked for a break. Pictures wait as well.
static BREAK: Mutex<Option<Instant>> = Mutex::new(None);
fn pause(secs: u64) { *BREAK.lock().unwrap() = Some(Instant::now() + Duration::from_secs(secs)); }
/// One question at a time, never faster than VRChat likes it.
#[derive(Clone, Default)]
struct Api { pass: Pass, last: Option<Instant>, wait: Option<Instant> }
impl Api {
    fn cookie(&self) -> String { [("auth", &self.pass.auth), ("twoFactorAuth", &self.pass.two)].iter().filter(|x| !x.1.is_empty()).map(|x| format!("{}={}", x.0, x.1)).collect::<Vec<_>>().join("; ") }
    /// An empty `basic` is for steps of the sign-in: a no is no sign-out there. It is not sent, VRChat blocks an empty one.
    fn ask(&mut self, how: &str, path: &str, body: Option<Value>, basic: Option<&str>) -> Result<Value, Fail> {
        if let Some(w) = self.wait { let n = w.saturating_duration_since(Instant::now()).as_secs(); if n > 0 { return Err(Fail::Slow(n)); } self.wait = None; }
        if let Some(l) = self.last { std::thread::sleep(GAP.saturating_sub(l.elapsed())); } self.last = Some(Instant::now());
        let mut r = if how == "GET" { kept() } else { agent() }.request(how, &format!("{}{path}", base())); let c = self.cookie(); if !c.is_empty() { r = r.set("Cookie", &c); } if let Some(b) = basic.filter(|b| !b.is_empty()) { r = r.set("Authorization", b); }
        let r = match body { Some(b) => r.send_json(b), None if how == "GET" || how == "DELETE" => r.call(), None => r.send_json(j!({})) };
        match r {
            Ok(r) => { for c in r.all("set-cookie") { let p = c.split(';').next().unwrap_or(""); if let Some(v) = p.strip_prefix("auth=") { self.pass.auth = v.into(); } if let Some(v) = p.strip_prefix("twoFactorAuth=") { self.pass.two = v.into(); } } if r.status() >= 300 { return Err(Fail::Net); } let mut t = String::new(); if r.into_reader().take(24 << 20).read_to_string(&mut t).is_err() { return Err(Fail::Net); } if t.trim().is_empty() { Ok(Value::Null) } else { serde_json::from_str(&t).map_err(|_| Fail::Net) } }
            Err(ureq::Error::Status(429, r)) => { let n = r.header("Retry-After").and_then(|x| x.parse().ok()).unwrap_or(120).clamp(30, 3600); self.wait = Some(Instant::now() + Duration::from_secs(n)); pause(n); Err(Fail::Slow(n)) }
            Err(ureq::Error::Status(401, _)) if basic.is_none() => Err(Fail::Out),
            Err(ureq::Error::Status(c, r)) => { let mut t = String::new(); let _ = r.into_reader().take(20_000).read_to_string(&mut t); let v: Value = serde_json::from_str(&t).unwrap_or_default(); Err(Fail::Status(c, tidy(v["error"]["message"].as_str().unwrap_or(""), 160).trim_matches('"').to_string())) }
            Err(_) => Err(Fail::Net),
        }
    }
    fn get(&mut self, path: &str) -> Result<Value, Fail> { self.ask("GET", path, None, None) }
    fn send(&mut self, how: &str, path: &str, body: Option<Value>) -> Result<Value, Fail> { self.ask(how, path, body, None) }
}

/// The avatar library, and the stars for people and worlds. Only on this device.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Lib { secs: Vec<Sec>, list: Vec<Ava>, watch: String, users: Vec<Value>, worlds: Vec<Value>, /// While a lot comes in: where each one is, and how many did not fit.
    #[serde(skip)] at: Option<HashMap<String, usize>>, #[serde(skip)] over: usize }
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
struct Sec { id: String, n: String }
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
struct Ava { id: String, n: String, d: String, img: String, sec: String, gone: bool, /// The watched word it matches.
    #[serde(skip)] why: String }
impl Ava { fn mark(&mut self, w: &[String]) { self.why = if w.is_empty() { String::new() } else { let (n, d) = (self.n.to_lowercase(), self.d.to_lowercase()); w.iter().find(|w| n.contains(*w) || d.contains(*w)).cloned().unwrap_or_default() }; }
    fn row(&self) -> Value { let mut r = j!({"id": self.id, "n": self.n, "d": self.d, "img": self.img, "sec": self.sec, "gone": self.gone}); if !self.why.is_empty() { r["why"] = j!(self.why); } r } }
impl Lib {
    fn file() -> std::path::PathBuf { crate::log::dir().join("avatars.json") }
    /// None when the file is there but cannot be read right now, so that nothing overwrites it.
    fn load() -> Option<Lib> {
        let p = Self::file(); let read = |p: &std::path::Path| std::fs::read(p).ok().and_then(|b| serde_json::from_slice::<Lib>(&b).ok()).map(|mut l| { l.fix(); l });
        match std::fs::read(&p) { Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Lib::default()), Err(_) => return None, Ok(_) => {} } if let Some(l) = read(&p) { return Some(l); }
        crate::log::write("avatars.json could not be read, so it was set aside"); let _ = std::fs::rename(&p, p.with_file_name(format!("avatars-broken-{}.json", crate::win::day()))); Some(read(&p.with_extension("bak")).unwrap_or_default())
    }
    /// The library as it was when the app started stays next to it as avatars.bak.
    fn save(&self) -> bool { static ONCE: std::sync::Once = std::sync::Once::new(); let p = Self::file(); ONCE.call_once(|| { let _ = std::fs::copy(&p, p.with_extension("bak")); }); let ok = serde_json::to_vec(self).ok().is_some_and(|b| keep(&p, &b)); if !ok { crate::log::write("avatars.json could not be saved"); } ok }
    fn fix(&mut self) {
        self.secs.retain(|x| !x.id.is_empty()); self.secs.truncate(200); for x in &mut self.secs { x.n = tidy(&x.n, 40); } let ok: HashSet<String> = self.secs.iter().map(|x| x.id.clone()).collect(); let mut had = HashSet::new();
        self.list.retain(|a| id(&a.id, "avtr_").is_some() && had.insert(a.id.clone())); self.list.truncate(KEEP); for a in &mut self.list { a.n = tidy(&a.n, 100); a.d = tidy(&a.d, 80); if !ok.contains(&a.sec) { a.sec.clear(); } }
        self.watch = words(&self.watch, 4000); for l in [&mut self.users, &mut self.worlds] { l.retain(|x| x["id"].is_string()); l.truncate(STARS); } self.mark();
    }
    fn words(&self) -> Vec<String> { self.watch.lines().map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).take(200).collect() }
    fn mark(&mut self) { let w = self.words(); for a in &mut self.list { a.mark(&w); } }
    fn section(&mut self, n: &str) -> String { let n = tidy(n, 40); if n.is_empty() { return String::new(); } if let Some(x) = self.secs.iter().find(|x| x.n.eq_ignore_ascii_case(&n)) { return x.id.clone(); } if self.secs.len() >= 200 { return String::new(); } let i = format!("{:08x}", rand::random::<u32>()); self.secs.push(Sec { id: i.clone(), n }); i }
    /// True when it was not there before. One that is there keeps its place and only learns what was missing.
    fn add(&mut self, v: &Value, sec: &str) -> bool {
        let r = avatar(v); let Some(i) = id(r["id"].as_str().unwrap_or(""), "avtr_") else { return false }; let t = |k: &str| r[k].as_str().unwrap_or("").to_string();
        let old = match &self.at { Some(m) => m.get(&i).copied(), None => self.list.iter().position(|a| a.id == i) }; if let Some(a) = old.map(|x| &mut self.list[x]) { if a.n.is_empty() { a.n = t("n"); } if a.d.is_empty() { a.d = t("d"); } if a.img.is_empty() { a.img = t("img"); } return false; }
        if self.list.len() >= KEEP { self.over += 1; return false; } if let Some(m) = &mut self.at { m.insert(i.clone(), self.list.len()); } let sec = if self.secs.iter().any(|x| x.id == sec) { sec } else { "" }; self.list.push(Ava { id: i, n: t("n"), d: t("d"), img: t("img"), sec: sec.into(), gone: false, why: String::new() }); if self.at.is_none() { let w = self.words(); if let Some(a) = self.list.last_mut() { a.mark(&w); } } true
    }
    /// Takes avatars out of a pack, a VRCX export, another app's list or a plain text with ids in it.
    #[cfg(test)] fn import(&mut self, text: &str, into: &str) -> usize { let v = serde_json::from_str(text).ok(); self.take_in(v.as_ref(), text, into) }
    fn take_in(&mut self, v: Option<&Value>, text: &str, into: &str) -> usize {
        let n = self.list.len(); self.over = 0; self.at = Some(self.list.iter().enumerate().map(|(i, a)| (a.id.clone(), i)).collect());
        match v { Some(v) => self.walk(v, into, "", 0), None => self.table(text, into) } self.at = None; self.mark(); self.list.len() - n
    }
    /// A spreadsheet with names over its columns, or any text at all.
    fn table(&mut self, text: &str, into: &str) {
        let text = text.trim_start_matches('\u{feff}');
        let top = text.lines().find(|l| !l.trim().is_empty()).unwrap_or(""); let sep = [',', ';', '\t'].into_iter().max_by_key(|c| top.matches(*c).count()).unwrap_or(','); let head: Vec<String> = cells(top, sep).iter().map(|x| x.to_lowercase().replace([' ', '_'], "")).collect();
        let col = |of: &[&str]| head.iter().position(|h| of.contains(&h.as_str())); let ids = col(&["avatarid", "id"]); let (names, by, secs, pics) = (col(&["name", "avatarname"]), col(&["author", "authorname"]), col(&["section", "group", "category"]), col(&["thumbnail", "thumbnailurl", "thumbnailimageurl", "imageurl"]));
        for line in text.lines().take(50_000) {
            if let Some(i) = ids { let f = cells(line, sep); let g = |c: Option<usize>| c.and_then(|c| f.get(c)).cloned().unwrap_or_default(); if id(&g(Some(i)), "avtr_").is_some() { let to = g(secs); let to = if to.is_empty() { into.to_string() } else { self.section(&to) }; self.add(&j!({"id": g(Some(i)), "name": g(names), "authorName": g(by), "thumbnailImageUrl": g(pics)}), &to); continue; } }
            let all: Vec<&str> = line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).filter(|w| id(w, "avtr_").is_some()).collect();
            // One on a line may have its name next to it. With more of them nobody can tell whose it is.
            let name = if let [one] = all[..] { let f = cells(line, sep); if f.len() > 1 { let at = f.iter().position(|x| x == one).unwrap_or(f.len()); f.iter().skip(at + 1).chain(f.iter().take(at)).find(|x| !x.is_empty() && !x.contains("://") && !x.starts_with("usr_") && !x.contains("avtr_")).cloned().unwrap_or_default() } else { String::new() } } else { String::new() };
            for w in all { self.add(&j!({"id": w, "name": name}), into); }
        }
    }
    /// `sec` is a section that is there. `name` is one that is only made when there is an avatar for it.
    fn walk(&mut self, v: &Value, sec: &str, name: &str, deep: u8) {
        if deep > 8 { return; } let put = |me: &mut Lib, v: &Value| { let to = if name.is_empty() { sec.to_string() } else { me.section(name) }; me.add(v, &to); };
        match v {
            Value::String(t) => if id(t, "avtr_").is_some() { put(self, &j!({"id": t})); },
            Value::Array(a) => for x in a { self.walk(x, sec, name, deep + 1); },
            Value::Object(o) => { if AID.iter().any(|k| v[*k].as_str().is_some_and(|x| id(x, "avtr_").is_some())) { put(self, v); return; }
                for (k, x) in o { if let (true, Some(i)) = (x.is_object(), id(k, "avtr_")) { let mut x = x.clone(); x["id"] = j!(i); put(self, &x); continue; } let here = v["name"].as_str().or(v["n"].as_str()).filter(|n| x.is_array() && !n.trim().is_empty()).unwrap_or(name); self.walk(x, sec, here, deep + 1); } }
            _ => {}
        }
    }
    fn pack(&self, secs: &[String], loose: bool, names: bool) -> Value {
        let of = |k: &str| self.list.iter().filter(|a| a.sec == k).map(|a| if names { j!({"id": a.id, "name": a.n, "authorName": a.d}) } else { j!(a.id) }).collect::<Vec<_>>();
        let mut o = j!({"app": "Phoenix VR", "kind": "avatars", "sections": self.secs.iter().filter(|x| secs.contains(&x.id)).map(|x| j!({"name": x.n, "avatars": of(&x.id)})).collect::<Vec<_>>()}); if loose { o["avatars"] = j!(of("")); } o
    }
    fn csv(&self) -> String { let q = |t: &str| { let t = if t.starts_with(['=', '+', '-', '@']) { format!("'{t}") } else { t.to_string() }; format!("\"{}\"", t.replace('"', "\"\"")) }; let mut o = String::from("\u{feff}Avatar ID,Name,Author,Section\r\n"); for a in &self.list { o += &format!("{},{},{},{}\r\n", a.id, q(&a.n), q(&a.d), q(self.secs.iter().find(|x| x.id == a.sec).map(|x| x.n.as_str()).unwrap_or(""))); } o }
    /// Different avatars with the same name, next to each other.
    fn twins(&self) -> Vec<&Ava> { let mut m: HashMap<String, Vec<&Ava>> = HashMap::new(); for a in self.list.iter().filter(|a| !a.n.is_empty()) { m.entry(a.n.to_lowercase()).or_default().push(a); } let mut v: Vec<_> = m.into_iter().filter(|x| x.1.len() > 1).collect(); v.sort_by(|a, b| a.0.cmp(&b.0)); v.into_iter().flat_map(|x| x.1).collect() }
    /// The lists that come from here instead of from VRChat.
    fn local(k: &str) -> bool { k.starts_with("lib") || ["gone", "twins", "watch", "star_users", "star_worlds"].contains(&k) }
    fn pick(&self, key: &str) -> Vec<&Ava> { match key { "lib" => self.list.iter().rev().collect(), "gone" => self.list.iter().filter(|a| a.gone).collect(), "twins" => self.twins(), "watch" => self.list.iter().filter(|a| !a.why.is_empty()).collect(), k => { let k = k.strip_prefix("lib:").unwrap_or("?"); self.list.iter().rev().filter(|a| a.sec == k).collect() } } }
}
/// One line of a spreadsheet file.
fn cells(l: &str, sep: char) -> Vec<String> { let (mut v, mut o, mut q) = (vec![], String::new(), false); let mut c = l.chars().peekable(); while let Some(x) = c.next() { match x { '"' if q && c.peek() == Some(&'"') => { o.push('"'); c.next(); } '"' => q = !q, x if x == sep && !q => v.push(std::mem::take(&mut o)), x => o.push(x) } } v.push(o); v.into_iter().map(|x| x.trim().to_string()).collect() }

#[derive(Default)]
struct List { rows: Vec<Value>, at: Option<Instant>, err: String, more: bool }
#[derive(Default)]
pub struct State { /// "" signed out, busy, code (VRChat wants one), on, or away (signed in, but no connection).
    phase: &'static str, msg: String, kinds: Vec<String>, me: Value, all: Vec<Value>, keys: Vec<String>, find: String, page: usize, seen: Option<Instant>, todo: VecDeque<Value>, lists: HashMap<String, List>, loading: String, said: (u64, String), says: String, made: String, lib: Lib, dirty: bool, names: HashMap<String, (String, u64)>, /// Pictures of people that came without one, and the day they were looked up.
    faces: HashMap<String, (String, u64)>, /// Avatars still to look up, and how many there were.
    job: (Vec<String>, usize), /// How many of them VRChat gave no clear answer about.
    miss: usize, /// The library was read from the disk.
    ready: bool, /// Counts posts that went out, so the page knows when to clear what was written.
    posted: u32, /// Whether VRChat writes its log: the name of the file, and how many seconds ago it last did.
    log: Option<(String, u64)>, /// On a headset: the world out of the log, and what is missing to read it.
    spot: (String, String) }
/// Lists that name people without their picture.
fn bare_faces(k: &str) -> bool { k == "here" || k == "invites" || k.starts_with("users:") }
fn who(r: &Value) -> &str { r["who"].as_str().or(r["id"].as_str()).unwrap_or("") }
/// The picture of somebody, when it is already known from anywhere. Empty when they have none.
fn face<'a>(t: &'a State, i: &str) -> Option<&'a str> {
    if i.is_empty() { return None; } if t.me["id"] == i { return t.me["img"].as_str(); }
    ["friends", "offline"].iter().filter_map(|k| t.lists.get(*k)).flat_map(|l| &l.rows).find(|r| r["id"] == i).and_then(|r| r["img"].as_str()).filter(|u| !u.is_empty()).or_else(|| t.faces.get(i).map(|x| x.0.as_str()))
}
/// The next person on the page whose picture has to be asked for, from the top.
fn faceless(t: &State) -> Option<String> {
    let k = t.keys.last().filter(|k| bare_faces(k))?; let find = t.find.to_lowercase(); let rows = || t.lists.get(k).into_iter().flat_map(|l| &l.rows).filter(|r| find.is_empty() || ["n", "d", "id"].iter().any(|k| r[*k].as_str().is_some_and(|x| x.to_lowercase().contains(&find)))); let last = rows().count().saturating_sub(1) / PAGE;
    rows().skip(t.page.min(last) * PAGE).take(PAGE).filter(|r| r["img"].as_str().unwrap_or("").is_empty()).filter_map(|r| person_id(who(r))).find(|i| face(t, i).is_none())
}
fn today() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86400).unwrap_or(0) }
fn open(t: &State) -> bool { t.seen.is_some_and(|x| x.elapsed() < Duration::from_secs(8)) }
impl State {
    fn toast(&mut self, t: impl Into<String>) { self.said = (self.said.0 + 1, t.into()); }
    /// How many people fit in a world, once VRChat has said it.
    pub fn room(&self, w: &str) -> Option<u64> { self.names.get(w.split(':').next()?).map(|x| x.1).filter(|n| *n > 0) }
}
pub fn json(t: &State, _: &Cfg) -> Value {
    let mut o = j!({"phase": t.phase, "msg": t.msg, "says": t.says}); if !open(t) { return o; }
    let find = t.find.to_lowercase(); let mut out = serde_json::Map::new(); let mut later: Vec<String> = vec![]; let mut next = vec![];
    for k in &t.keys {
        let l = t.lists.get(k); let own = Lib::local(k); let main = t.keys.last() == Some(k); let size = if main { PAGE } else if k == "friends" || k == "invites" { 0 } else { 200 }; let ahead = if main { PAGE } else { 0 }; let find = if main { find.as_str() } else { "" }; let has = |x: &str| x.to_lowercase().contains(find);
        // Only what is on the page is made into something the window can read.
        let cut = |total: usize| if main { t.page.min(total.saturating_sub(1) / PAGE) * size } else { 0 };
        let (all, total, from, rows, soon): (usize, usize, usize, Vec<Value>, Vec<String>) = if own && !k.starts_with("star_") { let a = t.lib.pick(k); let n = a.len(); let a: Vec<&Ava> = a.into_iter().filter(|a| find.is_empty() || has(&a.n) || has(&a.d) || has(&a.id)).collect(); let f = cut(a.len()); (n, a.len(), f, a.iter().skip(f).take(size).map(|a| a.row()).collect(), a.iter().skip(f + size).take(ahead).map(|a| a.img.clone()).collect()) }
            else { let a: &[Value] = match k.as_str() { "star_users" => &t.lib.users, "star_worlds" => &t.lib.worlds, _ => l.map(|l| l.rows.as_slice()).unwrap_or(&[]) }; let n = a.len(); let a: Vec<&Value> = a.iter().filter(|r| find.is_empty() || ["n", "d", "id"].iter().any(|k| r[*k].as_str().is_some_and(has))).collect(); let f = cut(a.len()); (n, a.len(), f, a.iter().skip(f).take(size).map(|r| (*r).clone()).collect(), a.iter().skip(f + size).take(ahead).filter_map(|r| r["img"].as_str().map(String::from)).collect()) }; later.extend(soon);
        let rows: Vec<Value> = rows.into_iter().map(|mut r| { if bare_faces(k) && r["img"].as_str().unwrap_or("").is_empty() { if let Some(u) = face(t, who(&r)) { r["img"] = j!(u); } } pic(&mut r, &mut next); if let Some(o) = r.as_object_mut() { o.remove("img"); o.remove("alt"); } if let Some((n, _)) = r["loc"].as_str().and_then(|x| t.names.get(x.split(':').next().unwrap_or(""))) { r["in"] = j!(n); } r }).collect();
        out.insert(k.clone(), j!({"rows": rows, "total": total, "all": all, "page": from / size.max(1), "pages": total.div_ceil(size.max(1)), "ready": if own { t.ready } else { l.is_some_and(|l| l.at.is_some()) }, "busy": t.loading == *k, "err": l.map(|l| l.err.as_str()).unwrap_or(""), "more": l.is_some_and(|l| l.more)}));
    }
    let ids = |l: &[Value]| l.iter().map(|x| x["id"].clone()).collect::<Vec<_>>(); let mut me = t.me.clone(); pic(&mut me, &mut next); for u in later { pic(&mut j!({"img": u}), &mut next); } line_up(next);
    let more = j!({"world": t.spot.0, "needs": t.spot.1, "log": t.log.as_ref().map(|x| j!([x.0, x.1])), "posted": t.posted, "kinds": t.kinds, "me": me, "all": t.all, "lists": out, "said": [t.said.0, t.said.1], "made": t.made, "watch": t.lib.watch, "users": ids(&t.lib.users), "worlds": ids(&t.lib.worlds), "job": [t.job.1 - t.job.0.len().min(t.job.1), t.job.1],
        "count": t.lib.list.len(), "loose": t.lib.list.iter().filter(|a| a.sec.is_empty()).count(), "secs": t.lib.secs.iter().map(|x| j!({"id": x.id, "n": x.n, "c": t.lib.list.iter().filter(|a| a.sec == x.id).count()})).collect::<Vec<_>>()});
    if let (Some(a), Value::Object(b)) = (o.as_object_mut(), more) { a.extend(b); } o
}
/// view{keys,find,page} says what is on screen. Everything else waits in line for the thread that talks to VRChat.
pub fn command(sh: &Shared, what: &str, v: &Value) {
    let mut l = sh.live.lock().unwrap(); let t = &mut l.x.vrc;
    if what == "view" { let was = (t.keys.clone(), t.page, open(t)); t.keys = v["keys"].as_array().into_iter().flatten().filter_map(|k| k.as_str()).map(|k| words(k, 400)).take(4).collect(); t.find = tidy(v["find"].as_str().unwrap_or(""), 60); t.page = v["page"].as_u64().unwrap_or(0).min(1000) as usize; t.seen = Some(Instant::now()); if was != (t.keys.clone(), t.page, true) { CAME.store(true, std::sync::atomic::Ordering::SeqCst); } return; }
    // What only changes something here happens right away, so it cannot get lost behind a slow answer.
    if let Some(m) = edit(t, what, v) { if !m.is_empty() { t.toast(m); } return; }
    if t.todo.len() < 200 { let mut v = v.clone(); v["do"] = j!(what); t.todo.push_back(v); } else { t.toast("That was a lot at once. Try again in a moment."); }
}
fn many(n: usize) -> String { if n == 1 { "1 avatar".into() } else { format!("{n} avatars") } }
fn took(l: &Lib, n: usize) -> String { let mut m = if n == 0 { "No new avatars in there.".to_string() } else { format!("{} added.", many(n)) }; if l.over > 0 { m += &format!(" {} did not fit, your library is full.", l.over); } m }
/// Changes to the library and the stars. None when it is something else.
fn edit(s: &mut State, what: &str, v: &Value) -> Option<String> {
    let t = |k: &str| v[k].as_str().unwrap_or("").to_string(); if !["lib_add", "lib_del", "lib_move", "lib_gone", "sec_new", "sec_name", "sec_del", "watch", "star"].contains(&what) || (what == "lib_add" && v["row"]["n"].as_str().unwrap_or("").is_empty()) { return None; }
    if !s.ready { return Some("Your library is still being read. Try again in a moment.".into()); }
    let known = |s: &State, i: &str| s.lists.values().flat_map(|l| &l.rows).find(|x| x["id"] == i && x["img"].is_string()).map(|x| x["img"].clone()); let i = v["row"]["id"].as_str().unwrap_or("").to_string(); let img = known(s, &i).unwrap_or(v["row"]["img"].clone()); s.dirty = true; let l = &mut s.lib;
    Some(match what {
        "lib_add" => { let mut r = v["row"].clone(); r["img"] = img; if l.add(&r, &t("sec")) { "Added to your library.".into() } else if l.list.iter().any(|a| a.id == i) { "It is already in your library.".into() } else { "Your library is full.".into() } }
        "lib_del" => { l.list.retain(|a| a.id != t("id")); String::new() }
        "lib_move" => { let to = if l.secs.iter().any(|x| x.id == t("sec")) { t("sec") } else { String::new() }; if let Some(a) = l.list.iter_mut().find(|a| a.id == t("id")) { a.sec = to; } String::new() }
        "lib_gone" => { let n = l.list.len(); l.list.retain(|a| !a.gone); format!("{} removed.", many(n - l.list.len())) }
        "sec_new" => { l.section(&t("n")); String::new() } "sec_name" => { let n = tidy(&t("n"), 40); if let Some(x) = l.secs.iter_mut().find(|x| x.id == t("id")).filter(|_| !n.is_empty()) { x.n = n; } String::new() }
        "sec_del" => { l.secs.retain(|x| x.id != t("id")); l.fix(); "Section removed. Its avatars are still in your library.".into() } "watch" => { l.watch = words(&t("text"), 4000); l.mark(); String::new() }
        _ => { let (world, r) = (t("kind") == "world", &v["row"]); if i.is_empty() || r.to_string().len() > 4000 { return Some(String::new()); } let a = if world { &mut l.worlds } else { &mut l.users };
            if let Some(p) = a.iter().position(|x| x["id"] == i.as_str()) { a.remove(p); "Star removed.".into() } else if a.len() >= STARS { "You have as many stars as fit here.".into() } else { a.insert(0, j!({"id": i, "n": self::s(r, "n"), "d": if world { self::s(r, "d") } else { String::new() }, "img": img, "cap": r["cap"]})); "Starred.".into() } }
    })
}

// Pictures. The window asks for them by number and only gets ones that are here already.
enum Pic { Wait, Bad(Instant), Ready(Arc<Vec<u8>>) }
/// `line` is made anew with every look at the page: top of the page first, and nothing from pages that were left.
#[derive(Default)]
struct Pics { all: HashMap<u64, Pic>, line: VecDeque<(u64, String)>, order: VecDeque<u64>, cookie: String }
static PICS: Mutex<Option<Pics>> = Mutex::new(None);
fn pics<T>(f: impl FnOnce(&mut Pics) -> T) -> T { f(PICS.lock().unwrap().get_or_insert_with(Pics::default)) }
fn host(u: &str) -> &str { u.strip_prefix("https://").and_then(|r| r.split(['/', '?', '#']).next()).unwrap_or("") }
/// Only from VRChat itself, so a search site cannot see who looks at what.
fn theirs(u: &str) -> bool { let h = host(u); ["vrchat.cloud", "vrchat.com"].iter().any(|d| h.strip_suffix(d).is_some_and(|r| r.is_empty() || r.ends_with('.')) && h.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')) }
/// With the pass only pictures are asked for, whatever address a search site or a list came with.
fn image(u: &str) -> bool { let r = u.strip_prefix("https://api.vrchat.cloud").unwrap_or(""); (r.starts_with("/api/1/image/") || r.starts_with("/api/1/file/")) && !r.contains("..") && !r.contains(['%', '\\', '?', '#']) }
/// The small version of a picture that is only known in full size.
fn small(u: &str) -> String { u.strip_prefix("https://api.vrchat.cloud/api/1/file/").and_then(|r| r.strip_suffix("/file")).filter(|r| r.split('/').count() == 2).map(|r| format!("https://api.vrchat.cloud/api/1/image/{r}/256")).unwrap_or_else(|| u.into()) }
/// A picture for a row: where it is, or that it is on its way.
/// On a headset the window takes them from the disk, under a name that leads nowhere on the internet.
const PLACE: &str = if cfg!(feature = "quest") { "https://vrcpic.invalid/" } else { "vrcpic/" };
fn pic(r: &mut Value, next: &mut Vec<(u64, String)>) {
    let ways: Vec<(u64, String)> = ["img", "alt"].iter().filter_map(|k| r[*k].as_str()).filter(|u| !u.is_empty()).map(small).filter(|u| theirs(u) && (host(u) != "api.vrchat.cloud" || image(u))).map(|u| { let mut h = std::collections::hash_map::DefaultHasher::new(); u.hash(&mut h); (h.finish(), u) }).collect();
    pics(|p| for (k, u) in ways { match p.all.get(&k) { Some(Pic::Bad(t)) if t.elapsed() < Duration::from_secs(90) => continue, Some(Pic::Ready(_)) => r["pic"] = j!(format!("{PLACE}{k:016x}")), Some(Pic::Wait) => r["pw"] = j!(true), _ => { next.push((k, u)); r["pw"] = j!(true); } } break; });
}
fn line_up(next: Vec<(u64, String)>) { let mut had = HashSet::new(); let v = next.into_iter().filter(|x| had.insert(x.0)).collect(); pics(|p| p.line = v); }
/// A picture came in since the window was last told.
static CAME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn came() -> bool { CAME.swap(false, std::sync::atomic::Ordering::SeqCst) }
/// Pictures stay on this PC for a while, so they are there at once the next time.
fn shelf() -> std::path::PathBuf { crate::log::dir().join("vrcpics") }
fn dust() { let mut v: Vec<_> = std::fs::read_dir(shelf()).into_iter().flatten().flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect(); v.sort_by(|a, b| b.0.cmp(&a.0)); for (i, (t, p)) in v.into_iter().enumerate() { if i >= 2000 || t.elapsed().is_ok_and(|d| d.as_secs() > 30 * 86400) { let _ = std::fs::remove_file(p); } } }
#[cfg_attr(feature = "quest", allow(dead_code))]
pub fn picture(path: &str) -> Option<(&'static str, Vec<u8>)> { let k = u64::from_str_radix(path.strip_prefix("/vrcpic/")?, 16).ok()?; pics(|p| if let Some(Pic::Ready(b)) = p.all.get(&k) { Some((kind(b)?, b.to_vec())) } else { None }) }
fn kind(b: &[u8]) -> Option<&'static str> { if b.starts_with(b"\x89PNG") { Some("image/png") } else if b.starts_with(&[0xff, 0xd8]) { Some("image/jpeg") } else if b.len() > 12 && &b[8..12] == b"WEBP" { Some("image/webp") } else if b.starts_with(b"GIF8") { Some("image/gif") } else { None } }
/// VRChat's own server knows the person by the pass. Whoever it sends on to does not get to see it.
/// Every reason once in the log, without saying whose picture it was.
fn missed(u: &str, why: &str) { static SAID: Mutex<Vec<String>> = Mutex::new(vec![]); let t = format!("VRChat: a picture from {} did not load: {why}", host(u)); let mut s = SAID.lock().unwrap(); if s.len() < 20 && !s.contains(&t) { crate::log::write(&t); s.push(t); } }
fn fetch(u: &str, cookie: &str) -> Option<Vec<u8>> {
    let mut u = u.to_string();
    for _ in 0..4 {
        if !theirs(&u) { return None; } let mut r = kept().get(&u); if host(&u) == "api.vrchat.cloud" { if !image(&u) { return None; } if !cookie.is_empty() { r = r.set("Cookie", cookie); } }
        let r = match r.call() { Ok(r) => r, Err(ureq::Error::Status(429, r)) => { pause(r.header("Retry-After").and_then(|x| x.parse().ok()).unwrap_or(120).clamp(30, 3600)); return None; } Err(e) => { missed(&u, &match e { ureq::Error::Status(c, _) => c.to_string(), _ => "no answer".into() }); return None; } }; if (300..400).contains(&r.status()) { u = r.header("location")?.to_string(); continue; }
        let mut b = vec![]; r.into_reader().take((4 << 20) + 1).read_to_end(&mut b).ok()?; if b.len() > 4 << 20 || kind(&b).is_none() { missed(&u, "not a picture"); return None; } return Some(b);
    }
    None
}
fn painter() { loop {
    if BREAK.lock().unwrap().is_some_and(|t| Instant::now() < t) { std::thread::sleep(Duration::from_millis(300)); continue; }
    let Some((k, u, c)) = pics(|p| loop { let (k, u) = p.line.pop_front()?; if matches!(p.all.get(&k), None | Some(Pic::Bad(_))) { if p.all.insert(k, Pic::Wait).is_none() { p.order.push_back(k); } while p.order.len() > 600 { if let Some(o) = p.order.pop_front() { p.all.remove(&o); } } break Some((k, u, p.cookie.clone())); } }) else { std::thread::sleep(Duration::from_millis(40)); continue };
    let f = shelf().join(format!("{k:016x}")); let b = std::fs::read(&f).ok().filter(|b| kind(b).is_some()).or_else(|| { let b = fetch(&u, &c)?; let t = f.with_extension("tmp"); let _ = std::fs::create_dir_all(shelf()); let kept = std::fs::write(&t, &b).and_then(|_| std::fs::rename(&t, &f)).is_ok(); (kept || !cfg!(feature = "quest")).then_some(b) }).map(|b| if cfg!(feature = "quest") { vec![] } else { b });
    pics(|p| if let Some(x) = p.all.get_mut(&k) { *x = b.map(|b| Pic::Ready(Arc::new(b))).unwrap_or(Pic::Bad(Instant::now())); }); CAME.store(true, std::sync::atomic::Ordering::SeqCst);
} }

/// The status text with the song in it. A long one loses the artist first, then its end.
fn fill(t: &str, title: &str, artist: &str) -> String {
    let make = |a: &str| { let song = if a.is_empty() { title.to_string() } else { format!("{title} - {a}") }; tidy(&t.replace("{song}", &song).replace("{title}", title).replace("{artist}", a), 200).trim_matches(|c: char| c == '-' || c == ' ').to_string() };
    let a = make(artist); if a.chars().count() <= LONG { return a; } let b = make(""); if b.chars().count() <= LONG { return b; } let mut c: String = b.chars().take(LONG - 1).collect(); c.truncate(c.trim_end().len()); c + "…"
}
/// Text and status that should be on the profile now.
fn wanted(c: &Cfg, own: &Own, song: Option<(&str, &str)>, away: bool) -> (String, String) {
    let text = if !c.sync { own.text.clone() } else { match song { Some((t, a)) => fill(&c.say, t, a), None if !c.none.is_empty() => c.none.clone(), None => own.text.clone() } };
    (text, if c.busy && away { "busy".into() } else { own.status.clone() })
}
fn mine(v: &Value) -> Value { let mut m = person(v); m["bio"] = j!(words(v["bio"].as_str().unwrap_or(""), 512)); m["pro"] = j!(s(v, "pronouns")); m["links"] = j!(v["bioLinks"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).collect::<Vec<_>>()); m }
/// For giving the status back on the way out. Once the app is leaving, nothing else is written to the profile.
static LAST: Mutex<Option<Api>> = Mutex::new(None);
static GATE: Mutex<()> = Mutex::new(());
static LEAVING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn leaving() -> bool { LEAVING.load(std::sync::atomic::Ordering::SeqCst) }
/// Saves the library, then puts the person's own status back. Never takes longer than a few seconds.
pub fn bye(sh: &Shared) {
    LEAVING.store(true, std::sync::atomic::Ordering::SeqCst); let l = Work::live(sh, |s| if std::mem::take(&mut s.dirty) { Some(s.lib.clone()) } else { None }); if let Some(l) = l { l.save(); }
    let (tx, rx) = std::sync::mpsc::channel(); std::thread::spawn(move || { let _one = GATE.lock().unwrap(); if let Some(a) = LAST.lock().unwrap().take() { if !restore(&a) { crate::log::write("VRChat: your own status could not be put back"); } } let _ = tx.send(()); }); let _ = rx.recv_timeout(Duration::from_millis(3500));
}
fn restore(a: &Api) -> bool {
    let Some(o) = &a.pass.own else { return true }; let ask = |how: &str, path: &str| agent().request(how, &format!("{}{path}", base())).timeout(Duration::from_millis(1700)).set("Cookie", &a.cookie());
    let Some(v) = ask("GET", "/auth/user").call().ok().and_then(|r| r.into_string().ok()).and_then(|t| serde_json::from_str::<Value>(&t).ok()).filter(|v| v["id"].is_string()) else { return false }; let mut b = j!({});
    // Something the person changed in VRChat meanwhile stays.
    if v["statusDescription"] == o.sent.as_str() && o.sent != o.text { b["statusDescription"] = j!(o.text); } if v["status"] == o.sent_st.as_str() && o.sent_st != o.status { b["status"] = j!(o.status); }
    b.as_object().is_some_and(|b| b.is_empty()) || ask("PUT", &format!("/users/{}", a.pass.id)).send_json(b).is_ok()
}

#[derive(Default)]
struct Work { /// Faces were looked up since they were last put on the disk.
    drawn: bool, api: Api, keys: Keys, sent: Option<(String, String)>, put: Option<Instant>, retry: Option<Instant>, note: String, /// Who was signed in before somebody started adding another account.
    prev: Option<Pass>, /// A status VRChat did not take.
    no: Option<(String, String)>, /// Signing out was tried, but the own status could not be put back.
    tried: bool, job_at: Option<Instant>, hold: Option<Instant> }
type Did = Result<String, Fail>;
impl Work {
    fn live<T>(sh: &Shared, f: impl FnOnce(&mut State) -> T) -> T { f(&mut sh.live.lock().unwrap().x.vrc) }
    fn phase(&self, sh: &Shared, p: &'static str, msg: &str) {
        let all: Vec<Value> = self.keys.all.iter().map(|x| j!({"id": x.id, "n": x.name, "on": x.id == self.api.pass.id && p != ""})).collect();
        Self::live(sh, |t| { if t.phase != p { crate::log::write(&format!("VRChat: {}", match p { "on" => "signed in", "busy" => "signing in", "code" => "asked for a code", "away" => "no connection", _ => "not signed in" })); } t.phase = p; t.msg = msg.into(); t.all = all; if p.is_empty() || p == "code" { t.me = Value::Null; t.lists.clear(); t.job = Default::default(); } });
        pics(|x| x.cookie = if p == "on" { self.api.cookie() } else { String::new() });
    }
    /// VRChat forgot us: the pass goes, the name stays so it is easy to come back.
    fn out(&mut self, sh: &Shared, msg: &str) { let i = std::mem::take(&mut self.api.pass).id; self.retry = None; self.prev = None; if let Some(x) = self.keys.all.iter_mut().find(|x| x.id == i) { x.auth.clear(); } self.keys.on.clear(); self.keys.save(); self.sent = None; *LAST.lock().unwrap() = None; self.phase(sh, "", msg); }
    fn enter(&mut self, sh: &Shared, v: &Value) {
        let (i, n) = (first(v, &["id"]), s(v, "displayName")); self.api.pass.id = i.clone(); self.api.pass.name = n; if self.api.pass.own.is_none() { self.api.pass.own = self.keys.all.iter().find(|x| x.id == i).and_then(|x| x.own.clone()); }
        self.keys.put(&self.api.pass); self.sent = None; self.prev = None; self.tried = false; let mut m = mine(v); if let Some(o) = &self.api.pass.own { if m["d"] == o.sent.as_str() { m["d"] = j!(o.text); } if m["st"] == o.sent_st.as_str() { m["st"] = j!(o.status); } } Self::live(sh, |t| { t.me = m; t.kinds.clear(); t.lists.clear(); }); self.phase(sh, "on", "");
    }
    /// Who are we? Also finds out whether a kept pass still works.
    fn hello(&mut self, sh: &Shared) {
        self.retry = None; match self.api.get("/auth/user") {
            Ok(v) if v["id"].is_string() => self.enter(sh, &v), Ok(v) if !v["requiresTwoFactorAuth"].is_array() => { self.retry = Some(Instant::now() + Duration::from_secs(60)); self.phase(sh, "away", "VRChat gave no answer that makes sense. It is tried again in a minute."); } Ok(_) | Err(Fail::Out) => self.out(sh, "VRChat signed you out. Sign in again."), Err(e) => { self.retry = Some(Instant::now() + Duration::from_secs(if let Fail::Slow(n) = e { n } else { 60 })); self.phase(sh, "away", &e.say()); }
        }
    }
    /// Signing in did not work out. Whoever was there before is there again.
    fn back(&mut self, sh: &Shared, msg: &str) { self.retry = None; match self.prev.take() { Some(p) => { self.api.pass = p; self.hello(sh); if !msg.is_empty() { Self::live(sh, |t| t.msg = msg.into()); } } None => { self.api.pass = Pass::default(); self.phase(sh, "", msg); } } }
    fn login(&mut self, sh: &Shared, user: &str, pass: &str) {
        if user.trim().is_empty() || pass.is_empty() { return; } self.retry = None; if !self.api.pass.id.is_empty() && !self.api.pass.auth.is_empty() { self.prev = Some(self.api.pass.clone()); } *LAST.lock().unwrap() = None; self.phase(sh, "busy", "");
        // A device VRChat knows from before does not need another code.
        let two = self.keys.all.iter().find(|x| x.name.eq_ignore_ascii_case(user.trim())).map(|x| x.two.clone()).unwrap_or_default(); self.api = Api { pass: Pass { two, ..Default::default() }, wait: self.api.wait, last: self.api.last };
        let basic = format!("Basic {}", B64.encode(format!("{}:{}", enc(user.trim()), enc(pass))));
        match self.api.ask("GET", "/auth/user", None, Some(&basic)) {
            Ok(v) if v["id"].is_string() => self.enter(sh, &v),
            Ok(v) if v["requiresTwoFactorAuth"].is_array() => { let k: Vec<String> = v["requiresTwoFactorAuth"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(|x| x.to_lowercase()).collect(); let mail = k.iter().any(|x| x == "emailotp"); self.phase(sh, "code", ""); Self::live(sh, |t| t.kinds = if mail { vec!["email".into()] } else { vec!["totp".into(), "otp".into()] }); }
            Ok(_) => self.back(sh, "VRChat gave no answer that makes sense. Try again later."),
            Err(Fail::Status(401, m)) => self.back(sh, &if m.to_lowercase().contains("invalid") || m.is_empty() || m.contains("Missing") { "That name or password is not right.".to_string() } else { format!("VRChat said: {m}") }), Err(e) => self.back(sh, &e.say()),
        }
    }
    fn code(&mut self, sh: &Shared, kind: &str, code: &str) {
        let c: String = code.chars().filter(|c| c.is_ascii_alphanumeric()).take(12).collect(); if c.is_empty() || self.api.pass.auth.is_empty() { return; } let (path, c) = match kind { "email" => ("emailotp", c), "otp" => ("otp", if c.len() == 8 { format!("{}-{}", &c[..4], &c[4..]) } else { c }), _ => ("totp", c) };
        match self.api.ask("POST", &format!("/auth/twofactorauth/{path}/verify"), Some(j!({"code": c})), Some("")) { Ok(v) if v["verified"] != false => self.hello(sh), Ok(_) | Err(Fail::Status(400 | 401, _)) => Self::live(sh, |t| t.msg = "That code did not work. Try a new one.".into()), Err(e) => { let m = e.say(); Self::live(sh, |t| t.msg = m) } }
    }
    fn act(&mut self, sh: &Shared, v: &Value) {
        let t = |k: &str| v[k].as_str().unwrap_or("").to_string(); let what = t("do");
        match what.as_str() {
            "login" => { self.give_back(); self.login(sh, &t("user"), &t("pass")); return; } "code" => { self.code(sh, &t("kind"), &t("code")); return; } "cancel" => { self.back(sh, ""); return; }
            "logout" => { self.give_back(); if self.api.pass.own.is_some() && !self.tried { self.tried = true; Self::live(sh, |s| s.toast("Your own status text could not be put back yet. Try again in a moment, or press Sign out once more to leave it.")); return; } if self.api.send("PUT", "/logout", None).is_err() { Self::live(sh, |s| s.toast("Signed out here. VRChat could not be told about it.")); } let i = self.api.pass.id.clone(); self.keys.all.retain(|x| x.id != i); self.out(sh, ""); pics(|p| { p.all.clear(); p.order.clear(); p.line.clear(); }); let _ = std::fs::remove_dir_all(shelf()); self.drawn = false; Self::live(sh, |s| s.faces.clear()); return; }
            "switch" => { if let Some(p) = self.keys.all.iter().find(|x| x.id == t("id")).cloned() { self.give_back(); self.retry = None; self.prev = None; self.sent = None; *LAST.lock().unwrap() = None; if p.auth.is_empty() { self.api.pass = Pass::default(); self.phase(sh, "", &format!("Sign in to {} once more.", p.name)); } else { self.api = Api { pass: p, wait: self.api.wait, last: self.api.last }; self.phase(sh, "busy", ""); self.hello(sh); } } return; }
            "forget" => { if t("id") != self.api.pass.id { self.keys.all.retain(|x| x.id != t("id")); self.keys.save(); let (p, m) = Self::live(sh, |s| (s.phase, s.msg.clone())); self.phase(sh, p, &m); } return; }
            "retry" => { self.hello(sh); return; }
            "again" => { Self::live(sh, |s| { s.lists.remove(&t("key")); }); return; }
            "more" => { self.load(sh, &t("key"), true); return; }
            _ => {}
        }
        if let Some(m) = self.library(sh, &what, v) { if !m.is_empty() { Self::live(sh, |s| s.toast(m)); } return; }
        if Self::live(sh, |s| s.phase) != "on" { Self::live(sh, |s| s.toast("Sign in to VRChat first.")); return; }
        match self.online(sh, &what, v) { Ok(m) => if !m.is_empty() { Self::live(sh, |s| s.toast(m)); }, Err(Fail::Out) => self.out(sh, "VRChat signed you out. Sign in again."), Err(e) => { let m = if matches!(e, Fail::Status(403, _)) && what.starts_with("g_") { "Your role in this group does not allow that.".into() } else { e.say() }; Self::live(sh, |s| s.toast(m)); } }
    }
    /// Things that only happen on this device. None when it was something else.
    fn library(&mut self, sh: &Shared, what: &str, v: &Value) -> Option<String> {
        let t = |k: &str| v[k].as_str().unwrap_or("").to_string(); 
        Some(match what {
            "lib_add" => { let Some(i) = id(v["row"]["id"].as_str().unwrap_or(&t("id")), "avtr_") else { return Some("That is not an avatar ID. It starts with avtr_.".into()) }; let mut r = j!({"id": i, "n": "Name not known"});
                if Self::live(sh, |s| s.phase) == "on" { match self.api.get(&format!("/avatars/{i}")) { Ok(x) => r = avatar(&x), Err(Fail::Status(404, _)) => return Some("VRChat does not know that avatar, or it is private.".into()), Err(_) => {} } } Self::live(sh, |s| edit(s, "lib_add", &j!({"row": r, "sec": t("sec")}))).unwrap_or_default() }
            "import" => { let x = t("text"); if x.len() > 8 << 20 { return Some("That is too much at once.".into()); } bring(sh, &x, &t("sec")) }
            // The file windows wait for the person, so they get a thread of their own.
            #[cfg(feature = "quest")] "import_file" => { crate::quest::act(j!({"act": "open_file"})); String::new() }
            #[cfg(not(feature = "quest"))] "import_file" => { let sh = sh.clone(); std::thread::spawn(move || { let Some(p) = crate::shell::pick::open("Avatar lists", "*.json;*.csv;*.txt") else { return }; let m = match std::fs::metadata(&p).ok().filter(|m| m.len() < 16 << 20).and_then(|_| std::fs::read(&p).ok()) { Some(b) => bring(&sh, &String::from_utf8_lossy(&b), ""), None => "That file could not be read.".into() }; Self::live(&sh, |s| s.toast(m)); }); String::new() }
            "pack" => { let secs: Vec<String> = v["secs"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect(); let o = Self::live(sh, |s| s.lib.pack(&secs, v["loose"] == true, v["names"] != false)); #[cfg(feature = "quest")] { hand_over("Avatar pack.json", &serde_json::to_vec_pretty(&o).unwrap_or_default()) } #[cfg(not(feature = "quest"))] { let sh = sh.clone(); std::thread::spawn(move || { let Some(p) = crate::shell::pick::save("Avatar pack.json", "Avatar pack", "*.json") else { return }; let ok = std::fs::write(&p, serde_json::to_vec_pretty(&o).unwrap_or_default()).is_ok(); Self::live(&sh, |s| s.toast(if ok { "Pack saved. Send the file to a friend." } else { "The file could not be written." })); }); String::new() } }
            #[cfg(feature = "quest")] "csv" => { let t = Self::live(sh, |s| s.lib.csv()); hand_over("Phoenix VR avatars.csv", t.as_ref()) }
            #[cfg(not(feature = "quest"))] "csv" => { let d = crate::log::dir().join("exports"); let p = d.join(format!("Phoenix VR avatars {}.csv", crate::win::stamp().replace(':', "-"))); let t = Self::live(sh, |s| s.lib.csv()); if std::fs::create_dir_all(&d).is_ok() && std::fs::write(&p, t).is_ok() { crate::trips::show_file(&p); "Exported. The folder with the file is open.".into() } else { "The file could not be written.".into() } }
            "open" => { let u = match t("kind").as_str() { "user" => person_id(&t("id")).map(|i| format!("user/{i}")), "world" => id(&t("id"), "wrld_").map(|i| format!("world/{i}")), "avatar" => id(&t("id"), "avtr_").map(|i| format!("avatar/{i}")), "group" => id(&t("id"), "grp_").map(|i| format!("group/{i}")), "room" => place(&t("id")).and_then(|p| p.split_once(':').map(|(w, i)| format!("launch?worldId={w}&instanceId={}", enc(i)))), _ => None }; if let Some(u) = u { std::thread::spawn(move || crate::win::open(&format!("https://vrchat.com/home/{u}"))); } String::new() }
            _ => return None,
        })
    }
    fn online(&mut self, sh: &Shared, what: &str, v: &Value) -> Did {
        let t = |k: &str| v[k].as_str().unwrap_or("").to_string(); let no = || Fail::Status(400, "that is not a valid ID".into()); let me = self.api.pass.id.clone(); let again = |k: String| Self::live(sh, |s| { if let Some(l) = s.lists.get_mut(&k) { l.at = None; } });
        Ok(match what {
            "profile" => {
                let mut b = j!({}); if v["bio"].is_string() { b["bio"] = j!(words(&t("bio"), 512)); } if v["pro"].is_string() { b["pronouns"] = j!(tidy(&t("pro"), 32)); } if let Some(a) = v["links"].as_array() { b["bioLinks"] = j!(a.iter().filter_map(|x| x.as_str()).map(|x| x.trim()).filter(|x| x.starts_with("https://") || x.starts_with("http://")).take(3).collect::<Vec<_>>()); }
                let on = self.api.pass.own.is_some(); let st = t("st"); let st = if ["active", "join me", "ask me", "busy"].contains(&st.as_str()) { st } else { "active".into() }; let text = tidy(&t("d"), LONG);
                // While the status follows the music, a new text of one's own is what comes back afterwards.
                if let Some(o) = &mut self.api.pass.own { o.text = text.clone(); o.status = st.clone(); self.sent = None; self.put = None; } if !on { b["statusDescription"] = j!(text); b["status"] = j!(st); }
                let r = self.api.send("PUT", &format!("/users/{me}"), Some(b))?; self.keys.put(&self.api.pass); let mut m = mine(&r); if on { m["d"] = j!(text); m["st"] = j!(st); } if r["id"].is_string() { Self::live(sh, |s| s.me = m); } "Your VRChat profile is saved.".into()
            }
            "friend" => { self.api.send("POST", &format!("/user/{}/friendRequest", person_id(&t("id")).ok_or_else(no)?), None)?; "Friend request sent.".into() }
            "unfriend" => { let i = person_id(&t("id")).ok_or_else(no)?; self.api.send("DELETE", &format!("/auth/user/friends/{i}"), None)?; Self::live(sh, |s| for k in ["friends", "offline"] { if let Some(l) = s.lists.get_mut(k) { l.rows.retain(|r| r["id"] != i.as_str()); } }); again(format!("user:{i}")); "Removed from your friends.".into() }
            "invite" => { let p = place(&t("id")).ok_or_else(no)?; self.api.send("POST", &format!("/invite/myself/to/{p}"), None)?; "An invite is waiting for you in VRChat.".into() }
            // With VRChat open it gets an invite to accept there. Without it, VRChat starts in that room.
            "join" => { let p = place(&t("id")).ok_or_else(no)?; if cfg!(feature = "quest") || sh.live.lock().unwrap().vrchat { match self.api.send("POST", &format!("/invite/myself/to/{p}"), None) { Ok(_) => "Accept the invite in VRChat to go there.".into(), Err(Fail::Status(403 | 404, _)) => "VRChat did not let you into that room. It may be closed or full.".into(), Err(e) => return Err(e) } } else { std::thread::spawn(move || crate::win::open(&format!("vrchat://launch?ref=phoenixvr&id={p}"))); "Starting VRChat in that room.".into() } }
            "ask" => { self.api.send("POST", &format!("/requestInvite/{}", person_id(&t("id")).ok_or_else(no)?), None)?; "Asked. They can send you an invite.".into() }
            "bring" => { let i = person_id(&t("id")).ok_or_else(no)?; let here = { let l = sh.live.lock().unwrap(); room(&l) }; let Some(p) = here else { return Ok("Enter a world in VRChat first.".into()) }; self.api.send("POST", &format!("/invite/{i}"), Some(j!({"instanceId": p})))?; if let Some(n) = note_id(&t("note")) { let _ = self.api.send("PUT", &format!("/auth/user/notifications/{n}/hide"), None); drop_note(sh, &n); } "Invite sent.".into() }
            "note" => { let i = note_id(&t("id")).ok_or_else(no)?; let yes = v["ok"] == true; self.api.send("PUT", &format!("/auth/user/notifications/{i}/{}", if yes { "accept" } else { "hide" }), None)?; drop_note(sh, &i); if yes { again("friends".into()); "You are friends now.".into() } else { String::new() } }
            "make" => {
                let w = id(&t("id"), "wrld_").ok_or_else(no)?; let (kind, plus) = match t("type").as_str() { "public" => ("public", false), "friends+" => ("hidden", false), "friends" => ("friends", false), "invite+" => ("private", true), _ => ("private", false) }; let r = t("region"); let r = if ["us", "use", "eu", "jp"].contains(&r.as_str()) { r } else { "us".into() };
                let mut b = j!({"worldId": w, "type": kind, "region": r, "canRequestInvite": plus}); if kind != "public" { b["ownerId"] = j!(me); } let o = self.api.send("POST", "/instances", Some(b))?; let p = place(&first(&o, &["location", "id"])).ok_or(Fail::Status(500, "the room could not be opened".into()))?; Self::live(sh, |s| s.made = p.clone());
                match self.api.send("POST", &format!("/invite/myself/to/{p}"), None) { Ok(_) => "Your room is ready. An invite is waiting in VRChat.".into(), Err(_) => "Your room is ready.".into() }
            }
            "wear" => { self.api.send("PUT", &format!("/avatars/{}/select", id(&t("id"), "avtr_").ok_or_else(no)?), None)?; "Switched. VRChat shows it the next time you change worlds.".into() }
            "import_favs" => { if !Self::live(sh, |s| s.ready) { return Ok("Your library is still being read. Try again in a moment.".into()); } Self::live(sh, |s| s.lib.over = 0); let mut n = 0; for page in 0..10 { let r = rows(&self.api.get(&format!("/avatars/favorites?n=100&offset={}", page * 100))?); n += Self::live(sh, |s| { s.dirty = true; let k = if r.is_empty() { String::new() } else { s.lib.section("VRChat favorites") }; r.iter().filter(|x| s.lib.add(x, &k)).count() }); if r.len() < 100 { break; } } if Self::live(sh, |s| s.lib.over) > 0 { format!("{n} new from your VRChat favorites. The rest did not fit, your library is full.") } else { format!("{n} new from your VRChat favorites.") } }
            "check" => { Self::live(sh, |s| { let v: Vec<String> = s.lib.list.iter().map(|a| a.id.clone()).collect(); s.miss = 0; s.job = (v.clone(), v.len()); }); self.job_at = None; String::new() } "check_stop" => { Self::live(sh, |s| s.job = Default::default()); String::new() }
            "print_del" => { self.api.send("DELETE", &format!("/prints/{}", id(&t("id"), "prnt_").ok_or_else(no)?), None)?; again("prints".into()); "Print deleted.".into() }
            "file_del" => { let i = id(&t("id"), "file_").ok_or_else(no)?; self.api.send("DELETE", &format!("/file/{i}"), None)?; again(t("key")); "Deleted from your VRChat account.".into() }
            g if g.starts_with("g_") => {
                let g = id(&t("g"), "grp_").ok_or_else(no)?; let u = || person_id(&t("id")).ok_or_else(no);
                let drop = |k: &str, i: &str| Self::live(sh, |s| if let Some(l) = s.lists.get_mut(&format!("{k}:{g}")) { l.rows.retain(|r| r["id"] != i); });
                let (said, keys): (&str, &[&str]) = match what {
                    "g_kick" => { self.api.send("DELETE", &format!("/groups/{g}/members/{}", u()?), None)?; drop("members", &u()?); ("Removed from the group.", &[]) } "g_ban" => { self.api.send("POST", &format!("/groups/{g}/bans"), Some(j!({"userId": u()?})))?; drop("members", &u()?); ("Banned from the group.", &["bans"]) } "g_unban" => { self.api.send("DELETE", &format!("/groups/{g}/bans/{}", u()?), None)?; drop("bans", &u()?); ("No longer banned.", &[]) }
                    "g_role" => { let r = self.api.send(if v["on"] == true { "PUT" } else { "DELETE" }, &format!("/groups/{g}/members/{}/roles/{}", u()?, id(&t("role"), "grol_").ok_or_else(no)?), None)?; let i = u()?; Self::live(sh, |s| if let Some(x) = s.lists.get_mut(&format!("members:{g}")).and_then(|l| l.rows.iter_mut().find(|x| x["id"] == i.as_str())) { if r.is_array() { x["roles"] = r; } else if let Some(a) = x["roles"].as_array_mut() { a.retain(|x| *x != t("role")); if v["on"] == true { a.push(j!(t("role"))); } } }); ("Role changed.", &[]) }
                    "g_answer" => { let yes = v["ok"] == true; self.api.send("PUT", &format!("/groups/{g}/requests/{}", u()?), Some(j!({"action": if yes { "accept" } else { "reject" }})))?; drop("requests", &u()?); (if yes { "Let in." } else { "Turned down." }, &["members"]) }
                    "g_post" => { let (a, b) = (tidy(&t("title"), 120), words(&t("text"), 2000)); if a.is_empty() || b.trim().is_empty() { return Ok("Write a title and a text first.".into()); } self.api.send("POST", &format!("/groups/{g}/posts"), Some(j!({"title": a, "text": b, "visibility": "group", "sendNotification": v["ring"] == true})))?; Self::live(sh, |s| s.posted += 1); ("Posted to the group.", &["posts"]) }
                    "g_follow" => { self.api.send("POST", &format!("/calendar/{g}/{}/follow", id(&t("id"), "cal_").ok_or_else(no)?), Some(j!({"isFollowing": v["on"] == true})))?; again(t("key")); (if v["on"] == true { "You follow this event." } else { "You no longer follow it." }, &[]) }
                    _ => return Ok(String::new()),
                };
                for k in keys { again(format!("{k}:{g}")); } said.into()
            }
            _ => String::new(),
        })
    }
    /// One part of a list, and whether there is more behind it.
    fn part(&mut self, sh: &Shared, key: &str, from: usize) -> Result<(Vec<Value>, bool), Fail> {
        let (k, a) = key.split_once(':').unwrap_or((key, "")); let page = |v: Vec<Value>| { let m = v.len() >= 100; (v, m) }; let g = || id(a, "grp_").ok_or(Fail::Status(400, String::new())); let me = self.api.pass.id.clone(); let q = format!("n=100&offset={from}");
        Ok(match k {
            "friends" | "offline" => { let off = k == "offline"; let r = rows(&self.api.get(&format!("/auth/user/friends?offline={off}&{q}"))?); let (mut v, m) = page(r.iter().map(person).collect()); if !off && m && from < 900 { let (w, m) = self.part(sh, key, from + 100)?; v.extend(w); return Ok((v, m)); } if !off && from == 0 { v.sort_by_key(|x| x["n"].as_str().unwrap_or("").to_lowercase()); } (v, m) }
            "users" => { if a.trim().is_empty() { return Ok((vec![], false)); } page(rows(&self.api.get(&format!("/users?search={}&{q}", enc(a)))?).iter().map(person).collect()) }
            "user" => { let v = self.api.get(&format!("/users/{}", person_id(a).ok_or(Fail::Status(400, String::new()))?))?; let mut m = mine(&v); m["joined"] = j!(s(&v, "date_joined")); m["seen"] = j!(first(&v, &["last_login"]).chars().take(10).collect::<String>()); (vec![m], false) }
            "worlds" => { let (sort, a) = a.split_once('|').unwrap_or(("popularity", a)); if let Some((w, p)) = pasted(a) { let mut r = world(&self.api.get(&format!("/worlds/{w}"))?); if !p.is_empty() { r["loc"] = j!(p); } return Ok((vec![r], false)); } let sort = if ["popularity", "heat", "relevance", "updated", "created", "favorites", "random"].contains(&sort) { sort } else { "popularity" }; let find = if a.trim().is_empty() { String::new() } else { format!("&search={}", enc(a.trim())) }; page(rows(&self.api.get(&format!("/worlds?sort={sort}&order=descending&releaseStatus=public&{q}{find}"))?).iter().map(world).collect()) }
            "mine" => page(rows(&self.api.get(&format!("/avatars?user=me&releaseStatus=all&sort=updated&order=descending&{q}"))?).iter().map(avatar).collect()),
            // VRChat gives only a few at a time, however many are asked for.
            "prints" => { let (mut v, mut had) = (vec![], HashSet::new()); for _ in 0..60 { let r = match self.api.get(&format!("/prints/user/{me}?n=100&offset={}", v.len())) { Err(Fail::Status(400, _)) if v.is_empty() => self.api.get(&format!("/prints/user/{me}"))?, Err(Fail::Out) => return Err(Fail::Out), Err(e) if !v.is_empty() => { self.note = format!("Some prints are missing. {}", e.say()); break; } r => r? }; let n = v.len(); v.extend(rows(&r).iter().filter(|p| had.insert(s(p, "id"))).map(|p| j!({"id": s(p, "id"), "n": tidy(&first(p, &["note", "worldName"]), 100), "d": s(p, "worldName"), "at": first(p, &["timestamp", "createdAt", "created_at"]).chars().take(10).collect::<String>(), "img": first(&p["files"], &["image"])}))); if v.len() == n { break; } } (v, false) }
            // Moving and still emoji come in one list.
            "files" => { let emoji = a.starts_with("emoji"); let tag = if ["sticker", "gallery", "icon"].contains(&a) { a } else { "emoji" }; let r = if emoji { self.every(&format!("/files?tag={tag}"))? } else { rows(&self.api.get(&format!("/files?tag={tag}&{q}"))?) }; let m = !emoji && r.len() >= 100; (r.iter().filter(|f| !emoji || moves(f) == (a == "emojianimated")).map(file).collect(), m) }
            // Own emoji and stickers have their own lists, and so do avatar looks.
            "items" | "looks" => { let r = self.every("/inventory?")?; (r.iter().map(|x| j!({"id": s(x, "id"), "n": s(x, "name"), "d": s(x, "itemTypeLabel"), "img": first(x, &["imageUrl"])})).filter(|x| { let (n, d) = (x["n"].as_str().unwrap_or("").to_lowercase(), x["d"].as_str().unwrap_or("").to_lowercase().replace(' ', "")); !((d == "emoji" || d == "sticker") && n.starts_with("custom ")) && (d == "avatarlook") == (k == "looks") }).collect(), false) }
            "invites" => { let (mut r, mut had) = (vec![], HashSet::new()); for n in 0..10 { let p = match self.api.get(&format!("/auth/user/notifications?type=all&hidden=false&n=100&offset={}", n * 100)) { Err(e) if n > 0 && e != Fail::Out => { self.note = format!("Some are missing. {}", e.say()); break; } p => rows(&p?) }; let full = p.len() >= 100; let was = r.len(); r.extend(p.into_iter().filter(|x| had.insert(s(x, "id")))); if !full || r.len() == was { break; } } let mut v: Vec<Value> = r.iter().filter_map(note).filter(|x| x["who"] != me.as_str()).collect();
                for x in v.iter_mut().filter(|x| x["who"] != "").take(20) { let i = x["who"].as_str().unwrap_or("").to_string(); let p = match Self::live(sh, |s| s.lists.get("friends").and_then(|l| l.rows.iter().find(|r| r["id"] == i.as_str()).cloned())) { Some(p) => p, None if x["n"] == "" => match person_id(&i).map(|i| self.api.get(&format!("/users/{i}"))) { Some(Ok(p)) => person(&p), Some(Err(Fail::Out)) => return Err(Fail::Out), _ => Value::Null }, None => Value::Null }; if p["n"].as_str().is_some_and(|n| !n.is_empty()) { x["n"] = p["n"].clone(); x["img"] = p["img"].clone(); } if x["n"] == "" { x["n"] = j!("Someone"); } }
                v.sort_by(|a, b| (a["k"] == "friendRequest").cmp(&(b["k"] == "friendRequest")).then_with(|| b["at"].as_str().cmp(&a["at"].as_str()))); (v, false) }
            "groups" => (rows(&self.api.get(&format!("/users/{me}/groups"))?).iter().map(|x| j!({"id": first(x, &["groupId", "id"]), "n": s(x, "name"), "d": s(x, "shortCode"), "c": x["memberCount"].as_u64().unwrap_or(0), "img": first(x, &["iconUrl"])})).collect(), false),
            "group" => { let v = self.api.get(&format!("/groups/{}?includeRoles=true", g()?))?; (vec![j!({"id": s(&v, "id"), "n": s(&v, "name"), "d": words(v["description"].as_str().unwrap_or(""), 600), "code": format!("{}.{}", s(&v, "shortCode"), s(&v, "discriminator")), "c": v["memberCount"].as_u64().unwrap_or(0), "on": v["onlineMemberCount"].as_u64().unwrap_or(0), "img": first(&v, &["iconUrl"]), "roles": v["roles"].as_array().into_iter().flatten().map(|r| j!([s(r, "id"), s(r, "name")])).collect::<Vec<_>>()})], false) }
            "members" => page(rows(&self.api.get(&format!("/groups/{}/members?sort=joinedAt:desc&{q}", g()?))?).iter().map(member).collect()), "requests" => page(rows(&self.api.get(&format!("/groups/{}/requests?{q}", g()?))?).iter().map(member).collect()), "bans" => page(rows(&self.api.get(&format!("/groups/{}/bans?{q}", g()?))?).iter().map(member).collect()),
            "rooms" => (rows(&self.api.get(&format!("/groups/{}/instances", g()?))?).iter().map(|x| { let mut w = world(&x["world"]); w["loc"] = j!(first(x, &["location"])); w["occ"] = j!(x["memberCount"].as_u64().unwrap_or(0)); w }).collect(), false),
            "audit" => page(rows(&self.api.get(&format!("/groups/{}/auditLogs?{q}", g()?))?).iter().map(|x| j!({"id": s(x, "id"), "n": s(x, "description"), "d": s(x, "actorDisplayName"), "at": first(x, &["created_at"]).chars().take(16).collect::<String>().replace('T', " ")})).collect()),
            "posts" => page(rows(&self.api.get(&format!("/groups/{}/posts?{q}", g()?))?).iter().map(|x| j!({"id": s(x, "id"), "n": s(x, "title"), "d": words(x["text"].as_str().unwrap_or(""), 600), "at": first(x, &["createdAt"]).chars().take(10).collect::<String>()})).collect()),
            "events" => {
                if a.len() != 7 || !a.chars().all(|c| c.is_ascii_digit() || c == '-') { return Ok((vec![], false)); } let (mut v, mut had, mut bad) = (vec![], HashSet::new(), None);
                for (k, path) in [("following", "/calendar/following"), ("yours", "/calendar"), ("featured", "/calendar/featured")] { for n in 0..5 { match self.api.get(&format!("{path}?date={a}-01T00:00:00.000Z&n=100&offset={}", n * 100)) { Ok(r) => { for x in rows(&r) { let i = s(&x, "id"); if had.insert(i.clone()) { v.push(j!({"id": i, "g": s(&x, "ownerId"), "n": s(&x, "title"), "d": words(x["description"].as_str().unwrap_or(""), 400), "from": s(&x, "startsAt"), "to": s(&x, "endsAt"), "img": first(&x, &["imageUrl"]), "src": k, "follow": k == "following" || x["userInterest"]["isFollowing"] == true})); } } if r["hasNext"] != true { break; } }, Err(Fail::Out) => return Err(Fail::Out), Err(e) => { bad = Some(e); break; } } } }
                if let Some(e) = bad { if v.is_empty() { return Err(e); } self.note = format!("Some events are missing. {}", e.say()); } v.sort_by_key(|x| x["from"].as_str().unwrap_or("").to_string()); (v, false)
            }
            "find" => {
                let (from_, a) = a.split_once('|').unwrap_or(("", a)); let a = a.trim(); if a.is_empty() { return Ok((vec![], false)); } let low = a.to_lowercase(); let (mut v, mut had) = (vec![], HashSet::new()); let mut bad = None;
                if from_ != "sites" && !me.is_empty() { for n in 0..10 { match self.api.get(&format!("/avatars?user=me&releaseStatus=all&n=100&offset={}", n * 100)) { Ok(r) => { let r = rows(&r); for x in r.iter().map(avatar) { if x["n"].as_str().unwrap_or("").to_lowercase().contains(&low) && had.insert(x["id"].clone()) { v.push(x); } } if r.len() < 100 { break; } } Err(Fail::Out) => return Err(Fail::Out), Err(e) => { self.note = format!("Your own uploads are missing. {}", e.say()); break; } } } }
                let c = sh.settings.lock().unwrap().x.vrc.clone(); if from_ != "mine" && c.sites {
                    // All at once, so a slow one does not hold up the rest.
                    let all: Vec<_> = c.urls.iter().map(|u| { let (u, a) = (u.clone(), a.to_string()); (host(&u).to_string(), std::thread::spawn(move || { let r = crate::web::builder().timeout(Duration::from_secs(12)).user_agent(concat!("PhoenixVR/", env!("CARGO_PKG_VERSION"))).build().get(&u).query("search", &a).query("n", "300").call().ok()?; let mut t = String::new(); r.into_reader().take(12 << 20).read_to_string(&mut t).ok()?; serde_json::from_str::<Value>(&t).ok() })) }).collect();
                    for (h, x) in all { match x.join().ok().flatten() { Some(r) => for x in rows(&r).iter().take(1500).map(avatar) { if id(x["id"].as_str().unwrap_or(""), "avtr_").is_some() && had.insert(x["id"].clone()) { v.push(x); } }, None => bad = Some(h) } }
                }
                if let Some(h) = bad { self.note = format!("{h} did not answer."); } v.truncate(1500); (v, false)
            }
            _ => (vec![], false),
        })
    }
    /// A whole list, page after page.
    fn every(&mut self, path: &str) -> Result<Vec<Value>, Fail> { let mut v = vec![]; for n in 0..20 { let r = match self.api.get(&format!("{path}{}n=100&offset={}", if path.ends_with('?') { "" } else { "&" }, n * 100)) { Err(e) if !v.is_empty() && e != Fail::Out => { self.note = format!("Some are missing. {}", e.say()); break; } r => rows(&r?) }; let m = r.len() >= 100; v.extend(r); if !m { break; } } Ok(v) }
    fn load(&mut self, sh: &Shared, key: &str, more: bool) {
        // The community sites work without a VRChat account.
        if Self::live(sh, |s| s.phase) != "on" && !key.starts_with("find:") { return; }
        let from = Self::live(sh, |s| { s.loading = key.into(); s.lists.get(key).map(|l| l.rows.len()).unwrap_or(0) }); self.note.clear(); let mut r = self.part(sh, key, if more { from } else { 0 });
        // Somebody who had loaded more keeps seeing as much as before.
        if !more && key != "friends" { let mut at = 100; while at < from.min(2000) { match &mut r { Ok((v, true)) => match self.part(sh, key, at) { Ok((w, m)) => { v.extend(w); r = Ok((std::mem::take(v), m)); } Err(e) => { r = Err(e); } }, _ => break } at += 100; } } let note = std::mem::take(&mut self.note);
        let out = matches!(r, Err(Fail::Out)); Self::live(sh, |s| {
            s.loading.clear(); if s.lists.len() > 40 { let keep = s.keys.clone(); s.lists.retain(|k, _| keep.contains(k)); } let l = s.lists.entry(key.into()).or_default(); l.at = Some(Instant::now());
            match r { Ok((v, m)) => { if !more { l.rows.clear(); } let mut had: HashSet<String> = l.rows.iter().map(|x| x["id"].as_str().unwrap_or("").into()).collect(); l.rows.extend(v.into_iter().filter(|x| { let i = x["id"].as_str().unwrap_or(""); i.is_empty() || had.insert(i.into()) })); l.more = m; l.err = note; } Err(e) => l.err = if e == Fail::Status(403, String::new()) || matches!(e, Fail::Status(403, _)) { "Your role does not let you see this.".into() } else { e.say() } }
        }); CAME.store(true, std::sync::atomic::Ordering::SeqCst); if out { self.out(sh, "VRChat signed you out. Sign in again."); }
    }
    /// Loads what is on screen. True when there was something to do.
    fn look(&mut self, sh: &Shared) -> bool {
        let here = Self::live(sh, |s| open(s) && s.keys.iter().any(|k| k == "here"));
        if here { let log = if cfg!(feature = "quest") { None } else { newest() }; let mut l = sh.live.lock().unwrap(); let r = near(&l); let spot = (r.world.clone(), lacks(&l).to_string()); let mut v: Vec<Value> = r.people.iter().map(|p| j!({"id": r.ids.get(p).cloned().unwrap_or_default(), "n": p, "d": if p == r.me() { "You" } else { "" }})).collect(); v.sort_by_key(|x| x["n"].as_str().unwrap_or("").to_lowercase()); let x = l.x.vrc.lists.entry("here".into()).or_default(); x.rows = v; x.at = Some(Instant::now()); if !spot.1.is_empty() { x.rows.clear(); } l.x.vrc.spot = spot; l.x.vrc.log = log; }
        let next = Self::live(sh, |s| { if !open(s) { return None; } let fresh = |k: &str| match k.split(':').next().unwrap_or("") { "friends" => 45, "user" => 30, "invites" => 30, "rooms" | "requests" => 60, "find" | "users" | "worlds" | "here" => u64::MAX, _ => 300 }; s.keys.iter().rev().find(|k| !Lib::local(k) && s.lists.get(*k).is_none_or(|l| l.at.is_none_or(|t| { let n = t.elapsed().as_secs(); if l.err.is_empty() { n >= fresh(k) && (l.rows.len() <= 100 || k.as_str() == "friends" || k.as_str() == "invites") } else { n >= 30 } }))).cloned() });
        if let Some(k) = next { if k != "here" && (Self::live(sh, |s| s.phase) == "on" || k.starts_with("find:")) { self.load(sh, &k, false); return true; } }
        if Self::live(sh, |s| s.phase) != "on" { return false; }
        // Names of the worlds friends are in, one at a time, and how many fit in the one you are in.
        let want = { let l = sh.live.lock().unwrap(); let s = &l.x.vrc; let known = |p: &str| { let w = p.split(':').next().unwrap_or(""); (id(w, "wrld_").is_some() && !s.names.contains_key(w)).then(|| w.to_string()) }; known(&near(&l).place).or_else(|| if open(s) { s.keys.iter().filter_map(|k| s.lists.get(k)).flat_map(|l| l.rows.iter().take(PAGE * 2)).find_map(|r| known(r["loc"].as_str().unwrap_or(""))) } else { None }) };
        if let Some(w) = want.filter(|_| self.hold.is_none_or(|t| Instant::now() >= t)) { let r = self.api.get(&format!("/worlds/{w}")); if r == Err(Fail::Out) { self.out(sh, "VRChat signed you out. Sign in again."); return true; } let v = match r { Ok(v) => v, Err(Fail::Status(403 | 404, _)) => Value::Null, Err(_) => { self.hold = Some(Instant::now() + Duration::from_secs(30)); return true; } }; Self::live(sh, |s| { if s.names.len() > 3000 { s.names.clear(); } s.names.insert(w, (tidy(v["name"].as_str().unwrap_or("A world"), 60), v["capacity"].as_u64().unwrap_or(0))); }); return true; }
        if self.hold.is_none_or(|t| Instant::now() >= t) {
            if let Some(i) = Self::live(sh, |s| if open(s) { faceless(s) } else { None }) { let u = match self.api.get(&format!("/users/{i}")) { Ok(v) => { let p = person(&v); first(&p, &["img", "alt"]) } Err(Fail::Out) => { self.out(sh, "VRChat signed you out. Sign in again."); return true; } Err(Fail::Status(403 | 404, _)) => String::new(), Err(_) => { self.hold = Some(Instant::now() + Duration::from_secs(30)); return true; } }; Self::live(sh, |s| { if s.faces.len() > 5000 { s.faces.clear(); } s.faces.insert(i, (u, today())); }); self.drawn = true; CAME.store(true, std::sync::atomic::Ordering::SeqCst); return true; }
            if std::mem::take(&mut self.drawn) { let f = Self::live(sh, |s| s.faces.clone()); let _ = std::fs::create_dir_all(shelf()); let p = shelf().join("faces.tmp"); let _ = std::fs::write(&p, serde_json::to_vec(&f).unwrap_or_default()).and_then(|_| std::fs::rename(&p, shelf().join("faces.json"))); }
        }
        // About one a second, and it waits when VRChat does not answer.
        if self.job_at.is_some_and(|t| Instant::now() < t) { return false; } let next = Self::live(sh, |s| s.job.0.pop());
        if let Some(i) = next {
            let r = self.api.get(&format!("/avatars/{i}")); match &r { Err(Fail::Out) => { self.out(sh, "VRChat signed you out. Sign in again."); return true; } Err(Fail::Net | Fail::Slow(_)) => { self.job_at = Some(Instant::now() + Duration::from_secs(30)); Self::live(sh, |s| if s.job.1 > 0 { s.job.0.push(i); }); return true; } _ => {} } self.job_at = Some(Instant::now() + Duration::from_secs(1));
            Self::live(sh, |s| { if s.job.1 == 0 { return; } let w = s.lib.words(); if let Some(a) = s.lib.list.iter_mut().find(|a| a.id == i) { match &r { Ok(v) => { a.gone = false; let v = avatar(v); let t = |k: &str| v[k].as_str().unwrap_or("").to_string(); if !t("n").is_empty() { a.n = t("n"); a.d = t("d"); a.img = t("img"); a.mark(&w); } } Err(Fail::Status(404, _)) => a.gone = true, _ => s.miss += 1 } s.dirty = true; }
                if s.job.0.is_empty() { let n = s.lib.list.iter().filter(|a| a.gone).count(); let mut m = if n == 0 { "Every avatar that was checked is still there.".to_string() } else { format!("{} deleted or private.", many(n)) }; if s.miss > 0 { m += &format!(" {} could not be checked.", many(s.miss)); } s.toast(m); s.job = Default::default(); } }); return true;
        }
        false
    }
    /// What VRChat has now. Anything that is not what was sent from here is the person's own.
    fn learn(&mut self) -> Result<(String, String), Fail> {
        let v = self.api.get("/auth/user")?; if !v["id"].is_string() { return Err(Fail::Net); } let (text, st) = (v["statusDescription"].as_str().unwrap_or("").to_string(), first(&v, &["status"])); let real = |s: &str| if s.is_empty() || s == "offline" { "active".to_string() } else { s.to_string() };
        match &mut self.api.pass.own { None => self.api.pass.own = Some(Own { text: text.clone(), status: real(&st), sent: text.clone(), sent_st: st.clone() }), Some(o) => { if o.sent != text { o.text = text.clone(); o.sent = text.clone(); } if o.sent_st != st && st != "offline" { o.status = real(&st); o.sent_st = st.clone(); } } } Ok((text, st))
    }
    /// Writes only what is different.
    fn write(&mut self, now: &(String, String), want: &(String, String)) -> Result<(), Fail> {
        let mut b = j!({}); if now.0 != want.0 { b["statusDescription"] = j!(want.0); } if now.1 != want.1 { b["status"] = j!(want.1); } if b.as_object().is_some_and(|b| b.is_empty()) { return Ok(()); }
        let p = format!("/users/{}", self.api.pass.id); let v = self.api.send("PUT", &p, Some(b))?; if let Some(o) = &mut self.api.pass.own { o.sent = v["statusDescription"].as_str().unwrap_or(&want.0).into(); o.sent_st = want.1.clone(); } Ok(())
    }
    /// Puts the person's own status back right away. It is only forgotten once VRChat took it.
    fn give_back(&mut self) {
        if self.api.pass.own.is_none() { return; } let _one = GATE.lock().unwrap(); if leaving() { return; } self.sent = None;
        let r = self.learn().and_then(|now| { let o = self.api.pass.own.clone().unwrap_or_default(); let st = if now.1 == "offline" && o.status == "active" { now.1.clone() } else { o.status.clone() }; self.write(&now, &(o.text, st)) }); if r.is_ok() { self.api.pass.own = None; *LAST.lock().unwrap() = None; } else { crate::log::write("VRChat: your own status could not be put back yet"); } self.keys.put(&self.api.pass);
    }
    fn sync(&mut self, sh: &Shared) {
        let c = sh.settings.lock().unwrap().x.vrc.clone(); let (song, away, on) = { let l = sh.live.lock().unwrap(); let m = &l.media; let k = if m.playing && !m.title.is_empty() { Some((crate::web::clean(&m.title), m.artist.trim_end_matches(" - Topic").to_string())) } else { None }; (k, l.away || l.away_since.is_some(), l.x.vrc.phase == "on") }; let song = song.as_ref().map(|x| (x.0.as_str(), x.1.as_str()));
        let says = if !c.sync { String::new() } else { match song { Some((t, a)) => fill(&c.say, t, a), None => c.none.clone() } }; Self::live(sh, |s| if s.says != says { s.says = says; });
        if !on || self.put.is_some_and(|t| t.elapsed() < CALM) { return; }
        if !c.sync && !c.busy { if self.api.pass.own.is_some() { self.put = Some(Instant::now()); self.give_back(); } return; }
        let keep = |a: &Api, want: &(String, String)| *LAST.lock().unwrap() = a.pass.own.as_ref().filter(|o| o.text != want.0 || o.status != want.1).map(|_| a.clone());
        if let Some(o) = &self.api.pass.own { let want = Some(wanted(&c, o, song, away)); if self.sent == want || self.no == want { return; } }
        self.put = Some(Instant::now()); let _one = GATE.lock().unwrap(); if leaving() { return; }
        // The person may have changed it in VRChat since, and that is not undone.
        let now = match self.learn() { Ok(n) => n, Err(Fail::Out) => return self.out(sh, "VRChat signed you out. Sign in again."), Err(_) => return }; let want = wanted(&c, &self.api.pass.own.clone().unwrap_or_default(), song, away);
        match self.write(&now, &want) { Ok(()) => { self.no = None; self.keys.put(&self.api.pass); keep(&self.api, &want); self.sent = Some(want); } Err(Fail::Out) => self.out(sh, "VRChat signed you out. Sign in again."), Err(e) => { crate::log::write(&format!("VRChat: the status was not changed, {}", e.say())); if matches!(e, Fail::Status(400..=499, _)) { self.no = Some(want); } } }
    }
}
/// In a room that somebody can be invited to.
pub fn here(l: &crate::live::Live) -> bool { room(l).is_some() }
fn room(l: &crate::live::Live) -> Option<String> { place(&near(l).place) }
fn near(l: &crate::live::Live) -> &crate::radar::Radar { #[cfg(feature = "quest")] { &l.lobby.radar } #[cfg(not(feature = "quest"))] { &l.radar } }
fn lacks(l: &crate::live::Live) -> &'static str { #[cfg(feature = "quest")] { l.lobby.needs() } #[cfg(not(feature = "quest"))] { let _ = l; "" } }
/// The same for the chatbox part, where a PC has its own words.
pub fn lacking(l: &crate::live::Live) -> &'static str { lacks(l) }
/// Somebody has a page open that is about the room they are in.
#[cfg(feature = "quest")]
pub fn looks(t: &State) -> bool { open(t) && t.keys.iter().any(|k| k == "here" || k == "invites") }
/// The person picked a file, and the window put a copy of it here.
#[cfg(feature = "quest")]
pub fn opened(sh: &Shared) { let p = crate::log::dir().join("in.tmp"); let b = std::fs::read(&p); let _ = std::fs::remove_file(&p); let m = match b { Ok(b) => bring(sh, &String::from_utf8_lossy(&b), ""), Err(_) => "That file could not be read.".into() }; Work::live(sh, |s| s.toast(m)); }
/// The window asks where to put it. The answer comes back as q_saved.
#[cfg(feature = "quest")]
fn hand_over(name: &str, b: &[u8]) -> String { let p = crate::log::dir().join("out.tmp"); if std::fs::write(&p, b).is_err() { return "The file could not be written.".into(); } crate::quest::act(j!({"act": "save_file", "file": p, "name": name})); String::new() }
#[cfg(feature = "quest")]
pub fn tell(sh: &Shared, t: &str) { Work::live(sh, |s| s.toast(t)); }
fn drop_note(sh: &Shared, i: &str) { Work::live(sh, |s| if let Some(l) = s.lists.get_mut("invites") { l.rows.retain(|r| r["id"] != i); }) }
fn bring(sh: &Shared, text: &str, sec: &str) -> String { let text = text.trim_start_matches('\u{feff}'); let v = serde_json::from_str::<Value>(text).ok().filter(|v| v.is_array() || v.is_object()); Work::live(sh, |s| { if !s.ready { return "Your library is still being read. Try again in a moment.".into(); } s.dirty = true; let n = s.lib.take_in(v.as_ref(), text, sec); took(&s.lib, n) }) }
fn newest() -> Option<(String, u64)> { std::fs::read_dir(crate::radar::folder()?).ok()?.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("output_log")).filter_map(|e| Some((std::fs::metadata(e.path()).ok()?.modified().ok()?, e.file_name().to_string_lossy().into_owned()))).max().map(|(t, n)| (n, t.elapsed().map(|d| d.as_secs()).unwrap_or(0))) }
pub fn run(sh: Shared) {
    let keys = Keys::load(); let mut w = Work { keys, ..Default::default() };
    { let f: HashMap<String, (String, u64)> = std::fs::read(shelf().join("faces.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(); let now = today(); Work::live(&sh, |s| s.faces = f.into_iter().filter(|x| x.1.1 + 7 > now).collect()); std::thread::spawn(dust); for _ in 0..HANDS { std::thread::spawn(painter); } }
    let (mut saved, mut ready, mut try_at, mut start) = (Instant::now(), false, Instant::now(), true);
    loop {
        if !ready && Instant::now() >= try_at { try_at = Instant::now() + Duration::from_secs(3); if let Some(l) = Lib::load() { ready = true; Work::live(&sh, |s| { s.lib = l; s.ready = true; }); } }
        if start { start = false; match w.keys.all.iter().find(|x| x.id == w.keys.on && !x.auth.is_empty()).cloned() { Some(p) => { w.api.pass = p; w.phase(&sh, "busy", ""); w.hello(&sh); } None => w.phase(&sh, "", "") } }
        let next = Work::live(&sh, |s| s.todo.pop_front()); let did = if let Some(v) = next { w.act(&sh, &v); true } else { w.look(&sh) }; if w.retry.is_some_and(|t| Instant::now() >= t) { w.hello(&sh); } w.sync(&sh);
        let save = Work::live(&sh, |s| if saved.elapsed() > Duration::from_secs(if s.job.1 > 0 { 30 } else { 2 }) && !leaving() && std::mem::take(&mut s.dirty) { Some(s.lib.clone()) } else { None }); if let Some(l) = save { saved = Instant::now(); if !l.save() { Work::live(&sh, |s| s.dirty = true); } } if !did { std::thread::sleep(Duration::from_millis(150)); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    static TURN: Mutex<()> = Mutex::new(());
    #[test] fn choices() {
        let mut c = Cfg { say: "a\nb".into(), none: "x".repeat(90), urls: vec!["http://a.com/x".into(), "https://a.com/x".into(), "https://a.com/x".into(), "https://user@evil.com/".into(), "https://a.com/?q=1".into(), "file:///c".into()], ..Default::default() }; c.fix(); assert_eq!((c.say.as_str(), c.none.len(), c.urls.as_slice()), ("a b", 32, &["https://a.com/x".to_string()][..]));
        let mut d = Cfg::default(); d.fix(); assert!(d == Cfg::default()); assert!(!d.sync && !d.busy && d.sites);
    }
    #[test] fn ids() {
        assert!(id("avtr_3216f121-13a2-4495-861b-24728e7114e1", "avtr_").is_some()); for x in ["avtr_", "avtr_../../auth", "avtr_a b c d", "usr_12345", "avtr_1234?x=1"] { assert!(id(x, "avtr_").is_none(), "{x}"); }
        assert!(place("wrld_1234:55~region(eu)").is_some()); assert!(place("wrld_1234:55/../../x").is_none()); assert!(place("wrld_1234").is_none());
        assert_eq!(pasted("https://vrchat.com/home/launch?worldId=wrld_12345&instanceId=77~region(us)&x=1").unwrap(), ("wrld_12345".into(), "wrld_12345:77~region(us)".into())); assert_eq!(pasted("see wrld_12345 now").unwrap(), ("wrld_12345".into(), String::new())); assert_eq!(pasted("vrchat://launch?ref=x&id=wrld_12345%3A77%7Eregion%28eu%29").unwrap().1, "wrld_12345:77~region(eu)"); assert!(pasted("great pug").is_none());
    }
    #[test] fn pictures_only_from_vrchat() {
        for u in ["https://api.vrchat.cloud/api/1/image/x/1/256", "https://files.vrchat.cloud/x", "https://vrchat.com/x"] { assert!(theirs(u), "{u}"); }
        for u in ["http://api.vrchat.cloud/x", "https://evilvrchat.cloud/x", "https://api.vrchat.cloud.evil.com/x", "https://a@vrchat.cloud/x", "https://evil.com/?u=api.vrchat.cloud", "https://evil.com#.vrchat.cloud", "https://evil.com\\.vrchat.cloud/", ""] { assert!(!theirs(u), "{u}"); }
        assert_eq!(small("https://api.vrchat.cloud/api/1/file/file_1/2/file"), "https://api.vrchat.cloud/api/1/image/file_1/2/256"); for u in ["https://api.vrchat.cloud/api/1/logout", "https://api.vrchat.cloud/api/1/image/../logout", "https://api.vrchat.cloud/api/1/image/%2e%2e/logout"] { assert!(!image(u), "{u}"); } assert_eq!(bare("https://x.com/proxy?url=https://api.vrchat.cloud/a"), "https://api.vrchat.cloud/a"); assert!(picture("/vrcpic/zz").is_none()); assert!(picture("/vrcpic/00").is_none());
    }
    #[test] fn status_text() {
        assert_eq!(fill("Listening to {song}", "Hi", "Bo"), "Listening to Hi - Bo"); assert_eq!(fill("Listening to {song}", "A longer title", "Somebody Famous"), "Listening to A longer title"); let t = fill("Listening to {song}", "A really very long title of a song", "x"); assert_eq!(t.chars().count(), LONG); assert!(t.ends_with('…')); assert_eq!(fill("{title} - {artist}", "Hi", ""), "Hi"); assert!(fill("{song}", &"歌".repeat(60), "").chars().count() <= LONG);
        let o = Own { text: "mine".into(), status: "join me".into(), ..Default::default() }; let mut c = Cfg { sync: true, busy: true, ..Default::default() }; assert_eq!(wanted(&c, &o, Some(("Hi", "")), false), ("Listening to Hi".into(), "join me".into())); assert_eq!(wanted(&c, &o, None, true), ("mine".into(), "busy".into())); c.none = "quiet".into(); assert_eq!(wanted(&c, &o, None, false).0, "quiet"); c.sync = false; assert_eq!(wanted(&c, &o, Some(("Hi", "")), false).0, "mine");
    }
    #[test] fn library() {
        let mut l = Lib::default(); assert_eq!(l.import(r#"{"sections":[{"name":"Cute","avatars":[{"id":"avtr_aaaa1","name":"Fox","authorName":"Bo"},"avtr_aaaa2"]}],"avatars":["avtr_aaaa3"]}"#, ""), 3); assert_eq!(l.secs[0].n, "Cute"); assert_eq!(l.list[1].d, "Bo"); assert_eq!(l.pick("lib:").len(), 1); assert_eq!(l.pick(&format!("lib:{}", l.secs[0].id)).len(), 2);
        assert_eq!(l.import("AvatarID,Name\r\navtr_bbbb1,\"Fox, red\"\r\navtr_aaaa1,Fox\r\n", ""), 1); assert_eq!(l.list[3].n, "Fox, red"); assert_eq!(l.import("look at https://vrchat.com/home/avatar/avtr_cccc1 and avtr_cccc2!", ""), 2); assert_eq!(l.import("nothing", ""), 0);
        let mut k = Lib::default(); assert_eq!(k.import("avtr_aaaa1, avtr_aaaa2; avtr_aaaa3", ""), 3); assert!(k.list.iter().all(|a| a.n.is_empty())); assert_eq!(k.import(r#"[{"name":"World","tags":["x"]},{"avatar_id":"avtr_dddd1","name":"Fox","tags":["y"]}]"#, ""), 1); assert!(k.secs.is_empty()); assert_eq!(k.list[3].n, "Fox");
        let mut m = Lib::default(); l.list[0].sec = l.secs[0].id.clone(); m.import(&l.csv(), ""); assert_eq!(m.list.len(), 6); assert_eq!((m.list[1].n.as_str(), m.list[1].d.as_str(), m.secs[0].n.as_str(), m.list[0].sec == m.secs[0].id), ("Fox", "Bo", "Cute", true)); l.list[0].sec.clear();
        let mut f = Lib { list: (0..KEEP - 1).map(|i| Ava { id: format!("avtr_x{i:05}"), ..Default::default() }).collect(), ..Default::default() }; let n = f.import("avtr_new01 avtr_new02 avtr_new03", ""); assert_eq!(took(&f, n), "1 avatar added. 2 did not fit, your library is full.");
        let p = l.pack(&[l.secs[0].id.clone()], true, true).to_string(); let mut m = Lib::default(); assert_eq!(m.import(&p, ""), 6); assert_eq!(m.secs.len(), 1); assert_eq!(m.list.iter().filter(|a| a.sec == m.secs[0].id).count(), 2);
        l.watch = "RED\n\n".into(); l.mark(); assert_eq!(l.pick("watch").len(), 1); l.list[0].n = "fox".into(); assert_eq!(l.twins().len(), 2); l.list[0].n = "=1+1".into(); assert!(l.csv().contains("\"'=1+1\"")); l.secs.clear(); l.fix(); assert!(l.list.iter().all(|a| a.sec.is_empty()));
    }
    #[test] fn faces_for_names_only() {
        let row = |i: usize| j!({"id": format!("usr_n{i:03}"), "n": format!("P{i}")}); let mut t = State { me: j!({"id": "usr_n000", "img": "https://api.vrchat.cloud/api/1/image/file_me/1/256"}), keys: vec!["friends".into(), "here".into()], seen: Some(Instant::now()), ..Default::default() };
        t.lists.insert("here".into(), List { rows: (0..60).map(row).collect(), ..Default::default() }); t.lists.insert("friends".into(), List { rows: vec![j!({"id": "usr_n001", "img": "https://api.vrchat.cloud/api/1/image/file_f/1/256"})], ..Default::default() });
        // Oneself and friends are known already. Somebody without a picture is not asked for again.
        assert_eq!(faceless(&t).unwrap(), "usr_n002"); t.faces.insert("usr_n002".into(), (String::new(), 0)); assert_eq!(faceless(&t).unwrap(), "usr_n003"); t.page = 1; assert_eq!(faceless(&t).unwrap(), "usr_n048"); t.page = 9; assert_eq!(faceless(&t).unwrap(), "usr_n048"); t.find = "p7".into(); assert_eq!(faceless(&t).unwrap(), "usr_n007");
        // An invite is from somebody, and its own number is not a person.
        t.find.clear(); t.keys = vec!["invites".into()]; t.lists.insert("invites".into(), List { rows: vec![j!({"id": "not_1", "who": "usr_n009", "n": "Kim"})], ..Default::default() }); assert_eq!(faceless(&t).unwrap(), "usr_n009"); t.keys = vec!["friends".into()]; assert!(faceless(&t).is_none());
    }
    #[test] fn another_picture_when_one_fails() {
        let mut next = vec![]; let mut r = j!({"img": "https://api.vrchat.cloud/api/1/image/file_bad/1/256", "alt": "https://api.vrchat.cloud/api/1/image/file_alt/1/256"}); pic(&mut r.clone(), &mut next); assert!(next.len() == 1 && next[0].1.contains("file_bad")); let k = next[0].0; pics(|p| p.all.insert(k, Pic::Bad(Instant::now()))); next.clear(); pic(&mut r, &mut next); assert!(next.len() == 1 && next[0].1.contains("file_alt") && r["pw"] == true); pics(|p| p.all.remove(&k));
    }
    #[test] fn emoji_and_invites() {
        let still = j!({"id": "file_0001", "name": "file_0001", "tags": ["emoji"], "versions": [{"version": 0, "status": "complete"}, {"version": 1, "status": "complete", "created_at": "2026-12-01T00"}]}); let mut runs = still.clone(); runs["frames"] = j!(12); runs["framesOverTime"] = j!(15); runs["loopStyle"] = j!("pingpong");
        assert!(!moves(&still) && moves(&runs)); assert_eq!((file(&still)["n"].clone(), file(&still)["at"].clone(), file(&still)["play"].is_null()), (j!(""), j!("2026-12-01"), true)); assert_eq!(file(&runs)["play"], j!([12, 15, true])); assert!(file(&runs)["img"].as_str().unwrap().ends_with("/file_0001/1/1024"));
        let n = note(&j!({"id": "not_1234", "type": "invite", "senderUserId": "usr_f001", "senderUsername": "Kim", "created_at": "2026-12-28T10:00:00Z", "details": "{\"worldId\":\"wrld_w001:5~private(usr_f001)\",\"worldName\":\"Pug\"}"})).unwrap(); assert_eq!((n["loc"].clone(), n["w"].clone(), n["n"].clone()), (j!("wrld_w001:5~private(usr_f001)"), j!("Pug"), j!("Kim")));
        assert!(note(&j!({"id": "not_1", "type": "invite", "details": {}})).is_none()); assert!(note(&j!({"id": "not_1", "type": "votetokick"})).is_none()); assert!(note(&j!({"id": "frq_1", "type": "friendRequest", "details": "{}"})).is_some()); assert!(note_id("../../logout").is_none() && note_id("not_12-ab").is_some());
    }
    #[test] fn pictures_top_first() {
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        let row = |i: usize| j!({"id": i.to_string(), "n": "x", "img": format!("https://api.vrchat.cloud/api/1/image/file_top{i}/1/256")}); let mut t = State { keys: vec!["worlds:x".into()], seen: Some(Instant::now()), ..Default::default() }; t.lists.insert("worlds:x".into(), List { rows: (0..200).map(row).collect(), at: Some(Instant::now()), ..Default::default() });
        let o = json(&t, &Cfg::default()); assert_eq!(o["lists"]["worlds:x"]["rows"][0]["pw"], true); let l = || pics(|p| p.line.iter().map(|x| x.1.clone()).collect::<Vec<_>>()); let a = l(); assert_eq!(a.len(), PAGE * 2); assert!(a[0].contains("top0/") && a[PAGE].contains(&format!("top{PAGE}/")));
        // Another page: its pictures go first, and the ones nobody waits for any more are gone.
        t.page = 2; json(&t, &Cfg::default()); let a = l(); assert!(a[0].contains(&format!("top{}/", PAGE * 2)) && !a.iter().any(|x| x.contains("top0/"))); json(&t, &Cfg::default()); assert_eq!(l().len(), a.len()); pics(|p| p.line.clear());
    }
    #[test] fn rows_for_the_page() {
        let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
        let v = person(&j!({"id": "usr_1", "displayName": "A\u{202e}b", "status": "busy", "location": "private", "isFriend": true})); assert_eq!(v["n"], "Ab"); assert_eq!(member(&j!({"userId": "usr_2", "user": {"displayName": "Q", "id": "usr_2"}, "roleIds": ["grol_1"], "joinedAt": "2026-12-01T00:00:00Z"}))["at"], "2026-12-01"); assert_eq!(rows(&j!({"results": [1, 2]})).len(), 2);
        let mut t = State { keys: vec!["groups".into(), "friends".into()], find: "bo".into(), seen: Some(Instant::now()), ..Default::default() }; t.lists.insert("groups".into(), List { rows: vec![j!({"id": "grp_1", "n": "Zed"})], at: Some(Instant::now()), ..Default::default() }); t.lists.insert("friends".into(), List { rows: (0..100).map(|i| j!({"id": i.to_string(), "n": format!("Bo {i}")})).chain([j!({"id": "z", "n": "Al"})]).collect(), at: Some(Instant::now()), ..Default::default() });
        t.page = 9; let o = json(&t, &Cfg::default()); assert_eq!(o["lists"]["groups"]["total"], 1); assert_eq!((o["lists"]["friends"]["total"].clone(), o["lists"]["friends"]["page"].clone(), o["lists"]["friends"]["rows"].as_array().unwrap().len()), (j!(100), j!(2), 4)); t.seen = None; assert!(json(&t, &Cfg::default())["lists"].is_null());
    }
    /// A pretend VRChat: every question it got, and one person whose status can change.
    fn pretend() -> (Arc<Mutex<Vec<(String, String, String)>>>, Arc<Mutex<(String, String, bool)>>) {
        let (log, me) = (Arc::new(Mutex::new(vec![])), Arc::new(Mutex::new(("my own words".to_string(), "join me".to_string(), false)))); let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); std::env::set_var("PHOENIX_VRCAPI", format!("http://127.0.0.1:{}", l.local_addr().unwrap().port())); let (g, m) = (log.clone(), me.clone());
        std::thread::spawn(move || for c in l.incoming().flatten() {
            let mut c = c; let (mut b, mut x) = (vec![], [0u8; 4096]); let (head, body) = loop { let n = c.read(&mut x).unwrap_or(0); b.extend_from_slice(&x[..n]); let t = String::from_utf8_lossy(&b).into_owned(); if let Some(i) = t.find("\r\n\r\n") { let need = t.to_lowercase().split("content-length: ").nth(1).and_then(|r| r.split("\r\n").next()?.parse().ok()).unwrap_or(0usize); if t.len() - i - 4 >= need { break (t[..i].to_string(), t[i + 4..].to_string()); } } if n == 0 { break (t, String::new()); } };
            let line = head.lines().next().unwrap_or("").trim_end_matches(" HTTP/1.1").to_string(); let has = |k: &str| head.contains(k); let mut m = m.lock().unwrap(); let me = |m: &(String, String, bool)| j!({"id": "usr_me00", "displayName": "Robin", "statusDescription": m.0, "status": m.1}).to_string(); let mut set = "";
            let (code, out) = match line.as_str() {
                "GET /auth/user" if has("Basic ") => if has(&B64.encode("rob%40x.com:p%C3%A4ss%3Aword")) { set = "Set-Cookie: auth=authcookie_1; Path=/; HttpOnly\r\n"; (200, j!({"requiresTwoFactorAuth": ["totp", "otp"]}).to_string()) } else { (401, j!({"error": {"message": "\"Invalid Username/Email or Password\"", "status_code": 401}}).to_string()) },
                "GET /auth/user" if m.2 || !has("twoFactorAuth=two1") => (401, "{}".into()), "GET /auth/user" => (200, me(&m)),
                x if !x.ends_with("/auth/user") && head.to_lowercase().contains("authorization:") => (403, "{}".into()),
                "POST /auth/twofactorauth/totp/verify" => if body.contains("123456") { set = "Set-Cookie: twoFactorAuth=two1; Path=/\r\n"; (200, j!({"verified": true}).to_string()) } else { (400, j!({"verified": false}).to_string()) },
                "PUT /users/usr_me00" => { let v: Value = serde_json::from_str(&body).unwrap(); if let Some(t) = v["statusDescription"].as_str() { m.0 = t.into(); } if let Some(t) = v["status"].as_str() { m.1 = t.into(); } (200, me(&m)) }
                x if x.starts_with("GET /auth/user/friends?offline=false") => (200, j!([{"id": "usr_f001", "displayName": "Kim", "status": "active", "location": "wrld_w001:5"}]).to_string()), x if x.starts_with("GET /groups/grp_0001/bans") => (403, "{}".into()), x if x.starts_with("GET /users?") => (429, "{}".into()), _ => (404, "{}".into()) };
            g.lock().unwrap().push((line, head, body)); let _ = write!(c, "HTTP/1.1 {code} X\r\nContent-Type: application/json\r\n{set}Connection: close\r\nContent-Length: {}\r\n\r\n{out}", out.len());
        }); (log, me)
    }
    #[test] fn signing_in_and_back_out() {
        let (log, me) = pretend();
        let _ = std::fs::create_dir_all(crate::log::dir()); let _ = std::fs::remove_file(Keys::file()); let mut st = crate::settings::Settings::default(); st.normalize(); let sh = Shared::new(st); let mut w = Work::default(); let see = |f: &dyn Fn(&State) -> String| Work::live(&sh, |s| f(s));
        w.act(&sh, &j!({"do": "friend", "id": "usr_f001"})); assert!(log.lock().unwrap().is_empty()); w.act(&sh, &j!({"do": "login", "user": "rob@x.com", "pass": "wrong"})); assert_eq!(see(&|s| s.phase.into()), ""); assert_eq!(see(&|s| s.msg.clone()), "That name or password is not right.");
        w.act(&sh, &j!({"do": "login", "user": " rob@x.com ", "pass": "päss:word"})); assert_eq!(see(&|s| s.phase.into()), "code"); assert!(!Keys::file().exists()); w.act(&sh, &j!({"do": "code", "kind": "totp", "code": "000 000"})); assert_eq!(see(&|s| s.phase.into()), "code"); assert!(see(&|s| s.msg.clone()).contains("did not work"));
        w.act(&sh, &j!({"do": "code", "kind": "totp", "code": "123 456"})); assert_eq!(see(&|s| s.phase.into()), "on"); assert_eq!(see(&|s| s.me["n"].as_str().unwrap().into()), "Robin"); let k = Keys::load(); assert_eq!((k.on.as_str(), k.all[0].two.as_str()), ("usr_me00", "two1")); let kept = String::from_utf8_lossy(&crate::win::unlock(&std::fs::read(Keys::file()).unwrap()).unwrap()).into_owned(); assert!(!kept.contains("word") && !kept.contains("rob@"));
        assert!(log.lock().unwrap().iter().skip(4).all(|x| !x.1.to_lowercase().contains("authorization:"))); w.load(&sh, "friends", false); assert_eq!(see(&|s| s.lists["friends"].rows[0]["n"].as_str().unwrap().into()), "Kim"); w.load(&sh, "bans:grp_0001", false); assert!(see(&|s| s.lists["bans:grp_0001"].err.clone()).contains("role"));
        // The song goes up, the person's own words come back.
        { let mut s = sh.settings.lock().unwrap(); s.x.vrc.sync = true; s.x.vrc.busy = true; } { let mut l = sh.live.lock().unwrap(); l.media.playing = true; l.media.title = "Hi".into(); l.media.artist = "Bo".into(); } w.sync(&sh); assert_eq!(me.lock().unwrap().0, "Listening to Hi - Bo"); assert_eq!(me.lock().unwrap().1, "join me"); assert_eq!(Keys::load().all[0].own.as_ref().unwrap().text, "my own words");
        let n = log.lock().unwrap().len(); sh.live.lock().unwrap().media.title = "Next".into(); w.sync(&sh); assert_eq!(log.lock().unwrap().len(), n, "not faster than every 15 seconds"); w.put = None; sh.live.lock().unwrap().away = true; w.sync(&sh); assert_eq!(*me.lock().unwrap(), ("Listening to Next - Bo".into(), "busy".into(), false));
        // Do not disturb, set in VRChat itself while the music was on, stays through the next song.
        sh.live.lock().unwrap().away = false; w.put = None; w.sync(&sh); assert_eq!(me.lock().unwrap().1, "join me"); me.lock().unwrap().1 = "ask me".into(); sh.live.lock().unwrap().media.title = "Third".into(); w.put = None; w.sync(&sh); assert_eq!(*me.lock().unwrap(), ("Listening to Third - Bo".into(), "ask me".into(), false)); me.lock().unwrap().1 = "join me".into(); sh.live.lock().unwrap().away = true; w.put = None; w.sync(&sh); assert_eq!(me.lock().unwrap().1, "busy"); assert_eq!(w.api.pass.own.as_ref().unwrap().status, "join me");
        // Leaving puts it back, but not over something new. Then the song is there again for the next part.
        let a = LAST.lock().unwrap().clone().unwrap(); assert!(restore(&a)); assert_eq!(*me.lock().unwrap(), ("my own words".into(), "join me".into(), false)); *me.lock().unwrap() = ("something new".into(), "busy".into(), false); assert!(restore(&a)); assert_eq!(*me.lock().unwrap(), ("something new".into(), "join me".into(), false)); *me.lock().unwrap() = ("Listening to Third - Bo".into(), "busy".into(), false);
        // Adding another account that does not work out leaves this one signed in.
        w.login(&sh, "other", "wrong"); assert_eq!((see(&|s| s.phase.into()).as_str(), w.api.pass.id.as_str()), ("on", "usr_me00")); assert!(see(&|s| s.msg.clone()).contains("not right"));
        // After a crash the own words are still known.
        let k = Keys::load(); let mut b = Work { api: Api { pass: k.all[0].clone(), ..Default::default() }, keys: k, ..Default::default() }; b.hello(&sh); { let mut s = sh.settings.lock().unwrap(); s.x.vrc.sync = false; s.x.vrc.busy = false; } b.sync(&sh); assert_eq!(*me.lock().unwrap(), ("my own words".into(), "join me".into(), false)); assert!(Keys::load().all[0].own.is_none());
        // Asked to slow down: nothing more is sent for a while.
        w.load(&sh, "users:x", false); let n = log.lock().unwrap().len(); w.load(&sh, "users:y", false); assert_eq!(log.lock().unwrap().len(), n); w.api.wait = None; me.lock().unwrap().2 = true; w.hello(&sh); assert_eq!(see(&|s| s.phase.into()), ""); let k = Keys::load(); assert!(k.all[0].auth.is_empty() && k.on.is_empty() && k.all[0].name == "Robin"); w.act(&sh, &j!({"do": "forget", "id": "usr_me00"})); assert!(!Keys::file().exists()); std::env::remove_var("PHOENIX_VRCAPI");
    }
}
