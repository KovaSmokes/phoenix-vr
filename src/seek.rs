//! Looks for a Puffco, connects to it and goes back to it when the signal drops. The Bluetooth itself is in puffco.rs for
//! Windows and in puffq.rs for the headset, and what the questions mean is in peak.rs.
use crate::engine::Shared;
use crate::peak::{set, visit, Do, End};
#[cfg(not(feature = "quest"))] use crate::puffco as radio;
#[cfg(feature = "quest")] use crate::puffq as radio;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
pub struct Seen { pub name: String, pub ours: bool, pub kind: radio::Kind, pub signal: i16 }
pub type List = Arc<Mutex<HashMap<u64, Seen>>>;
pub fn mac(a: u64) -> String { (0..6).rev().map(|i| format!("{:02X}", (a >> (i * 8)) & 255)).collect::<Vec<_>>().join(":") }
pub fn looks(name: &str) -> bool { let n = name.to_lowercase().replace("speaker", ""); !n.contains("pivot") && ["puffco", "proxy", "peak"].iter().any(|x| n.contains(x)) }
pub fn number(a: &str) -> u64 { u64::from_str_radix(&a.replace(':', ""), 16).unwrap_or(0) }
/// Looks around until there is one Peak to connect to, or somebody picks from the list. With `skip` it is for another Peak: those are
/// left out, and somebody always picks, because it could be a friend's.
fn look(sh: &Shared, rx: &Receiver<Do>, list: &List, want: &str, skip: Option<&[u64]>, wrong: &[u64]) -> Result<(u64, String), Option<Do>> {
    if let Some(p) = radio::problem() { set(sh, "error", p); return Err(None); }
    list.lock().unwrap().clear(); sh.live.lock().unwrap().peak.found.clear(); set(sh, "scanning", "");
    let _s = match radio::scan(list) { Ok(s) => s, Err(e) => { set(sh, "error", format!("Could not search: {e}")); return Err(None); } }; let (began, mut first, mut wide) = (Instant::now(), None::<Instant>, false);
    loop {
        #[cfg(feature = "quest")] if let Some(p) = radio::trouble() { set(sh, "error", p); return Err(None); }
        match rx.recv_timeout(Duration::from_millis(400)) { Ok(Do::Pick(a, n)) => return Ok((number(&a), n)), Ok(Do::Act(v)) if v["do"] == "stop" => sh.live.lock().unwrap().peak.owe_stop(), Ok(Do::Connect | Do::Add) | Ok(Do::Read) | Ok(Do::Act(_)) | Err(RecvTimeoutError::Timeout) => {} Ok(d) => return Err(Some(d)), Err(RecvTimeoutError::Disconnected) => return Err(Some(Do::Off)) }
        let l = list.lock().unwrap(); if let Some(x) = l.get(&number(want)).filter(|_| !want.is_empty()) { return Ok((number(want), x.name.clone())); }
        let mut ours: Vec<_> = l.iter().filter(|x| x.1.ours && !skip.is_some_and(|s| s.contains(x.0))).collect(); ours.sort_by_key(|x| -x.1.signal); if !ours.is_empty() && first.is_none() { first = Some(Instant::now()); }
        if skip.is_none() && want.is_empty() && ours.len() == 1 && !wrong.contains(ours[0].0) && first.map(|t| t.elapsed() > Duration::from_secs(3)).unwrap_or(false) { return Ok((*ours[0].0, ours[0].1.name.clone())); }
        // A renamed Peak does not say what it is, so everything nearby with a name is offered: right away when it is a new one, and after a while when it is about the one from last time.
        wide |= want.is_empty() || began.elapsed() > Duration::from_secs(12); let mut show: Vec<_> = l.iter().filter(|x| (x.1.ours || wide && !x.1.name.is_empty()) && !skip.is_some_and(|s| s.contains(x.0))).collect(); show.sort_by_key(|x| -x.1.signal);
        let f: Vec<_> = show.iter().map(|(a, x)| (mac(**a), if x.name.is_empty() { "Puffco".into() } else { x.name.clone() }, x.ours || crate::peak::peakish(&x.name))).collect(); drop(l);
        let some = { let mut l = sh.live.lock().unwrap(); crate::peak::line_up(&mut l.peak.found, f); !l.peak.found.is_empty() };
        if began.elapsed() > Duration::from_secs(if some { 300 } else { 90 }) { set(sh, "error", format!("No Peak found. Hold its button until the logo glows blue, keep it close to {}, and close the Puffco app on your phone.", radio::HERE)); return Err(None); }
    }
}
pub fn run(sh: Shared, rx: Receiver<Do>) {
    radio::begin();
    let list: List = Default::default(); let mut next: Option<Do> = None; let mut wrong: Vec<u64> = vec![];
    // It only ever connects because somebody pressed Connect, never when the app opens. The Peak takes one connection at a time.
    loop {
        let d = match next.take() { Some(d) => d, None => match rx.recv() { Ok(d) => d, Err(_) => return } };
        if !matches!(d, Do::Act(_)) { sh.live.lock().unwrap().peak.adding = matches!(d, Do::Add); }
        if matches!(d, Do::Connect | Do::Pick(..) | Do::Repair) { sh.live.lock().unwrap().peak.anew(); } let saved = sh.settings.lock().unwrap().peak.address.clone();
        let (mut a, mut n) = match d {
            Do::Act(v) => { let mut l = sh.live.lock().unwrap(); let hot = v["do"] == "stop" && l.peak.lost_hot(); if hot { l.peak.owe_stop(); } drop(l); crate::peak::say(&sh, if hot { "!Press Connect, and it stops as soon as your Peak is back. To stop it now, use the button on the Peak." } else { "!Connect your Peak first." }); continue; }
            Do::Off | Do::Read => { sh.live.lock().unwrap().peak.stop = None; set(&sh, "off", ""); continue; }
            Do::Repair => { if !saved.is_empty() { let a = number(&saved); let kind = list.lock().unwrap().get(&a).map(|x| x.kind); radio::unpair(a, kind); std::thread::sleep(Duration::from_secs(1)); } match look(&sh, &rx, &list, &saved, None, &wrong) { Ok(x) => x, Err(d) => { next = d; continue; } } }
            // One that never connected was a wrong pick, so it is not waited for.
            Do::Connect => match look(&sh, &rx, &list, if crate::peak::met(&sh.live.lock().unwrap().peak.known.clone(), &saved) { &saved } else { "" }, None, &wrong) { Ok(x) => x, Err(d) => { next = d; continue; } },
            Do::Add => { let known: Vec<u64> = sh.live.lock().unwrap().peak.known.iter().map(|k| number(&k.address)).collect(); match look(&sh, &rx, &list, "", Some(&known), &wrong) { Ok(x) => { let mut l = sh.live.lock().unwrap(); l.peak.anew(); l.peak.stop = None; l.peak.hot_at = None; x } Err(d) => { next = d; continue; } } }
            Do::Pick(a, n) => (number(&a), n),
        };
        sh.live.lock().unwrap().peak.adding = false; let mut again = 0;
        loop {
            set(&sh, "connecting", "Connecting to your Peak"); let kind = list.lock().unwrap().get(&a).map(|x| x.kind);
            // Kept before connecting too, so Pair again knows which one it is about.
            let was = { let mut s = sh.settings.lock().unwrap(); let was = (s.peak.address.clone(), s.peak.name.clone()); s.peak.address = mac(a); s.peak.name = n.clone(); s.save(); was }; crate::peak::turn_to(&sh, &mac(a));
            let mut k = match radio::open(&sh, a, kind) { Ok(k) => k, Err((w, stale)) => { let met = crate::peak::met(&sh.live.lock().unwrap().peak.known, &mac(a)); if met || stale { set(&sh, "error", w); } else { crate::log::write("puffco: never connected, so not kept"); wrong.push(a); crate::peak::unpick(&sh, was, &n, &w); } break; } }; wrong.retain(|x| *x != a);
            let end = crate::peak::sift(&sh, &rx, Duration::ZERO); let began = Instant::now(); let end = match end { Err(()) => End::Closing, Ok(Some(d)) => End::Asked(d), Ok(None) => visit(&sh, &mut k, &rx) }; drop(k);
            match end {
                End::Closing => return,
                End::Asked(Do::Pick(x, y)) => { { let mut l = sh.live.lock().unwrap(); l.peak.anew(); l.peak.stop = None; l.peak.hot_at = None; } a = number(&x); n = y; again = 0; }
                End::Asked(d) => { next = Some(d); break; }
                End::Lost(w) => { crate::log::write(&format!("puffco: lost, {w}")); if began.elapsed() > Duration::from_secs(60) { again = 0; } again += 1; if again > 3 { set(&sh, "error", format!("Lost your Peak: {w}. Press Connect to try again.")); break; }
                    { let mut l = sh.live.lock().unwrap(); l.peak.back = l.peak.whole; } set(&sh, "connecting", "Signal lost, trying again");
                    match crate::peak::sift(&sh, &rx, Duration::from_secs(2)) { Err(()) => return, Ok(Some(Do::Pick(x, y))) => { { let mut l = sh.live.lock().unwrap(); l.peak.anew(); l.peak.stop = None; l.peak.hot_at = None; } a = number(&x); n = y; again = 0; } Ok(Some(d)) => { next = Some(d); break; } Ok(None) => {} } }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    #[test] fn knows_a_puffco_by_name() { for (n, yes) in [("JBL Speaker", false), ("KovasPeak", true), ("Peak Pro", true), ("Kovas Proxy pine", true), ("Puffco Pivot", false)] { assert_eq!(super::looks(n), yes, "{n}"); } }
}
