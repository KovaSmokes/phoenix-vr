use crate::lines::{alone, away as away_line, line, messages, Ctx};
use crate::opts::Opts;
use crate::live::Live;
use crate::osc::{Arg, Osc};
use crate::settings::{Settings, READY};
use serde_json::{json, Value};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
#[cfg(windows)]
use crate::hr::Cmd;
pub struct Inner {
    pub settings: Mutex<Settings>, pub live: Mutex<Live>, pub media: Mutex<Option<Sender<String>>>, pub ask: Mutex<Option<Sender<crate::spotify::Ask>>>, pub osc: Osc,
    #[cfg(windows)] pub hr: Mutex<Option<Sender<Cmd>>>, pub peak: Mutex<Option<Sender<crate::peak::Do>>>, pub party: Mutex<Option<Sender<crate::party::Ask>>>,
    pub dirty: Mutex<Option<Instant>>, pub refresh_ui: Mutex<bool>, pub poke: Mutex<u32>,
}
#[derive(Clone)]
pub struct Shared(pub Arc<Inner>);
impl std::ops::Deref for Shared { type Target = Inner; fn deref(&self) -> &Inner { &self.0 } }
const SAY: Duration = Duration::from_secs(30);
impl Shared {
    pub fn new(settings: Settings) -> Shared {
        Shared(Arc::new(Inner { settings: Mutex::new(settings), live: Mutex::new(Live::default()), media: Mutex::new(None), ask: Mutex::new(None), osc: Osc::new(), #[cfg(windows)] hr: Mutex::new(None), peak: Mutex::new(None), party: Mutex::new(None), dirty: Mutex::new(None), refresh_ui: Mutex::new(true), poke: Mutex::new(0) }))
    }
    pub fn wants_lyrics(&self, w: crate::song::Which) -> bool { let (id, k) = if w == crate::song::Which::Main { ("music", "l_on") } else { ("spotify", "sp_ly") }; let s = self.settings.lock().unwrap(); if s.x.overlay.on && s.x.overlay.lyrics { return true; } let l = Opts(&s.opts).b(k); s.features.iter().any(|f| f.id == id && f.on && (l || f.tpl.contains("{lyric}"))) }
    fn ask(&self, a: crate::spotify::Ask) { if let Some(t) = self.ask.lock().unwrap().as_ref() { let _ = t.send(a); } }
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn remember_heart(&self, a: &str, n: &str) { { let mut s = self.settings.lock().unwrap(); if s.heart.address == a && s.heart.name == n { return; } s.heart.address = a.into(); s.heart.name = n.into(); s.save(); } *self.refresh_ui.lock().unwrap() = true; }
    pub fn save_soon(&self) { *self.dirty.lock().unwrap() = Some(Instant::now()); }
    #[cfg(windows)]
    fn hr_cmd(&self, c: Cmd) { if let Some(t) = self.hr.lock().unwrap().as_ref() { let _ = t.send(c); } }
    pub fn command(&self, text: &str) {
        let Ok(v) = serde_json::from_str::<Value>(text) else { return };
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        #[cfg(feature = "quest")] if crate::quest::command(self, &v) { return; }
        match v["cmd"].as_str().unwrap_or("") {
            "ready" => *self.refresh_ui.lock().unwrap() = true,
            "settings" => {
                match serde_json::from_value::<Settings>(v["settings"].clone()) {
                    Ok(mut n) => {
                        n.normalize();
                        let mut c = self.settings.lock().unwrap();
                        // Made from settings that the program has changed since: refused, and the window gets the present ones to work with.
                        if v["rev"].as_u64().is_some_and(|r| r != c.rev.0) { drop(c); *self.refresh_ui.lock().unwrap() = true; return; }
                        n.heart.address = c.heart.address.clone(); n.heart.name = c.heart.name.clone();
                        // Hotkeys only change once Windows has accepted them.
                        n.favs = c.favs.clone(); n.peak = c.peak.clone(); n.x = c.x.clone(); n.keys = c.keys.clone(); for x in &mut n.says { x.keys = c.says.iter().find(|y| y.id == x.id).map(|y| y.keys.clone()).unwrap_or_default(); }
                        n.rev = (c.rev.0, v["n"].as_u64().unwrap_or(0));
                        let (start, wx, set) = (n.start_windows != c.start_windows, n.weather != c.weather, n.status.active != c.status.active);
                        if start { crate::win::start_with_windows(n.start_windows); }
                        *c = n;
                        drop(c);
                        if wx { self.live.lock().unwrap().wx = Default::default(); *self.poke.lock().unwrap() += 1; }
                        if set { let mut l = self.live.lock().unwrap(); l.cur = 0; l.cur_at = Some(Instant::now()); }
                        self.save_soon();
                    }
                    Err(e) => crate::log::write(&format!("settings not understood: {e}")),
                }
            }
            "x" => crate::x::command(self, &v),
            "clear" => { let mut l = self.live.lock().unwrap(); l.say = None; l.x.show = None; }
            "say" => { let t = s("text").trim().to_string(); let mut l = self.live.lock().unwrap(); if !t.is_empty() { l.x.show = None; crate::talk::typed(&mut l.x.talk, &crate::compose::clip(&t, 144)); } l.say = if t.is_empty() { None } else { Some((crate::compose::clip(&t, 144), Instant::now())) }; }
            c if c.starts_with("party_") => {
                use crate::party::Ask; let p = self.settings.lock().unwrap().peak.clone(); let ok = p.on && p.adult && (!p.nick.trim().is_empty() || !self.live.lock().unwrap().party.called.is_empty());
                let a = match c { "party_new" if ok => Ask::New, "party_join" if ok => Ask::Join(s("code")), "party_leave" => Ask::Leave, "party_ready" => Ask::Ready(v["on"] == true), "party_preset" => Ask::Preset(v["i"].as_u64().unwrap_or(0) as usize), "party_set" => Ask::Set(v.clone()), "party_no" => Ask::NoLink, "party_near" if ok => Ask::Near(s("id")), "party_let" => Ask::Let(s("id"), v["ok"] == true), "party_look" => { self.live.lock().unwrap().party.look = Some(Instant::now()); return; } _ => return };
                if let Some(t) = self.party.lock().unwrap().as_ref() { let _ = t.send(a); }
            }
            c if c.starts_with("peak_") => {
                use crate::peak::Do;
                let d = match c { "peak_connect" => Do::Connect, "peak_add" => Do::Add, "peak_pick" => Do::Pick(s("address"), s("name")), "peak_read" => Do::Read, "peak_again" => Do::Repair, "peak_do" => Do::Act(v.clone()), _ => Do::Off };
                if c == "peak_known" { crate::peak::manage(self, &v); *self.refresh_ui.lock().unwrap() = true; return; }
                if c == "peak_looks" { self.live.lock().unwrap().peak.looks = v["looks"].as_array().into_iter().flatten().take(200).map(|x| (crate::compose::clip(x["name"].as_str().unwrap_or(""), 30), x["colors"].as_array().into_iter().flatten().filter_map(|c| c.as_str()).take(32).map(String::from).collect(), x["light"].clone())).collect(); return; }
                if c == "peak_keep" { { let mut s = self.settings.lock().unwrap(); if let Some(a) = v["lights"].as_array() { s.peak.lights = a.iter().filter(|x| x.is_object() && x.to_string().len() < 20000).take(500).cloned().collect(); } if let Ok(mut w) = serde_json::from_value::<crate::settings::Wrist>(v["wrist"].clone()) { w.fix(); s.peak.wrist = w; } if let Some(q) = v["quiet"].as_bool() { s.peak.quiet = q; } if let Some(q) = v["no_dabs"].as_bool() { s.peak.no_dabs = q; } if let Ok(mut b) = serde_json::from_value::<crate::settings::Bars>(v["bars"].clone()) { b.fix(); s.peak.bars = b; } if let Some(q) = v["no_sparks"].as_bool() { s.peak.no_sparks = q; } if let Some(q) = v["heat"].as_str() { s.peak.heat = crate::settings::Peak::heat(q); } if let Some(q) = v["no_inhale"].as_bool() { s.peak.no_inhale = q; } if let Some(q) = v["alone"].as_bool() { s.peak.alone = q; } if let Some(q) = v["lobby"].as_bool() { s.peak.lobby = q; } if let Some(q) = v["adult"].as_bool() { s.peak.adult = q; } if let Some(q) = v["nick"].as_str() { s.peak.nick = q.chars().filter(|c| !c.is_control()).take(24).collect::<String>(); } if let Some(a) = v["colors"].as_array() { s.peak.colors = a.iter().filter_map(|x| x.as_str()).filter(|x| x.len() == 7 && x.starts_with('#')).take(200).map(String::from).collect(); } } self.save_soon(); return; }
                if c == "peak_show" { { let mut s = self.settings.lock().unwrap(); s.peak.on = v["on"] == true; } crate::win::party_links(v["on"] == true); if v["on"] != true { if let Some(t) = self.party.lock().unwrap().as_ref() { let _ = t.send(crate::party::Ask::Leave); } } self.save_soon(); *self.refresh_ui.lock().unwrap() = true; if v["on"] == true { return; } }
                if let Some(t) = self.peak.lock().unwrap().as_ref() { let _ = t.send(d); }
            }
            "away" => self.live.lock().unwrap().away = v["on"].as_bool().unwrap_or(false),
            "show" => { let mut l = self.live.lock().unwrap(); l.cur = v["i"].as_u64().unwrap_or(0) as usize; l.cur_at = Some(Instant::now()); }
            "media" => { if let Some(t) = self.media.lock().unwrap().as_ref() { let _ = t.send(s("do")); } }
            "tikfinity" => crate::win::open("https://tikfinity.zerody.one/"),
            "spot_page" => crate::win::open("https://developer.spotify.com/dashboard"),
            "spot_connect" => { let id = self.settings.lock().unwrap().spotify_id.trim().to_string(); self.ask(crate::spotify::Ask::Connect(id)); }
            "spot_off" => self.ask(crate::spotify::Ask::Disconnect),
            "spot_volume" => { let to = v["to"].as_u64().unwrap_or(0).min(100) as u32; if self.live.lock().unwrap().sp.state == "on" { self.ask(crate::spotify::Ask::Volume(to)) } else if let Some(t) = self.media.lock().unwrap().as_ref() { let _ = t.send(format!("vol {to}")); } }
            "fav" => { let k = { let l = self.live.lock().unwrap(); if l.spot.title.is_empty() { return; } crate::song::fav(&l.spot.title, &l.spot.artist) };
                { let mut s = self.settings.lock().unwrap(); if let Some(i) = s.favs.iter().position(|x| *x == k) { s.favs.remove(i); } else { s.favs.push(k); if s.favs.len() > 5000 { s.favs.remove(0); } } } self.save_soon(); }
            // Windows can press the buttons for the Spotify app on this PC. Anything else goes through Spotify.
            "spot" => { let here = self.live.lock().unwrap().spot_win.is_some(); if here { if let Some(t) = self.media.lock().unwrap().as_ref() { let _ = t.send(format!("spot {}", s("do"))); } } else { self.ask(crate::spotify::Ask::Do(s("do"))); } }
            // Opening the tab again and again should not ask GitHub every time.
            "update_tab" => { let skip = { let u = &self.live.lock().unwrap().update; u.phase == "latest" && u.at.map(|t| t.elapsed() < Duration::from_secs(60)).unwrap_or(false) }; if !skip { crate::update::check(self, false); } }
            "update_check" => crate::update::check(self, false),
            #[cfg(not(feature = "quest"))]
            "key_wait" => { let on = v["on"] == true; crate::keys::wait(on); if on { self.live.lock().unwrap().keys.msg.clear(); } }
            #[cfg(not(feature = "quest"))]
            "key_set" => { crate::keys::ask(s("id"), s("keys")); crate::keys::wait(false); }
            #[cfg(not(any(windows, feature = "quest")))]
            "test_key" => crate::win::press(&s("keys")),
            "mic" => self.toggle_mic(),
            "town" => {
                let (sh, q) = (self.clone(), s("name"));
                { let mut l = self.live.lock().unwrap(); l.towns.clear(); l.town_msg = "Searching".into(); }
                std::thread::spawn(move || {
                    let r = crate::web::towns(&q);
                    let mut l = sh.live.lock().unwrap();
                    match r { Ok(t) if t.is_empty() => l.town_msg = format!("No town called “{q}”. Check the spelling."), Ok(t) => { l.towns = t; l.town_msg.clear(); } Err(e) => l.town_msg = format!("Could not search: {e}") }
                });
            }
            "town_done" => { let mut l = self.live.lock().unwrap(); l.towns.clear(); l.town_msg.clear(); }
            #[cfg(windows)]
            "scan" => self.hr_cmd(Cmd::Scan),
            #[cfg(windows)]
            "stop_scan" => self.hr_cmd(Cmd::StopScan),
            #[cfg(windows)]
            "connect" => self.hr_cmd(Cmd::Connect(s("address"), s("name"))),
            #[cfg(windows)]
            "forget" => { self.hr_cmd(Cmd::Forget); self.remember_heart("", ""); }
            #[cfg(windows)]
            "browse_lyrics" => { let sh = self.clone(); std::thread::spawn(move || if let Some(d) = crate::win::pick_folder() { { let mut s = sh.settings.lock().unwrap(); s.opts.insert("l_dir".into(), d.into()); s.opts.insert("l_own".into(), true.into()); s.rev.0 += 1; } sh.save_soon(); *sh.refresh_ui.lock().unwrap() = true; }); }
            #[cfg(windows)]
            "logs" => { let _ = std::process::Command::new("explorer").arg(crate::log::dir()).spawn(); }
            #[cfg(not(windows))]
            "test_song" => { let m = |v: &Value| if v.is_null() { None } else { Some(crate::live::Media { title: v["title"].as_str().unwrap_or("").into(), artist: v["artist"].as_str().unwrap_or("").into(), album: v["album"].as_str().unwrap_or("").into(), playing: v["playing"].as_bool().unwrap_or(true), pos: v["pos"].as_f64().unwrap_or(0.0), dur: v["dur"].as_f64().unwrap_or(0.0), shuffle: v["shuffle"].as_bool().unwrap_or(false), repeat: v["repeat"].as_u64().unwrap_or(0) as u8, from: crate::compose::clip(v["from"].as_str().unwrap_or(""), 24), can: v["can"] == true, at: Some(Instant::now()), ..Default::default() }) };
                if !v["main"].is_boolean() { crate::song::update(self, crate::song::Which::Main, m(&v["main"])); } if !v["spot"].is_boolean() { let g = m(&v["spot"]); self.live.lock().unwrap().spot_win = g; crate::song::spot(self); } }
            #[cfg(not(windows))]
            "test_hr" => self.live.lock().unwrap().hr.push(v["bpm"].as_u64().unwrap_or(0) as u16, Instant::now(), crate::win::day()),
            _ => {}
        }
    }
    /// What each hotkey does.
    #[cfg(not(feature = "quest"))]
    pub fn press(&self, id: &str) {
        match id {
            "afk" => { let mut l = self.live.lock().unwrap(); if l.away { l.away = false; } else if !l.auto_at.map(|t| t.elapsed() < Duration::from_millis(1500)).unwrap_or(false) { l.away = true; } }
            "mic" => self.toggle_mic(),
            "next" => { let n = messages(&self.settings.lock().unwrap()).len().max(1); let mut l = self.live.lock().unwrap(); l.cur = (l.cur % n + 1) % n; l.icon = l.icon.wrapping_add(1); l.cur_at = Some(Instant::now()); }
            "send" => { { let mut s = self.settings.lock().unwrap(); s.sending = !s.sending; s.rev.0 += 1; } self.save_soon(); *self.refresh_ui.lock().unwrap() = true; }
            "play" | "skip" => { let spot = { let l = self.live.lock().unwrap(); !l.spot.title.is_empty() && (l.media.title.is_empty() || (l.spot.playing && !l.media.playing)) }; self.command(&json!({"cmd": if spot { "spot" } else { "media" }, "do": if id == "play" { "play" } else { "next" }}).to_string()); }
            "fav" => self.command("{\"cmd\":\"fav\"}"),
            _ if crate::voice::press(self, id) => {}
            _ if crate::keys::press(self, id) => {}
            _ => { let t = id.strip_prefix("say:").and_then(|i| self.settings.lock().unwrap().says.iter().find(|x| x.id == i).map(|x| x.text.clone())).unwrap_or_default(); if !t.trim().is_empty() { self.command(&json!({"cmd": "say", "text": t}).to_string()); } }
        }
    }
    fn toggle_mic(&self) {
        let (h, p) = { let s = self.settings.lock().unwrap(); (s.osc_host.clone(), s.osc_port) };
        let sh = self.clone();
        std::thread::spawn(move || { for v in [0, 1, 0] { sh.osc.send(&h, p, "/input/Voice", &[Arg::Int(v)]); std::thread::sleep(Duration::from_millis(80)); } });
    }
}
/// The app in front and its title. Phoenix VR counts too, under its own name.
fn in_front(pid: u32, me: u32, name: impl Fn(u32) -> Option<String>, title: impl Fn() -> String) -> Option<(String, String)> {
    if pid == me { return if cfg!(feature = "quest") { None } else { Some(("Phoenix VR".into(), String::new())) }; }
    name(pid).map(|n| (n, title()))
}
/// Something said for a moment. Big text and the like come as they are, the rest gets the frame and style.
fn shown(s: &Settings, x: &crate::x::Show, now: Instant) -> crate::compose::Built { if x.raw { crate::compose::Built { text: x.text.clone(), parts: vec![("say".into(), x.text.clone())], dropped: vec![], close: false } } else { crate::x::dress(alone(s, "say", x.text.clone()), s, now) } }
/// Waits for the next look at everything, or only until somebody starts or stops inhaling.
pub fn rest(sh: &Shared) { let on = || sh.live.lock().unwrap().peak.pull.on(); let was = on(); for _ in 0..4 { std::thread::sleep(Duration::from_millis(100)); if on() != was || crate::vrc::came() { return; } } }
pub struct Ticker { sent: String, sent_at: Option<Instant>, was_vr: bool, start: Instant, saved: Instant, /// Whether the last message was about an inhale, and whether it went out ahead of its turn.
    puff: bool, early: bool }
impl Ticker {
    pub fn new() -> Ticker { Ticker { sent: String::new(), sent_at: None, was_vr: false, start: Instant::now(), saved: Instant::now(), puff: false, early: false } }
    /// Works out the message, sends it when due, and returns what the window should show.
    pub fn tick(&mut self, sh: &Shared) -> Value {
        // Taken before the settings are copied, so a change in between is sent next time instead of being lost.
        let first = std::mem::take(&mut *sh.refresh_ui.lock().unwrap());
        let now = Instant::now();
        let s = sh.settings.lock().unwrap().clone();
        // Asking Windows about windows can wait for our own, which may be waiting for the live lock.
        let front = in_front(crate::win::foreground_pid(), std::process::id(), crate::win::app_name, crate::win::foreground_title);
        let clip = if s.features.iter().any(|f| f.id == "sound" && f.on) { crate::win::soundpad().unwrap_or_default() } else { String::new() };
        let mut l = sh.live.lock().unwrap();
        if let Some((a, t)) = front {
            l.app = a.clone(); l.title = t;
            if !l.seen_apps.contains(&a) { l.seen_apps.insert(0, a); l.seen_apps.truncate(40); }
        }
        l.idle = crate::win::idle_secs();
        l.tick = self.start.elapsed().as_secs();
        let o = Opts(&s.opts);
        let vr = l.vr || s.force_vr;
        if vr != self.was_vr { crate::log::write(if vr { "now in VR" } else { "now on desktop" }); self.was_vr = vr; }
        if l.say.as_ref().map(|x| now.duration_since(x.1) > SAY).unwrap_or(false) { l.say = None; }
        let show = crate::x::show_now(&mut l, now).and_then(|x| crate::talk::filled(x, &s, &l, now, vr));
        let said = l.say.as_ref().map(|x| crate::talk::say(&x.0, &s, &l, now, vr)).filter(|t| !t.trim().is_empty());
        let m = messages(&s);
        if s.status.cycle && (m.len() > 1 || (m.len() == 1 && s.status_icons.len() > 1)) {
            let due = l.cur_at.map(|t| now.duration_since(t) >= Duration::from_secs(crate::talk::secs(&s, &m[l.cur % m.len()]).unwrap_or(s.status.every) as u64)).unwrap_or(true);
            if due { if l.cur_at.is_some() { l.icon = l.icon.wrapping_add(1); l.cur = if let Some(n) = crate::talk::next(&s, &m, l.cur) { n } else if o.b("s_rand") && m.len() > 1 { let n = self.start.elapsed().subsec_nanos() as usize / 1000 % (m.len() - 1); if n >= l.cur % m.len() { n + 1 } else { n } } else { (l.cur + 1) % m.len() }; } l.cur_at = Some(now); }
        }
        // In VR nobody touches the mouse, so the headset itself says whether someone is there.
        let quiet = if vr { if o.b("a_vr") { l.vr_idle.unwrap_or(0).min(l.idle) } else { 0 } } else { l.idle };
        let auto = o.b("a_on") && quiet as f64 >= o.n("a_sec").max(10.0);
        let away = l.away || auto;
        if auto && !l.away { l.auto_at = Some(now); }
        if !away { l.away_since = None; } else if l.away_since.is_none() { l.away_since = Some(now - Duration::from_secs(if l.away { 0 } else { quiet.min(self.start.elapsed().as_secs()) })); }
        if clip != l.sound_was { if !clip.is_empty() { l.sound = Some((clip.clone(), now)); } l.sound_was = clip; } else if !clip.is_empty() { if let Some(x) = &mut l.sound { x.1 = now; } }
        let mut notes = serde_json::Map::new();
        { let c = Ctx { s: &s, l: &l, now, vr, short: false, song: 0, tight: 0 }; for f in s.features.iter().filter(|f| READY.contains(&f.id.as_str())) { if let Some(t) = line(f, &c) { notes.insert(f.id.clone(), json!(t)); } } }
        // A running Peak takes over the chatbox, except from something the person just typed.
        let session = if s.peak.on && !s.peak.quiet { l.peak.session(&o, if s.peak.alone { None } else { l.party.size() }, &s.peak.bars, crate::peak::sides(&s)).map(|mut v| { if !s.peak.no_inhale { v.extend(l.peak.pull.line(now, if s.peak.no_sparks { None } else { Some(l.peak.beat) })); } let n = l.peak.dabs.last(crate::win::day(), 1); if !s.peak.no_dabs { match l.party.dabs().filter(|_| !s.peak.alone && l.party.size().is_some()) { Some(t) if t > 0 => v.push(format!("{t} {} together", if t == 1 { "dab" } else { "dabs" })), Some(_) => {} None if n > 0 => v.push(crate::lines::dabs(&o, n)), None => {} } } v }).or_else(|| if s.peak.alone { None } else { l.party.lines(&o, now, &s.peak.bars, crate::peak::sides(&s)) }).map(|v| match (&show, &said) { (Some(x), _) if !l.x.preset.own(x.at) => shown(&s, x, now), (_, Some(x)) => alone(&s, "say", x.clone()), _ => crate::lines::takeover(&s, "peak", &v) }) } else { None };
        // What somebody sent by hand also shows while AFK.
        let hand = said.is_some() || show.as_ref().is_some_and(|x| !l.x.preset.own(x.at)); let running = session.is_some() && !hand;
        let b = if let Some(x) = session { x } else if away && !hand && !l.x.preset.over_away(show.as_ref().map(|x| x.at)) { alone(&s, "away", away_line(&Ctx { s: &s, l: &l, now, vr, short: false, song: 0, tight: 0 }, l.away_since.map(|t| now.duration_since(t).as_secs()).unwrap_or(0))) }
            else if let Some(x) = &show { shown(&s, x, now) } else if let Some(x) = &said { crate::x::dress(alone(&s, "say", x.clone()), &s, now) } else { crate::x::everything(&s, &l, now, vr) };
        // VRChat ignores messages that come too fast, and fades ones that are not repeated.
        let gap = self.sent_at.map(|t| now.duration_since(t)).unwrap_or(Duration::from_secs(99));
        let want = if s.sending { b.text.clone() } else { String::new() };
        // The start and the end of an inhale may go a little sooner, but never two in a row.
        let puff = running && !s.peak.no_inhale && l.peak.pull.on();
        let usual = Duration::from_millis(s.x.shell.gap.max(1600) as u64); let soon = if puff != self.puff && !self.early { Duration::from_millis(800) } else { usual };
        if (want != self.sent && gap >= soon) || (!want.is_empty() && gap >= Duration::from_secs(10)) {
            crate::shell::out(sh, &s, &want);
            self.sent = want; self.sent_at = Some(now); self.puff = puff; self.early = gap < usual; { l.peak.beat = l.peak.beat.wrapping_add(1); } l.hr.beat = !l.hr.beat;
        }
        if l.x.overlay.sent != self.sent { l.x.overlay.sent = self.sent.clone(); }
        {
            let mut d = sh.dirty.lock().unwrap();
            if d.map(|t| t.elapsed() > Duration::from_millis(700)).unwrap_or(false) { *d = None; sh.settings.lock().unwrap().save(); }
        }
        if self.saved.elapsed() > Duration::from_secs(60) && l.hr.count > 0 { self.saved = Instant::now(); save_hearts(&l.hr.days); }
        let h = &l.hr;
        let fresh = h.fresh(now, o.n("h_gone"));
        let mut found = h.found.clone();
        // In the order they turned up, so nothing on the page moves away from under the mouse.
        found.sort_by_key(|f| !f.hr); found.truncate(100);
        let o_json = json!({
            "quest": cfg!(feature = "quest"), "vr": vr, "vrchat": l.vrchat, "place": crate::vrc::here(&l), "other": l.other, "session": running, "away": away, "awayAuto": auto && !l.away, "say": show.as_ref().map(|x| x.text.clone()).or_else(|| said.clone()), "text": b.text, "x": crate::x::json(&l, &s), "icon": if s.status_icons.is_empty() { 0 } else { l.icon % s.status_icons.len() }, "cur": if m.is_empty() { 0 } else { l.cur % m.len() },
            "parts": b.parts.iter().map(|(i, t)| json!({"id": i, "text": t, "n": crate::compose::len(t)})).collect::<Vec<_>>(), "count": crate::compose::len(&b.text), "dropped": b.dropped, "notes": notes,
            "hr": { "state": h.state, "msg": h.msg, "found": found, "battery": h.battery, "bpm": if fresh { h.bpm(now, o.b("h_smooth"), o.n("h_fix")) } else { None }, "min": h.min, "max": h.max, "avg": h.avg(), "graph": h.graph(now) },
            "media": { "pos": l.media.position(now).min(l.media.dur.max(0.0)), "dur": l.media.dur, "from": l.media.from, "shuffle": l.media.shuffle, "can": l.media.can, "title": l.media.title, "artist": l.media.artist, "playing": l.media.playing, "lyrics": l.media.lyric_note, "has": !l.media.lyrics.is_empty() },
            "spot": { "from": l.spot.from, "shuffle": l.spot.shuffle, "can": l.spot.can, "title": l.spot.title, "artist": l.spot.artist, "album": l.spot.album, "playing": l.spot.playing, "pos": l.spot.position(now).min(l.spot.dur.max(0.0)), "dur": l.spot.dur, "lyrics": l.spot.lyric_note, "has": !l.spot.lyrics.is_empty(), "state": l.sp.state, "msg": l.sp.msg, "volume": if l.sp.state == "on" { l.sp.volume } else { l.mix }, "device": if l.sp.state == "on" { l.sp.device.as_str() } else if l.spot_win.is_none() { "" } else if cfg!(feature = "quest") { "this headset" } else { "this PC" }, "fav": crate::song::is_fav(&s.favs, &l.spot), "liked": if l.sp.title == l.spot.title { l.sp.liked } else { None }, "back": crate::spotify::RETURN },
            "tiktok": l.tik.state(now), "apps": l.seen_apps, "world": l.radar.world, "lognote": crate::vrc::lacking(&l), "gear": l.gear.len(), "vrInfo": l.vr_idle.is_some(), "wx": l.wx.err, "towns": l.towns, "townMsg": l.town_msg, "gpu": l.stats.gpu.is_some(), "version": crate::update::NOW, "update": l.update.state(),
        });
        let mut o = o_json;
        if s.peak.on { o["peak"] = l.peak.json(); o["peak"]["bars"] = crate::peak::samples(&Opts(&s.opts), &s.peak.bars, crate::peak::sides(&s), (self.start.elapsed().as_millis() / 1600) as u8); o["party"] = l.party.json(now); o["party"]["here"] = json!(crate::party::here(&l)); #[cfg(feature = "quest")] { o["party"]["needs"] = json!(l.lobby.needs()); } }
        #[cfg(not(feature = "quest"))] { o["keys"] = l.keys.state(); }
        #[cfg(feature = "quest")] { o["access"] = json!(crate::quest::access()); o["head"] = json!({ "temp": l.warm.map(|t| crate::lines::deg(t, crate::opts::Opts(&s.opts).s("g_unit"))), "mem": l.mem.map(|m| format!("{m:.1} GB")), "hot": l.heat >= crate::lines::HOT }); }
        if first { o["news"] = json!(crate::update::NEWS); o["schema"] = serde_json::from_str(crate::opts::SCHEMA).unwrap_or_default(); o["settings"] = serde_json::to_value(&s).unwrap_or_default(); o["rev"] = json!([s.rev.0, s.rev.1]); }
        o
    }
}
type Days = std::collections::BTreeMap<i64, (u64, u64, u16, u16)>;
pub fn save_hearts(d: &Days) { if let Ok(t) = serde_json::to_string(d) { let _ = std::fs::write(crate::log::dir().join("heart.json"), t); } }
pub fn load_hearts() -> Days { std::fs::read_to_string(crate::log::dir().join("heart.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() }
pub fn weather_loop(sh: Shared) {
    let (mut seen, mut next) = (0, Instant::now());
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let p = *sh.poke.lock().unwrap();
        let (on, w, every) = { let s = sh.settings.lock().unwrap(); (s.features.iter().any(|f| f.id == "weather" && f.on) || crate::talk::uses(&s, "weather"), s.weather.clone(), (Opts(&s.opts).n("x_min").max(5.0) * 60.0) as u64) };
        if p != seen { seen = p; next = Instant::now(); }
        if !on || w.label.is_empty() || Instant::now() < next { continue; }
        let r = crate::web::weather(&w);
        next = Instant::now() + Duration::from_secs(if r.is_ok() { every } else { 60 });
        let mut l = sh.live.lock().unwrap();
        match r { Ok(x) => l.wx = x, Err(e) => { crate::log::write(&format!("weather: {e}")); l.wx.err = format!("Weather: {e}"); } }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(feature = "quest"))]
    #[test] fn front() {
        let n = |p: u32| if p == 5 { Some("Windows Explorer".to_string()) } else { None }; let t = || "Documents".to_string();
        assert_eq!(in_front(7, 7, n, t), Some(("Phoenix VR".into(), String::new()))); assert_eq!(in_front(5, 7, n, t), Some(("Windows Explorer".into(), "Documents".into()))); assert_eq!(in_front(0, 7, n, t), None);
    }
    #[test] fn old_settings() {
        let mut s: Settings = serde_json::from_str(r#"{"features":[{"id":"time","on":true,"tpl":"{time} {zone}"},{"id":"junk"},{"id":"twitch","on":true},{"id":"weather","tpl":"{temp} {sky} {humidity}"},{"id":"app","tpl":"using {app}"},{"id":"music","tpl":"♪ {song} by {artist}","flags":["change"]}],"private_apps":["Discord"],"away":{"auto_min":0},"extra":1}"#).unwrap(); s.normalize();
        let o = crate::opts::Opts(&s.opts);
        assert_eq!(s.features.len(), 28); assert!(s.features[16..].iter().all(|f| !f.on)); assert_eq!(s.features[0].id, "time"); assert!(!s.features[1].on); assert!(o.b("t_z") && o.b("x_hum") && o.b("m_brief") && !o.b("l_on") && !o.b("a_on"));
        assert_eq!(s.features.iter().find(|f| f.id == "app").unwrap().tpl, "using {app}"); assert!(s.features.iter().filter(|f| f.id != "app").all(|f| f.tpl.is_empty())); assert!(s.apps[0].private);
        let again: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap(); assert_eq!(again.version, 2);
    }
}
