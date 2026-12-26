//! How songs show, the equalizer, lyrics that light up, listening numbers from Last.fm, and how loud the PC is.
#![allow(dead_code)]
use crate::engine::Shared;
use crate::lines::Ctx;
use crate::live::{Live, Media};
use crate::opts::Opts;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::time::{Duration, Instant};
const ORDERS: [&str; 5] = ["title-artist", "artist-title", "by", "title", "artist"];
const TIMES: [&str; 5] = ["both", "gone", "left", "percent", "none"];
const BARS: [&str; 7] = ["none", "blocks", "dots", "slider", "smooth", "thin", "own"];
const SPANS: [&str; 4] = ["week", "month", "year", "all"];
const SHOWS: [&str; 7] = ["today", "week", "all", "plays", "artist", "song", "row"];
/// The longest lyric line 1.1.7 showed.
const WAS: u32 = 90;
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { /// Off keeps the song line from the Settings page.
    pub on: bool, pub order: String, pub two: bool, pub time: String, pub bar: String, /// The pieces of an own bar.
    pub full: String, pub empty: String, pub mark: String, pub start: String, pub end: String, pub length: u8, pub eq: bool, /// Letters in a lyric line, two rows for long ones, lit words, and … where a line goes on.
    pub ly_len: u32, pub ly_split: bool, pub ly_light: bool, pub ly_dots: bool, /// The Last.fm name. The key is never in here: it has its own locked file.
    pub fm_user: String, pub fm_show: Vec<String>, pub fm_span: String }
impl Default for Cfg { fn default() -> Self { Cfg { on: false, order: "title-artist".into(), two: false, time: "both".into(), bar: "none".into(), full: "=".into(), empty: "-".into(), mark: "♥".into(), start: String::new(), end: String::new(), length: 10, eq: false, ly_len: WAS, ly_split: false, ly_light: false, ly_dots: false, fm_user: String::new(), fm_show: vec!["today".into()], fm_span: "week".into() } } }
impl Cfg {
    pub fn fix(&mut self) {
        let known = |v: &mut String, of: &[&str], d: &str| if !of.contains(&v.as_str()) { *v = d.into(); };
        known(&mut self.order, &ORDERS, "title-artist"); known(&mut self.time, &TIMES, "both"); known(&mut self.bar, &BARS, "none"); known(&mut self.fm_span, &SPANS, "week");
        for (v, n) in [(&mut self.full, 4), (&mut self.empty, 4), (&mut self.mark, 4), (&mut self.start, 6), (&mut self.end, 6)] { *v = short(v, n); }
        self.length = self.length.clamp(4, 20); self.ly_len = self.ly_len.clamp(20, 100);
        self.fm_user = name(&self.fm_user); self.fm_show.retain(|x| SHOWS.contains(&x.as_str())); let mut seen = vec![]; self.fm_show.retain(|x| { let new = !seen.contains(x); seen.push(x.clone()); new });
    }
}
/// Cuts without the "…" that compose::clip adds, and drops anything that is not a letter or a sign.
fn short(t: &str, n: usize) -> String { let mut o = String::new(); let mut k = 0; for c in t.chars().filter(|c| !c.is_control()) { k += c.len_utf16(); if k > n { break; } o.push(c); } o }
/// A Last.fm name, also when somebody pastes the address of their page.
fn name(t: &str) -> String { let t = t.trim(); let t = t.rsplit_once("/user/").map(|x| x.1).unwrap_or(t); t.split(['/', '?', '#']).next().unwrap_or("").chars().filter(|c| c.is_alphanumeric() || "_-.".contains(*c)).take(40).collect() }

/// What Last.fm said. `today` and the others stay empty until it has.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Nums { pub today: Option<u64>, pub week: Option<u64>, pub all: Option<u64>, /// The song and artist these plays belong to.
    pub plays: Option<(String, String, u64)>, pub artist: String, pub song: String, pub row: Option<u64>, pub counting: bool }
