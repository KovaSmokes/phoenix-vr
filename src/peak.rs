//! Talks to a Puffco Peak Pro: reads its settings, heat profiles and lights, saves changes, and heats it.
//! It only heats or saves because somebody pressed the button for it, and every save is read back. How the Peak talks was worked out by the QuickPuff
//! and PuffcoBLE projects (MIT, see LICENSES.txt).
use crate::engine::Shared;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};
pub enum Do { Connect, /// Looks for a Peak that was never connected before.
    Add, Pick(String, String), Off, Read, Repair, /// Something to do on the Peak, as the page asked for it.
    Act(Value) }
/// What went wrong: the Peak said no to one question, or it is gone.
#[derive(Debug, Clone, PartialEq)]
pub enum Fail { No(u8), Gone(String) }
/// One question and its answer.
pub trait Wire { fn call(&mut self, op: u8, body: &[u8]) -> Result<Vec<u8>, Fail>; fn alive(&self) -> bool { true } /// The longest message that fits in one piece.
    fn most(&self) -> usize { 125 } }
const KEY: [u8; 16] = [0x64, 0xc6, 0x45, 0x62, 0x56, 0xf2, 0x6f, 0x5b, 0x1c, 0xa1, 0x27, 0x37, 0xa5, 0xdd, 0x71, 0xfb];
const SEED: u8 = 0; const UNLOCK: u8 = 1; const LIMITS: u8 = 2; const READ: u8 = 0x10; const WRITE: u8 = 0x11;
/// The first firmware (AF) that can run Lava lamp and Confetti.
const PARTICLES: u32 = 27;
#[cfg_attr(not(windows), allow(dead_code))]
pub fn frame(seq: u16, op: u8, body: &[u8]) -> Vec<u8> { let mut v = seq.to_le_bytes().to_vec(); v.push(op); v.extend(body); v }
#[cfg_attr(not(windows), allow(dead_code))]
pub fn answer(b: &[u8]) -> Option<(u16, u8, Vec<u8>)> { if b.len() < 3 { None } else { Some((u16::from_le_bytes([b[0], b[1]]), b[2], b[3..].to_vec())) } }
pub fn token(seed: &[u8]) -> Vec<u8> { let mut h = Sha256::new(); h.update(KEY); h.update(&seed[..16]); h.finalize()[..16].to_vec() }
/// Firmware counts in letters: A is 1, Z is 21, AA is 22. Some letters are skipped.
pub fn revision(n: u32) -> String {
    const L: &[u8] = b"ABCDEFGHJKMNPRTUVWXYZ"; if n == 0 { return "X".into(); }
    let (mut s, mut o) = (n as i64 - 1, String::new()); while s >= 0 { o.insert(0, L[(s % L.len() as i64) as usize] as char); s = s / L.len() as i64 - 1; } o
}
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
fn color(b: &[u8]) -> String { format!("#{}", hex(&b[..3])) }
/// The small part of CBOR that the Peak keeps its lights in.
#[derive(Debug, Clone, PartialEq)]
enum C { Num(f64), Bytes(Vec<u8>), Text(String), List(Vec<C>), Map(Vec<(C, C)>), Other }
impl C {
    fn at(&self, k: &str) -> Option<&C> { if let C::Map(m) = self { m.iter().find(|x| matches!(&x.0, C::Text(t) if t == k)).map(|x| &x.1) } else { None } }
    fn list(&self) -> Vec<f64> { if let C::List(l) = self { l.iter().map(|x| x.num().unwrap_or(-1.0)).collect() } else { vec![] } }
    fn num(&self) -> Option<f64> { if let C::Num(n) = self { Some(*n) } else { None } }
}
fn cbor(b: &[u8], i: &mut usize, deep: u8) -> Option<C> {
    if deep > 12 { return None; }
    let h = *b.get(*i)?; *i += 1; let (kind, small) = (h >> 5, h & 31);
    let mut take = |n: usize| { let r = b.get(*i..i.checked_add(n)?)?; *i += n; Some(r) };
    let n: u64 = match small { 0..=23 => small as u64, 24 => take(1)?[0] as u64, 25 => u16::from_be_bytes(take(2)?.try_into().ok()?) as u64, 26 => u32::from_be_bytes(take(4)?.try_into().ok()?) as u64, 27 => u64::from_be_bytes(take(8)?.try_into().ok()?), _ => return None };
    Some(match kind {
        0 => C::Num(n as f64), 1 => C::Num(-1.0 - n as f64), 2 => C::Bytes(take(usize::try_from(n).ok()?)?.to_vec()), 3 => C::Text(String::from_utf8_lossy(take(usize::try_from(n).ok()?)?).into()),
        4 => { let mut v = vec![]; for _ in 0..n { v.push(cbor(b, i, deep + 1)?); } C::List(v) }
        5 => { let mut v = vec![]; for _ in 0..n { let k = cbor(b, i, deep + 1)?; v.push((k, cbor(b, i, deep + 1)?)); } C::Map(v) }
        6 => cbor(b, i, deep + 1)?,
        _ => match small { 20 => C::Num(0.0), 21 => C::Num(1.0), 25 => C::Num(half(n as u16)), 26 => C::Num(f32::from_bits(n as u32) as f64), 27 => C::Num(f64::from_bits(n)), _ => C::Other },
    })
}
fn half(h: u16) -> f64 { let (s, e, m) = (if h >> 15 == 1 { -1.0 } else { 1.0 }, (h >> 10 & 31) as i32, (h & 1023) as f64); s * if e == 0 { m * 2f64.powi(-24) } else if e == 31 { f64::INFINITY } else { (1.0 + m / 1024.0) * 2f64.powi(e - 15) } }
fn head(o: &mut Vec<u8>, kind: u8, n: u64) { let k = kind << 5; if n < 24 { o.push(k | n as u8); } else if n < 256 { o.extend([k | 24, n as u8]); } else if n < 65536 { o.push(k | 25); o.extend((n as u16).to_be_bytes()); } else if n < 1 << 32 { o.push(k | 26); o.extend((n as u32).to_be_bytes()); } else { o.push(k | 27); o.extend(n.to_be_bytes()); } }
/// Writes CBOR the strict way: shortest numbers, and names in order of length.
fn pack(c: &C, o: &mut Vec<u8>) {
    match c {
        C::Num(n) if n.fract() == 0.0 && n.abs() < 9e15 => if *n < 0.0 { head(o, 1, (-1.0 - n) as u64) } else { head(o, 0, *n as u64) },
        C::Num(n) => { let short = (0..=0xffffu16).filter(|h| h & 0x7c00 != 0x7c00).find(|h| half(*h) == *n); if let Some(h) = short { o.push(0xf9); o.extend(h.to_be_bytes()); } else if (*n as f32) as f64 == *n { o.push(0xfa); o.extend((*n as f32).to_be_bytes()); } else { o.push(0xfb); o.extend(n.to_be_bytes()); } }
        C::Bytes(b) => { head(o, 2, b.len() as u64); o.extend(b); } C::Text(t) => { head(o, 3, t.len() as u64); o.extend(t.as_bytes()); }
        C::List(l) => { head(o, 4, l.len() as u64); for x in l { pack(x, o); } }
        C::Map(m) => { head(o, 5, m.len() as u64); let mut v: Vec<(Vec<u8>, &C)> = m.iter().map(|(k, x)| { let mut b = vec![]; pack(k, &mut b); (b, x) }).collect(); v.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then(a.0.cmp(&b.0))); for (k, x) in v { o.extend(k); pack(x, o); } }
        C::Other => o.push(0xf6),
    }
}
fn unhex(t: &str) -> Option<Vec<u8>> { if t.len() % 2 != 0 || !t.is_ascii() { return None; } (0..t.len() / 2).map(|i| u8::from_str_radix(&t[i * 2..i * 2 + 2], 16).ok()).collect() }
/// Which lights each strand of a Lava lamp or Confetti runs along, and how strongly.
const CONFETTI: [&[(i8, u8)]; 16] = [&[(6, 255)], &[(13, 255)], &[(12, 255)], &[(9, 255)], &[(8, 255)], &[(8, 255)], &[(15, 255)], &[(11, 127), (14, 127)], &[(7, 255)], &[(10, 255)], &[(-1, 255)], &[(-1, 255)], &[(10, 127), (11, 127)], &[(15, 127), (14, 127)], &[(-1, 255)], &[(-1, 255)]];
const LAVA: [&[(i8, u8)]; 16] = [&[(6, 205), (8, 26), (13, 26)], &[(13, 230), (6, 26)], &[(12, 230), (9, 26)], &[(9, 205), (8, 26), (12, 26)], &[(8, 230), (9, 26)], &[(8, 230), (6, 26)], &[(13, 51), (15, 102), (7, 26), (14, 77)], &[(10, 51), (11, 77), (14, 77), (15, 77)], &[(7, 255)], &[(12, 51), (10, 102), (7, 26), (11, 77)], &[(11, 102), (-1, 154)], &[(10, 51), (14, 51), (-1, 154)], &[(10, 102), (11, 102), (14, 51)], &[(15, 102), (14, 102), (11, 51)], &[(15, 51), (11, 51), (-1, 154)], &[(14, 102), (-1, 154)]];
/// Turns what the light editor made into what the Peak understands. Every number is kept inside what the Peak's own lights use.
pub fn build(v: &Value) -> Option<Vec<u8>> {
    let n = |k: &str, lo: f64, hi: f64, or: f64| v[k].as_f64().filter(|x| x.is_finite()).unwrap_or(or).clamp(lo, hi); let whole = |k: &str, lo: f64, hi: f64, or: f64| C::Num(n(k, lo, hi, or).round());
    let mut table = vec![]; for c in v["table"].as_array()?.iter().take(32) { table.extend(unhex(c.as_str()?.strip_prefix('#')?).filter(|b| b.len() == 3)?); } if table.is_empty() { return None; } let count = table.len() / 3;
    let name = |t: &str| C::Text(t.into()); let inhale = C::Num(if v["inhale"] == true { 1.0 } else { 0.0 });
    let (lamp, param) = if v["kind"] == "particles" {
        let speed = n("speed", 0.02, 40.0, 1.0); let few = n("few", 1.0, 12.0, 2.0).round(); let short = n("short", 1.0, 16.0, 4.0).round(); let glow = n("glow", 0.0, 1.0, 0.5); let soft = n("soft", 0.5, 6.0, 3.0); let wide = if v["lava"] == true { 1.0 } else { 0.5 };
        let paths = C::List((if v["lava"] == true { LAVA } else { CONFETTI }).iter().map(|p| C::List(p.iter().map(|(a, b)| C::List(vec![C::Num(*a as f64), C::Num(*b as f64)])).collect())).collect());
        ("migrtn1", vec![("speed", C::Num(speed)), ("speedDi0", C::Num(n("rest", 0.0, 80.0, speed / 2.0))), ("speedDi1", C::Num(n("pull", 0.0, 80.0, speed * 2.0))), ("minLength", C::Num(short)), ("maxLength", C::Num(n("long", short, 24.0, 8.0).round())), ("minQty", C::Num(few)), ("maxQty", C::Num(n("many", few, 16.0, 4.0).round())), ("spawnFreq", C::Num(n("often", 0.1, 10.0, 1.0))),
            ("bgBright", C::Num(glow)), ("bgBrightDi0", C::Num(glow / 2.0)), ("bgBrightDi1", C::Num((glow * 1.5).min(1.0))), ("sigma", C::Num(soft)), ("sigmaDi0", C::Num(soft + wide)), ("sigmaDi1", C::Num((soft - wide).max(0.5))), ("paths", paths), ("sunlight", C::Num(0.1)), ("nutrDep", C::Num(0.0)), ("colors", C::Bytes(table)), ("diFrac", inhale), ("preRunTick", C::Num(0.2 / speed)), ("preRunNTicks", C::Num(30.0)), ("sources", C::List((0..6).map(|i| C::List(vec![C::Num(i as f64), C::Num(43.0)])).collect()))])
    } else {
        let len = if count == 1 { 32 } else { count }; let mut offset: Vec<C> = v["offset"].as_array().map(|a| a.iter().take(20).map(|x| C::Num(x.as_f64().unwrap_or(0.0).round().clamp(0.0, 131072.0))).collect()).unwrap_or_default(); offset.resize(20, C::Num(0.0));
        let anim = match v["anim"].as_u64() { Some(a @ (5 | 6 | 7 | 21)) => a, _ => 1 };
        ("pikaled2", vec![("bright", whole("bright", 0.0, 255.0, 255.0)), ("speed", whole("speed", 0.0, 255.0, 64.0)), ("speedDi0", whole("rest", 0.0, 255.0, 16.0)), ("speedDi1", whole("pull", 0.0, 255.0, 128.0)), ("anim", C::Num(anim as f64)), ("plNum", whole("num", 0.0, 1.0, 0.0)), ("plDenom", whole("den", 0.0, 32.0, 0.0)), ("offset", C::List(offset)), ("color", C::Bytes(table)), ("colorLen", C::Num(len as f64)), ("diFrac", inhale)])
    };
    let c = C::Map(vec![(name("lamp"), C::Map(vec![(name("name"), name(lamp)), (name("param"), C::Map(param.into_iter().map(|(k, x)| (name(k), x)).collect()))]))]); let mut o = vec![]; pack(&c, &mut o); Some(o)
}
/// A light as the Peak keeps it. `raw` is the exact copy, so nothing about it is lost.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Light { pub style: String, pub colors: Vec<String>, pub speed: Option<u8>, pub raw: String, /// The numbers behind it, so the editor can open it.
    pub made: Option<Value> }
