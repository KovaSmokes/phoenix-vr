//! Whole looks for the chatbox, many of them moving. A look borrows the live values and leaves the person's own chatbox alone.
use crate::compose::{clip, len, Built, LIMIT, LINES};
use crate::engine::Shared;
use crate::lines::Ctx;
use crate::live::Media;
use crate::opts::{small, Opts};
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { /// Empty for the person's own chatbox.
    pub id: String, /// The one before, for Undo.
    pub was: String, /// For the looks that show a name.
    pub name: String, /// Who walks along the song.
    pub walker: String, pub words: String }
impl Default for Cfg { fn default() -> Self { Cfg { id: String::new(), was: String::new(), name: String::new(), walker: "🐈".into(), words: String::new() } } }
impl Cfg { pub fn fix(&mut self) {
    for (t, n) in [(&mut self.id, 24), (&mut self.was, 24), (&mut self.name, 24), (&mut self.walker, 16), (&mut self.words, 60)] { *t = clip(&t.replace(['\r', '\n'], ""), n); }
    for t in [&mut self.id, &mut self.was] { if !LOOKS.iter().any(|x| x.0 == *t) { t.clear(); } }
} }
/// Id, name, group, what it needs, and whether it moves.
const LOOKS: [(&str, &str, &str, &str, bool); 20] = [
    ("walk", "Song race", "Song", "music", true), ("fill", "Filling song", "Song", "music", true), ("songline", "Song on a line", "Song", "music", true), ("times", "Both times", "Song", "music", true), ("smallsong", "Small song", "Song", "music", false), ("strip", "Just the bar", "Song", "music", true),
    ("pixelheart", "Pixel heart", "Heart", "heart", true), ("pulse", "Tiny pulse", "Heart", "heart", true),
    ("tower", "Tower clock", "Clock", "", true), ("miniclock", "Smallest clock", "Clock", "", false),
    ("snow", "Snowfall", "Name", "name", true), ("keys", "Name in keys", "Name", "name", false), ("outline", "Outlined name", "Name", "name", false), ("upright", "Upright name", "Name", "name", false),
    ("thin", "One slim line", "Small", "", false), ("tworows", "Two small rows", "Small", "", false), ("facts", "Three facts", "Small", "", false), ("word", "Word on top", "Small", "status", false),
    ("derby", "Animal dash", "Fun", "", true), ("battery", "Battery bubble", "Fun", "battery", false),
];
/// How long one picture stays. A bit more than VRChat's limit between two messages, so none is skipped.
const STEP: Duration = Duration::from_millis(2000);
/// Which picture it is now, and when it began. Everything that moves is worked out for that moment, so a look changes once per picture.
fn step(now: Instant) -> (u64, Instant) {
    static FIRST: OnceLock<Instant> = OnceLock::new();
    let first = *FIRST.get_or_init(|| now); let n = (now.saturating_duration_since(first).as_millis() / STEP.as_millis()) as u64;
    (n, first + Duration::from_millis(n * STEP.as_millis() as u64))
}
#[derive(Clone, Default)]
struct Song { title: String, artist: String, /// Seconds in, and how long it is.
    at: Option<(f64, f64)> }
/// What a look can show right now.
#[derive(Clone, Default)]
struct Data { song: Option<Song>, bpm: Option<u16>, hour: String, min: String, half: &'static str, gear: Vec<(char, String, u8)>, low: f64, people: usize, message: String, name: String, walker: String, words: String, step: u64, /// How much smaller a song look has to be, 0 to 3.
    pinch: u8 }