enum Ask { Connect(String, String), Off, Again }
#[derive(Default)]
pub struct State { /// How loud Windows is, and whether it is muted.
    pub pc: Option<(u32, bool)>, want: Option<(Option<u32>, Option<bool>)>, ask: Option<Ask>, state: &'static str, msg: String, pub nums: Nums, looked: Option<Instant> }
pub fn json(t: &State, _: &Cfg) -> Value {
    let n = &t.nums;
    j!({"pc": t.pc.map(|x| x.0), "mute": t.pc.map(|x| x.1).unwrap_or(false), "fm": {"state": t.state, "msg": t.msg, "today": n.today, "week": n.week, "all": n.all, "plays": n.plays.as_ref().map(|p| p.2), "plays_of": n.plays.as_ref().map(|p| p.0.as_str()), "artist": n.artist, "song": n.song, "row": n.row, "counting": n.counting}})
}
/// fm_connect{user,key} fm_off fm_again fm_page look volume{to} mute{on}. The key goes straight to its own thread and is never written down here.
pub fn command(sh: &Shared, what: &str, v: &Value) {
    if what == "fm_page" { crate::win::open("https://www.last.fm/api/account/create"); return; }
    let mut l = sh.live.lock().unwrap(); let t = &mut l.x.tunes;
    match what {
        "fm_connect" => {
            let (user, key) = (name(v["user"].as_str().unwrap_or("")), v["key"].as_str().unwrap_or("").trim().to_lowercase());
            let wrong = if user.is_empty() { "Type your Last.fm name first." } else if key.len() != 32 || !key.bytes().all(|b| b.is_ascii_hexdigit()) { "That does not look like the API key. It is 32 letters and numbers." } else { "" };
            if !wrong.is_empty() { t.state = "error"; t.msg = wrong.into(); return; }
            t.state = "opening"; t.msg.clear(); t.ask = Some(Ask::Connect(user, key));
        }
        "fm_off" => t.ask = Some(Ask::Off), "fm_again" => t.ask = Some(Ask::Again), "look" => t.looked = Some(Instant::now()),
        "volume" => if let Some(x) = v["to"].as_u64() { let x = x.min(100) as u32; let m = t.want.and_then(|w| w.1); t.want = Some((Some(x), m)); if let Some(p) = &mut t.pc { p.0 = x; } }
        "mute" => { let on = v["on"] == true; let x = t.want.and_then(|w| w.0); t.want = Some((x, Some(on))); if let Some(p) = &mut t.pc { p.1 = on; } }
        _ => {}
    }
}

/// The PC's volume in words, also for {volume}.
pub fn volume(l: &Live) -> Option<String> { l.x.tunes.pc.map(|(n, off)| if off { "muted".into() } else { format!("{n}%") }) }
/// The chatbox line of a part that belongs here. Nothing when there is nothing to say.
pub fn line(id: &str, c: &Ctx) -> Option<String> {
    match id {
        "volume" => volume(c.l).map(|t| format!("{} {t}", if t == "muted" { "🔇" } else { "🔊" })),
        "lastfm" => { let v: Vec<String> = c.s.x.tunes.fm_show.iter().filter_map(|k| listened(k, c)).take(if c.short { 1 } else { SHOWS.len() }).collect(); if v.is_empty() { None } else { Some(format!("🎧 {}", v.join(" ¦ "))) } }
        _ => None,
    }
}
fn listened(k: &str, c: &Ctx) -> Option<String> {
    let n = &c.l.x.tunes.nums; let some = |t: &str| if t.is_empty() { None } else { Some(crate::compose::clip(t, 28)) }; let songs = |x: u64| if x == 1 { "song" } else { "songs" };
    match k {
        "today" => n.today.map(|x| format!("{} {} today", big(x), songs(x))), "week" => n.week.map(|x| format!("{} in 7 days", big(x))), "all" => n.all.map(|x| format!("{} {}", big(x), songs(x))),
        // Only while that very song is on, and only when songs may be named here.
        "plays" => { let m = playing(c)?; n.plays.as_ref().filter(|p| p.0 == m.title && p.1 == m.artist && p.2 > 0).map(|p| if p.2 == 1 { "played once".into() } else { format!("played {} times", big(p.2)) }) }
        "artist" => some(&n.artist).map(|t| format!("top artist {t}")), "song" => some(&n.song).map(|t| format!("top song {t}")),
        "row" => n.row.filter(|x| *x > 0).map(|x| format!("{}{} in a row", big(x), if x == 1 { " day" } else { " days" })), _ => None,
    }
}
fn playing<'a>(c: &Ctx<'a>) -> Option<&'a Media> { now_on(c.l) }
fn now_on(l: &Live) -> Option<&Media> { if l.spot.playing && !l.spot.title.is_empty() { Some(&l.spot) } else if l.media.playing && !l.media.title.is_empty() { Some(&l.media) } else { None } }
/// 12345 as 12,345.
fn big(n: u64) -> String { let t = n.to_string(); let mut o = String::new(); for (i, c) in t.chars().enumerate() { if i > 0 && (t.len() - i) % 3 == 0 { o.push(','); } o.push(c); } o }

/// How far a song is, drawn in `n` signs. `k` goes from 0 to 1.
pub fn bar(t: &Cfg, k: f64, n: usize) -> String {
    let k = if k.is_finite() { k.clamp(0.0, 1.0) } else { 0.0 }; let two = |a: &str, b: &str| { let on = (k * n as f64).round() as usize; a.repeat(on) + &b.repeat(n - on) };
    let dot = |a: &str, m: &str, b: &str| { let at = (k * (n - 1) as f64).round() as usize; a.repeat(at) + m + &b.repeat(n - 1 - at) };
    match t.bar.as_str() {
        "blocks" => two("▓", "░"), "dots" => two("●", "○"), "thin" => two("━", "─"), "slider" => dot("━", "●", "─"),
        "smooth" => { let e = (k * n as f64 * 8.0).round() as usize; let (a, b) = (e / 8, e % 8); let mut o = "█".repeat(a); if b > 0 { o.push(['▏', '▎', '▍', '▌', '▋', '▊', '▉'][b - 1]); } o + &"░".repeat(n - a - (b > 0) as usize) }
        "own" => { let f = if t.full.is_empty() { "=" } else { &t.full }; let e = if t.empty.is_empty() { "-" } else { &t.empty }; format!("{}{}{}", t.start, if t.mark.is_empty() { two(f, e) } else { dot(f, &t.mark, e) }, t.end) }
        _ => String::new(),
    }
}
/// Little bars that move while something plays. They are decoration: nobody measures the sound.
pub fn equalizer(tick: u64) -> String { let t = tick / 2; (0..4u64).map(|i| ['▁', '▂', '▃', '▅', '▆', '▇', '▄'][((t * (3 + i * 2) + i * i + (t / 3) * i) % 7) as usize]).collect() }
/// Another way to write the song line. Nothing keeps the usual one, with all its own choices about what stays private.
pub fn song(id: &str, c: &Ctx) -> Option<String> {
    let t = &c.s.x.tunes; if !t.on { return None; }
    let (o, spot) = (Opts(&c.s.opts), id == "spotify"); let m = if spot { &c.l.spot } else { &c.l.media };
    let brief = |on: &str, secs: &str| o.b(on) && !m.changed.map(|x| c.now.duration_since(x).as_secs_f64() < o.n(secs)).unwrap_or(false);
    if m.title.is_empty() { return None; }
    if spot { if o.s("sp_both") == "Media player only" || o.b("sp_hide") || (!m.playing && (o.b("sp_np") || !o.b("sp_pa"))) || brief("sp_brief", "sp_secs") { return None; } }
    else if !(m.playing || o.b("m_paused")) || brief("m_brief", "m_secs") || crate::lines::yields(c, &o) { return None; }
    // Shrinks in the same steps as the usual line: 1 loses the bar, 2 the time, 3 the artist.
    let level = c.song.min(if t.order == "artist" { 2 } else { 3 });
    let (mut title, mut who) = crate::lines::clean_title(&o, m, level, !spot && o.b("m_tidy"));
    if spot { if o.b("sp_ns") { title.clear(); } if o.b("sp_na") { who.clear(); } }
    if title.is_empty() && who.is_empty() { return None; }
    let foot = if m.dur <= 1.0 || level > 1 { String::new() } else {
        let p = m.position(c.now).clamp(0.0, m.dur); let k = p / m.dur; let mm = crate::lines::mmss; let b = if level == 0 { bar(t, k, t.length as usize) } else { String::new() };
        let v = match t.time.as_str() { "both" if !b.is_empty() => vec![mm(p), b, mm(m.dur)], "both" => vec![format!("{} / {}", mm(p), mm(m.dur))], "gone" => vec![b, mm(p)], "left" => vec![b, format!("-{}", mm(m.dur - p))], "percent" => vec![b, format!("{}%", (k * 100.0).floor())], _ => vec![b] };
        v.into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ")
    };
    // With nothing to put below the name, the second row is for the artist.
    let rows = t.two && foot.is_empty();
    let names = if who.is_empty() || (t.order == "title" && !title.is_empty()) { if title.is_empty() { who } else { title } } else if title.is_empty() || t.order == "artist" { who } else {
        match t.order.as_str() { "artist-title" => format!("{who}{}{title}", if rows { "\n" } else { " - " }), "by" => { let by = o.lab(if spot { "sp_sm" } else { "m_sm" }, "by"); if rows { format!("{title}\n{by} {who}") } else { format!("{title} {by} {who}") } } _ => format!("{title}{}{who}", if rows { "\n" } else { " - " }) }
    };
    let icon = match (spot, m.playing || o.b("sp_np") && spot) { (true, true) => o.s("sp_i"), (true, false) => o.s("sp_p"), (false, true) => o.s("m_play"), _ => o.s("m_pause") };
    let moves = if t.eq && m.playing && level == 0 { equalizer(c.l.tick) } else { String::new() };
    let head = [icon, &moves, &names].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
    Some(if foot.is_empty() { head } else { format!("{head}{}{foot}", if t.two { "\n" } else { " " }) })
}

