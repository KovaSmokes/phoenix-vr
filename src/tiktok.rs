//! Viewers, likes, gifts and follows from a TikTok live, read from TikFinity on this PC.
use crate::engine::Shared;
use serde_json::Value;
use std::net::{SocketAddr, TcpStream};
use std::time::{Duration, Instant};
use tungstenite::{Error, Message};
const PORT: u16 = 21213;
/// With no news for this long, the live has most likely ended.
const QUIET: Duration = Duration::from_secs(90);
#[derive(Clone, PartialEq, Debug)]
pub enum Event { Follow(String), Gift { who: String, what: String, count: u64 } }
#[derive(Default, Clone)]
pub struct Tik { pub open: bool, pub viewers: Option<u64>, pub likes: Option<u64>, pub heard: Option<Instant>, pub event: Option<(Event, Instant)> }
impl Tik {
    pub fn live(&self, now: Instant) -> bool { self.open && self.heard.map(|t| now.duration_since(t) < QUIET).unwrap_or(false) }
    pub fn state(&self, now: Instant) -> &'static str { if self.live(now) { "live" } else if self.open { "open" } else { "none" } }
    pub fn take(&mut self, m: &Value, now: Instant) {
        let (kind, d) = (m["event"].as_str().unwrap_or(""), &m["data"]);
        if !matches!(kind, "chat" | "gift" | "share" | "follow" | "like" | "roomUser" | "subscribe" | "member" | "social") { return; }
        if !self.live(now) { self.viewers = None; self.likes = None; }
        self.heard = Some(now);
        let who = || name(d["uniqueId"].as_str().or(d["user"]["uniqueId"].as_str()).unwrap_or(""));
        match kind {
            "roomUser" => if let Some(n) = num(&d["viewerCount"]) { self.viewers = Some(n); },
            "like" => if let Some(n) = num(&d["totalLikeCount"]) { self.likes = Some(self.likes.unwrap_or(0).max(n)); },
            "follow" => self.event = Some((Event::Follow(who()), now)),
            "gift" => {
                // A gift sent over and over comes in many times, and only the last one has the full count.
                let going = num(&d["giftType"]) == Some(1) && !(d["repeatEnd"].as_bool().unwrap_or(false) || num(&d["repeatEnd"]) == Some(1));
                let what = d["giftName"].as_str().or(d["giftDetails"]["giftName"].as_str()).unwrap_or("").trim();
                if !going && !what.is_empty() { self.event = Some((Event::Gift { who: who(), what: crate::compose::clip(what, 24), count: num(&d["repeatCount"]).unwrap_or(1).max(1) }, now)); }
            }
            _ => {}
        }
    }
}
fn num(v: &Value) -> Option<u64> { v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())) }
/// TikTok usernames only hold letters, digits, dots and underscores.
fn name(t: &str) -> String { t.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_')).take(24).collect() }
pub fn short(n: u64) -> String {
    let f = |x: f64, u: &str| { let t = format!("{x:.1}"); format!("{}{u}", t.trim_end_matches(".0")) };
    if n >= 999_950 { f(n as f64 / 1e6, "M") } else if n >= 10_000 { f(n as f64 / 1e3, "K") } else { n.to_string() }
}
fn wanted(sh: &Shared) -> bool { sh.settings.lock().unwrap().features.iter().any(|f| f.id == "tiktok" && f.on) }
pub fn run(sh: Shared) {
    let mut told = false;
    loop {
        if !wanted(&sh) { told = false; std::thread::sleep(Duration::from_secs(1)); continue; }
        let r = listen(&sh);
        let was = std::mem::take(&mut sh.live.lock().unwrap().tik).open;
        if was { crate::log::write("TikFinity: disconnected"); told = false; }
        if let Err(e) = r { if !told { crate::log::write(&format!("TikFinity: {e}")); told = true; } }
        for _ in 0..4 { if wanted(&sh) { std::thread::sleep(Duration::from_secs(1)); } }
    }
}
fn listen(sh: &Shared) -> Result<(), String> {
    let at = [SocketAddr::from(([127, 0, 0, 1], PORT)), SocketAddr::from(([0, 0, 0, 0, 0, 0, 0, 1], PORT))];
    let s = at.iter().find_map(|a| TcpStream::connect_timeout(a, Duration::from_secs(1)).ok()).ok_or("not open on this PC")?;
    let _ = s.set_write_timeout(Some(Duration::from_secs(3)));
    s.set_read_timeout(Some(Duration::from_secs(5))).map_err(|e| e.to_string())?;
    let (mut ws, _) = tungstenite::client(format!("ws://localhost:{PORT}/"), s).map_err(|e| e.to_string())?;
    let _ = ws.get_ref().set_read_timeout(Some(Duration::from_secs(1)));
    sh.live.lock().unwrap().tik.open = true;
    crate::log::write("TikFinity: connected");
    while wanted(sh) {
        match ws.read() {
            Ok(Message::Text(t)) => if let Ok(v) = serde_json::from_str(t.as_str()) { sh.live.lock().unwrap().tik.take(&v, Instant::now()); },
            Ok(Message::Close(_)) | Err(Error::ConnectionClosed) => return Ok(()),
            Ok(_) => {}
            Err(Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    let _ = ws.close(None); let _ = ws.flush();
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test] fn events() {
        let now = Instant::now(); let mut t = Tik { open: true, ..Default::default() }; assert_eq!(t.state(now), "open");
        t.take(&json!({"event":"roomUser","data":{"viewerCount":342}}), now); t.take(&json!({"event":"like","data":{"totalLikeCount":"5210"}}), now); t.take(&json!({"event":"like","data":{"totalLikeCount":5200}}), now);
        assert_eq!((t.viewers, t.likes, t.state(now)), (Some(342), Some(5210), "live"));
        t.take(&json!({"event":"gift","data":{"uniqueId":"night.owl","giftName":"Rose","giftType":1,"repeatCount":3,"repeatEnd":false}}), now); assert!(t.event.is_none());
        t.take(&json!({"event":"gift","data":{"uniqueId":"night.owl","giftName":"Rose","giftType":1,"repeatCount":5,"repeatEnd":true}}), now); assert_eq!(t.event.clone().unwrap().0, Event::Gift { who: "night.owl".into(), what: "Rose".into(), count: 5 });
        t.take(&json!({"event":"follow","data":{"user":{"uniqueId":"a\nb<c>"}}}), now); assert_eq!(t.event.clone().unwrap().0, Event::Follow("abc".into()));
        let later = now + Duration::from_secs(91); assert_eq!(t.state(later), "open"); t.take(&json!({"event":"other"}), later); assert!(!t.live(later)); t.take(&json!({"event":"chat","data":{}}), later); assert_eq!((t.viewers, t.live(later)), (None, true));
        t.take(&json!([1]), later); t.take(&json!({"event":"gift"}), later);
        assert_eq!([999, 9999, 10_000, 12_340, 999_960, 2_500_000].map(short), ["999", "9999", "10K", "12.3K", "1M", "2.5M"]);
    }
}
