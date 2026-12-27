//! How the finished text looks: lined up, styled, divided, and what happens when it is too long.
use crate::compose::{clip, len, Built, LIMIT, LINES};
use crate::engine::Shared;
use crate::lines::render;
use crate::live::Live;
use crate::settings::{Layout, Settings};
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg {
    /// center (as VRChat does it), left, right, spread
    pub align: String, /// same, center, left, right
    pub first: String, /// none, above, below, both
    pub space: String, /// off, first, all
    pub divider: String, /// thin, heavy, double, dashed
    pub divider_look: String, /// every, first, last: the lines the styles below are for
    pub on: String, /// off, bold, extra
    pub bold: String, /// off, thin, thick, wavy
    pub underline: String, /// off, thin, wavy
    pub overline: String, /// off, thin, dashed
    pub strike: String, /// With spread: two short lines share a row
    pub pair: bool, pub glitch: bool, /// normal, airy, wide
    pub spacing: String, /// typed, upper, lower, title
    pub caps: String, /// none, bold, small, wide, bubble, tiny, flip, and moving: rainbow, sparkle, stars, neon, wave, bounce
    pub effect: String, /// fit (leave parts out, as always), turns, shorten, ticker, pages, whole
    pub long: String, /// fit (as always), scroll, wrap: one long line, like a song or a world
    pub long_line: String, /// slow, normal, fast
    pub speed: String, /// Parts that are cut instead of scrolling in ticker mode
    pub still: Vec<String>, /// Icons stay put while the text scrolls
    pub hold_icons: bool, /// Shows (1/3) when paging
    pub count: bool, /// Letters that look the same but take less room
    pub squeeze: bool, /// normal, slim, tiny
    pub bubble: String }
impl Default for Cfg { fn default() -> Self { let s = |t: &str| t.to_string(); Cfg { align: s("center"), first: s("same"), space: s("none"), divider: s("off"), divider_look: s("thin"), on: s("every"), bold: s("off"), underline: s("off"), overline: s("off"), strike: s("off"), pair: false, glitch: false, spacing: s("normal"), caps: s("typed"), effect: s("none"), long: s("fit"), long_line: s("fit"), speed: s("normal"), still: vec![], hold_icons: false, count: false, squeeze: false, bubble: s("normal") } } }
impl Cfg {
    pub fn fix(&mut self) {
        let one = |v: &mut String, of: &[&str]| if !of.contains(&v.as_str()) { *v = of[0].into(); };
        one(&mut self.align, &["center", "left", "right", "spread"]); one(&mut self.first, &["same", "center", "left", "right"]); one(&mut self.space, &["none", "above", "below", "both"]); one(&mut self.divider, &["off", "first", "all"]); one(&mut self.divider_look, &["thin", "heavy", "double", "dashed"]); one(&mut self.on, &["every", "first", "last"]);
        one(&mut self.bold, &["off", "bold", "extra"]); one(&mut self.underline, &["off", "thin", "thick", "wavy"]); one(&mut self.overline, &["off", "thin", "wavy"]); one(&mut self.strike, &["off", "thin", "dashed"]); one(&mut self.spacing, &["normal", "airy", "wide"]); one(&mut self.caps, &["typed", "upper", "lower", "title"]);
        one(&mut self.effect, &["none", "bold", "small", "wide", "bubble", "tiny", "flip", "rainbow", "sparkle", "stars", "neon", "wave", "bounce"]); one(&mut self.long, &["fit", "turns", "shorten", "ticker", "pages", "whole"]); one(&mut self.long_line, &["fit", "scroll", "wrap"]); one(&mut self.speed, &["normal", "slow", "fast"]); one(&mut self.bubble, &["normal", "slim", "tiny"]); self.still.truncate(40); self.still.retain(|x| x.len() <= 24);
    }
}
type Parts = Vec<(String, String)>;
/// An example the window asked for: which one, the finished text, and what was left out of it.
#[derive(Default)]
pub struct State { preview: Option<(String, String, String)> }
/// What the last message had to leave out, and when. The last step has no way to the live state.
static LEFT: Mutex<Option<(Instant, String)>> = Mutex::new(None);
/// "note": what had to be left off because it would not fit, in plain words.
pub fn json(t: &State, _: &Cfg) -> Value {
    let note = LEFT.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|x| x.0.elapsed() < Duration::from_secs(3)).map(|x| x.1.clone()).unwrap_or_default();
    j!({"note": note, "preview": t.preview.as_ref().map(|p| j!({"id": p.0, "text": p.1, "note": p.2}))})
}
/// "preview" {id, text, cfg}: how a text would look with these choices on top of the current ones.
pub fn command(sh: &Shared, what: &str, v: &Value) {
    if what != "preview" { return; }
    let mut now = match serde_json::to_value(&sh.settings.lock().unwrap().x.style) { Ok(Value::Object(m)) => m, _ => return };
    if let Some(m) = v["cfg"].as_object() { for (k, x) in m { if now.contains_key(k) { now.insert(k.clone(), x.clone()); } } }
    let Ok(mut c) = serde_json::from_value::<Cfg>(Value::Object(now)) else { return }; c.fix();
    let text: String = v["text"].as_str().unwrap_or("").lines().take(LINES).collect::<Vec<_>>().join("\n");
    let (t, left) = styled(&clip(&text, LIMIT), &c, "\n", 0);
    sh.live.lock().unwrap().x.style.preview = Some((clip(v["id"].as_str().unwrap_or(""), 40), t, note(&left)));
}
pub fn run(_: Shared) {}

// Measuring
/// Roughly how wide a full row is in VRChat, where an ordinary letter is 1.
const ROW: f64 = 29.0;
/// Widths of ! to ~ in hundredths of a letter's height, close to the font VRChat uses.
const WIDE: [u8; 94] = [27, 41, 65, 57, 83, 73, 23, 30, 30, 55, 57, 27, 32, 27, 37, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 27, 27, 57, 57, 57, 43, 90, 64, 65, 63, 73, 56, 52, 73, 74, 34, 27, 62, 52, 91, 76, 78, 61, 78, 62, 55, 56, 73, 60, 93, 59, 57, 57, 33, 37, 33, 57, 44, 28, 56, 62, 48, 62, 56, 34, 62, 62, 26, 26, 53, 26, 94, 62, 61, 62, 62, 41, 48, 36, 62, 51, 79, 53, 51, 47, 38, 55, 38, 57];
/// One ordinary letter, in the same hundredths.
const ONE: f64 = 55.0;
fn wide(c: char) -> f64 {
    (match c as u32 {
        0x21..=0x7e => WIDE[c as usize - 0x21] as f64, 0x20 | 0xa0 => 26.0, 0x2009 => 20.0, 0x2002 => 50.0, 0x2003 => 100.0,
        x if joins(x) => 0.0, 0x2070..=0x209f | 0x1d2c..=0x1dbf | 0x2b0..=0x2ff | 0xb2 | 0xb3 | 0xb9 => 36.0,
        0x2460..=0x27bf | 0x1100..=0x11ff | 0x3000..=0x9fff | 0xac00..=0xd7af | 0xff01..=0xff60 | 0x1f100.. => 100.0, _ => 57.0,
    }) / ONE
}
fn width(t: &str) -> f64 { t.chars().map(wide).sum() }
/// Signs that belong to the one before them: accents, emoji versions and skin tones.
fn joins(c: u32) -> bool { matches!(c, 0x300..=0x36f | 0x20d0..=0x20ff | 0xfe00..=0xfe0f | 0x200d | 0x1f3fb..=0x1f3ff | 0xe0020..=0xe007f) }
/// Rows on screen: VRChat breaks a line that is too wide by itself.
fn rows(t: &str) -> usize { t.lines().map(|l| (width(l) / ROW - 0.05).ceil().max(1.0) as usize).sum() }
/// Steps since the program started, for everything that moves.
fn step(now: Instant, ms: u64) -> usize { static T: OnceLock<Instant> = OnceLock::new(); (now.saturating_duration_since(*T.get_or_init(Instant::now)).as_millis() as u64 / ms) as usize }
fn pace<T>(c: &Cfg, slow: T, normal: T, fast: T) -> T { match c.speed.as_str() { "slow" => slow, "fast" => fast, _ => normal } }

