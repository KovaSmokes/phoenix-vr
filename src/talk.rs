//! What people write themselves: times and weights per message, a pinned line, counters, a countdown, quick phrases and little games.
use crate::compose::{clip, len, Built, LIMIT, LINES};
use crate::engine::Shared;
use crate::lines::Ctx;
use crate::live::Live;
use crate::opts::Opts;
use crate::settings::Settings;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
#[path = "asks.rs"] mod asks;
#[derive(Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Extra { /// Seconds this message stays, 0 for the usual time.
    pub secs: u32, /// How often it comes up when shuffled, 0 or 1 to 5.
    pub weight: u8 }
#[derive(Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Counter { pub id: String, pub name: String, pub icon: String, pub n: i64 }
#[derive(Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Phrase { pub id: String, pub text: String, pub group: String }
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { /// {time}, {song}, {bpm} and so on work inside any message.
    pub tokens: bool, /// By the message itself.
    pub extra: BTreeMap<String, Extra>, pub pin_on: bool, pub pin: String, /// top, bottom
    pub pin_at: String, pub counters: Vec<Counter>, pub phrases: Vec<Phrase>, pub favs: Vec<String>, pub say_secs: u32, pub game_secs: u32, /// 2026-12-31T23:59, local time.
    pub until: String, pub until_name: String, pub until_done: String, pub yearly: bool, /// day-month, month-day, iso, long
    pub date: String, pub weekday: bool, /// The dots over your head while you type here.
    pub dots: bool }
