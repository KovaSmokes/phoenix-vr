use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Feature { pub id: String, pub on: bool, pub vr: bool, pub desk: bool, pub hidden: bool, pub tpl: String, pub flags: Vec<String> }
impl Default for Feature { fn default() -> Self { Feature { id: String::new(), on: false, vr: true, desk: true, hidden: false, tpl: String::new(), flags: vec![] } } }
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Heart { pub kind: String, pub address: String, pub name: String, pub low: u16, pub high: u16, pub t_rest: String, pub t_act: String, pub t_high: String, pub hide: bool, pub arrow: bool, pub smooth: bool, pub avg: bool }
impl Default for Heart { fn default() -> Self { Heart { kind: "whoop".into(), address: String::new(), name: String::new(), low: 70, high: 130, t_rest: "♥ {bpm} chillin".into(), t_act: "♥ {bpm} bpm".into(), t_high: "♥ {bpm} send help".into(), hide: true, arrow: true, smooth: true, avg: false } } }
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct StatusSet { pub name: String, pub messages: Vec<String> }
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Status { pub sets: Vec<StatusSet>, pub active: String, pub cycle: bool, pub every: u32 }
impl Default for Status { fn default() -> Self { Status { sets: vec![StatusSet { name: "Main".into(), messages: vec!["Come say hi~".into(), "Just vibing~".into(), "Good company only~".into()] }], active: String::new(), cycle: true, every: 5 } } }
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Away { pub messages: Vec<String>, pub msg: String, pub auto_min: u32 }
impl Default for Away { fn default() -> Self { Away { messages: vec!["AFK, back soon".into(), "brb, grabbing a snack".into(), "asleep in VR".into()], msg: "AFK, back soon".into(), auto_min: 5 } } }
#[derive(Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Weather { pub label: String, pub lat: f64, pub lon: f64, pub metric: bool }
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AppRule { pub name: String, pub title: bool, pub private: bool, pub alias: String }
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Peak { /// Keeps a session out of the chatbox.
    pub quiet: bool, /// The name in parties, whether the person said they are an adult, and how many seconds this Peak takes to heat up.
    pub nick: String, /// Keeps the dab count out of a session's chatbox.
    pub no_dabs: bool, /// Keeps the inhale seconds out of it.
    pub no_inhale: bool, /// No sparks for a blinker, which is one inhale of 10 seconds.
    pub no_sparks: bool, /// People in the same VRChat lobby can find the party, and theirs show up here.
    pub lobby: bool,
    pub adult: bool, pub warm: Option<f64>, pub alone: bool, pub on: bool, pub address: String, pub name: String, /// Lights and colors the person made and kept.
    pub lights: Vec<serde_json::Value>, pub colors: Vec<String>, pub wrist: Wrist, pub bars: Bars, /// How the picture on the Puffco page moves while it heats up. Empty is nothing picked yet, which looks like rise, and none keeps it still.
    pub heat: String }