fn tidy(t: &str) -> String { t.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).collect() }
/// The song that plays, from Spotify when that part is on, unless the person hides it.
fn song(c: &Ctx, o: &Opts, begin: Instant) -> Option<Song> {
    let (m, p) = (&c.l.media, &c.l.spot);
    let (same, secret) = (!p.title.is_empty() && p.title == m.title, o.b("sp_hide") || o.b("sp_ns"));
    let main = !m.title.is_empty() && (m.playing || o.b("m_paused")) && !(same && secret);
    let spot = !p.title.is_empty() && !secret && (p.playing || (o.b("sp_pa") && !o.b("sp_np")));
    let on = c.s.features.iter().any(|f| f.id == "spotify" && f.on);
    let x: &Media = if spot && (!main || (on && p.playing)) { p } else if main { m } else { return None };
    let (t, mut a) = crate::lines::clean_title(o, x, 2, o.b("m_tidy") && std::ptr::eq(x, m));
    if o.b("sp_na") && (same || std::ptr::eq(x, p)) { a.clear(); }
    let t = tidy(&t); if t.is_empty() { return None; }
    let gone = if x.playing { x.at.map(|a| begin.saturating_duration_since(a).as_secs_f64() - a.saturating_duration_since(begin).as_secs_f64()).unwrap_or(0.0) } else { 0.0 };
    let at = (x.dur > 1.0 && x.dur < 360_000.0 && x.pos.is_finite()).then(|| ((x.pos + gone).clamp(0.0, x.dur), x.dur));
    Some(Song { title: t, artist: tidy(&a), at })
}
fn data(c: &Ctx) -> Data {
    let o = Opts(&c.s.opts); let g = &c.s.x.looks; let (n, begin) = step(c.now);
    let (h, m, _) = crate::win::clock_in(o.s("t_zone")); let all = o.b("t_24");
    let r = &c.l.hr; let msgs = crate::lines::messages(c.s);
    Data {
        song: song(c, &o, begin),
        bpm: if o.b("h_only") || !r.fresh(c.now, o.n("h_gone")) { None } else { r.bpm(c.now, o.b("h_smooth"), o.n("h_fix")) },
        hour: if all { format!("{h:02}") } else { (if h % 12 == 0 { 12 } else { h % 12 }).to_string() }, min: format!("{m:02}"), half: if all { "" } else if h < 12 { " am" } else { " pm" },
        gear: c.l.gear.clone(), low: o.n("g_low"), people: if c.l.vrchat && !c.l.radar.world.is_empty() { c.l.radar.people.len() } else { 0 },
        message: if msgs.is_empty() { String::new() } else { tidy(&crate::talk::words(&msgs[c.l.cur % msgs.len()], c)) },
        name: tidy(&g.name), walker: { let w = tidy(&g.walker); if w.is_empty() { "🐈".into() } else { w } }, words: { let w = tidy(&g.words); if w.is_empty() { "right now".into() } else { w } }, step: n, pinch: 0,
    }
}
/// Something to look at in the list while the real thing is missing.
fn example(d: &Data) -> Data {
    let mut d = d.clone();
    if d.song.as_ref().map(|s| s.at.is_none()).unwrap_or(true) { d.song = Some(Song { title: "Your song".into(), artist: "The artist".into(), at: Some((90.0, 200.0)) }); }
    d.bpm = d.bpm.or(Some(80)); if d.name.is_empty() { d.name = "Your name".into(); } if d.message.is_empty() { d.message = "Your message".into(); }
    if d.gear.is_empty() { d.gear = vec![('h', "headset".into(), 80)]; }
    d
}
fn cells(k: f64, n: usize, on: &str, off: &str) -> String { let a = (k * n as f64).round() as usize; on.repeat(a.min(n)) + &off.repeat(n - a.min(n)) }
/// A line with something on it: 0 is all the way left, 1 all the way right.
fn along(k: f64, n: usize, before: &str, it: &str, after: &str) -> String { let i = ((k * n as f64) as usize).min(n - 1); before.repeat(i) + it + &after.repeat(n - 1 - i) }
fn mmss(t: f64) -> String { let t = t as u64; if t >= 3600 { format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60) } else { format!("{}:{:02}", t / 60, t % 60) } }
/// Big digits that VRChat draws wider than normal ones.
fn big(t: &str) -> String { t.chars().map(|c| if c.is_ascii_digit() { char::from_u32(c as u32 - 48 + 0xff10).unwrap_or(c) } else { c }).collect() }
fn mix(a: u64, b: u64) -> u64 { let x = (a.wrapping_mul(31).wrapping_add(b).wrapping_add(7)).wrapping_mul(0x9e37_79b9_7f4a_7c15); (x ^ (x >> 29)) >> 7 }
/// Three animals run for ten pictures, then the winner keeps the cup for three. Every round ends differently.
fn derby(step: u64) -> String {
    let (round, t) = (step / 14, (step % 14).min(10)); let first = mix(round, 1) % 3;
    ["🐇", "🐢", "🐕"].iter().enumerate().map(|(i, a)| {
        let i = i as u64; let goal = if i == first { 8 } else { 5 + mix(round, i + 2) % 3 };
        let at = if t == 0 { 0 } else { ((goal * t + mix(step, i) % 6) / 10).min(goal) } as usize;
        format!("{}{a}{}{}", "·".repeat(at), "·".repeat(8 - at), if t == 10 && i == first { "🏆" } else { "🏁" })
    }).collect::<Vec<_>>().join("\n")
}
/// "Artist - Song" that does not fit whole says the song, unless what follows only tells which version it is.
fn song_name(t: &str, n: usize) -> &str {
    if len(t) <= n { return t; }
    match t.split_once(" - ") { Some((a, b)) if !b.trim().is_empty() => { let low = b.to_lowercase(); if ["remaster", "live", "edit", "version", "remix", "mix", "acoustic", "single", "from "].iter().any(|w| low.contains(w)) { a.trim() } else { b.trim() } } _ => t }
}
/// Draws one look with names and titles cut to n letters. Nothing when it has nothing to show.
fn draw(id: &str, d: &Data, n: usize) -> Option<String> {
    let cut = |t: &str| clip(song_name(t, n), n);
    let title = || d.song.as_ref().map(|s| cut(&s.title)); let part = || d.song.as_ref().and_then(|s| s.at);
    let name = || if d.name.is_empty() { None } else { Some(cut(&d.name)) };
    let clock = format!("{}:{}{}", d.hour, d.min, d.half);
    let beat = d.step % 2 == 0; let bar = |n: usize| n - 2 * d.pinch.min(2) as usize;
    // Your headset, or whatever is closest to empty.
    let power = || d.gear.iter().find(|g| g.0 == 'h').or(d.gear.iter().min_by_key(|g| g.2));
    Some(match id {
        "walk" => { let (t, (p, l)) = (title()?, part()?); format!("{}🏁\n{t}", along(p / l, bar(8), "─", &d.walker, "─")) }
        "fill" => { let (t, (p, l)) = (title()?, part()?); let b = cells(p / l, bar(10), "█", "▒"); format!("{b}\n{t}\n{b}") }
        "songline" => { let (t, (p, l)) = (title()?, part()?); format!("♪ {t}\n{}", along(p / l, bar(12), "━", "●", "─")) }
        "times" => { let (t, (p, l)) = (title()?, part()?); let gap = if d.pinch > 2 { "" } else { " " }; format!("{t}\n{}{gap}{}{gap}-{}", mmss(p), along(p / l, bar(7), "━", "◆", "─"), mmss(l - p)) }
        "smallsong" => { let s = d.song.as_ref()?; if s.artist.is_empty() { format!("♪ {}", small(&cut(&s.title))) } else { format!("♪ {}\n{}", small(&cut(&s.title)), small(&cut(&s.artist))) } }
        "strip" => { let (p, l) = part()?; cells(p / l, bar(14), "■", "□") }
        "pixelheart" => { let h = if beat { "♥" } else { "♡" }; format!("▄█▄█▄\n▀███▀\n{h} {} {h}", d.bpm?) }
        "pulse" => format!("{} {}", if beat { "♥" } else { "♡" }, d.bpm?),
        "tower" => format!("▲\n{}\n{}\n{}\n▀▀▀▀", big(&d.hour), ["●·····", "··●···", "····●·", "··●···"][(d.step % 4) as usize], big(&d.min)),
        "miniclock" => small(&clock),
        "snow" => { let r = ["❄ · * · ❄", "· * ❄ · *", "* ❄ · * ·"]; format!("{}\n{}\n{}", r[(d.step % 3) as usize], name()?, r[((d.step + 2) % 3) as usize]) }
        "keys" => name()?.chars().map(|c| match c.to_ascii_uppercase() { u @ 'A'..='Z' => char::from_u32(0x1f130 + u as u32 - 65).unwrap_or(u).to_string(), '0'..='9' => big(&c.to_string()), _ => c.to_string() }).collect(),
        "outline" => { let t = name()?; let w = (len(&t) * 3 / 4).clamp(4, 16); format!("▛{}▜\n{t}\n▙{}▟", "▀".repeat(w), "▄".repeat(w)) }
        "upright" => { if d.name.is_empty() { return None; } stack(&d.name).join("\n") }
        "thin" => { let mut v = vec![clock]; if let Some(b) = d.bpm { v.push(format!("♥ {b}")); } if let Some(s) = &d.song { v.push(clip(&s.title, n.min(29usize.saturating_sub(len(&v.join(" · ")) + 3)))); } v.join(" · ") }
        "tworows" => {
            let mut v = vec![]; if let Some(t) = title() { v.push(format!("♪ {}", small(&t))); } if let Some(b) = d.bpm { v.push(format!("♥ {}", small(&b.to_string()))); } if d.people > 0 { v.push(small(&format!("{} here", d.people))); } if let Some(g) = power() { v.push(small(&format!("{} {}%", cut(&g.1), g.2))); }
            format!("{}\n{}", small(&clock), v.first()?)
        }
        "facts" => {
            let mut v = vec![format!("🕒 {clock}")]; if let Some(b) = d.bpm { v.push(format!("♥ {b}")); } if let Some(t) = title() { v.push(format!("♪ {t}")); } if d.people > 0 { v.push(format!("👥 {} here", d.people)); } if let Some(g) = power() { v.push(format!("🔋 {}%", g.2)); }
            if v.len() < 2 { return None; } v.truncate(3); v.join("\n")
        }
        "word" => { if d.message.is_empty() { return None; } format!("{}\n{}", small(&cut(&d.words)), clip(&d.message, n * 2)) }
        "derby" => derby(d.step),
        "battery" => {
            let g = power()?; let p = g.2.min(100);
            let rest: Vec<String> = d.gear.iter().filter(|x| !std::ptr::eq(*x, g)).take(3).map(|x| small(&format!("{} {}%", clip(&x.1, 10), x.2))).collect();
            format!("▐{}▌\n{}{} {p}%{}{}", cells(p as f64 / 100.0, 8, "█", "░"), if (p as f64) < d.low { "🪫 " } else { "" }, cut(&g.1), if rest.is_empty() { "" } else { "\n" }, rest.join(" "))
        }
        _ => return None,
    })
}
/// One letter under the other, nine at most. Marks and joined emoji stay with the letter they belong to.
fn stack(t: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![]; let mut join = false;
    for c in t.chars() {
        let glue = matches!(c as u32, 0x300..=0x36f | 0x20d0..=0x20ff | 0xfe00..=0xfe0f | 0x1f3fb..=0x1f3ff);
        if c == '\u{200d}' || glue || join { if let Some(l) = v.last_mut() { l.push(c); } join = c == '\u{200d}'; } else if !c.is_whitespace() { v.push(c.to_string()); }
    }
    v.truncate(LINES); v
}
/// The look as large as this much room allows, or nothing.
fn fitted(id: &str, d: &Data, room: (usize, usize)) -> Option<String> { CUTS.iter().filter_map(|n| draw(id, d, *n)).find(|t| !t.trim().is_empty() && len(t) <= room.0 && t.lines().count() <= room.1) }
/// What the frame and the text style leave over.
fn free(c: &Ctx) -> (usize, usize) { let (a, b) = (crate::frame::room(c.s), crate::style::room(c.s)); (LIMIT.saturating_sub(a.0 + b.0), LINES.saturating_sub(a.1 + b.1)) }
#[derive(Default)]
pub struct State { list: Value, note: &'static str }
/// "list": [{id, name, group, preview, needs, moves, ready}] where needs names a part ("music", "heart", "status", "battery"), or "name", or nothing.
/// "ready" is false while a look has nothing to show, and "note" says why the chosen one is not up.
pub fn json(t: &State, _: &Cfg) -> Value { j!({"list": if t.list.is_array() { t.list.clone() } else { j!([]) }, "note": t.note}) }
fn list(c: &Ctx) -> (Value, &'static str) {
    let (d, room) = (data(c), free(c)); let e = example(&d); let mut note = "";
    let v = LOOKS.iter().map(|(id, name, group, needs, moves)| {
        let real = fitted(id, &d, room); let ready = real.is_some();
        if !ready && c.s.x.looks.id == *id { note = if draw(id, &d, 8).is_some() { "There is no room left for it" } else { match *needs { "music" => "It shows once a song plays", "heart" => "It shows once there is a heart rate", "name" => "Type a name to use this look", "status" => "Write a message to use this look", "battery" => "Your own chatbox shows until SteamVR shares a battery level", _ => "Your own chatbox shows until there is more to tell" } }; }
        j!({"id": id, "name": name, "group": group, "preview": real.or_else(|| draw(id, &e, 18)).unwrap_or_default(), "needs": needs, "moves": moves, "ready": ready})
    }).collect::<Vec<_>>();
    (Value::Array(v), note)
}
/// The next look that has something to show, and after the last one the person's own chatbox.
fn after(c: &Ctx) -> &'static str {
    let (d, room) = (data(c), free(c)); let from = LOOKS.iter().position(|x| x.0 == c.s.x.looks.id).map(|i| i + 1).unwrap_or(0);
    LOOKS[from..].iter().find(|x| fitted(x.0, &d, room).is_some()).map(|x| x.0).unwrap_or("")
}
fn put(g: &mut Cfg, id: &str) { if g.id != id && (id.is_empty() || LOOKS.iter().any(|x| x.0 == id)) { g.was = std::mem::replace(&mut g.id, id.into()); } }
/// "wear" {id} (empty takes it off), "undo", "next".
pub fn command(sh: &Shared, what: &str, v: &Value) {
    match what {
        "wear" => { let id = v["id"].as_str().unwrap_or("").to_string(); crate::x::change(sh, |s| put(&mut s.x.looks, &id)); }
        "undo" => crate::x::change(sh, |s| { let g = &mut s.x.looks; std::mem::swap(&mut g.id, &mut g.was); }),
        "next" => { let id = { let l = sh.live.lock().unwrap(); let s = sh.settings.lock().unwrap(); after(&ctx(&s, &l)) }; crate::x::change(sh, |s| put(&mut s.x.looks, id)); }
        _ => return,
    }
    show(sh);
}
fn ctx<'a>(s: &'a crate::settings::Settings, l: &'a crate::live::Live) -> Ctx<'a> { Ctx { s, l, now: Instant::now(), vr: l.vr || s.force_vr, short: false, song: 0, tight: 0 } }
/// Draws the list for the window.
fn show(sh: &Shared) { let mut l = sh.live.lock().unwrap(); let (v, note) = { let s = sh.settings.lock().unwrap(); list(&ctx(&s, &l)) }; l.x.looks.list = v; l.x.looks.note = note; }
pub fn run(sh: Shared) { loop { show(&sh); std::thread::sleep(Duration::from_secs(1)); } }
/// The parts a look stands in for. Everything else in the chatbox stays, so a look never clears it.
fn covers(id: &str) -> &'static [&'static str] { match id { "walk" | "fill" | "songline" | "times" | "smallsong" | "strip" => &["music", "spotify"], "pixelheart" | "pulse" => &["heart"], "tower" | "miniclock" => &["time"], "word" => &["status"], "battery" => &["battery"], "thin" => &["time", "heart", "music", "spotify"], "tworows" | "facts" => &["time", "heart", "music", "spotify", "battery"], _ => &[] } }
/// Looks that stand in for the song line and nothing else.
fn sings(id: &str) -> bool { covers(id) == ["music", "spotify"] }
const CUTS: [usize; 4] = [24, 18, 12, 8];
/// Every size a song look comes in, largest first: letters for the title, and how much smaller the rest is.
const SIZES: [(usize, u8); 6] = [(24, 0), (18, 0), (12, 0), (12, 1), (12, 2), (8, 3)];
fn sized(id: &str, d: &Data, (n, pinch): (usize, u8)) -> Option<String> { draw(id, &Data { pinch, ..d.clone() }, n) }
/// The song look at the size the song line may have now. The title only gets really short when nothing else is left to shorten.
pub fn stand(c: &Ctx, pinch: u8) -> Option<String> { sized(&c.s.x.looks.id, &data(c), SIZES[if pinch > 0 { 2 + pinch.min(3) as usize } else { c.song.min(2) as usize }]) }
/// The chatbox with a look on it. A song look gets its room before the rest is fitted around it.
pub fn whole(s: &crate::settings::Settings, l: &crate::live::Live, now: Instant, vr: bool, free: (usize, usize), pin: impl Fn(Built) -> Built) -> Built {
    let c = Ctx { s, l, now, vr, short: false, song: 0, tight: 0 }; use crate::lines::Look; let plain = pin(crate::lines::everything_in(s, l, now, vr, free));
    // Only where the song line shows, and never at the price of another part.
    if sings(&s.x.looks.id) && plain.parts.iter().any(|p| p.0 == "music" || p.0 == "spotify") && stand(&c, 0).is_some() {
        // Room for the longest status that still leaves room for the look. One very long message must not hide it for all the others.
        let b = pin([false, true].into_iter().flat_map(|small| crate::lines::spares(s, l).into_iter().map(move |keep| Look { keep, small })).find_map(|k| crate::lines::built(s, l, now, vr, free, Some(k))).unwrap());
        if b.dropped.len() <= plain.dropped.len() { let b = wear(b, &c); if b.parts.iter().any(|p| p.0 == "look") { return b; } }
    }
    wear(plain, &c)
}
/// Puts the look where its part was. The rest of the chatbox stays as it is. Without what it needs, or without room, nothing changes.
pub fn wear(b: Built, c: &Ctx) -> Built {
    let id = c.s.x.looks.id.as_str(); if id.is_empty() { return b; } let (n, h) = free(c); let n = if b.close { n + crate::frame::gives(c.s) } else { n }; let mine = covers(id); let sep = c.s.sep.as_str();
    let rows = |t: &str| crate::compose::rows(t); let at = b.parts.iter().position(|p| mine.contains(&p.0.as_str()));
    // Takes the parts it covers out of the text, and leaves a mark where the first one was.
    // A song look that already has its room keeps the size it got there.
    let song = b.parts.iter().find(|p| sings(id) && matches!(p.0.as_str(), "music" | "spotify")).map(|p| p.1.clone()); let d = data(c); let ready = song.and_then(|t| SIZES.iter().filter_map(|k| sized(id, &d, *k)).find(|x| { let mut have = t.lines(); x.lines().all(|r| have.next().is_some_and(|h| h.contains(r))) }));
    const HERE: &str = "\u{0}"; let mut text = b.text.clone(); let mut lyric = String::new();
    for (i, p) in b.parts.iter().enumerate() { if !mine.contains(&p.0.as_str()) || p.1.is_empty() { continue; } let Some(k) = text.find(&p.1) else { return b }; if lyric.is_empty() && matches!(p.0.as_str(), "music" | "spotify") { lyric = p.1.lines().skip(ready.as_deref().map(rows).unwrap_or(1)).filter(|l| l.contains('♪')).collect::<Vec<_>>().join("\n"); }
        let (mut from, mut to) = (k, k + p.1.len()); if text[..from].ends_with(sep) { from -= sep.len(); } if text[to..].starts_with(sep) { to += sep.len(); } let mid = if Some(i) == at { format!("\n{HERE}\n") } else if from > 0 && to < text.len() { sep.to_string() } else { String::new() }; text.replace_range(from..to, &mid); }
    if at.is_none() { let pin = b.parts.first().filter(|p| p.0 == "pin").map(|p| p.1.len()); text = match pin { Some(k) if text.len() > k => format!("{}\n{HERE}{}", &text[..k], &text[k..]), Some(_) => format!("{text}\n{HERE}"), None if text.is_empty() => HERE.into(), None => format!("{HERE}\n{text}") }; }
    let text = text.trim_matches('\n').to_string(); let extra = if lyric.is_empty() { 0 } else { len(&lyric) + 1 }; let room = (n.saturating_sub(len(&text) - 1 + extra), h.saturating_sub(rows(&text) - 1 + if lyric.is_empty() { 0 } else { rows(&lyric) }));
    let Some(mut t) = ready.filter(|t| len(t) <= room.0 && rows(t) <= room.1).or_else(|| fitted(id, &d, room)) else { return b }; if !lyric.is_empty() { t = format!("{t}\n{lyric}"); }
    let mut parts: Vec<(String, String)> = vec![]; for (i, p) in b.parts.into_iter().enumerate() { if Some(i) == at { parts.push(("look".into(), t.clone())); } else if !mine.contains(&p.0.as_str()) { parts.push(p); } } if at.is_none() { let k = usize::from(parts.first().is_some_and(|p| p.0 == "pin")); parts.insert(k, ("look".into(), t.clone())); }
    Built { text: text.replace(HERE, &t), parts, dropped: b.dropped, close: b.close }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{live::Live, settings::Settings};
    fn full(now: Instant) -> Live {
        let mut l = Live::default(); l.vrchat = true; l.radar.world = "Night Rooftop".into(); l.hr.push(84, now, 20000); l.gear = vec![('h', "headset".into(), 82), ('c', "left".into(), 15), ('c', "right".into(), 60)];
        l.media = Media { title: "Night Drive".into(), artist: "Neon Harbor".into(), playing: true, pos: 83.0, dur: 225.0, at: Some(now), ..Default::default() }; l
    }
    fn with(id: &str) -> Settings { let mut s = Settings::default(); s.x.looks = Cfg { id: id.into(), name: "Kova".into(), words: "vibing".into(), ..Default::default() }; s.normalize(); assert_eq!(s.x.looks.id, id); s }
    fn at(s: &Settings, l: &Live, now: Instant) -> Built { crate::x::everything(s, l, now, false) }
    fn has(b: &Built) -> bool { b.parts.iter().any(|p| p.0 == "look") }
    fn soon() -> Instant { Instant::now() + Duration::from_secs(5000) }
    #[test] fn all_show_and_fit() {
        let now = soon();
        let hard = "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}".repeat(40);
        for x in LOOKS { for (t, g, n) in [("Night Drive", "headset", "Kova"), (&"W".repeat(300), &"tracker ".repeat(9), &"Q".repeat(24)), (&hard, "h", &hard), ("a\nb\r\n\t\u{0}c", "x\ny", "é e\u{301} 夜")] {
            let mut s = with(x.0); s.x.looks.name = n.into(); s.x.looks.words = n.repeat(3); s.normalize(); let mut l = full(now); l.media.title = t.into(); l.gear[0].1 = g.into();
            for k in 0..60 { let own = at(&with(""), &l, now + Duration::from_secs(k * 2)); let b = at(&s, &l, now + Duration::from_secs(k * 2)); l.hr.push(84, now + Duration::from_secs(k * 2), 20000); assert!(len(&b.text) <= LIMIT && b.text.lines().count() <= LINES); if t == "Night Drive" { assert!(has(&b), "{} {:?}", x.0, b.parts); assert!(["status", "time", "music"].iter().all(|p| covers(x.0).contains(p) || b.dropped.iter().any(|d| d == p) || !own.parts.iter().any(|q| q.0 == *p) || b.parts.iter().any(|q| q.0 == *p)), "{} cleared something: {:?}", x.0, b.parts); } }
            if t == "Night Drive" { println!("== {} ==\n{}", x.1, at(&s, &l, now).text); }
        } }
    }
    #[test] fn falls_back() {
        let now = soon(); let l = Live::default(); let own = at(&with(""), &l, now).text;
        for x in LOOKS { let mut s = with(x.0); s.x.looks.name.clear(); s.status.sets[0].messages.clear(); let mut plain = with(""); plain.status.sets[0].messages.clear(); let b = at(&s, &l, now); let shows = ["", "derby"].contains(&x.3) && !["tworows", "facts"].contains(&x.0); assert_eq!(has(&b), shows, "{}", x.0); if !shows { assert_eq!(b.text, at(&plain, &l, now).text); } }
        assert!(!own.is_empty()); let s = with("walk"); let mut l = full(now); l.media.dur = 0.0; assert!(!has(&at(&s, &l, now)));
        l = full(now); l.media.playing = false; assert!(!has(&at(&s, &l, now)));
        l = full(now); l.spot = l.media.clone(); let mut s = with("smallsong"); s.opts.insert("sp_hide".into(), true.into()); assert!(!has(&at(&s, &l, now)));
        s = with("pulse"); assert!(!has(&at(&s, &full(now), now + Duration::from_secs(400))));
    }
    /// Over two minutes, checked ten times a second, nothing changes sooner than one picture after the last change.
    #[test] fn slow_enough() {
        let now = soon(); step(now);
        for x in LOOKS.iter().filter(|x| x.4) {
            let (s, mut l) = (with(x.0), full(now)); let (mut was, mut last, mut seen) = (String::new(), None::<u64>, 0);
            for ms in (0..120_000u64).step_by(100) {
                let t = now + Duration::from_millis(ms); if ms % 1000 == 0 { l.hr.samples.clear(); l.hr.push(84, t, 20000); l.media.pos = 83.0 + ms as f64 / 1000.0; l.media.at = Some(t); }
                let b = at(&s, &l, t); let b = b.parts.iter().find(|p| p.0 == "look").unwrap().1.clone();
                if b != was { if let Some(p) = last { assert!(ms - p >= 1600, "{} changed after {}", x.0, ms - p); seen += 1; } if !was.is_empty() { last = Some(ms); } was = b; }
            }
            assert!(seen > 2, "{} never moves", x.0);
        }
    }
    #[test] fn race() {
        for r in 0..200u64 { let mut was = [0; 3]; for t in 0..14 { let d = derby(r * 14 + t); assert_eq!(d.matches('🏆').count(), usize::from(t >= 10)); for (i, l) in d.lines().enumerate() { let p = l.chars().take_while(|c| *c == '·').count(); assert!(p >= was[i] && l.matches('·').count() == 8); assert!(l.ends_with('🏁') == !(t >= 10 && p == 8)); was[i] = p; } } }
        let who: std::collections::HashSet<_> = (0..30).map(|r| derby(r * 14 + 12).lines().position(|l| l.ends_with('🏆'))).collect(); assert_eq!(who.len(), 3);
    }
    #[test] fn choices() {
        let mut g = Cfg::default(); put(&mut g, "walk"); put(&mut g, "nonsense"); put(&mut g, "snow"); put(&mut g, "snow"); assert_eq!((g.id.as_str(), g.was.as_str()), ("snow", "walk"));
        g.id = "gone".into(); g.fix(); assert_eq!(g.id, "");
        let now = Instant::now(); let l = full(now); let mut s = with(""); s.x.looks.name.clear(); let mut got = vec![];
        loop { let n = after(&ctx(&s, &l)); if n.is_empty() { break; } got.push(n); put(&mut s.x.looks, n); assert!(got.len() < 30); }
        assert_eq!(got.len(), 16); assert!(!got.contains(&"snow")); let s = with(""); let got = list(&ctx(&s, &Live::default())); assert_eq!(got.0.as_array().unwrap().len(), 20); assert!(got.0.as_array().unwrap().iter().all(|x| !x["preview"].as_str().unwrap().is_empty())); assert_eq!(list(&ctx(&with("walk"), &Live::default())).1, "It shows once a song plays");
    }
    #[test] fn commands() {
        let sh = Shared::new(Settings::default()); let id = || sh.settings.lock().unwrap().x.looks.id.clone();
        command(&sh, "wear", &j!({"id": "derby"})); assert_eq!(id(), "derby"); command(&sh, "undo", &j!({})); assert_eq!(id(), ""); command(&sh, "undo", &j!({})); assert_eq!(id(), "derby"); command(&sh, "wear", &j!({"id": 5})); assert_eq!(id(), ""); command(&sh, "next", &j!({})); assert_eq!(id(), "tower");
        assert_eq!(json(&sh.live.lock().unwrap().x.looks, &Cfg::default())["list"].as_array().unwrap().len(), 20);
    }
    #[test] fn pinned_line_stays() {
        let now = soon(); let (s, l) = (with("derby"), full(now)); let c = Ctx { s: &s, l: &l, now, vr: false, short: false, song: 0, tight: 0 }; let p = |a: &str, b: &str| (a.to_string(), b.to_string());
        let b = wear(Built { text: "hey\nrow".into(), parts: vec![p("pin", "hey"), p("time", "row")], dropped: vec![], close: false }, &c); assert!(b.text.starts_with("hey\n") && b.text.ends_with("row") && b.parts.len() == 3 && has(&b));
        let b = wear(Built { text: "row\nhey".into(), parts: vec![p("time", "row"), p("pin", "hey")], dropped: vec![], close: false }, &c); assert!(b.text.ends_with("\nhey"));
    }
    /// What went wrong for a tester: a song look has to change the song and nothing else.
    #[test] fn only_touches_its_own_part() {
        let now = soon(); let l = full(now); let p = |a: &str, b: &str| (a.to_string(), b.to_string()); let s = with("smallsong"); let c = Ctx { s: &s, l: &l, now, vr: false, short: false, song: 0, tight: 0 };
        let go = |sep: &str| { let parts = vec![p("status", "hey"), p("music", &format!("🎵 Night Drive{sep}♪ headlights")), p("time", "9:30")]; let mut s2 = s.clone(); s2.sep = sep.into(); let c = Ctx { s: &s2, ..c }; wear(Built { text: parts.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join(sep), parts, dropped: vec![], close: false }, &c).text };
        let t = go("\n"); let v: Vec<&str> = t.lines().collect(); assert_eq!((v[0], v[3], v[4], v.len()), ("hey", "♪ headlights", "9:30", 5), "{t}"); assert!(v[1].starts_with("♪ ")); let t = go(" | "); assert!(t.starts_with("hey\n♪ ") && t.ends_with("\n9:30"), "{t}");
        let b = wear(Built { text: "a\nb".into(), parts: vec![p("status", "a"), p("time", "b")], dropped: vec![], close: false }, &c); assert!(b.text.ends_with("a\nb") && has(&b));
    }
    /// From a recording: with the status changing, the title was cut, and the bar came and went.
    #[test] fn holds_still_while_messages_rotate() {
        let now = soon(); step(now); let all = ["Come Smoke with me~", "Just vibing~", "Good company only~", "Bong rips?"];
        for id in ["times", "songline", "walk", "fill"] { for (title, app) in [("Posted Up", "VRChat"), ("Posted Up", "Phoenix VR"), ("A Rather Long Song Name", "VRChat")] {
            let mut s = with(id); s.sep = "\n".into(); s.layout = crate::settings::Layout { top: "❃ · ❃ · ❃".into(), bot: "· ❃ · ❃ ·".into(), ..Default::default() }; s.status.sets[0].messages = all.iter().map(|x| x.to_string()).collect();
            let want = ["status", "app", "music", "pc", "date"]; s.features.retain(|f| want.contains(&f.id.as_str())); for w in want { if !s.features.iter().any(|f| f.id == w) { s.features.push(crate::settings::Feature { id: w.into(), ..Default::default() }); } } for f in s.features.iter_mut() { f.on = true; f.desk = true; f.hidden = false; f.tpl.clear(); } s.features.sort_by_key(|f| want.iter().position(|w| *w == f.id));
            for (k, v) in [("w_vrc", true), ("p_co", true), ("p_go", true), ("p_cpu", true), ("p_gpu", true), ("p_vram", true), ("p_ram", true), ("p_temp", false)] { s.opts.insert(k.into(), v.into()); }
            let mut l = full(now); l.app = app.into(); l.media.title = title.into(); l.media.dur = 101.0; l.media.pos = 53.0; let t = &mut l.stats; t.cpu = Some(30.0); t.gpu = Some(26); t.cpu_name = "Ryzen 5 3600X".into(); t.gpu_name = "GTX 1080 Ti".into(); t.vram = Some(3.2); t.ram = Some(15.8);
            let mut seen = vec![]; for k in 0..4 { l.cur = k; let b = at(&s, &l, now); if k == 0 || id == "times" { println!("== {id} {app} {k} {:?} ==\n{}", b.dropped, b.text); } seen.push((has(&b), b.dropped.clone(), b.parts.iter().filter(|p| p.0 != "status").cloned().collect::<Vec<_>>())); }
            assert!(seen.iter().all(|x| *x == seen[0]), "{id} {title} {app} changes with the status"); assert!(seen[0].0 && seen[0].1.is_empty(), "{id} {title} {app}: no look, or something is missing"); if title.len() < 12 { assert!(seen[0].2.iter().any(|p| p.0 == "look" && p.1.contains(title)), "{id} {app} cuts {title}"); }
        } }
    }
    /// From a recording of 1.9.5: one long message among the others hid the bar for all of them.
    #[test] fn one_long_message_does_not_hide_the_bar() {
        let now = soon(); step(now); let all = ["Come Smoke with me~", "Just vibing~", "Good company only~", "Bong rips?", "Dont Like My Avatar? TURN IT OFF THEN"];
        for give in [false, true] { for (app, title) in [("VRChat", "Gettin' It"), ("Phoenix VR", "Gettin' It"), ("VRChat", "A Rather Long Song Name")] { for lyrics in [false, true] {
            let mut s = with("times"); s.sep = "\n".into(); s.layout = crate::settings::Layout { top: "❃ · ❃ · ❃".into(), bot: "· ❃ · ❃ ·".into(), ..Default::default() }; s.status.sets[0].messages = all.iter().map(|x| x.to_string()).collect();
            let want = ["status", "app", "music", "pc", "counter"]; s.features.retain(|f| want.contains(&f.id.as_str())); for f in s.features.iter_mut() { f.on = true; f.desk = true; f.hidden = false; f.tpl.clear(); } s.features.sort_by_key(|f| want.iter().position(|w| *w == f.id)); assert_eq!(s.features.len(), 5);
            for (k, v) in [("w_vrc", true), ("p_co", true), ("p_go", true), ("p_cpu", true), ("p_gpu", true), ("p_vram", true), ("p_ram", true), ("p_temp", false), ("give", give)] { s.opts.insert(k.into(), v.into()); }
            s.x.talk.counters = vec![serde_json::from_value(j!({"name": "Bong rips today", "icon": "", "n": 0})).unwrap()];
            let mut l = full(now); l.app = app.into(); l.media.title = title.into(); l.media.dur = 181.0; l.media.pos = 53.0; if lyrics { l.media.lyrics = vec![(0.0, "I been riding round the city".into())]; } let t = &mut l.stats; t.cpu = Some(28.0); t.gpu = Some(17); t.cpu_name = "Ryzen 5 3600X".into(); t.gpu_name = "GTX 1080 Ti".into(); t.vram = Some(3.2); t.ram = Some(15.8);
            let mut seen = vec![]; for k in 0..5 { l.cur = k; let b = at(&s, &l, now); println!("== bar {app} give={give} lyrics={lyrics} {k} {:?} {} ==\n{}", b.dropped, len(&b.text), b.text); assert!(len(&b.text) <= LIMIT); seen.push((has(&b) && b.text.contains('◆'), b.dropped.clone(), b.parts.iter().filter(|p| p.0 != "status").cloned().collect::<Vec<_>>())); }
            // The long one keeps the bar too, unless that would cost another part.
            assert!(seen[..4].iter().all(|x| x.0) && (seen[4].0 || give && seen[4].1.is_empty()), "{app} {title} give={give} lyrics={lyrics}: no bar {:?}", seen.iter().map(|x| x.0).collect::<Vec<_>>()); assert!(seen[..4].iter().all(|x| *x == seen[0] && x.1.is_empty()), "{app} {title} give={give} lyrics={lyrics}: changes or drops"); assert!(seen[4].1.len() <= 1);
        } } }
    }
    /// From a recording of 1.9.6: the title was cut to the artist, while the frame kept all its gaps.
    #[test] fn song_name_shows_inside_a_frame() {
        let now = soon(); step(now); let all = ["Come Smoke with me~", "Just vibing~", "Good company only~", "Bong rips?", "Rest in peace grandma...", "Dont Like My Avatar? TURN IT OFF THEN"];
        for title in ["TSE Vic - Posted Up", "Gettin' It"] {
            let mut s = with("times"); s.sep = "\n".into(); s.x.frame.id = "sparkle".into(); s.status.sets[0].messages = all.iter().map(|x| x.to_string()).collect(); assert_eq!(crate::frame::gives(&s), 8);
            let want = ["status", "app", "music", "pc", "counter"]; s.features.retain(|f| want.contains(&f.id.as_str())); for f in s.features.iter_mut() { f.on = true; f.desk = true; f.hidden = false; f.tpl.clear(); } s.features.sort_by_key(|f| want.iter().position(|w| *w == f.id));
            for (k, v) in [("w_vrc", true), ("p_co", true), ("p_go", true), ("p_cpu", true), ("p_gpu", true), ("p_vram", true), ("p_ram", true), ("p_temp", false)] { s.opts.insert(k.into(), v.into()); }
            s.x.talk.counters = vec![serde_json::from_value(j!({"name": "Bong rips today", "icon": "", "n": 0})).unwrap()];
            let mut l = full(now); l.app = "VRChat".into(); l.media.title = title.into(); l.media.artist = "Some Channel".into(); l.media.dur = 82.0; l.media.pos = 41.0; let t = &mut l.stats; t.cpu = Some(28.0); t.gpu = Some(17); t.cpu_name = "Ryzen 5 3600X".into(); t.gpu_name = "GTX 1080 Ti".into(); t.vram = Some(3.2); t.ram = Some(15.8);
            let mut seen = vec![]; for k in 0..all.len() { l.cur = k; let b = at(&s, &l, now); println!("== frame {k} {:?} {} ==\n{}", b.dropped, len(&b.text), b.text); assert!(len(&b.text) <= LIMIT && b.dropped.is_empty() && b.text.contains('✨') && b.text.contains('◆') && b.text.contains("Bong rips today")); assert!(b.text.contains(title.rsplit(" - ").next().unwrap()), "{}", b.text); seen.push(b.parts.into_iter().filter(|p| p.0 != "status").collect::<Vec<_>>()); }
            assert!(seen[..4].iter().all(|x| *x == seen[0]), "changes with the status");
        }
        assert_eq!(song_name("Night Drive - Remastered 2011", 12), "Night Drive"); assert_eq!(song_name("Artist - Song", 24), "Artist - Song"); assert_eq!(crate::frame::close("My Club"), "My Club");
    }
    /// Every symbol the looks bring along is one VRChat has a picture for.
    #[test] fn vrchat_draws_them() {
        let n: Vec<u32> = include_str!("../ui/glyphs.js").split('"').nth(1).unwrap().split(',').map(|x| u32::from_str_radix(x, 36).unwrap()).collect(); let (mut at, mut r) = (0, vec![]);
        for p in n.chunks(2) { let a = at + p[0]; at = a + p[1]; r.push(a..=at); }
        let now = soon(); let l = full(now); let ok = |c: char| c.is_ascii() || r.iter().any(|x| x.contains(&(c as u32))); assert!(!ok('\u{2745}'));
        for x in LOOKS { let mut s = with(x.0); s.x.looks.name = "Ko 42".into(); for k in 0..30 { let mut d = data(&ctx(&s, &l)); d.step = k; if k > 14 { d.low = 100.0; } for c in draw(x.0, &d, 24).unwrap().chars() { assert!(ok(c), "{} has {c}", x.0); } } }
    }
}
