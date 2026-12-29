//! Builds the line each feature puts in the chatbox, from the choices on the Options page.
use crate::compose::{clip, len, Built, Vals, LIMIT};
use crate::live::{Live, Media};
use crate::opts::{small, Opts};
use crate::settings::{Feature, Layout, Settings};
use std::time::{Duration, Instant};
pub struct Ctx<'a> { pub s: &'a Settings, pub l: &'a Live, pub now: Instant, pub vr: bool, /// Leave out the extras, for when space runs out.
    pub short: bool, /// How far to shrink the song: 0 full, 1 no extras, 2 short names, 3 title only.
    /// Small cuts for when space is short: 1 rounds memory without totals and hides the time zone, 2 also leaves only the app name,
    /// 3 also leaves out icons, 4 only leaves out icons, 5 is 1 and 4 together.
    pub tight: u8,
    pub song: u8 }
fn join(v: Vec<Option<String>>, sep: &str) -> Option<String> { let v: Vec<String> = v.into_iter().flatten().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(); if v.is_empty() { None } else { Some(v.join(sep)) } }
fn some(on: bool, t: impl FnOnce() -> String) -> Option<String> { if on { Some(t()) } else { None } }
fn full(t: &str) -> Option<String> { if t.is_empty() { None } else { Some(t.to_string()) } }
fn n0(x: f64) -> String { let r = x.round(); format!("{}", if r == 0.0 { 0.0 } else { r }) }
fn n1(x: f64) -> String { if x >= 100.0 { n0(x) } else { format!("{x:.1}") } }
pub fn deg(c: f64, unit: &str) -> String { let f = c * 1.8 + 32.0; match unit { "Celsius" => format!("{}°C", n0(c)), "Both" => format!("{}°F ({}°C)", n0(f), n0(c)), _ => format!("{}°F", n0(f)) } }
pub fn messages(s: &Settings) -> Vec<String> { s.status.sets.iter().filter(|x| s.status.active.is_empty() || x.name == s.status.active).flat_map(|x| x.messages.clone()).filter(|m| !m.trim().is_empty()).collect() }
fn hms(o: &Opts, t: u64) -> String { let (h, m, s) = (t / 3600, t / 60 % 60, t % 60); let mut v = vec![]; if h > 0 { v.push(format!("{h}{}", o.l("h"))); } if h > 0 || m > 0 { v.push(format!("{m}{}", o.l("m"))); } if h == 0 { v.push(format!("{s}{}", o.l("s"))); } v.join(" ") }
pub fn away(c: &Ctx, secs: u64) -> String {
    let o = Opts(&c.s.opts);
    join(vec![full(o.s("a_icon")), Some(crate::talk::words(&c.s.away.msg, c)), some(o.b("a_time") && secs > 0, || format!("{} {}", o.lab("a_sm", "for"), hms(&o, secs)))], " ").unwrap_or_default()
}
pub fn clean_title(o: &Opts, m: &Media, level: u8, tidy: bool) -> (String, String) {
    let (mut t, mut a) = (m.title.clone(), m.artist.trim_end_matches(" - Topic").to_string());
    if tidy {
        t = crate::web::clean(&t);
        if let Some((x, y)) = t.clone().split_once(" - ") { let (x, y) = (x.trim(), y.trim()); if a.is_empty() || x.to_lowercase().contains(&a.to_lowercase()) || a.to_lowercase().replace(' ', "").contains(&x.to_lowercase().replace(' ', "")) { a = x.into(); t = y.into(); } }
    }
    if o.b("m_cut") { t = clip(&t, 48); a = clip(&a, 28); }
    if level >= 2 {
        let low = t.to_lowercase();
        if let Some(i) = [" ft. ", " ft ", " feat. ", " feat ", " featuring "].iter().filter_map(|w| low.find(w)).min() { if i > 0 && t.is_char_boundary(i) { t.truncate(i); } }
        t = clip(&t, 28); a = clip(&a, 18);
    }
    (t, if level >= 3 { String::new() } else { a })
}
pub fn mmss(x: f64) -> String { format!("{}:{:02}", (x / 60.0) as u32, (x % 60.0) as u32) }
/// Whether the words may show for this player, here and now.
fn sung(c: &Ctx, o: &Opts, id: &str) -> bool { o.b(if c.vr { "l_vr" } else { "l_dk" }) && if id == "spotify" { o.b("sp_ly") } else { o.b("l_on") } }
fn track<'a>(c: &Ctx<'a>, id: &str) -> &'a Media { if id == "spotify" { &c.l.spot } else { &c.l.media } }
fn marker(c: &Ctx, o: &Opts) -> String {
    match o.s("l_mark") { "Notes ♪ ♪ ♪" => "♪ ♪ ♪".into(), "Moving dots ♪ · · ·" => format!("♪{}", " ·".repeat((c.l.tick / 2 % 3) as usize + 1)), "The word instrumental" => format!("{}instrumental", if o.b("l_ic") { "♪ " } else { "" }), _ => format!("{}• • •", if o.b("l_ic") { "♪ " } else { "" }) }
}
/// The words being sung, in at most `room` characters. A long line is shown in parts, one after the other.
fn lyric(c: &Ctx, o: &Opts, id: &str, room: usize) -> Option<String> {
    let (m, now) = (track(c, id), c.now);
    if !m.playing || m.lyrics.is_empty() { return None; }
    if id == "spotify" && (o.b("sp_hide") || o.b("sp_ns")) { return None; }
    let nudge = o.n("l_ms") / 1000.0; let (brk, (since, gap)) = (o.b("l_brk"), m.gap(now, nudge));
    let line = m.line(now, nudge);
    // An intro, an empty line, or a long wait after the last words.
    if match &line { None => gap >= o.n("l_gap"), Some(t) if t.is_empty() => true, _ => gap >= o.n("l_gap") && since >= o.n("l_hold") } && (brk || line.as_deref().unwrap_or("").is_empty()) { return if brk { Some(marker(c, o)) } else { None }; }
    let t = line?;
    let t = if o.b("l_back") { let mut out = String::new(); let mut inside = String::new(); let mut d = 0; for c in t.chars() { if c == '(' { d += 1; } else if c == ')' && d > 0 { d -= 1; if d == 0 { out.push_str(&small(&inside)); inside.clear(); } } else if d > 0 { inside.push(c); } else { out.push(c); } } out.push_str(&inside); out } else { t };
    let icon = if o.b("l_ic") { "♪ " } else { "" };
    let room = room.min(crate::tunes::lyric_len(c)).saturating_sub(len(icon));
    if room < 8 { return None; }
    let (into, lasts) = m.within(now, nudge);
    if len(&t) <= room { return Some(format!("{icon}{}", crate::tunes::sing(&t, into / lasts.max(0.1), c))); }
    // Each part needs to stay up long enough for VRChat to show it.
    let most = ((lasts / 1.8) as usize).max(1);
    let mut parts: Vec<String> = vec![String::new()];
    for w in t.split_whitespace() {
        let p = parts.last_mut().unwrap();
        if p.is_empty() { p.push_str(w); } else if len(p) + 1 + len(w) + crate::tunes::dots(c) as usize <= room { p.push(' '); p.push_str(w); } else { parts.push(w.to_string()); }
    }
    let n = parts.len().min(most);
    let i = ((into / lasts.max(0.1) * n as f64) as usize).min(n - 1);
    let mut p = parts[i].clone();
    if (i == n - 1 && n < parts.len()) || (i + 1 < n && crate::tunes::dots(c)) { p.push('…'); }
    Some(format!("{icon}{}", crate::tunes::sing(&clip(&p, room), into / lasts.max(0.1) * n as f64 - i as f64, c)))
}
fn music(c: &Ctx, o: &Opts) -> Option<String> {
    let m = &c.l.media;
    if m.title.is_empty() || !(m.playing || o.b("m_paused")) { return None; }
    if o.b("m_brief") && !m.changed.map(|t| c.now.duration_since(t).as_secs_f64() < o.n("m_secs")).unwrap_or(false) { return None; }
    if yields(c, o) { return None; }
    let (t, a) = clean_title(o, m, c.song, o.b("m_tidy"));
    let prog = if m.dur <= 1.0 || c.song > 0 { None } else { let p = m.position(c.now).clamp(0.0, m.dur); match o.s("m_prog") { "Times" => Some(o.lab("m_sm", &format!("{}/{}", mmss(p), mmss(m.dur)))), "Progress bar" => Some(bar(p / m.dur, BAR)), _ => None } };
    // The album and the shuffle and repeat marks are the first to go when space runs out.
    let album = some(c.song == 0 && o.b("m_alb") && !m.album.is_empty() && !m.album.eq_ignore_ascii_case(&m.title), || format!("{} {}", o.lab("m_sm", "on"), clip(&m.album, 28)));
    let marks = some(c.song == 0, || format!("{}{}", if o.b("m_shuf") && m.shuffle { "🔀" } else { "" }, if o.b("m_rep") { match m.repeat { 1 => "🔂", 2 => "🔁", _ => "" } } else { "" }));
    join(vec![full(o.s(if m.playing { "m_play" } else { "m_pause" })), if c.song > 0 { None } else { full(o.s("m_words")).map(|w| o.lab("m_sm", &w)) }, Some(t), if a.is_empty() { None } else { join(vec![full(o.s("m_by")).map(|w| o.lab("m_sm", &w)), Some(a)], " ") }, album, prog, marks], " ")
}
/// Media player waits while the Spotify feature shows a song, so there is only ever one.
pub fn yields(c: &Ctx, o: &Opts) -> bool { o.s("sp_both") == "Spotify only" && c.l.spot.playing && c.s.features.iter().any(|f| f.id == "spotify" && f.on && if c.vr { f.vr } else { f.desk }) }
const BAR: usize = 8;
pub fn bar(k: f64, n: usize) -> String { let on = (k.clamp(0.0, 1.0) * n as f64).round() as usize; "▓".repeat(on) + &"░".repeat(n - on) }
/// Every piece a Spotify line can hold. Pieces marked private are left out here, so no line can show them.
fn pieces(c: &Ctx, o: &Opts) -> Vals {
    let (m, i) = (&c.l.spot, &c.l.sp);
    let known = i.state == "on" && i.title == m.title;
    // Without the connection, this PC still knows a few things about its own Spotify.
    let here = !known && c.l.spot_win.as_ref().map(|w| w.title == m.title).unwrap_or(false);
    let fav = o.b("sp_fav") && crate::song::is_fav(&c.s.favs, m);
    let (t, a) = clean_title(o, m, c.song.min(2), false);
    let mut v = Vals::new();
    let mut p = |k: &str, on: bool, x: String| { if on && !x.is_empty() { v.insert(k.into(), x); } };
    let pos = m.position(c.now).clamp(0.0, m.dur.max(0.0)); let timed = m.dur > 1.0;
    let state = !o.b("sp_np");
    p("icon", true, o.s(if m.playing || !state { "sp_i" } else { "sp_p" }).into());
    p("song", !o.b("sp_ns"), t); p("artist", !o.b("sp_na"), a); p("album", !o.b("sp_nb") && !m.album.eq_ignore_ascii_case(&m.title), clip(&m.album, 28));
    p("time", timed, format!("{}/{}", mmss(pos), mmss(m.dur))); p("time left", timed, format!("-{}", mmss((m.dur - pos).max(0.0)))); p("percent", timed, format!("{}%", n0(pos / m.dur.max(1.0) * 100.0)));
    p("progress bar", timed, bar(pos / m.dur.max(1.0), if c.song > 0 && o.b("sp_short") { 4 } else { BAR }));
    p("shuffle", m.shuffle, "🔀".into()); p("repeat", m.repeat > 0, if m.repeat == 1 { "🔂" } else { "🔁" }.into());
    p("favorite", fav, o.s("sp_il").into()); p("liked", fav || (known && i.liked.is_some()), o.s(if fav || i.liked == Some(true) { "sp_il" } else { "sp_in" }).into()); p("explicit", if known { i.explicit } else { c.l.marked.1 && c.l.marked.0 == m.title }, o.s("sp_ie").into());
    p("volume", (known || here) && !o.b("sp_nv"), if known { i.volume } else { c.l.mix }.map(|x| format!("{x}% {}", o.lab("sp_sm", "vol"))).unwrap_or_default()); p("device", (known || here) && !o.b("sp_nd"), if known { clip(&i.device, 24) } else if cfg!(feature = "quest") { "Quest".into() } else { "PC".into() });
    p("up next", known && !o.b("sp_ns") && c.song < 2, if i.next.is_empty() { String::new() } else { format!("{} {}", o.lab("sp_sm", "next"), i.next.iter().map(|x| clip(x, 20)).collect::<Vec<_>>().join(" / ")) });
    v
}
/// The Spotify line without its lyrics.
fn spotify(c: &Ctx, o: &Opts, tpl: &str) -> Option<String> {
    let m = &c.l.spot;
    if o.s("sp_both") == "Media player only" { return None; }
    if m.title.is_empty() { return full(if c.l.sp.state != "on" && !o.s("sp_wc").is_empty() { o.s("sp_wc") } else { o.s("sp_wn") }); }
    if o.b("sp_hide") { return if m.playing { full(o.s("sp_wh")) } else { None }; }
    if !m.playing { if o.b("sp_np") { return None; } if !o.b("sp_pa") { return full(o.s("sp_wp")); } }
    if o.b("sp_brief") && !m.changed.map(|t| c.now.duration_since(t).as_secs_f64() < o.n("sp_secs")).unwrap_or(false) { return None; }
    let mut v = pieces(c, o);
    if tpl.contains("{lyric}") { if let Some(t) = lyric(c, o, "spotify", 90) { v.insert("lyric".into(), t); } }
    let line = if !tpl.trim().is_empty() { tpl } else if o.b("sp_party") && !o.s("sp_pline").is_empty() { o.s("sp_pline") } else { match o.s("sp_ready") { "Song by artist" => "{icon} {song} by {artist}", "Artist - song, liked" => "{icon} {artist} - {song} {liked}", "Song and time left" => "{icon} {song} {time left}", "Song, device and volume" => "{icon} {song} on {device} {volume}", "Just the song" => "{icon} {song}", _ => "" } };
    // An icon by itself says nothing.
    if !line.is_empty() { let mut w = v.clone(); w.remove("icon"); return crate::compose::fill(&line.replace("{icon}", ""), &w).and_then(|_| crate::compose::fill(line, &v)); }
    let all = c.song == 0; let get = |k: &str, on: bool| if on { v.get(k).cloned() } else { None };
    let song = get("song", o.b("sp_song")); let artist = get("artist", o.b("sp_art") && c.song < 3);
    let artist = artist.map(|a| if song.is_some() { format!("{} {a}", o.lab("sp_sm", "by")) } else { a });
    let prog = match o.s("sp_prog") { "Times" => get("time", all), "Small raised times" => get("time", all).map(|t| small(&t)), "Progress bar" => get("progress bar", all || (c.song == 1 && o.b("sp_short"))), "Time left" => get("time left", all), "Percent" => get("percent", all), _ => None };
    let marks = format!("{}{}", get("shuffle", all && o.b("sp_shuf")).unwrap_or_default(), get("repeat", all && o.b("sp_rep")).unwrap_or_default());
    let head = join(vec![song, artist, get("favorite", all).or(get("liked", all && o.b("sp_like"))), get("explicit", all && o.b("sp_exp")), prog, full(&marks)], " ");
    let sep = if o.s("sp_s").is_empty() { " ".to_string() } else { format!(" {} ", o.s("sp_s")) };
    let body = join(vec![head, get("album", all && o.b("sp_alb")), get("volume", all && o.b("sp_vol")), get("device", all && o.b("sp_dev")).map(|d| format!("{} {d}", o.lab("sp_sm", "on")))], &sep)?;
    join(vec![get("icon", true), Some(body)], " ")
}
/// The song line of Media player or Spotify, without lyrics.
fn song_line(id: &str, c: &Ctx, o: &Opts) -> Option<String> { if let Some(t) = crate::tunes::song(id, c) { return Some(t); } if id == "spotify" { spotify(c, o, "") } else { music(c, o) } }
pub fn heart(c: &Ctx) -> Option<String> {
    let (o, h, r) = (Opts(&c.s.opts), &c.s.heart, &c.l.hr);
    let fresh = r.fresh(c.now, o.n("h_gone"));
    let live = if o.b("h_only") || (o.b("h_hide") && !fresh) { None } else { r.bpm(c.now, o.b("h_smooth") && fresh, o.n("h_fix")) };
    if live.is_none() && !o.b("h_only") { return None; }
    let main = live.map(|b| {
        let t = if b < h.low { &h.t_rest } else if b > h.high { &h.t_high } else { &h.t_act };
        let mut t = t.replace("{bpm}", &b.to_string());
        if t.contains(" bpm") { t = t.replace(" bpm", &format!(" {}", o.lab("h_sm", "bpm"))); }
        if o.b("h_beat") && r.beat { t = t.replacen('♥', "♡", 1); }
        t
    });
    let p = r.period(o.s("h_per"));
    let st = |k: &str, w: &str, v: Option<u16>| if o.b(k) && !(c.short && !o.b("h_only")) { v.map(|v| format!("{v} {}", o.lab("h_sm", w))) } else { None };
    join(vec![main, some(live.is_some() && o.b("h_arr"), || r.trend(c.now).into()), st("h_avg", "avg", p.map(|x| x.0)), st("h_max", "max", p.map(|x| x.2)), st("h_min", "min", p.map(|x| x.1))], " ")
}
fn app(c: &Ctx, o: &Opts) -> Option<String> {
    let first = full(o.s(if c.vr { "w_vr" } else { "w_dk" }));
    let name = &c.l.app;
    let bare = matches!(c.tight, 2 | 3);
    if !o.b("w_name") || name.is_empty() || (name.eq_ignore_ascii_case("vrchat") && !o.b("w_vrc")) { return first; }
    let r = c.s.apps.iter().find(|a| a.name == *name);
    let quote = |t: &str| if o.b("w_q") { format!("'{t}'") } else { t.to_string() };
    let shown = match r { Some(a) if a.private => { let p = o.s("w_priv"); if p.is_empty() { return None; } p.to_string() } Some(a) if !a.alias.trim().is_empty() => quote(a.alias.trim()), _ => quote(&clip(name, 32)) };
    let title = r.filter(|a| a.title && !a.private && o.b("w_title") && !c.short && !c.l.title.is_empty()).map(|_| format!("({})", clip(&c.l.title, o.n("w_cut") as usize)));
    join(if bare { vec![Some(shown)] } else { vec![first, full(o.s(if c.vr { "w_jv" } else { "w_jd" })).map(|w| o.lab("w_sm", &w)), Some(shown), title] }, " ")
}
fn pc(c: &Ctx, o: &Opts) -> Option<String> {
    let t = &c.l.stats;
    // Names people chose never change, however little space there is.
    let name = |small: &str, mine: &str, own: bool, real: &str, plain: &str| o.lab(small, &if !o.s(mine).is_empty() { o.s(mine).to_string() } else if own && !real.is_empty() { real.replace('-', " ") } else { plain.to_string() });
    let word = |small: &str, icon: &str, w: &str| if o.b("p_ic") { icon.to_string() } else { o.lab(small, w) };
    let pct = |small: &str, x: f64| format!("{}{}", n0(x), o.lab(small, "%"));
    let snug = !matches!(c.tight, 0 | 4);
    let gb = |small: &str, round: &str, tot: &str, x: f64, total: Option<f64>| format!("{}{}{}", if o.b(round) || snug { n0(x) } else { format!("{x:.1}") }, if o.b(tot) && !snug { total.map(|t| format!("/{}", n0(t))).unwrap_or_default() } else { String::new() }, o.lab(small, "GB"));
    let unit = match o.s("p_unit") { "Swap between both" => if c.l.tick / 5 % 2 == 0 { "Fahrenheit" } else { "Celsius" }, x => x };
    let sep = if o.s("p_sep").is_empty() { " ".to_string() } else { format!(" {} ", o.s("p_sep")) };
    let i = |k: &str, v: Option<String>| if o.b(k) { v } else { None };
    join(vec![
        i("p_cpu", t.cpu.map(|x| format!("{} {}", name("p_cs", "p_cn", o.b("p_co"), &t.cpu_name, "CPU"), if o.b("p_cr") || c.short { pct("p_cs", x as f64) } else { format!("{x:.1}{}", o.lab("p_cs", "%")) }))),
        i("p_gpu", t.gpu.map(|x| format!("{} {}", name("p_gs", "p_gn", o.b("p_go"), &t.gpu_name, "GPU"), pct("p_gs", x as f64)))),
        i("p_temp", t.gpu_temp.map(|x| format!("{} {}", word("p_gs", "🌡", "temp"), deg(x as f64, unit)))),
        i("p_watt", t.gpu_watt.map(|x| if o.b("p_ic") { format!("⚡ {x}{}", o.lab("p_gs", "W")) } else { format!("{x}{}", o.lab("p_gs", "W")) })),
        i("p_fan", t.gpu_fan.map(|x| format!("{} {}", word("p_gs", "🌀", "fan"), pct("p_gs", x as f64)))),
        i("p_vram", t.vram.map(|x| format!("{} {}", name("p_vs", "p_vn", false, "", "VRAM"), gb("p_vs", "p_vr", "p_vt", x, t.vram_total)))),
        i("p_ram", t.ram.map(|x| format!("{} {}", name("p_rs", "p_rn", false, "", "RAM"), gb("p_rs", "p_rr", "p_rt", x, t.ram_total)))),
    ], &sep)
}
fn net(c: &Ctx, o: &Opts) -> Option<String> {
    let t = &c.l.stats;
    let sp = |w: &str, x: f64| format!("{} {}{}", o.lab("n_sm", w), n1(x), o.lab("n_sm", "mbps"));
    let i = |k: &str, v: Option<String>| if o.b(k) { v } else { None };
    join(vec![i("n_dn", t.down.map(|x| if o.b("n_ic") { format!("↓ {}{}", n1(x), o.lab("n_sm", "mbps")) } else { sp("down", x) })), i("n_up", t.up.map(|x| if o.b("n_ic") { format!("↑ {}{}", n1(x), o.lab("n_sm", "mbps")) } else { sp("up", x) })), i("n_use", t.down.filter(|_| t.best > 0.0).map(|x| format!("{} {}{}", o.lab("n_sm", "used"), n0(x / t.best * 100.0), o.lab("n_sm", "%")))), i("n_max", some(t.best > 0.0, || sp("best", t.best))), i("n_tot", some(t.total > 0.0, || format!("{} {}{}", o.lab("n_sm", "total"), n1(t.total), o.lab("n_sm", "gb"))))], " ¦ ")
}
fn tiktok(c: &Ctx, o: &Opts) -> Option<String> {
    use crate::tiktok::{short, Event};
    let t = &c.l.tik;
    if !t.live(c.now) { return None; }
    if let Some((e, at)) = &t.event {
        if c.now.duration_since(*at).as_secs_f64() < o.n("tt_secs") {
            let named = |w: &str| o.b("tt_names") && !w.is_empty();
            match e {
                Event::Follow(w) if o.b("tt_f") => return Some(if named(w) { format!("💗 {w} {}", o.lab("tt_sm", "followed")) } else { format!("💗 {}", o.lab("tt_sm", "new follower")) }),
                Event::Gift { who, what, count } if o.b("tt_g") => { let what = if *count > 1 { format!("{what} x{count}") } else { what.clone() }; return Some(if named(who) { format!("🎁 {what} {} {who}", o.lab("tt_sm", "from")) } else { format!("🎁 {what}") }); }
                _ => {}
            }
        }
    }
    let says = join(vec![if o.b("tt_v") { t.viewers.map(|n| format!("{} {}", short(n), o.lab("tt_sm", "watching"))) } else { None }, if o.b("tt_l") && !c.short { t.likes.map(|n| format!("{} {}", short(n), o.lab("tt_sm", "likes"))) } else { None }], " ¦ ")?;
    join(vec![if matches!(c.tight, 3..=5) { None } else { full(o.s("tt_i")) }, Some(says)], " ")
}
fn clock(c: &Ctx, o: &Opts) -> (String, String) {
    let _ = c;
    let (h, m, z) = crate::win::clock_in(o.s("t_zone"));
    (if o.b("t_24") { format!("{h:02}:{m:02}") } else { format!("{}:{m:02} {}", if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "AM" } else { "PM" }) }, z)
}
fn weather(c: &Ctx, o: &Opts) -> Option<String> {
    let w = &c.l.wx;
    let t = w.temp?;
    let u = o.s("x_unit");
    let wind = |k: f64| if u == "Celsius" { format!("{} {}{}", o.lab("x_sm", "wind"), n0(k), o.lab("x_sm", "kmh")) } else { format!("{} {}{}", o.lab("x_sm", "wind"), n0(k * 0.6214), o.lab("x_sm", "mph")) };
    join(vec![some(o.b("x_ic"), || w.icon.into()), Some(deg(t, u)), some(o.b("x_sky"), || w.sky.into()), if o.b("x_feel") && !c.short { w.feels.map(|x| format!("{} {}", o.lab("x_sm", "feels"), deg(x, if u == "Both" { "Fahrenheit" } else { u }))) } else { None }, if o.b("x_wind") && !c.short { w.wind.map(wind) } else { None }, if o.b("x_hum") { w.humidity.map(|x| format!("{} {}{}", o.lab("x_sm", "humidity"), n0(x), o.lab("x_sm", "%"))) } else { None }], " ")
}
fn radar(c: &Ctx, o: &Opts) -> Option<String> {
    let r = &c.l.radar;
    if !c.l.vrchat || r.world.is_empty() { return None; }
    if let Some((k, t, at)) = &r.event { if c.now.duration_since(*at).as_secs_f64() < o.n("r_secs") && o.b(match k { 'j' => "r_j", 'l' => "r_l", _ => "r_p" }) { return Some(format!("{} {}", match k { 'j' => "👋", 'l' => "🚪", _ => "📸" }, clip(t, 50))); } }
    join(vec![Some(format!("🌐 {}", clip(&r.world, if c.short { 24 } else { 40 }))), some(o.b("r_n") && !r.people.is_empty(), || format!("{} {}", r.people.len(), o.lab("r_sm", "here"))), some(o.b("r_t"), || r.kind.clone()), some(o.b("r_reg"), || r.region.clone()), some(o.b("r_s") && !c.short, || format!("{} {}, {} {}", r.worlds, o.lab("r_sm", "worlds"), r.met.len(), o.lab("r_sm", "met")))], " ¦ ")
}
/// How a standalone headset is doing. Android only shares the frame rate of a game with that game, so it is not here.
fn headset(c: &Ctx, o: &Opts) -> Option<String> {
    let hot = c.l.heat >= HOT;
    if o.b("g_quiet") && !hot { return None; }
    join(vec![if o.b("g_temp") { c.l.warm.map(|x| format!("{} {}", o.lab("g_sm", "temp"), deg(x, o.s("g_unit")))) } else { None }, if o.b("g_mem") { c.l.mem.map(|x| format!("{} {}{}", o.lab("g_sm", "ram"), n1(x), if o.b("g_sm") { o.l("gb") } else { " GB".into() })) } else { None }, some(o.b("g_hot") && hot, || "🔥 running hot".into())], " ¦ ")
}
/// The level where Android starts to slow the headset down.
pub const HOT: u8 = 2;
fn fps(c: &Ctx, o: &Opts) -> Option<String> {
    if cfg!(feature = "quest") { return headset(c, o); }
    let (n, drop, hz) = c.l.fps?;
    if o.b("g_quiet") && drop == 0 && (hz == 0 || n as f64 >= hz as f64 * 0.9) { return None; }
    join(vec![some(o.b("g_fps"), || format!("{n} {}", o.lab("g_sm", "fps"))), some(o.b("g_drop"), || format!("{drop} {}", o.lab("g_sm", "dropped")))], " ¦ ")
}
fn battery(c: &Ctx, o: &Opts) -> Option<String> {
    let low = o.n("g_low");
    #[cfg(feature = "quest")] let front = "🔋 "; #[cfg(not(feature = "quest"))] let front = "";
    join(c.l.gear.iter().filter(|g| o.b(match g.0 { 'h' => "g_hmd", 'c' => "g_con", _ => "g_trk" }) && (!o.b("g_lowonly") || (g.2 as f64) < low)).map(|g| Some(format!("{}{} {}{}", if (g.2 as f64) < low { "🪫" } else { "" }, o.lab("g_sm", &g.1), g.2, o.lab("g_sm", "%")))).collect(), " ").map(|t| format!("{}{t}", if t.starts_with("🪫") { "" } else { front }))
}
/// How many dabs today, for the normal chatbox and for a session.
pub fn dabs(o: &Opts, n: u32) -> String { format!("💨 {n} {}", o.l(if n == 1 { "dab today" } else { "dabs today" })) }
/// The feature's line, or nothing when it has nothing to say.
pub fn line(f: &Feature, c: &Ctx) -> Option<String> {
    let o = Opts(&c.s.opts);
    if f.id == "spotify" && !f.tpl.trim().is_empty() { return spotify(c, &o, &f.tpl).map(|t| caps(&o, t)); }
    if !f.tpl.trim().is_empty() && f.id != "heart" && f.id != "status" { return crate::compose::fill(&f.tpl, &values(&f.id, c)).map(|t| caps(&o, t)); }
    let t = match f.id.as_str() {
        "status" => { let m = messages(c.s); let t = if m.is_empty() { String::new() } else { crate::talk::words(&m[c.l.cur % m.len()], c) }; if t.trim().is_empty() { None } else { join(vec![if o.b("s_ic") && !c.s.status_icons.is_empty() { Some(c.s.status_icons[c.l.icon % c.s.status_icons.len()].clone()) } else { None }, Some(t)], " ") } }
        "heart" => heart(c), "app" => app(c, &o),
        "music" | "spotify" => { let m = song_line(&f.id, c, &o); let y = if m.is_some() && sung(c, &o, &f.id) { lyric(c, &o, &f.id, 90).map(|t| crate::tunes::lyric(t, c)) } else { None }; join(vec![m, y], &c.s.sep) }
        "pc" => pc(c, &o), "net" => net(c, &o), "weather" => weather(c, &o), "world" => radar(c, &o), "fps" => fps(c, &o), "battery" => battery(c, &o), "tiktok" => tiktok(c, &o),
        "time" => { let (t, z) = clock(c, &o); join(vec![full(o.s("t_lab")).map(|w| o.lab("t_sm", &w)), Some(t), some(o.b("t_z") && matches!(c.tight, 0 | 4), || o.lab("t_sm", &z))], " ") }
        "dabs" => { let n = c.l.peak.dabs.last(crate::win::day(), 1); (c.s.peak.on && n > 0).then(|| dabs(&o, n)) }
        "sound" => c.l.sound.as_ref().filter(|x| c.now.duration_since(x.1) < Duration::try_from_secs_f64(o.n("k_secs")).unwrap_or_default()).and_then(|x| join(vec![full(o.s("k_icon")), full(o.s("k_words")).map(|w| o.lab("k_sm", &w)), Some(clip(&x.0, 40))], " ")),
        id => crate::x::line(id, c),
    };
    let icon = match f.id.as_str() { _ if matches!(c.tight, 3..=5) => "", "heart" => o.s("i_heart"), "app" => o.s("i_app"), "pc" => o.s("i_pc"), "time" => o.s("i_time"), "net" => o.s("i_net"), "weather" => o.s("i_weather"), _ => "" };
    // Your own heart takes the place of the one in the wording.
    let t = t.map(|t| if f.id == "heart" && !icon.is_empty() { t.trim_start_matches(['♥', '♡', ' ']).to_string() } else { t });
    t.map(|t| caps(&o, if icon.is_empty() { t } else { format!("{icon} {t}") }))
}
/// Puts the layout around the finished lines. The first and last parts are the top and bottom lines.
pub fn render(items: &[(String, String)], y: &Layout, sep: &str) -> (Vec<(String, String)>, String) {
    let (top, bot) = (y.top.trim(), y.bot.trim());
    let mut parts: Vec<(String, String)> = items.to_vec();
    let n = parts.len();
    let around = |t: &str, a: bool, b: bool| format!("{}{t}{}", if a { &y.l } else { "" }, if b { &y.r } else { "" });
    for (i, p) in parts.iter_mut().enumerate() { p.1 = if sep == "\n" { p.1.lines().map(|x| around(x, true, true)).collect::<Vec<_>>().join("\n") } else { around(&p.1, i == 0, i == n - 1) }; }
    let mut text = parts.iter().map(|p| p.1.as_str()).collect::<Vec<_>>().join(sep);
    if n > 0 && !top.is_empty() { text = format!("{top}\n{text}"); parts.insert(0, ("top".into(), top.into())); }
    if n > 0 && !bot.is_empty() { text = format!("{text}\n{bot}"); parts.push(("bot".into(), bot.into())); }
    (parts, text)
}
/// The layout as picked, then without its sides, then bare, for when space is short.
fn thinner(s: &Settings) -> Vec<Layout> {
    let y = s.layout.clone();
    if !Opts(&s.opts).b("give") { return vec![y]; }
    vec![y.clone(), Layout { l: String::new(), r: String::new(), ..y }, Layout::default()]
}
/// Roughly how wide VRChat draws a line of PC stats, where 29 is about a full row (measured from a recording).
pub fn width(t: &str) -> f64 { t.chars().map(|c| match c as u32 { 0x2070..=0x209f | 0x1d2c..=0x1dbf | 0x2b0..=0x2ff | 0xb2 | 0xb3 | 0xb9 | 0xfe6a => 0.6, 0xfe0f | 0x200d => 0.0, 0x2600..=0x27bf | 0x3000..=0xff60 | 0x1f000.. => 1.9, _ => 1.0 }).sum() }
const ROW: f64 = 29.0;
/// Inside a layout with sides, PC stats fill the row and carry on below, so each row gets both its sides.
fn rows(t: &str, sep: &str, room: f64) -> String {
    if sep.trim().is_empty() || width(t) <= room { return t.to_string(); }
    let mut out: Vec<String> = vec![];
    for bit in t.split(sep) { match out.last_mut() { Some(r) if width(r) + width(sep) + width(bit) <= room => { r.push_str(sep); r.push_str(bit); } _ => out.push(bit.into()) } }
    out.join("\n")
}
fn fits(text: &str, spare: usize) -> bool { fits_in(text, spare, (0, 0)) }
/// With some letters and lines kept free for what goes around it later.
fn fits_in(text: &str, spare: usize, free: (usize, usize)) -> bool { len(text) + spare + free.0 <= LIMIT && crate::compose::rows(text) + free.1 <= crate::compose::LINES }
/// A few lines that take over the whole chatbox, inside the layout when there is room.
pub fn takeover(s: &Settings, id: &str, lines: &[String]) -> Built {
    let items: Vec<_> = lines.iter().map(|t| (id.to_string(), t.clone())).collect();
    let (parts, text) = thinner(s).iter().map(|y| render(&items, y, "\n")).find(|r| fits(&r.1, 0)).unwrap_or_else(|| render(&items, &Layout::default(), "\n"));
    Built { text, parts, dropped: vec![], close: false }
}
/// One message on its own, like an away message, inside the layout when there is room.
pub fn alone(s: &Settings, id: &str, text: String) -> Built {
    let items = vec![(id.to_string(), clip(&text, LIMIT))];
    let (parts, text) = thinner(s).iter().map(|y| render(&items, y, &s.sep)).find(|r| fits(&r.1, 0)).unwrap_or_else(|| render(&items, &Layout::default(), &s.sep));
    Built { text, parts, dropped: vec![], close: false }
}
/// Fits everything into one message. The song and lyrics give way first, then wording gets shorter,
/// and only then is a feature left out.
#[cfg(test)] pub fn everything(s: &Settings, l: &Live, now: Instant, vr: bool) -> Built { everything_in(s, l, now, vr, (0, 0)) }
/// Every part that is on, as it would like to be, without making anything fit.
pub fn whole(s: &Settings, l: &Live, now: Instant, vr: bool) -> Vec<(String, String)> { let c = Ctx { s, l, now, vr, short: false, song: 0, tight: 0 }; on_now(s, vr).into_iter().filter_map(|f| line(f, &c).map(|t| (f.id.clone(), t))).collect() }
fn on_now(s: &Settings, vr: bool) -> Vec<&Feature> { s.features.iter().filter(|f| crate::settings::READY.contains(&f.id.as_str()) && f.on && !f.hidden && (if vr { f.vr || f.id == "fps" || f.id == "battery" } else { f.desk && f.id != "fps" && f.id != "battery" })).collect() }
pub fn everything_in(s: &Settings, l: &Live, now: Instant, vr: bool, free: (usize, usize)) -> Built { built(s, l, now, vr, free, None).unwrap() }
/// How many letters longer the other statuses are than the one that shows, longest first and ending in 0.
/// Room kept for the longest means nothing else moves while messages rotate.
pub fn spares(s: &Settings, l: &Live) -> Vec<usize> { let m = messages(s); let now = m.get(l.cur % m.len().max(1)).map(|m| len(m)).unwrap_or(0); let mut v: Vec<usize> = m.iter().map(|m| len(m).saturating_sub(now)).chain([0]).collect(); v.sort_unstable_by(|a, b| b.cmp(a)); v.dedup(); v }
/// How a song look is fitted in: letters kept for longer statuses, and whether its title may be cut really short.
#[derive(Clone, Copy)]
pub struct Look { pub keep: usize, pub small: bool }
/// Your choices, but shorter: one degree instead of both, then no words for the sky, then the PC stats one by one.
fn shorter(s: &Settings, level: u8) -> Settings {
    let mut s = s.clone(); let has = |s: &Settings, k: &str| Opts(&s.opts).b(k);
    if level >= 1 { for k in ["p_unit", "x_unit"] { if Opts(&s.opts).s(k) == "Both" { s.opts.insert(k.into(), "Fahrenheit".into()); } } }
    if level >= 2 { for k in ["x_sky", "x_feel", "x_wind"] { s.opts.insert(k.into(), false.into()); } }
    // CPU or GPU always stays, so the line itself never goes this way.
    if has(&s, "p_cpu") || has(&s, "p_gpu") { for (k, at) in [("p_fan", 4), ("p_watt", 5), ("p_temp", 5), ("p_ram", 6), ("p_vram", 7)] { if level >= at { s.opts.insert(k.into(), false.into()); } } }
    s
}
/// With `look`, the song line is the song look that is worn, so its room is kept from the start, and so are that many
/// letters for longer statuses. Nothing when that does not fit. Without letters to keep it always gives something.
pub fn built(s: &Settings, l: &Live, now: Instant, vr: bool, free: (usize, usize), look: Option<Look>) -> Option<Built> {
    let (keep, small, look) = (look.map_or(0, |x| x.keep), look.map_or(true, |x| x.small), look.is_some());
    let limit = LIMIT - free.0;
    let o = Opts(&s.opts);
    let shown = on_now(s, vr);
    let ctx = Ctx { s, l, now, vr, short: false, song: 0, tight: 0 };
    // The song the lyrics belong to. Only one of the two players gets to show its words.
    let has = |id: &str| shown.iter().any(|f| f.id == id);
    let lead = if has("spotify") && (!has("music") || l.spot.playing) && spotify(&ctx, &o, "").is_some() { "spotify" } else { "music" };
    let mine = shown.iter().any(|f| f.id == lead && f.tpl.trim().is_empty());
    let song = track(&ctx, lead);
    let sings = mine && sung(&ctx, &o, lead) && song.playing && !song.lyrics.is_empty() && song_line(lead, &ctx, &o).is_some() && !(lead == "spotify" && (o.b("sp_hide") || o.b("sp_ns")));
    let (hide, whole) = (o.s("l_title") == "Hide the song name", o.s("l_title") == "Always keep the full song");
    let room = o.n("l_room").max(8.0) as usize;
    // The lyric is added afterwards, so ask for the song line alone.
    let gather_as = |s: &Settings, (short, song, tight): (bool, u8, u8)| -> Vec<(String, String)> {
        let o = Opts(&s.opts);
        // Past the usual steps a song look gets smaller itself, with thinner gaps around it.
        let pinch = tight.saturating_sub(5); let c = Ctx { s, l, now, vr, short, song, tight: if pinch > 0 { 3 } else { tight } };
        shown.iter().filter_map(|f| { let t = if look && (f.id == "music" || f.id == "spotify") { if f.id == lead { crate::looks::stand(&c, pinch) } else { None } } else if (f.id == "music" || f.id == "spotify") && f.tpl.trim().is_empty() { song_line(&f.id, &c, &o).map(|t| caps(&o, t)) } else { line(f, &c) }; let t = match f.id.as_str() { "pc" if pinch > 0 && !o.s("p_sep").trim().is_empty() => t.map(|t| t.replace(&format!(" {} ", o.s("p_sep")), &format!("{} ", o.s("p_sep")))), "status" if pinch > 1 && o.b("s_ic") => t.map(|t| s.status_icons.get(l.icon % s.status_icons.len().max(1)).and_then(|i| t.strip_prefix(&format!("{i} "))).map(String::from).unwrap_or(t)), _ => t }; t.map(|t| (f.id.clone(), t)) }).collect()
    };
    let gather = |step| gather_as(s, step);
    let psep = format!(" {} ", o.s("p_sep"));
    let tsep = format!("{} ", o.s("p_sep"));
    let draw = |v: &[(String, String)], y: &Layout| {
        if s.sep != "\n" || (y.l.trim().is_empty() && y.r.trim().is_empty()) { return render(v, y, &s.sep); }
        let v: Vec<_> = v.iter().map(|x| if x.0 == "pc" { (x.0.clone(), rows(&x.1, if x.1.contains(&psep) { &psep } else { &tsep }, ROW - width(&y.l) - width(&y.r))) } else { x.clone() }).collect();
        render(&v, y, &s.sep)
    };
    // Measured with the longest status, so the layout holds still while messages rotate.
    let spare = if look { keep } else { spares(s, l)[0] };
    // One digit percentages count as two, so a layout doesn't come and go with the numbers.
    let digits = |t: &str| { let c: Vec<char> = t.chars().collect(); (1..c.len()).filter(|&i| (c[i] == '%' || c[i] == '﹪') && c[i - 1].is_ascii_digit() && (i < 2 || !c[i - 2].is_ascii_digit())).count() };
    let spare_now = spare; let spare = |v: &[(String, String)]| (if v.iter().any(|x| x.0 == "status") { spare_now } else { 0 }) + v.iter().filter(|x| x.0 == "pc").map(|x| digits(&x.1)).sum::<usize>();
    let with_lyric = |v: &[(String, String)], t: String| -> Vec<(String, String)> {
        let mut v = v.to_vec();
        match v.iter_mut().find(|x| x.0 == lead) { Some(x) => x.1 = format!("{}{}{t}", x.1, s.sep), None => { let i = shown.iter().take_while(|f| f.id != lead).filter(|f| v.iter().any(|x| x.0 == f.id)).count(); v.insert(i, (lead.into(), t)); } }
        v
    };
    // The first five keep lines as people know them. The rest save a few letters where it shows least.
    let steps = [(false, 0, 0), (false, 1, 0), (false, 2, 0), (true, 2, 0), (true, 3, 0), (true, 3, 4), (true, 3, 1), (true, 3, 5), (true, 4, 0), (true, 4, 5), (true, 3, 2), (true, 3, 3), (true, 4, 3)];
    let layouts = thinner(s);
    let snug = Layout { l: s.layout.l.trim().into(), r: s.layout.r.trim().into(), ..s.layout.clone() };
    let last = layouts.len() - 1;
    // Layout, letters kept for the lyric, and how many of the steps it may use. "On desktop" is only cut
    // to keep a feature, or to keep a layout's top and bottom while lyrics show.
    let mut tries: Vec<(&Layout, usize, usize)> = vec![];
    if sings { for (i, y) in layouts.iter().enumerate() { tries.extend([(y, room.max(34), 5), (y, room, 5)]); if i == 0 { tries.push((&snug, room, 10)); } tries.push((y, room, if i == 1 && last == 2 { 13 } else { 10 })); } }
    if sings { tries.push((&layouts[last], room, 13)); }
    for (i, y) in layouts.iter().enumerate() { if i == 0 { tries.extend([(y, 0, 5), (&snug, 0, 10)]); } tries.push((y, 0, if i == last { 13 } else { 10 })); }
    for (y, want, most) in tries {
        for step in &steps[..most] {
            if (whole && want > 0 && step.1 > 0) || (look && step.1 == 4) { continue; }
            // Step 4 for the song: its lyric takes the title's place, or without lyrics the title is cut to 20 letters.
            let mut v = gather((step.0, step.1.min(3), step.2));
            let title = if step.1 == 4 || (hide && want > 0 && !look) { v.iter().position(|x| x.0 == lead).map(|i| v.remove(i).1) } else { None };
            {
                if want == 0 { let v = match &title { Some(t) => with_lyric(&v, clip(t, 20)), None => v.clone() }; let r = draw(&v, y); if fits_in(&r.1, spare(&v), free) { return Some(Built { text: r.1, parts: r.0, dropped: vec![], close: false }); } continue; }
                let probe = draw(&with_lyric(&v, "x".into()), y).1;
                let used = len(&probe) - 1 + spare(&v);
                if used + want > limit || !fits_in(&probe, 0, free) { continue; }
                let v = match lyric(&ctx, &o, lead, limit.saturating_sub(used)) { Some(t) => with_lyric(&v, clip(&caps(&o, crate::tunes::lyric(t, &ctx)), limit.saturating_sub(used))), None => match title { Some(t) => with_lyric(&v, clip(&t, limit.saturating_sub(used))), None => v.clone() } };
                let r = draw(&v, y); let r = if s.x.tunes.ly_split && !fits_in(&r.1, 0, free) { draw(&crate::tunes::flat(v, lead), y) } else { r };
                return Some(Built { text: r.1, parts: r.0, dropped: vec![], close: false });
            }
        }
    }
    // Still too much. Wording, gaps and small extras go before a whole part does, and a frame gives up its gaps.
    let close = crate::frame::close; let thin = Layout { top: close(&layouts[last].top), bot: close(&layouts[last].bot), ..layouts[last].clone() };
    let give = crate::frame::gives(s); let wide = (free.0.saturating_sub(give), free.1);
    let ways: Vec<Vec<(String, String)>> = (0..8u8).map(|n| gather_as(&shorter(s, n), (true, 3, match (look, n) { (true, 0..=3) if small => 8, (true, _) | (false, 3..=u8::MAX) => 7, _ => 6 }))).collect();
    let all = gather((true, 3, 3)).len(); let whole = |v: &[(String, String)]| v.len() == all;
    let done = |v: &[(String, String)], hold: usize, dropped: &[String]| { let r = draw(v, &thin); fits_in(&r.1, hold, wide).then(|| Built { close: give > 0, text: r.1, parts: r.0, dropped: dropped.to_vec() }) };
    // The same for as many statuses as possible, so nothing moves while they rotate.
    let more = |v: &[(String, String)], k: usize| { let st = v.iter().any(|x| x.0 == "status"); spare(v) - if st { spare_now } else { 0 } + if st { k } else { 0 } };
    for k in if look { vec![keep] } else { spares(s, l) } { for v in ways[..4].iter().filter(|v| whole(v)) { if let Some(b) = done(v, more(v, k), &[]) { return Some(b); } } }
    if keep > 0 || !small { return None; }
    for v in ways[4..].iter().filter(|v| whole(v)) { if let Some(b) = done(v, 0, &[]) { return Some(b); } }
    // Only now a part is left out, from the end, and the rest gets as much of its wording back as fits.
    let mut dropped: Vec<String> = vec![];
    loop {
        let base = gather((true, 3, if look { 7 } else { 3 })); let left = base.len().saturating_sub(dropped.len());
        for v in std::iter::once(&base).chain(&ways) { if left > 0 && v.len() == base.len() { if let Some(b) = done(&v[..left], 0, &dropped) { return Some(b); } } }
        if left <= 1 { let mut b = alone(s, base.first().map(|x| x.0.as_str()).unwrap_or(""), base.first().map(|x| x.1.clone()).unwrap_or_default()); b.dropped = dropped; return Some(b); }
        dropped.insert(0, base[left - 1].0.clone());
    }
}
fn caps(o: &Opts, t: String) -> String { if o.b("caps") { t.to_uppercase() } else { t } }
/// What each {name} stands for in a line people write themselves.
pub fn values(id: &str, c: &Ctx) -> Vals {
    let (o, l) = (Opts(&c.s.opts), c.l);
    let mut v = Vals::new();
    let mut p = |k: &str, x: Option<String>| { if let Some(x) = x { v.insert(k.into(), x); } };
    match id {
        "app" => { let r = c.s.apps.iter().find(|a| a.name == l.app); p("app", match r { Some(a) if a.private => full(o.s("w_priv")), Some(a) if !a.alias.is_empty() => Some(a.alias.clone()), _ => full(&l.app) }); p("mode", full(o.s(if c.vr { "w_vr" } else { "w_dk" }))); }
        "music" => if music(c, &o).is_some() { let (t, a) = clean_title(&o, &l.media, c.song, o.b("m_tidy")); p("song", Some(t)); p("artist", Some(a)); p("album", full(&l.media.album)); p("time", some(l.media.dur > 1.0, || format!("{}/{}", mmss(l.media.position(c.now).min(l.media.dur)), mmss(l.media.dur)))); p("lyric", lyric(c, &o, "music", 90)); },
        "pc" => { let t = &l.stats; p("cpu", t.cpu.map(|x| format!("{} {}%", t.cpu_name, n0(x as f64)))); p("gpu", t.gpu.map(|x| format!("{} {x}%", t.gpu_name))); p("gpu temp", t.gpu_temp.map(|x| deg(x as f64, o.s("p_unit")))); p("vram", t.vram.map(|x| format!("VRAM {x:.1} GB"))); p("ram", t.ram.map(|x| format!("RAM {x:.1} GB"))); }
        "time" => { let (t, z) = clock(c, &o); p("time", Some(t)); p("zone", Some(z)); }
        "weather" => { let (w, u) = (&l.wx, o.s("x_unit")); p("temp", w.temp.map(|x| deg(x, u))); p("feels like", w.feels.map(|x| deg(x, u))); p("sky", full(w.sky)); p("icon", full(w.icon)); p("humidity", w.humidity.map(|x| format!("{}%", n0(x)))); p("wind", w.wind.map(|x| if u == "Celsius" { format!("{} km/h", n0(x)) } else { format!("{} mph", n0(x * 0.6214)) })); }
        "net" => { p("down", l.stats.down.map(|x| format!("{} Mbps", n1(x)))); p("up", l.stats.up.map(|x| format!("{} Mbps", n1(x)))); }
        "world" => if l.vrchat && !l.radar.world.is_empty() { p("world", Some(l.radar.world.clone())); p("people", Some(l.radar.people.len().to_string())); p("type", Some(l.radar.kind.clone())); p("region", Some(l.radar.region.clone())); p("room size", l.x.vrc.room(&l.radar.place).map(|n| n.to_string())); p("room", l.radar.place.split(':').nth(1).and_then(|x| x.split('~').next()).map(|x| format!("#{x}"))); let mut who: Vec<&str> = l.radar.people.iter().map(|x| x.as_str()).filter(|x| *x != l.radar.me()).collect(); who.sort(); let (mut out, mut n) = (String::new(), 0); for w in &who { if out.chars().count() + w.chars().count() > 85 { break; } if n > 0 { out += ", "; } out += w; n += 1; } if n > 0 && n < who.len() { out += &format!(" +{}", who.len() - n); } p("names", full(&out)); p("last joined", full(&l.radar.joined)); p("last left", full(&l.radar.left)); p("last event", full(&l.radar.event.as_ref().map(|e| e.1.clone()).unwrap_or_default())); },
        "fps" if cfg!(feature = "quest") => { p("temp", l.warm.map(|x| deg(x, o.s("g_unit")))); p("memory", l.mem.map(|x| format!("{} GB", n1(x)))); }
        "fps" => { p("fps", l.fps.map(|x| x.0.to_string())); p("dropped", l.fps.map(|x| x.1.to_string())); }
        "battery" => { for g in &l.gear { p(&g.1, Some(format!("{}%", g.2))); } }
        "tiktok" => if l.tik.live(c.now) {
            use crate::tiktok::{short, Event};
            p("viewers", l.tik.viewers.map(short)); p("likes", l.tik.likes.map(short));
            if let Some((e, at)) = &l.tik.event { if c.now.duration_since(*at).as_secs_f64() < o.n("tt_secs") { match e { Event::Follow(w) => p("new follower", full(w)), Event::Gift { what, .. } => p("gift", full(what)) } } }
        },
        "sound" => p("sound", l.sound.as_ref().filter(|x| c.now.duration_since(x.1).as_secs_f64() < o.n("k_secs")).map(|x| x.0.clone())),
        _ => {}
    }
    v
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    fn go(id: &str, s: &Settings, l: &Live, vr: bool, short: bool) -> Option<String> { line(&Feature { id: id.into(), ..Default::default() }, &Ctx { s, l, now: Instant::now(), vr, short, song: 0, tight: 0 }) }
    #[test] fn standalone() {
        let mut s = Settings::default(); let mut l = Live::default(); let go = |s: &Settings, l: &Live| headset(&Ctx { s, l, now: Instant::now(), vr: true, short: false, song: 0, tight: 0 }, &Opts(&s.opts));
        assert_eq!(go(&s, &l), None); l.warm = Some(38.5); l.mem = Some(5.12); assert_eq!(go(&s, &l).unwrap(), "ᵗᵉᵐᵖ 101°F ¦ ʳᵃᵐ 5.1ᵍᵇ");
        s.opts.insert("g_quiet".into(), true.into()); assert_eq!(go(&s, &l), None); l.heat = 3; s.opts.insert("g_unit".into(), "Celsius".into()); s.opts.insert("g_sm".into(), false.into()); assert_eq!(go(&s, &l).unwrap(), "temp 39°C ¦ ram 5.1 GB ¦ 🔥 running hot");
    }
    #[test] fn looks() {
        let mut s = Settings::default(); let mut l = Live::default(); let now = Instant::now();
        let set = |s: &mut Settings, k: &str, v: Value| { s.opts.insert(k.into(), v); };
        assert_eq!(go("status", &s, &l, false, false).unwrap(), "💬 Come say hi~");
        l.app = "OBS Studio".into(); assert_eq!(go("app", &s, &l, true, false).unwrap(), "In VR ᶠᵒᶜᵘˢᵉᵈ ⁱⁿ 'OBS Studio'"); assert_eq!(go("app", &s, &l, false, false).unwrap(), "On desktop ⁱⁿ 'OBS Studio'");
        l.title = "secret.mp4 - OBS".into(); s.apps.push(crate::settings::AppRule { name: "OBS Studio".into(), title: true, ..Default::default() }); assert!(!go("app", &s, &l, true, false).unwrap().contains("secret"));
        set(&mut s, "w_title", true.into()); assert!(go("app", &s, &l, true, false).unwrap().ends_with("(secret.mp4 - OBS)"));
        s.apps[0].private = true; assert_eq!(go("app", &s, &l, true, false).unwrap(), "In VR ᶠᵒᶜᵘˢᵉᵈ ⁱⁿ 🔒 something private"); set(&mut s, "w_priv", "".into()); assert_eq!(go("app", &s, &l, true, false), None);
        l.app = "VRChat".into(); assert_eq!(go("app", &s, &l, false, false).unwrap(), "On desktop ⁱⁿ 'VRChat'"); assert_eq!(go("app", &s, &l, true, false).unwrap(), "In VR ᶠᵒᶜᵘˢᵉᵈ ⁱⁿ 'VRChat'"); s.opts.insert("w_vrc".into(), false.into()); assert_eq!(go("app", &s, &l, true, false).unwrap(), "In VR");
        l.stats = crate::live::Stats { cpu_name: "i9-14900K".into(), cpu: Some(21.4), gpu_name: "RTX 5080".into(), gpu: Some(24), gpu_temp: Some(64), vram: Some(3.94), vram_total: Some(16.0), ram: Some(18.9), ..Default::default() };
        assert_eq!(go("pc", &s, &l, true, false).unwrap(), "ⁱ⁹ ¹⁴⁹⁰⁰ᵏ 21﹪ ¦ ʳᵗˣ ⁵⁰⁸⁰ 24﹪ ¦ ᵛʳᵃᵐ 3.9ᵍᵇ ¦ ʳᵃᵐ 18.9ᵍᵇ"); assert_eq!(go("pc", &s, &l, true, true), go("pc", &s, &l, true, false));
        set(&mut s, "p_gn", "5080".into()); set(&mut s, "p_temp", true.into()); set(&mut s, "small", false.into()); assert!(go("pc", &s, &l, true, false).unwrap().contains("5080 24% ¦ temp 147°F ¦ VRAM"));
        l.media = crate::live::Media { title: "Sample Artist - Night Drive (Official Video)".into(), artist: "SampleArtist".into(), playing: true, pos: 102.0, dur: 198.0, at: Some(now), lyrics: vec![(100.0, "hey (hey) you".into())], ..Default::default() };
        assert_eq!(go("music", &s, &l, true, false).unwrap(), "🎵 Night Drive by Sample Artist 1:42/3:18\n♪ hey ʰᵉʸ you"); l.media.playing = false; assert_eq!(go("music", &s, &l, true, false), None);
        l.wx = crate::live::Wx { temp: Some(-2.2), sky: "clear", icon: "🌙", humidity: Some(75.0), ..Default::default() }; assert_eq!(go("weather", &s, &l, true, false).unwrap(), "🌙 28°F clear");
        assert_eq!(go("battery", &s, &l, true, false), None); l.gear = vec![('h', "headset".into(), 88), ('t', "waist".into(), 12)]; assert_eq!(go("battery", &s, &l, true, false).unwrap(), "headset 88% 🪫waist 12%");
        l.fps = Some((90, 0, 90)); assert_eq!(go("fps", &s, &l, true, false).unwrap(), "90 fps"); set(&mut s, "g_quiet", true.into()); assert_eq!(go("fps", &s, &l, true, false), None);
        assert_eq!(away(&Ctx { s: &s, l: &l, now, vr: true, short: false, song: 0, tight: 0 }, 724), "💤 AFK, back soon for 12m 4s");
        assert_eq!(crate::compose::len("🔒"), 2);
    }
    #[test] fn live_and_album() {
        let mut s = Settings::default(); let mut l = Live::default(); let now = Instant::now(); assert_eq!(go("tiktok", &s, &l, false, false), None);
        l.tik.open = true; let say = |l: &mut Live, e: &str, d: Value| l.tik.take(&serde_json::json!({"event": e, "data": d}), now);
        say(&mut l, "roomUser", serde_json::json!({"viewerCount": 342})); say(&mut l, "like", serde_json::json!({"totalLikeCount": 12340}));
        assert_eq!(go("tiktok", &s, &l, false, false).unwrap(), "📱 342 ʷᵃᵗᶜʰⁱⁿᵍ"); s.opts.insert("tt_l".into(), true.into()); assert_eq!(go("tiktok", &s, &l, false, false).unwrap(), "📱 342 ʷᵃᵗᶜʰⁱⁿᵍ ¦ 12.3K ˡⁱᵏᵉˢ");
        say(&mut l, "gift", serde_json::json!({"uniqueId": "night.owl", "giftName": "Rose", "repeatCount": 5, "repeatEnd": true})); assert_eq!(go("tiktok", &s, &l, false, false).unwrap(), "🎁 Rose x5 ᶠʳᵒᵐ night.owl");
        s.opts.insert("tt_names".into(), false.into()); assert_eq!(go("tiktok", &s, &l, false, false).unwrap(), "🎁 Rose x5"); say(&mut l, "follow", serde_json::json!({"uniqueId": "night.owl"})); assert_eq!(go("tiktok", &s, &l, false, false).unwrap(), "💗 ⁿᵉʷ ᶠᵒˡˡᵒʷᵉʳ");
        s.opts.insert("m_prog".into(), "Nothing".into()); s.opts.insert("l_on".into(), false.into());
        l.media = crate::live::Media { title: "Night Drive".into(), artist: "Someone".into(), album: "City Lights".into(), shuffle: true, repeat: 1, playing: true, at: Some(now), ..Default::default() };
        assert_eq!(go("music", &s, &l, false, false).unwrap(), "🎵 Night Drive ᵇʸ Someone"); for k in ["m_alb", "m_shuf", "m_rep"] { s.opts.insert(k.into(), true.into()); } assert_eq!(go("music", &s, &l, false, false).unwrap(), "🎵 Night Drive ᵇʸ Someone ᵒⁿ City Lights 🔀🔂");
        l.media.album = "Night Drive".into(); l.media.shuffle = false; l.media.repeat = 0; assert_eq!(go("music", &s, &l, false, false).unwrap(), "🎵 Night Drive ᵇʸ Someone");
    }
    #[test] fn spotify_lines() {
        let mut s = Settings::default(); let mut l = Live::default(); let now = Instant::now(); let set = |s: &mut Settings, k: &str, v: Value| { s.opts.insert(k.into(), v); };
        for f in &mut s.features { f.on = ["spotify", "music"].contains(&f.id.as_str()); }
        let sp = |s: &Settings, l: &Live| go("spotify", s, l, false, false); assert_eq!(sp(&s, &l), None);
        set(&mut s, "sp_wc", "not linked".into()); set(&mut s, "sp_wn", "quiet".into()); assert_eq!(sp(&s, &l).unwrap(), "not linked"); l.sp.state = "on"; assert_eq!(sp(&s, &l).unwrap(), "quiet");
        l.spot = Media { title: "Night Drive".into(), artist: "Someone".into(), album: "City Lights".into(), playing: true, pos: 102.3, dur: 198.0, shuffle: true, at: Some(now), changed: Some(now), ..Default::default() };
        assert_eq!(sp(&s, &l).unwrap(), "🎧 Night Drive ᵇʸ Someone 1:42/3:18 🔀");
        l.sp.title = "Night Drive".into(); l.sp.liked = Some(true); l.sp.explicit = true; l.sp.volume = Some(65); l.sp.device = "My PC".into(); l.sp.next = vec!["Neon".into(), "Moon".into()];
        assert_eq!(sp(&s, &l).unwrap(), "🎧 Night Drive ᵇʸ Someone ♥ 1:42/3:18 🔀");
        for k in ["sp_alb", "sp_exp", "sp_vol", "sp_dev"] { set(&mut s, k, true.into()); } set(&mut s, "sp_prog", "Percent".into()); assert_eq!(sp(&s, &l).unwrap(), "🎧 Night Drive ᵇʸ Someone ♥ 🅴 52% 🔀 - City Lights - 65% ᵛᵒˡ - ᵒⁿ My PC");
        for (o, w) in [("Song by artist", "🎧 Night Drive by Someone"), ("Artist - song, liked", "🎧 Someone - Night Drive ♥"), ("Song and time left", "🎧 Night Drive -1:35"), ("Song, device and volume", "🎧 Night Drive on My PC 65% ᵛᵒˡ"), ("Just the song", "🎧 Night Drive")] { set(&mut s, "sp_ready", o.into()); assert_eq!(sp(&s, &l).unwrap(), w); }
        set(&mut s, "sp_party", true.into()); assert_eq!(sp(&s, &l).unwrap(), "🎧 DJ: Night Drive by Someone ⁿᵉˣᵗ Neon / Moon");
        // Private pieces stay out of every line, also one people write themselves.
        let mine = |s: &Settings, l: &Live, t: &str| line(&Feature { id: "spotify".into(), tpl: t.into(), ..Default::default() }, &Ctx { s, l, now: Instant::now(), vr: false, short: false, song: 0, tight: 0 });
        assert_eq!(mine(&s, &l, "{song} {album} {device} {progress bar}").unwrap(), "Night Drive City Lights My PC ▓▓▓▓░░░░"); l.spot.lyrics = vec![(100.0, "headlights".into())]; assert_eq!(mine(&s, &l, "{song} {lyric}").unwrap(), "Night Drive ♪ headlights");
        for k in ["sp_ns", "sp_nb", "sp_nd", "sp_nv"] { set(&mut s, k, true.into()); } assert_eq!(mine(&s, &l, "{song} {album} {device} {volume} {lyric} {up next} {artist}").unwrap(), "Someone"); assert_eq!(mine(&s, &l, "{icon} {song}"), None); assert!(!everything(&s, &l, now, false).text.contains("headlights"));
        set(&mut s, "sp_wh", "secret".into()); set(&mut s, "sp_hide", true.into()); assert_eq!(sp(&s, &l).unwrap(), "secret"); assert_eq!(mine(&s, &l, "{artist}").unwrap(), "secret"); assert_eq!(everything(&s, &l, now, false).text, "secret");
        // A favorite gets its heart without the connection, and this PC knows its own volume.
        { let mut s = Settings::default(); let mut l = Live::default(); for f in &mut s.features { f.on = f.id == "spotify"; }
          l.spot = Media { title: "Night Drive".into(), artist: "Someone".into(), playing: true, at: Some(now), ..Default::default() }; assert_eq!(sp(&s, &l).unwrap(), "🎧 Night Drive ᵇʸ Someone");
          s.favs.push(crate::song::fav("Night Drive", "Someone")); assert_eq!(sp(&s, &l).unwrap(), "🎧 Night Drive ᵇʸ Someone ♥"); assert_eq!(mine(&s, &l, "{song} {liked}{favorite}").unwrap(), "Night Drive ♥♥");
          for k in ["sp_vol", "sp_dev", "sp_exp"] { set(&mut s, k, true.into()); } assert_eq!(sp(&s, &l).unwrap(), "🎧 Night Drive ᵇʸ Someone ♥"); l.spot_win = Some(l.spot.clone()); l.mix = Some(40); l.marked = ("Night Drive".into(), true);
          assert_eq!(sp(&s, &l).unwrap(), "🎧 Night Drive ᵇʸ Someone ♥ 🅴 - 40% ᵛᵒˡ - ᵒⁿ PC"); l.marked.0 = "Before".into(); set(&mut s, "sp_nv", true.into()); set(&mut s, "sp_fav", false.into()); assert_eq!(sp(&s, &l).unwrap(), "🎧 Night Drive ᵇʸ Someone - ᵒⁿ PC"); }
        // One song at a time, unless both are wanted.
        let mut s = Settings::default(); for f in &mut s.features { f.on = ["spotify", "music"].contains(&f.id.as_str()); }
        l.media = Media { title: "A Video".into(), playing: true, at: Some(now), lyrics: vec![(0.0, "other words".into())], ..Default::default() }; let t = |s: &Settings, l: &Live| everything(s, l, now, false).text;
        assert_eq!(t(&s, &l), "🎧 Night Drive ᵇʸ Someone ♥ 1:42/3:18 🔀\n♪ headlights"); set(&mut s, "sp_both", "Both".into()); let x = t(&s, &l); assert!(x.contains("Video") && x.contains("Night Drive") && x.contains("headlights") && !x.contains("other"), "{x}");
        set(&mut s, "sp_both", "Media player only".into()); assert_eq!(t(&s, &l), "🎵 A Video\n♪ other words"); s.opts.remove("sp_both"); l.spot.playing = false; assert_eq!(t(&s, &l), "🎵 A Video\n♪ other words"); set(&mut s, "sp_pa", true.into()); l.media = Default::default(); assert_eq!(t(&s, &l), "⏸ Night Drive ᵇʸ Someone ♥ 1:42/3:18 🔀"); l.spot.playing = true;
        // The song gives its line to the words when asked, and the words follow their own switches.
        set(&mut s, "l_title", "Hide the song name".into()); assert_eq!(t(&s, &l), "♪ headlights"); l.spot.lyrics.clear(); assert!(t(&s, &l).contains("Night Drive")); l.spot.lyrics = vec![(100.0, "headlights".into()), (101.0, "".into()), (150.0, "x".into())]; assert!(t(&s, &l).contains("Night Drive"));
        set(&mut s, "l_title", "Always keep the full song".into()); set(&mut s, "l_brk", true.into()); assert!(t(&s, &l).ends_with("🔀\n♪ • • •")); set(&mut s, "l_mark", "The word instrumental".into()); assert!(t(&s, &l).ends_with("\n♪ instrumental")); set(&mut s, "l_mark", "Moving dots ♪ · · ·".into()); l.tick = 4; assert!(t(&s, &l).ends_with("\n♪ · · ·"));
        l.spot.lyrics = vec![(90.0, "last words".into()), (150.0, "x".into())]; assert!(t(&s, &l).ends_with("· · ·")); set(&mut s, "l_hold", 30.into()); assert!(t(&s, &l).ends_with("last words")); l.spot.lyrics = vec![(150.0, "x".into())]; assert!(t(&s, &l).ends_with("· · ·")); set(&mut s, "l_brk", false.into()); assert!(t(&s, &l).ends_with("🔀"));
        l.spot.lyrics = vec![(100.0, "headlights".into())]; set(&mut s, "l_dk", false.into()); assert!(!t(&s, &l).contains("headlights")); assert!(everything(&s, &l, now, true).text.contains("headlights"));
    }
    #[test] fn long_lyrics_keep_pc_stats() {
        let mut s = Settings::default(); let mut l = Live::default(); let t0 = Instant::now();
        for f in &mut s.features { f.on = ["status", "app", "music", "pc"].contains(&f.id.as_str()); }
        s.opts.insert("p_vt".into(), true.into()); s.opts.insert("p_rt".into(), true.into());
        l.app = "OBS Studio".into(); l.stats = crate::live::Stats { cpu_name: "i9-14900K".into(), cpu: Some(27.0), gpu_name: "RTX 5080".into(), gpu: Some(21), vram: Some(3.6), vram_total: Some(16.0), ram: Some(18.8), ram_total: Some(31.8), ..Default::default() };
        let words = (10..55).map(|n| n.to_string()).collect::<Vec<_>>().join(" "); let words = words.trim();
        l.media = crate::live::Media { title: "Drake - Not You Too (Audio) ft. Chris Brown".into(), artist: "DrakeVEVO".into(), playing: true, pos: 0.0, dur: 270.0, at: Some(t0), lyrics: vec![(0.0, "Trust".into()), (4.0, "Hurtin' deeply, deeply".into()), (8.0, words.into()), (18.0, "x".into())], ..Default::default() };
        let mut layouts = std::collections::HashSet::new(); let mut parts = std::collections::HashSet::new();
        for sec in 0..20 { for cur in 0..3 {
            l.cur = cur;
            let b = everything(&s, &l, t0 + Duration::from_secs(sec), false);
            assert!(b.dropped.is_empty() && len(&b.text) <= LIMIT, "{} {:?}", len(&b.text), b.text);
            let pc = &b.parts.iter().find(|p| p.0 == "pc").expect("pc stats").1; assert!(pc.contains("27﹪") && pc.contains("21﹪"));
            let m = &b.parts.iter().find(|p| p.0 == "music").unwrap().1; assert_eq!(m.lines().count(), 2, "{m}");
            layouts.insert((pc.clone(), m.lines().next().unwrap().to_string())); if (8..18).contains(&sec) { parts.insert(m.lines().nth(1).unwrap().to_string()); }
            if cur == 1 && [1, 5, 9, 13].contains(&sec) { println!("{}\n--{}", b.text, len(&b.text)); }
        } }
        assert_eq!(layouts.len(), 1, "{layouts:?}"); assert!(parts.len() >= 2, "{parts:?}");
        l.media.playing = false; let b = everything(&s, &l, t0, false); assert!(b.parts.iter().any(|p| p.0 == "pc") && b.dropped.is_empty());
    }
    /// The chatbox from the 2:00 AM video: every layout has to show all of itself with everything still there.
    #[test] fn layouts_show_whole() {
        let mut s = Settings::default(); let mut l = Live::default(); let now = Instant::now();
        for f in &mut s.features { f.on = ["status", "app", "music", "pc", "time"].contains(&f.id.as_str()); f.desk = true; }
        s.status.sets[0].messages = vec!["Come say hi~".into(), "Good company only~".into(), "Just vibing here~".into()];
        for (k, v) in [("m_prog", "Nothing"), ("p_cn", "cpu"), ("p_gn", "gpu")] { s.opts.insert(k.into(), v.into()); } s.opts.insert("t_z".into(), true.into()); s.opts.insert("p_vram".into(), true.into());
        l.app = "OBS Studio".into(); l.stats.cpu = Some(30.0); l.stats.gpu = Some(29); l.stats.vram = Some(5.6); l.stats.ram = Some(23.7);
        l.media = crate::live::Media { title: "Trippie Redd".into(), artist: "Brilliant Bass".into(), playing: true, at: Some(now), ..Default::default() };
        let js = include_str!("../ui/app.js"); let mut seen = 0;
        for row in js[js.find("const LAYS").unwrap()..js.find("const wrapY").unwrap()].split("Y('").skip(1) {
            let p: Vec<&str> = row.split("')").next().unwrap().split("', '").collect(); assert_eq!(p.len(), 6, "{row}");
            s.layout = Layout { id: p[0].into(), name: p[1].into(), top: p[2].into(), bot: p[3].into(), l: p[4].into(), r: p[5].into() }; seen += 1;
            for lyrics in [false, true] { for cpu in [5.0, 30.0] { for cur in 0..3 {
                l.cur = cur; l.stats.cpu = Some(cpu); l.media.lyrics = if lyrics { vec![(0.0, "I been riding round the city all night long".into())] } else { vec![] };
                let b = everything(&s, &l, now, false);
                if cpu > 6.0 && cur == 1 { println!("{} {} lyrics={lyrics}\n{}\n", p[1], len(&b.text), b.text); }
                assert!(b.dropped.is_empty() && len(&b.text) <= LIMIT, "{}", b.text);
                for w in ["OBS Studio", "AM", "PM"] { assert!(b.text.contains(w) || w.ends_with('M') && (b.text.contains("AM") || b.text.contains("PM")), "{w} {}", b.text); }
                if lyrics { assert!(p[2].is_empty() || b.text.starts_with(p[2]), "{}", b.text); continue; }
                assert!(b.text.contains("On desktop"), "{}", b.text); if p[4].is_empty() { assert_eq!(b.text.lines().filter(|r| r.contains('¦')).count(), 1, "{}", b.text); }
                let mut rows: Vec<&str> = b.text.lines().collect();
                if !p[2].is_empty() { assert_eq!(rows.remove(0), p[2]); } if !p[3].is_empty() { assert_eq!(rows.pop().unwrap(), p[3]); }
                for r in rows { assert!(r.starts_with(p[4].trim()) && r.ends_with(p[5].trim()), "{}", b.text); if r.contains('¦') && !p[4].is_empty() { assert!(width(r) <= ROW, "{r}"); } }
            } } }
        }
        assert_eq!(seen, 12);
    }
    #[test] fn labels() {
        let mut s = Settings::default(); let mut l = Live::default(); let set = |s: &mut Settings, k: &str, v: serde_json::Value| { s.opts.insert(k.into(), v); };
        l.stats.cpu = Some(23.4); l.stats.cpu_name = "i9-14900K".into(); l.stats.gpu = Some(61); l.stats.gpu_name = "RTX 5080".into(); l.stats.vram = Some(5.7); l.stats.vram_total = Some(16.0); l.stats.ram = Some(18.3); l.stats.gpu_temp = Some(64); l.stats.gpu_watt = Some(210);
        let pc = |s: &Settings, l: &Live, short: bool| go("pc", s, l, false, short).unwrap();
        assert_eq!(pc(&s, &l, false), "ⁱ⁹ ¹⁴⁹⁰⁰ᵏ 23﹪ ¦ ʳᵗˣ ⁵⁰⁸⁰ 61﹪ ¦ ᵛʳᵃᵐ 5.7ᵍᵇ ¦ ʳᵃᵐ 18.3ᵍᵇ"); assert_eq!(pc(&s, &l, true), pc(&s, &l, false));
        for (k, v) in [("p_cs", false), ("p_cr", false), ("p_co", false), ("p_vt", true), ("p_rr", true), ("p_rs", false), ("p_temp", true), ("p_watt", true), ("p_ic", true)] { set(&mut s, k, v.into()); } set(&mut s, "p_gn", "5080".into());
        assert_eq!(pc(&s, &l, false), "CPU 23.4% ¦ ⁵⁰⁸⁰ 61﹪ ¦ 🌡 147°F ¦ ⚡ 210ʷ ¦ ᵛʳᵃᵐ 5.7/16ᵍᵇ ¦ RAM 18GB");
        l.app = "OBS Studio".into(); assert_eq!(go("app", &s, &l, false, false).unwrap(), "On desktop ⁱⁿ 'OBS Studio'"); set(&mut s, "w_sm", false.into()); assert_eq!(go("app", &s, &l, false, false).unwrap(), "On desktop in 'OBS Studio'");
        set(&mut s, "small", false.into()); assert!(pc(&s, &l, false).contains("5080 61%"));
        let mut s: Settings = serde_json::from_str(r#"{"version":2,"opts":{"p_round":true,"p_tot":true}}"#).unwrap(); s.normalize(); let o = Opts(&s.opts); assert!(o.b("p_vr") && o.b("p_rr") && o.b("p_vt") && o.b("p_rt") && !s.opts.contains_key("p_tot"));
    }
    /// From a recording: the weather, the clock and the PC stats came and went with the length of the status message.
    #[test] fn parts_do_not_come_and_go() {
        let mut s = Settings::default(); let mut l = Live::default(); let now = Instant::now(); let want = ["status", "app", "music", "pc", "time", "weather"];
        s.features.retain(|f| want.contains(&f.id.as_str())); for f in &mut s.features { f.on = true; f.desk = true; } s.features.sort_by_key(|f| want.iter().position(|w| *w == f.id)); assert_eq!(s.features.len(), 6);
        let all = ["SUNDAYZZ!", "Phoenix Squadron!", "Happy New Year!", "Car Enthusiast.", "Aethelgard.", "#1 Dream car: Bugatti Chiron.", "Jax Hartfelt | Dec 22, 2005 - Apr ??, 2025."]; s.status.sets[0].messages = all.iter().map(|x| x.to_string()).collect();
        for (k, v) in [("w_vrc", true), ("p_co", true), ("p_go", true), ("p_temp", true), ("p_fan", true), ("p_vram", true), ("p_ram", true), ("t_24", true), ("x_ic", true), ("x_sky", true)] { s.opts.insert(k.into(), v.into()); } for k in ["p_unit", "x_unit"] { s.opts.insert(k.into(), "Both".into()); } s.opts.insert("m_play".into(), "🎧".into());
        l.app = "VRChat".into(); l.stats = crate::live::Stats { cpu_name: "i5-8400".into(), cpu: Some(89.0), gpu_name: "GTX 1050 Ti".into(), gpu: Some(62), gpu_temp: Some(76), gpu_fan: Some(45), vram: Some(3.2), ram: Some(10.1), ..Default::default() }; l.wx.temp = Some(3.0); l.wx.sky = "clear"; l.wx.icon = "☀"; l.media = crate::live::Media { title: "The Traveler".into(), artist: "Someone".into(), playing: true, at: Some(now), ..Default::default() };
        let mut seen = vec![]; for cur in 0..all.len() { l.cur = cur; let b = everything(&s, &l, now, false); println!("-- weather {cur} {} {:?}\n{}", len(&b.text), b.dropped, b.text); assert!(len(&b.text) <= LIMIT); seen.push((b.dropped.clone(), b.parts.into_iter().filter(|p| p.0 != "status").collect::<Vec<_>>())); }
        assert!(seen.iter().all(|x| x.0.is_empty() && x.1.len() == 5), "something is missing"); assert!(seen[..6].iter().all(|x| *x == seen[0]), "changes with the status"); assert!(seen.iter().all(|x| x.1.iter().any(|p| p.0 == "weather" && p.1.contains("37°F"))));
    }
    /// The 2:46 AM video: names stay put with and without lyrics, and nothing is cut to the bone.
    #[test] fn names_hold_still() {
        let mut s = Settings::default(); let mut l = Live::default(); let now = Instant::now();
        for f in &mut s.features { f.on = ["status", "app", "music", "pc", "time"].contains(&f.id.as_str()); f.desk = true; }
        s.status.sets[0].messages = vec!["Come say hi~".into(), "Good company only~".into(), "Just vibing here~".into()]; for k in ["p_vt", "p_rt"] { s.opts.insert(k.into(), true.into()); } s.opts.insert("p_gn".into(), "5080".into());
        l.app = "OBS Studio".into(); l.stats.cpu = Some(32.0); l.stats.cpu_name = "i9-14900K".into(); l.stats.gpu = Some(27); l.stats.vram = Some(4.0); l.stats.vram_total = Some(16.0); l.stats.ram = Some(22.6); l.stats.ram_total = Some(32.0);
        for lay in ["", "〜〜〜〜〜〜"] { s.layout.top = lay.into(); s.layout.bot = lay.into(); if !lay.is_empty() { s.layout.l = "★ ".into(); s.layout.r = " ★".into(); }
        for (at, ly) in [(0.0, false), (1.0, true), (30.0, true)] { l.media = crate::live::Media { title: "SOLO STEPPIN CRETE BOY".into(), artist: "Someone".into(), playing: true, dur: 160.0, pos: at, at: Some(now), ..Default::default() }; if ly { l.media.lyrics = vec![(0.5, "I was counting up the days again".into()), (20.0, "".into())]; }
            for cur in 0..3 { l.cur = cur; let b = everything(&s, &l, now, false); if cur == 1 { println!("{} at={at} lyrics={ly}\n{}\n", len(&b.text), b.text); }
                assert!(b.text.starts_with(lay)); assert!(b.dropped.is_empty() && len(&b.text) <= LIMIT && b.text.contains("ⁱ⁹ ¹⁴⁹⁰⁰ᵏ 32﹪ ¦ ⁵⁰⁸⁰ 27﹪"), "{}", b.text); if lay.is_empty() { assert!(b.text.contains("On desktop ⁱⁿ"), "{}", b.text); } } } }
    }
    #[test] fn themes() {
        let mut s: Settings = serde_json::from_str(r##"{"version":2,"theme":{"id":"x","name":"x","bg":"red","panel":"#ffffff","text":"#000000","accent":"#123456"},"my_themes":[{"id":"a","name":"A","bg":"#0f1a20","panel":"#15242c","text":"#e6f2f5","accent":"#6fd3e3"},{"id":"b","bg":"#12é456"}]}"##).unwrap(); s.normalize();
        assert_eq!((s.theme.id.as_str(), s.my_themes.len()), ("graphite", 1)); assert_eq!(s.my_themes[0].back(), (15, 26, 32, 255));
        let mut s: Settings = serde_json::from_str(r#"{"version":2}"#).unwrap(); s.normalize(); assert_eq!(s.theme.bg, "#17181b");
    }
    #[test] fn layouts() {
        let mut s = Settings::default(); let mut l = Live::default(); let now = Instant::now();
        for f in &mut s.features { f.on = ["status", "music", "time"].contains(&f.id.as_str()); f.desk = true; }
        s.opts.insert("m_prog".into(), "Nothing".into()); s.opts.insert("small".into(), false.into());
        l.media = crate::live::Media { title: "Excess Baggage".into(), artist: "Staind".into(), playing: true, at: Some(now), ..Default::default() };
        let go = |s: &Settings, l: &Live| everything(s, l, Instant::now(), false);
        let plain = go(&s, &l).text; assert!(plain.starts_with("💬 Come say hi~\n🎵 Excess Baggage by Staind\n🕐 "), "{plain}");
        s.layout = Layout { top: "〜〜".into(), bot: "〜〜".into(), l: "★ ".into(), r: " ★".into(), ..Default::default() };
        let b = go(&s, &l); assert!(b.text.starts_with("〜〜\n★ 💬 Come say hi~ ★\n★ 🎵 Excess Baggage by Staind ★\n★ 🕐 ") && b.text.ends_with(" ★\n〜〜"), "{}", b.text); assert_eq!((b.parts.len(), b.parts[0].0.as_str()), (5, "top"));
        l.media.lyrics = vec![(0.0, "till I'm not alive".into())]; assert!(go(&s, &l).text.contains("Staind ★\n★ ♪ till I'm not alive ★\n★ 🕐"));
        s.sep = " | ".into(); assert!(go(&s, &l).text.starts_with("〜〜\n★ 💬 Come say hi~ | 🎵")); s.sep = "\n".into();
        // The decoration gives way before any feature or lyric.
        s.status.sets[0].messages = vec!["m".repeat(101)]; let b = go(&s, &l); assert!(b.dropped.is_empty() && b.text.contains("till") && len(&b.text) <= LIMIT, "{}", b.text); assert!(!b.text.contains('★'));
        s.opts.insert("give".into(), false.into()); s.status.sets[0].messages = vec!["m".repeat(125)]; let b = go(&s, &l); assert!(b.text.contains('★') && !b.dropped.is_empty() && len(&b.text) <= LIMIT, "{}", b.text);
        s.status.sets[0].messages = vec!["m".repeat(144)]; assert!(len(&go(&s, &l).text) <= LIMIT); assert_eq!(alone(&s, "say", "hi".into()).text, "〜〜\n★ hi ★\n〜〜"); assert_eq!(len(&alone(&s, "say", "z".repeat(144)).text), 144);
        for f in &mut s.features { f.on = false; } assert_eq!(go(&s, &l).text, "");
        s.status_icons = vec!["🔥".into(), "💨".into()]; l.icon = 1; assert!(line(&Feature { id: "status".into(), ..Default::default() }, &Ctx { s: &s, l: &l, now, vr: false, short: false, song: 0, tight: 0 }).unwrap().starts_with("💨 "));
        let mut o: Settings = serde_json::from_str(r#"{"version":2,"layout":{"id":"moon","name":"Moonlit","top":"☾ ⋆ ☆ ⋆ ☽","bot":"☾ ⋆ ☆ ⋆ ☽","l":"⋆ ","r":" ⋆"}}"#).unwrap(); o.normalize(); assert_eq!((o.layout.top.as_str(), o.layout.l.as_str()), ("🌙･☆･🌙", "☆ "));
        let mut o: Settings = serde_json::from_str(r#"{"version":2,"opts":{"s_icon":"👾"}}"#).unwrap(); o.normalize(); assert_eq!(o.status_icons, vec!["👾"]); assert!(!o.opts.contains_key("s_icon"));
    }
    #[test] fn hearts() {
        let mut s = Settings::default(); let mut l = Live::default(); assert_eq!(go("heart", &s, &l, true, false), None);
        l.hr.push(60, Instant::now(), 1); assert_eq!(go("heart", &s, &l, true, false).unwrap(), "♥ 60 chillin"); s.opts.insert("i_heart".into(), "💗".into()); assert_eq!(go("heart", &s, &l, true, false).unwrap(), "💗 60 chillin"); s.opts.remove("i_heart"); l.hr.push(64, Instant::now(), 1);
        s.opts.insert("h_avg".into(), true.into()); assert_eq!(go("heart", &s, &l, true, false).unwrap(), "♡ 62 chillin 62 ᵃᵛᵍ".replace('♡', "♥")); s.opts.insert("h_fix".into(), 20.into()); s.opts.insert("h_avg".into(), false.into()); assert_eq!(go("heart", &s, &l, true, false).unwrap(), "♥ 82 ᵇᵖᵐ");
    }
}