const DISCO: [f64; 20] = [15360., 18773., 1707., 5120., 8533., 11947., 15360., 10240., 10240., 5120., 2844., 1138., 853., 19627., 19342., 17636., 0., 0., 0., 0.];
const FILL: [f64; 20] = [20480., 20480., 20480., 20480., 20480., 20480., 15930., 9100., 11835., 15930., 0., 0., 6825., 6825., 0., 0., 20480., 20480., 20480., 20480.];
fn split(top: f64) -> [f64; 20] { let (a, b) = (top - 12800., top - 7680.); [0., 0., 0., 0., 0., 0., 7680., top, 15360., 7680., a, a, b, b, a, a, 15360., 15360., 15360., 15360.] }
pub fn light(b: &[u8]) -> Light {
    let mut i = 0; let map = if b.len() > 8 { cbor(b, &mut i, 0).filter(|c| matches!(c, C::Map(_))) } else { None };
    let Some(c) = map else {
        // Older firmware keeps eight bytes: a plain color, or a table of its own.
        let plain = b.len() >= 4 && b.len() <= 8 && b[3] == 0;
        return Light { style: if plain { "Steady" } else { "Custom" }.into(), colors: if plain { vec![color(b)] } else { vec![] }, speed: None, raw: hex(b), made: None };
    };
    let raw = hex(&b[..i]); let none = C::Other; let lamp = c.at("lamp").unwrap_or(&none); let p = lamp.at("param").unwrap_or(&none);
    let table = |k: &str| match p.at(k) { Some(C::Bytes(x)) => x.chunks_exact(3).map(color).collect::<Vec<_>>(), Some(C::List(l)) => l.iter().filter_map(|x| if let C::Bytes(x) = x { (x.len() >= 3).then(|| color(x)) } else { None }).collect(), _ => vec![] };
    let user: Vec<String> = match c.at("meta").and_then(|m| m.at("userColors")) { Some(C::List(l)) => l.iter().filter_map(|x| if let C::Bytes(x) = x { (x.len() >= 3).then(|| color(x)) } else { None }).collect(), _ => vec![] };
    let n = |k: &str| p.at(k).and_then(C::num); let pct = |x: f64| Some((x.clamp(0.0, 1.0) * 100.0).round() as u8);
    let (style, mut colors, speed) = match lamp.at("name") {
        Some(C::Text(t)) if t == "migrtn1" => { let (s, k) = match n("minLength") { Some(2.0) => ("Confetti", 20.0), Some(4.0) => ("Lava lamp", 4.0), _ => ("Custom", 0.0) }; (s, table("colors"), if k > 0.0 { n("speed").and_then(|x| pct(((x.max(0.0) / k).sqrt() - 0.1) / 0.9)) } else { None }) }
        Some(C::Text(t)) if t == "pikaled2" => {
            let (all, len) = (table("color"), n("colorLen").unwrap_or(0.0) as usize);
            if len == 0 || all.len() <= 1 { ("Steady", all.into_iter().take(1).collect(), None) } else {
                let v: Vec<String> = all.into_iter().take(len).step_by(if len % 5 == 0 { 5 } else { 1 }).collect(); let k = v.len().max(1) as f64;
                let off: Vec<f64> = if let Some(C::List(l)) = p.at("offset") { l.iter().map(|x| x.num().unwrap_or(-1.0)).collect() } else { vec![] };
                let s = match n("anim") { _ if len % 5 != 0 => "Custom", Some(7.0) => "Spin", Some(5.0) => "Breathe", Some(1.0) => if off.iter().all(|x| *x == 0.0) { "Fade" } else if off == DISCO.map(|x| (x * k + 0.5).floor()) { "Disco" } else if [25600., 46080., 66560.].iter().any(|t| off == split(*t)) { "Split" } else if off == FILL { "Fill" } else { "Custom" }, _ => "Custom" };
                // A single color is stored next to black, which nobody picked.
                let v = if v.len() == 2 && v[1] == "#000000" && s != "Spin" && s != "Custom" { v[..1].to_vec() } else { v };
                (s, v, n("speed").and_then(|x| pct((x.max(0.0) / if s == "Spin" { 256.0 } else { 160.0 }).sqrt())))
            }
        }
        Some(C::Text(t)) if t == "solid" => ("Steady", table("color"), None),
        _ => ("Custom", table("color"), None),
    };
    if !user.is_empty() { colors = user; }
    let part = matches!(lamp.at("name"), Some(C::Text(t)) if t == "migrtn1");
    let made = json!({ "kind": if part { "particles" } else { "steps" }, "lava": style == "Lava lamp", "table": table(if part { "colors" } else { "color" }), "speed": n("speed"), "rest": n("speedDi0"), "pull": n("speedDi1"), "inhale": n("diFrac").unwrap_or(0.0) > 0.0, "bright": n("bright"), "anim": n("anim"), "num": n("plNum"), "den": n("plDenom"), "offset": p.at("offset").map(C::list),
        "short": n("minLength"), "long": n("maxLength"), "few": n("minQty"), "many": n("maxQty"), "often": n("spawnFreq"), "glow": n("bgBright"), "soft": n("sigma") });
    colors.truncate(32); Light { style: style.into(), colors, speed, raw, made: (lamp != &none).then_some(made) }
}
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile { pub name: String, pub temp: Option<f64>, pub secs: Option<f64>, pub vapor: String, pub boost: Option<f64>, pub boost_secs: Option<f64>, pub light: Option<Light> }
/// Everything the Peak keeps as a setting. Temperatures are °C, the way it stores them, except the boost, which it keeps in °F.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Copy { /// The way this firmware counts itself, and whether it only takes plain colors.
    pub api: u32, pub plain: bool, /// It is a Proxy, not a Peak.
    pub proxy: bool, pub at: String, pub name: String, pub model: String, /// The number its color goes by, also when nobody here knows it yet.
    pub code: Option<u32>, /// Which one it was made as, from its serial number. Only read when the color number is not enough.
    pub made: Option<u32>, pub firmware: String, pub chamber: String, pub profiles: Vec<Profile>, pub bright: Option<Vec<u8>>, pub stealth: Option<bool>, pub lantern: Option<Light>, pub lantern_secs: Option<f64>, pub limit: Option<f64>, pub ready: Option<i8>, pub total: Option<f64>, pub daily: Option<f64>, pub left: Option<f64>, /// Settings this Peak would not share.
    pub missing: Vec<String> }
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Now { pub state: u8, pub temp: Option<f64>, pub battery: Option<u8>, pub charge: u8, pub profile: Option<i8>, pub gone: Option<f64>, pub all: Option<f64>, /// The temperature it is going for, in °C.
    pub goal: Option<f64>, /// How hard somebody is inhaling, from 0 to 1. Older Peaks do not say.
    pub draw: Option<f64> }
/// The seconds somebody inhaled in this session. It has nothing to do with the dab counter.
const BLINKER: u64 = 10;
fn sparks(secs: u64, beat: u8) -> String { let (a, b) = [("✨", "✨"), ("✦✨", "✨✦"), ("⋆✧", "✧⋆")][beat as usize % 3]; format!("{a} Inhaling {secs}s {b}") }
#[derive(Clone, Default, Debug)]
pub struct Pull { hit: f64, total: f64, on: bool, calm: bool, goal: Option<f64>, last: f64, top: f64, drain: bool, full: Option<Instant>, seen: Option<Instant>, end: Option<Instant> }
impl Pull {
    /// Takes in one look at the Peak. The reading is nothing when nobody inhales, a little for a gentle hit and 1 for a strong one, and
    /// it goes up and down during a hit. It also reads high while the heater is still settling, with nobody near it, so nothing counts
    /// until it was quiet once at this temperature. After a strong hit it takes a while to drain away, on a Proxy (`slow`) for seconds.
    fn add(&mut self, state: u8, draw: Option<f64>, goal: Option<f64>, slow: bool, now: Instant) {
        if !(7..=9).contains(&state) { *self = Pull::default(); return; } let (was, d) = (self.on, draw.unwrap_or(0.0));
        if state != 8 || goal != self.goal { self.calm = false; } self.goal = goal; if state == 8 && draw.is_some_and(|d| d < 0.1) { self.calm = true; }
        if d >= 0.9 { self.full = Some(now); }
        if d < 0.1 || d >= 0.7 || d >= self.last + 0.1 { self.drain = false; } else if was && (d < 0.65 && self.full.is_some_and(|t| now.saturating_duration_since(t) < Duration::from_millis(2500)) || slow && d < self.top * 0.5) { self.drain = true; }
        self.on = self.calm && d >= 0.1 && !self.drain; self.top = if !self.on { 0.0 } else if was { self.top.max(d) } else { d }; self.last = d;
        // A slow answer in the middle of a hit still counts in full. After the last look it may have ended at any moment.
        if let Some(t) = self.seen.filter(|_| was) { let s = now.saturating_duration_since(t).as_secs_f64().min(if self.on { 6.0 } else { 1.0 }); self.hit += s; self.total += s; }
        self.seen = Some(now);
        // A short dip is still the same hit.
        if was && !self.on { self.end = Some(now); } if self.on && !was && !self.end.is_some_and(|t| now.saturating_duration_since(t) <= Duration::from_millis(800)) { self.hit = 0.0; }
    }
    /// The heater was started again, so its reading has to settle again.
    fn again(&mut self) { self.calm = false; }
    pub fn on(&self) -> bool { self.on }
    /// What the chatbox says about it: this hit while it lasts, from its first moment, and the whole session in between. The clock runs on
    /// between two looks. From 10 seconds in one go, a blinker, sparks fly off both sides. `beat` picks which, and nothing is no sparks.
    pub fn line(&self, now: Instant, beat: Option<u8>) -> Option<String> {
        let s = |x: f64| x.round() as u64; let more = self.seen.filter(|_| self.on).map(|t| now.saturating_duration_since(t).as_secs_f64().min(1.0)).unwrap_or(0.0);
        if self.on { let n = s(self.hit + more).max(1); Some(match beat.filter(|_| n >= BLINKER) { Some(b) => sparks(n, b), None => format!("🌬 Inhaling {n}s") }) } else if s(self.total) > 0 { Some(format!("🌬 Inhaled {}s", s(self.total))) } else { None }
    }
}
#[derive(Default)]
pub struct Info { pub state: String, pub msg: String, /// Address, name, and whether it looks like a Peak.
    pub found: Vec<(String, String, bool)>, pub copy: Option<Copy>, /// How the Peak was the first time it connected. This never changes.
    pub first: Option<Copy>, pub now: Option<Now>, /// What came of the last thing that was asked for: a number that goes up, whether it worked, and the words.
    pub note: (u32, bool, String), pub live: bool, /// How often the Peak got hot, by day. One counts when it reaches its temperature, once for each session.
    pub dabs: Dabs, pub pull: Pull, /// How many since the app opened, for parties, and whether the next time it gets hot is a new one.
    pub run: u32, /// Goes up with every message, which makes the sparks flicker.
    pub beat: u8, primed: Option<bool>, /// How the panel in VR is doing.
    pub wrist: &'static str, /// Somebody pressed Stop while the connection was gone. It is the first thing to do once it is back.
    pub stop: Option<Instant>, /// The same Peak is being picked up again after a drop.
    pub back: bool, /// This Peak has been read in full since Connect, when it was last seen hot, and how many degrees were added to the session.
    pub whole: bool, pub hot_at: Option<Instant>, extra: f64, /// The lights the panel offers: name, colors, and what to send. The page works them out.
    pub looks: Vec<(String, Vec<String>, Value)>, /// Which Peak all of this is about, the ones that connected before, newest first, and its picture for the panel.
    pub whose: String, pub known: Vec<Known>, /// The colors with a picture of their own on this PC.
    pub pack: Vec<String>, /// The search is for another Peak, not for the one from last time.
    pub adding: bool, /// The one just picked never connected, so it was not kept.
    pub wrong: bool, pub pic: Option<(u32, std::sync::Arc<crate::panel::Pic>)> }
/// A Peak that connected before. `look` is a color the person picked, and empty means the one it reports.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Known { pub address: String, pub name: String, pub model: String, pub code: Option<u32>, pub chamber: String, pub look: String, /// Goes up with every new photo. 0 is none.
    pub photo: u32, pub day: i64 }
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Dabs(pub std::collections::BTreeMap<i64, u32>);
impl Dabs {
    pub fn last(&self, day: i64, days: i64) -> u32 { self.0.range(day - days + 1..=day).map(|x| *x.1).sum() }
    pub fn best(&self) -> u32 { self.0.values().copied().max().unwrap_or(0) }
}
pub fn f(c: f64) -> i64 { (c * 1.8 + 32.0).round() as i64 }
impl Info {
    /// Somebody chose a Peak. What was known about the last connection no longer counts, except a Stop that is still owed.
    pub fn anew(&mut self) { self.back = false; self.whole = false; self.primed = None; self.extra = 0.0; self.pull = Pull::default(); }
    /// It was hot a moment ago and cannot be heard now, so Stop still has to be there.
    pub fn lost_hot(&self) -> bool { self.now.is_none() && self.hot_at.map(|t| t.elapsed() < Duration::from_secs(150)).unwrap_or(false) }
    pub fn owe_stop(&mut self) { self.stop = Some(Instant::now()); }
    /// Notices a new dab. A session that was already hot when the Peak connected is left out, because it may have counted before.
    fn tally(&mut self, state: u8, day: i64) -> bool {
        let hot = (7..=9).contains(&state); let primed = *self.primed.get_or_insert(!matches!(state, 8 | 9)); if !hot { self.primed = Some(true); }
        if state != 8 || !primed { return false; } self.primed = Some(false); self.run += 1; *self.dabs.0.entry(day).or_insert(0) += 1; true
    }
    /// What the chatbox says while the Peak is running, or nothing when it is not.
    pub fn session(&self, o: &crate::opts::Opts, party: Option<(usize, usize)>, bars: &crate::settings::Bars, sides: f64) -> Option<Vec<String>> {
        let n = self.now.as_ref().filter(|n| (7..=9).contains(&n.state))?; let set = n.profile.and_then(|i| self.copy.as_ref()?.profiles.get(usize::try_from(i).ok()?));
        let name = set.map(|p| crate::compose::clip(&p.name, 24)).filter(|t| !t.is_empty()).map(|t| format!(": {t}")).unwrap_or_default();
        let (at, goal) = (n.temp.map(f), n.goal.map(f)); let mut v = vec![format!("{}{name}", match n.state { 7 => "🔥 Heating up", 8 => "💨 Ready", _ => "❄ Cooling down" })];
        if let Some((all, hot)) = party.filter(|_| n.state != 9) { v[0] = if hot >= all { format!("💨 Party of {all}, cheers!") } else { format!("{} Party of {all}{name}", if n.state == 7 { "🔥" } else { "💨" }) }; }
        // It drifts a little around its goal once it is there, which would only look like a mistake.
        let at = at.map(|a| match goal { Some(g) if n.state == 8 && (a - g).abs() <= 3 => g, _ => a });
        if let Some(a) = at { v.push(format!("{} {a}{}°F", o.l("temp"), goal.filter(|_| n.state != 9).map(|g| format!("/{g}")).unwrap_or_default())); }
        match (n.state, at, goal, n.gone, n.all) {
            (7, Some(a), Some(g), ..) if g > 75 => v.push(draw(&bars.heat, "blocks", (a - 75) as f64 / (g - 75) as f64, sides)),
            (8, _, _, Some(t), Some(all)) if all > 0.0 => { let left = (all - t).max(0.0).round() as u64; v.push(timed(o, bars, sides, left, all, all - t)); } _ => {}
        }
        if let Some((all, hot)) = party.filter(|p| n.state != 9 && p.1 < p.0) { let b = draw(&bars.party, "none", hot as f64 / all.max(1) as f64, sides + SIGNS); v.push(if b.is_empty() { format!("{hot} of {all} ready") } else { format!("{b} {hot}/{all} {}", o.l("ready")) }); }
        v.retain(|x| !x.is_empty()); Some(v)
    }
    pub fn json(&self) -> Value {
        json!({ "whose": self.whose, "known": self.known, "pack": self.pack, "adding": self.adding, "wrong": self.wrong, "wrist": self.wrist, "lostHot": self.lost_hot(), "dabs": { "today": self.dabs.last(crate::win::day(), 1), "week": self.dabs.last(crate::win::day(), 7), "best": self.dabs.best(), "all": self.copy.as_ref().and_then(|c| c.total) }, "note": self.note, "live": self.live, "first": self.first.as_ref().map(|c| json!({ "at": c.at, "profiles": c.profiles.iter().map(|p| json!({ "name": p.name, "f": p.temp.map(f), "light": p.light })).collect::<Vec<_>>() })), "state": self.state, "msg": self.msg, "found": self.found, "copy": self.copy.as_ref().map(|c| { let mut v = serde_json::to_value(c).unwrap_or_default(); for (i, p) in c.profiles.iter().enumerate() { v["profiles"][i]["f"] = json!(p.temp.map(f)); } v }),
            "now": self.now.as_ref().map(|n| json!({ "is": word(n.state), "hot": (7..=9).contains(&n.state), "f": n.temp.map(f), "battery": n.battery, "charge": match n.charge { 0 | 1 => "Charging", 2 => "Fully charged", 3 => "Charging paused", _ => "" }, "profile": n.profile, "gone": n.gone, "all": n.all })) })
    }
}
/// How much of a row something next to a bar takes, in the unit of `lines::width`: the decoration, and the time or a count.
pub fn sides(s: &crate::settings::Settings) -> f64 { crate::lines::width(&s.layout.l) + crate::lines::width(&s.layout.r) }
const SIGNS: f64 = 6.4;
/// One bar the way the person likes it, never longer than what fits on a row in VRChat. A block there is almost as wide as two letters.
pub fn draw(b: &crate::settings::Bar, usual: &str, k: f64, taken: f64) -> String {
    let look = if b.look.is_empty() { usual } else { &b.look }; if look == "none" { return String::new(); }
    let (full, empty, mark) = match look { "squares" => ("■", "□", ""), "dots" => ("●", "○", ""), "hearts" => ("♥", "♡", ""), "stars" => ("★", "☆", ""), "thin" => ("━", "─", ""), "slider" => ("━", "─", "●"), "own" => (if b.full.is_empty() { "=" } else { b.full.as_str() }, if b.empty.is_empty() { "-" } else { b.empty.as_str() }, b.mark.as_str()), "smooth" => ("█", "░", ""), _ => ("▓", "░", "") };
    let one = if look == "own" { (crate::lines::width(full).max(crate::lines::width(empty)) * 0.52).max(0.55) } else { 1.0 };
    let n = (((15.0 - taken * 0.52) / one).floor().max(0.0) as usize).min(if b.long == 0 { 10 } else { b.long as usize }).max(4);
    if look == "smooth" { return crate::tunes::bar(&crate::tunes::Cfg { bar: "smooth".into(), ..Default::default() }, k, n); }
    crate::tunes::bar(&crate::tunes::Cfg { bar: "own".into(), full: full.into(), empty: empty.into(), mark: mark.into(), ..Default::default() }, k, n)
}
/// The time that is left, with its bar.
fn timed(o: &crate::opts::Opts, bars: &crate::settings::Bars, taken: f64, secs: u64, all: f64, left: f64) -> String {
    let b = draw(&bars.time, "blocks", left / all, taken + SIGNS); let t = format!("{}:{:02} {}", secs / 60, secs % 60, o.l("left")); if b.is_empty() { t } else { format!("{b} {t}") }
}
/// What the page shows while somebody picks, drawn by the same hand as the real ones.
pub fn samples(o: &crate::opts::Opts, bars: &crate::settings::Bars, taken: f64, beat: u8) -> Value {
    let p = draw(&bars.party, "none", 0.75, taken + SIGNS);
    json!({ "heat": draw(&bars.heat, "blocks", 0.6, taken), "time": timed(o, bars, taken, 28, 45.0, 28.0), "spark": sparks(BLINKER, beat), "party": if p.is_empty() { "3 of 4 ready".into() } else { format!("{p} 3/4 {}", o.l("ready")) } })
}
pub fn word(s: u8) -> &'static str { match s { 0..=2 => "Starting", 3 => "Off", 4 => "Asleep", 5 => "Ready to heat", 6 => "Choosing a profile", 7 => "Heating up", 8 => "Ready, enjoy", 9 => "Cooling down", 10 => "Showing its version", 11 => "Showing its battery", 13 => "Pairing", _ => "Awake" } }
fn model(n: u32) -> &'static str { match n { 0 | 21 | u32::MAX => "Original", 1 | 22 => "Opal", 2 => "Indiglow", 4 => "Guardian", 13 => "Onyx", 12 => "Pearl", 15 => "Desert", 17 => "Flourish", 19 => "Storm", 23 => "Daybreak", 25 => "Plasma", 26 => "Glacier", _ => "" } }
/// The hottest Phoenix VR sets, in °F.
pub const MOST: f64 = 620.0;
pub struct Peak<'a> { pub w: &'a mut dyn Wire, room: usize, loud: bool, /// Extra heat added to the session that is running, in °F.
    extra: f64, /// A Proxy, and whether it keeps whole numbers where a Peak keeps decimals. `sure` is when a preset of its own proved that.
    pub proxy: bool, whole: bool, sure: bool, /// How long its presets are, to tell what its clock counts in, and the state it was in last.
    secs: [Option<f64>; 4], seen: u8, /// It does not say how hard somebody inhales, and what it said so far, for the log.
    mute: bool, drew: Vec<String>, /// The last full look while it was ready, when that was, and how many quick ones came after it.
    kept: Option<(Now, Instant, u8)> }
