//! Frames around the chatbox, frames people make themselves, and big pixel text.
use crate::compose::{len, Built, LIMIT, LINES};
use crate::engine::Shared;
use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use std::time::Instant;
const MINE: usize = 40;
/// How wide VRChat draws a row, and how much of it one of the wide symbols takes.
const ROW: f64 = 29.0;
const WIDE: f64 = 1.9;
/// A frame somebody made. kind: banner (top and bot), emoji (top, side), above or both (tl, tr, bl, br, line).
#[derive(Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Mine { pub id: String, pub name: String, pub kind: String, pub top: String, pub bot: String, pub side: String, pub tl: String, pub tr: String, pub bl: String, pub br: String, pub line: String, pub space: bool }
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { /// Empty for no frame, a ready-made one, or the id of one in mine.
    pub id: String, /// center (as VRChat does it), left
    pub align: String, pub wrap: bool, pub dots: bool, /// The two symbols of the ready-made emoji frame.
    pub top: String, pub side: String, pub mine: Vec<Mine>, /// compact, chunky
    pub big_look: String, pub big_secs: u32 }
impl Default for Cfg { fn default() -> Self { Cfg { id: String::new(), align: "center".into(), wrap: false, dots: false, top: "✨".into(), side: String::new(), mine: vec![], big_look: "compact".into(), big_secs: 8 } } }
impl Cfg { pub fn fix(&mut self) {
    if !["left", "center"].contains(&self.align.as_str()) { self.align = "center".into(); } if !["compact", "chunky"].contains(&self.big_look.as_str()) { self.big_look = "compact".into(); }
    self.big_secs = self.big_secs.clamp(2, 60); cut(&mut self.top, 16); cut(&mut self.side, 16); self.mine.truncate(MINE);
    for m in &mut self.mine { m.fix(); }
    // Two frames with one name could not be told apart.
    for i in 0..self.mine.len() {
        if self.mine[i].id.is_empty() || ready(&self.mine[i].id) || self.mine[..i].iter().any(|m| m.id == self.mine[i].id) {
            let id = (1..).map(|n| format!("mine-{n}")).find(|n| self.mine.iter().all(|m| m.id != *n)).unwrap_or_default(); self.mine[i].id = id;
        }
    }
    if !ready(&self.id) && self.mine.iter().all(|m| m.id != self.id) { self.id.clear(); }
} }
impl Mine {
    fn fix(&mut self) {
        if !["banner", "emoji", "above", "both"].contains(&self.kind.as_str()) { self.kind = "banner".into(); }
        cut(&mut self.id, 40); for t in [&mut self.name, &mut self.top, &mut self.bot] { cut(t, 40); }
        for t in [&mut self.side, &mut self.tl, &mut self.tr, &mut self.bl, &mut self.br, &mut self.line] { cut(t, 8); }
    }
}
/// One line, without hidden characters, cut between symbols and not inside one.
fn cut(t: &mut String, most: usize) {
    let (mut o, mut n) = (String::new(), 0);
    for k in clusters(&t.chars().filter(|c| !c.is_control() && !matches!(*c as u32, 0x2028..=0x202e | 0x2066..=0x2069 | 0xfeff)).collect::<String>()) { n += len(&k); if n > most { break; } o.push_str(&k); }
    *t = o;
}
/// Splits text into what a person sees as one symbol: a family or a flag stays together.
fn clusters(t: &str) -> Vec<String> {
    let (mut o, mut last, mut flag): (Vec<String>, char, bool) = (vec![], ' ', false);
    for c in t.chars() {
        let u = c as u32; let region = (0x1f1e6..=0x1f1ff).contains(&u);
        let joins = last == '\u{200d}' || matches!(u, 0x200d | 0xfe0e | 0xfe0f | 0x20e3 | 0x300..=0x36f | 0x1f3fb..=0x1f3ff | 0xe0020..=0xe007f) || (region && flag);
        flag = region && !flag; last = c;
        match o.last_mut() { Some(x) if joins => x.push(c), _ => o.push(c.into()) }
    }
    o
}
fn width(t: &str) -> f64 {
    clusters(t).iter().map(|k| match k.chars().next().map(|c| c as u32).unwrap_or(0) { 0x2070..=0x209f | 0x1d2c..=0x1dbf | 0x2b0..=0x2ff | 0xb2 | 0xb3 | 0xb9 => 0.6, 0x2500..=0x27bf | 0x3000..=0xff60 | 0x1f000.. => WIDE, _ => 1.0 }).sum()
}

