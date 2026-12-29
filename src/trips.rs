//! Worlds, portals, videos, photos and people, read from this PC. Nothing here goes online, and no photo is ever changed.
use crate::engine::Shared;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
/// Entries kept of each kind, photos shown, rows on a page.
const KEEP: usize = 5000;
const PHOTOS: usize = 120;
const PAGE: usize = 40;
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { pub on: bool, /// Remember the names of people met.
    pub people: bool }
impl Default for Cfg { fn default() -> Self { Cfg { on: false, people: true } } }
impl Cfg { pub fn fix(&mut self) {} }
#[derive(Default)]
pub struct State { ask: Ask, seen: Option<Instant>, todo: Vec<Do>, view: Value, msg: String }
#[derive(Clone, Default, PartialEq)]
struct Ask { tab: String, find: String, by: bool, page: usize, all: bool }
#[derive(Clone, PartialEq)]
enum Do { Export, Clear, Big(u32) }
/// The window tells every few seconds that the page is open. Without it nothing is prepared.
fn open(seen: Option<Instant>, secs: u64) -> bool { seen.map(|t| t.elapsed() < Duration::from_secs(secs)).unwrap_or(false) }
pub fn json(t: &State, _: &Cfg) -> Value { if open(t.seen, 8) { j!({"view": t.view, "msg": t.msg}) } else { j!({}) } }
/// view{tab,find,by,page,all}, open{i}, folder{i}, folders, big{i}, world{id}, export, clear
pub fn command(sh: &Shared, what: &str, v: &Value) {
    let i = v["i"].as_u64().unwrap_or(u64::MAX).min(u32::MAX as u64) as u32;
    let todo = |d: Do| { let mut l = sh.live.lock().unwrap(); if l.x.trips.todo.len() < 20 { l.x.trips.todo.push(d); } };
    match what {
        "view" => {
            let ask = Ask { tab: v["tab"].as_str().unwrap_or("photos").chars().take(12).collect(), find: tidy(v["find"].as_str().unwrap_or(""), 60).to_lowercase(), by: v["by"] == true, page: v["page"].as_u64().unwrap_or(0).min(KEEP as u64) as usize, all: v["all"] == true };
            let mut l = sh.live.lock().unwrap(); let t = &mut l.x.trips; if !open(t.seen, 8) { t.msg.clear(); } t.ask = ask; t.seen = Some(Instant::now());
        }
        // The page only ever names a photo by its number; where it is comes from our own list.
        "open" => if let Some(p) = path_of(i) { std::thread::spawn(move || crate::win::open(&p.to_string_lossy())); },
        "folder" => if let Some(p) = path_of(i) { std::thread::spawn(move || show_file(&p)); },
        "folders" => { std::thread::spawn(|| if let Some(d) = pictures().filter(|d| d.is_dir()) { crate::win::open(&d.to_string_lossy()); }); }
        "big" => todo(Do::Big(i)),
        "world" => { let id = v["id"].as_str().unwrap_or(""); if world_id(id).as_deref() == Some(id) { let u = format!("https://vrchat.com/home/world/{id}"); std::thread::spawn(move || crate::win::open(&u)); } }
        "export" => todo(Do::Export), "clear" => todo(Do::Clear), _ => {}
    }
}

// Times are seconds since 1970 by the PC's own clock on the wall, the way VRChat writes them.
fn day_number(y: i64, m: i64, d: i64) -> i64 { let y = if m <= 2 { y - 1 } else { y }; let era = y.div_euclid(400); let yoe = y - era * 400; let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1; era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468 }
/// "2026.12.23 00:38:01", with any single sign between the numbers.
fn stamp(b: &[u8]) -> Option<i64> {
    if b.len() < 19 { return None; }
    let n = |a: usize, z: usize| b[a..z].iter().try_fold(0i64, |s, c| if c.is_ascii_digit() { Some(s * 10 + (*c - b'0') as i64) } else { None });
    if [4, 7, 10, 13, 16].iter().any(|i| b[*i].is_ascii_alphanumeric()) { return None; }
    let (y, mo, d, h, m, s) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?);
    if !(2000..2200).contains(&y) || !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || m > 59 || s > 60 { return None; }
    Some(day_number(y, mo, d) * 86400 + h * 3600 + m * 60 + s)
}
fn date(at: i64) -> String {
    let (z, t) = (at.div_euclid(86400) + 719468, at.rem_euclid(86400)); let era = z.div_euclid(146097); let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 }); let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
}
/// Text from the log without anything that could upset the page or a spreadsheet.
fn tidy(s: &str, max: usize) -> String { s.trim().chars().filter(|c| !c.is_control() && !matches!(*c as u32, 0x200e | 0x200f | 0x202a..=0x202e | 0x2066..=0x2069 | 0xfeff)).take(max).collect::<String>().trim().to_string() }
/// wrld_ and a number like 4432ea9b-729c-46e3-8eaf-846aa0a37fdd. What comes after it names people, so it is left out.
fn world_id(s: &str) -> Option<String> {
    let id: String = s.strip_prefix("wrld_")?.chars().take_while(|c| c.is_ascii_hexdigit() || *c == '-').take(37).collect();
    if id.len() == 36 && id.split('-').map(|p| p.len()).eq([8, 4, 4, 4, 12]) { Some(format!("wrld_{id}")) } else { None }
}
fn link(s: &str) -> Option<String> { let s = s.trim(); let l = s.to_ascii_lowercase(); if s.len() <= 1000 && ["https://", "http://", "rtspt://", "rtsp://"].iter().any(|p| l.starts_with(p) && l.len() > p.len() + 2) && !s.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '<' | '>' | '\\')) { Some(s.into()) } else { None } }