// Letters
/// A line in pieces: letters that may change, spaces, and what must stay whole (emoji, links, letters with accents of their own).
enum Bit { Letter(char), Space(char), Keep(String) }
fn ours(c: char) -> bool { (c.is_ascii_punctuation() && c != '|') || (c.is_alphanumeric() && matches!(c as u32, 0..=0x58f | 0x1d00..=0x1dbf | 0x1e00..=0x1fff | 0x2070..=0x209f | 0x3040..=0x9fff | 0xa730..=0xa731 | 0xac00..=0xd7af | 0xff01..=0xff9f)) }
fn link(w: &str) -> bool {
    let l = w.to_ascii_lowercase(); let l = l.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '/');
    l.contains("://") || l.starts_with("www.") || l.split('/').next().and_then(|h| h.rsplit_once('.')).map(|(a, b)| !a.is_empty() && a.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'.') && a.bytes().any(|c| c.is_ascii_alphabetic()) && (l.contains('/') && b.len() >= 2 && b.bytes().all(|c| c.is_ascii_alphabetic()) || ["com", "net", "org", "gg", "tv", "io", "me", "app", "dev", "xyz", "co"].contains(&b))).unwrap_or(false)
}
/// Emoji and accents kept together with what they belong to.
fn clusters(w: &str) -> Vec<String> {
    let (mut v, mut glue): (Vec<String>, bool) = (vec![], false); let flag = |c: char| matches!(c as u32, 0x1f1e6..=0x1f1ff);
    for c in w.chars() {
        let pair = flag(c) && v.last().map(|x| x.chars().count() == 1 && x.chars().all(flag)).unwrap_or(false);
        match v.last_mut() { Some(l) if glue || pair || joins(c as u32) => l.push(c), _ => v.push(c.into()) }
        glue = c == '\u{200d}';
    }
    v
}
fn bits(line: &str) -> Vec<Bit> {
    let mut v = vec![];
    for w in line.split_inclusive(char::is_whitespace) {
        let word = w.trim_end_matches(char::is_whitespace);
        if link(word) { v.push(Bit::Keep(word.into())); } else { for c in clusters(word) { let mut i = c.chars(); match (i.next(), i.next()) { (Some(a), None) if ours(a) => v.push(Bit::Letter(a)), _ => v.push(Bit::Keep(c)) } } }
        v.extend(w[word.len()..].chars().map(Bit::Space));
    }
    v
}
/// A line of words. Lines made only of signs are decoration and keep out of it.
fn words(l: &str) -> bool { l.chars().any(char::is_alphanumeric) }
fn at(c: char, a: &str, b: &str) -> Option<char> { a.chars().position(|x| x == c).and_then(|i| b.chars().nth(i)) }
fn from(c: char, a: char, first: u32) -> Option<char> { char::from_u32(first + (c as u32 - a as u32)) }
fn upper(c: char) -> char { let mut u = c.to_uppercase(); match (u.next(), u.next()) { (Some(a), None) => a, _ => c } }
fn lower(c: char) -> char { let mut u = c.to_lowercase(); match (u.next(), u.next()) { (Some(a), None) => a, _ => c } }
/// VRChat has no bold letters, so bold is a white letter's opposite: a dark one on a solid circle or square.
fn solid(c: char, square: bool) -> char { let u = c.to_ascii_uppercase(); match u { 'A'..='Z' => from(u, 'A', if square { 0x1f170 } else { 0x1f150 }), '1'..='9' => from(c, '1', 0x2776), '0' => Some('⓿'), _ => None }.unwrap_or(c) }
fn full(c: char) -> char { if c.is_ascii_graphic() { from(c, '!', 0xff01).unwrap_or(c) } else { c } }
fn bubble(c: char) -> char { match c { 'a'..='z' => from(c, 'a', 0x24d0), 'A'..='Z' => from(c, 'A', 0x24b6), '1'..='9' => from(c, '1', 0x2460), '0' => Some('⓪'), _ => None }.unwrap_or(c) }
fn capital(c: char) -> char { at(c, "abcdefghijklmnopqrstuvwyz", "ᴀʙᴄᴅᴇꜰɢʜɪᴊᴋʟᴍɴᴏᴘǫʀꜱᴛᴜᴠᴡʏᴢ").unwrap_or(c) }
fn raised(c: char) -> char { at(c.to_ascii_lowercase(), "abcdefghijklmnoprstuvwxyz0123456789+-", "ᵃᵇᶜᵈᵉᶠᵍʰⁱʲᵏˡᵐⁿᵒᵖʳˢᵗᵘᵛʷˣʸᶻ⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻").unwrap_or(c) }
fn turned(c: char) -> char { at(c, "abcdefghijklmnpqrtuvwyACEFGJLMPQRTUVWY1234567.,?!'\"_&()[]{}<>69", "ɐqɔpǝɟƃɥᴉɾʞʃɯudbɹʇnʌʍʎ∀ƆƎℲ⅁ſ⅃WԀΌᴚ⊥∩ΛMλƖᄅƐㄣϛ9ㄥ˙‘¿¡,„‾⅋)(][}{><96").unwrap_or(c) }
fn moves(e: &str) -> bool { matches!(e, "rainbow" | "sparkle" | "stars" | "neon" | "wave" | "bounce") }
/// Pairs with a single letter that looks the same. All of them are in VRChat's font.
const PAIRS: [(&str, &str); 19] = [("ffi", "ﬃ"), ("ffl", "ﬄ"), ("ff", "ﬀ"), ("fi", "ﬁ"), ("fl", "ﬂ"), ("...", "…"), ("!!", "‼"), ("??", "⁇"), ("?!", "⁈"), ("!?", "⁉"), ("°C", "℃"), ("°F", "℉"), ("nj", "ǌ"), ("lj", "ǉ"), ("dz", "ǳ"), ("ij", "ĳ"), ("NJ", "Ǌ"), ("LJ", "Ǉ"), ("IJ", "Ĳ")];
fn squeeze(line: &str) -> String { line.split_inclusive(char::is_whitespace).map(|w| if link(w.trim_end()) { w.into() } else { PAIRS.iter().fold(w.to_string(), |t, (a, b)| t.replace(a, b)) }).collect() }
fn squeezed(t: &str) -> String { t.split('\n').map(squeeze).collect::<Vec<_>>().join("\n") }
/// One line with its letters changed. `i` is the step for what moves.
fn letters(line: &str, c: &Cfg, i: usize) -> String {
    let mut v = bits(line);
    let mut start = true;
    for b in &mut v { match b { Bit::Letter(x) => { *x = match c.caps.as_str() { "upper" => upper(*x), "lower" => lower(*x), "title" if start => upper(*x), _ => *x }; start = start && !x.is_alphanumeric(); } Bit::Space(_) => start = true, Bit::Keep(_) => {} } }
    if c.squeeze && c.effect == "none" && c.bold == "off" && c.spacing == "normal" {
        let t: String = v.iter().map(|b| match b { Bit::Letter(x) | Bit::Space(x) => x.to_string(), Bit::Keep(k) => k.clone() }).collect(); v = bits(&squeeze(&t));
    }
    let n = line.split_whitespace().count().max(1); let many = v.iter().filter(|b| matches!(b, Bit::Letter(_))).count();
    let crest = (i * 3) % (many + 2); let (mut word, mut k) = (0, 0);
    for b in &mut v { match b { Bit::Space(_) => word += 1, Bit::Keep(_) => {} Bit::Letter(x) => {
        let new = match c.effect.as_str() { "bold" => solid(*x, false), "small" => capital(*x), "wide" => full(*x), "bubble" => bubble(*x), "tiny" => raised(*x), "flip" => turned(*x), "neon" => if word % n == i % n { solid(*x, false) } else { bubble(*x) }, "wave" => if (crest..crest + 3).contains(&k) { raised(*x) } else { *x }, "bounce" => if (word + i) % 2 == 0 { raised(*x) } else { *x }, _ => *x };
        *x = if new == *x { match c.bold.as_str() { "bold" => solid(*x, false), "extra" => solid(*x, true), _ => *x } } else { new }; k += 1;
    } } }
    if c.effect == "flip" { v.reverse(); }
    if c.effect == "sparkle" { let gaps: Vec<usize> = v.iter().enumerate().filter(|(_, b)| matches!(b, Bit::Space(_))).map(|x| x.0).collect(); match i % (gaps.len() + 2) { 0 => v.insert(0, Bit::Keep("✨ ".into())), g if g <= gaps.len() => v.insert(gaps[g - 1], Bit::Keep(" ✨".into())), _ => v.push(Bit::Keep(" ✨".into())) } }
    let mut marks = String::new();
    marks += match c.underline.as_str() { "thin" => "\u{332}", "thick" => "\u{333}", "wavy" => "\u{330}", _ => "" };
    marks += match c.overline.as_str() { "thin" => "\u{305}", "wavy" => "\u{303}", _ => "" };
    marks += match c.strike.as_str() { "thin" => "\u{336}", "dashed" => "\u{335}", _ => "" };
    let gap = match c.spacing.as_str() { "airy" => "\u{2009}", "wide" => "\u{2002}", _ => "" };
    let mut o = String::new(); let mut k = 0;
    for (n, b) in v.iter().enumerate() {
        match b {
            Bit::Letter(x) => { o.push(*x); o += &marks; if c.glitch && k % 3 != 2 { o.push(['\u{334}', '\u{30b}', '\u{323}', '\u{337}', '\u{306}', '\u{316}'][k % 6]); } k += 1; }
            Bit::Space(x) => { o.push(*x); o += gap; } Bit::Keep(t) => o += t,
        }
        if !gap.is_empty() && !matches!(b, Bit::Space(_)) && matches!(v.get(n + 1), Some(Bit::Letter(_) | Bit::Keep(_))) { o += gap; }
    }
    match c.effect.as_str() {
        "stars" => if i % 2 == 0 { format!("★ {o} ☆") } else { format!("☆ {o} ★") },
        "rainbow" => { const R: [&str; 6] = ["🔴", "🟠", "🟡", "🟢", "🔵", "🟣"]; format!("{} {o} {}", R[i % 6], R[(i + 1) % 6]) }
        _ => o,
    }
}