/// The most letters a lyric line may take, and whether a line that goes on ends in "…".
pub fn lyric_len(c: &Ctx) -> usize { c.s.x.tunes.ly_len as usize }
pub fn dots(c: &Ctx) -> bool { c.s.x.tunes.ly_dots }
/// Lights up the words sung so far. `k` is how far into the line the song is. Lyrics only say when a line starts,
/// so the time of each word is worked out from its length.
pub fn sing(t: &str, k: f64, c: &Ctx) -> String { if c.s.x.tunes.ly_light { lit(t, k, Opts(&c.s.opts).b("caps")) } else { t.to_string() } }
fn lit(t: &str, k: f64, caps: bool) -> String {
    let w: Vec<&str> = t.split(' ').collect(); if w.len() < 2 { return t.into(); }
    let all: usize = w.iter().map(|x| x.chars().count() + 1).sum(); let (mut n, mut at) = (0, 0);
    for x in &w { if at as f64 > k.clamp(0.0, 1.0) * all as f64 { break; } n += 1; at += x.chars().count() + 1; }
    // Writing without capitals, or with nothing but capitals, gets a pointer instead.
    if caps || t.to_uppercase() == t { return if n == w.len() { t.into() } else { format!("{} ▸ {}", w[..n].join(" "), w[n..].join(" ")) }; }
    w.iter().enumerate().map(|(i, x)| { let u = x.to_uppercase(); if i < n && u.chars().count() == x.chars().count() { u } else { x.to_string() } }).collect::<Vec<_>>().join(" ")
}
/// A last touch on the words being sung: a line too wide for one row breaks near its middle.
pub fn lyric(t: String, c: &Ctx) -> String { if c.s.x.tunes.ly_split && c.s.sep == "\n" { halves(&t) } else { t } }
fn halves(t: &str) -> String {
    let w = crate::lines::width; let all = w(t); if all <= 29.0 { return t.into(); }
    // Not right after the note in front.
    let from = if t.starts_with("♪ ") { "♪ ".len() } else { 0 };
    let best = t.match_indices(' ').map(|x| x.0).filter(|i| *i > from).min_by(|a, b| (w(&t[..*a]) - all / 2.0).abs().total_cmp(&(w(&t[..*b]) - all / 2.0).abs()));
    match best { Some(i) => format!("{}\n{}", &t[..i], &t[i + 1..]), None => t.into() }
}
/// Takes the second lyric row away again when the message has no line left for it.
pub fn flat(mut v: Vec<(String, String)>, lead: &str) -> Vec<(String, String)> { if let Some(x) = v.iter_mut().find(|x| x.0 == lead) { if let Some(i) = x.1.rfind('\n') { x.1.replace_range(i..=i, " "); } } v }

/// The player's name, from what Windows calls it.
pub fn source(id: &str) -> String {
    let t = id.to_lowercase();
    for (k, n) in [("spotify", "Spotify"), ("308046b0af4a39cb", "Firefox"), ("firefox", "Firefox"), ("msedge", "Edge"), ("chrome", "Chrome"), ("brave", "Brave"), ("opera", "Opera"), ("vivaldi", "Vivaldi"), ("zunemusic", "Media Player"), ("zunevideo", "Movies & TV"), ("applemusic", "Apple Music"), ("itunes", "iTunes"), ("tidal", "TIDAL"), ("deezer", "Deezer"), ("amazonmusic", "Amazon Music"), ("amazon music", "Amazon Music"), ("foobar2000", "foobar2000"), ("aimp", "AIMP"), ("musicbee", "MusicBee"), ("vlc", "VLC"), ("cider", "Cider"), ("youtube", "YouTube Music")] { if t.contains(k) { return n.into(); } }
    let x = id.rsplit(['\\', '/', '!']).next().unwrap_or("").split('_').next().unwrap_or(""); let x = x.strip_suffix(".exe").or(x.strip_suffix(".EXE")).unwrap_or(x);
    let mut c = x.chars().filter(|c| !c.is_control()); c.next().map(|a| a.to_uppercase().chain(c).take(24).collect()).unwrap_or_default()
}