#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
struct Visit { at: i64, secs: i64, world: String, id: String, met: u32 }
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
struct Thing { at: i64, world: String, #[serde(skip_serializing_if = "String::is_empty")] text: String }
/// Everything that is kept, and how far the log has been read.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Book { visits: Vec<Visit>, portals: Vec<Thing>, videos: Vec<Thing>, people: Vec<Thing>, file: String, at: u64, open: bool, me: String, /// It was switched off for a while; what happened then is not looked up later.
    paused: bool, #[serde(skip)] here: HashSet<String>, #[serde(skip)] next: Option<(i64, String)> }
fn cut<T>(v: &mut Vec<T>) { if v.len() > KEEP { v.drain(..v.len() - KEEP); } }
impl Book {
    fn fix(&mut self) {
        let now = 4_102_444_800; // 2100
        for v in &mut self.visits { v.at = v.at.clamp(0, now); v.secs = v.secs.clamp(0, 7 * 86400); v.world = tidy(&v.world, 80); v.id = world_id(&v.id).unwrap_or_default(); }
        for (l, max) in [(&mut self.portals, 0), (&mut self.videos, 1000), (&mut self.people, 64)] { for t in l.iter_mut() { t.at = t.at.clamp(0, now); t.world = tidy(&t.world, 80); t.text = tidy(&t.text, max); } }
        self.videos.retain(|t| link(&t.text).is_some()); self.people.retain(|t| !t.text.is_empty());
        self.visits.sort_by_key(|v| v.at); for l in [&mut self.portals, &mut self.videos, &mut self.people] { l.sort_by_key(|t| t.at); }
        self.trim(); if self.visits.is_empty() { self.open = false; }
        self.file = tidy(&self.file, 100); self.me = tidy(&self.me, 64);
        if self.open { let at = self.visits.last().map(|v| v.at).unwrap_or(0); self.here = self.people.iter().filter(|p| p.at >= at).map(|p| p.text.clone()).collect(); }
    }
    fn trim(&mut self) { cut(&mut self.visits); cut(&mut self.portals); cut(&mut self.videos); cut(&mut self.people); }
    fn count(&self) -> usize { self.visits.len() + self.portals.len() + self.videos.len() + self.people.len() }
    /// The little that changes while nothing happens: how far the log was read, whose it is, and how long the last visit was.
    fn tail(&self) -> Tail { (self.file.clone(), self.at, self.me.clone(), self.visits.last().map(|v| v.secs).unwrap_or(0)) }
    fn catch_up(&mut self, t: Tail) { (self.file, self.at, self.me) = (t.0, t.1, t.2); if let Some(v) = self.visits.last_mut() { v.secs = t.3; } }
    fn close(&mut self) { self.open = false; self.here.clear(); }
    /// The first time, the person was already counted like anybody else, so that is taken back.
    fn i_am(&mut self, n: &str) -> bool {
        self.me = tidy(n, 64); if !self.open || !self.here.remove(&self.me) { return false; } let Some(v) = self.visits.last_mut() else { return false }; v.met = v.met.saturating_sub(1);
        let at = v.at; if let Some(i) = self.people.iter().rposition(|p| p.at >= at && p.text == self.me) { self.people.remove(i); } true
    }
    /// One line of VRChat's log. True when something worth keeping changed.
    fn line(&mut self, line: &str, people: bool) -> bool {
        let Some(at) = line.as_bytes().get(..19).and_then(stamp) else { return false };
        if self.open { if let Some(v) = self.visits.last_mut() { v.secs = v.secs.max((at - v.at).clamp(0, 7 * 86400)); } }
        // The message itself has to start this way, so text printed by a world does not count.
        let Some(m) = line.get(19..).and_then(|r| r.split_once("-  ")).filter(|x| x.0.len() < 24).map(|x| x.1.trim()) else { return false };
        if let Some(r) = m.strip_prefix("[Behaviour] ") {
            if let Some(n) = r.strip_prefix("Entering Room: ") {
                let id = self.next.take().filter(|n| (0..=30).contains(&(at - n.0))).map(|n| n.1).unwrap_or_default(); self.close();
                self.visits.push(Visit { at, secs: 0, world: tidy(n, 80), id, met: 0 }); cut(&mut self.visits); self.open = true; true
            } else if let Some(id) = r.strip_prefix("Joining ").and_then(world_id) {
                match self.visits.last_mut().filter(|v| v.id.is_empty() && (0..=30).contains(&(at - v.at))) { Some(v) if self.open => { v.id = id; true } _ => { self.next = Some((at, id)); false } }
            } else if r.starts_with("OnLeftRoom") { let o = self.open; self.close(); o
            } else if let Some(n) = r.strip_prefix("OnPlayerJoined ") {
                let p = tidy(&crate::radar::person(n), 64);
                if !self.open || p.is_empty() || p == self.me || self.here.len() > 1000 || !self.here.insert(p.clone()) { return false; }
                let Some(v) = self.visits.last_mut() else { return false }; v.met += 1;
                if people { let world = v.world.clone(); self.people.push(Thing { at, world, text: p }); cut(&mut self.people); } true
            } else if r.starts_with("Instantiated a (Clone [") && r.contains("] Portals/PortalInternalDynamic)") {
                let world = self.world(); self.portals.push(Thing { at, world, text: String::new() }); cut(&mut self.portals); true
            } else if let Some(n) = crate::radar::own(m) { self.i_am(&n)
            } else { false }
        } else if let Some(n) = crate::radar::own(m) { self.i_am(&n)
        } else if m.starts_with("VRCApplication: ") && m.contains("ApplicationQuit") { let o = self.open; self.close(); o
        } else {
            let u = m.strip_prefix("[Video Playback] Attempting to resolve URL '").or_else(|| m.strip_prefix("[Video Playback] Resolving URL '")).and_then(|r| r.split('\'').next())
                .or_else(|| if m.starts_with('[') && m.find("USharpVideo").map(|i| i < 24).unwrap_or(false) { m.split_once("] Started video load for URL: ").map(|x| x.1.split(", requested by").next().unwrap_or("")) } else { None });
            let Some(u) = u.and_then(link) else { return false };
            // Players say the same link several times while it loads.
            if self.videos.iter().rev().take(5).any(|t| t.text == u && (0..600).contains(&(at - t.at))) { return false; }
            let world = self.world(); self.videos.push(Thing { at, world, text: u }); cut(&mut self.videos); true
        }
    }
    fn world(&self) -> String { if self.open { self.visits.last().map(|v| v.world.clone()).unwrap_or_default() } else { String::new() } }
    /// Reads what VRChat added, oldest file first, a piece at a time. Says whether something changed and whether there is more to read.
    fn follow(&mut self, dir: &Path, people: bool, rest: &mut Vec<u8>) -> (bool, bool) {
        let all = logs(dir); let mut new = false;
        if self.file.is_empty() || !all.contains(&self.file) {
            let Some(n) = all.iter().find(|n| **n > self.file) else { return (false, false) };
            self.file = n.clone(); self.at = 0; self.close(); rest.clear();
        }
        let Ok(mut f) = std::fs::File::open(dir.join(&self.file)) else { return (false, false) };
        self.at = self.at.min(f.metadata().map(|m| m.len()).unwrap_or(0));
        for _ in 0..8 {
            let mut b = vec![0u8; 1 << 20]; if f.seek(SeekFrom::Start(self.at + rest.len() as u64)).is_err() { break; }
            let n = f.read(&mut b).unwrap_or(0);
            if n == 0 {
                let Some(n) = all.iter().find(|n| **n > self.file) else { return (new, false) };
                self.file = n.clone(); self.at = 0; self.close(); rest.clear(); return (new, true);
            }
            rest.extend_from_slice(&b[..n]);
            let Some(end) = rest.iter().rposition(|c| *c == b'\n') else { if rest.len() > 4 << 20 { self.at += rest.len() as u64; rest.clear(); } continue };
            for l in String::from_utf8_lossy(&rest[..=end]).lines() { new |= self.line(l, people); }
            rest.drain(..=end); self.at += end as u64 + 1;
        }
        (new, true)
    }
    /// Passes over everything already in the log.
    fn skip(&mut self, dir: &Path, rest: &mut Vec<u8>) { rest.clear(); self.close(); if let Some(n) = logs(dir).pop() { self.at = std::fs::metadata(dir.join(&n)).map(|m| m.len()).unwrap_or(0); self.file = n; } }
    fn csv(&self) -> String {
        let mut v: Vec<(i64, &str, &str, &str, String)> = vec![];
        for x in &self.visits { v.push((x.at, "World", &x.world, &x.id, (x.secs / 60).to_string())); }
        for (k, l) in [("Portal", &self.portals), ("Video", &self.videos), ("Person", &self.people)] { for x in l { v.push((x.at, k, &x.world, &x.text, String::new())); } }
        v.sort_by_key(|x| x.0);
        let cell = |s: &str| { let s = if s.starts_with(['=', '+', '-', '@', '\t']) { format!("'{s}") } else { s.to_string() }; format!("\"{}\"", s.replace('"', "\"\"")) };
        let mut o = String::from("\u{feff}Time,What,World,\"Name, link or world id\",Minutes\r\n");
        for x in v { o += &format!("{},{},{},{},{}\r\n", date(x.0), x.1, cell(x.2), cell(x.3), x.4); }
        o
    }
}
fn logs(dir: &Path) -> Vec<String> { let mut v: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.starts_with("output_log") && n.ends_with(".txt") && n.len() < 100).collect(); v.sort(); v }
fn file() -> PathBuf { crate::log::dir().join("trips.json") }
fn load() -> Book {
    let p = file(); let Ok(m) = std::fs::metadata(&p) else { return Book::default() };
    let b = if m.len() > 32 << 20 { None } else { std::fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Book>(&b).ok()) };
    match b { Some(mut b) => { b.fix(); b } None => { crate::log::write("trips.json could not be read, so it was set aside"); let _ = std::fs::rename(&p, p.with_file_name("trips-broken.json")); Book::default() } }
}
/// How far the log was read when only that changed since the last save.
type Tail = (String, u64, String, i64);
static TAIL: std::sync::Mutex<Option<Tail>> = std::sync::Mutex::new(None);
/// The app is closing.
pub fn bye() { let t = TAIL.lock().unwrap().take(); if let Some(t) = t { let mut b = load(); b.catch_up(t); save(&b); } }
fn save(b: &Book) -> bool { *TAIL.lock().unwrap() = None; let (p, t) = (file(), file().with_extension("tmp")); let ok = serde_json::to_vec(b).ok().map(|v| std::fs::write(&t, v).is_ok() && std::fs::rename(&t, &p).is_ok()).unwrap_or(false); if !ok { crate::log::write("trips.json could not be saved"); } ok }