impl Peak { pub const HEATS: [&'static str; 7] = ["rise", "lamps", "embers", "pulse", "comet", "flame", "none"];
    pub fn heat(v: &str) -> String { Self::HEATS.iter().find(|x| **x == v).map(|x| x.to_string()).unwrap_or_default() } }
/// How one bar in the chatbox looks. An empty look is the usual one, and no length is 10. The signs are for a look of its own.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Bar { pub look: String, pub long: u8, pub full: String, pub empty: String, pub mark: String }
/// The bars of a Puffco session: heating up, the time that is left, and who in the party is ready.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Bars { pub heat: Bar, pub time: Bar, pub party: Bar }
impl Bars {
    pub const LOOKS: [&'static str; 10] = ["none", "blocks", "smooth", "squares", "dots", "hearts", "stars", "thin", "slider", "own"];
    pub fn fix(&mut self) {
        for b in [&mut self.heat, &mut self.time, &mut self.party] {
            if !Self::LOOKS.contains(&b.look.as_str()) { b.look.clear(); } if b.long != 0 { b.long = b.long.clamp(4, 14); }
            for t in [&mut b.full, &mut b.empty, &mut b.mark] { *t = t.chars().filter(|c| !c.is_control() && !c.is_whitespace()).take(2).collect(); }
        }
    }
}
/// The panel in VR, worn like a watch: which wrist, how wide, and where. Centimeters and degrees.
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Wrist { pub on: bool, pub right: bool, pub wide: f32, /// From the controller toward the elbow, off the skin, and across the arm toward the little finger.
    pub arm: f32, pub off: f32, pub across: f32, /// Around the arm toward the thumb, and quarter turns of the picture.
    pub roll: f32, pub turn: u8, /// How far in front of the other controller the touch point is.
    pub reach: f32 }
impl Default for Wrist { fn default() -> Self { Wrist { on: false, right: false, wide: 12.0, arm: 12.0, off: 5.0, across: 2.0, roll: 10.0, turn: 0, reach: 5.0 } } }
impl Wrist { pub fn fix(&mut self) { let c = |v: &mut f32, a: f32, b: f32, d: f32| *v = if v.is_finite() { v.clamp(a, b) } else { d }; c(&mut self.wide, 6.0, 30.0, 12.0); c(&mut self.arm, -10.0, 30.0, 12.0); c(&mut self.off, 0.0, 20.0, 5.0); c(&mut self.across, -15.0, 15.0, 2.0); c(&mut self.roll, -180.0, 180.0, 10.0); c(&mut self.reach, 0.0, 15.0, 5.0); self.turn %= 4; } }
/// A message with its own hotkey.
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Say { pub id: String, pub text: String, pub keys: String }
/// Decoration around the chatbox: a line above, a line below, and something either side of every line.
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Layout { pub id: String, pub name: String, pub top: String, pub bot: String, pub l: String, pub r: String }
/// The app's own colors. The window works out every other shade from these four.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Theme { pub id: String, pub name: String, pub bg: String, pub panel: String, pub text: String, pub accent: String }
impl Default for Theme { fn default() -> Self { Theme { id: "graphite".into(), name: "Graphite".into(), bg: "#17181b".into(), panel: "#1d1e22".into(), text: "#ededf0".into(), accent: "#c9b8ff".into() } } }
impl Theme {
    fn ok(&self) -> bool { [&self.bg, &self.panel, &self.text, &self.accent].iter().all(|c| c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())) }
    pub fn back(&self) -> (u8, u8, u8, u8) { let n = u32::from_str_radix(self.bg.get(1..).unwrap_or(""), 16).unwrap_or(0x17181b); ((n >> 16) as u8, (n >> 8) as u8, n as u8, 255) }
}
fn one() -> u32 { 1 }
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(default = "one")] pub version: u32, pub opts: serde_json::Map<String, serde_json::Value>, pub apps: Vec<AppRule>, pub layout: Layout, pub my_layouts: Vec<Layout>, pub status_icons: Vec<String>, pub theme: Theme, pub my_themes: Vec<Theme>, pub mono_icons: bool,
    pub sending: bool, pub sep: String, pub scene: String, pub features: Vec<Feature>, pub heart: Heart, pub status: Status, pub away: Away, pub weather: Weather,
    pub time24: bool, pub private_apps: Vec<String>, pub close_to_tray: bool, pub start_windows: bool, pub force_vr: bool, pub auto_update: bool, pub keys: std::collections::BTreeMap<String, String>, pub says: Vec<Say>, /// Songs the person gave a heart, by title and artist. They stay on this PC.
    pub favs: Vec<String>, /// The Puffco page, which stays out of the way until somebody turns it on.
    pub peak: Peak, /// Not a secret. The sign-in itself is kept apart from the settings.
    pub spotify_id: String, pub osc_host: String, pub osc_port: u16,
    /// Everything new since version 2. The window changes it area by area, see x.rs.
    pub x: crate::x::Cfgs,
    /// Goes up when the program changes something itself, and the number of the last copy the window sent. Never saved.
    #[serde(skip)] pub rev: (u64, u64),
}
pub fn default_features() -> Vec<Feature> {
    let f = |id: &str, on: bool, vr: bool, desk: bool, tpl: &str| Feature { id: id.into(), on, vr, desk, hidden: false, tpl: tpl.into(), flags: vec![] };
    // A headset has no PC to read, so those features are left out there.
    if cfg!(feature = "quest") { return vec![f("status", true, true, true, ""), f("heart", true, true, true, ""), f("music", true, true, true, ""), f("battery", true, true, true, ""), f("fps", false, true, true, ""), f("time", true, true, true, ""), f("weather", false, true, true, ""), f("spotify", false, true, true, ""), f("date", false, true, true, ""), f("countdown", false, true, true, ""), f("uptime", false, true, true, ""), f("counter", false, true, true, ""), f("dabs", false, true, true, ""), f("lastfm", false, true, true, ""), f("blank", false, true, true, ""), f("blank2", false, true, true, ""), f("blank3", false, true, true, ""), f("world", false, true, true, "")]; }
    vec![
        f("status", true, true, true, ""), f("heart", true, true, true, ""), f("app", true, true, true, ""), f("music", true, true, true, ""),
        f("spotify", false, true, true, ""), f("pc", true, true, true, ""), f("time", true, true, false, ""), f("weather", false, true, true, ""),
        f("world", false, true, true, ""), f("fps", false, true, true, ""), f("battery", false, true, true, ""), f("net", false, false, true, ""),
        f("tiktok", false, true, true, ""), f("sound", false, true, true, ""), f("dabs", false, true, true, ""), f("voice", false, true, true, ""),
        f("date", false, true, true, ""), f("countdown", false, true, true, ""), f("uptime", false, true, true, ""), f("counter", false, true, true, ""), f("vrtime", false, true, true, ""), f("posture", false, true, true, ""), f("steps", false, true, true, ""),
        f("lastfm", false, true, true, ""), f("volume", false, true, true, ""), f("blank", false, true, true, ""), f("blank2", false, true, true, ""), f("blank3", false, true, true, ""),
    ]
}
/// Features that work in this build. The rest are shown as coming later.
pub const READY: [&str; 27] = ["date", "countdown", "uptime", "counter", "vrtime", "posture", "steps", "lastfm", "volume", "blank", "blank2", "blank3", "dabs", "status", "heart", "app", "music", "pc", "time", "weather", "net", "world", "fps", "battery", "sound", "tiktok", "spotify"];
impl Default for Settings {
    fn default() -> Self {
        Settings { version: 2, opts: Default::default(), apps: vec![], layout: Layout { id: "plain".into(), name: "Plain".into(), ..Default::default() }, my_layouts: vec![], status_icons: vec!["💬".into()], theme: Theme::default(), my_themes: vec![], mono_icons: false, sending: true, sep: "\n".into(), scene: "hang".into(), features: default_features(), heart: Heart::default(), status: Status::default(), away: Away::default(), weather: Weather::default(),
            time24: false, private_apps: vec![], close_to_tray: false, start_windows: false, force_vr: false, auto_update: true, keys: Default::default(), says: vec![], favs: vec![], peak: Peak::default(), spotify_id: String::new(), osc_host: "127.0.0.1".into(), osc_port: 9000, x: Default::default(), rev: (0, 0) }
    }
}
impl Settings {
    /// Carries choices made in test build 1 over to the Options page.
    fn upgrade(&mut self) {
        if self.version >= 2 { return; }
        self.version = 2;
        let mut put = |k: &str, v: serde_json::Value| { self.opts.insert(k.into(), v); };
        for f in &mut self.features {
            let has = |x: &str| f.tpl.contains(x);
            let plain = |words: &str| { let mut t = f.tpl.clone(); while let (Some(a), Some(b)) = (t.find('{'), t.find('}')) { if b < a { break; } t.replace_range(a..=b, ""); } t.split_whitespace().collect::<Vec<_>>().join(" ") == words };
            let same = match f.id.as_str() {
                "status" | "heart" => true,
                "app" => plain("in"),
                "music" => { if !has("{lyric}") { put("l_on", false.into()); } if f.flags.iter().any(|x| x == "change") { put("m_brief", true.into()); } plain("♪ by") }
                "pc" => { for (t, k) in [("{cpu}", "p_cpu"), ("{gpu}", "p_gpu"), ("{gpu temp}", "p_temp")] { put(k, has(t).into()); } plain("") }
                "time" => { put("t_z", has("{zone}").into()); plain("") }
                "weather" => { for (t, k) in [("{sky}", "x_sky"), ("{feels like}", "x_feel"), ("{wind}", "x_wind"), ("{humidity}", "x_hum")] { put(k, has(t).into()); } plain("") }
                "net" => { put("n_dn", has("{down}").into()); put("n_up", has("{up}").into()); plain("↓ ↑") }
                _ => true,
            };
            if f.id == "app" { f.vr = true; }
            if same { f.tpl.clear(); }
            f.flags.clear();
        }
        if self.time24 { put("t_24", true.into()); }
        if self.weather.metric { put("x_unit", "Celsius".into()); }
        put("a_on", (self.away.auto_min > 0).into());
        put("a_sec", (self.away.auto_min.clamp(1, 120) * 60).into());
        for (k, v) in [("h_hide", self.heart.hide), ("h_arr", self.heart.arrow), ("h_smooth", self.heart.smooth), ("h_avg", self.heart.avg)] { put(k, v.into()); }
        for a in self.private_apps.drain(..) { self.apps.push(AppRule { name: a, private: true, ..Default::default() }); }
    }
    pub fn normalize(&mut self) {
        self.upgrade();
        self.peak.wrist.fix(); self.peak.bars.fix(); self.peak.heat = Peak::heat(&self.peak.heat); self.x.fix();
        if !self.theme.ok() { self.theme = Theme::default(); }
        self.my_themes.retain(|t| t.ok());
        // 1.1.2 remembered the secret tab. Now it has to be found each time.
        self.opts.remove("found");
        // Up to 0.2.2 the status had a single icon, kept with the options.
        if let Some(serde_json::Value::String(i)) = self.opts.remove("s_icon") { self.status_icons = if i.trim().is_empty() { vec![] } else { vec![i] }; }
        // Up to 0.2.7 rounding and totals were one switch for both kinds of memory.
        for (old, new) in [("p_round", ["p_vr", "p_rr"]), ("p_tot", ["p_vt", "p_rt"])] { if let Some(v) = self.opts.remove(old) { for k in new { self.opts.entry(k).or_insert(v.clone()); } } }
        self.status_icons.retain(|i| !i.trim().is_empty());
        // Up to 0.2.3 four ready-made layouts used symbols VRChat can't draw.
        for (id, was, line, l, r) in [("moon", '☾', "🌙･☆･🌙", "☆ ", " ☆"), ("neon", '▬', "■□■□■□■", "♫ ", " ♫"), ("royal", '♛', "👑══════👑", "", ""), ("spark", '✧', "✨･ﾟ･☆･ﾟ･✨", "", "")] {
            if self.layout.id == id && self.layout.top.contains(was) { self.layout = Layout { id: id.into(), name: self.layout.name.clone(), top: line.into(), bot: line.into(), l: l.into(), r: r.into() }; }
        }
        // Slightly shorter decorations since 0.2.5, so more of the wording fits.
        for (id, was, top, bot) in [("moon", "🌙･･☆･･🌙", "🌙･☆･🌙", "🌙･☆･🌙"), ("hearts", "♡･･･♥･･･♡", "♡･･♥･･♡", "♡･･♥･･♡"), ("box", "╭────────────╮", "╭────────╮", "╰────────╯")] {
            if self.layout.id == id && self.layout.top == was { self.layout.top = top.into(); self.layout.bot = bot.into(); }
        }
        for t in [&mut self.layout.top, &mut self.layout.bot, &mut self.layout.l, &mut self.layout.r] { *t = crate::compose::clip(&t.replace(['\r', '\n'], ""), 60); }
        let defs = default_features();
        self.features.retain(|f| defs.iter().any(|d| d.id == f.id));
        let mut seen = std::collections::HashSet::new();
        self.features.retain(|f| seen.insert(f.id.clone()));
        for d in defs { if !self.features.iter().any(|f| f.id == d.id) { self.features.push(d); } }
        for f in &mut self.features { if !READY.contains(&f.id.as_str()) { f.on = false; } }
        self.status.every = self.status.every.max(2);
        if self.status.sets.is_empty() { self.status.sets.push(StatusSet { name: "Main".into(), messages: vec![] }); }
        if self.osc_port == 0 { self.osc_port = 9000; }
        if self.heart.high <= self.heart.low { self.heart.high = self.heart.low + 1; }
    }
    /// The first set-up is for new people. Settings from before version 2 don't mention it, so it counts as done.
    pub fn known(&mut self, text: &str) { if !text.contains("\"mended\"") { self.x.shell.mended = true; self.x.looks.was = std::mem::take(&mut self.x.looks.id); self.x.tunes = Default::default(); if let Some(f) = self.features.iter_mut().find(|f| f.id == "lastfm") { f.on = false; } } if !text.contains("\"setup_done\"") { self.x.shell.setup_done = true; if crate::talk::old_words(self) { self.x.talk.tokens = false; } } }
    pub fn load() -> Settings { Settings::load_from(&crate::log::dir()) }
    /// Only a missing file means a new person. One that can't be read is tried again, then set aside for the daily backup.
    fn load_from(d: &std::path::Path) -> Settings {
        let p = d.join("settings.json"); let mut tries = 0;
        let read = |p: &std::path::Path| std::fs::read(p).map(|b| String::from_utf8(b).unwrap_or_else(|e| { crate::log::write("settings had damaged letters"); String::from_utf8_lossy(e.as_bytes()).into_owned() }));
        let parse = |t: &str| serde_json::from_str::<Settings>(t).map(|mut s| { s.known(t); s }).map_err(|e| e.to_string());
        let got = loop { match read(&p) { Err(e) if e.kind() != std::io::ErrorKind::NotFound && tries < 10 => { tries += 1; std::thread::sleep(std::time::Duration::from_millis(100)); } r => break r } };
        let bad = match got { Ok(t) => parse(&t), Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()), Err(e) => Err(e.to_string()) };
        let mut s = bad.unwrap_or_else(|e| {
            crate::log::write(&format!("settings unreadable: {e}")); if let Err(e) = std::fs::rename(&p, d.join("settings-broken.json")) { crate::log::write(&format!("could not set them aside: {e}")); }
            match read(&d.join("settings-backup.json")).map_err(|e| e.to_string()).and_then(|t| parse(&t)) { Ok(s) => { crate::log::write("using the settings backup"); s } Err(e) => { crate::log::write(&format!("no settings backup, starting fresh: {e}")); Settings::default() } }
        });
        s.normalize();
        s
    }
    pub fn save(&self) {
        let d = crate::log::dir();
        if crate::opts::Opts(&self.opts).b("z_bak") {
            let b = d.join("settings-backup.json");
            let old = std::fs::metadata(&b).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map(|e| e.as_secs() > 86400).unwrap_or(true);
            if old { let _ = std::fs::copy(d.join("settings.json"), b); }
        }
        let tmp = d.join("settings.tmp");
        if let Ok(t) = serde_json::to_string_pretty(self) {
            if let Err(e) = std::fs::write(&tmp, t).and_then(|_| std::fs::rename(&tmp, d.join("settings.json"))) { crate::log::write(&format!("could not save settings: {e}")); }
        }
    }
}
#[cfg(test)]
mod tests {
    #[test] fn heat_up_animation() {
        for h in Peak::HEATS { assert_eq!(Peak::heat(h), h); } for h in ["", "Rise", "Flame", "<b>"] { assert_eq!(Peak::heat(h), ""); }
        let mut s: Settings = serde_json::from_str(r#"{"peak":{"heat":"flame","on":true}}"#).unwrap(); s.normalize(); assert_eq!(s.peak.heat, "flame"); let mut s: Settings = serde_json::from_str(r#"{"peak":{"heat":"zoom","on":true}}"#).unwrap(); s.normalize(); assert_eq!(s.peak.heat, ""); assert!(s.peak.on);
        assert_eq!(serde_json::from_str::<Settings>("{}").unwrap().peak.heat, "");
    }
    use super::*;
    #[test] fn damaged_settings_come_back() {
        let d = std::env::temp_dir().join(format!("phx-load-{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); let p = d.join("settings.json"); let mut s = Settings::default(); s.osc_port = 9111; let good = serde_json::to_vec(&s).unwrap();
        assert_eq!(Settings::load_from(&d).osc_port, 9000);
        let mut one = good.clone(); let at = one.windows(4).position(|w| w == b"Main").unwrap(); one[at] = 0xff; std::fs::write(&p, one).unwrap(); let n = Settings::load_from(&d); assert_eq!((n.osc_port, n.status.sets[0].name.as_str()), (9111, "\u{fffd}ain"));
        std::fs::write(&p, &good[..50]).unwrap(); std::fs::write(d.join("settings-backup.json"), &good).unwrap(); assert_eq!(Settings::load_from(&d).osc_port, 9111); assert!(d.join("settings-broken.json").is_file() && !p.exists());
        std::fs::create_dir(&p).unwrap(); assert_eq!(Settings::load_from(&d).osc_port, 9111); std::fs::remove_dir_all(&d).unwrap();
    }
    /// A headset from before the Puffco page has no dab count in its settings, and has the page off.
    #[cfg(feature = "quest")]
    #[test] fn an_older_headset_stays_as_it_was() {
        let ids = ["music", "status", "heart", "battery", "fps", "time", "weather", "spotify", "date", "countdown", "uptime", "counter", "lastfm", "blank", "blank2", "blank3"]; let old: Vec<_> = ids.iter().map(|i| serde_json::json!({"id": i, "on": (*i == "music" || *i == "weather")})).collect();
        let mut s: Settings = serde_json::from_value(serde_json::json!({"version": 2, "features": old, "peak": {"on": false, "address": ""}})).unwrap(); s.normalize();
        assert_eq!(s.features.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), [&ids[..], &["dabs", "world"]].concat()); assert_eq!(s.features.iter().filter(|f| f.on).map(|f| f.id.as_str()).collect::<Vec<_>>(), ["music", "weather"]); assert!(!s.peak.on);
    }
    #[test] fn set_up_is_for_new_people() {
        assert!(!Settings::default().x.shell.setup_done);
        let ask = |t: &str| { let mut s: Settings = serde_json::from_str(t).unwrap(); s.known(t); s.x.shell.setup_done };
        assert!(ask(r#"{"version":2,"sending":true}"#)); let words = |m: &str| { let t = format!(r#"{{"status":{{"sets":[{{"name":"a","messages":["{m}"]}}]}}}}"#); let mut s: Settings = serde_json::from_str(&t).unwrap(); s.known(&t); s.x.talk.tokens }; assert!(words("hi {there}") && !words("at {Time} ok")); let fresh = serde_json::to_string_pretty(&Settings::default()).unwrap(); assert!(!ask(&fresh)); assert!(ask(&fresh.replace("\"setup_done\": false", "\"setup_done\": true")));
    }
}