impl Default for Cfg { fn default() -> Self { let p = |i: &str, t: &str| Phrase { id: i.into(), text: t.into(), group: String::new() }; Cfg { tokens: true, extra: BTreeMap::new(), pin_on: false, pin: String::new(), pin_at: "top".into(), counters: vec![], phrases: vec![p("1", "brb"), p("2", "one sec"), p("3", "love this song"), p("4", "gn ♥")], favs: vec![], say_secs: 30, game_secs: 12, until: String::new(), until_name: String::new(), until_done: "now!".into(), yearly: false, date: "month-day".into(), weekday: true, dots: false } } }
impl Cfg { pub fn fix(&mut self) {
    let cut = |t: &mut String, n: usize| *t = crate::compose::clip(&t.replace(['\r', '\n'], " "), n);
    cut(&mut self.pin, 60); if !["top", "bottom"].contains(&self.pin_at.as_str()) { self.pin_at = "top".into(); } if !["month-day", "day-month", "iso", "long"].contains(&self.date.as_str()) { self.date = "month-day".into(); }
    self.say_secs = self.say_secs.clamp(3, 600); self.game_secs = self.game_secs.clamp(3, 60); cut(&mut self.until, 20); cut(&mut self.until_name, 40); cut(&mut self.until_done, 40);
    self.counters.truncate(12); for c in &mut self.counters { cut(&mut c.id, 24); cut(&mut c.name, 24); cut(&mut c.icon, 12); c.n = c.n.clamp(-999_999, 999_999); }
    self.phrases.truncate(60); for p in &mut self.phrases { cut(&mut p.id, 24); cut(&mut p.text, 144); cut(&mut p.group, 24); } self.favs.truncate(60); for f in &mut self.favs { cut(f, 144); }
    while self.extra.len() > 500 { self.extra.pop_first(); } for e in self.extra.values_mut() { e.secs = if e.secs == 0 { 0 } else { e.secs.clamp(2, 3600) }; e.weight = e.weight.min(5); }
} }
#[derive(Default)]
pub struct State { /// The last things that were sent, newest first. Only kept while the program runs.
    pub sent: Vec<String>, tokens: Vec<(String, String)>, /// Whether somebody else is in the room to pick.
    company: bool, /// What a game shows next, as long as its first part is still up.
    later: Option<Later>, /// When somebody last typed, and whether VRChat was told to show the dots.
    typing: Option<Instant>, dots: bool, /// Questions that already came up, by game.
    seen: BTreeMap<&'static str, Vec<usize>> }
struct Later { at: Instant, after: String, text: String, secs: f64 }
const GAMES: [(&str, &str); 11] = [("ball", "Magic answer"), ("d6", "Roll a die"), ("2d6", "Roll two dice"), ("d20", "Roll a d20"), ("coin", "Flip a coin"), ("rather", "Would you rather"), ("truth", "Truth"), ("dare", "Dare"), ("trivia", "Trivia"), ("rps", "Rock, paper, scissors"), ("pick", "Pick somebody here")];
/// "sent": recent messages; "games": [{id, name}]; "tokens": [{key, now}] with each value as it is right now.
pub fn json(t: &State, _: &Cfg) -> Value { j!({"sent": t.sent, "games": GAMES.iter().filter(|g| g.0 != "pick" || t.company).map(|g| j!({"id": g.0, "name": g.1})).collect::<Vec<_>>(), "tokens": t.tokens.iter().map(|x| j!({"key": x.0, "now": x.1})).collect::<Vec<_>>()}) }
/// "say" {text} for say_secs with values filled in, "phrase" {id}, "game" {id}, "count" {id, by} (by 0 starts over), "typing" {on}.
pub fn command(sh: &Shared, what: &str, v: &Value) {
    let id = v["id"].as_str().unwrap_or("");
    match what {
        "say" | "phrase" => {
            let (text, secs) = { let s = sh.settings.lock().unwrap(); let t = &s.x.talk; (if what == "say" { v["text"].as_str().unwrap_or("").to_string() } else { t.phrases.iter().find(|p| p.id == id).map(|p| p.text.clone()).unwrap_or_default() }, t.say_secs) };
            let text = clip(text.trim(), LIMIT); if text.is_empty() { return; }
            crate::x::show(sh, &text, secs as f64, false); typed(&mut sh.live.lock().unwrap().x.talk, &text);
        }
        "game" => play(sh, id),
        "count" => { let by = v["by"].as_i64().unwrap_or(1); if sh.settings.lock().unwrap().x.talk.counters.iter().any(|c| c.id == id) { crate::x::change(sh, |s| for c in s.x.talk.counters.iter_mut().filter(|c| c.id == id) { c.n = if by == 0 { 0 } else { c.n.saturating_add(by) }; }); } }
        "typing" => { let on = v["on"] == true && sh.settings.lock().unwrap().x.talk.dots; sh.live.lock().unwrap().x.talk.typing = on.then(Instant::now); }
        _ => {}
    }
}
/// Remembers something the person sent themselves, and stops the typing dots.
pub fn typed(t: &mut State, text: &str) { let x = text.trim(); if x.is_empty() { return; } t.typing = None; t.sent.retain(|y| y != x); t.sent.insert(0, x.into()); t.sent.truncate(20); }
const DOTS: Duration = Duration::from_secs(10);
pub fn run(sh: Shared) {
    let mut turn = 0u32;
    loop {
        std::thread::sleep(Duration::from_millis(250));
        let now = Instant::now();
        let dots = {
            let mut l = sh.live.lock().unwrap(); let sending = sh.settings.lock().unwrap().sending;
            if turn % 4 == 0 { let got = { let s = sh.settings.lock().unwrap(); all(&Ctx { s: &s, l: &l, now, vr: l.vr || s.force_vr, short: false, song: 0, tight: 0 }) }; let c = !others(&l).is_empty(); l.x.talk.tokens = got; l.x.talk.company = c; }
            follow(&mut l, now);
            let t = &mut l.x.talk; let want = t.typing.map(|a| now.duration_since(a) < DOTS).unwrap_or(false) && sending;
            if want != t.dots { t.dots = want; Some(want) } else { None }
        };
        if let Some(on) = dots { let (h, p) = { let s = sh.settings.lock().unwrap(); (s.osc_host.clone(), s.osc_port) }; sh.osc.send(&h, p, "/chatbox/typing", &[crate::osc::Arg::Bool(on)]); }
        turn = turn.wrapping_add(1);
    }
}
/// The second half of a game: the answer to a question. Not when something else was said in between.
fn follow(l: &mut Live, now: Instant) {
    let Some(n) = &l.x.talk.later else { return };
    if l.say.is_some() || l.x.show.as_ref().map(|x| x.text != n.after).unwrap_or(true) { l.x.talk.later = None; return; }
    if now >= n.at { let n = l.x.talk.later.take().unwrap(); l.x.show = Some(crate::x::Show { text: n.text, at: now, secs: n.secs, raw: false }); }
}
fn roll(n: usize) -> usize { rand::random_range(0..n.max(1)) }
/// One that did not come up yet. After the last one they all start over, but never with the same one twice in a row.
fn fresh(seen: &mut BTreeMap<&'static str, Vec<usize>>, k: &'static str, n: usize) -> usize {
    let v = seen.entry(k).or_default(); if v.len() >= n { let last = v.pop(); v.clear(); v.extend(last.filter(|_| n > 1)); }
    let left: Vec<usize> = (0..n).filter(|i| !v.contains(i)).collect(); let i = left.get(roll(left.len())).copied().unwrap_or(0); v.push(i); i
}
/// Everybody else VRChat's log names in this room. Nobody until it is known which name is the person's own.
fn others(l: &Live) -> Vec<&String> { let me = l.radar.me(); if !l.vrchat || me.is_empty() { return vec![]; } let mut v: Vec<&String> = l.radar.people.iter().filter(|p| *p != me && !p.trim().is_empty()).collect(); v.sort(); v }
/// What a game says: first, and for some a second part and how long to wait for it.
fn game(l: &mut Live, id: &str, secs: u32) -> Option<(String, Option<(String, u32)>)> {
    let one = |t: String| Some((t, None));
    if id == "pick" { let n = { let o = others(l); if o.is_empty() { return None; } plain(o[roll(o.len())], 40) }; return one(format!("👉 I pick {n}")); }
    let seen = &mut l.x.talk.seen;
    match id {
        "ball" => one(format!("🔮 {}", asks::ANSWERS[fresh(seen, "ball", asks::ANSWERS.len())])),
        "d6" => one(format!("🎲 Rolled a {}", roll(6) + 1)),
        "2d6" => { let (a, b) = (roll(6) + 1, roll(6) + 1); one(format!("🎲 {a} and {b}, that makes {}", a + b)) }
        "d20" => { let n = roll(20) + 1; one(format!("🎲 d20: {n}{}", match n { 20 => " 🎉", 1 => ", oh no", _ => "" })) }
        "coin" => one(format!("🪙 {}", ["Heads", "Tails"][roll(2)])),
        "rather" => one(format!("🤔 Would you rather {}?", asks::RATHER[fresh(seen, "rather", asks::RATHER.len())])),
        "truth" => one(format!("💬 Truth: {}", asks::TRUTHS[fresh(seen, "truth", asks::TRUTHS.len())])),
        "dare" => one(format!("🔥 Dare: {}", asks::DARES[fresh(seen, "dare", asks::DARES.len())])),
        "trivia" => { let q = asks::TRIVIA[fresh(seen, "trivia", asks::TRIVIA.len())]; Some((format!("❓ {}", q.0), Some((format!("💡 {}", q.1), secs)))) }
        "rps" => Some(("✊ Rock, paper, scissors…".into(), Some((["✊ Rock!", "✋ Paper!", "✌ Scissors!"][roll(3)].into(), 3)))),
        _ => None,
    }
}
fn play(sh: &Shared, id: &str) {
    let secs = sh.settings.lock().unwrap().x.talk.game_secs; let now = Instant::now();
    let mut l = sh.live.lock().unwrap(); let Some((a, b)) = game(&mut l, id, secs) else { return };
    // The first part stays a little longer than needed, so there is no gap before the second one.
    let wait = b.as_ref().map(|b| b.1); l.say = None; l.x.show = Some(crate::x::Show { text: a.clone(), at: now, secs: wait.map(|w| w + 3).unwrap_or(secs) as f64, raw: false });
    l.x.talk.later = b.map(|(text, w)| Later { at: now + Duration::from_secs(w as u64), after: a, text, secs: secs as f64 });
}
/// Text from outside, made safe to put in a message: one line, not too long, and no braces to fill in.
fn plain(t: &str, n: usize) -> String { clip(t.replace(|c: char| c.is_control(), " ").replace('{', "(").replace('}', ")").trim(), n) }
const TOKENS: [&str; 17] = ["time", "date", "song", "artist", "weather", "bpm", "world", "here", "name", "moon", "uptime", "battery", "volume", "posture", "system", "countdown", "count:"];
fn all(c: &Ctx) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = TOKENS.iter().filter(|k| **k != "count:").map(|k| (k.to_string(), value(k, c).flatten().unwrap_or_default())).collect();
    v.extend(c.s.x.talk.counters.iter().filter(|x| !x.name.trim().is_empty()).map(|x| (format!("count:{}", x.name.trim()), x.n.to_string()))); v
}
/// Nothing for a word that means nothing, Some(None) for one that has nothing to say right now.
fn value(k: &str, c: &Ctx) -> Option<Option<String>> {
    let (o, l, k) = (Opts(&c.s.opts), c.l, k.trim().to_lowercase());
    if let Some(n) = k.strip_prefix("count:") { let n = n.trim(); return if n.is_empty() { None } else { c.s.x.talk.counters.iter().find(|x| x.name.trim().to_lowercase() == n).map(|x| Some(x.n.to_string())) }; }
    let of = |id: &str, k: &str| crate::lines::values(id, c).remove(k);
    let pct = |w: &str, x: Option<f64>| x.map(|x| format!("{w} {x:.0}%"));
    let v = match k.as_str() {
        "time" => of("time", "time"), "date" => Some(date(&c.s.x.talk, now())),
        "song" => song(c, &o).0, "artist" => song(c, &o).1,
        "weather" => of("weather", "temp").map(|t| format!("{} {t}", of("weather", "icon").unwrap_or_default())),
        "bpm" => if l.hr.fresh(c.now, o.n("h_gone")) { l.hr.bpm(c.now, o.b("h_smooth"), o.n("h_fix")).map(|b| b.to_string()) } else { None },
        "world" => of("world", "world"), "here" => of("world", "people"),
        "name" => Some(if c.s.x.looks.name.trim().is_empty() { l.radar.me().to_string() } else { c.s.x.looks.name.clone() }),
        "moon" => Some(moon(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)).into()),
        "uptime" => Some(online(l.tick)),
        "battery" => l.gear.iter().find(|g| g.0 == 'h').or_else(|| l.gear.iter().min_by_key(|g| g.2)).map(|g| format!("{}%", g.2)),
        "volume" => volume(c), "posture" => posture(c),
        "system" => { let t = [pct("CPU", l.stats.cpu.map(|x| x as f64)), pct("GPU", l.stats.gpu.map(|x| x as f64)), l.warm.map(|t| crate::lines::deg(t, o.s("g_unit")))].into_iter().flatten().collect::<Vec<_>>().join(" "); Some(t) }
        "countdown" => until(&c.s.x.talk, now()).map(|x| if x > 0 { left(x) } else { c.s.x.talk.until_done.clone() }),
        _ => return None,
    };
    Some(v.map(|t| plain(&t, 60)).filter(|t| !t.is_empty()))
}
/// From the areas that measure these. Nothing until they have something to say.
fn volume(c: &Ctx) -> Option<String> { crate::tunes::line("volume", c) }
fn posture(c: &Ctx) -> Option<String> { crate::pose::line("posture", c) }
/// The song that is playing, and who it is by. What was marked private for Spotify stays private here too.
fn song(c: &Ctx, o: &Opts) -> (Option<String>, Option<String>) {
    let (p, m) = (&c.l.spot, &c.l.media); let some = |on: bool, t: String| if on && !t.is_empty() { Some(t) } else { None };
    if p.playing && !p.title.is_empty() {
        let (hide, same) = (o.b("sp_hide"), m.title == p.title);
        if o.s("sp_both") != "Media player only" && !hide || same { let (t, a) = crate::lines::clean_title(o, p, 0, false); return (some(!hide && !o.b("sp_ns"), t), some(!hide && !o.b("sp_na"), a)); }
    }
    if !m.playing || m.title.is_empty() { return (None, None); }
    let (t, a) = crate::lines::clean_title(o, m, 0, o.b("m_tidy")); (some(true, t), some(true, a))
}
/// Whether a message from before these words existed has one in it. It was typed to show up just like that.
pub fn old_words(s: &Settings) -> bool {
    let has = |t: &String| t.split('{').skip(1).filter_map(|x| x.split_once('}')).any(|x| TOKENS.contains(&x.0.trim().to_lowercase().as_str()));
    s.status.sets.iter().flat_map(|x| &x.messages).chain(&s.away.messages).chain([&s.away.msg]).chain(s.says.iter().map(|x| &x.text)).any(has)
}
/// Fills the values into a person's own message. Words in braces that mean nothing stay as they were typed.
pub fn words(t: &str, c: &Ctx) -> String {
    if !c.s.x.talk.tokens || !t.contains('{') { return t.to_string(); }
    let (mut out, mut rest, mut hit) = (String::new(), t, false);
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]); rest = &rest[i + 1..];
        let got = rest.find('}').and_then(|j| value(&rest[..j], c).map(|v| (j, v)));
        match got {
            Some((j, Some(v))) => { hit = true; out.push_str(&v); rest = &rest[j + 1..]; }
            // Nothing to say: the space next to it goes too.
            Some((j, None)) => { hit = true; rest = &rest[j + 1..]; if out.is_empty() || out.ends_with([' ', '\n']) { rest = rest.trim_start_matches(' '); } if rest.trim_start_matches(' ').is_empty() || rest.starts_with('\n') { out.truncate(out.trim_end_matches(' ').len()); } }
            None => out.push('{'),
        }
    }
    out.push_str(rest);
    if hit { clip(&out, LIMIT) } else { t.to_string() }
}
/// Something said for a moment, with its values filled in. Nothing when no value has anything to say.
pub fn filled(mut x: crate::x::Show, s: &Settings, l: &Live, now: Instant, vr: bool) -> Option<crate::x::Show> { if !x.raw { x.text = say(&x.text, s, l, now, vr); } if x.text.trim().is_empty() { None } else { Some(x) } }
pub fn say(t: &str, s: &Settings, l: &Live, now: Instant, vr: bool) -> String { words(t, &Ctx { s, l, now, vr, short: false, song: 0, tight: 0 }) }
/// Whether any of the person's own messages asks for this value.
pub fn uses(s: &Settings, k: &str) -> bool {
    let (t, k) = (&s.x.talk, format!("{{{k}}}")); if !t.tokens { return false; }
    let has = |x: &String| x.to_lowercase().contains(&k);
    crate::lines::messages(s).iter().any(has) || has(&s.away.msg) || (t.pin_on && has(&t.pin)) || t.phrases.iter().any(|p| has(&p.text))
}
/// How long the current message stays. Nothing for the usual time.
pub fn secs(s: &Settings, m: &str) -> Option<u32> { s.x.talk.extra.get(m).map(|e| e.secs).filter(|n| *n > 0) }
/// The next message when they are shuffled by weight. Nothing for the usual way.
pub fn next(s: &Settings, m: &[String], now: usize) -> Option<usize> {
    let w: Vec<usize> = m.iter().map(|x| s.x.talk.extra.get(x).map(|e| e.weight).unwrap_or(0) as usize).collect();
    if m.len() < 2 || w.iter().all(|x| *x == 0) || !Opts(&s.opts).b("s_rand") { return None; }
    Some(heavy(&w, now % m.len(), rand::random_range(0..usize::MAX)))
}
/// Never the same one twice. No weight counts as the usual one time in the hat.
fn heavy(w: &[usize], now: usize, r: usize) -> usize {
    let all: Vec<(usize, usize)> = w.iter().enumerate().filter(|x| x.0 != now).map(|(i, x)| (i, (*x).max(1))).collect();
    let mut r = r % all.iter().map(|x| x.1).sum::<usize>().max(1);
    for (i, x) in &all { if r < *x { return *i; } r -= x; } now
}
/// date, countdown, uptime, counter, and the three empty lines.
pub fn line(id: &str, c: &Ctx) -> Option<String> {
    let (t, o) = (&c.s.x.talk, Opts(&c.s.opts));
    let icon = |i: &str, t: String| if i.trim().is_empty() || matches!(c.tight, 3..=5) { t } else { format!("{} {t}", i.trim()) };
    match id {
        "date" => Some(icon("📅", date(t, now()))),
        "uptime" => Some(icon("⏱", format!("{} {}", o.l("online"), online(c.l.tick)))),
        "countdown" => { let (x, n) = (until(t, now())?, t.until_name.trim()); if x > 0 { return Some(icon("⏳", if n.is_empty() { format!("{} {}", left(x), o.l("to go")) } else { format!("{n} {} {}", o.l("in"), left(x)) })); }
            let d = format!("{n} {}", t.until_done.trim()); if d.trim().is_empty() { None } else { Some(icon("🎉", d.trim().into())) } }
        "counter" => counters(t, c.l.tick),
        // With everything in one row there are no lines to leave empty.
        "blank" | "blank2" | "blank3" => (c.s.sep == "\n").then(String::new),
        _ => None,
    }
}
/// Every counter with a name. When there are too many for one line they take turns.
fn counters(t: &Cfg, tick: u64) -> Option<String> {
    let mut rows: Vec<String> = vec![];
    for x in t.counters.iter().filter(|x| !x.name.trim().is_empty()) {
        let one = format!("{} {} {}", x.icon.trim(), x.name.trim(), x.n).trim().to_string();
        match rows.last_mut() { Some(r) if len(r) + 3 + len(&one) <= 48 => { r.push_str(" ¦ "); r.push_str(&one); } _ => rows.push(one) }
    }
    if rows.is_empty() { None } else { let i = (tick / 6) as usize % rows.len(); Some(rows.swap_remove(i)) }
}
fn pinned(s: &Settings, l: &Live, now: Instant) -> Option<String> { let t = &s.x.talk; if !t.pin_on || t.pin.trim().is_empty() { return None; } let p = clip(say(&t.pin, s, l, now, l.vr || s.force_vr).trim(), 60); if p.is_empty() { None } else { Some(p) } }
/// Letters and lines the pinned line needs.
pub fn room(s: &Settings, l: &Live, now: Instant) -> (usize, usize) { pinned(s, l, now).map(|p| (len(&p) + 1, 1)).unwrap_or((0, 0)) }
pub fn pin(mut b: Built, s: &Settings, l: &Live, now: Instant) -> Built {
    // Empty lines with nothing between them are nothing.
    let deco = |i: &str| i == "top" || i == "bot" || i.starts_with("blank");
    if b.parts.iter().any(|p| p.0.starts_with("blank")) && b.parts.iter().all(|p| deco(&p.0) && (!p.0.starts_with("blank") || p.1.trim().is_empty())) { b.text.clear(); b.parts.clear(); }
    let Some(p) = pinned(s, l, now) else { return b };
    let (most, rows) = (LIMIT - len(&p) - 1, LINES - 1);
    if len(&b.text) > most || crate::compose::rows(&b.text) > rows {
        b.text = clip(&b.text.lines().take(rows).collect::<Vec<_>>().join("\n"), most);
        // Only one part left: it was cut. Otherwise say which ones are gone.
        if let [x] = &mut b.parts[..] { x.1 = b.text.clone(); } else { let (keep, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut b.parts).into_iter().partition(|x| b.text.contains(&x.1)); b.parts = keep; b.dropped.extend(gone.into_iter().map(|x| x.0).filter(|i| !deco(i))); }
    }
    let low = s.x.talk.pin_at == "bottom"; b.text = if b.text.is_empty() { p.clone() } else if low { format!("{}\n{p}", b.text) } else { format!("{p}\n{}", b.text) };
    let at = if low { b.parts.len() } else { 0 }; b.parts.insert(at, ("pin".into(), p)); b
}
// Dates. Everything here counts seconds since 1970 by the clock on the wall.
fn now() -> i64 { read(&crate::win::stamp()).unwrap_or_else(|| { let (h, m, _) = crate::win::clock_in(""); crate::win::day() * 86400 + h as i64 * 3600 + m as i64 * 60 }) }
fn leap(y: i64) -> bool { y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) }
fn month(y: i64, m: i64) -> i64 { match m { 2 => if leap(y) { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 } }
fn days(y: i64, m: i64, d: i64) -> i64 { let y = if m <= 2 { y - 1 } else { y }; let era = y.div_euclid(400); let yoe = y - era * 400; let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1; era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468 }
/// Year, month and day of a day number.
fn civil(z: i64) -> (i64, i64, i64) { let z = z + 719468; let era = z.div_euclid(146097); let e = z.rem_euclid(146097); let y = (e - e / 1460 + e / 36524 - e / 146096) / 365; let d = e - (365 * y + y / 4 - y / 100); let p = (5 * d + 2) / 153; let m = if p < 10 { p + 3 } else { p - 9 }; (y + era * 400 + (m <= 2) as i64, m, d - (153 * p + 2) / 5 + 1) }
/// 2026-12-31, with 23:59 or 23:59:30 behind it or not.
fn read(t: &str) -> Option<i64> {
    let (d, h) = t.trim().split_once(['T', ' ']).unwrap_or((t.trim(), "00:00"));
    let nums = |t: &str, by: char| t.split(by).map(|x| if x.is_empty() || x.len() > 4 || !x.bytes().all(|b| b.is_ascii_digit()) { None } else { x.parse::<i64>().ok() }).collect::<Option<Vec<i64>>>();
    let (d, h) = (nums(d, '-')?, nums(h.trim(), ':')?);
    if d.len() != 3 || !(2..=3).contains(&h.len()) || d[0] < 1970 || !(1..=12).contains(&d[1]) || d[2] < 1 || d[2] > month(d[0], d[1]) || h[0] > 23 || h[1] > 59 || h.get(2).copied().unwrap_or(0) > 59 { return None; }
    Some(days(d[0], d[1], d[2]) * 86400 + h[0] * 3600 + h[1] * 60 + h.get(2).copied().unwrap_or(0))
}
/// Seconds left, 0 or less for one day after it happened, and then nothing.
fn until(t: &Cfg, now: i64) -> Option<i64> {
    let at = read(&t.until)?; const DAY: i64 = 86400;
    if !t.yearly { return Some(at - now).filter(|x| *x > -DAY); }
    let ((_, m, d), y) = (civil(at.div_euclid(DAY)), civil(now.div_euclid(DAY)).0);
    (y - 1..=y + 1).map(|y| days(y, m, d.min(month(y, m))) * DAY + at.rem_euclid(DAY) - now).find(|x| *x > -DAY)
}
fn left(x: i64) -> String { let (d, h, m, s) = (x / 86400, x / 3600 % 24, x / 60 % 60, x % 60); if d >= 7 { format!("{d} days") } else if d > 0 { format!("{d}d {h}h") } else if h > 0 { format!("{h}h {m}m") } else if m > 0 { format!("{m}m {s}s") } else { format!("{s}s") } }
fn online(x: u64) -> String { let (d, h, m) = (x / 86400, x / 3600 % 24, x / 60 % 60); if d > 0 { format!("{d}d {h}h") } else if h > 0 { format!("{h}h {m}m") } else { format!("{}m", m.max(1)) } }
fn date(t: &Cfg, now: i64) -> String {
    const M: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    const W: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
    let n = now.div_euclid(86400); let (y, m, d) = civil(n); let (mon, day) = (M[(m - 1).clamp(0, 11) as usize], W[(n + 4).rem_euclid(7) as usize]);
    let (text, sep) = match t.date.as_str() { "day-month" => (format!("{d} {}", &mon[..3]), ", "), "iso" => (format!("{y}-{m:02}-{d:02}"), " "), "long" => (format!("{mon} {d}, {y}"), ", "), _ => (format!("{} {d}", &mon[..3]), ", ") };
    if !t.weekday { text } else { format!("{}{sep}{text}", if t.date == "long" { day } else { &day[..3] }) }
}
/// The moon tonight, counted from a new moon in January 2000.
fn moon(secs: u64) -> &'static str { let k = ((secs as f64 - 947_182_440.0) / 86400.0 / 29.530_588_853).rem_euclid(1.0); ["🌑", "🌒", "🌓", "🌔", "🌕", "🌖", "🌗", "🌘"][(k * 8.0).round() as usize % 8] }
#[cfg(test)]
mod tests {
    use super::*;
    fn base() -> (Settings, Live) { let mut s = Settings::default(); for f in &mut s.features { f.on = f.id == "status"; } s.normalize(); (s, Live::default()) }
    fn at(t: &str) -> i64 { read(t).unwrap() }
    fn full(s: &Settings, l: &Live) -> Built { crate::x::everything(s, l, Instant::now(), false) }
    #[test] fn fills() {
        let (mut s, mut l) = base(); let now = Instant::now(); let go = |t: &str, s: &Settings, l: &Live| say(t, s, l, now, false);
        for t in ["plain  text ", "{what} is {this", "{}", "{{", "a } b {", "{count:}", "{count:Hugs}"] { assert_eq!(go(t, &s, &l), t); }
        assert_eq!(go("hi {song} there", &s, &l), "hi there"); assert_eq!(go("{song} there", &s, &l), "there"); assert_eq!(go("by {artist}", &s, &l), "by"); assert_eq!(go("{song}", &s, &l), ""); assert_eq!(go("a {song}\nb", &s, &l), "a\nb"); assert_eq!(go("({bpm})", &s, &l), "()");
        s.x.talk.counters = vec![Counter { id: "1".into(), name: "Hugs".into(), n: -3, ..Default::default() }]; assert_eq!(go("{count:hugs}/{Count: Hugs }/{count:no}", &s, &l), "-3/-3/{count:no}"); assert_eq!(go("{x {TIME}", &s, &l), format!("{{x {}", go("{time}", &s, &l)));
        l.media = crate::live::Media { title: "Odd\n{bpm} Song".into(), artist: "Someone".into(), playing: true, ..Default::default() }; assert_eq!(go("{song} / {artist}", &s, &l), "Odd (bpm) Song / Someone");
        l.hr.push(90, now, 1); l.vrchat = true; l.radar.world = "Roof".into(); l.radar.people = ["A".to_string(), "B".into()].into(); l.wx.temp = Some(20.0); l.wx.icon = "☀"; l.gear = vec![('c', "left".into(), 9), ('h', "headset".into(), 82)]; l.tick = 8040; l.stats.cpu = Some(21.4); l.stats.gpu = Some(40);
        assert_eq!(go("{bpm} {world} {here} {weather} {battery} {uptime} {system}", &s, &l), "90 Roof 2 ☀ 68°F 82% 2h 14m CPU 21% GPU 40%"); s.x.looks.name = "Kit".into(); assert_eq!(go("{name}", &s, &l), "Kit");
        assert!(len(&go(&"{world} ".repeat(60), &s, &l)) <= LIMIT); s.x.talk.tokens = false; assert_eq!(go("{time}", &s, &l), "{time}");
    }
    #[test] fn private_songs_stay_private() {
        let (mut s, mut l) = base(); let now = Instant::now(); l.spot = crate::live::Media { title: "Secret".into(), artist: "Someone".into(), playing: true, ..Default::default() }; l.media = l.spot.clone();
        assert_eq!(say("{song}|{artist}", &s, &l, now, false), "Secret|Someone"); s.opts.insert("sp_ns".into(), true.into()); assert_eq!(say("{song}|{artist}", &s, &l, now, false), "|Someone"); s.opts.insert("sp_hide".into(), true.into()); assert_eq!(say("{song}|{artist}", &s, &l, now, false), "|");
        s.opts.insert("sp_both".into(), "Media player only".into()); assert_eq!(say("{song}", &s, &l, now, false), "");
        l.media.title = "A Video".into(); assert_eq!(say("{song}", &s, &l, now, false), "A Video");
    }
    #[test] fn status_with_values() {
        let (mut s, l) = base(); s.status.sets[0].messages = vec!["{song}".into()]; assert_eq!(full(&s, &l).text, ""); s.status.sets[0].messages = vec!["it is {time}".into()]; let t = say("{time}", &s, &l, Instant::now(), false); assert!(t.ends_with('M')); assert_eq!(full(&s, &l).text, format!("💬 it is {t}"));
        assert!(!uses(&s, "weather")); s.x.talk.pin = "{Weather}".into(); assert!(!uses(&s, "weather")); s.x.talk.pin_on = true; assert!(uses(&s, "weather"));
    }
    #[test] fn pins() {
        let (mut s, l) = base(); s.x.talk.pin = "hold on".into(); let plain = full(&s, &l).text; s.x.talk.pin_on = true;
        let b = full(&s, &l); assert_eq!(b.text, format!("hold on\n{plain}")); assert_eq!(b.parts[0].0, "pin"); s.x.talk.pin_at = "bottom".into(); let b = full(&s, &l); assert_eq!(b.text, format!("{plain}\nhold on")); assert_eq!(b.parts.last().unwrap().0, "pin");
        for n in [10, 60, 135, 144, 300] { for low in [false, true] { for pin in ["x".to_string(), "p".repeat(60)] { s.status.sets[0].messages = vec!["m".repeat(n)]; s.x.talk.pin = pin.clone(); s.x.talk.pin_at = if low { "bottom" } else { "top" }.into();
            let b = full(&s, &l); assert!(len(&b.text) <= LIMIT, "{}", len(&b.text)); assert!(if low { b.text.ends_with(&format!("\n{pin}")) } else { b.text.starts_with(&format!("{pin}\n")) }, "{}", b.text); for p in &b.parts { assert!(b.text.contains(&p.1)); } } } }
        let many = Built { text: (0..9).map(|i| format!("line{i}")).collect::<Vec<_>>().join("\n"), parts: (0..9).map(|i| (format!("p{i}"), format!("line{i}"))).collect(), dropped: vec![], close: false }; let b = pin(many, &s, &l, Instant::now()); assert_eq!(b.text.lines().count(), 9); assert_eq!(b.dropped, vec!["p8"]);
        for f in &mut s.features { f.on = false; } assert_eq!(full(&s, &l).text, s.x.talk.pin); s.x.talk.pin = "{song}".into(); assert_eq!(full(&s, &l).text, "");
    }
    #[test] fn blanks() {
        let (mut s, l) = base(); let plain = full(&s, &l).text; for f in &mut s.features { f.on = ["status", "blank", "uptime"].contains(&f.id.as_str()); } s.features.sort_by_key(|f| match f.id.as_str() { "status" => 0, "blank" => 1, _ => 2 });
        assert_eq!(full(&s, &l).text, format!("{plain}\n\n⏱ ᵒⁿˡⁱⁿᵉ 1m")); s.sep = " | ".into(); assert_eq!(full(&s, &l).text, format!("{plain} | ⏱ ᵒⁿˡⁱⁿᵉ 1m")); s.sep = "\n".into(); s.layout.top = "~~".into(); for f in &mut s.features { f.on = f.id.starts_with("blank"); } let b = full(&s, &l); assert!(b.text.is_empty() && b.parts.is_empty());
    }
    #[test] fn calendar() {
        assert_eq!(at("1970-01-01"), 0); assert_eq!(at("2026-12-23 00:00:05"), 20810 * 86400 + 5); for d in [-800_000, -1, 0, 59, 11016, 20810, 90_000] { let (y, m, x) = civil(d); assert_eq!(days(y, m, x), d); }
        for t in ["", "test", "2026-02-29", "2026-13-01", "2026-1", "2026-12-31T24:00", "2026-12-31T", "2026-12-31T10", "٢٠٢٦-12-31", "-1-2-3", "99999-01-01", "2026-12-31T23:59:59:59"] { assert_eq!(read(t), None, "{t}"); }
        let mut c = Cfg::default(); let t = at("2026-12-26 10:00:00"); assert_eq!(date(&c, t), "Sat, Dec 26"); c.date = "day-month".into(); assert_eq!(date(&c, t), "Sat, 26 Dec"); c.date = "iso".into(); assert_eq!(date(&c, t), "Sat 2026-12-26"); c.date = "long".into(); assert_eq!(date(&c, t), "Saturday, December 26, 2026"); c.weekday = false; assert_eq!(date(&c, t), "December 26, 2026");
    }
    #[test] fn counts_down() {
        let mut c = Cfg { until: "2026-12-31T23:59".into(), ..Default::default() }; let u = |c: &Cfg, t: &str| until(c, at(t));
        assert_eq!(u(&c, "2026-12-31 23:58:30"), Some(30)); assert_eq!(u(&c, "2026-12-31 23:59:00"), Some(0)); assert!(u(&c, "2027-01-01 23:00").unwrap() < 0); assert_eq!(u(&c, "2027-01-02"), None);
        c.yearly = true; assert!(u(&c, "2027-01-01 23:00").unwrap() < 0); assert_eq!(u(&c, "2027-01-02 00:00"), Some(at("2027-12-31T23:59") - at("2027-01-02"))); assert!(u(&c, "2040-06-01").unwrap() > 0); c.until = "2024-02-29".into(); assert_eq!(u(&c, "2027-02-27"), Some(86400)); assert_eq!(u(&c, "2028-02-28"), Some(86400)); c.until = "soon".into(); assert_eq!(u(&c, "2027-02-27"), None);
        for (x, t) in [(12 * 86400 + 5, "12 days"), (2 * 86400 + 7300, "2d 2h"), (7320, "2h 2m"), (90, "1m 30s"), (9, "9s")] { assert_eq!(left(x), t); } assert_eq!(online(5), "1m"); assert_eq!(online(90_000), "1d 1h");
        let (mut s, l) = base(); let go = |s: &Settings, id: &str| line(id, &Ctx { s, l: &l, now: Instant::now(), vr: false, short: false, song: 0, tight: 0 }); assert_eq!(go(&s, "countdown"), None);
        let (y, m, d) = civil(now().div_euclid(86400) + 30); s.x.talk.until = format!("{y}-{m:02}-{d:02}T00:00"); assert_eq!(go(&s, "countdown").unwrap(), "⏳ 29 days ᵗᵒ ᵍᵒ"); s.x.talk.until_name = "Party".into(); assert_eq!(go(&s, "countdown").unwrap(), "⏳ Party ⁱⁿ 29 days"); let (y, m, d) = civil(now().div_euclid(86400)); s.x.talk.until = format!("{y}-{m:02}-{d:02}"); assert_eq!(go(&s, "countdown").unwrap(), "🎉 Party now!");
    }
    #[test] fn counts() {
        let c = |n: &str, i: &str, x| Counter { id: n.into(), name: n.into(), icon: i.into(), n: x }; let mut t = Cfg { counters: vec![c("Hugs", "🤗", 4), c("", "x", 1), c("Falls", "", 12)], ..Default::default() }; assert_eq!(counters(&t, 0).unwrap(), "🤗 Hugs 4 ¦ Falls 12");
        t.counters = (0..30).map(|i| c(&format!("Something {i}"), "", 999_999_999)).collect(); t.fix(); assert_eq!(t.counters.len(), 12); assert_eq!(t.counters[0].n, 999_999); let all: std::collections::HashSet<_> = (0..20).map(|k| counters(&t, k * 6).unwrap()).collect(); assert_eq!(all.iter().map(|r| r.split(" ¦ ").count()).sum::<usize>(), 12); t.counters.clear(); assert_eq!(counters(&t, 0), None);
    }
    #[test] fn weights() {
        let (mut s, _) = base(); let m: Vec<String> = ["a", "b", "c"].map(String::from).into(); assert_eq!(next(&s, &m, 0), None); s.x.talk.extra.insert("b".into(), Extra { secs: 1, weight: 9 }); s.x.fix(); assert_eq!(secs(&s, "b"), Some(2)); assert_eq!(secs(&s, "a"), None); assert_eq!(next(&s, &m, 0), None);
        s.opts.insert("s_rand".into(), true.into()); for k in 0..60 { let n = next(&s, &m, k).unwrap(); assert!(n < 3 && n != k % 3); } assert_eq!(next(&s, &m[..1], 0), None);
        let hits = (0..6).filter(|r| heavy(&[0, 5, 0], 0, *r) == 1).count(); assert_eq!(hits, 5); assert_eq!(heavy(&[0, 5, 0], 1, 1), 2); assert_eq!(heavy(&[1], 0, 3), 0);
    }
    #[test] fn games() {
        let mut l = Live::default(); assert!(game(&mut l, "pick", 5).is_none() && game(&mut l, "nope", 5).is_none()); l.vrchat = true; l.radar.line("2026.12.23 00:38:01 Debug      -  User Authenticated: Me (usr_1)", true); l.radar.people = ["Me".to_string()].into(); assert!(game(&mut l, "pick", 5).is_none()); l.radar.people.insert("Sam {x}".into()); for _ in 0..20 { assert_eq!(game(&mut l, "pick", 5).unwrap().0, "👉 I pick Sam (x)"); }
        let draws = |t: &str| { let mut at = 0; let n: Vec<u32> = include_str!("../ui/glyphs.js").split('"').nth(1).unwrap().split(',').map(|x| u32::from_str_radix(x, 36).unwrap()).collect(); let r: Vec<(u32, u32)> = n.chunks(2).map(|x| { let a = at + x[0]; at = a + x[1]; (a, at) }).collect(); for c in t.chars().filter(|c| *c > '~') { assert!(r.iter().any(|x| (x.0..=x.1).contains(&(c as u32))), "{c} in {t}"); } };
        for (id, _) in GAMES { for _ in 0..80 { let (a, b) = game(&mut l, id, 12).unwrap(); assert!(!a.contains('\n') && len(&a) <= 110, "{a}"); draws(&a); if let Some((b, w)) = b { draws(&b); assert!(w >= 3 && len(&b) <= 110); } } }
        for i in 0..8 { draws(moon(947_182_440 + i * 318_930)); } draws("📅⏱⏳🎉¦");
        let mut seen = BTreeMap::new(); let got: std::collections::HashSet<_> = (0..24).map(|_| fresh(&mut seen, "x", 24)).collect(); assert_eq!(got.len(), 24); let last = *seen["x"].last().unwrap(); assert_ne!(fresh(&mut seen, "x", 24), last); assert_eq!(fresh(&mut seen, "one", 1), 0); assert_eq!(fresh(&mut seen, "one", 1), 0);
        for q in [&asks::RATHER[..], &asks::TRUTHS[..], &asks::DARES[..], &asks::ANSWERS[..]] { assert_eq!(q.iter().collect::<std::collections::HashSet<_>>().len(), q.len()); }
    }
    #[test] fn answers_follow() {
        let sh = Shared::new(Settings::default()); play(&sh, "trivia"); let mut l = sh.live.lock().unwrap(); let t0 = Instant::now(); let q = l.x.show.clone().unwrap().text; follow(&mut l, t0); assert_eq!(l.x.show.as_ref().unwrap().text, q);
        follow(&mut l, t0 + Duration::from_secs(12)); assert!(l.x.show.as_ref().unwrap().text.starts_with("💡")); assert!(l.x.talk.later.is_none()); drop(l);
        play(&sh, "rps"); let mut l = sh.live.lock().unwrap(); l.x.show = None; follow(&mut l, t0 + Duration::from_secs(60)); assert!(l.x.show.is_none() && l.x.talk.later.is_none());
    }
    #[test] fn buttons() {
        let mut s = Settings::default(); s.x.talk.counters = vec![Counter { id: "a".into(), name: "Hugs".into(), ..Default::default() }]; let sh = Shared::new(s); let sent = |sh: &Shared| sh.live.lock().unwrap().x.talk.sent.clone();
        command(&sh, "count", &j!({"id": "a"})); command(&sh, "count", &j!({"id": "a", "by": 5})); command(&sh, "count", &j!({"id": "a", "by": i64::MAX})); assert_eq!(sh.settings.lock().unwrap().x.talk.counters[0].n, 999_999); command(&sh, "count", &j!({"id": "a", "by": 0})); assert_eq!(sh.settings.lock().unwrap().x.talk.counters[0].n, 0);
        command(&sh, "phrase", &j!({"id": "1"})); command(&sh, "say", &j!({"text": " hello "})); command(&sh, "phrase", &j!({"id": "1"})); command(&sh, "say", &j!({"text": "  "})); command(&sh, "phrase", &j!({"id": "none"})); assert_eq!(sent(&sh), ["brb", "hello"]); for i in 0..30 { command(&sh, "say", &j!({"text": format!("{i}")})); } assert_eq!(sent(&sh).len(), 20); command(&sh, "game", &j!({"id": "coin"})); assert_eq!(sent(&sh)[0], "29"); assert!(sh.live.lock().unwrap().x.show.as_ref().unwrap().text.starts_with("🪙"));
        command(&sh, "typing", &j!({"on": true})); assert!(sh.live.lock().unwrap().x.talk.typing.is_none()); sh.settings.lock().unwrap().x.talk.dots = true; command(&sh, "typing", &j!({"on": true})); assert!(sh.live.lock().unwrap().x.talk.typing.is_some()); command(&sh, "say", &j!({"text": "x"})); assert!(sh.live.lock().unwrap().x.talk.typing.is_none());
    }
    #[test] fn moons() { for (d, m) in [("2026-01-03 10:03", "🌕"), ("2026-01-18 19:52", "🌑"), ("2024-04-08 18:21", "🌑")] { assert_eq!(moon(at(d) as u64), m, "{d}"); } }
}