// The frames.
/// Id, name, top and bottom. The moving ones and the emoji one are drawn in art().
const READY: [(&str, &str, &str, &str); 17] = [
    ("line", "Top line", "━━━━━━━", ""),
    ("lines", "Lines", "━━━━━━━", "━━━━━━━"),
    ("cat", "Cat", "=^• ω •^=", "ᴗ ‿ ᴗ ‿ ~"),
    ("bear", "Bear", "ʕ ◦ ᴥ ◦ ʔ", "● ‥ ● ‥ ●"),
    ("bunny", "Bunny", "∩ ∩", "( ･ × ･ )"),
    ("sparkle", "Sparkles", "✨ · ✨ · ✨", "· ✨ · ✨ ·"),
    ("hearts", "Hearts", "♡ ♥ ♡ ♥ ♡", "♥ ♡ ♥ ♡ ♥"),
    ("faces", "Happy faces", "(≧ω≦) ♪ (^‿^)", "(˘ω˘) ☆ (>‿<)"),
    ("stars", "Stars", "★ ・ ☆ ・ ★", "☆ ・ ★ ・ ☆"),
    ("waves", "Waves", "～≈～≈～≈～", "≈～≈～≈～≈"),
    ("dots", "Dots", "・ ・ ● ・ ・", "・ ・ ● ・ ・"),
    ("petals", "Petals", "✿ ❀ ✿ ❀", "❀ ✿ ❀ ✿"),
    ("arrows", "Arrows", "↘ ↓ ↓ ↓ ↙", "↗ ↑ ↑ ↑ ↖"),
    ("twinkle", "Twinkle", "", ""),
    ("comet", "Shooting star", "", ""),
    ("pulse", "Heartbeat", "", ""),
    ("emoji", "Your symbol", "", ""),
];
const MOVING: [&str; 3] = ["twinkle", "comet", "pulse"];
fn ready(id: &str) -> bool { READY.iter().any(|r| r.0 == id) }
/// Which picture of a moving frame it is time for. Slower than the chatbox can be sent, so none is skipped.
fn step(now: Instant) -> usize { static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new(); (now.saturating_duration_since(*START.get_or_init(Instant::now)).as_millis() / 2000) as usize }
fn moving(id: &str, step: usize) -> (String, String) {
    let row = |f: &dyn Fn(usize) -> &'static str| (0..7).map(f).collect::<Vec<_>>().join(" ");
    match id {
        "twinkle" => { let four = ["★", "·", "☆", "·"]; (row(&|i| four[(i + step) % 4]), row(&|i| four[(i + 6 - step % 4) % 4])) }
        "comet" => { let at = step % 7; (row(&|i| if i == at { "★" } else if i + 1 == at { "─" } else { "·" }), row(&|i| if 6 - i == at { "★" } else if 7 - i == at { "─" } else { "·" })) }
        _ => { let big = [0, 1, 3, 1][step % 4]; let t = row(&|i| if i.abs_diff(3) <= big { "♥" } else { "·" }); (t.clone(), t) }
    }
}
/// The line above or below the text. With a letter to repeat (fill) it grows with the text.
#[derive(Default)]
struct Line { l: String, fill: String, r: String, gap: &'static str }
impl Line {
    fn text(t: &str) -> Line { Line { l: t.trim().into(), ..Default::default() } }
    fn draw(&self, n: usize) -> String {
        let mut v = vec![self.l.as_str()]; v.extend(std::iter::repeat(self.fill.as_str()).take(n)); v.push(&self.r);
        v.into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(self.gap).trim().into()
    }
}
#[derive(Default)]
struct Art { top: Line, bot: Line, side: String, gap: &'static str }
impl Art { fn plain(&self) -> bool { self.top.draw(1).is_empty() && self.bot.draw(1).is_empty() && self.side.is_empty() } }
/// One symbol becomes a row of five. Anything longer stays as it was typed.
fn many(t: &str, gap: &str) -> String { let t = t.trim(); if clusters(t).len() == 1 { [t; 5].join(gap) } else { t.into() } }
fn own(m: &Mine) -> Art {
    let gap = if m.space { " " } else { "" };
    let corner = |l: &str, r: &str| if (l.trim().to_owned() + &m.line + r).trim().is_empty() { Line::default() } else { let bare = m.line.trim().is_empty(); Line { l: l.trim().into(), fill: if bare { " ".into() } else { m.line.trim().into() }, r: r.trim().into(), gap: if bare { "" } else { gap } } };
    match m.kind.as_str() {
        "emoji" => { let t = many(&m.top, gap); Art { top: Line::text(&t), bot: Line::text(&t), side: m.side.trim().into(), gap } }
        "above" => Art { top: corner(&m.tl, &m.tr), ..Default::default() },
        "both" => Art { top: corner(&m.tl, &m.tr), bot: corner(&m.bl, &m.br), ..Default::default() },
        _ => Art { top: Line::text(&m.top), bot: Line::text(&m.bot), ..Default::default() },
    }
}
fn art(id: &str, c: &Cfg, step: usize) -> Option<Art> {
    let a = if id == "emoji" { let t = many(&c.top, " "); Art { top: Line::text(&t), bot: Line::text(&t), side: c.side.trim().into(), gap: " " } }
        else if MOVING.contains(&id) { let (t, b) = moving(id, step); Art { top: Line::text(&t), bot: Line::text(&b), ..Default::default() } }
        else if let Some(r) = READY.iter().find(|r| r.0 == id) { Art { top: Line::text(r.2), bot: Line::text(r.3), ..Default::default() } }
        else { own(c.mine.iter().find(|m| !id.is_empty() && m.id == id)?) };
    if a.plain() { None } else { Some(a) }
}

// Around the text.
/// What happens to a line that is wider than the frame.
#[derive(Clone, Copy, PartialEq)]
enum Long { Keep, Fold, Cut }
fn fold(t: &str, room: f64) -> Vec<String> {
    let mut o = vec![]; let mut row = String::new();
    for w in t.split_whitespace() {
        if !row.is_empty() && width(&row) + 1.0 + width(w) <= room { row.push(' '); row.push_str(w); continue; }
        if !row.is_empty() { o.push(std::mem::take(&mut row)); }
        for k in clusters(w) { if !row.is_empty() && width(&row) + width(&k) > room { o.push(std::mem::take(&mut row)); } row.push_str(&k); }
    }
    if !row.is_empty() || o.is_empty() { o.push(row); }
    o
}
fn dotted(t: &str, room: f64) -> String { let mut o = String::new(); for k in clusters(t) { if width(&o) + width(&k) > room - 1.0 { break; } o.push_str(&k); } format!("{}…", o.trim_end()) }
/// The lines of the text with the frame's sides on them.
fn inside(t: &str, a: &Art, sides: bool, long: Long) -> String {
    let (l, r) = if sides && !a.side.is_empty() { (format!("{}{}", a.side, a.gap), format!("{}{}", a.gap, a.side)) } else { Default::default() };
    let room = (ROW - width(&l) - width(&r)).max(8.0);
    t.split('\n').flat_map(|x| if long == Long::Keep || width(x) <= room { vec![x.to_string()] } else if long == Long::Fold { fold(x, room) } else { vec![dotted(x, room)] }).map(|x| if x.trim().is_empty() { x } else { format!("{l}{x}{r}") }).collect::<Vec<_>>().join("\n")
}
/// Moves a short line to the left by filling its right side with an empty letter that VRChat doesn't trim.
fn left(t: String, wide: f64) -> String { let n = ((wide - width(&t)) / WIDE).floor().max(0.0) as usize; if t.is_empty() { t } else { t + &"\u{3164}".repeat(n) } }
/// The whole frame, or as much of it as there is room for. The words are never what gives way.
fn around(b: Built, a: &Art, c: &Cfg, lefty: bool) -> Built {
    if b.text.trim().is_empty() { return b; }
    let ways: &[Long] = match (c.wrap, c.dots) { (true, true) => &[Long::Fold, Long::Cut], (true, false) => &[Long::Fold, Long::Keep], (false, true) => &[Long::Cut], _ => &[Long::Keep] };
    // What is left of the frame: lined up, sides, bottom.
    for (lined, sides, bottom) in [(lefty, true, true), (false, true, true), (false, false, true), (false, false, false)] { for &way in ways {
        let mid = inside(&b.text, a, sides, way); let wide = mid.lines().map(width).fold(0.0, f64::max).min(ROW);
        let grows = |x: &Line| !x.fill.is_empty();
        let most = if grows(&a.top) || grows(&a.bot) { let x = if grows(&a.top) { &a.top } else { &a.bot }; ((wide - width(&x.l) - width(&x.r)) / (width(&x.fill) + x.gap.len() as f64).max(1.0)).clamp(SHORT as f64, 22.0) as usize } else { SHORT };
        for n in (SHORT..=most).rev() {
            let (mut top, mut bot) = (a.top.draw(n), if bottom { a.bot.draw(n) } else { String::new() });
            if lined { let w = wide.max(width(&top)).max(width(&bot)); top = left(top, w); bot = left(bot, w); }
            let text = [top.as_str(), &mid, &bot].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n");
            if len(&text) > LIMIT || crate::compose::rows(&text) > LINES { continue; }
            // The parts are listed as they went out, when each has lines of its own.
            let own_lines = b.parts.iter().map(|p| p.1.as_str()).collect::<Vec<_>>().join("\n") == b.text;
            let mut parts: Vec<_> = b.parts.into_iter().map(|(i, t)| if own_lines { let t = inside(&t, a, sides, way); (i, t) } else { (i, t) }).collect();
            if !top.is_empty() { parts.insert(0, ("top".into(), top)); } if !bot.is_empty() { parts.push(("bot".into(), bot)); }
            return Built { text, parts, dropped: b.dropped, close: b.close };
        }
    } }
    b
}
/// The shortest a growing line gets.
const SHORT: usize = 4;

// Codes.
const TAG: &str = "PHX-F1-";
const CODE: usize = 2048;
fn pack(m: &Mine) -> String {
    let mut v = serde_json::to_value(m).unwrap_or_default();
    if let Some(o) = v.as_object_mut() { o.remove("id"); o.retain(|_, x| x != "" && *x != Value::Bool(false)); }
    format!("{TAG}{}", B64.encode(v.to_string()))
}
fn unpack(code: &str) -> Result<Mine, &'static str> {
    let t = code.trim(); if t.is_empty() { return Err("Paste a frame code first."); }
    if t.len() > CODE { return Err("That code is too long for a frame."); }
    let Some(t) = t.strip_prefix(TAG) else { return Err(if t.starts_with("PHX-P") { "That is a preset code. You can use it under Presets." } else { "That is not a frame code. They start with PHX-F1-." }) };
    let bad = "Part of that code is missing. Copy the whole code and try again.";
    let d = B64.decode(t.trim_end_matches('=')).map_err(|_| bad)?; let v: Value = serde_json::from_slice(&d).map_err(|_| bad)?;
    if !v.is_object() { return Err(bad); }
    let mut m: Mine = serde_json::from_value(v).map_err(|_| bad)?; m.fix(); m.id.clear();
    if m.name.trim().is_empty() { m.name = "Shared frame".into(); }
    if own(&m).plain() { return Err("That frame is empty."); }
    Ok(m)
}
/// Adds a frame somebody shared. A copy of one that is already there is not added.
fn add(c: &mut Cfg, mut m: Mine) -> Result<(), String> {
    if c.mine.iter().any(|x| Mine { id: String::new(), ..x.clone() } == m) { return Err(format!("You already have “{}”.", m.name)); }
    if c.mine.len() >= MINE { return Err(format!("You have {MINE} frames, which is the most. Delete one first.")); }
    while m.id.is_empty() || ready(&m.id) || c.mine.iter().any(|x| x.id == m.id) { m.id = format!("f{:08x}", rand::random::<u32>()); }
    c.mine.push(m); Ok(())
}

// Big text.
/// Two rows of half blocks. ░ keeps the empty places as wide as the full ones.
const COMPACT: [(char, &str, &str); 43] = [
    ('A', "▄▀▄", "█▀█"), ('B', "█▄▄", "█▄█"), ('C', "█▀▀", "█▄▄"), ('D', "█▀▄", "█▄▀"), ('E', "█▀▀", "██▄"), ('F', "█▀▀", "█▀░"), ('G', "█▀▀", "█▄█"), ('H', "█░█", "█▀█"), ('I', "█", "█"), ('J', "░░█", "█▄█"), ('K', "█▄▀", "█░█"), ('L', "█░░", "█▄▄"), ('M', "█▄░▄█", "█░▀░█"),
    ('N', "█▄░█", "█░▀█"), ('O', "█▀█", "█▄█"), ('P', "█▀█", "█▀▀"), ('Q', "█▀█░", "█▄█▄"), ('R', "█▀█", "█▀▄"), ('S', "▄▀▀", "▄▄▀"), ('T', "▀█▀", "░█░"), ('U', "█░█", "█▄█"), ('V', "█░█", "▀▄▀"), ('W', "█░█░█", "▀▄▀▄▀"), ('X', "▀▄▀", "█░█"), ('Y', "█▄█", "░█░"), ('Z', "▀▀█", "█▄▄"),
    ('0', "▄▀▄", "▀▄▀"), ('1', "▄█", "░█"), ('2', "▀█", "█▄"), ('3', "▀██", "▄▄█"), ('4', "█░█", "▀▀█"), ('5', "█▀▀", "▄▄█"), ('6', "▄▀▀", "█▄█"), ('7', "▀▀█", "░█░"), ('8', "███", "█▄█"), ('9', "█▀█", "▀▀█"),
    ('!', "█", "▄"), ('?', "▀█", "░▄"), ('.', "░", "▄"), ('-', "▄▄", "░░"), (':', "▄", "▄"), ('♥', "▄█▄█▄", "▀███▀"), (' ', "", ""),
];
/// Five rows, one group of bits for each, and how many dots wide.
const CHUNKY: [(char, u8, [u8; 5]); 43] = [
    ('A', 3, [7, 5, 7, 5, 5]), ('B', 3, [6, 5, 6, 5, 6]), ('C', 3, [7, 4, 4, 4, 7]), ('D', 3, [6, 5, 5, 5, 6]), ('E', 3, [7, 4, 6, 4, 7]), ('F', 3, [7, 4, 6, 4, 4]), ('G', 3, [7, 4, 5, 5, 7]), ('H', 3, [5, 5, 7, 5, 5]), ('I', 1, [1, 1, 1, 1, 1]), ('J', 3, [1, 1, 1, 5, 7]), ('K', 3, [5, 5, 6, 5, 5]), ('L', 3, [4, 4, 4, 4, 7]), ('M', 5, [17, 27, 21, 17, 17]),
    ('N', 4, [9, 13, 11, 9, 9]), ('O', 3, [7, 5, 5, 5, 7]), ('P', 3, [7, 5, 7, 4, 4]), ('Q', 4, [14, 10, 10, 14, 3]), ('R', 3, [7, 5, 6, 5, 5]), ('S', 3, [3, 4, 2, 1, 6]), ('T', 3, [7, 2, 2, 2, 2]), ('U', 3, [5, 5, 5, 5, 7]), ('V', 3, [5, 5, 5, 5, 2]), ('W', 5, [17, 17, 21, 27, 17]), ('X', 3, [5, 5, 2, 5, 5]), ('Y', 3, [5, 5, 2, 2, 2]), ('Z', 3, [7, 1, 2, 4, 7]),
    ('0', 3, [2, 5, 5, 5, 2]), ('1', 2, [1, 3, 1, 1, 1]), ('2', 3, [7, 1, 7, 4, 7]), ('3', 3, [7, 1, 3, 1, 7]), ('4', 3, [5, 5, 7, 1, 1]), ('5', 3, [7, 4, 7, 1, 7]), ('6', 3, [7, 4, 7, 5, 7]), ('7', 3, [7, 1, 2, 2, 2]), ('8', 3, [7, 5, 7, 5, 7]), ('9', 3, [7, 5, 7, 1, 7]),
    ('!', 1, [1, 1, 1, 0, 1]), ('?', 3, [7, 1, 2, 0, 2]), ('.', 1, [0, 0, 0, 0, 1]), ('-', 2, [0, 0, 3, 0, 0]), (':', 1, [0, 1, 0, 1, 0]), ('♥', 5, [10, 31, 31, 14, 4]), (' ', 0, [0; 5]),
];
fn glyph(c: char, chunky: bool) -> Option<Vec<String>> {
    if chunky { CHUNKY.iter().find(|g| g.0 == c).map(|g| g.2.iter().map(|r| (0..g.1).rev().map(|b| if r >> b & 1 == 1 { '█' } else { '░' }).collect()).collect()) }
    else { COMPACT.iter().find(|g| g.0 == c).map(|g| vec![g.1.into(), g.2.into()]) }
}
/// Draws the word, on two or three rows of letters if it has to. Says in plain words why it can't.
fn big(word: &str, chunky: bool) -> Result<String, String> {
    let t = word.split_whitespace().collect::<Vec<_>>().join(" ").replace("<3", "♥").replace(['♡', '❤'], "♥").replace('\u{fe0f}', "").to_uppercase();
    if t.is_empty() { return Ok(String::new()); }
    if let Some(c) = t.chars().find(|c| glyph(*c, chunky).is_none()) { return Err(format!("Big text can't draw {c}. It knows A to Z, 0 to 9, ! ? . - : and <3.")); }
    if t.chars().filter(|c| *c != ' ').count() > 8 { return Err("Big text has room for 8 letters.".into()); }
    let mut groups: Vec<Vec<String>> = vec![]; let mut now: Vec<String> = vec![];
    let join = |a: &[String], b: &[String], gap: &str| -> Vec<String> { a.iter().zip(b).map(|(x, y)| format!("{x}{gap}{y}")).collect() };
    let draw = |w: &str| w.chars().filter_map(|c| glyph(c, chunky)).fold(vec![], |a: Vec<String>, g| if a.is_empty() { g } else { join(&a, &g, "  ") });
    // Spaces take about half as much room as letters.
    let wide = |g: &[String]| g.iter().map(|r| width(r) - r.matches(' ').count() as f64 / 2.0).fold(0.0, f64::max);
    for w in t.split(' ') {
        let g = draw(w); let both = if now.is_empty() { g.clone() } else { join(&now, &g, "     ") };
        if wide(&both) <= ROW { now = both; continue; }
        if !now.is_empty() { groups.push(std::mem::take(&mut now)); }
        if wide(&g) <= ROW { now = g; continue; }
        // A long word is shared out evenly over as few rows as it takes.
        let l: Vec<char> = w.chars().collect();
        for n in 2..=l.len() { let v: Vec<_> = l.chunks(l.len().div_ceil(n)).map(|c| draw(&c.iter().collect::<String>())).collect(); if v.iter().all(|g| wide(g) <= ROW) { groups.extend(v); break; } }
        now = groups.pop().unwrap_or_default();
    }
    if !now.is_empty() { groups.push(now); }
    let rows: Vec<String> = groups.iter().map(|g| g.join("\n")).collect();
    // With an empty line between the rows of letters where there is room.
    for gap in ["\n\n", "\n"] { let t = rows.join(gap); if len(&t) <= LIMIT && t.lines().count() <= LINES { return Ok(t); } }
    Err(if chunky { "That is too big for the chatbox. Try the compact size or fewer letters." } else { "That is too big for the chatbox. Try fewer letters." }.into())
}

#[derive(Default)]
pub struct State { /// The big word being typed, and the code that was made or what went wrong with one.
    word: String, code: String, msg: String, /// The last thing done was about big text.
    at_big: bool }
const HELLO: &str = "come say hi~";
/// "list": [{id, name, cost, preview, moves, own}] ready-made and own; "big": how the big word looks, empty when it can't be shown (then msg says why); "big_cost"; "code", "msg".
pub fn json(t: &State, c: &Cfg) -> Value {
    let step = step(Instant::now()); let plain = Cfg { top: c.top.clone(), side: c.side.clone(), ..Default::default() };
    let show = |id: &str, name: &str, a: Option<Art>, own: bool| {
        let b = Built { text: HELLO.into(), parts: vec![], dropped: vec![], close: false }; let p = match a { Some(a) => around(b, &a, &plain, false).text, None => HELLO.into() };
        j!({"id": id, "name": name, "cost": len(&p) - len(HELLO), "preview": p, "moves": MOVING.contains(&id), "own": own})
    };
    let list: Vec<Value> = READY.iter().map(|r| show(r.0, r.1, art(r.0, &plain, step), false)).chain(c.mine.iter().map(|m| show(&m.id, &m.name, Some(own(m)).filter(|a| !a.plain()), true))).collect();
    let (big, err) = match big(&t.word, c.big_look == "chunky") { Ok(b) => (b, String::new()), Err(e) => (String::new(), e) };
    j!({"list": list, "big_cost": len(&big), "big": big, "code": t.code, "msg": if t.at_big { &err } else { &t.msg }})
}
/// "big" {text} previews, "big_send" {text} shows it, "share" {id} fills code, "read" {code} adds a frame.
pub fn command(sh: &Shared, what: &str, v: &Value) {
    let word = |k: &str, n: usize| { let t = v[k].as_str().unwrap_or(""); t.chars().take(n).collect::<String>() };
    let said = |code: String, msg: String| { let mut l = sh.live.lock().unwrap(); let t = &mut l.x.frame; t.at_big = false; t.code = code; t.msg = msg; };
    match what {
        "big" | "big_send" => {
            let w = word("text", 40); { let mut l = sh.live.lock().unwrap(); let t = &mut l.x.frame; t.word = w.clone(); t.at_big = true; }
            if what == "big" { return; }
            let (chunky, secs) = { let s = sh.settings.lock().unwrap(); (s.x.frame.big_look == "chunky", s.x.frame.big_secs) };
            if let Ok(t) = big(&w, chunky) { if !t.is_empty() { crate::x::show(sh, &t, secs as f64, true); } }
        }
        "share" => { let id = word("id", 40); let m = sh.settings.lock().unwrap().x.frame.mine.iter().find(|m| m.id == id).cloned(); match m { Some(m) => said(pack(&m), String::new()), None => said(String::new(), "Only frames you made can be shared.".into()) } }
        "read" => {
            let r = unpack(&word("code", CODE + 1)).map_err(String::from).and_then(|m| { let mut r = Ok(()); crate::x::change(sh, |s| r = add(&mut s.x.frame, m)); r });
            said(String::new(), r.err().unwrap_or_default());
        }
        _ => {}
    }
}
pub fn run(_: Shared) {}
/// A line of signs without the gaps between them. Words keep theirs.
pub fn close(t: &str) -> String { if t.chars().any(|c| c.is_ascii_alphanumeric()) { t.into() } else { t.split_whitespace().collect() } }
fn closed(id: &str, a: Art) -> Art { let f = |x: Line| if x.fill.is_empty() { Line { l: close(&x.l), ..x } } else { x }; if ready(id) { Art { top: f(a.top), bot: f(a.bot), ..a } } else { a } }
/// How many letters the frame can still give back when the chatbox is too full.
pub fn gives(s: &Settings) -> usize {
    let c = &s.x.frame; let ends = |a: &Art| len(&a.top.draw(SHORT)) + len(&a.bot.draw(SHORT));
    match (art(&c.id, c, 0), art(&c.id, c, 0)) { (Some(a), Some(b)) => ends(&a).saturating_sub(ends(&closed(&c.id, b))), _ => 0 }
}
/// Letters and lines the frame needs. Lining up is left out, because it only happens where there is room.
pub fn room(s: &Settings) -> (usize, usize) {
    let c = &s.x.frame; let Some(a) = art(&c.id, c, 0) else { return (0, 0) };
    let ends: Vec<usize> = [&a.top, &a.bot].iter().map(|x| len(&x.draw(SHORT))).filter(|n| *n > 0).collect();
    let rows = if s.sep == "\n" { s.features.iter().filter(|f| f.on && !f.hidden).count().clamp(1, LINES - ends.len()) } else { 1 };
    let side = if a.side.is_empty() { 0 } else { (len(&a.side) + a.gap.len()) * 2 * rows };
    (ends.iter().sum::<usize>() + ends.len() + side, ends.len())
}
/// Puts the frame around the finished lines.
pub fn wrap(b: Built, s: &Settings, now: Instant) -> Built {
    let c = &s.x.frame; if c.id.is_empty() { return b; }
    // Lining up the whole text is the text style's job, so the frame then stays as it is.
    match art(&c.id, c, step(now)) { Some(a) => { let a = if b.close { closed(&c.id, a) } else { a }; around(b, &a, c, c.align == "left" && s.x.style.align == "center") }, None => b }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    fn built(p: &[(&str, &str)]) -> Built { Built { text: p.iter().map(|x| x.1).collect::<Vec<_>>().join("\n"), parts: p.iter().map(|x| (x.0.into(), x.1.into())).collect(), dropped: vec!["pc".into()], close: false } }
    fn with(f: impl FnOnce(&mut Cfg)) -> Settings { let mut s = Settings::default(); s.normalize(); f(&mut s.x.frame); s.x.frame.fix(); s }
    fn go(s: &Settings, t: &str) -> String { wrap(built(&[("status", t)]), s, Instant::now()).text }
    /// The letters VRChat can draw, from the list the window uses.
    fn draws() -> Vec<(u32, u32)> {
        let t = include_str!("../ui/glyphs.js"); let t = t.split('"').nth(1).unwrap(); let n: Vec<u32> = t.split(',').map(|x| u32::from_str_radix(x, 36).unwrap()).collect();
        let mut at = 0; n.chunks_exact(2).map(|p| { let a = at + p[0]; at = a + p[1]; (a, at) }).collect()
    }
    fn drawable(t: &str) { let d = draws(); for c in t.chars().filter(|c| *c as u32 > 126 && !matches!(*c, '\u{fe0f}' | '\u{200d}')) { assert!(d.iter().any(|r| (r.0..=r.1).contains(&(c as u32))), "VRChat can't draw {c} in {t}"); } }
    #[test] fn all_ready() {
        let mut ids: Vec<_> = READY.iter().map(|r| r.0).collect(); ids.sort(); ids.dedup(); assert_eq!(ids.len(), 17); assert!(!draws().is_empty()); drawable("\u{3164}");
        for r in READY {
            let s = with(|c| c.id = r.0.into()); let need = room(&s); let mut seen = std::collections::HashSet::new();
            for n in 0..28 {
                let a = art(r.0, &s.x.frame, n).unwrap(); let b = around(built(&[("status", "hey"), ("time", "12:39")]), &a, &s.x.frame, false);
                drawable(&b.text); assert!(b.text.lines().all(|x| width(x) <= ROW), "{}", b.text); assert_eq!(len(&b.text), 9 + need.0, "{}", r.0); assert_eq!(b.text.lines().count(), 2 + need.1);
                assert_eq!(b.parts.iter().map(|p| p.1.as_str()).collect::<Vec<_>>().join("\n"), b.text); assert_eq!(b.dropped, ["pc"]); seen.insert(b.text);
            }
            assert_eq!(seen.len() > 1, MOVING.contains(&r.0), "{}", r.0);
        }
    }
    #[test] fn one_change_per_send() { let a = Instant::now(); step(a); let mut last = (step(a), a); for i in 0..400 { let t = a + Duration::from_millis(i * 100); let n = step(t); if n != last.0 { assert_eq!(n, last.0 + 1); if last.1 != a { assert!(t - last.1 >= Duration::from_millis(1600)); } last = (n, t); } } assert!(last.0 >= 19); }
    #[test] fn off_changes_nothing() { let s = with(|_| {}); assert_eq!(room(&s), (0, 0)); let b = wrap(built(&[("status", "a  b "), ("time", "c")]), &s, Instant::now()); assert_eq!(b.text, "a  b \nc"); assert_eq!(b.parts.len(), 2); let s = with(|c| { c.id = "emoji".into(); c.top.clear(); }); assert_eq!(go(&s, "hi"), "hi"); assert_eq!(room(&s), (0, 0)); }
    #[test] fn words_stay() {
        for r in READY { for n in [100, 125, 130, 144] { for w in [false, true] {
            let t = "hello ".repeat(24)[..n].trim().to_string(); let s = with(|c| { c.id = r.0.into(); c.wrap = w; c.side = "♥".into(); }); let o = go(&s, &t);
            assert!(len(&o) <= LIMIT && o.lines().count() <= LINES); assert_eq!(o.matches("hel").count(), t.matches("hel").count(), "{o}");
        } } }
        let s = with(|c| c.id = "lines".into()); let nine = ["x"; 9].join("\n"); assert_eq!(go(&s, &nine), nine); assert_eq!(go(&s, &["x"; 8].join("\n")).lines().count(), 9); assert_eq!(go(&s, " "), " ");
    }
    #[test] fn long_lines() {
        let t = "a very long line that goes on and on for quite some time"; let s = |w, d| with(|c| { c.id = "emoji".into(); c.top = "".into(); c.side = "♥".into(); c.wrap = w; c.dots = d; });
        assert_eq!(go(&s(false, false), t), format!("♥ {t} ♥"));
        let o = go(&s(true, false), t); assert!(o.lines().count() > 1 && o.lines().all(|x| x.starts_with("♥ ") && x.ends_with(" ♥") && width(x) <= ROW), "{o}"); assert_eq!(o.replace("♥ ", "").replace(" ♥", "").replace('\n', " "), t);
        let o = go(&s(false, true), t); assert!(o.ends_with("… ♥") && o.lines().count() == 1 && width(&o) <= ROW, "{o}");
        assert_eq!(fold("👨‍👩‍👧👨‍👩‍👧", 2.0), ["👨‍👩‍👧", "👨‍👩‍👧"]); assert_eq!(fold("", 5.0), [""]);
    }
    #[test] fn left_side() {
        let long = "a line as wide as this one"; let s = with(|c| { c.id = "hearts".into(); c.align = "left".into(); }); let o = go(&s, long); assert!(o.lines().next().unwrap().ends_with('\u{3164}'), "{o}"); assert!(o.lines().all(|x| width(x) <= ROW));
        let mut c = s.clone(); c.x.style.align = "right".into(); assert!(!go(&c, long).contains('\u{3164}')); assert!(!go(&s, &"w ".repeat(60)).contains('\u{3164}'));
    }
    #[test] fn own_frames() {
        let one = |m: Mine| with(|c| { c.mine = vec![Mine { id: "z".into(), ..m }]; c.id = "z".into(); }); let t = |x: &str| x.to_string();
        assert_eq!(go(&one(Mine { top: t("<< hi >>"), ..Default::default() }), "yo"), "<< hi >>\nyo");
        assert_eq!(go(&one(Mine { kind: t("emoji"), top: t("🐸"), side: t("♥"), ..Default::default() }), "yo"), "🐸🐸🐸🐸🐸\n♥yo♥\n🐸🐸🐸🐸🐸");
        assert_eq!(go(&one(Mine { kind: t("both"), tl: t("╭"), tr: t("╮"), bl: t("╰"), br: t("╯"), line: t("─"), ..Default::default() }), "yo"), "╭────╮\nyo\n╰────╯");
        let s = one(Mine { kind: t("above"), tl: t("+"), tr: t("+"), line: t("-"), ..Default::default() }); assert_eq!(go(&s, "a line of twenty let"), format!("+{}+\na line of twenty let", "-".repeat(18))); assert_eq!(room(&s), (7, 1));
        assert_eq!(go(&one(Mine { kind: t("above"), tl: t("+"), tr: t("+"), line: t("-"), space: true, ..Default::default() }), "yo"), "+ - - - - +\nyo");
        assert_eq!(go(&one(Mine::default()), "yo"), "yo");
    }
    #[test] fn tidy() {
        let mut c = Cfg { id: "gone".into(), big_secs: 900, mine: (0..90).map(|_| Mine { name: "n\n\u{202e}ame".into(), line: "👨‍👩‍👧👨‍👩‍👧".into(), kind: "??".into(), ..Default::default() }).collect(), ..Default::default() }; c.fix();
        assert_eq!((c.id.as_str(), c.big_secs, c.mine.len()), ("", 60, 40)); let mut ids: Vec<_> = c.mine.iter().map(|m| m.id.clone()).collect(); ids.sort(); ids.dedup(); assert_eq!(ids.len(), 40); assert_eq!(c.mine[0].name, "name"); assert_eq!(c.mine[0].line, "👨‍👩‍👧"); assert_eq!(c.mine[0].kind, "banner");
        let ids: Vec<_> = c.mine.iter().map(|m| m.id.clone()).collect(); c.fix(); assert_eq!(ids, c.mine.iter().map(|m| m.id.clone()).collect::<Vec<_>>());
    }
    #[test] fn codes() {
        let m = Mine { id: "z".into(), name: "Lilies 🌸".into(), kind: "both".into(), tl: "✿".into(), line: "~".into(), space: true, ..Default::default() }; let code = pack(&m); assert!(code.starts_with("PHX-F1-") && !code.contains('=')); let got = unpack(&format!(" {code}\n")).unwrap(); assert!(got == Mine { id: String::new(), ..m.clone() });
        let mut c = Cfg::default(); add(&mut c, got.clone()).unwrap(); assert!(!c.mine[0].id.is_empty()); assert!(add(&mut c, got.clone()).unwrap_err().contains("already")); for i in 0..60 { let _ = add(&mut c, Mine { name: i.to_string(), ..got.clone() }); } assert_eq!(c.mine.len(), 40);
        let e = |t: &str| B64.encode(t); for bad in ["", "hello", "PHX-F1-", "PHX-F1-%%%", "PHX-P1-abc", &code[..20], &format!("PHX-F1-{}", e("[]")), &format!("PHX-F1-{}", e("{}")), &format!("PHX-F1-{}", e(r#"{"name":5}"#)), &format!("PHX-F1-{}", e(&"[".repeat(1400))), &format!("PHX-F1-{}", "A".repeat(3000))] { assert!(unpack(bad).is_err(), "{bad}"); }
        assert!(pack(&Mine { name: "🌸".repeat(20), top: "🌸".repeat(20), bot: "🌸".repeat(20), side: "🌸".repeat(4), tl: "🌸".repeat(4), tr: "🌸".repeat(4), bl: "🌸".repeat(4), br: "🌸".repeat(4), line: "🌸".repeat(4), ..m }).len() < CODE);
    }
    #[test] fn big_words() {
        for ((a, t, b), (c, w, r)) in COMPACT.iter().zip(&CHUNKY) { assert_eq!(a, c); assert_eq!(t.chars().count(), b.chars().count()); assert!(r.iter().all(|x| (*x as u32) < 1 << w)); drawable(t); drawable(b); }
        assert_eq!(big("hi", false).unwrap(), "█░█  █\n█▀█  █"); assert_eq!(big("<3", false).unwrap(), "▄█▄█▄\n▀███▀"); assert_eq!(big("  ", true).unwrap(), "");
        for w in ["PHOENIX!", "WWWWWWWW", "GOOD DAY", "HI ALL", "MMMM MM", "A", "12:45", "<3<3<3"] { let t = big(w, false).unwrap(); assert!(len(&t) <= LIMIT && t.lines().count() <= LINES, "{t}"); }
        assert_eq!(big("PHOENIX!", false).unwrap().lines().count(), 5); assert_eq!(big("COOL", true).unwrap().lines().count(), 5);
        assert!(big("PHOENIXES", false).unwrap_err().contains("8")); assert!(big("héy", false).unwrap_err().contains('É')); assert!(big("PHOENIX", true).unwrap_err().contains("compact"));
    }
    #[test] fn whole_way() {
        let sh = Shared::new(with(|_| {})); let v = |t: &str| serde_json::from_str::<Value>(t).unwrap();
        crate::x::command(&sh, &v(r#"{"m":"frame","cfg":{"mine":[{"id":"a1","name":"Mine","kind":"banner","top":"~~"}],"id":"a1"}}"#));
        crate::x::command(&sh, &v(r#"{"m":"frame","do":"share","id":"a1"}"#)); let code = sh.live.lock().unwrap().x.frame.code.clone(); assert!(code.starts_with(TAG));
        crate::x::command(&sh, &serde_json::json!({"m": "frame", "do": "read", "code": code})); assert!(sh.live.lock().unwrap().x.frame.msg.contains("already"));
        crate::x::command(&sh, &v(r#"{"m":"frame","cfg":{"mine":[],"id":""}}"#)); crate::x::command(&sh, &serde_json::json!({"m": "frame", "do": "read", "code": code})); assert_eq!(sh.settings.lock().unwrap().x.frame.mine.len(), 1); assert_eq!(sh.live.lock().unwrap().x.frame.msg, "");
        crate::x::command(&sh, &v(r#"{"m":"frame","do":"big_send","text":"gg"}"#)); let l = sh.live.lock().unwrap(); let x = l.x.show.clone().unwrap(); assert!(x.raw && x.secs == 8.0); let j = json(&l.x.frame, &Cfg::default()); assert_eq!(j["big"], x.text); assert_eq!(j["big_cost"], len(&x.text)); assert_eq!(j["list"].as_array().unwrap().len(), 17); assert_eq!(j["list"][1]["cost"], 16); assert_eq!(j["msg"], "");
    }
    #[test] fn fitting_leaves_room() {
        let mut s = with(|c| { c.id = "emoji".into(); c.side = "♥".into(); }); for f in &mut s.features { f.on = ["time", "world", "app", "status"].contains(&f.id.as_str()); }
        let mut l = crate::live::Live { app: "Some program with quite a long name in it".into(), ..Default::default() }; l.radar.world = "A world with a very long name that goes on and on".into();
        let b = crate::x::everything(&s, &l, Instant::now(), false); assert!(len(&b.text) <= LIMIT); assert_eq!(b.parts[0].0, "top"); assert_eq!(b.parts.last().unwrap().0, "bot"); assert!(b.text.lines().nth(1).unwrap().starts_with("♥ "), "{}", b.text);
    }
}