/// Days with music without a gap, counted back from today. Kept in a file, since only the newest days can change.
#[derive(Clone, Serialize, Deserialize, Default, PartialEq, Debug)]
#[serde(default)]
struct Row { user: String, first: i64, last: i64, /// The day before `first` had no music.
    done: bool, #[serde(skip)] old: Option<(i64, i64, bool)> }
const LONGEST: i64 = 3650;
impl Row {
    fn file() -> std::path::PathBuf { crate::log::dir().join("lastfm.json") }
    fn load(user: &str, today: i64) -> Row { let r: Row = std::fs::read(Self::file()).ok().filter(|b| b.len() < 4096).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(); if r.user != user || r.first > r.last || r.last > today || r.first < 0 { Row { user: user.into(), ..Default::default() } } else { r } }
    fn save(&self) { if let Ok(t) = serde_json::to_string(self) { let _ = std::fs::write(Self::file(), t); } }
    fn some(&self) -> bool { self.last > 0 }
    /// Songs were played today.
    fn today(&mut self, day: i64) { if self.last == day - 1 { self.last = day; } }
    fn count(&self, day: i64) -> u64 { if self.some() && self.last >= day - 1 { (self.last - self.first + 1) as u64 } else { 0 } }
    /// Whether another page of songs is needed, and up to the start of which day. `None` inside means up to now.
    fn need(&mut self, day: i64) -> Option<Option<i64>> {
        if self.some() && self.last < day - 1 { self.old = Some((self.first, self.last, self.done)); self.first = 0; self.last = 0; self.done = false; }
        if !self.some() { return if self.done { None } else { Some(None) }; }
        if self.done || self.last - self.first >= LONGEST { None } else { Some(Some(self.first)) }
    }
    /// Takes the days of a page of songs, newest first. `end` means Last.fm has nothing older.
    fn feed(&mut self, days: &[i64], end: bool, today: i64) {
        let mut met = false;
        for &d in days {
            if self.done { break; }
            if !self.some() { if d >= today - 1 { self.first = d; self.last = d; } else { self.done = true; } }
            else if d == self.first - 1 { self.first = d; } else if d < self.first - 1 { self.done = true; }
            // Back among days that were counted before.
            if let Some((a, b, done)) = self.old { if self.some() && self.first - 1 <= b && self.first >= a { self.first = a; self.done = done; self.old = None; met = true; break; } }
        }
        if !met && (end || days.is_empty()) { self.done = true; }
        if self.done { self.old = None; }
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Fail { Net, Code(u64), Status(u16), Odd }
impl Fail {
    /// Trying again by itself would not help: something has to change first.
    fn stuck(self) -> bool { matches!(self, Fail::Code(4 | 6 | 10 | 17 | 26)) }
    fn words(self) -> String { match self { Fail::Net => "No connection to Last.fm right now.".into(), Fail::Code(4 | 10) => "Last.fm does not know that key. Copy the API key again, not the shared secret.".into(), Fail::Code(26) => "Last.fm switched that key off. Make a new one.".into(), Fail::Code(6) => "Last.fm has nobody by that name.".into(), Fail::Code(17) => "Your recent songs are hidden on Last.fm. Turn that off in its privacy settings, then try again.".into(), Fail::Code(29) | Fail::Status(429) => "Last.fm asked for a short break.".into(), Fail::Code(8 | 11 | 16) | Fail::Status(500..) => "Last.fm is having trouble. Trying again soon.".into(), Fail::Code(c) => format!("Last.fm answered with error {c}."), Fail::Status(c) => format!("Last.fm answered with error {c}."), Fail::Odd => "Last.fm sent something unreadable.".into() } }
}
/// Last.fm writes numbers as text, and a list of one as the thing itself.
fn num(v: &Value) -> Option<u64> { v.as_u64().or_else(|| v.as_str().and_then(|t| t.trim().parse().ok())) }
fn list(v: &Value) -> Vec<&Value> { match v { Value::Array(a) => a.iter().collect(), Value::Object(_) => vec![v], _ => vec![] } }
/// The songs' times, newest first. The one playing right now has none yet.
fn stamps(v: &Value) -> Vec<i64> { list(&v["recenttracks"]["track"]).iter().filter_map(|t| num(&t["date"]["uts"])).filter(|x| *x > 0 && *x < 1 << 40).map(|x| x as i64).collect() }
fn total(v: &Value) -> Option<u64> { num(&v["recenttracks"]["@attr"]["total"]) }
fn top(v: &Value, a: &str, b: &str) -> String { list(&v[a][b]).first().and_then(|x| x["name"].as_str()).map(|t| crate::compose::clip(&t.replace(['\n', '\r'], " "), 60)).unwrap_or_default() }
fn period(span: &str) -> &'static str { match span { "month" => "1month", "year" => "12month", "all" => "overall", _ => "7day" } }
fn base() -> String {
    // Lets the tests answer in Last.fm's place.
    #[cfg(all(not(windows), not(feature = "quest")))] if let Ok(b) = std::env::var("PHOENIX_FM") { return b; }
    "https://ws.audioscrobbler.com/2.0/".into()
}
/// Who is asking. No Debug on purpose, so the key can't end up in the log.
struct Who { user: String, key: String }
impl Who {
    fn file() -> std::path::PathBuf { crate::log::dir().join("lastfm.key") }
    /// Locked with the Windows account, like the Spotify sign-in.
    fn load(user: &str) -> Option<Who> { let key = std::fs::read(Self::file()).ok().and_then(|b| crate::win::unlock(&b)).and_then(|b| String::from_utf8(b).ok())?; if user.is_empty() || key.len() != 32 { None } else { Some(Who { user: user.into(), key }) } }
    fn save(&self) { match crate::win::lock(self.key.as_bytes()) { Some(b) => if std::fs::write(Self::file(), b).is_err() { crate::log::write("Last.fm: could not save the key"); }, None => crate::log::write("Last.fm: could not lock the key, so it was not saved") } }
    /// The address holds the key, so nothing from an error is ever passed on but its kind.
    fn get(&self, method: &str, more: &[(&str, String)]) -> Result<Value, Fail> {
        let agent = crate::web::builder().timeout(Duration::from_secs(12)).redirects(0).user_agent(concat!("PhoenixVR/", env!("CARGO_PKG_VERSION"))).build();
        let mut r = agent.get(&base()).query("method", method).query("api_key", &self.key).query("format", "json");
        for (k, v) in more { r = r.query(k, v); }
        let (r, code) = match r.call() { Ok(r) if r.status() < 300 => (r, 0), Ok(r) => return Err(Fail::Status(r.status())), Err(ureq::Error::Status(c, r)) => (r, c), Err(_) => return Err(Fail::Net) };
        let mut b = vec![]; use std::io::Read; r.into_reader().take(2_000_000).read_to_end(&mut b).map_err(|_| Fail::Net)?;
        let v: Option<Value> = serde_json::from_slice(&b).ok();
        match v { Some(v) if num(&v["error"]).is_some() => Err(Fail::Code(num(&v["error"]).unwrap_or(0))), _ if code > 0 => Err(Fail::Status(code)), Some(v) => Ok(v), None => Err(Fail::Odd) }
    }
    fn recent(&self, from: Option<i64>, to: Option<i64>, limit: u32) -> Result<Value, Fail> { let mut q = vec![("user", self.user.clone()), ("limit", limit.to_string())]; if let Some(x) = from { q.push(("from", x.to_string())); } if let Some(x) = to { q.push(("to", x.to_string())); } self.get("user.getrecenttracks", &q) }
}
fn unix() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) }
/// Seconds this PC's clock is ahead of UTC, in whole quarters of an hour.
fn ahead(local: i64, utc: i64) -> i64 { let d = (local - utc + 450).div_euclid(900) * 900; if d.abs() > 15 * 3600 { 0 } else { d } }
fn offset() -> i64 { loop { let d = crate::win::day(); let (h, m, _) = crate::win::clock_in(""); if d == crate::win::day() { return ahead(d * 86400 + h as i64 * 3600 + m as i64 * 60, unix()); } } }
fn say(sh: &Shared, state: &'static str, msg: &str) { let mut l = sh.live.lock().unwrap(); let t = &mut l.x.tunes; if t.state != state || t.msg != msg { crate::log::write(&format!("Last.fm: {}{}{msg}", match state { "on" => "connected", "opening" => "checking", "error" => "problem", _ => "not connected" }, if msg.is_empty() { "" } else { ", " })); } t.state = state; t.msg = msg.into(); if state != "on" { t.nums = Nums::default(); } }
fn put(sh: &Shared, f: impl FnOnce(&mut Nums)) { f(&mut sh.live.lock().unwrap().x.tunes.nums) }
/// The top artist and song of the chosen time.
fn tops(sh: &Shared, w: &Who, span: &str) -> Result<(), Fail> {
    let q = [("user", w.user.clone()), ("period", period(span).to_string()), ("limit", "1".to_string())];
    let a = top(&w.get("user.gettopartists", &q)?, "topartists", "artist"); let s = top(&w.get("user.gettoptracks", &q)?, "toptracks", "track");
    put(sh, |n| { n.artist = a; n.song = s; }); Ok(())
}
fn round(sh: &Shared, w: &Who, row: &mut Row, off: i64) -> Result<(), Fail> {
    let day = (unix() + off).div_euclid(86400); let start = |d: i64| d * 86400 - off;
    let all = num(&w.get("user.getinfo", &[("user", w.user.clone())])?["user"]["playcount"]); put(sh, |n| n.all = all);
    let today = total(&w.recent(Some(start(day)), None, 1)?); let week = total(&w.recent(Some(start(day - 6)), None, 1)?); put(sh, |n| { n.today = today; n.week = week; });
    let song = { let l = sh.live.lock().unwrap(); now_on(&l).filter(|m| !m.artist.is_empty()).map(|m| (m.title.clone(), m.artist.clone())) };
    if let Some((t, a)) = song {
        // Not every song is known there.
        let n = match w.get("track.getinfo", &[("username", w.user.clone()), ("track", t.clone()), ("artist", a.trim_end_matches(" - Topic").to_string()), ("autocorrect", "1".into())]) { Ok(v) => num(&v["track"]["userplaycount"]), Err(Fail::Code(6)) => None, Err(e) => return Err(e) };
        put(sh, |x| x.plays = n.map(|n| (t, a, n)));
    }
    let was = row.clone(); if today.unwrap_or(0) > 0 { row.today(day); }
    // A long run is counted a few pages at a time, so Last.fm is never asked a lot at once.
    for _ in 0..5 {
        let Some(to) = row.need(day) else { break };
        let v = w.recent(None, to.map(start), 200)?; let d: Vec<i64> = stamps(&v).iter().map(|x| (x + off).div_euclid(86400)).collect();
        row.feed(&d, d.len() < 200, day); std::thread::sleep(Duration::from_millis(300));
    }
    // No music lately is looked at again next time.
    let (n, counting) = (row.count(day), row.need(day).is_some()); if !row.some() { row.done = false; }
    if *row != was { row.save(); } put(sh, |x| { x.row = Some(n); x.counting = counting; }); Ok(())
}
/// Seconds until the next try after `n` failures.
fn rest(n: u32) -> u64 { (60u64 << n.min(5)).min(1800) }
/// Last.fm on this thread, the PC's volume on another.
pub fn run(sh: Shared) {
    #[cfg(windows)] { let a = sh.clone(); std::thread::spawn(move || ears::run(a)); }
    #[cfg(all(not(windows), not(feature = "quest")))] { sh.live.lock().unwrap().x.tunes.pc = std::env::var("PHOENIX_VOL").ok().and_then(|v| v.parse().ok()).map(|v| (v, false)); }
    let user = sh.settings.lock().unwrap().x.tunes.fm_user.clone(); let mut who = Who::load(&user); let mut row = Row::default();
    let (mut last, mut wait, mut fails, mut stuck, mut top_at, mut top_of, mut day) = (None::<Instant>, 0u64, 0u32, false, None::<Instant>, String::new(), 0i64);
    if who.is_some() { say(&sh, "on", ""); }
    loop {
        std::thread::sleep(Duration::from_millis(250));
        let ask = sh.live.lock().unwrap().x.tunes.ask.take();
        match ask {
            Some(Ask::Connect(user, key)) => {
                let w = Who { user, key }; last = Some(Instant::now());
                match w.get("user.getinfo", &[("user", w.user.clone())]) {
                    Ok(_) => { w.save(); let u = w.user.clone(); crate::x::change(&sh, |s| s.x.tunes.fm_user = u); who = Some(w); row = Row::default(); (wait, fails, stuck, top_at) = (0, 0, false, None); say(&sh, "on", ""); }
                    Err(e) => { say(&sh, "error", &e.words()); continue; }
                }
            }
            Some(Ask::Off) => { who = None; let _ = std::fs::remove_file(Who::file()); let _ = std::fs::remove_file(Row::file()); crate::x::change(&sh, |s| s.x.tunes.fm_user.clear()); say(&sh, "", ""); }
            Some(Ask::Again) => if last.map(|t| t.elapsed() > Duration::from_secs(5)).unwrap_or(true) { stuck = false; wait = 0; }, None => {}
        }
        let Some(w) = &who else { continue };
        if stuck { continue; }
        let off = offset(); let now_day = (unix() + off).div_euclid(86400);
        if now_day != day { if day > 0 { put(&sh, |n| { n.today = None; n.week = None; }); } day = now_day; }
        let (span, used) = { let s = sh.settings.lock().unwrap(); (s.x.tunes.fm_span.clone(), s.features.iter().any(|f| f.id == "lastfm" && f.on)) };
        let seen = sh.live.lock().unwrap().x.tunes.looked.map(|t| t.elapsed() < Duration::from_secs(60)).unwrap_or(false);
        // Once a minute while somebody can see it, otherwise now and then.
        let since = last.map(|t| t.elapsed().as_secs()).unwrap_or(u64::MAX); let due = since >= if wait > 0 && fails == 0 && !used && !seen { 300 } else { wait };
        let other = span != top_of && fails == 0 && since >= 3 && top_at.map(|t| t.elapsed() > Duration::from_secs(3)).unwrap_or(true);
        if !due && !other { continue; }
        if row.user != w.user { row = Row::load(&w.user, now_day); }
        let r = (|| { if due { round(&sh, w, &mut row, off)?; } if other || top_at.map(|t| t.elapsed() > Duration::from_secs(600)).unwrap_or(true) { tops(&sh, w, &span)?; top_of = span.clone(); top_at = Some(Instant::now()); } Ok::<(), Fail>(()) })();
        if due || r.is_err() { last = Some(Instant::now()); }
        match r { Ok(()) => { fails = 0; wait = 60; say(&sh, "on", ""); } Err(e) if e.stuck() => { stuck = true; say(&sh, "error", &e.words()); } Err(e) => { wait = rest(fails); fails += 1; say(&sh, "on", &e.words()); } }
    }
}
/// How loud Windows is, on whichever speakers or headset it plays through.
#[cfg(windows)]
mod ears {
    use super::*;
    use windows::Win32::{Media::Audio::{Endpoints::IAudioEndpointVolume, *}, System::Com::*};
    fn ask(want: Option<(Option<u32>, Option<bool>)>) -> Option<(u32, bool)> {
        unsafe {
            let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let v: IAudioEndpointVolume = all.GetDefaultAudioEndpoint(eRender, eConsole).ok()?.Activate(CLSCTX_ALL, None).ok()?;
            if let Some((to, mute)) = want { if let Some(t) = to { let _ = v.SetMasterVolumeLevelScalar(t.min(100) as f32 / 100.0, std::ptr::null()); } if let Some(m) = mute { let _ = v.SetMute(m, std::ptr::null()); } }
            Some(((v.GetMasterVolumeLevelScalar().ok()? * 100.0).round() as u32, v.GetMute().ok()?.as_bool()))
        }
    }
    pub fn run(sh: Shared) {
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let mut n = 0u32;
        loop {
            let want = sh.live.lock().unwrap().x.tunes.want.take();
            if want.is_some() || n % 5 == 0 { let v = ask(want); let mut l = sh.live.lock().unwrap(); if l.x.tunes.want.is_none() { l.x.tunes.pc = v; } }
            n = n.wrapping_add(1); std::thread::sleep(Duration::from_millis(200));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;
    fn setup() -> (Settings, Live, Instant) {
        let now = Instant::now(); let mut l = Live::default(); let mut s = Settings::default(); s.normalize(); for f in &mut s.features { f.on = f.id == "music"; }
        l.media = Media { title: "Night Drive".into(), artist: "Neon Harbor".into(), playing: true, pos: 83.0, dur: 225.0, at: Some(now), ..Default::default() }; (s, l, now)
    }
    fn at<'a>(s: &'a Settings, l: &'a Live, now: Instant, song: u8) -> Ctx<'a> { Ctx { s, l, now, vr: false, short: false, song, tight: 0 } }
    #[test] fn fixes() {
        let mut c = Cfg { order: "?".into(), bar: "x".into(), length: 200, ly_len: 5000, full: "ab\ncdefgh".into(), fm_user: "https://www.last.fm/user/Some_One/library?x=1".into(), fm_show: vec!["week".into(), "nope".into(), "week".into()], ..Default::default() }; c.fix();
        assert_eq!((c.order.as_str(), c.bar.as_str(), c.length, c.ly_len, c.full.as_str(), c.fm_user.as_str(), c.fm_show.len()), ("title-artist", "none", 20, 100, "abcd", "Some_One", 1)); let mut d = Cfg::default(); d.fix(); assert!(d == Cfg::default());
    }
    #[test] fn bars() {
        let b = |n: &str, k: f64| bar(&Cfg { bar: n.into(), ..Default::default() }, k, 10);
        assert_eq!(b("blocks", 0.37), "▓▓▓▓░░░░░░"); assert_eq!(b("dots", 0.0), "○○○○○○○○○○"); assert_eq!(b("slider", 0.0), "●─────────"); assert_eq!(b("slider", 1.0), "━━━━━━━━━●"); assert_eq!(b("smooth", 0.37), "███▊░░░░░░"); assert_eq!(b("smooth", 1.0), "██████████"); assert_eq!(b("own", 0.5), "=====♥----"); assert_eq!(b("none", 0.5), "");
        for n in BARS { for k in [-1.0, 0.0, 0.03, 0.99, 1.0, 7.0, f64::NAN, f64::INFINITY] { for len in [4, 20] { let t = bar(&Cfg { bar: n.into(), ..Default::default() }, k, len); assert!(n == "none" || t.chars().count() == len, "{n} {k} {t}"); } } }
        for t in 0..60 { assert_eq!(equalizer(t).chars().count(), 4); assert_ne!(equalizer(t), equalizer(t + 2)); }
    }
    #[test] fn songs() {
        let (mut s, l, now) = setup(); assert!(song("music", &at(&s, &l, now, 0)).is_none()); s.x.tunes.on = true; let g = |s: &Settings, l: &Live, n| song("music", &at(s, l, now, n));
        assert_eq!(g(&s, &l, 0).unwrap(), "🎵 Night Drive - Neon Harbor 1:23 / 3:45"); s.x.tunes.bar = "slider".into(); s.x.tunes.two = true; assert_eq!(g(&s, &l, 0).unwrap(), "🎵 Night Drive - Neon Harbor\n1:23 ━━━●────── 3:45");
        assert_eq!(g(&s, &l, 1).unwrap(), "🎵 Night Drive - Neon Harbor\n1:23 / 3:45"); assert_eq!(g(&s, &l, 2).unwrap(), "🎵 Night Drive\nNeon Harbor"); assert_eq!(g(&s, &l, 3).unwrap(), "🎵 Night Drive");
        s.x.tunes.two = false; s.x.tunes.bar = "none".into();
        for (o, w) in [("artist-title", "Neon Harbor - Night Drive"), ("by", "Night Drive ᵇʸ Neon Harbor"), ("title", "Night Drive"), ("artist", "Neon Harbor")] { s.x.tunes.order = o.into(); s.x.tunes.time = "none".into(); assert_eq!(g(&s, &l, 0).unwrap(), format!("🎵 {w}")); }
        for (o, w) in [("gone", "1:23"), ("left", "-2:22"), ("percent", "36%")] { s.x.tunes.time = o.into(); assert_eq!(g(&s, &l, 0).unwrap(), format!("🎵 Neon Harbor {w}")); }
        s.x.tunes.eq = true; assert!(g(&s, &l, 0).unwrap().contains(&equalizer(0)));
        let mut p = l; p.media.playing = false; assert!(g(&s, &p, 0).is_none()); p.media.playing = true; p.media.dur = 0.0; assert!(g(&s, &p, 0).unwrap().ends_with("Neon Harbor"));
    }
    #[test] fn keeps_secrets() {
        let (mut s, mut l, now) = setup(); s.x.tunes.on = true; l.spot = l.media.clone(); let g = |s: &Settings, l: &Live| song("spotify", &at(s, l, now, 0));
        assert!(g(&s, &l).unwrap().contains("Night Drive")); s.opts.insert("sp_ns".into(), true.into()); assert!(!g(&s, &l).unwrap().contains("Night Drive")); s.opts.insert("sp_na".into(), true.into()); assert!(g(&s, &l).is_none());
        s.opts.clear(); s.opts.insert("sp_hide".into(), true.into()); assert!(g(&s, &l).is_none());
        // The key has no way into the settings or into what the window gets.
        let t = serde_json::to_value(&s.x.tunes).unwrap(); assert!(t.as_object().unwrap().keys().all(|k| !k.contains("key"))); l.x.tunes.ask = Some(Ask::Connect("a".into(), "0123456789abcdef0123456789abcdef".into())); assert!(!json(&l.x.tunes, &s.x.tunes).to_string().contains("0123456789"));
    }
    #[test] fn words_light_up() {
        assert_eq!(lit("we ride until morning", 0.0, false), "WE ride until morning"); assert_eq!(lit("we ride until morning", 0.5, false), "WE RIDE UNTIL morning"); assert_eq!(lit("we ride until morning", 2.0, false), "WE RIDE UNTIL MORNING"); assert_eq!(lit("one", 0.5, false), "one");
        assert_eq!(lit("夜に 駆ける 空", 0.3, false), "夜に ▸ 駆ける 空"); assert_eq!(lit("WE RIDE", 0.0, true), "WE ▸ RIDE"); assert_eq!(lit("夜に 駆ける", 1.0, false), "夜に 駆ける");
        assert_eq!(halves("♪ we ride until the morning comes again"), "♪ we ride until the\nmorning comes again"); assert_eq!(halves("♪ short"), "♪ short"); assert_eq!(halves(&"x".repeat(50)), "x".repeat(50));
    }
    #[test] fn lyrics_fit() {
        let (mut s, mut l, now) = setup(); l.media.lyrics = vec![(80.0, "we ride until the morning comes and never ever look back at the city again my friend".into()), (90.0, "end".into())];
        for f in &mut s.features { f.on = ["status", "music", "time", "weather", "app"].contains(&f.id.as_str()); } l.app = "Blender".into(); l.wx.temp = Some(20.0); l.wx.sky = "Clear";
        for sep in ["\n", " | "] { for lay in ["", "【"] { for bits in 0..32 { for len in [20, 60, 100] { for ms in (0..9000).step_by(700) {
            s.sep = sep.into(); s.layout.l = lay.into(); s.layout.r = lay.into(); s.x.tunes = Cfg { on: bits & 1 > 0, two: bits & 2 > 0, ly_split: bits & 4 > 0, ly_light: bits & 8 > 0, ly_dots: bits & 16 > 0, bar: "slider".into(), ly_len: len, ..Default::default() };
            let b = crate::lines::everything(&s, &l, now + Duration::from_millis(ms), false); assert!(crate::compose::len(&b.text) <= 144 && b.text.lines().count() <= 9, "{}", b.text); assert!(b.dropped.is_empty());
        } } } } }
        s.x.tunes = Cfg { ly_len: 40, ly_dots: true, ..Default::default() }; s.sep = "\n".into(); let x = crate::lines::everything(&s, &l, now, false).text; assert!(x.contains("♪ we ride until the morning comes…") || x.contains("♪ we ride until the morning comes and…"), "{x}");
        let v = flat(vec![("music".into(), "a\nb\nc".into())], "music"); assert_eq!(v[0].1, "a\nb c");
    }
    #[test] fn lines_of_parts() {
        let (mut s, mut l, now) = setup(); assert!(line("lastfm", &at(&s, &l, now, 0)).is_none() && line("volume", &at(&s, &l, now, 0)).is_none());
        l.x.tunes.pc = Some((45, false)); assert_eq!(line("volume", &at(&s, &l, now, 0)).unwrap(), "🔊 45%"); l.x.tunes.pc = Some((45, true)); assert_eq!(line("volume", &at(&s, &l, now, 0)).unwrap(), "🔇 muted");
        l.x.tunes.nums = Nums { today: Some(1), all: Some(1234567), plays: Some(("Night Drive".into(), "Neon Harbor".into(), 12)), row: Some(19), ..Default::default() }; s.x.tunes.fm_show = ["today", "all", "plays", "row", "song"].map(String::from).to_vec();
        assert_eq!(line("lastfm", &at(&s, &l, now, 0)).unwrap(), "🎧 1 song today ¦ 1,234,567 songs ¦ played 12 times ¦ 19 days in a row"); l.media.title = "Other".into(); assert!(!line("lastfm", &at(&s, &l, now, 0)).unwrap().contains("played"));
        l.x.tunes.nums = Nums { row: Some(0), ..Default::default() }; assert!(line("lastfm", &at(&s, &l, now, 0)).is_none());
    }
    #[test] fn reads_lastfm() {
        let one = j!({"recenttracks": {"track": {"name": "a", "date": {"uts": "1700000000"}}, "@attr": {"total": "34"}}}); assert_eq!((total(&one), stamps(&one)), (Some(34), vec![1700000000]));
        let two = j!({"recenttracks": {"track": [{"name": "now", "@attr": {"nowplaying": "true"}}, {"date": {"uts": 1700000000}}, {"date": {"uts": "junk"}}], "@attr": {"total": 7}}}); assert_eq!((total(&two), stamps(&two)), (Some(7), vec![1700000000]));
        assert_eq!((total(&Value::Null), stamps(&j!([1])), top(&j!({"topartists": {"artist": []}}), "topartists", "artist")), (None, vec![], String::new())); assert_eq!(top(&j!({"topartists": {"artist": [{"name": "Neon\nHarbor"}]}}), "topartists", "artist"), "Neon Harbor");
        assert!(Fail::Code(10).stuck() && Fail::Code(17).stuck() && !Fail::Code(29).stuck() && !Fail::Net.stuck()); assert_eq!((rest(0), rest(1), rest(40)), (60, 120, 1800));
        assert_eq!((ahead(1000 - 18000 + 59, 1000), ahead(1000 + 19800 - 60, 1000), ahead(0, 1 << 40)), (-18000, 19800, 0));
    }
    #[test] fn days_in_a_row() {
        let mut r = Row::default(); assert_eq!(r.need(100), Some(None)); r.feed(&[100, 100, 99], false, 100); assert_eq!((r.count(100), r.need(100)), (2, Some(Some(99)))); r.feed(&[98, 96], false, 100); assert_eq!((r.count(100), r.need(100)), (3, None));
        // The next day, before and after the first song.
        assert_eq!((r.count(101), r.need(101)), (3, None)); r.today(101); assert_eq!(r.count(101), 4);
        // Back after a few days: only the new ones are counted, then the old ones join.
        assert_eq!(r.need(104), Some(None)); r.feed(&[104, 103], false, 104); assert_eq!(r.need(104), Some(Some(103))); r.feed(&[102, 101, 100], true, 104); assert_eq!((r.first, r.count(104), r.need(104)), (98, 7, None));
        // A day without music starts over.
        assert_eq!(r.need(110), Some(None)); r.feed(&[110, 108], false, 110); assert_eq!((r.count(110), r.need(110)), (1, None));
        let mut n = Row::default(); n.need(50); n.feed(&[40], false, 50); assert_eq!((n.count(50), n.need(50)), (0, None)); let mut e = Row::default(); e.need(50); e.feed(&[], true, 50); assert_eq!(e.count(50), 0); let mut a = Row::default(); a.need(50); a.feed(&[50, 49], true, 50); assert_eq!((a.count(50), a.need(50)), (2, None));
        // An older run that was not counted to its start goes on from there.
        let mut o = Row { first: 80, last: 90, ..Default::default() }; o.need(92); o.feed(&[92, 91, 90], true, 92); assert_eq!((o.count(92), o.need(92)), (13, Some(Some(80))));
    }
}
