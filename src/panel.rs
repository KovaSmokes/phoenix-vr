//! The Puffco panel for the wrist: what is on it, how it is drawn, and what a touch does. wrist.rs puts it into SteamVR.
use std::sync::OnceLock;
use std::time::{Duration, Instant};
pub const W: f32 = 460.0; pub const H: f32 = 400.0; pub const TAG: (f32, f32) = (250.0, 72.0); /// Pixels for each unit, so text stays sharp up close.
pub const S: f32 = 2.0;
/// Heating, saying I'm in and leaving a party take a touch this long. Everything else is a tap.
pub const HOLD: Duration = Duration::from_millis(1000);
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Id { Heat, Stop, Longer, Hotter, Up, Down, Connect, Page(Page), Pick(usize), Preset(usize), Light(usize), Before, More, Lantern, Start, Join, NoThanks, Near, LetIn, NotNow, In, NotMe, Leave }
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Page { #[default] Heat, Presets, Lights, Party }
fn holds(id: Id) -> bool { matches!(id, Id::Heat | Id::In | Id::Leave) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look { Main, Light, Plain, Tab }
#[derive(Clone, PartialEq, Debug)]
pub struct Btn { pub id: Id, pub at: [f32; 4], pub text: String, pub look: Look, pub sub: String, pub colors: Vec<Rgb>, pub picked: bool }
fn b(id: Id, x: f32, y: f32, w: f32, h: f32, t: &str, look: Look) -> Btn { Btn { id, at: [x, y, w, h], text: t.into(), look, sub: String::new(), colors: vec![], picked: false } }
#[derive(Clone, PartialEq, Debug, Default)]
pub struct View { pub big: String, pub head: String, pub lines: Vec<String>, pub bar: Option<f32>, pub btns: Vec<Btn>, pub tag: String, pub hot: bool, /// Which picture of the Peak is next to the buttons. 0 is none.
    pub pic: u32 }
/// What the panel needs to know about the Peak.
#[derive(Clone, Default)]
pub struct Facts { pub on: bool, pub busy: bool, pub word: String, pub hot: bool, pub cooling: bool, pub ready: bool, pub f: Option<i64>, pub goal: Option<i64>, pub left: Option<f64>, pub all: Option<f64>, pub preset: String, pub battery: Option<u8>, pub dabs: u32, pub trouble: String, /// It was hot when the line dropped, so Stop stays there.
    pub lost: bool, /// Which preset is picked, and all four: name, temperature and seconds.
    pub at: usize, pub presets: Vec<(String, Option<i64>, Option<f64>)>, pub looks: Vec<(String, Vec<Rgb>)>, pub party: Crowd, pub pic: u32, /// The Peaks that connected before.
    pub known: Vec<String>, /// A Proxy cannot be given more time or heat yet.
    pub proxy: bool }
/// The party, as far as the panel cares.
#[derive(Clone, Default)]
pub struct Crowd { pub setup: bool, pub state: String, pub msg: String, pub code: String, pub asked: String, pub all: usize, pub inn: usize, pub late: Vec<String>, pub ready: bool, pub dabs: Option<u64>, pub zero: Option<u64>, /// Somebody at the door, and the nearest open party: what to answer with, and the name.
    pub door: Option<(String, String)>, pub near: Option<(String, String)>, /// The preset that heats in the party.
    pub preset: String }
/// What the panel remembers between touches.
#[derive(Default)]
pub struct Mem { pub page: Page, shelf: usize, lantern: bool, /// The lantern was the last thing touched.
    lit: Option<Instant>, was_hot: bool, goal: Option<(i64, Instant)>, pick: Option<(usize, Instant)>, look: Option<(usize, String)>, /// The light each preset had before the panel changed it.
    before: [Option<(String, Vec<Rgb>)>; 4] }
fn time(s: f64) -> String { let s = s.max(0.0).round() as u64; format!("{}:{:02}", s / 60, s % 60) }
pub fn view(k: &Facts, m: &Mem) -> View {
    let mut v = match m.page { Page::Heat => heat(k), Page::Party => party(k), _ if !k.on => heat(k), Page::Presets => presets(k), Page::Lights => lights(k, m) };
    if k.pic > 0 && v.btns.iter().any(|b| b.look != Look::Tab) && (m.page == Page::Heat || !k.on && m.page != Page::Party) { v.pic = k.pic; for b in &mut v.btns { b.at[0] = 142.0 + (b.at[0] - 22.0) * 296.0 / 416.0; b.at[2] *= 296.0 / 416.0; } }
    if !k.trouble.is_empty() { v.head = "Not done".into(); v.lines = vec![k.trouble.clone()]; if v.big.is_empty() { v.btns.clear(); } }
    v.tag = match (k.on, k.f) { (true, Some(f)) => format!("{f}°  {}", k.battery.map(|b| format!("{b}%")).unwrap_or_default()), _ => "Puffco".into() }; v.hot = k.hot;
    for (i, (p, n)) in [(Page::Heat, "Heat"), (Page::Presets, "Presets"), (Page::Lights, "Lights"), (Page::Party, "Party")].into_iter().enumerate() { let mut t = b(Id::Page(p), 22.0 + 106.0 * i as f32, 324.0, 98.0, 54.0, n, Look::Tab); t.picked = p == m.page; v.btns.push(t); } v
}
fn presets(k: &Facts) -> View {
    View { btns: k.presets.iter().take(4).enumerate().map(|(i, (n, f, s))| { let mut x = b(Id::Preset(i), 22.0 + 214.0 * (i % 2) as f32, 22.0 + 146.0 * (i / 2) as f32, 202.0, 134.0, n, Look::Plain); x.sub = [f.map(|f| format!("{f}°F")), s.map(time)].into_iter().flatten().collect::<Vec<_>>().join(", "); x.picked = i == k.at; if k.party.ready && x.picked { x.sub = "You're in with this".into(); } x }).collect(), ..Default::default() }
}
fn lights(k: &Facts, m: &Mem) -> View {
    let mut t: Vec<Btn> = vec![]; let old = m.before.get(k.at).and_then(|b| b.as_ref()); let mut all: Vec<(Id, &str, &[Rgb])> = old.map(|o| (Id::Before, "Before", o.1.as_slice())).into_iter().collect(); all.extend(k.looks.iter().enumerate().map(|(i, l)| (Id::Light(i), l.0.as_str(), l.1.as_slice())));
    let each = if all.len() > 5 { 4 } else { 5 }; let shelf = m.shelf % all.len().div_ceil(each).max(1);
    for (id, n, c) in all.iter().skip(shelf * each).take(each) { let mut x = b(*id, 0.0, 0.0, 0.0, 0.0, n, Look::Plain); x.colors = c.to_vec(); x.picked = matches!(id, Id::Light(_)) && m.look.as_ref().is_some_and(|l| l.0 == k.at && l.1 == *n); t.push(x); }
    if all.len() > 5 { t.push(b(Id::More, 0.0, 0.0, 0.0, 0.0, "More", Look::Plain)); } let mut l = b(Id::Lantern, 0.0, 0.0, 0.0, 0.0, "Lantern", Look::Plain); l.sub = if m.lantern { "Turn off" } else { "Turn on" }.into(); t.push(l);
    for (i, x) in t.iter_mut().enumerate() { x.at = [22.0 + 142.0 * (i % 3) as f32, 54.0 + 130.0 * (i / 3) as f32, 132.0, 120.0]; } View { btns: t, lines: vec![format!("Light for {}", k.preset)], ..Default::default() }
}
fn party(k: &Facts) -> View {
    let p = &k.party; let wide = |id, t: &str, look| b(id, 22.0, 114.0, 416.0, 106.0, t, look); let say = |big: &str, head: &str, l: &[&str], btns| View { big: big.into(), head: head.into(), lines: l.iter().map(|x| x.to_string()).collect(), btns, ..Default::default() };
    if !p.setup { return say("Party", "Not set up yet", &["Add your name on the PC first"], vec![]); }
    if p.state == "joining" { return say("Party", "One moment", &[if p.msg.is_empty() { "Joining" } else { &p.msg }], vec![b(Id::Leave, 22.0, 232.0, 416.0, 76.0, "Hold to leave", Look::Plain)]); }
    if p.state != "in" {
        if !p.asked.is_empty() { return say("Party", "You are invited", &[&format!("Code {}", p.asked)], vec![wide(Id::Join, "Join", Look::Main), b(Id::NoThanks, 22.0, 232.0, 416.0, 76.0, "No thanks", Look::Plain)]); }
        if let Some((_, n)) = &p.near { let mut x = wide(Id::Near, "Join", Look::Main); x.sub = n.clone(); return say("Party", "Open near you", &[n], vec![x, b(Id::Start, 22.0, 232.0, 416.0, 76.0, "Start my own", Look::Plain)]); }
        return say("Party", if p.state == "error" { "Not in a party" } else { "Heat up together" }, &[if p.state == "error" { &p.msg } else { "Start one, then share the link" }], vec![wide(Id::Start, "Start a party", Look::Main)]);
    }
    // Never in the way of stopping or of a countdown.
    if let Some((_, n)) = p.door.as_ref().filter(|_| !k.hot && !k.lost && p.zero.is_none()) { return say("Party", "Wants to join", &[n], vec![wide(Id::LetIn, "Let in", Look::Main), b(Id::NotNow, 22.0, 232.0, 416.0, 76.0, "Not now", Look::Plain)]); }
    let main = if k.hot || k.lost { wide(Id::Stop, "Stop mine", Look::Light) } else if p.ready { wide(Id::NotMe, "Wait, not me", Look::Light) } else if !k.on { if k.busy { wide(Id::Page(Page::Heat), "Finding your Peak", Look::Plain) } else { wide(Id::Connect, "Connect your Peak", Look::Main) } } else { { let mut x = wide(Id::In, "Hold if you're in", Look::Main); x.sub = p.preset.clone(); x } };
    let (big, head) = match p.zero { Some(z) => (format!("{z}"), "Get ready".to_string()), None => (format!("{}/{}", p.inn, p.all), format!("Party {}", p.code)) };
    let wait = if k.hot { k.word.clone() } else if p.zero.is_some() { "Everybody is in".into() } else if p.all < 2 { "Waiting for friends".into() } else if p.late.len() == 1 { format!("Waiting for {}", p.late[0]) } else if p.late.is_empty() { "Everybody is in".into() } else { format!("Waiting for {}", p.late.len()) };
    let dabs = match p.dabs { Some(1) => "1 dab together".into(), Some(n) => format!("{n} dabs together"), None => k.preset.clone() };
    say(&big, &head, &[&wait, &dabs], vec![main, b(Id::Leave, 22.0, 232.0, 416.0, 76.0, "Hold to leave", Look::Plain)])
}
fn heat(k: &Facts) -> View {
    let deg = |f: Option<i64>| f.map(|f| format!("{f}°")).unwrap_or("--".into());
    if !k.on && k.lost { return View { big: "Peak".into(), head: "Lost the line".into(), lines: vec!["Stops once it is back".into(), "or use the Peak's button".into()], btns: vec![b(Id::Stop, 22.0, 120.0, 416.0, 188.0, "Stop", Look::Light)], ..Default::default() }; }
    if !k.on { return View { big: "Peak".into(), head: if k.busy { "One moment".into() } else { "Not connected".into() }, lines: vec![k.word.clone()], btns: if k.busy { vec![] } else if k.known.len() > 1 { let n = k.known.len().min(3); let h = (194.0 - 10.0 * (n - 1) as f32) / n as f32; k.known.iter().take(n).enumerate().map(|(i, t)| b(Id::Pick(i), 22.0, 114.0 + (h + 10.0) * i as f32, 416.0, h, t, if i == 0 { Look::Main } else { Look::Plain })).collect() } else { vec![b(Id::Connect, 22.0, 120.0, 416.0, 188.0, "Connect", Look::Main)] }, ..Default::default() }; }
    if k.hot {
        let bar = if k.ready { match (k.left, k.all) { (Some(l), Some(a)) if a > 0.0 => Some((l / a) as f32), _ => None } } else if k.cooling { None } else { match (k.f, k.goal) { (Some(f), Some(g)) if g > 75 => Some((f - 75) as f32 / (g - 75) as f32), _ => None } };
        return View { big: deg(k.f), head: k.word.clone(), lines: vec![k.goal.filter(|_| !k.cooling).map(|g| format!("of {g}°F")).unwrap_or_default(), if k.ready { k.left.map(|l| format!("{} left", time(l))).unwrap_or_default() } else { k.preset.clone() }], bar: Some(bar.unwrap_or(0.0).clamp(0.0, 1.0)), btns: if k.proxy { vec![b(Id::Stop, 22.0, 132.0, 416.0, 176.0, "Stop", Look::Light)] } else { vec![b(Id::Stop, 22.0, 132.0, 416.0, 88.0, "Stop", Look::Light), b(Id::Longer, 22.0, 232.0, 202.0, 76.0, "+ 15 sec", Look::Plain), b(Id::Hotter, 236.0, 232.0, 202.0, 76.0, "+ 10°", Look::Plain)] }, ..Default::default() };
    }
    View { big: deg(k.f), head: k.word.clone(), lines: vec![match k.goal { Some(g) => format!("{}, {g}°F", k.preset), None => k.preset.clone() }, match k.dabs { 0 => k.battery.map(|b| format!("Battery {b}%")).unwrap_or_default(), 1 => "1 dab today".into(), n => format!("{n} dabs today") }], bar: None,
        btns: vec![b(Id::Heat, 22.0, 114.0, 416.0, 106.0, "Hold to heat", Look::Main), b(Id::Down, 22.0, 232.0, 202.0, 76.0, "- 5°", Look::Plain), b(Id::Up, 236.0, 232.0, 202.0, 76.0, "+ 5°", Look::Plain)], ..Default::default() }
}
/// What the Peak is up to, and the preset that Heat up would use.
pub fn facts(i: &crate::peak::Info, q: &crate::party::Party, setup: bool, m: &mut Mem, now: Instant) -> Facts {
    use crate::peak::{f, word}; let on = i.state == "on" || i.state == "reading"; let n = i.now.as_ref().filter(|_| on); let real = n.and_then(|n| n.profile).and_then(|p| usize::try_from(p).ok()).filter(|p| *p < 4).unwrap_or(0);
    // A press takes a moment to reach the Peak, so the panel shows where it is going until then.
    if m.pick.map(|p| p.0 == real || now.duration_since(p.1) > Duration::from_secs(4)).unwrap_or(false) { m.pick = None; } let at = m.pick.map(|p| p.0).unwrap_or(real); let set = i.copy.as_ref().and_then(|c| c.profiles.get(at));
    let busy = matches!(i.state.as_str(), "scanning" | "connecting") || (on && n.is_none()); let hot = n.map(|n| (7..=9).contains(&n.state)).unwrap_or(false);
    let word = match (i.state.as_str(), n) { (_, Some(n)) => word(n.state).to_string(), ("scanning", _) if !i.found.is_empty() => "Pick your Peak on the PC".into(), ("scanning", _) => "Looking for your Peak".into(), ("error", _) => "Look at the PC to see why".into(), _ if busy => "Connecting".into(), _ => "Hold its button until it glows blue".into() };
    let color = |c: &[String]| c.iter().filter_map(|c| rgb(c)).collect::<Vec<_>>(); let people = q.room["people"].as_array().map(|a| a.as_slice()).unwrap_or(&[]); let late: Vec<String> = people.iter().filter(|p| p["ready"] != true).filter_map(|p| p["name"].as_str()).map(|t| crate::compose::clip(t, 20)).collect();
    let crowd = Crowd { preset: q.preset.and_then(|p| i.copy.as_ref()?.profiles.get(p)).map(|p| format!("{}{}", p.name, p.temp.map(|t| format!(", {}°F", f(t))).unwrap_or_default())).unwrap_or_default(), setup, state: q.state.clone(), msg: q.msg.clone(), code: q.code.clone(), asked: q.asked.clone(), all: people.len(), inn: people.len() - late.len(), late, door: q.at_door().next().map(|(i, n, _)| (i, crate::compose::clip(&n, 20))), near: q.near.iter().find(|n| !n.full).map(|n| (n.id.clone(), crate::compose::clip(&n.name, 20))), ready: q.ready, dabs: q.dabs(), zero: q.zero.map(|z| z.saturating_duration_since(now).as_secs_f64().ceil() as u64) };
    let mut k = Facts { proxy: i.copy.as_ref().is_some_and(|c| c.proxy), pic: i.pic.as_ref().map(|p| p.0).unwrap_or(0), known: i.known.iter().map(|k| crate::compose::clip(if k.name.is_empty() { "Peak Pro" } else { &k.name }, 24)).collect(), at, presets: i.copy.iter().flat_map(|c| &c.profiles).map(|p| (p.name.clone(), p.temp.map(f), p.secs)).collect(), looks: i.looks.iter().map(|l| (l.0.clone(), color(&l.1))).collect(), party: crowd, on: n.is_some(), busy, word, hot, cooling: n.map(|n| n.state == 9).unwrap_or(false), ready: n.map(|n| n.state == 8).unwrap_or(false), f: n.and_then(|n| n.temp).map(f), goal: if hot { n.and_then(|n| n.goal).map(f) } else { None }.or(set.and_then(|p| p.temp).map(f)), left: n.and_then(|n| Some((n.all? - n.gone?).max(0.0))), all: n.and_then(|n| n.all), preset: set.map(|p| p.name.clone()).unwrap_or_default(), battery: n.and_then(|n| n.battery), dabs: i.dabs.last(crate::win::day(), 1), trouble: String::new(), lost: i.lost_hot() };
    if m.goal.map(|g| k.hot || Some(g.0) == k.goal || now.duration_since(g.1) > Duration::from_secs(4)).unwrap_or(false) { m.goal = None; } if let Some(g) = m.goal { k.goal = Some(g.0); }
    // Stop has to be right there the moment it starts.
    if k.hot && if m.page == Page::Party { k.party.state != "in" } else { !m.was_hot } { m.page = Page::Heat; } m.was_hot = k.hot; k
}
/// What a press asks for.
pub enum Order { Peak(crate::peak::Do), Party(crate::party::Ask) }
pub fn press(id: Id, k: &Facts, m: &mut Mem, i: &crate::peak::Info, now: Instant) -> Vec<Order> {
    use crate::{party::Ask, peak::Do}; use serde_json::json; let act = |v| vec![Order::Peak(Do::Act(v))]; let ask = |a| vec![Order::Party(a)];
    m.lit = (id == Id::Lantern).then_some(now);
    match id {
        Id::Pick(n) => i.known.get(n).map(|k| Order::Peak(Do::Pick(k.address.clone(), k.name.clone()))).into_iter().collect(),
        Id::Connect => vec![Order::Peak(Do::Connect)], Id::Heat => act(json!({"do": "heat", "i": k.at})), Id::Stop => act(json!({"do": "stop"})), Id::Longer => act(json!({"do": "longer"})), Id::Hotter => act(json!({"do": "hotter"})),
        Id::Up | Id::Down => { let Some(g) = k.goal else { return vec![] }; let g = step_to(id, g); m.goal = Some((g, now)); act(json!({"do": "profile", "i": k.at, "f": g})) }
        Id::Page(p) => { m.page = p; vec![] } Id::More => { m.shelf += 1; vec![] }
        Id::Preset(n) => { if k.hot || k.party.ready { return vec![]; } m.pick = Some((n, now)); m.goal = None; let mut v = act(json!({"do": "pick", "i": n})); if matches!(k.party.state.as_str(), "in" | "joining") { v.push(Order::Party(Ask::Preset(n))); } v }
        Id::Light(n) => {
            let Some(l) = i.looks.get(n) else { return vec![] }; if k.hot { return vec![]; }
            if m.before[k.at].is_none() { m.before[k.at] = i.copy.as_ref().and_then(|c| c.profiles.get(k.at)?.light.as_ref()).map(|l| (l.raw.clone(), l.colors.iter().filter_map(|c| rgb(c)).collect())); }
            m.look = Some((k.at, l.0.clone())); act(json!({"do": "light", "to": [k.at], "light": l.2}))
        }
        Id::Before => { if k.hot { return vec![]; } let Some(o) = m.before[k.at].take() else { return vec![] }; m.look = None; act(json!({"do": "light", "to": [k.at], "light": {"raw": o.0}})) }
        Id::Lantern => { m.lantern = !m.lantern; act(json!({"do": "lantern", "on": m.lantern})) }
        Id::Start => ask(Ask::New), Id::Join => ask(Ask::Join(k.party.asked.clone())), Id::NoThanks => ask(Ask::NoLink), Id::Near => k.party.near.iter().flat_map(|n| ask(Ask::Near(n.0.clone()))).collect(), Id::LetIn | Id::NotNow => k.party.door.iter().flat_map(|d| ask(Ask::Let(d.0.clone(), id == Id::LetIn))).collect(), Id::In => ask(Ask::Ready(true)), Id::NotMe => ask(Ask::Ready(false)), Id::Leave => ask(Ask::Leave),
    }
}
impl Mem { pub fn hot(&self) -> bool { self.was_hot } }
/// Forgets what was on its way, after the Peak turned it down.
pub fn undo(m: &mut Mem) { if m.lit.take().map(|t| t.elapsed() < Duration::from_secs(6)).unwrap_or(false) { m.lantern = !m.lantern; } m.goal = None; m.pick = None; m.look = None; }
pub fn step_to(id: Id, goal: i64) -> i64 { (goal + if id == Id::Up { 5 } else { -5 }).clamp(400, 620) }
/// A round mark that shows where the touch point is.
pub fn mark(p: &Paint) -> Pic { let mut c = Pic::new(32.0, 32.0); c.boxed([0.0, 0.0, 32.0, 32.0], 16.0, p.back, 1.0); c.boxed([4.0, 4.0, 24.0, 24.0], 12.0, HEART, 1.0); c }
/// Where the other controller's tip is: across and down the panel, and how far in front of it in meters (behind it is less than zero).
#[derive(Clone, Copy, Debug)]
pub struct Tip { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Said { Near(Id), Did(Id), Opened }
#[derive(Default)]
pub struct Touch { pub over: Option<Id>, down: Option<(Option<Id>, Instant)>, clear: bool, pub open: bool, used: Option<Instant> }
impl Touch {
    /// How far a hold has got, from 0 to 1.
    pub fn held(&self, now: Instant) -> f32 { match self.down { Some((Some(i), t)) if holds(i) => (now.duration_since(t).as_secs_f32() / HOLD.as_secs_f32()).min(1.0), _ => 0.0 } }
    /// One look at the tip. A touch only counts when it comes from the front, starts on the button and stays on it.
    pub fn step(&mut self, v: &View, tip: Option<Tip>, now: Instant) -> Option<Said> {
        const NEAR: f32 = 0.06; const IN: f32 = 0.010; const OUT: f32 = 0.018; const PAST: f32 = -0.05;
        let (w, h) = if self.open { (W, H) } else { TAG }; let tip = tip.filter(|t| t.x > -20.0 && t.y > -20.0 && t.x < w + 20.0 && t.y < h + 20.0 && t.z < NEAR && t.z > PAST);
        if self.open && self.down.is_none() && !v.hot && self.used.map(|t| now.duration_since(t) > Duration::from_secs(20)).unwrap_or(true) && tip.is_none() { self.open = false; self.over = None; return None; }
        let Some(t) = tip else { self.clear = false; self.down = None; self.over = None; return None; };
        self.used = Some(now); if t.z > OUT { self.clear = true; self.down = None; }
        if !self.open { if self.clear && t.z < IN { self.open = true; self.clear = false; return Some(Said::Opened); } return None; }
        // Fingers are not exact, so a button also takes the half gap around it.
        let on = v.btns.iter().find(|b| t.x >= b.at[0] - 6.0 && t.y >= b.at[1] - 6.0 && t.x <= b.at[0] + b.at[2] + 6.0 && t.y <= b.at[1] + b.at[3] + 6.0).map(|b| b.id);
        let was = self.over; self.over = on;
        if let Some((id, at)) = self.down { if id != on { self.down = Some((None, at)); } else if let Some(i) = id.filter(|i| holds(*i) && now.duration_since(at) >= HOLD) { self.down = Some((None, at)); return Some(Said::Did(i)); } }
        else if self.clear && t.z < IN { self.clear = false; self.down = Some((on, now)); if let Some(i) = on { return Some(if holds(i) { Said::Near(i) } else { self.down = Some((None, now)); Said::Did(i) }); } }
        if on != was { on.map(Said::Near) } else { None }
    }
    pub fn fold(&mut self) { self.open = false; self.over = None; self.down = None; self.clear = false; }
}
pub type Rgb = [u8; 3];
#[derive(Clone, Copy, PartialEq)]
pub struct Paint { pub back: Rgb, pub ink: Rgb, pub accent: Rgb }
pub fn rgb(h: &str) -> Option<Rgb> { let n = u32::from_str_radix(h.strip_prefix('#')?, 16).ok()?; Some([(n >> 16) as u8, (n >> 8) as u8, n as u8]) }
pub fn bright(c: Rgb) -> f32 { 0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32 }
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb { std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8) }
pub use crate::peak::Pic;
pub fn font(bold: bool) -> &'static fontdue::Font { static F: OnceLock<[fontdue::Font; 2]> = OnceLock::new(); let f = F.get_or_init(|| [&include_bytes!("fonts/geist-400.ttf")[..], &include_bytes!("fonts/geist-600.ttf")[..]].map(|b| fontdue::Font::from_bytes(b, fontdue::FontSettings { scale: 60.0, ..Default::default() }).expect("font"))); &f[bold as usize] }
impl Pic {
    pub fn new(w: f32, h: f32) -> Pic { let (w, h) = ((w * S) as usize, (h * S) as usize); Pic { w, h, px: vec![0; w * h * 4] } }
    pub fn dot(&mut self, x: usize, y: usize, c: Rgb, a: f32) { let i = (y * self.w + x) * 4; let p = &mut self.px[i..i + 4]; let b = p[3] as f32 / 255.0; let o = a + b * (1.0 - a); if o <= 0.0 { return; } for k in 0..3 { p[k] = ((c[k] as f32 * a + p[k] as f32 * b * (1.0 - a)) / o) as u8; } p[3] = (o * 255.0) as u8; }
    /// A rounded box that fades through some colors from side to side.
    fn faded(&mut self, r: [f32; 4], round: f32, c: &[Rgb], dark: f32) { for i in 0..self.w { let x = (i as f32 + 0.5) / S; if x < r[0] - 1.0 || x > r[0] + r[2] + 1.0 { continue; } let p = ((x - r[0]) / r[2]).clamp(0.0, 1.0) * (c.len() - 1) as f32; let j = (p as usize).min(c.len() - 1); let col = mix(mix(c[j], c[(j + 1).min(c.len() - 1)], p.fract()), [0; 3], dark); self.strip(r, round, col, i); } }
    fn strip(&mut self, r: [f32; 4], round: f32, c: Rgb, px: usize) { let [x, y, w, h] = r.map(|v| v * S); let round = round * S; for py in (y.max(0.0) as usize)..((y + h).ceil() as usize).min(self.h) { let dx = (px as f32 + 0.5 - x - w / 2.0).abs() - (w / 2.0 - round); let dy = (py as f32 + 0.5 - y - h / 2.0).abs() - (h / 2.0 - round); let a = (0.5 - (dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - round)).clamp(0.0, 1.0); if a > 0.0 { self.dot(px, py, c, a); } } }
    /// A rounded box, drawn only up to `cut` across, for the part of a hold that is done.
    pub fn boxed(&mut self, r: [f32; 4], round: f32, c: Rgb, cut: f32) {
        let [x, y, w, h] = r.map(|v| v * S); let round = (round * S).min(w / 2.0).min(h / 2.0); let end = x + w * cut;
        for py in (y.floor().max(0.0) as usize)..((y + h).ceil() as usize).min(self.h) { for px in (x.floor().max(0.0) as usize)..(end.ceil().max(0.0) as usize).min(self.w) {
            let (cx, cy) = (px as f32 + 0.5, py as f32 + 0.5); let dx = (cx - x - w / 2.0).abs() - (w / 2.0 - round); let dy = (cy - y - h / 2.0).abs() - (h / 2.0 - round); let d = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - round;
            let a = (0.5 - d).clamp(0.0, 1.0) * (end - cx + 0.5).clamp(0.0, 1.0); if a > 0.0 { self.dot(px, py, c, a); } } }
    }
    pub fn wide(t: &str, size: f32, bold: bool) -> f32 { let f = font(bold); let mut last = None; t.chars().map(|c| { let k = last.and_then(|l| f.horizontal_kern(l, c, size * S)).unwrap_or(0.0); last = Some(c); k + f.metrics(c, size * S).advance_width }).sum::<f32>() / S }
    /// Text with its baseline at y. Side is 0 for left, 0.5 for the middle and 1 for right. It shrinks when it does not fit in `room`.
    pub fn text(&mut self, t: &str, x: f32, y: f32, size: f32, bold: bool, c: Rgb, side: f32, room: f32) {
        let mut size = size; let w = Pic::wide(t, size, bold); if w > room { size *= room / w; } let mut at = (x - Pic::wide(t, size, bold) * side) * S; let f = font(bold); let mut last = None;
        for ch in t.chars() { at += last.and_then(|l| f.horizontal_kern(l, ch, size * S)).unwrap_or(0.0); last = Some(ch); let (m, b) = f.rasterize(ch, size * S); let (gx, gy) = ((at + m.xmin as f32).round() as i32, (y * S).round() as i32 - m.height as i32 - m.ymin);
            for j in 0..m.height { for i in 0..m.width { let a = b[j * m.width + i]; let (px, py) = (gx + i as i32, gy + j as i32); if a > 0 && px >= 0 && py >= 0 && (px as usize) < self.w && (py as usize) < self.h { self.dot(px as usize, py as usize, c, a as f32 / 255.0); } } } at += m.advance_width; }
    }
}
pub const HEART: Rgb = [0xff, 0x94, 0xb8];
/// The panel with the picture of the Peak on it.
pub fn draw_with(v: &View, k: &Touch, p: &Paint, now: Instant, pic: Option<&Pic>) -> Pic {
    let mut c = draw(v, k, p, now); let Some(q) = pic.filter(|_| k.open && v.pic > 0) else { return c }; let (bx, by, bw, bh) = (20.0 * S, 124.0 * S, 112.0 * S, 186.0 * S); let k = (bw / q.w as f32).min(bh / q.h as f32); let (w, h) = (q.w as f32 * k, q.h as f32 * k); let (x0, y0) = ((bx + (bw - w) / 2.0) as usize, (by + (bh - h) / 2.0) as usize);
    for y in 0..h as usize { for x in 0..w as usize { let i = ((y as f32 / k) as usize).min(q.h - 1) * q.w + ((x as f32 / k) as usize).min(q.w - 1); let s = &q.px[i * 4..i * 4 + 4]; if s[3] > 0 && x0 + x < c.w && y0 + y < c.h { c.dot(x0 + x, y0 + y, [s[0], s[1], s[2]], s[3] as f32 / 255.0); } } } c
}
pub fn draw(v: &View, k: &Touch, p: &Paint, now: Instant) -> Pic {
    let dim = mix(p.back, p.ink, 0.66); let field = mix(p.back, p.ink, 0.12);
    if !k.open { let (w, h) = TAG; let mut c = Pic::new(w, h); c.boxed([2.0, 2.0, w - 4.0, h - 4.0], 34.0, if v.hot { HEART } else { field }, 1.0); c.text(&v.tag, w / 2.0, 47.0, 31.0, true, if v.hot { [0x20, 0x10, 0x16] } else { p.ink }, 0.5, w - 36.0); return c; }
    let mut c = Pic::new(W, H); c.boxed([0.0, 0.0, W, H], 34.0, p.back, 1.0);
    if v.big.is_empty() && v.head.is_empty() { for t in &v.lines { c.text(t, W / 2.0, 40.0, 19.0, true, dim, 0.5, 400.0); } }
    else { let room = if v.big.is_empty() { 400.0 } else { 240.0 }; if !v.big.is_empty() { c.text(&v.big, 22.0, 72.0, 54.0, true, p.ink, 0.0, 190.0); } c.text(&v.head, W - 24.0, 40.0, 19.0, true, HEART, 1.0, room); for (i, t) in v.lines.iter().enumerate() { c.text(t, W - 24.0, 65.0 + 24.0 * i as f32, 18.0, false, dim, 1.0, room); } }
    if let Some(b) = v.bar { c.boxed([22.0, 104.0, 416.0, 12.0], 6.0, field, 1.0); if b > 0.03 { c.boxed([22.0, 104.0, 416.0 * b, 12.0], 6.0, HEART, 1.0); } }
    for b in &v.btns {
        let over = k.over == Some(b.id); let [x, y, w, h] = b.at; let mid = x + w / 2.0; if b.look == Look::Tab { if b.picked || over { c.boxed(b.at, 15.0, if b.picked { p.ink } else { field }, 1.0); } c.text(&b.text, mid, y + h / 2.0 + 6.0, 18.0, b.picked, if b.picked { p.back } else if over { p.ink } else { dim }, 0.5, w - 10.0); continue; }
        if b.picked { c.boxed([x - 4.0, y - 4.0, w + 8.0, h + 8.0], 24.0, p.accent, 1.0); c.boxed([x - 1.0, y - 1.0, w + 2.0, h + 2.0], 21.0, p.back, 1.0); }
        let base = match b.look { Look::Main => p.accent, Look::Light => p.ink, _ => field }; let base = if over { mix(base, if bright(base) > 128.0 { [0, 0, 0] } else { [255, 255, 255] }, 0.14) } else { base };
        // Names on a light sit on a dark strip, because any color can be behind them.
        if !b.colors.is_empty() { c.faded(b.at, 20.0, &b.colors, if over { 0.25 } else { 0.0 }); c.boxed([x + 8.0, y + h / 2.0 - 19.0, w - 16.0, 38.0], 13.0, [0x14, 0x15, 0x18], 1.0); c.text(&b.text, mid, y + h / 2.0 + 6.0, 18.0, true, [0xf4, 0xf4, 0xf6], 0.5, w - 32.0); continue; }
        c.boxed(b.at, 20.0, base, 1.0); let held = if over && holds(b.id) { k.held(now) } else { 0.0 }; if held > 0.0 { c.boxed(b.at, 20.0, HEART, held); }
        let ink = if bright(if held > 0.5 { HEART } else { base }) > 128.0 { [0x17, 0x18, 0x1b] } else { [0xf4, 0xf4, 0xf6] }; let up = if b.sub.is_empty() { 0.0 } else { 13.0 }; c.text(if held > 0.0 { "Keep holding" } else { &b.text }, mid, y + h / 2.0 + 9.0 - up, 25.0, true, ink, 0.5, w - 24.0); if up > 0.0 { c.text(&b.sub, mid, y + h / 2.0 + 24.0, 18.0, false, if b.look == Look::Plain { dim } else { ink }, 0.5, w - 20.0); }
    }
    c
}
/// A position and direction, the way SteamVR writes them: three rows of four.
pub type M = [[f32; 4]; 3];
pub fn mul(a: &M, b: &M) -> M { std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum::<f32>() + if j == 3 { a[i][3] } else { 0.0 })) }
pub fn point(a: &M, p: [f32; 3]) -> [f32; 3] { std::array::from_fn(|i| a[i][0] * p[0] + a[i][1] * p[1] + a[i][2] * p[2] + a[i][3]) }
/// Where a point is as seen from `a`.
pub fn seen(a: &M, p: [f32; 3]) -> [f32; 3] { let d = [p[0] - a[0][3], p[1] - a[1][3], p[2] - a[2][3]]; std::array::from_fn(|j| (0..3).map(|i| a[i][j] * d[i]).sum()) }
/// Centimeters and degrees to a place: tilt around x, then turn around y, then roll around z.
pub fn place(cm: [f32; 3], deg: [f32; 3]) -> M {
    let [x, y, z] = deg.map(f32::to_radians); let r = |m: [[f32; 3]; 3]| -> M { std::array::from_fn(|i| [m[i][0], m[i][1], m[i][2], 0.0]) };
    let mut m = mul(&mul(&r([[y.cos(), 0.0, y.sin()], [0.0, 1.0, 0.0], [-y.sin(), 0.0, y.cos()]]), &r([[1.0, 0.0, 0.0], [0.0, x.cos(), -x.sin()], [0.0, x.sin(), x.cos()]])), &r([[z.cos(), -z.sin(), 0.0], [z.sin(), z.cos(), 0.0], [0.0, 0.0, 1.0]])); for i in 0..3 { m[i][3] = cm[i] / 100.0; } m
}
/// Lies on the back of the wrist like a watch. SteamVR's controller points along -z with the thumb at +y, so the elbow is at +z
/// and the back of the left hand is at -x, of the right hand at +x. The top of the picture is toward the little finger, the way a watch reads.
pub fn watch(w: &crate::settings::Wrist) -> M {
    let s = if w.right { 1.0 } else { -1.0 }; let on = [[0.0, 0.0, s, 0.0], [0.0, -1.0, 0.0, 0.0], [s, 0.0, 0.0, w.arm / 100.0]];
    mul(&mul(&on, &place([0.0; 3], [w.roll, 0.0, 0.0])), &place([0.0, w.across, w.off], [0.0, 0.0, 90.0 * w.turn as f32]))
}
/// The tip on a panel this many meters wide. `size` is the panel in units.
pub fn tip(panel: &M, p: [f32; 3], meters: f32, size: (f32, f32)) -> Tip { let l = seen(panel, p); let u = size.0 / meters; Tip { x: l[0] * u + size.0 / 2.0, y: size.1 / 2.0 - l[1] * u, z: l[2] } }
/// How directly the panel faces somebody's eyes: 1 is straight on, less than 0 is from behind.
pub fn facing(panel: &M, eyes: [f32; 3]) -> f32 { let l = seen(panel, eyes); let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt(); if n < 0.001 { 0.0 } else { l[2] / n } }
#[cfg(test)]
mod tests {
    use super::*;
    fn some() -> Facts { Facts { on: true, word: "Ready to heat".into(), f: Some(76), goal: Some(510), preset: "Medium".into(), battery: Some(82), dabs: 3, ..Default::default() } }
    /// Moves the tip in from the front at x, y, holds it there, and collects what happened.
    fn poke(k: &mut Touch, v: &View, x: f32, y: f32, ms: u64, t: &mut Instant) -> Vec<Said> { let mut o = vec![]; let mut go = |z: Option<f32>, ms: u64, t: &mut Instant| { let end = *t + Duration::from_millis(ms); while *t < end { *t += Duration::from_millis(11); o.extend(k.step(v, z.map(|z| Tip { x, y, z }), *t)); } }; go(Some(0.04), 60, t); go(Some(0.002), ms, t); go(Some(0.04), 60, t); go(None, 30, t); o }
    #[test] fn touching() {
        let mut t = Instant::now(); let mut k = Touch::default(); let v = view(&some(), &Mem::default()); let did = |o: Vec<Said>| o.into_iter().filter(|s| !matches!(s, Said::Near(_))).collect::<Vec<_>>();
        assert_eq!(did(poke(&mut k, &v, 100.0, 30.0, 100, &mut t)), [Said::Opened]); assert!(k.open);
        assert_eq!(did(poke(&mut k, &v, 200.0, 160.0, 900, &mut t)), [], "a brush does not heat"); assert_eq!(did(poke(&mut k, &v, 200.0, 160.0, 3000, &mut t)), [Said::Did(Id::Heat)], "and a long hold does it once");
        assert_eq!(did(poke(&mut k, &v, 340.0, 270.0, 2000, &mut t)), [Said::Did(Id::Up)]); assert_eq!(did(poke(&mut k, &v, 230.0, 80.0, 500, &mut t)), []);
        // Starting next to the button and sliding onto it, or coming through from behind, is not a press.
        let mut o = vec![]; for i in 0..200 { t += Duration::from_millis(11); o.extend(k.step(&v, Some(Tip { x: 200.0, y: if i < 5 { 90.0 } else { 160.0 }, z: if i < 2 { 0.04 } else { 0.0 } }), t)); } assert_eq!(did(o), []);
        k.step(&v, None, t); let mut o = vec![]; for i in 0..200 { t += Duration::from_millis(11); o.extend(k.step(&v, Some(Tip { x: 200.0, y: 160.0, z: -0.045 + i as f32 * 0.0002 }), t)); } assert_eq!(did(o), [], "from behind");
        // Letting go halfway starts the hold over.
        poke(&mut k, &v, 200.0, 160.0, 600, &mut t); assert_eq!(did(poke(&mut k, &v, 200.0, 160.0, 600, &mut t)), []);
        let hot = view(&Facts { hot: true, ready: true, left: Some(38.0), all: Some(45.0), f: Some(510), word: "Ready, enjoy".into(), ..some() }, &Mem::default()); assert_eq!(did(poke(&mut k, &hot, 200.0, 170.0, 40, &mut t)), [Said::Did(Id::Stop)], "stop is one quick touch");
        for _ in 0..3000 { t += Duration::from_millis(11); k.step(&hot, None, t); } assert!(k.open, "it stays open while hot"); for _ in 0..3000 { t += Duration::from_millis(11); k.step(&v, None, t); } assert!(!k.open);
    }
    #[test] fn places() {
        let m = place([0.0, 3.0, 10.0], [-50.0, 0.0, 0.0]); assert!((m[1][3] - 0.03).abs() < 1e-6); assert!(facing(&m, [0.0, 0.5, 0.35]) > 0.9 && facing(&m, [0.0, -0.5, 0.0]) < 0.0, "it faces up and back, to the eyes");
        let q = place([20.0, 100.0, -30.0], [20.0, 70.0, -10.0]); let w = mul(&q, &m); let mid = point(&w, [0.0, 0.0, 0.01]); let t = tip(&w, mid, 0.16, (W, H)); assert!((t.x - W / 2.0).abs() < 0.1 && (t.y - H / 2.0).abs() < 0.1 && (t.z - 0.01).abs() < 1e-5, "{t:?}");
        let c = tip(&w, point(&w, [0.08, 0.08 * H / W, 0.0]), 0.16, (W, H)); assert!((c.x - W).abs() < 0.1 && c.y.abs() < 0.1, "the top right corner, {c:?}");
    }
    #[test] fn watches() {
        // Somebody checks the time: the forearm lies across the chest, thumb toward them, back of the hand up. They look down at it from +z.
        let left: M = [[0.0, 0.0, -1.0, 0.0], [-1.0, 0.0, 0.0, 1.2], [0.0, 1.0, 0.0, -0.3]]; let right: M = [[0.0, 0.0, 1.0, 0.0], [1.0, 0.0, 0.0, 1.2], [0.0, 1.0, 0.0, -0.3]];
        for (hand, r) in [(left, false), (right, true)] {
            let mut w = crate::settings::Wrist { right: r, roll: 0.0, ..Default::default() }; let m = mul(&hand, &watch(&w)); let col = |m: &M, j: usize| [m[0][j], m[1][j], m[2][j]]; let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5);
            assert!(near(col(&m, 0), [1.0, 0.0, 0.0]) && near(col(&m, 1), [0.0, 0.0, -1.0]) && near(col(&m, 2), [0.0, 1.0, 0.0]), "reads left to right, top away from them, facing up: {m:?}");
            assert!(m[1][3] > 1.24 && (m[0][3].abs() - 0.12).abs() < 1e-5 && (m[0][3] < 0.0) != r, "on top of the wrist, toward the elbow: {m:?}"); let eyes = [0.0, 1.65, 0.0]; let flat = facing(&m, eyes);
            w.roll = 30.0; assert!(facing(&mul(&hand, &watch(&w)), eyes) > flat, "rolling turns it toward the face"); w.turn = 2; assert!(near(col(&mul(&hand, &watch(&crate::settings::Wrist { roll: 0.0, ..w.clone() })), 0), [-1.0, 0.0, 0.0]));
        }
    }
    #[test] fn pages() {
        use crate::{party::{Ask, Party}, peak::{Do, Info}}; let now = Instant::now(); let mut m = Mem::default(); let q = Party::default(); let mut i = Info::default(); i.state = "on".into(); let light = crate::peak::Light { raw: "aa".into(), colors: vec!["#ff0000".into()], ..Default::default() };
        i.copy = Some(crate::peak::Copy { profiles: ["Low", "Medium", "High", "Peak"].iter().enumerate().map(|(k, n)| crate::peak::Profile { name: n.to_string(), temp: Some(255.0 + 10.0 * k as f64), secs: Some(45.0), light: Some(light.clone()), ..Default::default() }).collect(), ..Default::default() });
        i.now = Some(crate::peak::Now { state: 5, temp: Some(24.0), profile: Some(1), ..Default::default() }); i.looks = (0..9).map(|n| (format!("Light {n}"), vec!["#00ff00".into(), "#0000ff".into()], serde_json::json!({"n": n}))).collect();
        let act = |o: Vec<Order>| o.into_iter().map(|o| match o { Order::Peak(Do::Act(v)) => v.to_string(), Order::Peak(_) => "peak".into(), Order::Party(Ask::Preset(n)) => format!("party preset {n}"), Order::Party(Ask::Ready(r)) => format!("ready {r}"), Order::Party(Ask::Leave) => "leave".into(), Order::Party(_) => "party".into() }).collect::<Vec<_>>();
        macro_rules! go { ($id:expr) => {{ let k = facts(&i, &q, true, &mut m, now); act(press($id, &k, &mut m, &i, now)) }} } macro_rules! ids { () => {{ let k = facts(&i, &q, true, &mut m, now); view(&k, &m).btns.iter().map(|b| b.id).collect::<Vec<_>>() }} }
        assert!(go!(Id::Page(Page::Presets)).is_empty()); assert_eq!(ids!().len(), 8); assert_eq!(go!(Id::Preset(3)), [r#"{"do":"pick","i":3}"#]); assert_eq!(go!(Id::Heat), [r#"{"do":"heat","i":3}"#], "the new preset counts right away"); assert_eq!(go!(Id::Up), [r#"{"do":"profile","f":550,"i":3}"#]); assert_eq!(go!(Id::Up), [r#"{"do":"profile","f":555,"i":3}"#], "steps add up");
        go!(Id::Page(Page::Lights)); assert!(ids!().contains(&Id::More) && !ids!().contains(&Id::Before)); assert_eq!(go!(Id::Light(2)), [r#"{"do":"light","light":{"n":2},"to":[3]}"#]); go!(Id::Light(4)); assert!(ids!().contains(&Id::Before)); assert_eq!(go!(Id::Before), [r#"{"do":"light","light":{"raw":"aa"},"to":[3]}"#], "back to the first one, not the one in between");
        let mut seen = vec![]; for _ in 0..3 { seen.extend(ids!()); go!(Id::More); } for n in 0..9 { assert!(seen.contains(&Id::Light(n)), "{n}"); } assert_eq!(go!(Id::Lantern), [r#"{"do":"lantern","on":true}"#]); assert_eq!(go!(Id::Lantern), [r#"{"do":"lantern","on":false}"#]);
        i.now.as_mut().unwrap().state = 7; assert!(ids!().contains(&Id::Stop) && m.page == Page::Heat, "Stop comes up by itself"); go!(Id::Page(Page::Lights)); assert!(m.page == Page::Lights && ids!().contains(&Id::Lantern)); assert!(go!(Id::Light(1)).is_empty() && go!(Id::Preset(0)).is_empty(), "nothing changes while hot"); i.now.as_mut().unwrap().state = 5; go!(Id::Page(Page::Party));
        assert!(ids!().contains(&Id::Start)); let mut q = Party::default(); q.state = "in".into(); q.code = "K7QF2M".into(); q.room = serde_json::json!({"people": [{"name": "Kova", "ready": false, "dabs": 3}, {"name": "Wraith", "ready": true, "dabs": 4}]}); let k = facts(&i, &q, true, &mut m, now); let v = view(&k, &m); assert_eq!((v.big.as_str(), v.lines[0].as_str(), v.lines[1].as_str()), ("1/2", "Waiting for Kova", "7 dabs together")); assert!(holds(Id::In) && holds(Id::Leave) && !holds(Id::NotMe) && !holds(Id::Stop));
        assert_eq!(act(press(Id::In, &k, &mut m, &i, now)), ["ready true"]); assert_eq!(act(press(Id::Preset(0), &k, &mut m, &i, now)), [r#"{"do":"pick","i":0}"#, "party preset 0"]); let k = facts(&i, &q, false, &mut m, now); assert_eq!(view(&k, &m).btns.len(), 4, "only the tabs until there is a name");
        // Somebody at the door gets an answer here, but Stop comes first.
        let mut d = Party::default(); d.state = "in".into(); d.room = serde_json::json!({"people": [{"name": "Kova"}], "door": [{"id": "ab", "name": "Robin"}]}); let k = facts(&i, &d, true, &mut m, now); assert!(view(&k, &m).btns.iter().any(|b| b.id == Id::LetIn)); assert!(matches!(&press(Id::LetIn, &k, &mut m, &i, now)[..], [Order::Party(Ask::Let(x, true))] if x == "ab") && matches!(&press(Id::NotNow, &k, &mut m, &i, now)[..], [Order::Party(Ask::Let(x, false))] if x == "ab"));
        { let k = Facts { hot: true, ..k.clone() }; let v = view(&k, &m); assert!(v.btns.iter().any(|b| b.id == Id::Stop) && !v.btns.iter().any(|b| b.id == Id::LetIn)); }
        let mut o = Party::default(); o.near = vec![crate::party::Near { id: "cd".into(), name: "Robin".into(), ..Default::default() }]; let k = facts(&i, &o, true, &mut m, now); assert!(view(&k, &m).btns.iter().any(|b| b.id == Id::Near) && matches!(&press(Id::Near, &k, &mut m, &i, now)[..], [Order::Party(Ask::Near(x))] if x == "cd"));
        for page in [Page::Heat, Page::Presets, Page::Lights, Page::Party] { m.page = page; for q in [&q, &d, &o, &Party::default()] { let v = view(&facts(&i, q, true, &mut m, now), &m); for (n, a) in v.btns.iter().enumerate() { assert!(a.at[0] >= 20.0 && a.at[0] + a.at[2] <= W - 20.0 && a.at[1] >= 20.0 && a.at[1] + a.at[3] <= H - 20.0, "{a:?}"); for c in &v.btns[n + 1..] { assert!(a.at[0] + a.at[2] <= c.at[0] || c.at[0] + c.at[2] <= a.at[0] || a.at[1] + a.at[3] <= c.at[1] || c.at[1] + c.at[3] <= a.at[1], "{a:?} {c:?}"); } } } }
    }
    #[test] fn pictures() {
        let p = Paint { back: [0x14, 0x15, 0x18], ink: [0xed, 0xed, 0xf0], accent: [0xc9, 0xb8, 0xff] }; let now = Instant::now(); let mut k = Touch::default(); let hot = Facts { hot: true, word: "Heating up".into(), f: Some(312), ..some() };
        let mut all = vec![("tag", draw(&view(&some(), &Mem::default()), &k, &p, now)), ("taghot", draw(&view(&hot, &Mem::default()), &k, &p, now))]; k.open = true; all.push(("idle", draw(&view(&some(), &Mem::default()), &k, &p, now)));
        k.over = Some(Id::Heat); k.down = Some((Some(Id::Heat), now)); all.push(("hold", draw(&view(&some(), &Mem::default()), &k, &p, now + Duration::from_millis(620)))); k.down = None; k.over = Some(Id::Stop); all.push(("heating", draw(&view(&hot, &Mem::default()), &k, &p, now))); k.over = None;
        all.push(("ready", draw(&view(&Facts { ready: true, left: Some(38.0), all: Some(45.0), f: Some(510), word: "Ready, enjoy".into(), ..hot.clone() }, &Mem::default()), &k, &p, now))); all.push(("off", draw(&view(&Facts { word: "Hold its button until it glows blue".into(), ..Default::default() }, &Mem::default()), &k, &p, now))); all.push(("long", draw(&view(&Facts { preset: "Émilie's very long one".into(), ..some() }, &Mem::default()), &k, &p, now)));
        let on = |page| Mem { page, look: Some((1, "Phoenix".into())), ..Default::default() }; let mut f = Facts { at: 1, presets: vec![("Low".into(), Some(490), Some(40.0)), ("Medium".into(), Some(510), Some(45.0)), ("High".into(), Some(530), Some(50.0)), ("Émilie's long one".into(), Some(545), Some(60.0))], looks: [("Phoenix", ["#ff2a00", "#ffc400"]), ("Northern lights", ["#12e2a3", "#5b3bff"]), ("Deep sea", ["#0040ff", "#00ffd0"]), ("Ice", ["#d9f6ff", "#4aa8ff"]), ("Toxic", ["#8fff00", "#00c46a"]), ("Cherry", ["#ff1744", "#ff1744"])].iter().map(|(n, c)| (n.to_string(), c.iter().map(|c| rgb(c).unwrap()).collect())).collect(), party: Crowd { setup: true, state: "in".into(), code: "K7QF2M".into(), all: 4, inn: 3, late: vec!["Wraith".into()], dabs: Some(7), ..Default::default() }, ..some() };
        k.over = None; all.push(("presets", draw(&view(&f, &on(Page::Presets)), &k, &p, now))); all.push(("lights", draw(&view(&f, &on(Page::Lights)), &k, &p, now))); all.push(("party", draw(&view(&f, &on(Page::Party)), &k, &p, now))); f.party.ready = true; f.party.zero = Some(4); all.push(("count", draw(&view(&f, &on(Page::Party)), &k, &p, now)));
        f.party = Crowd { setup: true, ..Default::default() }; all.push(("start", draw(&view(&f, &on(Page::Party)), &k, &p, now))); f.party.asked = "K7QF2M".into(); all.push(("asked", draw(&view(&f, &on(Page::Party)), &k, &p, now))); f.trouble = "Lava lamp and Confetti need newer software on your Peak.".into(); all.push(("trouble", draw(&view(&f, &on(Page::Lights)), &k, &p, now)));
        if let Some(px) = std::env::var("RIG_IN").ok().and_then(|p| std::fs::read(p).ok()) { let pic = Pic { w: 224, h: 404, px }; k.over = None; let base = Facts { pic: 1, ..some() }; for (n, f) in [("pic-idle", base.clone()), ("pic-hot", Facts { hot: true, word: "Heating up".into(), f: Some(312), ..base.clone() }), ("pic-off", Facts { pic: 1, word: "Hold its button until it glows blue".into(), known: vec!["Kovas puffco".into(), "Living room".into(), "Travel Peak".into()], ..Default::default() })] { all.push((n, draw_with(&view(&f, &Mem::default()), &k, &p, now, Some(&pic)))); } }
        for (n, c) in all { assert_eq!(c.px.len(), c.w * c.h * 4); assert!(c.px.chunks(4).any(|p| p[3] == 255)); if let Ok(d) = std::env::var("PANEL_OUT") { std::fs::write(format!("{d}/{n}.{}x{}.rgba", c.w, c.h), &c.px).unwrap(); } }
    }
}