// Lines
/// Something VRChat keeps although nothing is seen, so the spaces beside it still count.
const HOLD: char = '\u{3164}';
fn pad(w: f64) -> String { let em = wide('\u{2003}'); let n = (w.max(0.0) / em).floor(); "\u{2003}".repeat(n as usize) + &" ".repeat(((w.max(0.0) - n * em) / wide(' ')).round() as usize) }
fn push(l: &str, to: &str, w: f64) -> String {
    let free = w - width(l); if free < wide(' ') { return l.into(); }
    match to { "left" => format!("{l}{}{HOLD}", pad(free)), "right" => format!("{HOLD}{}{l}", pad(free)), _ => l.into() }
}
/// Pieces of a line that hold several parts, spread over as many full rows as they need.
fn spread(l: &str, sep: &str) -> Vec<String> {
    let sep = if sep.trim().is_empty() { " ¦ " } else { sep };
    let mut out: Vec<Vec<&str>> = vec![vec![]];
    for p in l.split(sep).map(str::trim).filter(|p| !p.is_empty()) { let r = out.last().unwrap(); if !r.is_empty() && r.iter().map(|x| width(x) + 1.0).sum::<f64>() + width(p) > ROW { out.push(vec![]); } out.last_mut().unwrap().push(p); }
    out.into_iter().filter(|r| !r.is_empty()).map(|r| if r.len() == 1 { r[0].to_string() } else { let gap = (ROW - r.iter().map(|x| width(x)).sum::<f64>()) / (r.len() - 1) as f64; r.join(&pad(gap.max(1.0))) }).collect()
}
fn line_of(look: &str, n: usize) -> String { match look { "heavy" => "━", "double" => "═", "dashed" => "┄", _ => "─" }.repeat(n) }
/// Everything these choices do to a text, and the lines right after the letters changed, one for each line that came in.
fn paint(text: &str, c: &Cfg, sep: &str, i: usize) -> (String, Vec<String>) {
    let mut v: Vec<String> = text.split('\n').map(String::from).collect();
    let real: Vec<usize> = (0..v.len()).filter(|&k| words(&v[k])).collect();
    let (Some(&head), Some(&tail)) = (real.first(), real.last()) else { return (text.into(), v) };
    for &k in &real { if match c.on.as_str() { "first" => k == head, "last" => k == tail, _ => true } { v[k] = letters(&v[k], c, i); } }
    let same = v.clone();
    // A row of words, or decoration that keeps its place.
    let mut rows: Vec<(bool, String)> = v.into_iter().enumerate().map(|(k, l)| (real.contains(&k), l)).collect();
    if c.align == "spread" {
        let mut out: Vec<(bool, String)> = vec![];
        for (k, (r, l)) in rows.into_iter().enumerate() {
            let own = k == head && c.first != "same";
            if !r || own { out.push((r, l)); continue; }
            let parts = spread(&l, sep);
            if parts.len() == 1 && c.pair && k > 0 { if let Some(p) = out.last_mut().filter(|p| p.0 && !p.1.contains('\u{2003}') && !(k - 1 == head && c.first != "same")) { let free = ROW - width(&p.1) - width(&parts[0]); if free >= 1.0 { p.1 = format!("{}{}{}", p.1, pad(free.max(2.0 * wide('\u{2003}'))), parts[0]); continue; } } }
            out.extend(parts.into_iter().map(|p| (true, p)));
        }
        rows = out;
    }
    let w = if c.align == "spread" { ROW } else { rows.iter().filter(|r| r.0).map(|r| width(&r.1)).filter(|w| *w <= ROW).fold(0.0, f64::max) };
    let mut n = 0; let all = rows.iter().filter(|r| r.0).count(); let mut out: Vec<String> = vec![];
    for (r, l) in rows {
        if !r { out.push(l); continue; }
        n += 1;
        out.push(push(&l, if n == 1 && c.first != "same" { &c.first } else { &c.align }, w));
        if n < all && (c.divider == "all" || (c.divider == "first" && n == 1)) { out.push(line_of(&c.divider_look, 8)); }
    }
    if matches!(c.space.as_str(), "above" | "both") { out.insert(0, HOLD.into()); }
    if matches!(c.space.as_str(), "below" | "both") { out.push(HOLD.into()); }
    // Other programs found that VRChat draws a thin bubble when a message ends like this. There is no known way to an even smaller one.
    (out.join("\n") + if c.bubble == "normal" { "" } else { "\u{3}\u{1f}" }, same)
}
/// What can go when space runs out, the least missed first: its name and how to switch it off. False when it was off already.
type Off = fn(&mut Cfg) -> bool;
fn off(v: &mut String, d: &str) -> bool { let was = v != d; *v = d.into(); was }
const LESS: [(&str, Off); 12] = [
    ("Glitch", |c| std::mem::take(&mut c.glitch)), ("Strike", |c| off(&mut c.strike, "off")), ("Overline", |c| off(&mut c.overline, "off")), ("Underline", |c| off(&mut c.underline, "off")), ("Bold", |c| off(&mut c.bold, "off")), ("Spacing", |c| off(&mut c.spacing, "normal")),
    ("Letter effect", |c| off(&mut c.effect, "none")), ("Some dividers", |c| c.divider == "all" && off(&mut c.divider, "first")), ("Divider", |c| off(&mut c.divider, "off")), ("Empty line", |c| off(&mut c.space, "none")), ("Line up", |c| off(&mut c.align, "center") | off(&mut c.first, "same")), ("Bubble size", |c| off(&mut c.bubble, "normal")),
];
fn note(left: &[&str]) -> String { let mut v = left.to_vec(); if v.contains(&"Divider") { v.retain(|x| *x != "Some dividers"); } match v.split_last() { None => String::new(), Some((a, [])) => format!("{a} left out to fit"), Some((a, r)) => format!("{} and {} left out to fit", r.join(", "), a.to_lowercase()) } }
/// The text with as much of the style as fits, its lines as `paint` gives them, and the names of what does not fit.
fn best(text: &str, c: &Cfg, sep: &str, i: usize) -> (String, Vec<String>, Vec<&'static str>) {
    let most = rows(text).max(LINES);
    let ok = |t: &str| len(t) <= LIMIT && t.split('\n').count() <= LINES && rows(t) <= most;
    let mut gone = [false; LESS.len()];
    let with = |g: &[bool]| { let mut n = c.clone(); for (x, (_, f)) in g.iter().zip(LESS) { if *x { f(&mut n); } } n };
    let mut r = paint(text, c, sep, i);
    for k in 0..LESS.len() { if ok(&r.0) { break; } gone[k] = LESS[k].1(&mut with(&gone)); if gone[k] { r = paint(text, &with(&gone), sep, i); } }
    if !ok(&r.0) { return (text.into(), text.split('\n').map(String::from).collect(), vec![]); }
    // Leaving out something big may have made room again for something small.
    for k in (0..LESS.len()).rev() { if gone[k] { gone[k] = false; let t = paint(text, &with(&gone), sep, i); if ok(&t.0) { r = t; } else { gone[k] = true; } } }
    (r.0, r.1, LESS.iter().zip(gone).filter(|x| x.1).map(|x| x.0 .0).collect())
}
fn styled(text: &str, c: &Cfg, sep: &str, i: usize) -> (String, Vec<&'static str>) { let r = best(text, c, sep, i); (r.0, r.2) }
/// Nothing here changes the finished text.
fn plain(c: &Cfg) -> bool {
    let d = Cfg { divider_look: c.divider_look.clone(), on: c.on.clone(), pair: c.pair, long: c.long.clone(), long_line: c.long_line.clone(), speed: c.speed.clone(), still: c.still.clone(), hold_icons: c.hold_icons, count: c.count, ..Default::default() };
    *c == d
}
/// Letters and lines the style surely needs on top of the text. Marks and the like take what is left, so they never cost a word.
pub fn room(s: &Settings) -> (usize, usize) {
    let c = &s.x.style; let space = match c.space.as_str() { "none" => 0, "both" => 2, _ => 1 }; let div = (c.divider != "off") as usize;
    (space * 2 + div * 9 + if c.bubble == "normal" { 0 } else { 2 }, space + div)
}
/// The last step. Must keep within 144 letters and 9 lines by leaving off the least important style first, never the text.
pub fn dress(mut b: Built, s: &Settings, now: Instant) -> Built {
    let c = &s.x.style; if plain(c) || b.text.is_empty() { return b; }
    let i = if moves(&c.effect) { step(now, pace(c, 4800, 3200, 1600)) } else { 0 };
    let (text, lines, left) = best(&b.text, c, &s.sep, i);
    *LEFT.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), note(&left)));
    // The parts follow when each has its own lines.
    if s.sep == "\n" && b.parts.iter().map(|p| p.1.as_str()).collect::<Vec<_>>().join("\n") == b.text { let mut l = lines.into_iter(); for p in &mut b.parts { let n = p.1.split('\n').count(); p.1 = l.by_ref().take(n).collect::<Vec<_>>().join("\n"); } }
    b.text = text; b
}

