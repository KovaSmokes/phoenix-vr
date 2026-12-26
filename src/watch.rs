//! The wrist watch and its pages: time, music, people and body. It sits on its own sheet, away from the Puffco panel.
#![cfg_attr(feature = "quest", allow(dead_code))]
use crate::engine::Shared;
use serde::{Deserialize, Serialize};
use serde_json::{json as j, Value};
use std::time::Duration;
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cfg { pub on: bool, pub right: bool, /// Under the wrist instead of on the back of it.
    pub inside: bool, /// Only there while somebody looks at it.
    pub look: bool, pub buzz: bool, /// Centimeters. arm is from the controller toward the elbow, lift is off the skin.
    pub wide: f32, pub arm: f32, pub lift: f32, /// Degrees toward the face.
    pub tilt: f32, /// How far in front of the other controller the touch point is, in centimeters.
    pub reach: f32, /// Quarter turns.
    pub turn: u8 }
impl Default for Cfg { fn default() -> Self { Cfg { on: false, right: false, inside: false, look: true, buzz: true, wide: 9.0, arm: 12.0, lift: 5.0, tilt: 20.0, reach: 5.0, turn: 0 } } }
impl Cfg { pub fn fix(&mut self) {
    let d = Cfg::default(); let c = |v: &mut f32, a: f32, b: f32, d: f32| *v = if v.is_finite() { v.clamp(a, b) } else { d };
    c(&mut self.wide, 5.0, 15.0, d.wide); c(&mut self.arm, 0.0, 25.0, d.arm); c(&mut self.lift, 0.0, 12.0, d.lift); c(&mut self.tilt, -60.0, 60.0, d.tilt); c(&mut self.reach, 0.0, 15.0, d.reach); self.turn %= 4;
} }
#[derive(Default)]
pub struct State { /// steamvr, controller, on, or nothing while it is off.
    pub state: &'static str, gear: Vec<(char, String, u8)> }
pub fn json(t: &State, _: &Cfg) -> Value { j!({"state": t.state, "gear": t.gear}) }
pub fn command(_: &Shared, _: &str, _: &Value) {}
/// Only looks after what the page says. The watch itself lives on the SteamVR thread.
pub fn run(sh: Shared) {
    if cfg!(feature = "quest") { return; }
    loop {
        std::thread::sleep(Duration::from_secs(1)); let on = sh.settings.lock().unwrap().x.watch.on; let mut l = sh.live.lock().unwrap();
        if !on { l.x.watch.state = ""; } else if l.vr_idle.is_none() { l.x.watch.state = "steamvr"; }
        if l.x.watch.gear != l.gear { l.x.watch.gear = l.gear.clone(); }
    }
}
/// What this area does in SteamVR. See vrkit.rs.
#[cfg(not(feature = "quest"))]
pub fn guest() -> Option<Box<dyn crate::vrkit::Guest>> { Some(Box::new(worn::Watch::default())) }
#[cfg(not(feature = "quest"))]
pub use worn::{plain, colors, Shape};
#[cfg(not(feature = "quest"))]
mod worn {
    use super::Cfg;
    use crate::engine::Shared;
    use crate::lines::Ctx;
    use crate::live::Live;
    use crate::panel::{self, bright, facing, font, mix, mul, place, point, rgb, seen, tip, Paint, Pic, Rgb, Tip, HEART, M};
    use crate::settings::{Settings, Wrist};
    use crate::vrkit::{Guest, Snap, Spot, Stage};
    use serde_json::json as j;
    use std::time::{Duration, Instant};
    /// The picture in units. It is about 9 cm wide, so a button is more than a fingertip.
    pub const W: f32 = 240.0; pub const H: f32 = 204.0;
    #[derive(Clone, Copy, PartialEq, Debug, Default)]
    pub enum Page { #[default] Home, Music, People, Body }
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub enum Id { Page(Page), Afk, Mic, Back, Play, Skip, Say(usize), More }
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub enum Shape { Heart, Play, Pause, Skip, Back, Battery(u8), Person(bool), World, Drop, Bell }
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Tone { Ink, Dim, Accent, Heart }
    #[derive(Clone, PartialEq, Debug)]
    pub struct Key { pub id: Id, pub at: [f32; 4], pub text: String, shape: Option<Shape>, tab: bool, lit: bool }
    #[derive(Clone, PartialEq, Debug)]
    struct Word { t: String, x: f32, y: f32, size: f32, bold: bool, tone: Tone, side: f32, room: f32 }
    #[derive(Clone, PartialEq, Debug, Default)]
    pub struct View { words: Vec<Word>, shapes: Vec<(Shape, f32, f32, f32)>, bar: Option<(f32, f32)>, pub keys: Vec<Key> }
    /// Everything the pages can show, copied out so no lock is held while drawing.
    #[derive(Clone, PartialEq, Debug, Default)]
    pub struct Facts { pub time: (String, String), pub date: String, pub bpm: Option<u16>, pub gear: Vec<(char, String, u8)>, pub news: String, pub away: bool, pub sending: bool, pub title: String, pub artist: String, pub playing: bool, pub spot: bool, /// How far the song is, in 40 steps, so it is not drawn all the time.
        pub song: Option<u8>, pub world: String, pub people: usize, /// Minutes in this world.
        pub here: i64, pub phrases: Vec<String>, pub posture: String, pub steps: String }
    /// Letters the watch can draw. Wide Latin ones become normal ones, and the rest is left out.
    pub fn plain(t: &str) -> String { let f = font(false); let s: String = t.chars().map(|c| match c as u32 { n @ 0xff01..=0xff5e => char::from_u32(n - 0xfee0).unwrap_or(' '), 0x3000 => ' ', _ => c }).map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| *c == ' ' || (!c.is_control() && f.lookup_glyph_index(*c) != 0)).collect(); s.split_whitespace().collect::<Vec<_>>().join(" ") }
    fn or(t: String, other: &str) -> String { if t.is_empty() { other.into() } else { t } }
    pub fn colors(s: &Settings) -> Paint { let c = |h: &str, d| rgb(h).unwrap_or(d); Paint { back: c(&s.theme.bg, [23, 24, 27]), ink: c(&s.theme.text, [237, 237, 240]), accent: c(&s.theme.accent, [201, 184, 255]) } }
    /// Day number to weekday, month and day. Day 0 was Thursday, January 1, 1970.
    fn date(day: i64) -> String {
        let z = day + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097); let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let _ = era;
        let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 2 } else { mp - 10 }); let w = ["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"][day.rem_euclid(7) as usize]; let m = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"][m.clamp(0, 11) as usize]; format!("{w}, {m} {d}")
    }
    pub fn facts(l: &Live, s: &Settings, now: Instant) -> Facts {
        let o = crate::opts::Opts(&s.opts); let (h, m) = crate::win::clock(); let time = if o.b("t_24") { (format!("{h:02}:{m:02}"), String::new()) } else { (format!("{}:{m:02}", if h % 12 == 0 { 12 } else { h % 12 }), if h < 12 { "AM" } else { "PM" }.into()) };
        // The same choice between the two players as the hotkeys make.
        let spot = !l.spot.title.is_empty() && (l.media.title.is_empty() || (l.spot.playing && !l.media.playing)); let g = if spot { &l.spot } else { &l.media }; let has = !g.title.is_empty();
        let c = Ctx { s, l, now, vr: true, short: false, song: 0, tight: 0 }; let part = |id: &str| plain(&crate::pose::line(id, &c).unwrap_or_default());
        let mut gear: Vec<(char, String, u8)> = l.gear.iter().take(12).map(|g| (g.0, plain(&crate::compose::clip(&g.1, 20)), g.2)).collect(); gear.sort_by_key(|g| (['h', 'c', 't'].iter().position(|k| *k == g.0), g.1 != "left", g.2));
        let news = l.x.alert.last.as_ref().filter(|a| now.duration_since(a.2) < Duration::from_secs(300)).map(|a| crate::alert::tidy(a.0, &a.1)).unwrap_or_default();
        Facts { time, date: date(crate::win::day()), bpm: if l.hr.fresh(now, o.n("h_gone")) { l.hr.bpm(now, o.b("h_smooth"), o.n("h_fix")) } else { None }, gear, news, away: l.away, sending: s.sending, title: if has { or(plain(&crate::compose::clip(&g.title, 60)), "Playing now") } else { String::new() }, artist: plain(&crate::compose::clip(&g.artist, 60)), playing: g.playing, spot,
            song: (has && g.dur > 1.0).then(|| ((g.position(now) / g.dur).clamp(0.0, 1.0) * 40.0) as u8), world: if l.radar.world.is_empty() { String::new() } else { or(plain(&crate::compose::clip(&l.radar.world, 60)), "This world") }, people: l.radar.people.len(), here: (h as i64 * 60 + m as i64 - l.radar.entered / 60).rem_euclid(1440),
            phrases: s.x.talk.phrases.iter().filter(|p| !p.text.trim().is_empty()).take(60).map(|p| p.text.clone()).collect(), posture: part("posture"), steps: part("steps") }
    }
    /// A length of text that fits on a line without getting tiny.
    fn cut(t: &str, size: f32, bold: bool, room: f32) -> String { if Pic::wide(t, size, bold) <= room { return t.into(); } let mut c: Vec<char> = t.chars().collect(); while !c.is_empty() && Pic::wide(&(c.iter().collect::<String>() + "…"), size, bold) > room { c.pop(); } c.iter().collect::<String>().trim_end().to_string() + "…" }
    const TALL: f32 = 40.0;
    fn key(id: Id, x: f32, y: f32, w: f32, t: &str) -> Key { Key { id, at: [x, y, w, TALL], text: t.into(), shape: None, tab: false, lit: false } }
    /// `said` is the phrase that was just sent.
    pub fn view(k: &Facts, page: Page, shelf: usize, said: Option<usize>) -> View {
        let mut v = View::default(); let mut word = |t: &str, x: f32, y: f32, size: f32, bold: bool, tone: Tone, side: f32, room: f32| if !t.is_empty() { v.words.push(Word { t: cut(t, size, bold, room), x, y, size, bold, tone, side, room }) };
        match page {
            Page::Home => {
                word(&k.time.0, 14.0, 48.0, 42.0, true, Tone::Ink, 0.0, 140.0); word(&k.time.1, 19.0 + Pic::wide(&k.time.0, 42.0, true), 48.0, 15.0, true, Tone::Dim, 0.0, 40.0);
                if k.news.is_empty() { word(&k.date, 14.0, 68.0, 13.5, false, Tone::Dim, 0.0, 212.0); } else { word(&k.news, 14.0, 68.0, 13.5, true, Tone::Accent, 0.0, 212.0); }
                if let Some(b) = k.bpm { word(&b.to_string(), 226.0, 34.0, 20.0, true, Tone::Ink, 1.0, 40.0); }
                // Headset, both controllers, and the tracker that is lowest.
                let mut g: Vec<(&str, u8)> = vec![]; if let Some(h) = k.gear.iter().find(|g| g.0 == 'h') { g.push(("Headset", h.2)); } for (n, t) in [("left", "Left"), ("right", "Right")] { if let Some(c) = k.gear.iter().find(|g| g.0 == 'c' && g.1 == n) { g.push((t, c.2)); } } if let Some(t) = k.gear.iter().filter(|g| g.0 == 't').map(|g| g.2).min() { g.push(("Trackers", t)); }
                let step = 212.0 / g.len().max(3) as f32; for (i, (n, p)) in g.iter().enumerate() { let x = 14.0 + step * i as f32; word(n, x, 85.0, 11.0, false, Tone::Dim, 0.0, step - 4.0); word(&format!("{p}%"), x + 21.0, 100.0, 13.0, true, if *p <= 20 { Tone::Heart } else { Tone::Ink }, 0.0, step - 22.0); v.shapes.push((Shape::Battery(*p), x, 90.0, 16.0)); }
                if k.bpm.is_some() { v.shapes.push((Shape::Heart, 226.0 - Pic::wide(&k.bpm.unwrap_or(0).to_string(), 20.0, true) - 23.0, 19.0, 17.0)); }
                let mut a = key(Id::Afk, 10.0, 108.0, 107.0, if k.away { "I'm back" } else { "Go AFK" }); a.lit = k.away; v.keys.push(a); v.keys.push(key(Id::Mic, 123.0, 108.0, 107.0, "Mute mic"));
            }
            Page::Music => {
                if k.title.is_empty() { word("Nothing playing", 120.0, 44.0, 18.0, true, Tone::Ink, 0.5, 212.0); word("Start a song on your PC", 120.0, 66.0, 13.5, false, Tone::Dim, 0.5, 212.0); }
                else { word(&k.title, 14.0, 34.0, 19.0, true, Tone::Ink, 0.0, 212.0); word(&k.artist, 14.0, 55.0, 14.0, false, Tone::Dim, 0.0, 212.0); v.bar = k.song.map(|p| (76.0, p as f32 / 40.0)); }
                for (i, (id, s)) in [(Id::Back, Shape::Back), (Id::Play, if k.playing { Shape::Pause } else { Shape::Play }), (Id::Skip, Shape::Skip)].into_iter().enumerate() { if !k.title.is_empty() { let mut b = key(id, 10.0 + 75.33 * i as f32, 98.0, 69.33, ""); b.at[3] = 50.0; b.shape = Some(s); v.keys.push(b); } }
            }
            Page::People => {
                if k.world.is_empty() { word("Not in a world", 14.0, 26.0, 16.0, true, Tone::Ink, 0.0, 212.0); } else { word(&k.world, 14.0, 26.0, 16.0, true, Tone::Ink, 0.0, 212.0); }
                let time = if k.here < 60 { format!("{} min here", k.here) } else { format!("{} h {} min here", k.here / 60, k.here % 60) }; let sub = if !k.sending { "Sending to VRChat is off".into() } else if k.world.is_empty() { String::new() } else { format!("{} {}, {time}", k.people, if k.people == 1 { "person" } else { "people" }) }; word(&sub, 14.0, 46.0, 13.5, false, if k.sending { Tone::Dim } else { Tone::Heart }, 0.0, 212.0);
                if k.phrases.is_empty() { word("Add quick phrases on your PC", 120.0, 100.0, 13.5, false, Tone::Dim, 0.5, 212.0); }
                let n = k.phrases.len(); let each = if n > 4 { 3 } else { 4 }; let first = shelf % n.div_ceil(each).max(1) * each; let spot = |i: usize| (10.0 + 113.0 * (i % 2) as f32, 58.0 + 46.0 * (i / 2) as f32);
                for (i, t) in k.phrases.iter().enumerate().skip(first).take(each) { let (x, y) = spot(i - first); let mut b = key(Id::Say(i), x, y, 107.0, &cut(&or(plain(t), "Phrase"), 14.0, true, 91.0)); if said == Some(i) { b.lit = true; b.text = "Sent".into(); } v.keys.push(b); } if n > 4 { let (x, y) = spot(3); v.keys.push(key(Id::More, x, y, 107.0, "More")); }
            }
            Page::Body => {
                let t: Vec<_> = k.gear.iter().filter(|g| g.0 == 't').collect(); let head = [&k.posture, &k.steps]; let mut y = 32.0; for (i, h) in head.into_iter().filter(|h| !h.is_empty()).enumerate() { word(h, 14.0, y, if i == 0 { 20.0 } else { 16.0 }, true, if i == 0 { Tone::Ink } else { Tone::Dim }, 0.0, 212.0); y += 24.0; }
                if y < 40.0 && t.is_empty() { word("Nothing to show yet", 120.0, 62.0, 16.0, true, Tone::Ink, 0.5, 212.0); word("Posture and steps show up here", 120.0, 84.0, 12.5, false, Tone::Dim, 0.5, 220.0); }
                for (i, g) in t.iter().take(6).enumerate() { let (x, y) = (14.0 + 109.0 * (i % 2) as f32, y + 6.0 + 26.0 * (i / 2) as f32); let mut n = g.1.clone(); if let Some(c) = n.get(..1).map(|c| c.to_uppercase()) { n.replace_range(..1, &c); } word(&n, x, y, 13.0, false, Tone::Dim, 0.0, 69.0); word(&format!("{}%", g.2), x + 99.0, y, 13.0, true, if g.2 <= 20 { Tone::Heart } else { Tone::Ink }, 1.0, 36.0); }
            }
        }
        for (i, (p, n)) in [(Page::Home, "Home"), (Page::Music, "Music"), (Page::People, "People"), (Page::Body, "Body")].into_iter().enumerate() { let mut t = key(Id::Page(p), 10.0 + 55.5 * i as f32, 155.0, 53.5, n); t.tab = true; t.lit = p == page; v.keys.push(t); }
        v
    }
    /// Fills a shape with straight edges.
    fn poly(c: &mut Pic, p: &[[f32; 2]], col: Rgb) {
        let s = panel::S; let (lo, hi) = p.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(a, b), q| ([a[0].min(q[0]), a[1].min(q[1])], [b[0].max(q[0]), b[1].max(q[1])]));
        for y in (lo[1] * s).max(0.0) as usize..((hi[1] * s).ceil() as usize).min(c.h) { for x in (lo[0] * s).max(0.0) as usize..((hi[0] * s).ceil() as usize).min(c.w) {
            let mut n = 0; for q in 0..9 { let (px, py) = ((x as f32 + (q % 3) as f32 / 3.0 + 0.17) / s, (y as f32 + (q / 3) as f32 / 3.0 + 0.17) / s); let mut inside = false; let mut k = p.len() - 1; for i in 0..p.len() { let (a, b) = (p[i], p[k]); if (a[1] > py) != (b[1] > py) && px < (b[0] - a[0]) * (py - a[1]) / (b[1] - a[1]) + a[0] { inside = !inside; } k = i; } n += inside as u32; }
            if n > 0 { c.dot(x, y, col, n as f32 / 9.0); } } }
    }
    impl Shape {
        /// Draws it into a square with its top left corner at x, y.
        pub fn draw(self, c: &mut Pic, x: f32, y: f32, z: f32, col: Rgb, gap: Rgb) {
            let at = |p: &[[f32; 2]]| p.iter().map(|q| [x + q[0] * z, y + q[1] * z]).collect::<Vec<_>>(); let mut boxed = |r: [f32; 4], round: f32, col: Rgb| c.boxed([x + r[0] * z, y + r[1] * z, r[2] * z, r[3] * z], round * z, col, 1.0);
            match self {
                Shape::Heart => { let p: Vec<[f32; 2]> = (0..48).map(|i| { let t = i as f32 / 48.0 * std::f32::consts::TAU; [0.5 + t.sin().powi(3) * 0.47, 0.46 - (13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos()) / 34.0] }).collect(); poly(c, &at(&p), col); }
                Shape::Play => poly(c, &at(&[[0.2, 0.08], [0.9, 0.5], [0.2, 0.92]]), col),
                Shape::Pause => { boxed([0.16, 0.1, 0.24, 0.8], 0.07, col); boxed([0.6, 0.1, 0.24, 0.8], 0.07, col); }
                Shape::Skip => { boxed([0.78, 0.12, 0.15, 0.76], 0.05, col); poly(c, &at(&[[0.1, 0.12], [0.74, 0.5], [0.1, 0.88]]), col); }
                Shape::Back => { boxed([0.07, 0.12, 0.15, 0.76], 0.05, col); poly(c, &at(&[[0.9, 0.12], [0.26, 0.5], [0.9, 0.88]]), col); }
                Shape::Battery(p) => { boxed([0.0, 0.05, 0.92, 0.6], 0.14, col); boxed([0.9, 0.22, 0.12, 0.26], 0.05, col); boxed([0.08, 0.13, 0.76, 0.44], 0.08, gap); boxed([0.13, 0.18, 0.66 * (p.min(100) as f32 / 100.0).max(0.08), 0.34], 0.05, if p <= 20 { HEART } else { col }); }
                Shape::Person(plus) => { boxed([0.24, 0.06, 0.36, 0.36], 0.18, col); boxed([0.1, 0.5, 0.64, 0.62], 0.3, col); boxed([0.0, 0.92, 1.0, 0.25], 0.0, gap); boxed([0.68, 0.24, 0.32, 0.09], 0.03, col); if plus { boxed([0.795, 0.125, 0.09, 0.32], 0.03, col); } }
                Shape::World => { boxed([0.04, 0.04, 0.92, 0.92], 0.46, col); boxed([0.12, 0.12, 0.76, 0.76], 0.38, gap); boxed([0.3, 0.06, 0.4, 0.88], 0.2, col); boxed([0.375, 0.12, 0.25, 0.76], 0.125, gap); boxed([0.08, 0.46, 0.84, 0.08], 0.0, col); }
                Shape::Drop => { let p: Vec<[f32; 2]> = std::iter::once([0.5, 0.02]).chain((0..=24).map(|i| { let t = (-0.12 + i as f32 / 24.0 * 1.24) * std::f32::consts::PI; [0.5 + 0.33 * t.cos(), 0.62 + 0.33 * t.sin()] })).collect(); poly(c, &at(&p), col); }
                Shape::Bell => { boxed([0.4, 0.02, 0.2, 0.2], 0.1, col); boxed([0.2, 0.12, 0.6, 0.9], 0.3, col); boxed([0.0, 0.76, 1.0, 0.3], 0.0, gap); boxed([0.08, 0.68, 0.84, 0.1], 0.05, col); boxed([0.38, 0.82, 0.24, 0.14], 0.07, col); }
            }
        }
    }
    pub fn draw(v: &View, over: Option<Id>, p: &Paint) -> Pic {
        let dim = mix(p.back, p.ink, 0.66); let field = mix(p.back, p.ink, 0.12); let mut c = Pic::new(W, H); c.boxed([0.0, 0.0, W, H], 24.0, p.back, 1.0); let tone = |t| match t { Tone::Ink => p.ink, Tone::Dim => dim, Tone::Accent => p.accent, Tone::Heart => HEART };
        for w in &v.words { c.text(&w.t, w.x, w.y, w.size, w.bold, tone(w.tone), w.side, w.room); }
        for (s, x, y, z) in &v.shapes { s.draw(&mut c, *x, *y, *z, if *s == Shape::Heart { HEART } else { p.ink }, p.back); }
        if let Some((y, k)) = v.bar { c.boxed([14.0, y, 212.0, 7.0], 3.5, field, 1.0); if k > 0.02 { c.boxed([14.0, y, 212.0 * k, 7.0], 3.5, p.accent, 1.0); } }
        for k in &v.keys {
            let near = over == Some(k.id); let [x, y, w, h] = k.at; let base = if k.lit { if k.tab { p.ink } else { p.accent } } else { field }; let base = if near && !(k.tab && k.lit) { mix(base, if bright(base) > 128.0 { [0; 3] } else { [255; 3] }, 0.16) } else { base };
            if !k.tab || k.lit || near { c.boxed(k.at, 12.0, base, 1.0); } let ink = if k.tab && !k.lit { if near { p.ink } else { dim } } else if bright(base) > 128.0 { [0x17, 0x18, 0x1b] } else { [0xf4, 0xf4, 0xf6] };
            if let Some(s) = k.shape { s.draw(&mut c, x + w / 2.0 - 11.0, y + h / 2.0 - 11.0, 22.0, ink, base); } else { c.text(&k.text, x + w / 2.0, y + h / 2.0 + 5.0, if k.tab { 13.0 } else { 14.0 }, !k.tab || k.lit, ink, 0.5, w - 6.0); }
        }
        c
    }
    /// A tap comes from the front, starts on the button, and has to leave before the next one.
    #[derive(Default)]
    pub struct Finger { pub over: Option<Id>, clear: bool }
    #[derive(Clone, Copy, PartialEq, Debug)]
    pub enum Said { Near, Did(Id) }
    impl Finger {
        pub fn step(&mut self, v: &View, tip: Option<Tip>) -> Option<Said> {
            let Some(t) = tip.filter(|t| t.x > -12.0 && t.y > -12.0 && t.x < W + 12.0 && t.y < H + 12.0 && t.z < 0.06 && t.z > -0.05) else { self.over = None; self.clear = false; return None };
            let on = v.keys.iter().find(|k| t.x >= k.at[0] - 2.5 && t.y >= k.at[1] - 2.5 && t.x <= k.at[0] + k.at[2] + 2.5 && t.y <= k.at[1] + k.at[3] + 2.5).map(|k| k.id); let was = std::mem::replace(&mut self.over, on);
            if t.z > 0.018 { self.clear = true; } else if self.clear && t.z < 0.010 { self.clear = false; if let Some(i) = on { return Some(Said::Did(i)); } }
            if on != was && on.is_some() && self.clear { Some(Said::Near) } else { None }
        }
    }
    /// Where the watch lies on the controller. The other side of the wrist is half a turn around the arm. When the Puffco panel is on
    /// the same arm, the watch moves toward the elbow until there is a gap between the two.
    pub fn lies(c: &Cfg, puffco: Option<&Wrist>) -> M {
        let along = |wide: f32, turn: u8, tall: f32| if turn % 2 == 0 { wide / 2.0 } else { wide * tall / 2.0 }; let mut arm = c.arm;
        if let Some(p) = puffco.filter(|p| p.on && p.right == c.right) { arm = arm.max(p.arm + along(p.wide, p.turn, panel::H / panel::W) + 1.5 + along(c.wide, c.turn, H / W)); }
        let side = if c.inside { -1.0 } else { 1.0 }; panel::watch(&Wrist { on: true, right: c.right, wide: c.wide, arm, off: c.lift, across: 2.0 * side, roll: c.tilt + if c.inside { 180.0 } else { 0.0 }, turn: c.turn, reach: c.reach })
    }
    /// Whether it faces the eyes and is about where they look. Easier to keep than to get, so it does not flicker.
    pub fn looked(there: &M, head: &M, shown: bool) -> bool {
        let at = [there[0][3], there[1][3], there[2][3]]; let l = seen(head, at); let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt().max(0.001);
        facing(there, [head[0][3], head[1][3], head[2][3]]) > if shown { 0.15 } else { 0.3 } && -l[2] / n > if shown { 0.6 } else { 0.72 }
    }
    #[derive(Default)]
    pub struct Watch { page: Page, shelf: usize, said: Option<(usize, Instant)>, finger: Finger, shown: bool, dot: bool, /// What was chosen, read twice a second.
        set: Option<(Cfg, M, Paint, Instant)>, facts: Facts, read: Option<Instant>, drawn: Option<(View, Option<Id>, Paint)>, marked: Option<Paint>, spot: Option<M>, buzz: u8, state: &'static str, count: (u32, u32, Option<Instant>) }
    impl Watch {
        fn hide(&mut self, k: &mut dyn Stage) { if self.shown { if let Some(i) = k.sheet("watch", "Phoenix VR watch", 12) { k.show(i, false); } self.shown = false; } self.unmark(k); self.finger = Finger::default(); self.buzz = 0; self.read = None; }
        fn unmark(&mut self, k: &mut dyn Stage) { if self.dot { if let Some(i) = k.sheet("watchdot", "Phoenix VR watch touch point", 13) { k.show(i, false); } self.dot = false; self.spot = None; } }
        fn say(&mut self, sh: &Shared, t: &'static str) { if self.state != t { self.state = t; } let mut l = sh.live.lock().unwrap(); if l.x.watch.state != t { l.x.watch.state = t; } }
        fn press(&mut self, id: Id, sh: &Shared, now: Instant) {
            match id {
                Id::Page(p) => { self.page = p; self.shelf = 0; } Id::More => self.shelf += 1, Id::Afk => sh.press("afk"), Id::Mic => sh.press("mic"), Id::Play => sh.press("play"), Id::Skip => sh.press("skip"),
                Id::Back => sh.command(&j!({"cmd": if self.facts.spot { "spot" } else { "media" }, "do": "prev"}).to_string()),
                Id::Say(i) => if let Some(t) = self.facts.phrases.get(i) { if self.facts.sending { crate::talk::command(sh, "say", &j!({"text": t})); self.said = Some((i, now)); } },
            }
        }
    }
    impl Guest for Watch {
        fn name(&self) -> &'static str { "watch" }
        fn wants(&self, sh: &Shared) -> bool { sh.settings.lock().unwrap().x.watch.on }
        fn tick(&mut self, k: &mut dyn Stage, s: &Snap, sh: &Shared) -> u64 {
            self.count.0 += 1; let from = *self.count.2.get_or_insert(s.now); if s.now.duration_since(from) > Duration::from_secs(60) { crate::log::write(&format!("watch, last minute: {} looks, {} pictures", self.count.0, self.count.1)); self.count = (0, 0, Some(s.now)); }
            if s.dash { self.hide(k); return 300; }
            if self.set.as_ref().map(|x| s.now.duration_since(x.3) > Duration::from_millis(500)).unwrap_or(true) { let t = sh.settings.lock().unwrap(); let c = t.x.watch.clone(); let at = lies(&c, Some(&t.peak.wrist).filter(|_| t.peak.on)); self.set = Some((c, at, colors(&t), s.now)); }
            let Some((c, at, paint, _)) = self.set.clone() else { return 300 };
            let (Some(arm), Some(head)) = (s.hand(c.right).at, s.head) else { self.hide(k); self.say(sh, "controller"); return 400; };
            let there = mul(&arm, &at); let seen = looked(&there, &head, self.shown);
            // Out of sight there is nothing to do but watch for the arm.
            if !seen && c.look { self.hide(k); if self.state != "on" { self.say(sh, "on"); } return 120; }
            let meters = c.wide / 100.0; let other = s.hand(!c.right).at.filter(|_| seen); let tip = other.map(|o| tip(&there, point(&o, [0.0, 0.0, -c.reach / 100.0]), meters, (W, H)));
            // Often enough to feel live, and seldom while nobody looks.
            if self.read.map(|t| s.now.duration_since(t) > Duration::from_millis(if seen { 250 } else { 2000 })).unwrap_or(true) { self.read = Some(s.now); self.state = "on"; let mut l = sh.live.lock().unwrap(); l.x.watch.state = "on"; let t = sh.settings.lock().unwrap(); self.facts = facts(&l, &t, s.now); }
            if self.said.map(|x| s.now.duration_since(x.1) > Duration::from_millis(1500)).unwrap_or(false) { self.said = None; }
            let mut v = view(&self.facts, self.page, self.shelf, self.said.map(|x| x.0));
            if let Some(x) = self.finger.step(&v, tip) { if c.buzz { self.buzz = if x == Said::Near { 1 } else { 4 }; } if let Said::Did(id) = x { self.press(id, sh, s.now); self.read = None; v = view(&self.facts, self.page, self.shelf, self.said.map(|x| x.0)); } }
            if self.buzz > 0 { self.buzz -= 1; k.buzz(!c.right, 3000); }
            let Some(sheet) = k.sheet("watch", "Phoenix VR watch", 12) else { return 1000 }; let look = (v, self.finger.over, paint);
            // A picture is only made when something on it is different.
            if self.drawn.as_ref() != Some(&look) { k.paint(sheet, &draw(&look.0, look.1, &paint)); self.count.1 += 1; self.drawn = Some(look); }
            let on = |r| if r { Spot::Right } else { Spot::Left }; k.put(sheet, on(c.right), &at, meters); if !self.shown { k.show(sheet, true); self.shown = true; }
            let near = tip.filter(|t| t.z > -0.05 && t.z < 0.10 && t.x > -40.0 && t.y > -40.0 && t.x < W + 40.0 && t.y < H + 40.0);
            if let Some(t) = near { if let Some(i) = k.sheet("watchdot", "Phoenix VR watch touch point", 13) {
                if self.marked != Some(paint) { k.paint(i, &panel::mark(&paint)); self.marked = Some(paint); } let u = meters / W; let spot = mul(&at, &place([(t.x - W / 2.0) * u * 100.0, (H / 2.0 - t.y) * u * 100.0, (t.z.max(0.0) + 0.002) * 100.0], [0.0; 3]));
                if self.spot.map(|o| (0..3).any(|i| (o[i][3] - spot[i][3]).abs() > 0.0005)).unwrap_or(true) { k.put(i, on(c.right), &spot, 0.006); self.spot = Some(spot); } if !self.dot { k.show(i, true); self.dot = true; } } } else { self.unmark(k); }
            if near.is_some() || self.buzz > 0 { 11 } else if seen { 50 } else { 250 }
        }
        fn leave(&mut self, k: &mut dyn Stage, _: &Shared) { self.hide(k); *self = Watch { page: self.page, ..Default::default() }; }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::vrkit::{snap, Fake};
        fn some() -> Facts { Facts { time: ("12:39".into(), "AM".into()), date: "Saturday, December 26".into(), bpm: Some(84), gear: vec![('h', "headset".into(), 82), ('c', "left".into(), 64), ('c', "right".into(), 15), ('t', "left foot".into(), 55), ('t', "right foot".into(), 48), ('t', "waist".into(), 71)], sending: true, title: "Night Drive".into(), artist: "Some Band".into(), playing: true, song: Some(14), world: "Rooftop Lounge".into(), people: 12, here: 84, phrases: ["brb", "one sec", "love this song", "gn", "a much longer phrase that never fits"].map(String::from).to_vec(), ..Default::default() } }
        const ALL: [Page; 4] = [Page::Home, Page::Music, Page::People, Page::Body];
        #[test] fn keys_fit() { for k in [some(), Facts::default()] { for p in ALL { let v = view(&k, p, 0, None); for (n, a) in v.keys.iter().enumerate() { assert!(a.at[0] >= 9.0 && a.at[0] + a.at[2] <= W - 7.0 && a.at[1] + a.at[3] <= H - 8.0, "{a:?}"); for b in &v.keys[n + 1..] { assert!(a.at[0] + a.at[2] <= b.at[0] || b.at[0] + b.at[2] <= a.at[0] || a.at[1] + a.at[3] <= b.at[1] || b.at[1] + b.at[3] <= a.at[1], "{a:?} {b:?}"); } } for w in &v.words { let wide = Pic::wide(&w.t, w.size, w.bold); let x = w.x - wide * w.side; assert!(x >= 8.0 && x + wide <= W - 8.0 && wide <= w.room + 0.5, "{w:?}"); for a in &v.keys { assert!(w.y <= a.at[1] || w.y - w.size > a.at[1] + a.at[3], "{w:?} {a:?}"); } } } }
            let mut seen = vec![]; for s in 0..2 { seen.extend(view(&some(), Page::People, s, None).keys.iter().filter_map(|k| if let Id::Say(i) = k.id { Some(i) } else { None })); } assert_eq!(seen, [0, 1, 2, 3, 4]); }
        #[test] fn dates() { assert_eq!(date(0), "Thursday, January 1"); assert_eq!(date(20000), "Friday, October 4"); assert_eq!(date(19782), "Thursday, February 29"); assert_eq!(date(20088), "Tuesday, December 31"); }
        #[test] fn letters() { assert_eq!(plain("Ｋｏｖａ\u{3000}VR"), "Kova VR"); assert_eq!(plain("🧍 Standing\n 日本"), "Standing"); assert_eq!(plain("日本"), ""); }
        #[test] fn sides() {
            // The arm lies across the chest. On the back the palm is down, inside it is up, and both read left to right for the person looking down.
            let eyes = [0.0, 1.65, 0.0]; for right in [false, true] { let s = if right { 1.0 } else { -1.0 }; let down: M = [[0.0, 0.0, s, 0.0], [s, 0.0, 0.0, 1.2], [0.0, 1.0, 0.0, -0.3]]; let up: M = [[0.0, 0.0, s, 0.0], [-s, 0.0, 0.0, 1.2], [0.0, -1.0, 0.0, -0.3]];
                for (hand, inside) in [(down, false), (up, true)] { let mut c = Cfg { right, inside, tilt: 0.0, ..Default::default() }; let m = mul(&hand, &lies(&c, None)); assert!((m[0][0] - 1.0).abs() < 1e-5 && (m[1][2] - 1.0).abs() < 1e-5, "{right} {inside} {m:?}"); let flat = facing(&m, eyes); c.tilt = 30.0; assert!(facing(&mul(&hand, &lies(&c, None)), eyes) > flat, "{right} {inside}"); } }
        }
        #[test] fn never_on_the_puffco() {
            for turn in 0..4 { for theirs in 0..4 { for wide in [5.0, 9.0, 15.0] { for pw in [6.0, 12.0, 30.0] { for arm in [0.0, 12.0, 25.0] { for inside in [false, true] {
                let c = Cfg { turn, wide, arm, inside, ..Default::default() }; let p = Wrist { on: true, wide: pw, turn: theirs, ..Default::default() }; let ends = |m: &M, w: f32, h: f32| { let z: Vec<f32> = [(-w, -h), (w, -h), (-w, h), (w, h)].iter().map(|(x, y)| point(m, [x / 200.0, y / 200.0, 0.0])[2]).collect(); (z.iter().copied().fold(f32::MAX, f32::min), z.iter().copied().fold(f32::MIN, f32::max)) };
                let (a, b) = (ends(&lies(&c, Some(&p)), wide, wide * H / W), ends(&panel::watch(&p), pw, pw * panel::H / panel::W)); assert!(a.0 >= b.1 + 0.014, "{turn} {theirs} {wide} {pw}: {a:?} {b:?}"); } } } } } }
            let c = Cfg::default(); assert_eq!(lies(&c, Some(&Wrist { on: true, right: true, ..Default::default() })), lies(&c, None), "the other arm"); assert_eq!(lies(&c, Some(&Wrist { on: false, ..Default::default() })), lies(&c, None));
        }
        /// An arm held up in front of the face, and the other controller's tip over a spot on the watch.
        fn scene(c: &Cfg, at: Option<(f32, f32, f32)>) -> Snap {
            let mut s = snap(); let on = lies(c, None); let face: M = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 1.6], [0.0, 0.0, 1.0, -0.4]]; // The watch faces the eyes, so the hand is wherever that puts it.
            let back: M = std::array::from_fn(|i| std::array::from_fn(|j| if j < 3 { on[j][i] } else { -(0..3).map(|k| on[k][i] * on[k][3]).sum::<f32>() })); let hand = mul(&face, &back); s.left.at = Some(hand); s.right.at = None;
            if let Some((x, y, z)) = at { let u = c.wide / 100.0 / W; let p = point(&face, [(x - W / 2.0) * u, (H / 2.0 - y) * u, z]); s.right.at = Some([[1.0, 0.0, 0.0, p[0]], [0.0, 1.0, 0.0, p[1]], [0.0, 0.0, 1.0, p[2] + c.reach / 100.0]]); } s
        }
        #[test] fn worn() {
            let mut set = Settings::default(); set.x.watch.on = true; let c = set.x.watch.clone(); let sh = Shared::new(set); let (mut w, mut k) = (Watch::default(), Fake::default()); assert!(w.wants(&sh)); let mut s = scene(&c, None);
            for _ in 0..200 { let ms = w.tick(&mut k, &s, &sh); assert!(ms >= 40); s.now += Duration::from_millis(ms); } assert_eq!(k.sheets.len(), 1); assert!(k.sheets[0].1); assert_eq!(k.sheets[0].2, 1, "nothing changed, so one picture"); assert_eq!(sh.live.lock().unwrap().x.watch.state, "on");
            let mut poke = |w: &mut Watch, k: &mut Fake, x: f32, y: f32| { for z in [0.05, 0.03, 0.02, 0.005, 0.002, 0.002, 0.03, 0.05] { let mut q = scene(&c, Some((x, y, z))); s.now += Duration::from_millis(11); q.now = s.now; assert_eq!(w.tick(k, &q, &sh), 11); } };
            poke(&mut w, &mut k, 60.0, 128.0); assert!(sh.live.lock().unwrap().away, "Go AFK"); assert!(k.buzzes.len() >= 4 && k.buzzes.iter().all(|r| *r)); assert!(k.sheets[1].1, "the touch point shows"); poke(&mut w, &mut k, 150.0, 175.0); assert!(w.page == Page::People); poke(&mut w, &mut k, 60.0, 78.0); assert_eq!(sh.live.lock().unwrap().x.show.as_ref().map(|x| x.text.clone()), Some("brb".into()));
            // Coming through from behind presses nothing.
            w.tick(&mut k, &scene(&c, None), &sh); let was = w.page; for z in [-0.045, -0.02, 0.0, 0.005, 0.009] { let q = scene(&c, Some((60.0, 175.0, z))); w.tick(&mut k, &q, &sh); } assert!(w.page == was);
            // Looking away hides both and does almost nothing.
            let n = k.sheets[0].2; let mut q = scene(&c, None); q.head = Some([[-1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 1.7], [0.0, 0.0, -1.0, 0.0]]); assert!(w.tick(&mut k, &q, &sh) >= 100); assert!(!k.sheets[0].1 && !k.sheets[1].1); w.tick(&mut k, &q, &sh); assert_eq!(k.sheets[0].2, n);
            sh.settings.lock().unwrap().x.watch.look = false; w.set = None; assert!(w.tick(&mut k, &q, &sh) >= 200); assert!(k.sheets[0].1, "always there when asked"); q.dash = true; w.tick(&mut k, &q, &sh); assert!(!k.sheets[0].1); q.dash = false; q.left.at = None; w.tick(&mut k, &q, &sh); assert_eq!(sh.live.lock().unwrap().x.watch.state, "controller"); w.leave(&mut k, &sh); assert!(!k.sheets[0].1);
        }
        #[test] fn numbers() { let mut c: Cfg = Cfg { wide: f32::NAN, arm: 900.0, tilt: -90.0, turn: 7, ..Default::default() }; c.fix(); assert_eq!((c.wide, c.arm, c.tilt, c.turn), (9.0, 25.0, -60.0, 3)); }
        #[test] fn pictures() {
            let p = Paint { back: [0x14, 0x15, 0x18], ink: [0xed, 0xed, 0xf0], accent: [0xc9, 0xb8, 0xff] }; let light = Paint { back: [0xf4, 0xf4, 0xf2], ink: [0x20, 0x22, 0x28], accent: [0x5b, 0x3b, 0xd0] }; let mut all = vec![]; let f = Facts { posture: "Standing".into(), steps: "1,204 steps".into(), news: "Robin, Sam and 3 more joined".into(), ..some() };
            for (n, g) in ALL.into_iter().enumerate() { all.push((format!("w{n}"), draw(&view(&some(), g, 0, Some(1)), Some(Id::Mic), &p))); all.push((format!("w{n}b"), draw(&view(&f, g, 1, None), Some(Id::Page(Page::Music)), &light))); all.push((format!("w{n}c"), draw(&view(&Facts { time: ("3:07".into(), "PM".into()), date: "Wednesday, September 30".into(), ..Default::default() }, g, 0, None), None, &p))); }
            for (n, c) in all { assert_eq!((c.w, c.h), (480, 408)); if let Ok(d) = std::env::var("PANEL_OUT") { std::fs::write(format!("{d}/{n}.{}x{}.rgba", c.w, c.h), &c.px).unwrap(); } }
        }
    }
}