// Photos
#[derive(Clone)]
struct Photo { i: u32, at: i64, path: PathBuf, small: Small }
#[derive(Clone)]
enum Small { No, Bad, Yes(Arc<Vec<u8>>) }
#[derive(Default)]
struct Pics { list: Vec<Photo>, ids: HashMap<PathBuf, u32>, last: u32, big: Option<(u32, Arc<Vec<u8>>)>, /// The one asked for last.
    want: u32, busy: bool }
static PICS: Mutex<Option<Pics>> = Mutex::new(None);
fn pics<T>(f: impl FnOnce(&mut Pics) -> T) -> T { f(PICS.lock().unwrap().get_or_insert_with(Pics::default)) }
fn path_of(i: u32) -> Option<PathBuf> { pics(|p| p.list.iter().find(|x| x.i == i).map(|x| x.path.clone())) }
/// A preview for the window: /photo/12 is small, /photo/12b big. Only ones that are already made.
pub fn picture(path: &str) -> Option<Vec<u8>> {
    let n = path.strip_prefix("/photo/")?;
    let b = pics(|p| match n.strip_suffix('b') { Some(n) => { let i: u32 = n.parse().ok()?; p.big.as_ref().filter(|b| b.0 == i).map(|b| b.1.clone()) } None => { let i: u32 = n.parse().ok()?; p.list.iter().find(|x| x.i == i).and_then(|x| if let Small::Yes(b) = &x.small { Some(b.clone()) } else { None }) } });
    b.map(|b| b.to_vec())
}
/// Where VRChat saves pictures: its own setting if there is one, else Pictures\VRChat.
fn pictures() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("PHOENIX_PICS") { return Some(p.into()); }
    let c = crate::radar::folder()?.join("config.json");
    let own = std::fs::metadata(&c).ok().filter(|m| m.len() < 1 << 20).and_then(|_| std::fs::read(&c).ok()).and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v["picture_output_folder"].as_str().map(PathBuf::from)).filter(|p| p.is_absolute() && p.is_dir());
    own.or_else(|| home().map(|p| p.join("VRChat")))
}
#[cfg(windows)]
fn home() -> Option<PathBuf> {
    use windows::Win32::{System::Com::CoTaskMemFree, UI::Shell::*};
    unsafe { let p = SHGetKnownFolderPath(&FOLDERID_Pictures, KF_FLAG_DEFAULT, None).ok()?; let t = p.to_string().ok(); CoTaskMemFree(Some(p.0 as *const _)); t.map(PathBuf::from) }
}
#[cfg(not(windows))]
fn home() -> Option<PathBuf> { None }
/// True for a file that OneDrive would have to download first.
#[cfg(windows)]
fn away(p: &Path) -> bool { use std::os::windows::fs::MetadataExt; std::fs::metadata(p).map(|m| m.file_attributes() & 0x40_1000 != 0).unwrap_or(true) }
#[cfg(not(windows))]
fn away(p: &Path) -> bool { !p.exists() }
#[cfg(windows)]
pub fn show_file(p: &Path) { use std::os::windows::process::CommandExt; let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", p.display())).spawn(); }
#[cfg(not(windows))]
pub fn show_file(p: &Path) { crate::win::open(&p.to_string_lossy()); }
/// When a photo was taken, from its name. Anything VRChat did not name is not shown.
fn taken(name: &str) -> Option<i64> {
    if !name.starts_with("VRChat_") || !name.to_ascii_lowercase().ends_with(".png") { return None; }
    (0..name.len().saturating_sub(18)).find_map(|i| stamp(&name.as_bytes()[i..]))
}
/// The newest photos, newest first.
fn find(root: &Path) -> Vec<(i64, PathBuf)> {
    let (mut v, mut dirs, mut files) = (vec![], vec![(root.to_path_buf(), 0)], 0usize);
    let mut seen = 0;
    while let Some((d, deep)) = dirs.pop() {
        seen += 1; if seen > 2000 { break; }
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            files += 1; if files > 200_000 { break; }
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() { if deep < 3 { dirs.push((e.path(), deep + 1)); } } else if t.is_file() { if let Some(at) = e.file_name().to_str().and_then(taken) { v.push((at, e.path())); } }
        }
        if v.len() > PHOTOS * 20 { v.sort_by(|a: &(i64, PathBuf), b| b.cmp(a)); v.truncate(PHOTOS); }
    }
    v.sort_by(|a, b| b.cmp(a)); v.truncate(PHOTOS); v
}
fn rescan(found: Vec<(i64, PathBuf)>) -> bool {
    pics(|p| {
        if p.list.len() == found.len() && p.list.iter().zip(&found).all(|(a, b)| a.path == b.1) { return false; }
        let mut old: HashMap<PathBuf, Small> = p.list.drain(..).map(|x| (x.path, x.small)).collect();
        let keep: HashSet<&PathBuf> = found.iter().map(|f| &f.1).collect(); p.ids.retain(|k, _| keep.contains(k));
        for (at, path) in found { let i = match p.ids.get(&path) { Some(i) => *i, None => { p.last += 1; p.ids.insert(path.clone(), p.last); p.last } }; let small = old.remove(&path).unwrap_or(Small::No); p.list.push(Photo { i, at, path, small }); }
        true
    })
}
/// Reads a picture row by row and makes a small copy, so even an 8K photo needs little memory.
fn shrink(r: impl Read, max: (usize, usize)) -> Option<Vec<u8>> {
    let mut d = png::Decoder::new_with_limits(r, png::Limits { bytes: 64 << 20 }); d.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = d.read_info().ok()?; let (w, h, laced) = { let i = r.info(); (i.width as usize, i.height as usize, i.interlaced) };
    if laced || w == 0 || h == 0 || w > 20000 || h > 20000 { return None; }
    let k = (max.0 as f64 / w as f64).min(max.1 as f64 / h as f64).min(1.0); let (ow, oh) = (((w as f64 * k).round() as usize).max(1), ((h as f64 * k).round() as usize).max(1));
    let n = r.output_color_type().0.samples(); let (mut sum, mut out) = (vec![[0u32; 4]; ow], Vec::with_capacity(ow * oh * 3)); let mut row = 0;
    for y in 0..h {
        let line = r.next_row().ok()??; let to = y * oh / h;
        if to != row { flush(&mut sum, &mut out); row = to; }
        for (x, p) in line.data().chunks_exact(n).take(w).enumerate() { let s = &mut sum[x * ow / w]; let (a, b, c) = if n >= 3 { (p[0], p[1], p[2]) } else { (p[0], p[0], p[0]) }; s[0] += a as u32; s[1] += b as u32; s[2] += c as u32; s[3] += 1; }
    }
    flush(&mut sum, &mut out); if out.len() != ow * oh * 3 { return None; }
    let mut o = vec![];
    { let mut e = png::Encoder::new(&mut o, ow as u32, oh as u32); e.set_color(png::ColorType::Rgb); e.set_depth(png::BitDepth::Eight); e.set_compression(png::Compression::Fast); e.set_filter(png::FilterType::Paeth); let mut w = e.write_header().ok()?; w.write_image_data(&out).ok()?; }
    Some(o)
}
fn flush(sum: &mut [[u32; 4]], out: &mut Vec<u8>) { for s in sum.iter_mut() { let n = s[3].max(1); out.extend_from_slice(&[(s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8]); *s = [0; 4]; } }
fn make(p: &Path, max: (usize, usize)) -> Option<Vec<u8>> { shrink(std::io::BufReader::with_capacity(1 << 16, std::fs::File::open(p).ok()?), max) }
/// Makes missing previews on a thread of its own, for the first `n` photos.
fn previews(n: usize) {
    let go = pics(|p| { if p.busy || !p.list.iter().take(n).any(|x| matches!(x.small, Small::No)) { false } else { p.busy = true; true } }); if !go { return; }
    std::thread::spawn(move || {
        while let Some((i, path)) = pics(|p| { let x = p.list.iter().take(n).find(|x| matches!(x.small, Small::No)).map(|x| (x.i, x.path.clone())); if x.is_none() { p.busy = false; } x }) {
            let b = if away(&path) { None } else { make(&path, (420, 540)) };
            pics(|p| if let Some(x) = p.list.iter_mut().find(|x| x.i == i) { x.small = b.map(|b| Small::Yes(Arc::new(b))).unwrap_or(Small::Bad); });
            std::thread::sleep(Duration::from_millis(5));
        }
    });
}

/// What the page shows. Only one page of rows at a time.
fn view(b: &Book, ask: &Ask, photos: &[(u32, i64, u8)], big: u32, busy: bool, note: &str) -> Value {
    let hit = |w: &[&str]| ask.find.is_empty() || w.iter().any(|t| t.to_lowercase().contains(&ask.find));
    let last = b.visits.len().saturating_sub(1);
    let visit = |(i, v): (usize, &Visit)| j!({"at": v.at, "world": v.world, "id": v.id, "secs": v.secs, "met": v.met, "now": b.open && i == last});
    let thing = |t: &Thing| j!({"at": t.at, "world": t.world, "text": t.text});
    let mut rows: Vec<Value> = vec![]; let mut total = 0; let (from, to) = (ask.page * PAGE, (ask.page + 1) * PAGE);
    let mut put = |f: &mut dyn FnMut() -> Value| { if (from..to).contains(&total) { rows.push(f()); } total += 1; };
    match ask.tab.as_str() {
        "worlds" if ask.by => {
            let mut at: HashMap<&str, usize> = HashMap::new(); let mut v: Vec<(&Visit, i64, u32)> = vec![];
            for x in b.visits.iter().rev().filter(|x| hit(&[&x.world])) { let k = if x.id.is_empty() { x.world.as_str() } else { x.id.as_str() }; match at.get(k) { Some(i) => { v[*i].1 += x.secs; v[*i].2 += 1; } None => { at.insert(k, v.len()); v.push((x, x.secs, 1)); } } }
            v.sort_by(|a, b| b.1.cmp(&a.1)); for x in &v { put(&mut || j!({"at": x.0.at, "world": x.0.world, "id": x.0.id, "secs": x.1, "times": x.2})); }
        }
        "worlds" => for x in b.visits.iter().enumerate().rev().filter(|x| hit(&[&x.1.world])) { put(&mut || visit(x)); },
        "portals" => for x in b.portals.iter().rev().filter(|x| hit(&[&x.world])) { put(&mut || { let mut v = thing(x); if let Some(n) = b.visits.iter().find(|n| n.at > x.at && n.at - x.at <= 120) { v["then"] = j!(n.world); } v }); },
        "videos" => for x in b.videos.iter().rev().filter(|x| hit(&[&x.world, &x.text])) { put(&mut || thing(x)); },
        "people" => {
            let mut at: HashMap<&str, usize> = HashMap::new(); let mut v: Vec<(&Thing, u32)> = vec![];
            for x in b.people.iter().rev().filter(|x| hit(&[&x.text, &x.world])) { match at.get(x.text.as_str()) { Some(i) => v[*i].1 += 1, None => { at.insert(&x.text, v.len()); v.push((x, 1)); } } }
            for x in &v { put(&mut || { let mut o = thing(x.0); o["times"] = j!(x.1); o }); }
        }
        _ => {}
    }
    let mut o = j!({"tab": ask.tab, "find": ask.find, "by": ask.by, "page": ask.page, "size": PAGE, "total": total, "rows": rows, "busy": busy, "note": note, "kept": b.count(), "worlds": b.visits.len(), "portals": b.portals.len(), "videos": b.videos.len(), "people": b.people.len()});
    if ask.tab == "photos" {
        let mut v: Vec<Value> = vec![]; let mut n = 0;
        for (i, at, ok) in photos { let w = place(b, *at); if hit(&[w]) { n += 1; if ask.all || v.len() < 8 { v.push(j!({"i": i, "at": at, "world": w, "ok": ok})); } } }
        o["photos"] = j!(v); o["total"] = j!(n); o["big"] = j!(big);
        o["recent"] = j!(b.visits.iter().enumerate().rev().take(4).map(visit).collect::<Vec<_>>()); o["played"] = j!(b.videos.iter().rev().take(4).map(thing).collect::<Vec<_>>());
    }
    o
}
/// The world somebody was in at that time.
fn place(b: &Book, at: i64) -> &str { let i = b.visits.partition_point(|v| v.at <= at); if i == 0 { return ""; } let v = &b.visits[i - 1]; if at <= v.at + v.secs + if b.open && i == b.visits.len() { 600 } else { 5 } { &v.world } else { "" } }

pub fn run(sh: Shared) {
    if cfg!(feature = "quest") { return; }
    let (mut b, mut rest) = (load(), vec![]); let mut moved = false; let (mut dirty, mut saved, mut read, mut scan) = (false, Instant::now(), None::<Instant>, None::<Instant>);
    let (mut shown, mut fresh, mut more, mut sig) = (Ask::default(), true, false, (0u32, 0usize, false)); let mut no_folder = false;
    loop {
        std::thread::sleep(Duration::from_millis(250));
        let cfg = sh.settings.lock().unwrap().x.trips.clone();
        let (ask, seen, todo) = { let mut l = sh.live.lock().unwrap(); let t = &mut l.x.trips; (t.ask.clone(), t.seen, std::mem::take(&mut t.todo)) };
        let dir = crate::radar::folder();
        for d in todo {
            let msg = match d {
                Do::Clear => { let (me, file, at) = (b.me.clone(), b.file.clone(), b.at); b = Book { me, file, at, paused: !cfg.on, ..Default::default() }; if let Some(d) = &dir { b.skip(d, &mut rest); } dirty = false; fresh = true; saved = Instant::now(); let _ = std::fs::remove_file(crate::log::dir().join("trips-broken.json")); if save(&b) { "Everything is cleared. Your photos were not touched." } else { "This could not be cleared. Try again in a moment." } }
                Do::Export => { let d = crate::log::dir().join("exports"); let p = d.join(format!("Phoenix VR trips {}.csv", crate::win::stamp().replace(':', "-"))); if std::fs::create_dir_all(&d).is_ok() && std::fs::write(&p, b.csv()).is_ok() { show_file(&p); "Exported. The folder with the file is open." } else { "The file could not be written." } }
                Do::Big(i) => { if cfg.on { if let Some(p) = path_of(i) { pics(|p| p.want = i); std::thread::spawn(move || if !away(&p) { if let Some(x) = make(&p, (1280, 800)) { pics(|p| if p.want == i { p.big = Some((i, Arc::new(x))); }); } }); } } continue; }
            };
            sh.live.lock().unwrap().x.trips.msg = msg.into();
        }
        let look = open(seen, 8);
        if !cfg.on {
            if !b.paused && (!b.file.is_empty() || b.count() > 0) { b.paused = true; b.close(); rest.clear(); save(&b); dirty = false; }
            pics(|p| if !p.list.is_empty() { *p = Pics { last: p.last, busy: p.busy, ..Default::default() }; }); scan = None; fresh = true;
            if look { sh.live.lock().unwrap().x.trips.view = j!({"kept": b.count()}); } continue;
        }
        if b.paused { b.paused = false; if let Some(d) = &dir { b.skip(d, &mut rest); } dirty = true; }
        if more || read.map(|t| t.elapsed() > Duration::from_secs(2)).unwrap_or(true) {
            read = Some(Instant::now());
            if let Some(d) = &dir { let file = b.file.clone(); let was = (b.at, more); let r = b.follow(d, cfg.people, &mut rest); more = r.1; fresh |= r.0 || was != (b.at, more); dirty |= r.0 || file != b.file; moved |= was.0 != b.at; *TAIL.lock().unwrap() = (moved && !dirty).then(|| b.tail()); }
        }
        if (dirty || moved) && saved.elapsed() > Duration::from_secs(if dirty { 30 } else { 300 }) && !more { dirty = false; moved = false; saved = Instant::now(); save(&b); }
        if !look { if !open(seen, 60) { pics(|p| { p.big = None; for x in &mut p.list { x.small = Small::No; } }); } fresh = true; continue; }
        if ask.tab == "photos" {
            if scan.map(|t| t.elapsed() > Duration::from_secs(6)).unwrap_or(true) { let p = pictures().filter(|p| p.is_dir()); no_folder = p.is_none(); fresh |= rescan(p.map(|p| find(&p)).unwrap_or_default()); scan = Some(Instant::now()); }
            // With a search, any photo can end up on the page.
            previews(if ask.all || !ask.find.is_empty() { PHOTOS } else { 8 });
        }
        let (list, big) = pics(|p| (p.list.iter().map(|x| (x.i, x.at, match x.small { Small::No => 0, Small::Bad => 2, Small::Yes(_) => 1 })).collect::<Vec<_>>(), p.big.as_ref().map(|b| b.0).unwrap_or(0)));
        let now = (big, list.iter().filter(|x| x.2 > 0).count(), no_folder);
        if fresh || ask != shown || now != sig {
            let v = view(&b, &ask, &list, big, more, if no_folder { "no_photos" } else { "" }); (shown, fresh, sig) = (ask, false, now);
            sh.live.lock().unwrap().x.trips.view = v;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const W: &str = "wrld_4432ea9b-729c-46e3-8eaf-846aa0a37fdd";
    fn book(v: &[&str]) -> Book { let mut b = Book::default(); for x in v { b.line(&format!("2026.12.25 {}", x.replacen(' ', " Debug      -  ", 1)), true); } b }
    #[test] fn not_met_myself() {
        let b = book(&["22:00:05 [Behaviour] Entering Room: A", "22:00:09 [Behaviour] OnPlayerJoined Alex (usr_1)", "22:00:09 [Behaviour] OnPlayerJoined Robin (usr_2)", "22:00:09 [Behaviour] Initialized PlayerAPI \"Alex\" is local", "22:10:00 [Behaviour] Entering Room: B", "22:10:09 [Behaviour] OnPlayerJoined Alex (usr_1)", "22:10:09 [Behaviour] Initialized PlayerAPI \"Alex\" is local"]);
        assert_eq!(b.visits.iter().map(|v| v.met).collect::<Vec<_>>(), [1, 0]); assert_eq!(b.people.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(), ["Robin"]);
    }
    fn night() -> Book { book(&["22:00:00 User Authenticated: Alex (usr_1)", "22:00:05 [Behaviour] Entering Room: Night Rooftop", &format!("22:00:05 [Behaviour] Joining {W}:123~private(usr_9)~region(eu)"), "22:00:06 [Behaviour] Joining or Creating Room: Night Rooftop", "22:00:09 [Behaviour] OnPlayerJoined Alex (usr_1)", "22:00:09 [Behaviour] OnPlayerJoined Sam (x) (usr_2)", "22:05:00 [Behaviour] OnPlayerJoined Sam (x) (usr_2)",
        "22:10:00 [Video Playback] Attempting to resolve URL 'https://www.youtube.com/watch?v=abc'", "22:10:01 [Video Playback] Resolving URL 'https://www.youtube.com/watch?v=abc'", "22:10:02 [USharpVideo] Started video load for URL: https://www.youtube.com/watch?v=abc, requested by Sam", "22:10:03 [Video Playback] URL 'https://www.youtube.com/watch?v=abc' resolved to 'https://x.googlevideo.com/a'",
        "22:30:00 [Behaviour] Instantiated a (Clone [800004] Portals/PortalInternalDynamic)", "22:30:20 [Behaviour] OnLeftRoom", "22:30:40 [Behaviour] Entering Room: Rainy Cafe", "22:40:40 [Behaviour] OnPlayerJoined Robin"]) }
    #[test] fn reads_a_night() {
        let b = night(); assert_eq!((b.visits.len(), b.portals.len(), b.videos.len(), b.people.len()), (2, 1, 1, 2));
        assert_eq!((b.visits[0].world.as_str(), b.visits[0].id.as_str(), b.visits[0].secs, b.visits[0].met), ("Night Rooftop", W, 1815, 1)); assert_eq!((b.visits[1].secs, b.visits[1].id.as_str(), b.open), (600, "", true));
        assert_eq!(b.people[0].text, "Sam (x)"); assert_eq!(b.videos[0].world, "Night Rooftop"); assert!(!serde_json::to_string(&b).unwrap().contains("usr_"));
        // Some versions write the id first.
        let b = book(&[&format!("22:00:00 [Behaviour] Joining {W}:1"), "22:00:03 [Behaviour] Entering Room: A", "22:20:00 VRCApplication: HandleApplicationQuit at 9.5", "23:00:00 [Behaviour] OnPlayerJoined Late"]); assert_eq!((b.visits[0].id.as_str(), b.visits[0].secs, b.open, b.people.len()), (W, 1197, false, 0));
        let mut b = night(); let n = b.people.len(); b.line("2026.12.25 22:41:00 Debug      -  [Behaviour] OnPlayerJoined Kim (usr_4)", false); assert_eq!((b.people.len(), b.visits[1].met), (n, 2));
    }
    #[test] fn odd_lines() {
        let mut b = Book::default(); let junk = String::from_utf8_lossy(&[0xff, 0xfe, 0, 200, b'\t']).to_string();
        for x in ["", "x", "2026.12.25 22:00:00", "2026.13.45 99:99:99 Debug      -  [Behaviour] Entering Room: No", "2026.12.25 22:00:00 é-  [Behaviour] ", "2026é12.25 22:00:00", &junk, "2026.12.25 22:00:00 Log        -  a world says -  [Behaviour] Entering Room: Fake", "2026.12.25 22:00:00 Log        -  [Video Playback] Resolving URL 'javascript:alert(1)'", "2026.12.25 22:00:00 Log        -  [Video Playback] Resolving URL '"] { b.line(x, true); }
        assert_eq!(b.count(), 0);
        b.line(&format!("2026.12.25 22:00:00 Log        -  [Behaviour] Entering Room: \u{202e}<b>{}\u{7}", "é".repeat(400)), true); assert_eq!(b.visits[0].world.chars().count(), 80); assert!(b.visits[0].world.starts_with("<b>é"));
        b.line("2026.12.25 21:00:00 Log        -  x", true); assert_eq!(b.visits[0].secs, 0);
        assert!(world_id("wrld_x").is_none() && world_id("wrld_../../a").is_none() && world_id(&format!("{W}:1~private(usr_1)")).as_deref() == Some(W)); assert!(link("https://a.b/c?d=1").is_some() && link("file:///c:/x").is_none() && link("https://a b").is_none());
    }
    #[test] fn times() { let t = stamp(b"2026.12.23 00:38:01").unwrap(); assert_eq!(t, 20810 * 86400 + 2281); assert_eq!(date(t), "2026-12-23 00:38:01"); assert_eq!(date(stamp(b"2028-02-29_23-59-59").unwrap()), "2028-02-29 23:59:59");
        assert_eq!(taken("VRChat_2026-12-23_00-38-01.123_1920x1080.png"), Some(t)); assert_eq!(taken("VRChat_1920x1080_2026-12-23_00-38-01.123.png"), Some(t)); assert_eq!(taken("VRChat_é2026-12-23_00-38-01.png"), Some(t)); assert!(taken("bank 2026-12-23_00-38-01.png").is_none() && taken("VRChat_.png").is_none() && taken("VRChat_2026-12-23_00-38-01.exe").is_none()); }
    #[test] fn caps_and_broken() {
        let mut b = Book { visits: (0..KEEP as i64 + 50).map(|i| Visit { at: i, secs: -5, id: "bad".into(), ..Default::default() }).collect(), videos: vec![Thing { at: i64::MAX, world: "w".into(), text: "javascript:1".into() }], open: true, ..Default::default() };
        b.fix(); assert_eq!((b.visits.len(), b.visits[0].at, b.visits[0].secs, b.visits[0].id.as_str(), b.videos.len()), (KEEP, 50, 0, "", 0)); assert!(serde_json::from_str::<Book>("{\"visits\":3}").is_err()); assert!(serde_json::from_str::<Book>("{}").is_ok());
    }
    #[test] fn sheet_is_safe() { let mut b = night(); b.visits[0].world = "=cmd|' /C calc'!A0 \"x\"".into(); let c = b.csv(); assert!(c.contains("\"'=cmd|' /C calc'!A0 \"\"x\"\"\"")); assert!(c.contains("2026-12-25 22:00:05,World")); assert_eq!(c.lines().count(), 7); }
    #[test] fn catches_up() { let mut b = night(); let kept = serde_json::to_string(&b).unwrap(); b.at += 900; b.me = "Kova".into(); b.visits.last_mut().unwrap().secs += 60; let mut c: Book = serde_json::from_str(&kept).unwrap(); c.catch_up(b.tail()); assert_eq!(serde_json::to_string(&c).unwrap(), serde_json::to_string(&b).unwrap()); }
    #[test] fn follows_files() {
        let d = std::env::temp_dir().join(format!("phx-trips-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
        let l = |t: &str, m: &str| format!("2026.12.25 {t} Debug      -  [Behaviour] {m}\r\n"); let (one, two) = (d.join("output_log_2026-12-25_20-00-00.txt"), d.join("output_log_2026-12-25_22-00-00.txt"));
        std::fs::write(&one, l("20:00:00", "Entering Room: A") + &l("20:10:00", "x")).unwrap(); std::fs::write(&two, l("22:00:00", "Entering Room: B") + "2026.12.25 22:01:00 Debug      -  [Behaviour] Entering Ro").unwrap();
        let (mut b, mut r) = (Book::default(), vec![]); while b.follow(&d, true, &mut r).1 {} assert_eq!((b.visits.len(), b.visits[0].secs, b.open), (2, 600, true));
        // Half a line waits for its other half, also when the app was closed in between.
        let mut c: Book = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap(); c.fix(); let mut r2 = vec![];
        std::fs::OpenOptions::new().append(true).open(&two).map(|mut f| { use std::io::Write; f.write_all(b"om: C\r\n").unwrap(); }).unwrap();
        for (b, r) in [(&mut b, &mut r), (&mut c, &mut r2)] { while b.follow(&d, true, r).1 {} assert_eq!(b.visits.iter().map(|v| v.world.as_str()).collect::<Vec<_>>(), ["A", "B", "C"]); assert!(!b.follow(&d, true, r).0); }
        let mut e = Book::default(); e.skip(&d, &mut r); assert_eq!(e.follow(&d, true, &mut r), (false, false)); assert_eq!(e.count(), 0); let _ = std::fs::remove_dir_all(&d);
    }
    #[test] fn pages() {
        let b = night(); let ask = |tab: &str, find: &str, by| Ask { tab: tab.into(), find: find.into(), by, ..Default::default() }; let t = b.visits[0].at;
        let v = view(&b, &ask("photos", "", false), &[(3, b.visits[1].at + 60, 1), (2, t + 60, 0), (1, t - 60, 2)], 0, false, ""); assert_eq!(v["photos"][0]["world"], "Rainy Cafe"); assert_eq!(v["photos"][1]["world"], "Night Rooftop"); assert_eq!(v["photos"][2]["world"], ""); assert_eq!(v["recent"][0]["now"], true); assert_eq!(v["played"].as_array().unwrap().len(), 1);
        assert_eq!(view(&b, &ask("worlds", "rain", false), &[], 0, false, "")["total"], 1); assert_eq!(view(&b, &ask("portals", "", false), &[], 0, false, "")["rows"][0]["then"], "Rainy Cafe"); assert_eq!(view(&b, &ask("people", "", false), &[], 0, false, "")["rows"][0]["text"], "Robin");
        let mut b = Book { visits: (0..100).map(|i| Visit { at: i, secs: 60, world: format!("w{}", i % 2), ..Default::default() }).collect(), ..Default::default() }; b.fix(); let mut a = ask("worlds", "", false); a.page = 2; let v = view(&b, &a, &[], 0, false, ""); assert_eq!((v["rows"].as_array().unwrap().len(), v["total"].as_u64()), (20, Some(100)));
        let v = view(&b, &ask("worlds", "", true), &[], 0, false, ""); assert_eq!((v["total"].as_u64(), v["rows"][0]["secs"].as_i64(), v["rows"][0]["times"].as_u64()), (Some(2), Some(3000), Some(50)));
    }
    #[test] fn small_copies() {
        let make = |w: u32, h: u32, c: png::ColorType, n: usize| { let mut o = vec![]; { let mut e = png::Encoder::new(&mut o, w, h); e.set_color(c); e.set_depth(png::BitDepth::Eight); e.write_header().unwrap().write_image_data(&(0..w as usize * h as usize).flat_map(|_| [200u8, 100, 50, 255].into_iter().take(n)).collect::<Vec<_>>()).unwrap(); } o };
        for (c, n) in [(png::ColorType::Rgb, 3), (png::ColorType::Rgba, 4)] { let s = shrink(&make(1920, 1080, c, n)[..], (420, 540)).unwrap(); let mut r = png::Decoder::new(&s[..]).read_info().unwrap(); let mut b = vec![0; r.output_buffer_size()]; r.next_frame(&mut b).unwrap(); assert_eq!((r.info().width, r.info().height, &b[..3]), (420, 236, &[200u8, 100, 50][..])); }
        let g = shrink(&make(9, 5, png::ColorType::Grayscale, 1)[..], (420, 540)).unwrap(); assert_eq!(png::Decoder::new(&g[..]).read_info().unwrap().info().width, 9);
        let whole = make(100, 100, png::ColorType::Rgb, 3); assert!(shrink(&whole[..whole.len() / 2], (50, 50)).is_none()); assert!(shrink(&b"not a picture"[..], (50, 50)).is_none());
        assert!(picture("/photo/../settings.json").is_none() && picture("/photo/999999").is_none() && picture("/app.js").is_none());
    }
    #[test] fn only_vrchat_photos() {
        let d = std::env::temp_dir().join(format!("phx-pics-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(d.join("2026-12")).unwrap();
        for i in 0..130 { std::fs::write(d.join("2026-12").join(format!("VRChat_2026-12-2{}_00-{:02}-{:02}.000_1920x1080.png", i % 5, i / 60, i % 60)), b"").unwrap(); } std::fs::write(d.join("taxes 2026-12-29_00-00-00.png"), b"").unwrap();
        let v = find(&d); assert_eq!(v.len(), PHOTOS); assert!(v.windows(2).all(|w| w[0].0 >= w[1].0)); assert!(v.iter().all(|x| x.1.file_name().unwrap().to_str().unwrap().starts_with("VRChat_"))); let _ = std::fs::remove_dir_all(&d);
    }
}
