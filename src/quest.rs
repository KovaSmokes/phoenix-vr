//! The headset version. Android looks after Bluetooth, music, the battery and the window, and this side does
//! everything else. They talk in lines of JSON: commands come in, and what to show or do goes out.
use crate::engine::Shared;
use crate::live::Found;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
type Zones = Option<HashMap<String, (i64, String)>>;
static ZONES: Mutex<Zones> = Mutex::new(None);
static NAMES: Mutex<Option<HashMap<String, Vec<IpAddr>>>> = Mutex::new(None);
static NEWS: Condvar = Condvar::new();
static ACCESS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Whether Android lets this app see what is playing.
pub fn access() -> bool { ACCESS.load(std::sync::atomic::Ordering::Relaxed) }
pub fn act(v: Value) { println!("{v}"); }
fn secs() -> i64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) }
fn zone_of(city: &str) -> (i64, String) { ZONES.lock().unwrap().as_ref().and_then(|z| z.get(city).or(z.get("")).cloned()).unwrap_or((0, "UTC".into())) }
fn local(city: &str) -> i64 { secs() + zone_of(city).0 * 60 }
pub fn stamp() -> String { let t = local(""); let (y, m, d) = date(t.div_euclid(86400)); let s = t.rem_euclid(86400); format!("{y}-{m:02}-{d:02} {:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) }
fn date(z: i64) -> (i64, i64, i64) { let z = z + 719468; let era = z.div_euclid(146097); let doe = z.rem_euclid(146097); let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let m = if mp < 10 { mp + 3 } else { mp - 9 }; (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1) }
pub fn vrc_walks() -> Option<bool> { None }
pub fn day() -> i64 { local("").div_euclid(86400) }
pub fn clock_in(city: &str) -> (u16, u16, String) { let s = local(city).rem_euclid(86400); ((s / 3600) as u16, (s / 60 % 60) as u16, zone_of(city).1) }
/// On the way out Android does not answer any more, so the last addresses it gave are used.
static LEAVING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static LAST: Mutex<Option<HashMap<String, Vec<IpAddr>>>> = Mutex::new(None);
/// Android knows how to look up addresses on this network, so it is asked.
pub fn find(host: &str) -> std::io::Result<Vec<SocketAddr>> {
    let (h, p) = host.rsplit_once(':').unwrap_or((host, "443")); let p: u16 = p.parse().unwrap_or(443); let h = h.trim_matches(['[', ']']);
    if let Ok(ip) = h.parse::<IpAddr>() { return Ok(vec![SocketAddr::new(ip, p)]); }
    if LEAVING.load(std::sync::atomic::Ordering::SeqCst) { return LAST.lock().unwrap().as_ref().and_then(|m| m.get(h)).map(|v| v.iter().map(|i| SocketAddr::new(*i, p)).collect()).ok_or_else(|| std::io::Error::other("no such address")); }
    let mut n = NAMES.lock().unwrap(); if let Some(m) = n.as_mut() { m.remove(h); }
    act(json!({"act": "dns", "host": h}));
    let end = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(v) = n.as_ref().and_then(|m| m.get(h)) { return if v.is_empty() { Err(std::io::Error::other("no such address")) } else { LAST.lock().unwrap().get_or_insert_default().insert(h.into(), v.clone()); Ok(v.iter().map(|i| SocketAddr::new(*i, p)).collect()) }; }
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() { return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "address lookup took too long")); }
        n = NEWS.wait_timeout(n, left).unwrap().0;
    }
}
/// Commands that only Android sends. True when it was one of those.
pub fn command(sh: &Shared, v: &Value) -> bool {
    let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
    match v["cmd"].as_str().unwrap_or("") {
        "q_zones" => *ZONES.lock().unwrap() = v["zones"].as_object().map(|o| o.iter().map(|(k, x)| (k.clone(), (x[0].as_i64().unwrap_or(0), x[1].as_str().unwrap_or("").into()))).collect()),
        "q_dns" => { NAMES.lock().unwrap().get_or_insert_default().insert(t("host"), v["ips"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()?.parse().ok()).collect()).unwrap_or_default()); NEWS.notify_all(); }
        "q_gear" => sh.live.lock().unwrap().gear = v["list"].as_array().map(|a| a.iter().filter_map(|x| Some((x[0].as_str()?.chars().next()?, x[1].as_str()?.into(), x[2].as_u64()?.min(100) as u8))).collect()).unwrap_or_default(),
        "q_perf" => { let mut l = sh.live.lock().unwrap(); l.warm = v["temp"].as_f64().filter(|t| *t > 0.0 && *t < 100.0); l.mem = v["mem"].as_f64().filter(|m| *m > 0.0); l.heat = v["heat"].as_u64().unwrap_or(0).min(6) as u8; }
        "q_still" => sh.live.lock().unwrap().vr_idle = v["secs"].as_u64(),
        "q_heart" => {
            let mut l = sh.live.lock().unwrap(); let (s, m) = (t("state"), t("msg"));
            if l.hr.state != s || l.hr.msg != m { crate::log::write(&format!("heart rate: {s} {m}")); }
            l.hr.state = s.clone(); l.hr.msg = m; if s == "scanning" && v["fresh"] == true { l.hr.found.clear(); }
            if let Some(b) = v["battery"].as_u64() { l.hr.battery = Some(b.min(100) as u8); }
            drop(l); if s == "connected" && !t("address").is_empty() { sh.remember_heart(&t("address"), &t("name")); }
        }
        "q_found" => {
            let mut l = sh.live.lock().unwrap(); let (a, n) = (t("address"), t("name")); let (hr, sig) = (v["hr"] == true, v["signal"].as_i64().unwrap_or(-99) as i16);
            if let Some(x) = l.hr.found.iter_mut().find(|x| x.address == a) { if !n.is_empty() { x.name = n; } x.hr |= hr; x.signal = sig; x.seen = Instant::now(); } else { l.hr.found.push(Found { address: a, name: n, hr, signal: sig, seen: Instant::now() }); }
        }
        "q_beat" => { let d = v["bytes"].as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap_or(0) as u8).collect::<Vec<_>>()).unwrap_or_default(); if let Some(b) = crate::live::parse_hr(&d) { sh.live.lock().unwrap().hr.push(b, Instant::now(), day()); } }
        "q_puff" => crate::puffq::heard(v),
        "q_log" => crate::log::write(&t("text")),
        "test_song" => { ACCESS.store(v["access"] == true, std::sync::atomic::Ordering::Relaxed); return false; }
        "music_access" => act(json!({"act": "music_access"})),
        "scan" | "stop_scan" => act(json!({"act": t("cmd")})),
        "connect" => act(json!({"act": "connect", "address": t("address"), "name": t("name")})),
        "forget" => { act(json!({"act": "forget"})); { let mut l = sh.live.lock().unwrap(); let d = std::mem::take(&mut l.hr.days); l.hr = Default::default(); l.hr.days = d; } sh.remember_heart("", ""); }
        "q_update" => { let m = t("msg"); crate::log::write(&format!("update: {m}")); let mut l = sh.live.lock().unwrap(); if l.update.phase == "ready" || l.update.phase == "installing" { l.update.phase = "ready"; l.update.msg = m; } }
        "update_install" => { { let mut l = sh.live.lock().unwrap(); l.update.msg.clear(); } sh.settings.lock().unwrap().save(); act(json!({"act": "install", "file": crate::log::dir().join("update").join("PhoenixVR-Quest.apk")})) }
        "q_files" => sh.live.lock().unwrap().lobby.allowed = v["ok"] == true,
        "files" => act(json!({"act": "files"})),
        "q_opened" => if v["ok"] == true { crate::vrc::opened(sh) } else { crate::vrc::tell(sh, "That file could not be read.") },
        "q_saved" => { let _ = std::fs::remove_file(crate::log::dir().join("out.tmp")); if t("why") != "none" { crate::vrc::tell(sh, if v["ok"] == true { "Saved." } else { "The file could not be written." }) } }
        "logs" => act(json!({"act": "logs"})),
        "quit" => act(json!({"act": "quit"})),
        _ => return false,
    }
    true
}
/// Saves everything and clears the chatbox on the way out.
pub fn bye(sh: &Shared) {
    LEAVING.store(true, std::sync::atomic::Ordering::SeqCst);
    { let l = sh.live.lock().unwrap(); if l.hr.count > 0 { crate::engine::save_hearts(&l.hr.days); } }
    let s = sh.settings.lock().unwrap(); s.save();
    crate::shell::out(sh, &s, ""); drop(s);
    crate::vrc::bye(sh);
}
pub fn begin(sh: &Shared) {
    { let a = sh.clone(); std::thread::spawn(move || crate::radar::run(a)); }
    { let mut l = sh.live.lock().unwrap(); l.vr = true; l.vrchat = true; }
    let (media, rx) = std::sync::mpsc::channel::<String>(); *sh.media.lock().unwrap() = Some(media);
    std::thread::spawn(move || for d in rx { act(match d.strip_prefix("spot ") { Some(d) => json!({"act": "media", "do": d, "spot": true}), None => json!({"act": "media", "do": d}) }); });
    let h = sh.settings.lock().unwrap().heart.clone();
    if !h.address.is_empty() { act(json!({"act": "connect", "address": h.address, "name": h.name, "auto": true})); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn time() { assert_eq!(date(0), (1970, 1, 1)); assert_eq!(date(20810), (2026, 12, 23)); assert_eq!(date(19782), (2024, 2, 29)); assert_eq!(find("127.0.0.1:80").unwrap()[0].port(), 80); }
}