// Long messages
/// True when long messages are handled here instead of leaving parts out.
pub fn flows(s: &Settings) -> bool { let c = &s.x.style; c.long != "fit" || c.long_line != "fit" || c.squeeze }
fn fits(t: &str, room: (usize, usize)) -> bool { len(t) <= room.0 && t.split('\n').count() <= room.1 }
/// The decoration as picked, then without its sides, then none.
fn layouts(s: &Settings) -> Vec<Layout> { let y = s.layout.clone(); if crate::opts::Opts(&s.opts).b("give") { vec![y.clone(), Layout { l: String::new(), r: String::new(), ..y }, Layout::default()] } else { vec![y, Layout::default()] } }
fn whole(v: &Parts, s: &Settings, room: (usize, usize)) -> Option<Built> { layouts(s).iter().map(|y| render(v, y, &s.sep)).find(|r| fits(&r.1, room)).map(|r| Built { text: r.1, parts: r.0, dropped: vec![], close: false }) }
/// A bar made of other signs is not an icon either.
fn barlike(a: &str) -> bool { let c: Vec<char> = a.chars().collect(); c.len() > 3 && c.windows(2).any(|w| w[0] == w[1]) }
/// The sign a part begins with, and the rest of it.
fn icon(t: &str) -> (&str, &str) { match t.split_once(' ') { Some((a, b)) if !a.is_empty() && !words(a) && !b.trim().is_empty() && !a.chars().any(|c| "▓░█▒".contains(c)) && !barlike(a) => (a, b.trim_start()), _ => ("", t) } }
/// Where a moving text may begin: at words, at least `by` letters apart.
fn stops(v: &[String], by: usize) -> Vec<usize> {
    let mut o = vec![0]; let mut last = 0;
    for k in 1..v.len() { let far = k - last; if (far >= by && v[k - 1].trim().is_empty() && !v[k].trim().is_empty()) || far >= by * 2 + 6 { o.push(k); last = k; } }
    o
}
/// Goes around in a window this wide. Also says at which piece the window begins.
fn slide(t: &str, w: f64, by: usize, i: usize) -> (String, usize) {
    let v = clusters(t); let go = stops(&v, by); let from = go[i % go.len()];
    let (mut o, mut used) = (String::new(), 0.0);
    for c in v.iter().cycle().skip(from).take(v.len()) { used += width(c); if used > w { break; } o += c; }
    (o.trim().to_string(), from)
}
fn scroll(l: &str, c: &Cfg, w: f64, i: usize) -> String {
    if width(l) <= w { return l.into(); }
    let (a, t) = if c.hold_icons { icon(l) } else { ("", l) }; let a = if a.is_empty() { String::new() } else { format!("{a} ") };
    format!("{a}{}", slide(&format!("{t}   "), (w - width(&a)).max(6.0), pace(c, 5, 9, 14), i).0)
}
/// Rows no wider than this, broken between words, and inside a word only when it is longer than a row.
fn wrap(l: &str, w: f64) -> Vec<String> {
    let mut o = vec![String::new()];
    for word in l.split_whitespace() {
        let r = o.last_mut().unwrap();
        if r.is_empty() { r.push_str(word); } else if width(r) + wide(' ') + width(word) <= w { r.push(' '); r.push_str(word); } else { o.push(word.into()); }
        while width(o.last().unwrap()) > w { let long = o.pop().unwrap(); let (mut a, mut b) = (String::new(), String::new()); for c in clusters(&long) { if b.is_empty() && (a.is_empty() || width(&a) + width(&c) <= w) { a += &c; } else { b += &c; } } o.push(a); if b.is_empty() { break; } o.push(b); }
    }
    o
}
fn each(v: &Parts, f: impl Fn(&str) -> String) -> Parts { v.iter().map(|(i, t)| (i.clone(), t.split('\n').map(&f).collect::<Vec<_>>().join("\n"))).collect() }
/// Cuts to so many letters and lines.
fn cut(t: &str, room: (usize, usize)) -> String { clip(&t.split('\n').take(room.1).collect::<Vec<_>>().join("\n"), room.0) }
/// Makes one message out of all parts, however long they are, in no more than this many letters and lines.
pub fn flow(v: Parts, s: &Settings, l: &Live, now: Instant, room: (usize, usize)) -> Built {
    let c = &s.x.style; let vr = l.vr || s.force_vr; let tick = step(now, 1600); let turn = step(now, pace(c, 10_000, 6000, 3500));
    let usual = || crate::lines::everything_in(s, l, now, vr, (LIMIT - room.0, LINES - room.1));
    let sides = width(&s.layout.l) + width(&s.layout.r); let row = (ROW - sides).max(10.0);
    let line = |v: &Parts| match c.long_line.as_str() { "scroll" => each(v, |x| scroll(x, c, row, tick)), "wrap" => each(v, |x| if width(x) <= row { x.into() } else { wrap(x, row).join("\n") }), _ => v.clone() };
    let v = line(&if c.squeeze { each(&v, squeezed) } else { v });
    if v.is_empty() { return usual(); }
    if let Some(b) = whole(&v, s, room) { return b; }
    match c.long.as_str() {
        "turns" => turns(&v, s, room, turn), "shorten" => shorten(v, s, room), "ticker" => ticker(&v, s, room, tick), "pages" => pages(&v, s, room, turn),
        "whole" => { let (_, text) = render(&v, &Layout::default(), &s.sep); bare(v, cut(&text, room), &s.sep) }
        _ => {
            let b = usual(); if s.sep != "\n" { return b; }
            // The lines are inside the layout already, so its sides are taken off and put back around each row.
            let n = each(&b.parts, |x| match x.strip_prefix(&s.layout.l).and_then(|y| y.strip_suffix(&s.layout.r)) { Some(y) if sides > 0.0 && c.long_line != "fit" => line(&vec![(String::new(), y.into())])[0].1.split('\n').map(|y| format!("{}{y}{}", s.layout.l, s.layout.r)).collect::<Vec<_>>().join("\n"), _ => line(&vec![(String::new(), if c.squeeze { squeezed(x) } else { x.into() })])[0].1.clone() });
            let all = |v: &Parts| v.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join("\n"); let t = all(&n);
            if fits(&t, room) && b.text == all(&b.parts) { Built { text: t, parts: n, dropped: b.dropped, close: b.close } } else { b }
        }
    }
}
/// A text that was cut at the end, with the parts that are still in it.
fn bare(v: Parts, text: String, sep: &str) -> Built {
    let mut o = Built { text, parts: vec![], dropped: vec![], close: false }; let mut from = 0;
    for (id, t) in v { let end = from + t.len(); if from >= o.text.len() { o.dropped.push(id); } else { let mut e = end.min(o.text.len()); while !o.text.is_char_boundary(e) { e += 1; } let mut a = from; while !o.text.is_char_boundary(a) { a -= 1; } o.parts.push((id, o.text[a..e].to_string())); } from = end + sep.len(); }
    o
}
/// As many parts as fit, then the ones after them, round and round. Lengths are rounded up so a ticking clock changes nothing.
fn turns(v: &Parts, s: &Settings, room: (usize, usize), i: usize) -> Built {
    let calm: Parts = v.iter().map(|(i, t)| (i.clone(), format!("{t}{}", "x".repeat((4 - len(t) % 4) % 4)))).collect();
    let pick = |v: &Parts, on: &[usize]| -> Parts { v.iter().enumerate().filter(|x| on.contains(&x.0)).map(|x| x.1.clone()).collect() };
    let small = Layout::default(); let good = |on: &[usize]| fits(&render(&pick(&calm, on), &small, &s.sep).1, room);
    let mut groups: Vec<Vec<usize>> = vec![]; let mut k = 0;
    while k < v.len() { let mut g = vec![k]; while g.len() < v.len() { let n = (k + g.len()) % v.len(); let mut t = g.clone(); t.push(n); if !good(&t) { break; } g = t; } k += g.len(); groups.push(g); }
    let on = &groups[i % groups.len()]; let now = pick(v, on);
    let mut b = whole(&now, s, room).unwrap_or_else(|| { let t = render(&now, &small, &s.sep).1; bare(now, cut(&t, room), &s.sep) });
    b.dropped.extend(v.iter().enumerate().filter(|x| !on.contains(&x.0)).map(|x| x.1 .0.clone())); b
}
/// Icons go first, then the longest parts are cut until everything fits. Only too many lines leave a part out.
fn shorten(v: Parts, s: &Settings, room: (usize, usize)) -> Built {
    let mut v = each(&v, |l| icon(l).1.to_string()); let mut dropped = vec![];
    loop {
        if let Some(b) = whole(&v, s, room) { return Built { dropped, ..b }; }
        let longest = v.iter().flat_map(|x| x.1.split('\n')).map(len).max().unwrap_or(0);
        for n in (6..longest).rev() { let t = each(&v, |l| clip(l, n)); let r = render(&t, &Layout::default(), &s.sep); if fits(&r.1, room) { return Built { text: r.1, parts: r.0, dropped, close: false }; } }
        if v.len() < 2 { let t = cut(v.first().map(|x| x.1.as_str()).unwrap_or(""), room); return Built { dropped, ..bare(v, t, &s.sep) }; }
        dropped.insert(0, v.pop().unwrap().0);
    }
}
/// Everything moves by in one row, except the parts that should stay, which are cut to a row each.
fn ticker(v: &Parts, s: &Settings, room: (usize, usize), i: usize) -> Built {
    const GAP: &str = "   •   "; let c = &s.x.style;
    // An empty line has nothing to move by.
    let full: Parts = v.iter().filter(|x| !x.1.trim().is_empty()).cloned().collect(); let v = if full.is_empty() { v } else { &full };
    let (still, go): (Vec<_>, Vec<_>) = v.iter().cloned().partition(|x| c.still.contains(&x.0));
    if go.is_empty() { return shorten(v.clone(), s, room); }
    let go: Vec<(String, String, String)> = go.into_iter().map(|(id, t)| { let t = t.replace('\n', " "); let (a, b) = if c.hold_icons { icon(&t) } else { ("", t.as_str()) }; (id, a.to_string(), b.to_string()) }).collect();
    let all: String = go.iter().map(|x| format!("{}{GAP}", x.2)).collect(); let moved = |w: f64| -> (String, String) {
        let (mut t, from) = slide(&all, w - if c.hold_icons { 2.5 } else { 0.0 }, pace(c, 5, 9, 14), i);
        let mut n = 0; let at = go.iter().find(|x| { n += clusters(&x.2).len() + GAP.chars().count(); from < n }).unwrap_or(&go[0]);
        if !at.1.is_empty() { t = format!("{} {t}", at.1); } (at.0.clone(), t)
    };
    // The moving row takes the place of the first part in it.
    let place = v.iter().position(|x| !c.still.contains(&x.0)).unwrap_or(0);
    for w in [ROW, 22.0, 16.0, 12.0] {
        let mut o: Parts = still.iter().map(|(id, t)| (id.clone(), { let t = t.replace('\n', " "); let mut n = len(&t); while width(&clip(&t, n)) > w && n > 6 { n -= 1; } clip(&t, n) })).collect();
        o.insert(place.min(o.len()), moved(w)); if let Some(b) = whole(&o, s, room) { return b; }
    }
    let (id, t) = moved(ROW); let t = cut(&t, room); Built { text: t.clone(), parts: vec![(id, t)], dropped: still.into_iter().map(|x| x.0).collect(), close: false }
}
/// A page at a time, broken between lines and only inside a line when it is longer than a page.
fn pages(v: &Parts, s: &Settings, room: (usize, usize), i: usize) -> Built {
    let c = &s.x.style; let room2 = (room.0.saturating_sub(if c.count { 8 } else { 0 }).max(12), room.1);
    let y = layouts(s).into_iter().find(|y| { let r = render(&[("x".into(), "x".repeat(24.min(room2.0)))], y, &s.sep).1; len(&r) + 16 <= room2.0 && fits(&r, (room2.0, room2.1.saturating_sub(1))) }).unwrap_or_default();
    let good = |p: &Parts| fits(&render(p, &y, &s.sep).1, room2);
    let add = |p: &mut Parts, id: &str, t: &str, new: bool| match p.last_mut() { Some(l) if !new && l.0 == id => { l.1.push('\n'); l.1 += t; } _ => p.push((id.into(), t.into())) };
    let mut out: Vec<Parts> = vec![vec![]];
    for (id, t) in v { for (n, l) in t.split('\n').enumerate() {
        let mut try_it = out.last().unwrap().clone(); add(&mut try_it, id, l, n == 0);
        if good(&try_it) { *out.last_mut().unwrap() = try_it; continue; }
        if !good(&vec![(id.clone(), l.to_string())]) { // Longer than a page by itself.
            let mut rest: Vec<String> = clusters(l); while !rest.is_empty() {
                let mut n = rest.len(); while n > 1 && !good(&vec![(id.clone(), rest[..n].concat().trim().to_string())]) { n -= 1; }
                if n < rest.len() { if let Some(k) = (1..n).rev().find(|k| rest[*k].trim().is_empty()) { n = k; } }
                let t = rest.drain(..n).collect::<String>().trim().to_string(); if !t.is_empty() { out.push(vec![(id.clone(), t)]); }
            }
        } else { out.push(vec![(id.clone(), l.to_string())]); }
    } }
    out.retain(|p| !p.is_empty()); let n = out.len().max(1); let k = i % n;
    let mut p = out.get(k).cloned().unwrap_or_default(); let dropped = v.iter().filter(|x| !p.iter().any(|y| y.0 == x.0)).map(|x| x.0.clone()).collect();
    if c.count && n > 1 { if let Some(l) = p.last_mut() { l.1 += &format!(" ({}/{n})", k + 1); } }
    let r = render(&p, &y, &s.sep); if fits(&r.1, room) { Built { text: r.1, parts: r.0, dropped, close: false } } else { let t = render(&p, &Layout::default(), &s.sep).1; Built { dropped, ..bare(p, cut(&t, room), &s.sep) } }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cfg(v: Value) -> Cfg { let mut c: Cfg = serde_json::from_value(v).unwrap(); c.fix(); c }
    fn st(t: &str, v: Value) -> String { styled(t, &cfg(v), "\n", 0).0 }
    fn set(v: Value) -> Settings { let mut s = Settings::default(); s.x.style = cfg(v); s }
    fn parts(v: &[(&str, &str)]) -> Parts { v.iter().map(|x| (x.0.into(), x.1.into())).collect() }
    /// The same list the window has of what VRChat can draw.
    fn draws(c: char) -> bool {
        let js = include_str!("../ui/glyphs.js"); let list = js.split('"').nth(1).unwrap(); let n: Vec<u32> = list.split(',').map(|x| u32::from_str_radix(x, 36).unwrap()).collect();
        let mut at = 0; c.is_ascii() || n.chunks(2).any(|p| { let a = at + p[0]; at = a + p[1]; (a..=at).contains(&(c as u32)) })
    }
    #[test] fn only_letters_vrchat_has() {
        for c in ('!'..='~').chain('À'..='ſ') { for f in [|c| solid(c, false), |c| solid(c, true), full, bubble, capital, raised, turned] { let x = f(c); assert!(x == c || draws(x), "{c} -> {x}"); } }
        for t in PAIRS.iter().map(|p| p.1).chain(["★☆✨🔴🟠🟡🟢🔵🟣─━═┄\u{2003}\u{2002}\u{2009}\u{3164}\u{332}\u{333}\u{330}\u{305}\u{303}\u{336}\u{335}\u{334}\u{30b}\u{323}\u{337}\u{306}\u{316}"]) { for c in t.chars() { assert!(draws(c), "{c:?}"); } }
        assert_eq!(WIDE.len(), 94);
    }
    #[test] fn letters_change() {
        assert_eq!(st("ab 12", j!({"bold": "bold"})), "🅐🅑 ❶❷"); assert_eq!(st("ab", j!({"bold": "extra"})), "🅰🅱"); assert_eq!(st("Hi 10", j!({"effect": "wide"})), "Ｈｉ １０"); assert_eq!(st("hey 5", j!({"effect": "bubble"})), "ⓗⓔⓨ ⑤"); assert_eq!(st("hey 5", j!({"effect": "tiny"})), "ʰᵉʸ ⁵"); assert_eq!(st("hey", j!({"effect": "small"})), "ʜᴇʏ");
        assert_eq!(st("hello?", j!({"effect": "flip"})), "¿oʃʃǝɥ"); assert_eq!(st("night drive", j!({"caps": "title"})), "Night Drive"); assert_eq!(st("Straße", j!({"caps": "upper"})), "STRAßE"); assert_eq!(st("ab", j!({"underline": "thin"})), "a\u{332}b\u{332}");
        assert_eq!(st("ab c", j!({"spacing": "airy"})), "a\u{2009}b \u{2009}c"); assert_eq!(st("office...", j!({"squeeze": true})), "oﬃce…");
        assert_eq!(st("one\ntwo", j!({"caps": "upper", "on": "last"})), "one\nTWO"); assert_eq!(st("★～★\none\ntwo", j!({"caps": "upper", "on": "first"})), "★～★\nONE\ntwo");
    }
    #[test] fn leaves_emoji_and_links() {
        for t in ["👨‍👩‍👧", "❤️", "🇩🇪", "👍🏽", "1️⃣", "https://x.y/Ab?c=d", "www.site.org", "vrc.group/abc", "example.com", "e\u{301}"] {
            for e in ["bold", "small", "wide", "bubble", "tiny", "flip", "neon", "wave", "bounce"] { for sq in [false, true] { let r = st(&format!("hey {t} you"), j!({"effect": e, "underline": "wavy", "glitch": true, "caps": "upper", "spacing": "airy", "squeeze": sq})); assert!(r.contains(t), "{e}: {r}"); } }
        }
        assert!(!link("12.5") && !link("wait...what") && !link("ok.") && !link("3/4") && !link("a.b"));
    }
    #[test] fn moves_one_step_at_a_time() {
        for e in ["rainbow", "sparkle", "stars", "neon", "wave", "bounce"] { let c = cfg(j!({"effect": e})); let t: Vec<String> = (0..12).map(|i| styled("night drive home", &c, "\n", i).0).collect(); assert!((1..12).all(|i| t[i] != t[i - 1]), "{e}: {t:?}"); assert!(t.iter().all(|x| len(x) <= 40)); }
        let s = set(j!({"effect": "stars", "speed": "fast"})); let t0 = Instant::now(); let mut last = String::new(); let mut n = 0;
        for k in 0..160 { let b = dress(Built { text: "hey".into(), parts: vec![], dropped: vec![], close: false }, &s, t0 + Duration::from_millis(k * 100)); if b.text != last { n += 1; last = b.text; } } assert!((10..=11).contains(&n), "{n}");
    }
    #[test] fn lines_up() {
        let t = st("Night Drive\nhey", j!({"align": "left"})); assert_eq!(t.lines().next(), Some("Night Drive")); let l = t.lines().nth(1).unwrap(); assert!(l.starts_with("hey\u{2003}") && l.ends_with(HOLD)); assert!((width(l.trim_end_matches(HOLD)) - width("Night Drive")).abs() < 0.3);
        let t = st("Night Drive\nhey", j!({"align": "right"})); assert!(t.lines().nth(1).unwrap().starts_with(HOLD) && t.ends_with("hey"));
        assert_eq!(st("Night Drive\nhey\nyou", j!({"align": "left", "first": "center"})).lines().next(), Some("Night Drive")); assert!(st("hey\nNight Drive", j!({"first": "right"})).starts_with(HOLD));
        let t = styled("♥ 84 | 9:30 PM | Night Drive | Neon Harbor by the sea", &cfg(j!({"align": "spread"})), " | ", 0).0; assert_eq!(t.lines().count(), 2); assert!(!t.contains('|') && (width(t.lines().next().unwrap()) - ROW).abs() < 1.0 && t.ends_with("\nNeon Harbor by the sea"), "{t}");
        let t = st("♥ 84\n9:30 PM\nfirst long line of words here", j!({"align": "spread", "pair": true})); assert_eq!(t.lines().count(), 2); assert!(t.starts_with("♥ 84\u{2003}") && t.contains("9:30 PM\n")); assert!((width(t.lines().next().unwrap()) - ROW).abs() < 1.0);
    }
    #[test] fn dividers_and_space() {
        assert_eq!(st("a\nb\nc", j!({"divider": "first", "divider_look": "heavy"})), "a\n━━━━━━━━\nb\nc"); assert_eq!(st("a\nb\nc", j!({"divider": "all"})), "a\n────────\nb\n────────\nc"); assert_eq!(st("a", j!({"divider": "all"})), "a");
        assert_eq!(st("a", j!({"space": "both"})), "\u{3164}\na\n\u{3164}"); assert_eq!(st("a", j!({"bubble": "slim"})), "a\u{3}\u{1f}");
    }
    #[test] fn leaves_style_out_never_words() {
        let t = "word ".repeat(28); let t = t.trim(); let (r, left) = styled(t, &cfg(j!({"glitch": true, "underline": "thin", "divider": "first", "caps": "upper"})), "\n", 0); assert_eq!(r, t.to_uppercase()); assert_eq!(note(&left), "Glitch and underline left out to fit");
        let t = "word ".repeat(15); let t = t.trim(); let (r, left) = styled(t, &cfg(j!({"glitch": true, "underline": "thin"})), "\n", 0); assert_eq!(note(&left), "Glitch left out to fit"); assert!(r.contains('\u{332}'));
        let (r, left) = styled("a\nb\nc\nd\ne\nf\ng", &cfg(j!({"divider": "all"})), "\n", 0); assert_eq!(r.lines().count(), 8); assert_eq!(note(&left), "Some dividers left out to fit"); assert_eq!(note(&[]), "");
        assert_eq!(note(&["Glitch", "Underline", "Some dividers", "Divider"]), "Glitch, Underline and divider left out to fit");
    }
    #[test] fn always_fits() {
        let texts = ["x".repeat(144), "word ".repeat(28), "a\n".repeat(8) + "b", "👨‍👩‍👧 hey\n♥ 84 bpm | i9 7%\nhttps://a.b/c".into(), String::new(), "🙂".repeat(72), "\n\n\n".into(), "é ß Ж 日本 한 ع ก \u{301}".into()];
        for t in &texts { for e in ["none", "bold", "small", "wide", "bubble", "tiny", "flip", "rainbow", "sparkle", "stars", "neon", "wave", "bounce"] { for a in ["center", "left", "right", "spread"] { for on in [false, true] { for i in [0, 1, 7] {
            let c = cfg(j!({"effect": e, "align": a, "pair": on, "glitch": on, "bold": if on { "extra" } else { "off" }, "underline": "thick", "strike": "dashed", "spacing": if on { "wide" } else { "normal" }, "divider": "all", "space": "both", "bubble": "tiny"}));
            let (r, _) = styled(t, &c, " | ", i); assert!(len(&r) <= LIMIT && r.split('\n').count() <= LINES, "{e} {a}: {r}");
        } } } } }
    }
    #[test] fn untouched_by_default() { let s = Settings::default(); assert!(!flows(&s) && room(&s) == (0, 0)); let b = dress(Built { text: "a  b\n".into(), parts: vec![], dropped: vec!["x".into()], close: false }, &s, Instant::now()); assert_eq!(b.text, "a  b\n"); assert_eq!(b.dropped, ["x"]); }
    #[test] fn examples_change_nothing() {
        let sh = Shared::new(Settings::default()); crate::x::command(&sh, &j!({"m": "style", "do": "preview", "id": "a", "text": "hey", "cfg": {"effect": "wide", "junk": 1}}));
        assert!(sh.settings.lock().unwrap().x.style == Cfg::default()); assert_eq!(sh.live.lock().unwrap().x.style.preview.as_ref().unwrap().1, "ｈｅｙ");
        crate::x::command(&sh, &j!({"m": "style", "cfg": {"effect": "wide"}})); assert_eq!(sh.settings.lock().unwrap().x.style.effect, "wide");
    }
    #[test] fn parts_follow() { let b = dress(Built { text: "a\nb\nc".into(), parts: parts(&[("x", "a\nb"), ("y", "c")]), dropped: vec![], close: false }, &set(j!({"effect": "wide", "divider": "all"})), Instant::now()); assert_eq!(b.parts, parts(&[("x", "ａ\nｂ"), ("y", "ｃ")])); }
    /// Through the whole way a message goes, with real parts.
    #[test] fn whole_way() {
        let now = Instant::now(); let mut l = Live::default(); l.vrchat = true; l.app = "Blender".into(); l.hr.push(84, now, 1); l.stats.cpu_name = "i9 14900K".into(); l.stats.cpu = Some(7.0); l.stats.ram = Some(18.3); l.stats.ram_total = Some(32.0);
        l.media = crate::live::Media { title: "A Very Long Song Title That Keeps Going and Going".into(), artist: "Neon Harbor".into(), playing: true, pos: 10.0, dur: 200.0, at: Some(now), lyrics: vec![(0.0, "we ride until the morning comes and then we ride again".into())], ..Default::default() };
        for m in ["fit", "turns", "shorten", "ticker", "pages", "whole"] { for ll in ["fit", "scroll", "wrap"] { for side in ["", "★ "] { for e in [j!({}), j!({"align": "spread", "pair": true, "squeeze": true}), j!({"effect": "neon", "underline": "wavy", "divider": "all", "space": "both", "bubble": "slim"})] {
            let mut v = e.clone(); v["long"] = j!(m); v["long_line"] = j!(ll); let mut s = set(v); s.normalize(); s.layout.l = side.into(); s.layout.top = side.trim().into();
            for k in [0, 5, 11] { let b = crate::x::everything(&s, &l, now + Duration::from_secs(k), false); assert!(!b.text.is_empty() && len(&b.text) <= LIMIT && b.text.lines().count() <= LINES); if e["bubble"] == "slim" && !note_now().contains("ubble") { assert!(b.text.ends_with('\u{1f}'), "{m} {ll}: {}", b.text); } if std::env::var_os("STYLE_SHOW").is_some() && k == 0 { println!("== {m} {ll} {side} {e}\n{}\n-- left: {:?}", b.text, b.dropped); } }
        } } } }
    }
    fn note_now() -> String { LEFT.lock().unwrap().as_ref().map(|x| x.1.clone()).unwrap_or_default() }
    fn long() -> Parts { parts(&[("status", "💬 Come say hi, we are all friends around here tonight"), ("heart", "♥ 84 bpm"), ("app", "Using Blender on the big screen"), ("music", "♪ A Very Long Song Title That Keeps Going by Neon Harbor\n♪ we ride until the morning comes"), ("time", "9:30 PM")]) }
    #[test] fn turns_take_turns() {
        let s = set(j!({"long": "turns"})); let v = long(); let mut seen = std::collections::BTreeSet::new();
        for i in 0..6 { let b = turns(&v, &s, (144, 9), i); assert!(fits(&b.text, (144, 9))); assert_eq!(b.parts.len() + b.dropped.len(), v.len()); seen.extend(b.parts.into_iter().map(|p| p.0)); } assert_eq!(seen.len(), 5);
        let b = turns(&parts(&[("a", &"word ".repeat(60)), ("b", "hi")]), &s, (100, 9), 0); assert!(len(&b.text) <= 100 && b.text.ends_with('…'));
    }
    #[test] fn shortens() {
        let s = set(j!({"long": "shorten"})); let b = shorten(long(), &s, (144, 9)); assert!(fits(&b.text, (144, 9))); assert_eq!(b.parts.len(), 5); assert!(b.dropped.is_empty()); assert!(!b.text.contains('💬') && b.text.contains('…') && b.text.contains("84 bpm\n") && b.text.ends_with("9:30 PM"), "{}", b.text);
        let b = shorten(parts(&[("a", "one\ntwo"), ("b", "three"), ("c", "four")]), &s, (144, 3)); assert_eq!(b.dropped, ["c"]);
    }
    #[test] fn ticker_goes_by() {
        let s = set(j!({"long": "ticker", "still": ["heart"], "hold_icons": true})); let mut seen = String::new(); let mut all = std::collections::BTreeSet::new();
        for i in 0..40 { let b = ticker(&long(), &s, (144, 9), i); assert!(fits(&b.text, (144, 9))); assert_eq!(b.text.lines().count(), 2); assert!(b.text.ends_with("♥ 84 bpm")); let l = b.text.lines().next().unwrap(); assert!(width(l) <= ROW + 1.0, "{l}"); all.insert(b.parts[0].0.clone()); seen += l; }
        for w in ["friends", "Blender", "Harbor", "morning", "9:30"] { assert!(seen.contains(w), "{w}: {seen}"); } assert_eq!(all.len(), 4); assert!(seen.contains("💬 Come"));
    }
    #[test] fn pages_turn() {
        let s = set(j!({"long": "pages", "count": true})); let b = pages(&long(), &s, (144, 9), 0); assert!(b.text.ends_with("/2)"), "{}", b.text); let b2 = pages(&long(), &s, (144, 9), 1); assert!(b2.text.contains("9:30 PM") && !b2.dropped.is_empty() && fits(&b2.text, (144, 9)));
        let one = parts(&[("a", &"word ".repeat(80))]); let mut n = 0; for i in 0..4 { let b = pages(&one, &s, (110, 4), i); assert!(fits(&b.text, (110, 4)) && b.text.ends_with(&format!("({}/4)", i + 1))); n += b.text.matches("word").count(); } assert_eq!(n, 80);
    }
    #[test] fn long_lines() {
        let c = cfg(j!({"long_line": "scroll", "hold_icons": true})); let l = "♪ A Very Long Song Title That Keeps Going by Neon Harbor"; let t: Vec<String> = (0..8).map(|i| scroll(l, &c, ROW, i)).collect(); assert!(t.iter().all(|x| x.starts_with("♪ ") && width(x) <= ROW)); assert_ne!(t[0], t[1]); assert!(t[0].starts_with("♪ A Very"));
        assert_eq!(scroll("short", &c, ROW, 5), "short"); assert!(wrap(l, ROW).iter().all(|x| width(x) <= ROW)); assert_eq!(wrap(l, ROW).join(" "), l); assert!(wrap(&"x".repeat(100), ROW).iter().all(|x| width(x) <= ROW)); assert_eq!(wrap(&"日".repeat(50), ROW).concat(), "日".repeat(50));
        assert!(wrap("🙂🙂", 0.5).concat() == "🙂🙂");
    }
    #[test] fn every_way_fits() {
        let l = Live::default(); let now = Instant::now(); let vs = [long(), parts(&[("status", &"🙂".repeat(300))]), parts(&[("status", &"line\n".repeat(30))]), parts(&[("a", "")]), parts(&[("a", &"日本".repeat(200)), ("b", "ok")])];
        for v in &vs { for m in ["turns", "shorten", "ticker", "pages", "whole", "fit"] { for ll in ["fit", "scroll", "wrap"] { for sep in ["\n", " | "] { for room in [(144, 9), (120, 6), (24, 1)] { for k in [0u64, 7, 40] { for y in ["", "★～～★"] {
            let mut s = set(j!({"long": m, "long_line": ll, "squeeze": k == 7, "count": true, "still": ["b"], "hold_icons": k == 40})); s.sep = sep.into(); s.layout.top = y.into(); s.layout.bot = y.into(); s.layout.l = if y.is_empty() { "" } else { "★ " }.into();
            let b = flow(v.clone(), &s, &l, now + Duration::from_secs(k), room); assert!(fits(&b.text, room), "{m} {ll} {room:?}: {}", b.text);
        } } } } } } }
        let s = set(j!({"long": "whole"})); let b = flow(long(), &s, &l, now, (144, 9)); assert!(b.text.starts_with("💬 Come") && b.text.ends_with('…') && len(&b.text) > 135); assert!(b.dropped.contains(&"time".to_string()));
    }
}