/// The hottest a Proxy is set to, in °F.
pub const MOST_PROXY: f64 = 600.0;
/// How many of what a Proxy counts make one: tenths of a degree, steps of 5 ms, hundredths of a percent.
fn steps(path: &str) -> f64 { if path.ends_with("/temp") || path.ends_with("/tcmd") { 10.0 } else if path.ends_with("/time") { 200.0 } else if path.ends_with("/soc") { 100.0 } else if path.starts_with("/p/app/led/di") { 4096.0 } else { 1.0 } }
impl<'a> Peak<'a> {
    /// Proves to the Peak that this is allowed to ask, then checks that it is a Peak Pro.
    pub fn open(w: &'a mut dyn Wire) -> Result<Peak<'a>, Fail> {
        let mut p = Peak { room: w.most().min(125), w, loud: true, extra: 0.0, proxy: false, whole: false, sure: false, secs: [None; 4], seen: 0, mute: false, drew: vec![], kept: None };
        match p.w.call(LIMITS, &[]) { Ok(b) if b.len() >= 2 => p.room = (u16::from_le_bytes([b[0], b[1]]) as usize).clamp(20, p.room.max(20)), Ok(_) => {} Err(e) => crate::log::write(&format!("puffco: limits {e:?}")) }
        let seed = p.w.call(SEED, &[])?; if seed.len() < 16 { return Err(Fail::Gone("it did not let Phoenix VR in".into())); }
        p.w.call(UNLOCK, &token(&seed)).map_err(|e| if let Fail::No(c) = e { Fail::Gone(format!("it did not let Phoenix VR in ({c})")) } else { e })?;
        match p.long("/p/sys/fw/api") { Ok(v) if v >> 16 == 1 => p.proxy = true, Ok(v) if v >> 16 != 0 => return Err(Fail::Gone("this page is made for the Peak Pro and the New Proxy, and this is a different Puffco".into())), Err(e @ Fail::Gone(_)) => return Err(e), _ => {} }
        // Read the wrong way, a temperature turns into nonsense, so a preset has to make sense before anything is changed.
        p.whole = p.proxy; match p.exact::<4>("/u/app/hc/0/temp") { Ok(b) => { let (real, whole) = (f32::from_le_bytes(b) as f64, u32::from_le_bytes(b)); if (100.0..=400.0).contains(&real) { p.whole = false; p.sure = true; } else if (1000..=4000).contains(&whole) { p.whole = true; p.proxy = true; p.sure = true; } } Err(e @ Fail::Gone(_)) => return Err(e), _ => {} }
        if p.proxy { crate::log::write(&format!("puffco: a Proxy, whole numbers {}, sure {}", p.whole, p.sure)); }
        Ok(p)
    }
    fn part(&mut self, path: &str, at: usize, size: usize) -> Result<Vec<u8>, Fail> {
        let mut b = (at as u16).to_le_bytes().to_vec(); b.extend((size as u16).to_le_bytes()); b.extend(path.as_bytes());
        // Asking twice is safe, because asking changes nothing.
        let r = match self.w.call(READ, &b) { Err(Fail::Gone(_)) if self.w.alive() => self.w.call(READ, &b), r => r };
        if self.loud { crate::log::write(&match &r { Ok(v) => format!("puffco: {path} {at} = {}", hex(v)), Err(e) => format!("puffco: {path} {e:?}") }); }
        r
    }
    fn exact<const N: usize>(&mut self, path: &str) -> Result<[u8; N], Fail> { let v = self.part(path, 0, N)?; v.get(..N).and_then(|x| x.try_into().ok()).ok_or(Fail::No(0xff)) }
    fn long(&mut self, path: &str) -> Result<u32, Fail> { Ok(u32::from_le_bytes(self.exact(path)?)) }
    fn byte(&mut self, path: &str) -> Result<u8, Fail> { Ok(self.exact::<1>(path)?[0]) }
    /// Some answers only come when more is asked for than the one byte that matters.
    fn first(&mut self, path: &str, size: usize) -> Result<u8, Fail> { let n = size.min(self.room); self.part(path, 0, n)?.first().copied().ok_or(Fail::No(0xff)) }
    /// Only for the log, until it is known what a Proxy means by it.
    fn peek(&mut self, path: &str) -> Result<(), Fail> { match self.part(path, 0, self.room.min(16)) { Err(e @ Fail::Gone(_)) => Err(e), _ => Ok(()) } }
    fn real(&mut self, path: &str) -> Result<f64, Fail> { if self.whole { return Ok(i32::from_le_bytes(self.exact(path)?) as f64 / steps(path)); } let x = f32::from_le_bytes(self.exact(path)?) as f64; if x.is_finite() { Ok(x) } else { Err(Fail::No(0xfe)) } }
    /// These counters are only given out in one longer piece.
    fn count(&mut self, path: &str) -> Result<f64, Fail> { let v = self.part(path, 0, 12)?; let b: [u8; 4] = v.get(..4).and_then(|x| x.try_into().ok()).ok_or(Fail::No(0xff))?; let x = if self.whole { u32::from_le_bytes(b) as f64 } else { f32::from_le_bytes(b) as f64 }; if x.is_finite() && x >= 0.0 { Ok(x.round()) } else { Err(Fail::No(0xfe)) } }
    fn text(&mut self, path: &str) -> Result<String, Fail> { let v = self.part(path, 0, self.room.min(64))?; Ok(String::from_utf8_lossy(v.split(|b| *b == 0).next().unwrap_or(&[])).trim().chars().filter(|c| !c.is_control()).take(40).collect()) }
    fn whole(&mut self, path: &str) -> Result<Vec<u8>, Fail> { let mut v = vec![]; while v.len() < 8192 { let p = self.part(path, v.len(), self.room)?; let n = p.len(); v.extend(p); if n < self.room { break; } } if v.is_empty() { Err(Fail::No(0xff)) } else { Ok(v) } }
    fn profile(&mut self, i: usize, miss: &mut Vec<String>) -> Result<Profile, Fail> {
        macro_rules! get { ($what:expr, $e:expr) => { match $e { Ok(v) => Some(v), Err(Fail::No(_)) => { miss.push($what.to_string()); None } Err(e) => return Err(e) } } }
            let (at, n) = (|k: &str| format!("/u/app/hc/{i}/{k}"), i + 1); let mut p = Profile::default();
            p.name = get!(format!("Profile {n} name"), self.text(&at("name"))).filter(|x| !x.is_empty()).unwrap_or(format!("Profile {n}"));
            p.temp = get!(format!("Profile {n} temperature"), self.real(&at("temp"))).filter(|t| !self.whole || (100.0..=400.0).contains(t)); p.secs = get!(format!("Profile {n} time"), self.real(&at("time"))).filter(|t| !self.whole || (1.0..=600.0).contains(t)); if let Some(x) = self.secs.get_mut(i) { *x = p.secs; }
            if self.proxy { for k in ["intn", "btmp", "btim"] { self.peek(&at(k))?; } p.light = get!(format!("Profile {n} light"), self.whole(&at("colr"))).map(|b| light(&b)); return Ok(p); }
            p.vapor = get!(format!("Profile {n} vapor"), self.real(&at("intn"))).map(|v| if v < 0.25 { "Smooth" } else if v < 0.75 { "Bold" } else if v < 1.25 { "Intense" } else { "Extreme" }).unwrap_or("").into();
            p.boost = get!(format!("Profile {n} boost"), self.real(&at("btmp"))); p.boost_secs = get!(format!("Profile {n} boost time"), self.real(&at("btim")));
            p.light = get!(format!("Profile {n} light"), self.whole(&at("colr"))).map(|b| light(&b));
        Ok(p)
    }
    /// Reads every setting. What the Peak won't share is listed, and only a lost connection stops it.
    pub fn copy(&mut self) -> Result<Copy, Fail> {
        self.loud = true; let mut c = Copy { at: crate::win::stamp(), proxy: self.proxy, ..Default::default() }; let mut miss: Vec<String> = vec![];
        macro_rules! get { ($what:expr, $e:expr) => { match $e { Ok(v) => Some(v), Err(Fail::No(_)) => { miss.push($what.to_string()); None } Err(e) => return Err(e) } } }
        c.name = get!("Name", self.text("/u/sys/name")).unwrap_or_default();
        c.code = get!("Model", self.long("/p/sys/hw/mdcd")); c.model = c.code.map(model).unwrap_or("").into();
        // Some numbers are shared by two of them, and only the serial number tells those apart. Its last part is only theirs, so that stays out of the log.
        if self.proxy || c.code == Some(13) { self.loud = false; let s = self.text("/p/sys/hw/ser"); self.loud = true; match s { Ok(s) => { c.made = made(&s); crate::log::write(&format!("puffco: color {:?}, made as {:?}, serial starts with {}", c.code, c.made, s.rsplit_once('-').map(|x| x.0).unwrap_or(""))); } Err(e @ Fail::Gone(_)) => return Err(e), _ => {} } }
        if self.proxy { c.model = proxy_color(&[], "", c.made, c.code, &c.name); } else if (c.code, c.made) == (Some(13), Some(74)) { c.model = "Desert".into(); }
        c.firmware = get!("Firmware", self.first("/p/sys/fw/ver", 125)).map(|v| revision(v as u32)).unwrap_or_default();
        c.chamber = match get!("Chamber", self.byte("/p/htr/chmt")) { Some(0) => "No chamber", Some(1) => "Classic", Some(2) => "XL", Some(3 | 4) => "3D", _ => "" }.into();
        c.api = match self.long("/p/sys/fw/api") { Ok(v) => v & 0xffff, Err(Fail::No(_)) => self.first("/p/sys/fw/ver", 125).unwrap_or(0) as u32, Err(e) => return Err(e) };
        for i in 0..4 { let p = self.profile(i, &mut miss)?; c.profiles.push(p); }
        c.plain = c.profiles.iter().any(|p| p.light.as_ref().map(|l| l.raw.len() <= 16).unwrap_or(false));
        c.bright = get!("Brightness", self.exact::<4>("/u/app/ui/lbrt")).map(|b| b.to_vec()); c.stealth = get!("Stealth mode", self.first("/u/app/ui/stlm", 4)).map(|v| v == 1);
        c.lantern = get!("Lantern light", self.whole("/p/app/ltrn/colr")).map(|b| light(&b));
        if self.proxy {
            c.total = get!("Total hits", self.count("/p/app/odom/0/nc")); for k in ["/p/app/ltrn/time", "/u/bat/msoc", "/u/app/rdym/hc", "/p/app/info/dpd", "/p/app/info/drem", "/p/app/tmpo", "/p/app/timo", "/p/app/stat/elap", "/p/app/stat/tott"] { self.peek(k)?; } c.missing = miss; return Ok(c); }
        c.lantern_secs = get!("Lantern time", self.real("/p/app/ltrn/time"));
        c.limit = get!("Charge limit", self.real("/u/bat/msoc")).filter(|x| *x > 0.0 && *x <= 100.0); c.ready = get!("Ready mode", self.real("/u/app/rdym/hc")).map(|v| v as i8);
        c.total = get!("Total hits", self.count("/p/app/odom/0/nc")); c.daily = get!("Hits a day", self.count("/p/app/info/dpd")); c.left = get!("Hits left", self.count("/p/app/info/drem"));
        c.missing = miss; Ok(c)
    }
    fn put(&mut self, path: &str, at: usize, flags: u8, data: &[u8]) -> Result<(), Fail> {
        let mut b = (at as u16).to_le_bytes().to_vec(); b.push(flags); b.extend(path.as_bytes()); b.push(0); b.extend(data);
        let r = self.w.call(WRITE, &b).map(|_| ()); crate::log::write(&format!("puffco: write {path} {at} {flags} {} {r:?}", hex(data))); r
    }
    fn real_to(&mut self, path: &str, v: f64) -> Result<(), Fail> { if self.whole { self.put(path, 0, 0, &((v * steps(path)).round() as i32).to_le_bytes()) } else { self.put(path, 0, 0, &(v as f32).to_le_bytes()) } }
    /// Saves a number and checks that it stayed.
    fn keep(&mut self, path: &str, v: f64) -> Result<(), Fail> { self.real_to(path, v)?; if (self.real(path)? - v).abs() < 0.6 { Ok(()) } else { Err(Fail::No(0xf0)) } }
    /// Saves something longer in pieces that each fit one message, then reads it back.
    fn blob(&mut self, path: &str, data: &[u8]) -> Result<(), Fail> {
        let room = self.room.saturating_sub(7 + path.len()).max(1); let mut at = 0;
        while at < data.len() {
            let piece = &data[at..data.len().min(at + room)]; let first = at == 0;
            let mut r = Err(Fail::No(0)); for flags in if first { &[1u8, 4, 0][..] } else { &[0u8][..] } { r = self.put(path, at, *flags, piece); if !matches!(r, Err(Fail::No(_))) { break; } } r?; at += piece.len();
        }
        // The Peak keeps whatever was behind a shorter light, so that is cleared.
        if data.len() > 8 { match self.put(path, data.len(), 0, &vec![0; room.min(64)]) { Err(e @ Fail::Gone(_)) => return Err(e), _ => {} } }
        let mut back = vec![]; while back.len() < data.len() { let p = self.part(path, back.len(), self.room.min(data.len() - back.len()))?; if p.is_empty() { break; } back.extend(p); }
        if back == data { Ok(()) } else { Err(Fail::No(0xf0)) }
    }
    fn mode(&mut self, m: u8) -> Result<(), Fail> { self.put("/p/app/mc", 0, 0, &[m]) }
    fn light_bytes(v: &Value, plain: bool) -> Option<Vec<u8>> {
        // An exact copy goes back exactly as it was. It still has to be something that reads as a light.
        if let Some(r) = v["raw"].as_str() { return unhex(r).filter(|b| b.len() <= 4096 && if plain { b.len() == 8 } else { let mut i = 0; b.len() > 8 && matches!(cbor(b, &mut i, 0), Some(C::Map(_))) && i == b.len() }); }
        if plain { let mut b = unhex(v["table"][0].as_str()?.strip_prefix('#')?).filter(|b| b.len() == 3)?; b.extend([0; 5]); return Some(b); } build(v)
    }
    /// Turns the lantern back to how it was before a light was tried on it.
    fn calm(&mut self, c: &Copy) -> Result<(), Fail> { let r = self.put("/p/app/ltrn/cmd", 0, 0, &[0]); if let Some(b) = c.lantern.as_ref().and_then(|l| unhex(&l.raw)) { self.blob("/p/app/ltrn/colr", &b)?; } r }
    /// Does one thing the page asked for. The words that come back are shown on the page.
    fn act(&mut self, v: &Value, c: &mut Copy, live: &mut bool) -> Result<String, Fail> {
        self.loud = true; let i = v["i"].as_u64().unwrap_or(9) as usize; let hot = |s: u8| (7..=9).contains(&s); let no = |w: &str| Ok(format!("!{w}"));
        let what = v["do"].as_str().unwrap_or(""); if *live && !matches!(what, "show" | "calm" | "stop") { *live = false; self.calm(c)?; }
        // Nobody has worked these out on a Proxy yet, and guessing could make it far too hot.
        if self.proxy && matches!(what, "longer" | "hotter" | "lantern_time") { return no("That does not work on a Proxy yet."); }
        if self.proxy && what == "profile" && (!self.sure || c.profiles.get(i).is_none_or(|p| p.temp.is_none() || v["secs"].is_number() && p.secs.is_none())) { return no("Your Proxy keeps its temperatures in a way Phoenix VR does not know, so nothing was changed."); }
        if self.proxy && !c.plain && matches!(what, "light" | "show") && !v["light"]["raw"].is_string() { return no("New lights do not work on a Proxy yet."); }
        match what {
            "heat" if i < 4 => {
                let s = self.byte("/p/app/stat/id")?; if hot(s) { return no("Your Peak is already heating."); } if self.byte("/p/htr/chmt").ok() == Some(0) { return no("Put the chamber in first."); }
                self.put("/p/app/hcs", 0, 0, &[i as u8])?; self.extra = 0.0; self.mode(7)?;
                // A party light is only lent to this session. The preset keeps its own.
                if let Some(b) = v.get("light").filter(|l| l.is_object() && !c.plain && !self.proxy && (l["kind"] != "particles" || c.api >= PARTICLES)).and_then(build) { if let Err(e @ Fail::Gone(_)) = self.blob("/p/app/thc/colr", &b) { return Err(e); } }
                Ok(String::new())
            }
            "stop" => {
                // Both ways to end it are tried, and a light that is being shown only goes back after that.
                let a = self.mode(8); if let Err(e @ Fail::Gone(_)) = a { return Err(e); } std::thread::sleep(Duration::from_millis(100)); let b = self.mode(2); if a.is_err() { b?; } else if let Err(e @ Fail::Gone(_)) = b { return Err(e); }
                if *live { *live = false; let _ = self.calm(c); } Ok("Stopped".into())
            }
            "longer" => { if !matches!(self.byte("/p/app/stat/id")?, 7 | 8) { return no("Your Peak is not heating."); } self.real_to("/p/app/timo", 15.0)?; Ok("15 seconds added".into()) }
            "hotter" => { if !matches!(self.byte("/p/app/stat/id")?, 7 | 8) { return no("Your Peak is not heating."); } let n = self.now()?; let up = |t: Option<f64>| t.map(|t| t * 1.8 + 32.0); let at = up(n.profile.and_then(|p| c.profiles.get(p.max(0) as usize)).and_then(|p| p.temp)).unwrap_or(572.0) + self.extra;
                // What was added before a dropped connection is forgotten here, so what the Peak itself says counts too.
                if at.max(up(n.goal).unwrap_or(0.0)).max(up(n.temp).unwrap_or(0.0)) + 10.0 > MOST + 0.5 { return no("That is as hot as Phoenix VR goes."); } // Counted before it is known to have arrived, because a lost answer does not mean a lost request.
                self.extra += 10.0; if let Err(e) = self.real_to("/p/app/tmpo", 10.0 / 1.8) { if matches!(e, Fail::No(_)) { self.extra -= 10.0; } return Err(e); } Ok("10 degrees added".into()) }
            "pick" if i < 4 => { if hot(self.byte("/p/app/stat/id")?) { return no("Wait until your Peak has finished heating."); } self.put("/p/app/hcs", 0, 0, &[i as u8])?; Ok(String::new()) }
            "profile" if i < 4 => {
                if hot(self.byte("/p/app/stat/id")?) { return no("Wait until your Peak has finished heating."); }
                let at = |k: &str| format!("/u/app/hc/{i}/{k}"); let n = |k: &str, lo: f64, hi: f64| v[k].as_f64().filter(|x| x.is_finite()).map(|x| x.clamp(lo, hi));
                if let Some(x) = n("f", 400.0, if self.proxy { MOST_PROXY } else { MOST }) { self.keep(&at("temp"), (x - 32.0) / 1.8)?; } if let Some(x) = n("secs", 15.0, 120.0) { self.keep(&at("time"), x)?; }
                if let Some(x) = match v["vapor"].as_str() { Some("Smooth") => Some(0.0), Some("Bold") => Some(0.5), Some("Intense") => Some(1.0), Some("Extreme") => Some(1.5), _ => None }.filter(|_| !self.proxy) { self.real_to(&at("intn"), x)?; }
                if self.proxy {} else if let Some(x) = n("boost", 1.0, 36.0) { self.keep(&at("btmp"), x)?; } if self.proxy {} else if let Some(x) = n("boost_secs", 1.0, 60.0) { self.keep(&at("btim"), x)?; }
                if let Some(t) = v["name"].as_str() { let mut b = String::new(); for ch in t.trim().chars().filter(|c| !c.is_control()) { if b.len() + ch.len_utf8() > 20 { break; } b.push(ch); } if !b.is_empty() { let mut b = b.into_bytes(); b.push(0); self.put(&at("name"), 0, 0, &b)?; } }
                if self.byte("/p/app/hcs").ok() == Some(i as u8) { self.put("/p/app/hcs", 0, 0, &[i as u8])?; }
                c.profiles[i] = self.profile(i, &mut vec![])?; Ok(format!("{} is saved on your Peak", c.profiles[i].name))
            }
            "light" => {
                if hot(self.byte("/p/app/stat/id")?) { return no("Wait until your Peak has finished heating."); }
                let Some(b) = Self::light_bytes(&v["light"], c.plain) else { return no(if c.plain { "This Peak's software only takes plain colors." } else { "That light could not be read." }) };
                if v["light"]["kind"] == "particles" && c.api < PARTICLES { return no("Lava lamp and Confetti need newer software on your Peak. Update it in the Puffco app."); }
                let mut done = vec![]; let on = self.byte("/p/app/hcs").unwrap_or(255) as usize;
                for t in v["to"].as_array().into_iter().flatten() {
                    if t == "lantern" { self.blob("/p/app/ltrn/colr", &b)?; c.lantern = Some(light(&b)); done.push("the lantern".to_string()); }
                    else if let Some(k) = t.as_u64().filter(|k| *k < 4).map(|k| k as usize) {
                        self.blob(&format!("/u/app/hc/{k}/colr"), &b)?;
                        if c.plain && !self.proxy { for s in ["phcl", "accl"] { if let Err(e @ Fail::Gone(_)) = self.put(&format!("/u/app/hc/{k}/{s}"), 0, 0, &b) { return Err(e); } } }
                        if on == k { if let Err(e @ Fail::Gone(_)) = self.blob("/p/app/thc/colr", &b) { return Err(e); } }
                        c.profiles[k].light = Some(light(&b)); done.push(c.profiles[k].name.clone());
                    }
                }
                if done.is_empty() { no("Pick where to put it.") } else { Ok(format!("Saved to {}", done.join(", "))) }
            }
            "show" => {
                if hot(self.byte("/p/app/stat/id")?) { return no("The lights can't be tried while your Peak is heating."); }
                if v["light"]["kind"] == "particles" && c.api < PARTICLES { return no("Lava lamp and Confetti need newer software on your Peak."); }
                let Some(b) = Self::light_bytes(&v["light"], c.plain) else { return no("That light could not be shown.") }; *live = true; self.blob("/p/app/ltrn/colr", &b)?; self.put("/p/app/ltrn/cmd", 0, 0, &[1])?; Ok(String::new())
            }
            "calm" => { if *live { *live = false; self.calm(c)?; } Ok(String::new()) }
            "lantern" => { self.put("/p/app/ltrn/cmd", 0, 0, &[(v["on"] == true) as u8])?; Ok(if v["on"] == true { "Lantern on" } else { "Lantern off" }.into()) }
            "lantern_time" => { let s = v["secs"].as_f64().unwrap_or(7200.0).clamp(60.0, 28800.0); self.keep("/p/app/ltrn/time", s)?; c.lantern_secs = Some(s); Ok("Saved".into()) }
            "bright" => { let b: Vec<u8> = v["all"].as_array().map(|a| a.iter().take(4).map(|x| x.as_u64().unwrap_or(255).min(255) as u8).collect()).unwrap_or_default(); if b.len() != 4 { return no("That brightness could not be read."); } self.put("/u/app/ui/lbrt", 0, 0, &b)?; c.bright = Some(self.exact::<4>("/u/app/ui/lbrt")?.to_vec()); Ok(String::new()) }
            "stealth" => { let on = v["on"] == true; self.put("/u/app/ui/stlm", 0, 0, &[on as u8])?; c.stealth = Some(self.first("/u/app/ui/stlm", 4)? == 1); Ok(if on { "Stealth mode on" } else { "Stealth mode off" }.into()) }
            _ => no("Phoenix VR does not know how to do that."),
        }
    }
    /// Puts the inhale readings in the log: seconds into the session, how hard, and the temperature.
    fn drawn(&mut self) { if !self.drew.is_empty() { crate::log::write(&format!("puffco: inhale {}", self.drew.join(" "))); self.drew.clear(); } }
    fn draws(&mut self, n: &Now, d: Option<f64>) { if n.state == 8 { self.drew.push(format!("{:.1}={:.2},{:.0}C", n.gone.unwrap_or(-1.0), d.unwrap_or(-1.0), n.temp.unwrap_or(-1.0))); if self.drew.len() >= 40 { self.drawn(); } } }
    pub fn now(&mut self) -> Result<Now, Fail> {
        self.loud = false; let ok = |r: Result<f64, Fail>| match r { Ok(v) => Ok(Some(v)), Err(Fail::No(_)) => Ok(None), Err(e) => Err(e) };
        let mut n = Now { state: self.byte("/p/app/stat/id")?, charge: 4, ..Default::default() }; if self.proxy && n.state != self.seen { self.seen = n.state; self.loud = true; }
        // An inhale comes and goes quickly, so in between it is the only thing that is asked for.
        if let Some((k, at, times)) = self.kept.take().filter(|k| n.state == 8 && !self.mute && k.2 < 3) {
            let d = ok(self.real("/p/app/led/dif"))?; let mut n = k.clone(); n.draw = d.filter(|d| (0.0..=1.5).contains(d)); let past = at.elapsed().as_secs_f64(); n.gone = k.gone.map(|g| k.all.map_or(g + past, |a| (g + past).min(a.max(g)))); self.draws(&n, d); self.kept = Some((k, at, times + 1)); return Ok(n);
        }
        n.temp = ok(self.real("/p/app/htr/temp"))?.filter(|t| (-20.0..=400.0).contains(t)); n.battery = ok(self.real("/p/bat/soc"))?.map(|b| b.round().clamp(0.0, 100.0) as u8);
        match self.byte("/p/bat/chg/stat") { Ok(v) => n.charge = v, Err(e @ Fail::Gone(_)) => return Err(e), _ => {} } match self.byte("/p/app/hcs") { Ok(v) => n.profile = Some(v as i8), Err(e @ Fail::Gone(_)) => return Err(e), _ => {} }
        if (7..=9).contains(&n.state) { n.gone = ok(self.real("/p/app/stat/elap"))?; n.all = ok(self.real("/p/app/stat/tott"))?; if self.whole {
            // Its clock is only shown when it fits the time the preset has.
            let want = n.profile.and_then(|i| *self.secs.get(usize::try_from(i).ok()?)?); let per = n.all.zip(want).filter(|_| n.state == 8).and_then(|(a, w)| [200.0, 1000.0, 100.0, 1.0].into_iter().find(|k| (a / k - w).abs() <= w * 0.25)); n.all = n.all.zip(per).map(|(a, k)| a / k); n.gone = n.gone.zip(per).map(|(a, k)| a / k);
        } n.goal = ok(self.real("/p/app/htr/tcmd"))?.filter(|t| (150.0..=360.0).contains(t));
            if !self.mute { let d = ok(self.real("/p/app/led/dif"))?; if d.is_none() { self.mute = true; crate::log::write("puffco: does not say how hard somebody inhales"); } else {
                self.draws(&n, d);
            } n.draw = d.filter(|d| (0.0..=1.5).contains(d)); }
        } else { self.extra = 0.0; self.drawn(); }
        if n.state == 8 { self.kept = Some((n.clone(), Instant::now(), 0)); } Ok(n)
    }
}
pub fn set(sh: &Shared, s: &str, m: impl Into<String>) { let m = m.into(); let mut l = sh.live.lock().unwrap(); if l.peak.state != s || l.peak.msg != m { crate::log::write(&format!("puffco: {s} {m}")); } l.peak.state = s.into(); l.peak.msg = m; if s != "on" && s != "reading" { l.peak.now = None; } if s == "off" { l.peak.adding = false; } l.peak.wrong = false; }
fn file(n: &str) -> std::path::PathBuf { crate::log::dir().join(n) }
fn read(n: &str) -> Option<Copy> { std::fs::read(file(n)).ok().and_then(|b| serde_json::from_slice(&b).ok()) }
fn store(n: &str, c: &Copy) { if let Ok(b) = serde_json::to_vec_pretty(c) { if let Err(e) = std::fs::write(file(n), b) { crate::log::write(&format!("puffco: could not save: {e}")); } } }
const COPY: &str = "puffco.json"; const FIRST: &str = "puffco-original.json"; const DABS: &str = "puffco-dabs.json";
const KNOWN: &str = "puffco-devices.json";
fn plain(a: &str) -> String { a.chars().filter(|c| c.is_ascii_alphanumeric()).take(16).collect() }
/// Each Peak has its own copy, so the settings and lights of one never end up on another.
fn own(n: &str, a: &str) -> String { n.replace(".json", &format!("-{}.json", plain(a))) }
fn shot(a: &str) -> std::path::PathBuf { file(&format!("puffco-{}.png", plain(a))) }
fn remember(k: &[Known]) { if let Ok(b) = serde_json::to_vec_pretty(k) { if let Err(e) = std::fs::write(file(KNOWN), b) { crate::log::write(&format!("puffco: could not save: {e}")); } } }
/// The pictures for the colors that come with the app. They are part of it, because updates from before 1.9.1 leave folders out.
const COLORS: [(&str, &[u8]); 18] = [
    ("Original", include_bytes!("../assets/peak/Original.png")),
    ("Onyx", include_bytes!("../assets/peak/Onyx.png")),
    ("Pearl", include_bytes!("../assets/peak/Pearl.png")),
    ("Desert", include_bytes!("../assets/peak/Desert.png")),
    ("Opal", include_bytes!("../assets/peak/Opal.png")),
    ("Indiglow", include_bytes!("../assets/peak/Indiglow.png")),
    ("Guardian", include_bytes!("../assets/peak/Guardian.png")),
    ("Flourish", include_bytes!("../assets/peak/Flourish.png")),
    ("Storm", include_bytes!("../assets/peak/Storm.png")),
    ("Daybreak", include_bytes!("../assets/peak/Daybreak.png")),
    ("Plasma", include_bytes!("../assets/peak/Plasma.png")),
    ("Glacier", include_bytes!("../assets/peak/Glacier.png")),
    ("ProxyOnyx", include_bytes!("../assets/peak/ProxyOnyx.png")),
    ("ProxyHaze", include_bytes!("../assets/peak/ProxyHaze.png")),
    ("ProxyPine", include_bytes!("../assets/peak/ProxyPine.png")),
    ("ProxyCore", include_bytes!("../assets/peak/ProxyCore.png")),
    ("ProxyPipePine", include_bytes!("../assets/peak/ProxyPipePine.png")),
    ("ProxyHazeCore", include_bytes!("../assets/peak/ProxyHazeCore.png")),
];
/// Somebody can use their own instead, from a folder called peak-pictures, next to the app or with its settings.
fn color_file(n: &str) -> Option<std::path::PathBuf> { let mut v = vec![crate::log::dir()]; if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf())) { v.insert(0, d); } v.into_iter().map(|d| d.join("peak-pictures").join(format!("{n}.png"))).find(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() < 4_000_000)) }
/// Onyx Proxies that were turned into an Onyx Core before they were sold, and the first one of each batch. This is Puffco's own list.
const CORES: [(&str, u32); 10] = [("10AE-BAH016", 0), ("10AE-BAH505", 0), ("10AE-BAH515", 0), ("10AE-BBH485", 0), ("10AE-BCH016", 111), ("10AE-BCH026", 0), ("10AE-BCH485", 0), ("10AE-BCH495", 0), ("10AE-BCH505", 0), ("10AE-BCH525", 0)];
/// The first two digits of a serial number say what it was made as.
fn made(serial: &str) -> Option<u32> {
    let n = |x: &str| if x.bytes().all(|b| b.is_ascii_digit()) { x.parse::<u32>().ok() } else { None };
    if let Some((a, b)) = serial.rsplit_once('-') { if b.len() == 5 && n(b).is_some_and(|b| CORES.iter().any(|c| c.0 == a && b >= c.1)) { return Some(12); } }
    serial.get(..2).and_then(n)
}
/// Which Proxy it is, the way Puffco's own app tells: by its serial number, because a Core reports the same color number as the glass one.
fn proxy_made(n: u32) -> &'static str { match n { 10 => "ProxyOnyx", 11 => "ProxyHaze", 14 => "ProxyPipePine", 12 => "ProxyCore", 13 => "ProxyPine", 17 => "ProxyHazeCore", _ => "" } }
/// The color number alone, for one that does not share a serial number this knows. Its name is then all that can tell a Core.
fn proxy_model(n: u32, core: bool) -> &'static str { match (n, core) { (0, false) => "ProxyOnyx", (0, true) => "ProxyCore", (1, false) => "ProxyHaze", (1, true) => "ProxyHazeCore", (2, false) => "ProxyPipePine", (2, true) => "ProxyPine", _ => "" } }
/// The serial number decides, then the color number. One that is in neither list is learned: once somebody picked a picture for it, every Proxy with that number gets it. The name is only a guess for the first time.
fn proxy_color(known: &[Known], at: &str, made: Option<u32>, code: Option<u32>, name: &str) -> String {
    let m = made.map(proxy_made).unwrap_or(""); if !m.is_empty() { return m.into(); }
    if let Some(n) = code { let m = proxy_model(n, name.to_lowercase().contains("core")); if !m.is_empty() { return m.into(); } let like = |k: &&Known| k.code == Some(n) && k.address != at && k.model.starts_with("Proxy"); if let Some(k) = known.iter().filter(like).find(|k| k.look.starts_with("Proxy")) { return k.look.clone(); } }
    proxy_look(name).into()
}
fn proxy_look(name: &str) -> &'static str { let n = name.to_lowercase(); let has = |w: &[&str]| w.iter().any(|x| n.contains(x)); if has(&["pine", "green"]) { "ProxyPine" } else if has(&["haze"]) { if n.contains("core") { "ProxyHazeCore" } else { "ProxyHaze" } } else if n.contains("core") { "ProxyCore" } else { "ProxyOnyx" } }
fn color_picture(n: &str) -> Option<Vec<u8>> { color_file(n).and_then(|p| std::fs::read(p).ok()).or_else(|| COLORS.iter().find(|c| c.0 == n).map(|c| c.1.to_vec())) }
fn packed() -> Vec<String> { COLORS.iter().map(|c| c.0.to_string()).collect() }
/// For the window: "/peakpic/A4C1....png".
pub fn photo(path: &str) -> Option<Vec<u8>> { let n = path.strip_prefix("/peakpic/")?.strip_suffix(".png")?; if let Some(c) = n.strip_prefix("color-") { if c != plain(c) { return None; } return color_picture(c); } if n.is_empty() || n != plain(n) { return None; } std::fs::read(shot(n)).ok() }
/// Puts the Peak that was just read on top of the list.
fn know(sh: &Shared, c: &Copy) {
    let a = sh.live.lock().unwrap().peak.whose.clone(); if a.is_empty() { return; } store(&own(COPY, &a), c);
    let mut l = sh.live.lock().unwrap(); let model = if c.proxy { proxy_color(&l.peak.known, &a, c.made, c.code, &c.name) } else { c.model.clone() }; let old = l.peak.known.iter().position(|k| k.address == a).map(|i| l.peak.known.remove(i)).unwrap_or_default();
    let k = Known { address: a, name: c.name.clone(), model, code: c.code, chamber: c.chamber.clone(), day: crate::win::day(), ..old }; l.peak.known.insert(0, k); l.peak.known.truncate(20); let k = l.peak.known.clone(); drop(l); remember(&k);
}
/// Whether this Peak was ever connected and read. Only those are gone back to.
pub fn met(known: &[Known], a: &str) -> bool { !a.is_empty() && known.iter().any(|k| k.address == a) }
fn not_yours(n: &str, w: &str) -> String { let n = if n.trim().is_empty() { "The one you picked".into() } else { format!("\"{}\"", n.trim()) }; format!("{n} did not connect, so it was not saved. If it is yours: {}", w.replace("press Connect", "pick it again")) }
/// A pick that never connected leaves nothing behind: the Peak from before is the current one again.
pub fn unpick(sh: &Shared, was: (String, String), n: &str, w: &str) {
    let was = if met(&sh.live.lock().unwrap().peak.known, &was.0) { was } else { Default::default() };
    turn_to(sh, &was.0); { let mut s = sh.settings.lock().unwrap(); s.peak.address = was.0; s.peak.name = was.1; s.save(); }
    set(sh, "error", not_yours(n, w)); sh.live.lock().unwrap().peak.wrong = true;
}
/// From here on it is about this Peak. What is on the page belongs to the one before, unless it is the same one.
pub fn turn_to(sh: &Shared, a: &str) {
    let mut l = sh.live.lock().unwrap(); let p = &mut l.peak; if p.whose == a { return; } let new = p.whose.is_empty() && p.known.is_empty(); p.whose = a.into(); if new { return; }
    p.copy = read(&own(COPY, a)); p.first = read(&own(FIRST, a)); p.back = false; p.whole = false;
}
/// "look" {address, look}, "photo" {address, data} where no data takes it away, "forget" {address}, and "pic" {w, h, data} for the panel.
pub fn manage(sh: &Shared, v: &Value) {
    use base64::Engine; let a = v["address"].as_str().unwrap_or("").to_string(); let data = v["data"].as_str().unwrap_or(""); let bytes = || if data.len() < 6_000_000 { base64::engine::general_purpose::STANDARD.decode(data).ok() } else { None };
    if v["what"] == "pic" { let (w, h) = (v["w"].as_u64().unwrap_or(0) as usize, v["h"].as_u64().unwrap_or(0) as usize); let px = bytes().filter(|b| (1..=600).contains(&w) && (1..=600).contains(&h) && b.len() == w * h * 4); let mut l = sh.live.lock().unwrap(); let n = l.peak.pic.as_ref().map(|p| p.0).unwrap_or(0) + 1; l.peak.pic = px.map(|px| (n, std::sync::Arc::new(crate::panel::Pic { w, h, px }))); return; }
    let mut l = sh.live.lock().unwrap(); let Some(i) = l.peak.known.iter().position(|k| k.address == a) else { return };
    match v["what"].as_str().unwrap_or("") {
        "look" => l.peak.known[i].look = v["look"].as_str().unwrap_or("").chars().filter(|c| c.is_ascii_alphabetic()).take(20).collect(),
        "photo" if data.is_empty() => { l.peak.known[i].photo = 0; let _ = std::fs::remove_file(shot(&a)); }
        "photo" => match bytes().filter(|b| b.starts_with(b"\x89PNG") && b.len() < 4_000_000) { Some(b) if std::fs::write(shot(&a), &b).is_ok() => l.peak.known[i].photo += 1, _ => { drop(l); say(sh, "!That photo could not be saved."); return; } },
        "forget" => { l.peak.known.remove(i); for p in [shot(&a), file(&own(COPY, &a)), file(&own(FIRST, &a))] { let _ = std::fs::remove_file(p); }
            if l.peak.whose == a { l.peak.whose.clear(); l.peak.copy = None; l.peak.first = None; let _ = std::fs::remove_file(file(COPY)); let _ = std::fs::remove_file(file(FIRST)); let k = l.peak.known.clone(); drop(l); remember(&k); { let mut s = sh.settings.lock().unwrap(); s.peak.address.clear(); s.peak.name.clear(); s.save(); } return; } }
        _ => return,
    }
    let k = l.peak.known.clone(); drop(l); remember(&k);
}
/// Everything kept from last time. Before there was a list there was only one Peak, so that one starts it.
pub fn load(address: &str, name: &str) -> Info {
    let copy = read(COPY); let mut known: Vec<Known> = std::fs::read(file(KNOWN)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(); known.retain(|k| !plain(&k.address).is_empty());
    if known.is_empty() && !address.is_empty() && copy.is_some() { let c = copy.clone().unwrap_or_default(); store(&own(COPY, address), &c); if let Some(f) = read(FIRST) { store(&own(FIRST, address), &f); } known.push(Known { address: address.into(), name: if c.name.is_empty() { name.into() } else { c.name }, model: c.model, code: c.code, chamber: c.chamber, day: crate::win::day(), ..Default::default() }); remember(&known); }
    Info { whose: address.into(), known, pack: packed(), copy, ..start() }
}
fn start() -> Info { Info { state: "off".into(), first: read(FIRST), dabs: std::fs::read(file(DABS)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(), ..Default::default() } }
/// People name a Peak after its color, so a name can give it away. It only decides which list it is in.
pub fn peakish(name: &str) -> bool { let n = name.to_lowercase(); !n.contains("pivot") && ["puffco", "proxy", "peak", "onyx", "pearl", "opal", "indiglow", "guardian", "desert", "flourish", "storm", "daybreak", "plasma", "glacier"].iter().any(|x| n.contains(x)) }
/// What is on the page stays where it is. New ones go below, so nothing moves away from under the mouse.
pub fn line_up(list: &mut Vec<(String, String, bool)>, now: impl IntoIterator<Item = (String, String, bool)>) {
    for x in now { if let Some(y) = list.iter_mut().find(|y| y.0 == x.0) { y.1 = x.1; y.2 |= x.2; } else if list.len() < 100 { list.push(x); } }
}
/// Tells the page what came of something. Words that start with ! are bad news.
pub fn say(sh: &Shared, w: &str) { if w.is_empty() { return; } let w = &if sh.live.lock().unwrap().peak.copy.as_ref().is_some_and(|c| c.proxy) { w.replace("Peak", "Proxy") } else { w.to_string() }; crate::log::write(&format!("puffco: {w}")); let mut l = sh.live.lock().unwrap(); let n = l.peak.note.0 + 1; l.peak.note = (n, !w.starts_with('!'), w.trim_start_matches('!').into()); }
/// Goes through what was pressed while the Peak could not hear it, for as long as `wait`. A Stop is kept and done first once it is back.
/// Anything else is dropped, so nothing heats up later when nobody expects it any more. Hands back a request about the connection itself.
pub fn sift(sh: &Shared, rx: &Receiver<Do>, wait: Duration) -> Result<Option<Do>, ()> {
    let end = Instant::now() + wait; let (mut missed, mut closed, mut found) = (false, false, None);
    loop {
        match rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
            Ok(Do::Act(v)) if v["do"] == "stop" => sh.live.lock().unwrap().peak.owe_stop(), Ok(Do::Act(_)) => missed = true, Ok(Do::Connect | Do::Read) => {}
            Ok(d) => { found = Some(d); break; } Err(RecvTimeoutError::Timeout) => break, Err(RecvTimeoutError::Disconnected) => { closed = true; break; }
        }
    }
    if missed { say(sh, "!Not done. Your Peak could not be reached."); } if closed { Err(()) } else { Ok(found) }
}
/// How a visit to the Peak ended.
pub enum End { Asked(Do), Lost(String), Closing }
/// A Stop from while the line was gone. After two minutes it is no longer about this session.
fn owed(sh: &Shared, p: &mut Peak, state: u8) -> Result<(), Fail> {
    let Some(t) = sh.live.lock().unwrap().peak.stop.take() else { return Ok(()) }; if t.elapsed() > Duration::from_secs(120) || !(7..=9).contains(&state) { return Ok(()); }
    match p.act(&json!({"do": "stop"}), &mut Copy::default(), &mut false) { Ok(w) => { say(sh, &w); Ok(()) } Err(e) => { sh.live.lock().unwrap().peak.owe_stop(); Err(e) } }
}
/// Reads everything once, then keeps an eye on it until somebody asks for something else.
pub fn visit(sh: &Shared, w: &mut dyn Wire, rx: &Receiver<Do>) -> End {
    let lost = |e: Fail| End::Lost(match e { Fail::Gone(w) => w, Fail::No(c) => format!("it answered with an error ({c})") });
    set(sh, "reading", "Reading your settings");
    let mut p = match Peak::open(w) { Ok(p) => p, Err(e) => return lost(e) };
    // Coming back in the middle of a session, everything is known already, and Stop has to work right away.
    let (old, extra) = { let mut l = sh.live.lock().unwrap(); if std::mem::take(&mut l.peak.back) { (l.peak.copy.clone(), l.peak.extra) } else { (None, 0.0) } };
    let state = match p.byte("/p/app/stat/id") { Ok(s) => s, Err(e) => return lost(e) }; if let Err(e) = owed(sh, &mut p, state) { return lost(e); }
    let hot = old.is_some() && (7..=9).contains(&state); if hot { p.extra = extra; set(sh, "on", ""); }
    let (mut all, mut live, mut copy, mut was_hot, mut late) = (!hot, false, old.filter(|_| hot).unwrap_or_default(), false, hot);
    loop {
        if all {
            if live { live = false; if let Err(e) = p.calm(&copy) { return lost(e); } }
            match p.copy() { Ok(c) => copy = c, Err(e) => return lost(e) }
            crate::log::write(&format!("puffco: copied {} profiles, not shared: {:?}", copy.profiles.len(), copy.missing)); store(COPY, &copy); know(sh, &copy);
            { let mut l = sh.live.lock().unwrap(); if l.peak.first.is_none() { store(FIRST, &copy); store(&own(FIRST, &l.peak.whose), &copy); l.peak.first = Some(copy.clone()); } l.peak.copy = Some(copy.clone()); }
            all = false; late = false; sh.live.lock().unwrap().peak.whole = true; set(sh, "on", "");
            // Whatever was pressed during the long read is too old to act on, apart from Stop.
            match sift(sh, rx, Duration::ZERO) { Err(()) => return End::Closing, Ok(Some(d)) => return End::Asked(d), Ok(None) => {} }
            let state = match p.byte("/p/app/stat/id") { Ok(s) => s, Err(e) => return lost(e) }; if let Err(e) = owed(sh, &mut p, state) { return lost(e); }
        }
        let began = Instant::now();
        let mut n = match p.now() { Ok(n) => n, Err(e) => return lost(e) };
        if began.elapsed() > Duration::from_secs(3) { match sift(sh, rx, Duration::ZERO) { Err(()) => return End::Closing, Ok(Some(d)) => return End::Asked(d), Ok(None) => {} } if let Err(e) = owed(sh, &mut p, n.state) { return lost(e); } }
        // A Peak that keeps its goal to itself is still going for what the preset says, and whatever was added.
        if n.goal.is_none() { n.goal = n.profile.and_then(|i| copy.profiles.get(usize::try_from(i).ok()?)).and_then(|x| x.temp).map(|t| t + p.extra / 1.8); }
        let wait = if n.state == 8 && n.draw.is_some() { 120 } else if (7..=9).contains(&n.state) { 500 } else if n.state <= 4 { 4000 } else if sh.live.lock().unwrap().vr { 3000 } else { 1500 };
        // The Peak adds to its own count while it is hot or right after, so that is read again once it has cooled down.
        let hot = (7..=9).contains(&n.state); if was_hot && !hot { match p.count("/p/app/odom/0/nc") { Ok(t) => { copy.total = Some(t); store(COPY, &copy); sh.live.lock().unwrap().peak.copy = Some(copy.clone()); } Err(e @ Fail::Gone(_)) => return lost(e), _ => {} } } was_hot = hot; if late && !hot { all = true; late = false; }
        { let mut l = sh.live.lock().unwrap(); if l.peak.tally(n.state, crate::win::day()) { if let Ok(b) = serde_json::to_vec(&l.peak.dabs) { if let Err(e) = std::fs::write(file(DABS), b) { crate::log::write(&format!("puffco: could not save: {e}")); } } } if hot { l.peak.hot_at = Some(Instant::now()); } else { l.peak.hot_at = None; } l.peak.extra = p.extra; if n.gone.zip(l.peak.now.as_ref().and_then(|x| x.gone)).is_some_and(|(a, b)| a + 2.0 < b) { l.peak.pull.again(); } l.peak.pull.add(n.state, n.draw, n.goal, copy.proxy, Instant::now()); l.peak.now = Some(n); l.peak.live = live; }
        let mut next = match rx.recv_timeout(Duration::from_millis(wait)) { Ok(d) => Some(d), Err(RecvTimeoutError::Timeout) => None, Err(RecvTimeoutError::Disconnected) => return End::Closing };
        while let Some(d) = next.take() {
            match d {
                Do::Read => { all = true; set(sh, "reading", "Reading your settings"); }
                Do::Connect => {}
                Do::Act(mut v) => {
                    // While somebody drags a slider only the newest look counts.
                    if v["do"] == "show" || v["do"] == "bright" { while let Ok(d) = rx.try_recv() { match d { Do::Act(n) if n["do"] == v["do"] => v = n, d => { next = Some(d); break; } } } }
                    p.kept = None; let before = copy.clone(); let r = p.act(&v, &mut copy, &mut live); sh.live.lock().unwrap().peak.extra = p.extra;
                    match r { Ok(w) => say(sh, &w), Err(Fail::No(0xf0)) => say(sh, "!Your Peak kept its old setting. Try once more."), Err(Fail::No(c)) => say(sh, &format!("!Your Peak did not accept that ({c}).")), Err(e) => { if v["do"] == "stop" { sh.live.lock().unwrap().peak.owe_stop(); say(sh, "!Lost your Peak. It stops as soon as it is back. To stop it now, use the button on the Peak."); } else if v["do"] == "heat" { sh.live.lock().unwrap().peak.hot_at = Some(Instant::now()); say(sh, "!Lost your Peak. It may be heating, so check it."); } else { say(sh, "!Lost your Peak before that was done."); } return lost(e); } }
                    if copy != before { store(COPY, &copy); } let mut l = sh.live.lock().unwrap(); l.peak.copy = Some(copy.clone()); l.peak.live = live; l.peak.extra = p.extra;
                }
                d => { if live { let _ = p.calm(&copy); } sh.live.lock().unwrap().peak.live = false; return End::Asked(d); }
            }
        }
    }
}
/// A made-up Peak for trying the page without one.
#[cfg(not(windows))]
pub mod pretend {
    use super::*;
    use std::collections::HashMap;
    pub struct Toy { pub files: HashMap<String, Vec<u8>>, pub open: bool, pub polls: u32, pub asked: Vec<u8> }
    fn text(o: &mut Vec<u8>, t: &str) { o.push(0x60 | t.len() as u8); o.extend(t.as_bytes()); }
    fn int(o: &mut Vec<u8>, n: u32) { if n < 24 { o.push(n as u8); } else { o.push(0x1a); o.extend(n.to_be_bytes()); } }
    pub fn lamp(anim: u32, len: u32, speed: u32, offset: &[f64], table: &[u8]) -> Vec<u8> {
        let mut o = vec![0xa1]; text(&mut o, "lamp"); o.push(0xa2); text(&mut o, "name"); text(&mut o, "pikaled2"); text(&mut o, "param"); o.push(0xa5);
        for (k, v) in [("anim", anim), ("speed", speed), ("colorLen", len)] { text(&mut o, k); int(&mut o, v); }
        text(&mut o, "offset"); o.push(0x94); for x in offset { int(&mut o, *x as u32); }
        text(&mut o, "color"); o.push(0x58); o.push(table.len() as u8); o.extend(table); o
    }
    pub fn toy() -> Toy {
        let mut m: HashMap<String, Vec<u8>> = HashMap::new(); let fl = |x: f32| x.to_le_bytes().to_vec();
        let mut p = |k: String, v: Vec<u8>| { m.insert(k, v); };
        let steps = |c: &[[u8; 3]]| c.iter().flat_map(|x| x.repeat(5)).collect::<Vec<u8>>();
        let mut l = [lamp(1, 32, 64, &[0.; 20], &[0x3b, 0x9e, 0xff]), lamp(1, 15, 40, &[0.; 20], &steps(&[[0xff, 0x2d, 0x55], [0xff, 0x6a, 0x1a], [0xff, 0xb0, 0]])), lamp(1, 10, 40, &DISCO.map(|x| x * 2.0), &steps(&[[0xa8, 0x55, 0xf7], [0x3d, 0xd6, 0x8c]])), lamp(7, 30, 100, &[0.; 20], &steps(&[[0xff, 0, 0], [0xff, 0xaa, 0], [0xf6, 0xf6, 0], [0, 0xe0, 0x5a], [0, 0x80, 0xff], [0xa0, 0x20, 0xff]]))];
        l[0].extend([0; 40]);
        for (i, (n, t, s, v)) in [("Low", 254.44f32, 40f32, 0f32), ("Medium", 265.56, 45., 0.5), ("High", 276.67, 50., 1.), ("Peak", 285.0, 60., 1.5)].into_iter().enumerate() { let a = |k: &str| format!("/u/app/hc/{i}/{k}"); p(a("name"), n.into()); p(a("temp"), fl(t)); p(a("time"), fl(s)); p(a("intn"), fl(v)); p(a("btmp"), fl(10.)); p(a("btim"), fl(15.)); p(a("colr"), l[i].clone()); }
        p("/u/sys/name".into(), b"Kova's Peak\0old tail".to_vec()); p("/p/sys/hw/mdcd".into(), 13u32.to_le_bytes().to_vec()); p("/p/sys/fw/ver".into(), vec![39, 0, 0, 0]); p("/p/sys/fw/api".into(), 39u32.to_le_bytes().to_vec()); p("/p/htr/chmt".into(), vec![3]);
        p("/u/app/ui/lbrt".into(), vec![255, 255, 178, 255]); p("/u/app/ui/stlm".into(), vec![0]); p("/p/app/ltrn/colr".into(), l[1].clone()); p("/p/app/ltrn/time".into(), fl(7200.)); p("/u/bat/msoc".into(), fl(80.)); p("/u/app/rdym/hc".into(), fl(-1.));
        for (k, v) in [("odom/0/nc", 1284f32), ("info/dpd", 6.), ("info/drem", 21.)] { let mut b = fl(v); b.extend([0; 8]); p(format!("/p/app/{k}"), b); }
        p("/p/app/stat/id".into(), vec![5]); p("/p/app/htr/temp".into(), fl(24.4)); p("/p/bat/soc".into(), fl(82.)); p("/p/bat/chg/stat".into(), vec![4]); p("/p/app/hcs".into(), vec![1]); p("/p/app/htr/tcmd".into(), fl(265.56));
        Toy { files: m, open: false, polls: 0, asked: vec![] }
    }
    /// The same for a Proxy, which keeps whole numbers.
    pub fn proxy() -> Toy {
        let mut t = toy(); let n = |x: u32| x.to_le_bytes().to_vec(); let mut p = |k: String, v: Vec<u8>| { t.files.insert(k, v); };
        for (i, (f, c)) in [(2544u32, [0u8, 0x60, 0xff]), (2656, [0, 0xff, 0x40]), (2767, [0xff, 0x20, 0]), (2850, [0xff, 0xff, 0xff])].into_iter().enumerate() { let a = |k: &str| format!("/u/app/hc/{i}/{k}"); p(a("temp"), n(f)); p(a("time"), n(8000)); p(a("btmp"), n(56)); p(a("btim"), n(3000)); p(a("intn"), n(50)); p(a("colr"), [&c[..], &[0; 5]].concat()); }
        p("/u/sys/name".into(), b"Kovas Proxy pine".to_vec()); p("/p/sys/fw/api".into(), n(1 << 16 | 12)); p("/p/sys/hw/mdcd".into(), n(2)); p("/p/sys/hw/ser".into(), b"131G-BCH216-00001".to_vec()); p("/p/htr/chmt".into(), vec![4]); p("/p/app/ltrn/colr".into(), vec![0, 0xff, 0x40, 0, 0, 0, 0, 0]);
        p("/p/app/odom/0/nc".into(), n(312)); p("/p/app/htr/temp".into(), n(231)); p("/p/bat/soc".into(), n(9471)); p("/p/app/htr/tcmd".into(), n(2656)); t
    }
    impl Wire for Toy {
        fn call(&mut self, op: u8, b: &[u8]) -> Result<Vec<u8>, Fail> {
            if op == READ && b.ends_with(b"/p/app/stat/id") { self.warm(); } self.asked.push(op); let seed = [7u8; 16];
            match op {
                LIMITS => Ok(vec![0xf1, 0, 0x24, 0, 8, 0]), SEED => Ok(seed.to_vec()), UNLOCK => { self.open = b == token(&seed); if self.open { Ok(vec![]) } else { Err(Fail::No(1)) } }
                READ if self.open => { let (at, n) = (u16::from_le_bytes([b[0], b[1]]) as usize, u16::from_le_bytes([b[2], b[3]]) as usize); let v = self.files.get(std::str::from_utf8(&b[4..]).unwrap()).ok_or(Fail::No(2))?; Ok(v.iter().skip(at).take(n).copied().collect()) }
                WRITE if self.open => {
                    let at = u16::from_le_bytes([b[0], b[1]]) as usize; let z = 3 + b[3..].iter().position(|x| *x == 0).unwrap(); let (path, data) = (String::from_utf8(b[3..z].to_vec()).unwrap(), &b[z + 1..]); assert!(b.len() + 3 <= 125, "one message is too long");
                    if path == "/p/app/mc" { let s = match data[0] { 7 => 7, 8 => 9, _ => 5 }; self.files.insert("/p/app/stat/id".into(), vec![s]); self.polls = 0; return Ok(vec![]); }
                    let f = self.files.entry(path).or_default(); if f.len() < at + data.len() { f.resize(at + data.len(), 0); } f[at..at + data.len()].copy_from_slice(data); Ok(vec![])
                }
                _ => Err(Fail::No(1)),
            }
        }
    }
    impl Toy { fn warm(&mut self) { if self.files["/p/app/stat/id"][0] < 7 { return; } if self.files["/p/sys/fw/api"][2] == 1 { self.polls += 1; let t = (231 + self.polls * 400).min(2656); let n = |x: u32| x.to_le_bytes().to_vec(); self.files.insert("/p/app/htr/temp".into(), n(t)); if t > 2650 { self.files.insert("/p/app/stat/id".into(), vec![8]); self.files.insert("/p/app/stat/elap".into(), n(self.polls * 100)); self.files.insert("/p/app/stat/tott".into(), n(8000)); } return; } self.polls += 1; let t = (24.4 + self.polls as f32 * 40.0).min(265.6); self.files.insert("/p/app/htr/temp".into(), t.to_le_bytes().to_vec()); if t > 265.0 { self.files.insert("/p/app/stat/id".into(), vec![8]); self.files.insert("/p/app/stat/elap".into(), (self.polls as f32 * 0.5).to_le_bytes().to_vec()); self.files.insert("/p/app/stat/tott".into(), 45f32.to_le_bytes().to_vec()); } } }
    pub fn run(sh: Shared, rx: Receiver<Do>) { let mut t; let mut next = None; loop { let d = match next.take() { Some(d) => d, None => match rx.recv() { Ok(d) => d, Err(_) => return } }; if matches!(d, Do::Act(_)) { say(&sh, "!Connect your Peak first."); } sh.live.lock().unwrap().peak.adding = matches!(d, Do::Add);
        if matches!(d, Do::Add) { sh.live.lock().unwrap().peak.found.clear(); set(&sh, "scanning", ""); std::thread::sleep(Duration::from_millis(2500)); let known: Vec<String> = sh.live.lock().unwrap().peak.known.iter().map(|k| k.address.clone()).collect(); sh.live.lock().unwrap().peak.found = [("A4:C1:38:00:00:02", "Peak Pro"), ("10:00:00:00:00:01", "GBK_H6144_42D1"), ("10:00:00:00:00:02", "Quest Pro"), ("A4:C1:38:00:00:07", "Peak Pro"), ("A4:C1:38:00:00:08", "Kova's DayBreak"), ("A4:C1:38:00:00:10", "Kovas Proxy pine"), ("10:00:00:00:00:03", "Room A/C"), ("A4:C1:38:00:00:09", "Kova's Glacier"), ("10:00:00:00:00:04", "Dryer"), ("10:00:00:00:00:05", "G42"), ("10:00:00:00:00:06", "Washer"), ("10:00:00:00:00:07", "KS03~441B6E"), ("10:00:00:00:00:08", "Living room TV")].iter().filter(|x| !known.iter().any(|k| k == x.0)).map(|x| (x.0.into(), x.1.into(), peakish(x.1))).collect(); match rx.recv() { Ok(Do::Off) => set(&sh, "off", ""), Ok(d) => next = Some(d), Err(_) => return } continue; }
        if matches!(d, Do::Connect | Do::Pick(..)) { let a = match &d { Do::Pick(a, _) => a.clone(), _ => { let s = sh.settings.lock().unwrap(); if s.peak.address.is_empty() { "A4:C1:38:00:00:01".into() } else { s.peak.address.clone() } } }; { let mut s = sh.settings.lock().unwrap(); s.peak.address = a.clone(); } turn_to(&sh, &a); set(&sh, "scanning", ""); std::thread::sleep(Duration::from_millis(1500)); t = if a.ends_with(":10") { proxy() } else { toy() }; match visit(&sh, &mut t, &rx) { End::Lost(w) => set(&sh, "error", w), End::Asked(d @ (Do::Pick(..) | Do::Add)) => next = Some(d), _ => set(&sh, "off", "") } } } }
}
/// What to do when pairing failed. The numbers are the ones Windows uses, and the code is shown so a picture of it is enough to help.
pub fn unpaired(c: i32) -> String {
    let w = match c {
        1 | 7 | 14 => "Your Peak did not answer in time. Hold its button until the logo glows blue, then press Connect while it still glows.",
        5 => "Your Peak is connected to something else. Close the Puffco app and turn off Bluetooth on your phone, then press Connect.",
        6 => "Bluetooth on this PC had a problem. Turn Bluetooth off and on in Windows settings, then press Connect.",
        15 => "Windows is still busy pairing. Wait a minute, then press Connect.",
        _ => "Your Peak did not pair. Turn off Bluetooth on your phone. In Windows Bluetooth settings, remove your Peak if it is listed. Then hold its button until the logo glows blue and press Connect.",
    };
    if c < 0 { format!("{w} (code {c:08X})") } else { format!("{w} (code {c})") }
}
#[cfg(test)]
mod pictures {
    use super::*;
    #[test] fn a_blinker_throws_sparks() {
        let t = Instant::now(); let at = |s: f64| t + Duration::from_secs_f64(s); let mut p = Pull::default(); p.add(8, Some(0.0), None, false, at(0.0)); let mut go = |p: &mut Pull, d: f64, from: u32, to: u32| for x in from..=to { p.add(8, Some(d), None, false, at(x as f64 * 0.5)); };
        go(&mut p, 0.6, 1, 19); assert_eq!(p.line(at(9.5), Some(0)).unwrap(), "🌬 Inhaling 9s"); go(&mut p, 0.6, 20, 21);
        assert_eq!([0, 1, 2, 3].map(|b| p.line(at(10.5), Some(b)).unwrap()), ["✨ Inhaling 10s ✨", "✦✨ Inhaling 10s ✨✦", "⋆✧ Inhaling 10s ✧⋆", "✨ Inhaling 10s ✨"]); assert_eq!(p.line(at(10.5), None).unwrap(), "🌬 Inhaling 10s", "switched off");
        // Stopping ends them, and two short hits that make 10 seconds together are not a blinker.
        go(&mut p, 0.0, 22, 24); assert_eq!(p.line(at(12.0), Some(1)).unwrap(), "🌬 Inhaled 11s"); go(&mut p, 0.6, 25, 30); assert_eq!(p.line(at(15.0), Some(1)).unwrap(), "🌬 Inhaling 3s");
        for b in 0..3 { assert!(crate::lines::width(&sparks(119, b)) + 5.8 <= 29.0, "it fits between two stars"); }
    }
    #[test] fn bars_fit() {
        use crate::settings::{Bar, Bars}; let b = |l: &str, long: u8| Bar { look: l.into(), long, ..Default::default() }; let n = |b: &Bar, taken: f64| draw(b, "blocks", 0.5, taken).chars().count();
        // As measured in VRChat: 10 blocks fit between two stars, 10 blocks and the time do not.
        assert_eq!((n(&b("", 0), 5.8), n(&b("", 0), 5.8 + SIGNS), n(&b("", 0), SIGNS), n(&b("", 14), 0.0), n(&b("", 14), 60.0)), (10, 8, 10, 14, 4));
        for l in Bars::LOOKS { for k in [-1.0, 0.0, 0.5, 1.0, f64::NAN] { assert_eq!(draw(&b(l, 7), "blocks", k, 0.0).chars().count(), if l == "none" { 0 } else { 7 }, "{l} {k}"); } }
        assert_eq!((draw(&b("dots", 4), "", 0.25, 0.0), draw(&b("slider", 5), "", 0.5, 0.0)), ("●○○○".into(), "━━●──".into()));
        let mut x: Bars = serde_json::from_value(json!({ "heat": { "look": "nonsense", "long": 99, "full": "a\nbcd", "empty": " " } })).unwrap(); x.fix(); assert_eq!((x.heat.look.as_str(), x.heat.long, x.heat.full.as_str(), x.heat.empty.as_str()), ("", 14, "ab", ""));
        let fire = Bar { look: "own".into(), long: 14, full: "🔥".into(), empty: "💨".into(), ..Default::default() }; assert_eq!(draw(&fire, "", 0.5, 5.8 + SIGNS), "🔥🔥🔥🔥💨💨💨💨");
    }
    #[test] fn inhale_seconds() {
        // What a real Proxy and a real Peak said, with the seconds each reading came at. On video the first hit took about 7 seconds and the second about 3.
        let proxy = [(1.2, 0.0), (2.3, 0.031), (3.8, 0.305), (5.0, 1.0), (6.0, 1.0), (6.9, 1.0), (7.9, 1.0), (8.9, 1.0), (9.9, 1.0), (10.9, 0.552), (11.9, 0.463), (12.9, 0.326), (14.0, 0.184), (15.1, 0.147), (16.4, 0.046), (17.9, 1.0), (19.3, 1.0), (20.4, 0.398), (21.7, 0.207), (22.8, 0.034), (23.8, 0.0)];
        // Nobody touched these: a Peak, a Peak and a Proxy that had just reached their temperature.
        let alone: [&[f64]; 3] = [&[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.66, 0.30, 0.20, 0.0], &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0], &[0.61, 0.38, 0.29, 0.45, 1.0, 0.33, 0.34, 0.25, 0.15, 0.18, 0.14, 0.05]];
        let t = Instant::now(); let at = |s: f64| t + Duration::from_secs_f64(s); let mut p = Pull::default(); let mut said = vec![]; for (s, d) in proxy { p.add(8, Some(d), None, true, at(s)); if let Some(l) = p.line(p.seen.unwrap(), None) { if said.last() != Some(&l) { said.push(l); } } }
        assert_eq!(said[..8].iter().map(|x| x.as_str()).collect::<Vec<_>>(), ["🌬 Inhaling 1s", "🌬 Inhaling 2s", "🌬 Inhaling 3s", "🌬 Inhaling 4s", "🌬 Inhaling 5s", "🌬 Inhaling 6s", "🌬 Inhaled 7s", "🌬 Inhaling 1s"]); assert_eq!(said[8..], ["🌬 Inhaled 10s"]);
        for a in alone { let mut p = Pull::default(); for s in 0..6 { p.add(7, Some(0.0), None, true, at(s as f64)); } for (i, d) in a.iter().enumerate() { p.add(8, Some(*d), None, true, at(6.0 + i as f64)); assert_eq!(p.line(p.seen.unwrap(), None), None, "nobody inhaled"); } p.add(8, Some(0.9), None, true, at(30.0)); p.add(8, Some(1.0), None, true, at(33.0)); assert_eq!(p.line(p.seen.unwrap(), None).unwrap(), "🌬 Inhaling 3s", "but a hit after that counts"); }
        // A Peak on video: nobody touched it for the first 7 seconds, then one gentle hit of about 7 seconds.
        let gentle = [(1.3, 1.0), (2.2, 1.0), (3.2, 1.0), (4.1, 1.0), (5.2, 1.0), (6.1, 0.53), (6.9, 0.34), (7.7, 0.0), (8.5, 0.12), (9.4, 0.12), (10.1, 0.18), (10.9, 0.35), (11.7, 0.49), (12.5, 0.42), (13.3, 0.26), (14.1, 0.34), (14.8, 0.29), (15.5, 0.06), (16.4, 0.0), (17.3, 0.0), (29.7, 0.04), (30.8, 0.0)];
        let mut p = Pull::default(); for (s, d) in gentle { p.add(8, Some(d), None, false, at(s)); if s < 8.0 { assert_eq!(p.line(p.seen.unwrap(), None), None); } else if (10.0..15.0).contains(&s) { assert!(p.line(p.seen.unwrap(), None).unwrap().starts_with("🌬 Inhaling"), "{s}"); } else if s > 15.0 { assert_eq!(p.line(p.seen.unwrap(), None).unwrap(), "🌬 Inhaled 7s"); } }
        // More heat in the middle of a session makes the heater work too.
        let mut p = Pull::default(); p.add(8, Some(0.0), Some(260.0), true, at(0.0)); for s in 1..5 { p.add(8, Some(1.0), Some(265.0), true, at(s as f64)); } assert_eq!(p.line(p.seen.unwrap(), None), None);
        let mut p = Pull::default(); p.add(8, Some(0.0), None, true, at(0.0)); for s in 0..9 { p.add(8, Some(0.4), None, true, at(s as f64)); } assert_eq!(p.line(p.seen.unwrap(), None).unwrap(), "🌬 Inhaling 8s", "a gentle one counts too");
        let mut p = Pull::default(); for s in 0..9 { p.add(8, None, None, true, at(s as f64)); } assert_eq!(p.line(p.seen.unwrap(), None), None, "an older Peak shows nothing");
        // Several hits are still one dab, and the next session starts at nothing.
        let mut i = Info::default(); let mut dabs = 0; let mut s = 0.0; for (state, d) in [(5, 0.0), (7, 0.0), (8, 0.0), (8, 1.0), (8, 1.0), (8, 0.1), (8, 0.0), (8, 1.0), (8, 1.0), (9, 0.1), (9, 0.0)] { s += 1.0; dabs += i.tally(state, 10) as u32; i.pull.add(state, Some(d), None, true, at(s)); }
        assert_eq!((dabs, i.run, i.dabs.last(10, 1), i.pull.line(at(s), None).unwrap()), (1, 1, 1, "🌬 Inhaled 4s".into())); i.pull.add(5, Some(0.0), None, true, at(s + 1.0)); assert_eq!(i.pull.line(at(s + 1.0), None), None);
        // It shows at once, runs on between two looks, and a heater that was started again has to settle again.
        let mut p = Pull::default(); p.add(8, Some(0.0), None, false, at(0.0)); p.add(8, Some(0.57), None, false, at(0.3)); assert_eq!((p.line(at(0.3), None).unwrap(), p.line(at(1.9), None).unwrap()), ("🌬 Inhaling 1s".into(), "🌬 Inhaling 1s".into())); p.add(8, Some(0.6), None, false, at(1.4)); assert_eq!(p.line(at(2.1), None).unwrap(), "🌬 Inhaling 2s"); p.again(); p.add(8, Some(1.0), None, false, at(2.2)); assert!(!p.on());
    }
    #[test] fn a_wrong_pick_is_not_kept() {
        let k = [Known { address: "A4:C1:38:00:00:01".into(), ..Default::default() }]; assert!(met(&k, "A4:C1:38:00:00:01") && !met(&k, "A4:C1:38:00:00:02") && !met(&k, ""));
        let t = not_yours("Friend's Peak", &unpaired(7)); assert!(t.starts_with("\"Friend's Peak\" did not connect") && t.contains("pick it again") && !t.contains("press Connect") && t.ends_with("(code 7)")); assert!(not_yours(" ", "x").starts_with("The one you picked"));
    }
    #[test] fn says_why_pairing_failed() { assert!(unpaired(7).contains("in time") && unpaired(7).ends_with("(code 7)")); assert!(unpaired(19).contains("remove your Peak") && unpaired(19).ends_with("(code 19)")); assert!(unpaired(-2147024891).ends_with("(code 80070005)")); }
    #[test] fn a_serial_number_tells_which_proxy() {
        let c = |m, n, t: &str| proxy_color(&[], "", m, n, t);
        for (serial, code, want) in [("101A-BCH016-00001", 0, "ProxyOnyx"), ("111A-X-1", 1, "ProxyHaze"), ("141A-X-1", 2, "ProxyPipePine"), ("121A-X-1", 0, "ProxyCore"), ("131G-BCH216-00001", 2, "ProxyPine"), ("171A-X-1", 1, "ProxyHazeCore")] {
            for name in ["Proxy 00764", "my haze core", "green one"] { assert_eq!(c(made(serial), Some(code), name), want, "{serial} {name}"); } assert!(COLORS.iter().any(|x| x.0 == want), "{want}");
        }
        for (s, want) in [("10AE-BAH505-00000", 12), ("10AE-BCH016-00111", 12), ("10AE-BCH016-00110", 10), ("10AE-BCH017-00500", 10), ("10AE-BAH505-1", 10), ("10AE-BAH505-1234x", 10)] { assert_eq!(made(s), Some(want), "{s}"); }
        assert_eq!((made(""), made("1"), made("A1B"), made("+1x"), made("é1")), (None, None, None, None, None));
        assert_eq!((c(None, Some(1), "x"), c(Some(99), Some(0), "My Core"), c(None, Some(9), "Haze Core")), ("ProxyHaze".into(), "ProxyCore".into(), "ProxyHazeCore".into()));
    }
    #[test] fn every_color_has_a_picture() {
        assert_eq!(packed().len(), 18);
        for n in packed() { assert!(photo(&format!("/peakpic/color-{n}.png")).unwrap().starts_with(b"\x89PNG"), "{n}"); }
        assert!(photo("/peakpic/color-Nope.png").is_none()); assert!(photo("/peakpic/color-../x.png").is_none());
    }
}
// The pretend Peak is only there outside Windows.
#[cfg(all(test, not(windows)))]
mod tests {
    use super::*;
    use super::pretend::*;
    #[test] fn a_proxy_gets_its_color_by_number() {
        let k = |a: &str, code, look: &str| Known { address: a.into(), model: "ProxyOnyx".into(), code, look: look.into(), ..Default::default() }; let known = [k("1", Some(3), "ProxyHaze"), k("2", Some(4), ""), Known { model: "Onyx".into(), ..k("3", Some(5), "Pearl") }];
        assert_eq!(proxy_color(&known, "9", None, Some(3), "My pine one"), "ProxyHaze"); assert_eq!(proxy_color(&known, "9", None, Some(4), "Kovas Proxy pine"), "ProxyPine"); assert_eq!(proxy_color(&known, "9", None, Some(5), "Proxy 00764"), "ProxyOnyx"); assert_eq!(proxy_color(&known, "1", None, Some(3), "x"), "ProxyOnyx", "its own pick is kept apart, so Automatic stays honest");
    }
    #[test] fn a_desert_is_not_an_onyx() {
        let look = |serial: &str, code: u32| { let mut t = toy(); t.files.insert("/p/sys/hw/ser".into(), serial.as_bytes().to_vec()); t.files.insert("/p/sys/hw/mdcd".into(), code.to_le_bytes().to_vec()); let mut p = Peak::open(&mut t).unwrap(); let c = p.copy().unwrap(); assert!(c.missing.is_empty()); c.model };
        for (s, n, want) in [("74AA-BAH016-00001", 13, "Desert"), ("71AA-BAH016-00001", 13, "Onyx"), ("79AA-BAH016-00001", 13, "Onyx"), ("", 13, "Onyx"), ("74AA-BAH016-00001", 15, "Desert"), ("78AA-BAH016-00001", 19, "Storm")] { assert_eq!(look(s, n), want, "{s} {n}"); }
    }
    #[test] fn a_proxy_counts_in_whole_numbers() {
        let mut t = pretend::proxy(); let mut p = Peak::open(&mut t).unwrap(); assert!(p.proxy && p.whole && p.sure); let mut c = p.copy().unwrap(); let mut live = false;
        assert!(c.proxy && c.plain && c.model == "ProxyPine" && proxy_look("Proxy 00764") == "ProxyOnyx" && c.chamber == "3D"); assert_eq!((c.total, c.profiles[0].temp.map(f), c.profiles[0].secs), (Some(312.0), Some(490), Some(40.0))); assert!(c.profiles.iter().all(|p| p.boost.is_none() && p.vapor.is_empty()));
        let n = p.now().unwrap(); assert_eq!((n.battery, n.temp), (Some(95), Some(23.1)));
        p.act(&json!({"do": "profile", "i": 0, "f": 700, "secs": 50, "boost": 30, "vapor": "Extreme"}), &mut c, &mut live).unwrap(); assert_eq!((c.profiles[0].temp.map(f), c.profiles[0].secs), (Some(600), Some(50.0)));
        for d in ["longer", "hotter", "lantern_time"] { assert!(p.act(&json!({"do": d}), &mut c, &mut live).unwrap().starts_with('!')); }
        p.act(&json!({"do": "heat", "i": 1, "light": {"kind": "steps"}}), &mut c, &mut live).unwrap(); let mut s = p.now().unwrap(); for _ in 0..9 { s = p.now().unwrap(); } assert_eq!((s.state, s.all, s.goal.map(f)), (8, Some(40.0), Some(510)));
        p.act(&json!({"do": "stop"}), &mut c, &mut live).unwrap(); let _ = p; let g = |k: &str| u32::from_le_bytes(t.files[k][..4].try_into().unwrap());
        assert_eq!((g("/u/app/hc/0/temp"), g("/u/app/hc/0/time"), g("/u/app/hc/0/btmp"), g("/u/app/hc/0/intn")), (3156, 10000, 56, 50)); assert!(!t.files.contains_key("/p/app/tmpo") && !t.files.contains_key("/p/app/thc/colr"));
        // A Peak that does not say what it is is still read the right way, and numbers that make no sense are never written over.
        let mut t = pretend::toy(); t.files.remove("/p/sys/fw/api"); assert!(!Peak::open(&mut t).unwrap().whole);
        let mut t = pretend::proxy(); t.files.remove("/p/sys/fw/api"); assert!(Peak::open(&mut t).unwrap().proxy);
        let mut t = pretend::proxy(); t.files.insert("/u/app/hc/0/temp".into(), 254u32.to_le_bytes().to_vec()); { let mut p = Peak::open(&mut t).unwrap(); let mut c = p.copy().unwrap(); assert!(p.act(&json!({"do": "profile", "i": 0, "f": 500}), &mut c, &mut live).unwrap().starts_with('!')); } assert_eq!(t.files["/u/app/hc/0/temp"], 254u32.to_le_bytes());
    }
    #[test] fn the_list_stays_put() {
        let f = |a: &str, n: &str| (a.to_string(), n.to_string(), peakish(n)); let mut l = vec![]; line_up(&mut l, [f("1", "Dryer"), f("2", "Kova's DayBreak")]); line_up(&mut l, [f("3", "Washer"), f("2", "Kova's DayBreak"), f("1", "Dryer 2")]); line_up(&mut l, [f("2", "Kova's DayBreak")]);
        assert_eq!(l.iter().map(|x| x.1.as_str()).collect::<Vec<_>>(), ["Dryer 2", "Kova's DayBreak", "Washer"]); assert!(l[1].2 && !l[0].2 && peakish("Kovas Proxy pine"));
    }
    #[test] fn everything_comes_over() {
        let mut t = toy(); let mut p = Peak::open(&mut t).unwrap(); let c = p.copy().unwrap(); let n = p.now().unwrap();
        assert!(c.missing.is_empty(), "{:?}", c.missing); assert_eq!((c.name.as_str(), c.model.as_str(), c.firmware.as_str(), c.chamber.as_str()), ("Kova's Peak", "Onyx", "AW", "3D"));
        assert_eq!(c.profiles.iter().map(|p| (p.name.as_str(), f(p.temp.unwrap()), p.secs.unwrap() as u32, p.vapor.as_str())).collect::<Vec<_>>(), [("Low", 490, 40, "Smooth"), ("Medium", 510, 45, "Bold"), ("High", 530, 50, "Intense"), ("Peak", 545, 60, "Extreme")]);
        let l: Vec<_> = c.profiles.iter().map(|p| p.light.clone().unwrap()).collect(); assert_eq!(l.iter().map(|x| (x.style.as_str(), x.colors.len())).collect::<Vec<_>>(), [("Steady", 1), ("Fade", 3), ("Disco", 2), ("Spin", 6)]); assert_eq!(l[0].colors[0], "#3b9eff"); assert_eq!(l[1].speed, Some(50));
        // The exact copy stops where the light ends and holds every byte of it.
        assert_eq!(l[0].raw, hex(&lamp(1, 32, 64, &[0.; 20], &[0x3b, 0x9e, 0xff]))); assert_eq!((c.bright, c.stealth, c.limit, c.ready, c.total), (Some(vec![255, 255, 178, 255]), Some(false), Some(80.0), Some(-1), Some(1284.0)));
        assert_eq!((n.state, n.battery, n.profile, n.temp.map(f)), (5, Some(82), Some(1), Some(76))); assert!(t.asked.iter().all(|o| [SEED, UNLOCK, LIMITS, READ].contains(o)), "connecting only reads");
    }
    #[test] fn saving_and_heating() {
        let mut t = toy(); let raw = |t: &Toy, p: &str| t.files[p].clone(); let was = raw(&t, "/p/app/ltrn/colr");
        let mut p = Peak::open(&mut t).unwrap(); let mut c = p.copy().unwrap(); let mut live = false;
        macro_rules! act { ($($x:tt)*) => { p.act(&json!($($x)*), &mut c, &mut live).unwrap() } }
        assert_eq!(act!({"do": "profile", "i": 1, "f": 900, "secs": 1, "vapor": "Extreme", "name": "Émilie's very long name here", "boost": 12, "boost_secs": 20}), "Émilie's very long is saved on your Peak");
        assert_eq!((f(c.profiles[1].temp.unwrap()), c.profiles[1].secs, c.profiles[1].vapor.as_str()), (620, Some(15.0), "Extreme"), "too hot and too short are pulled back");
        let table: Vec<String> = (0..32).map(|i| format!("#{:02x}40ff", i * 8)).collect(); let l = json!({"kind": "steps", "table": table, "offset": (0..20).map(|i| i * 6553).collect::<Vec<_>>(), "anim": 1, "speed": 40, "bright": 200});
        assert_eq!(act!({"do": "show", "light": l}), ""); assert!(live); assert_eq!(act!({"do": "light", "to": [1, 3, "lantern"], "light": l}), "Saved to Émilie's very long, Peak, the lantern"); assert!(!live);
        let g = c.profiles[3].light.clone().unwrap(); assert_eq!((g.style.as_str(), g.colors.len()), ("Custom", 32)); assert_eq!(light(&build(&l).unwrap()).raw, g.raw);
        // Going back to a short light leaves nothing of the long one behind.
        let short = json!({"kind": "steps", "table": ["#112233"]}); act!({"do": "light", "to": [3], "light": short}); assert_eq!(p.copy().unwrap().profiles[3].light.as_ref().unwrap().colors, ["#112233"]);
        act!({"do": "light", "to": ["lantern"], "light": {"raw": hex(&was)}}); act!({"do": "show", "light": short}); act!({"do": "calm"});
        let lava = json!({"kind": "particles", "lava": true, "table": ["#ff0000", "#00ff00"], "speed": 1.3}); act!({"do": "light", "to": [0], "light": lava}); assert_eq!(c.profiles[0].light.as_ref().unwrap().style, "Lava lamp");
        assert!(act!({"do": "light", "to": [0], "light": {"raw": "zz"}}).starts_with('!')); assert!(act!({"do": "light", "to": [0], "light": {"raw": "a1a1a1a1a1a1a1a1a1a1"}}).starts_with('!')); assert!(act!({"do": "heat", "i": 7}).starts_with('!')); assert!(act!({"do": "longer"}).starts_with('!'));
        assert_eq!(act!({"do": "heat", "i": 2}), ""); assert!(act!({"do": "heat", "i": 2}).starts_with('!')); assert!(act!({"do": "profile", "i": 0, "f": 500}).starts_with('!')); assert!(!act!({"do": "hotter"}).starts_with('!')); while !act!({"do": "hotter"}).starts_with('!') {} assert!(p.extra <= 90.0); act!({"do": "stop"}); assert_eq!(p.now().unwrap().state, 5);
        c.api = 20; assert!(p.act(&json!({"do": "light", "to": [0], "light": lava}), &mut c, &mut live).unwrap().starts_with('!')); drop(p); assert_eq!(raw(&t, "/p/app/ltrn/colr")[..was.len()], was[..], "the lantern is put back");
    }
    #[test] fn dropped_in_the_middle() {
        let sh = Shared::new(Default::default()); let mut t = toy(); let c = Peak::open(&mut t).unwrap().copy().unwrap(); let hot = |t: &mut Toy| { t.files.insert("/p/app/stat/id".into(), vec![8]); };
        // The limit also holds when the presses before the drop are forgotten.
        hot(&mut t); t.files.insert("/p/app/htr/tcmd".into(), 326.0f32.to_le_bytes().to_vec()); { let mut p = Peak::open(&mut t).unwrap(); assert_eq!(p.extra, 0.0); assert!(p.act(&json!({"do": "hotter"}), &mut c.clone(), &mut false).unwrap().starts_with('!')); }
        // Coming back while it is hot skips the long read, and a Stop that was pressed in between is done first.
        let run = |t: &mut Toy, acts: Vec<Value>| { let (tx, rx) = std::sync::mpsc::channel(); for a in acts { tx.send(Do::Act(a)).unwrap(); } drop(tx); t.asked.clear(); visit(&sh, t, &rx); };
        { let mut l = sh.live.lock().unwrap(); l.peak.copy = Some(c.clone()); l.peak.back = true; } hot(&mut t); run(&mut t, vec![json!({"do": "stop"})]); assert_eq!(t.files["/p/app/stat/id"], [5]); assert!(t.asked.len() < 35, "{}", t.asked.len()); assert!(!sh.live.lock().unwrap().peak.back);
        hot(&mut t); sh.live.lock().unwrap().peak.owe_stop(); run(&mut t, vec![]); assert_eq!(t.files["/p/app/stat/id"], [5]); assert!(sh.live.lock().unwrap().peak.stop.is_none());
        // Another Peak that happens to be hot is read in full.
        hot(&mut t); run(&mut t, vec![]); assert!(t.asked.len() > 40, "{}", t.asked.len());
        // Heat presses from before it was back are dropped. Nothing heats up by itself later.
        t.files.insert("/p/app/stat/id".into(), vec![5]); run(&mut t, vec![json!({"do": "heat", "i": 1}), json!({"do": "heat", "i": 1})]); assert_eq!(t.files["/p/app/stat/id"], [5]); assert!(sh.live.lock().unwrap().peak.note.2.starts_with("Not done"));
        // A Stop from long ago, or for a Peak that is not hot, does nothing.
        sh.live.lock().unwrap().peak.owe_stop(); run(&mut t, vec![]); assert_eq!(t.files["/p/app/stat/id"], [5]); assert!(sh.live.lock().unwrap().peak.stop.is_none());
        // Degrees that were added before the drop still count, also for a Peak that keeps its goal to itself.
        t.files.remove("/p/app/htr/tcmd"); t.files.insert("/p/app/hcs".into(), vec![2]); hot(&mut t); { let mut l = sh.live.lock().unwrap(); l.peak.copy = Some(c.clone()); l.peak.back = true; l.peak.extra = 60.0; } run(&mut t, (0..9).map(|_| json!({"do": "hotter"})).collect()); assert_eq!(sh.live.lock().unwrap().peak.extra, 90.0);
        // Until it can be heard again Stop stays on the page.
        { let mut l = sh.live.lock().unwrap(); assert!(!l.peak.lost_hot()); l.peak.now = None; assert!(l.peak.lost_hot()); l.peak.anew(); assert!(l.peak.lost_hot()); }
    }
    #[test] fn bars_of_ones_own() {
        use crate::settings::{Bar, Bars}; let m = serde_json::Map::new(); let o = crate::opts::Opts(&m); let look = |l: &str, long: u8| Bar { look: l.into(), long, ..Default::default() };
        let mut i = Info { copy: Some(Peak::open(&mut toy()).unwrap().copy().unwrap()), ..Default::default() }; let hot = |state: u8, gone: f64| Some(Now { state, temp: Some(155.6), goal: Some(265.56), profile: Some(1), gone: Some(gone), all: Some(45.0), ..Default::default() });
        let mut b = Bars { heat: look("hearts", 6), time: look("dots", 5), party: look("squares", 8) }; i.now = hot(7, 0.0); assert_eq!(i.session(&o, None, &b, 0.0).unwrap()[2], "♥♥♥♡♡♡"); assert_eq!(i.session(&o, Some((4, 3)), &b, 0.0).unwrap()[3], "■■■■■■□□ 3/4 ʳᵉᵃᵈʸ");
        i.now = hot(8, 9.0); assert_eq!(i.session(&o, None, &b, 0.0).unwrap()[2], "●●●●○ 0:36 ˡᵉᶠᵗ");
        i.now = hot(8, 36.0); assert_eq!(i.session(&o, None, &b, 0.0).unwrap()[2], "●○○○○ 0:09 ˡᵉᶠᵗ"); i.beat = 1; assert_eq!(i.session(&o, None, &b, 0.0).unwrap()[2], "●○○○○ 0:09 ˡᵉᶠᵗ", "the time bar holds still");
        b.time.look = "none".into(); b.heat.look = "none".into(); assert_eq!(i.session(&o, None, &b, 0.0).unwrap()[2], "0:09 ˡᵉᶠᵗ"); i.now = hot(7, 0.0); assert_eq!(i.session(&o, None, &b, 0.0).unwrap().len(), 2);
    }
    #[test] fn chatbox() {
        let usual = crate::settings::Bars::default();
        let m = serde_json::Map::new(); let o = crate::opts::Opts(&m); let mut i = Info { copy: Some(Peak::open(&mut toy()).unwrap().copy().unwrap()), ..Default::default() }; assert_eq!(i.session(&o, None, &usual, 0.0), None);
        let n = Now { state: 7, temp: Some(155.6), goal: Some(265.56), profile: Some(1), ..Default::default() }; i.now = Some(n.clone()); assert_eq!(i.session(&o, None, &usual, 0.0).unwrap(), ["🔥 Heating up: Medium", "ᵗᵉᵐᵖ 312/510°F", "▓▓▓▓▓░░░░░"]);
        i.now = Some(Now { state: 8, temp: Some(264.6), gone: Some(7.0), all: Some(45.0), ..n.clone() }); assert_eq!(i.session(&o, None, &usual, 0.0).unwrap(), ["💨 Ready: Medium", "ᵗᵉᵐᵖ 510/510°F", "▓▓▓▓▓▓▓▓░░ 0:38 ˡᵉᶠᵗ"]); assert_eq!(i.session(&o, Some((4, 3)), &usual, 0.0).unwrap(), ["💨 Party of 4: Medium", "ᵗᵉᵐᵖ 510/510°F", "▓▓▓▓▓▓▓▓░░ 0:38 ˡᵉᶠᵗ", "3 of 4 ready"]); assert_eq!(i.session(&o, Some((4, 4)), &usual, 0.0).unwrap()[0], "💨 Party of 4, cheers!");
        i.now = Some(Now { state: 9, temp: Some(221.7), ..n.clone() }); assert_eq!(i.session(&o, None, &usual, 0.0).unwrap(), ["❄ Cooling down: Medium", "ᵗᵉᵐᵖ 431°F"]);
        i.now = Some(Now { state: 7, temp: None, goal: None, profile: Some(-1), ..n.clone() }); assert_eq!(i.session(&o, None, &usual, 0.0).unwrap(), ["🔥 Heating up"]); i.now = Some(Now { state: 5, ..n }); assert_eq!(i.session(&o, None, &usual, 0.0), None);
    }
    #[test] fn reads_the_inhale() {
        for whole in [false, true] {
            let mut t = if whole { proxy() } else { toy() }; let b = |x: f32| if whole { ((x * 4096.0) as i32).to_le_bytes().to_vec() } else { x.to_le_bytes().to_vec() };
            t.files.insert("/p/app/stat/id".into(), vec![9]); { let mut p = Peak::open(&mut t).unwrap(); assert_eq!(p.now().unwrap().draw, None); assert!(p.mute); }
            t.files.insert("/p/app/led/dif".into(), b(0.5)); let mut p = Peak::open(&mut t).unwrap(); assert_eq!(p.now().unwrap().draw, Some(0.5)); assert!(!p.mute);
            // Three quick looks after each full one: they only ask whether it is still hot and how hard somebody inhales, and Stop is seen at once.
            t.files.insert("/p/app/stat/id".into(), vec![8]); let mut p = Peak::open(&mut t).unwrap(); let full = p.now().unwrap(); for _ in 0..3 { let q = p.now().unwrap(); assert_eq!((q.state, q.draw, q.goal, q.profile, q.battery), (8, Some(0.5), full.goal, full.profile, full.battery)); }
            assert_eq!(p.kept.as_ref().unwrap().2, 3); p.now().unwrap(); assert_eq!(p.kept.as_ref().unwrap().2, 0); p.act(&json!({"do": "stop"}), &mut Copy::default(), &mut false).unwrap(); assert_ne!(p.now().unwrap().state, 8); assert!(p.kept.is_none());
            t.asked.clear(); t.files.insert("/p/app/stat/id".into(), vec![8]); { let mut p = Peak::open(&mut t).unwrap(); p.now().unwrap(); } let one = t.asked.len(); t.asked.clear(); { let mut p = Peak::open(&mut t).unwrap(); p.now().unwrap(); p.now().unwrap(); } assert_eq!(t.asked.len(), one + 2);
        }
    }
    #[test] fn dab_counter() {
        let mut i = Info::default(); let mut go = |s: &[u8], d: i64| s.iter().filter(|x| i.tally(**x, d)).count(); assert_eq!(go(&[5, 7, 7, 8, 8, 9, 5], 10), 1); assert_eq!(go(&[7, 5, 7, 9, 5], 10), 0, "stopped before it was hot"); assert_eq!(go(&[7, 8, 7, 8, 9, 5, 7, 8], 11), 2, "a boost is not a new one");
        assert_eq!((i.dabs.last(11, 1), i.dabs.last(11, 7), i.dabs.last(17, 7), i.dabs.best(), i.run), (2, 3, 2, 2, 3)); let mut j = Info::default(); assert!(!j.tally(8, 1) && !j.tally(9, 1) && !j.tally(5, 1) && !j.tally(7, 1) && j.tally(8, 1), "already hot when it connected");
        assert_eq!(serde_json::to_string(&i.dabs).unwrap(), "{\"10\":1,\"11\":2}"); assert_eq!(serde_json::from_str::<Dabs>("{\"10\":1}").unwrap().best(), 1);
    }
    #[test] fn odd_answers() {
        let mut t = toy(); t.files.remove("/u/app/rdym/hc"); t.files.insert("/u/app/hc/2/colr".into(), vec![1, 2, 3, 0, 0, 0, 0, 0]); t.files.insert("/u/app/hc/3/colr".into(), vec![0xa1; 60]); t.files.insert("/u/app/hc/0/temp".into(), f32::NAN.to_le_bytes().to_vec());
        let c = Peak::open(&mut t).unwrap().copy().unwrap(); assert_eq!(c.missing, ["Profile 1 temperature", "Ready mode"]); assert_eq!(c.profiles[2].light.as_ref().unwrap().colors, ["#010203"]); assert_eq!(c.profiles[3].light.as_ref().unwrap().style, "Custom");
        let mut t = toy(); t.files.insert("/p/sys/fw/api".into(), (2u32 << 16 | 5).to_le_bytes().to_vec()); assert!(matches!(Peak::open(&mut t), Err(Fail::Gone(_))));
        assert_eq!((revision(1), revision(21), revision(22), revision(27)), ("A".into(), "Z".into(), "AA".into(), "AF".into())); assert_eq!(answer(&frame(258, 0, &[9])), Some((258, 0, vec![9]))); assert_eq!(answer(&[1]), None);
        for n in 0..200usize { let b: Vec<u8> = (0..n).map(|i| (i * 37 + n * 11) as u8).collect(); let _ = light(&b); }
    }
}
