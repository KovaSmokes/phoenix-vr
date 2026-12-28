//! A Puffco over the headset's own Bluetooth. Android finds it, pairs and connects (Puffco.java); this side tells it what to do
//! and carries the questions. Every line about a connection has its number, so a late one from the last connection is left out.
use crate::engine::Shared;
use crate::peak::{answer, frame, set, Fail, Wire};
use crate::quest::act;
use crate::seek::{looks, mac, number, List, Seen};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};
pub type Kind = ();
pub const HERE: &str = "your headset";
enum Said { /// Connected and listening, with the longest piece it takes.
    Ready(usize), Bad(String, String), Data(Vec<u8>), Gone }
static TO: Mutex<Option<(u64, Sender<Said>)>> = Mutex::new(None);
static SEEN: Mutex<Option<List>> = Mutex::new(None);
static TROUBLE: Mutex<Option<String>> = Mutex::new(None);
static LAST: AtomicU64 = AtomicU64::new(0);
/// The connection that is open, or 0.
static UP: AtomicU64 = AtomicU64::new(0);
/// How long it rests between two tries.
const REST: Duration = Duration::from_millis(if cfg!(test) { 5 } else { 1200 });
fn tell(what: &str, mut v: Value) { v["act"] = json!("puff"); v["do"] = json!(what); act(v); }
pub fn begin() {}
/// Android only finds out while it searches, so problems arrive as `trouble`.
pub fn problem() -> Option<String> { *TROUBLE.lock().unwrap() = None; None }
pub fn trouble() -> Option<String> { TROUBLE.lock().unwrap().take() }
pub struct Scan;
impl Drop for Scan { fn drop(&mut self) { *SEEN.lock().unwrap() = None; tell("quiet", json!({})); } }
pub fn scan(list: &List) -> Result<Scan, String> { *SEEN.lock().unwrap() = Some(list.clone()); tell("scan", json!({})); Ok(Scan) }
fn unhex(t: &str) -> Vec<u8> { t.as_bytes().chunks(2).filter_map(|c| u8::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok()).collect() }
fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
/// What Android says about a Puffco.
pub fn heard(v: &Value) {
    let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
    match v["what"].as_str().unwrap_or("") {
        "found" => { let l = SEEN.lock().unwrap().clone(); let a = number(&t("address")); if let Some(l) = l.filter(|_| a != 0) { let n = t("name"); let mut l = l.lock().unwrap(); let e = l.entry(a).or_insert(Seen { name: String::new(), ours: false, kind: (), signal: -127 }); e.ours |= v["ours"] == true || looks(&n); if !n.is_empty() { e.name = n; } e.signal = v["signal"].as_i64().unwrap_or(-127) as i16; } }
        "trouble" => *TROUBLE.lock().unwrap() = Some(t("msg")),
        w => {
            let n = v["n"].as_u64().unwrap_or(0); let to = TO.lock().unwrap(); let Some((_, tx)) = to.as_ref().filter(|x| x.0 == n) else { return };
            let s = match w { "ready" => { UP.store(n, SeqCst); Said::Ready(v["size"].as_u64().unwrap_or(23) as usize) } "data" => Said::Data(unhex(&t("hex"))), "bad" => Said::Bad(t("kind"), t("msg")), "gone" => { UP.store(0, SeqCst); Said::Gone } _ => return }; let _ = tx.send(s);
        }
    }
}
pub struct Link { n: u64, rx: Receiver<Said>, seq: u16, size: usize }
impl Drop for Link { fn drop(&mut self) { { let mut t = TO.lock().unwrap(); if t.as_ref().is_some_and(|x| x.0 == self.n) { *t = None; } } UP.store(0, SeqCst); tell("close", json!({ "n": self.n })); } }
impl Wire for Link {
    fn most(&self) -> usize { self.size.saturating_sub(3).max(20) }
    fn alive(&self) -> bool { UP.load(SeqCst) == self.n }
    fn call(&mut self, op: u8, body: &[u8]) -> Result<Vec<u8>, Fail> {
        let gone = |w: &str| Fail::Gone(w.into()); if !self.alive() { return Err(gone("the connection dropped")); }
        self.seq = if self.seq == u16::MAX { 1 } else { self.seq + 1 }; while let Ok(s) = self.rx.try_recv() { if matches!(s, Said::Gone) { return Err(gone("the connection dropped")); } }
        tell("send", json!({ "n": self.n, "hex": hex(&frame(self.seq, op, body)) })); let end = Instant::now() + Duration::from_secs(4);
        loop {
            match self.rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
                Ok(Said::Data(b)) => match answer(&b) { Some((s, 0, v)) if s == self.seq => return Ok(v), Some((s, c, _)) if s == self.seq => return Err(Fail::No(c)), _ => {} },
                Ok(Said::Gone) => return Err(gone("the connection dropped")), Ok(_) => {}
                Err(_) => return Err(gone(if self.alive() { "it stopped answering" } else { "the connection dropped" })),
            }
        }
    }
}
/// When it fails, it says why, and whether Pair again is what helps.
pub fn open(sh: &Shared, a: u64, _: Option<Kind>) -> Result<Link, (String, bool)> {
    let (mut last, mut refused, mut stale, mut old) = (String::new(), 0, 0, false);
    for go in 0..8 {
        let n = LAST.fetch_add(1, SeqCst) + 1; let (tx, rx) = channel(); *TO.lock().unwrap() = Some((n, tx)); let mut k = Link { n, rx, seq: 0, size: 23 };
        tell("open", json!({ "n": n, "address": mac(a) }));
        // Android asks the person before it pairs, so that gets a while.
        let mut end = Instant::now() + Duration::from_secs(25); let said = loop { match k.rx.recv_timeout(end.saturating_duration_since(Instant::now())) { Ok(Said::Bad(w, _)) if w == "pairing" => { set(sh, "connecting", "Pairing with your Peak. Say yes if your headset asks"); end = Instant::now() + Duration::from_secs(60); } Ok(Said::Data(_)) => {} Ok(s) => break s, Err(_) => break Said::Bad("again".into(), "it did not answer in time".into()) } };
        // Only the last try says whether the pairing is the problem, as on Windows. One refusal before it went out of range does not.
        old = matches!(&said, Said::Bad(w, _) if w == "stale");
        match said {
            Said::Ready(size) => { crate::log::write(&format!("puffco: piece size {size}")); k.size = size; return Ok(k); }
            Said::Bad(w, m) => {
                crate::log::write(&format!("puffco: try {go}: {w} {m}"));
                match w.as_str() {
                    "final" => return Err((m, false)),
                    "pair" => { refused += 1; if refused > 1 { return Err(("Your Peak did not pair with your headset. Hold its button until the logo glows blue, then press Connect and say yes if your headset asks.".into(), false)); } }
                    "stale" => { stale += 1; if stale > 2 { return Err(("Your headset is using an old pairing that your Peak no longer accepts. Press Pair again.".into(), true)); } }
                    _ => {}
                }
                last = m;
            }
            _ => last = "the connection dropped".into(),
        }
        drop(k); set(sh, "connecting", "Connecting to your Peak"); std::thread::sleep(REST);
    }
    Err((format!("Could not connect: {last}. Tap your Peak's button to wake it, close the Puffco app on your phone, and try again."), old))
}
pub fn unpair(a: u64, _: Option<Kind>) { tell("unpair", json!({ "address": mac(a) })); }
#[cfg(test)]
mod tests {
    use super::*;
    /// These share the one connection there is.
    static ONE: Mutex<()> = Mutex::new(());
    /// Answers each try the way Android would, and hands back what came of it.
    fn tried(says: Vec<Value>) -> (Result<usize, (String, bool)>, usize) {
        let sh = Shared::new(Default::default()); let was = LAST.load(SeqCst); let t = std::thread::spawn(move || { let (mut was, mut used) = (was, 0); for mut v in says { let end = Instant::now() + Duration::from_secs(2); let n = loop { let n = TO.lock().unwrap().as_ref().map_or(0, |x| x.0); if n > was { break n; } if Instant::now() > end { return used; } std::thread::sleep(Duration::from_millis(1)); }; used += 1; was = n; v["n"] = json!(n - 1); let mut late = v.clone(); late["what"] = json!("ready"); heard(&late); v["n"] = json!(n); heard(&v); } used });
        let r = open(&sh, 1, None).map(|k| k.size); (r, t.join().unwrap())
    }
    #[test] fn tries_again() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner()); let bad = |k: &str| json!({"what": "bad", "kind": k, "msg": "why"}); let ready = json!({"what": "ready", "size": 247});
        assert_eq!(tried(vec![bad("stale"), bad("again"), ready.clone()]), (Ok(247), 3));
        let (r, n) = tried([vec![bad("stale")], vec![bad("again"); 7]].concat()); let (w, old) = r.unwrap_err(); assert!(n == 8 && !old && w.contains("why"), "it went out of range, so a wrong pick is not kept");
        let (r, n) = tried([vec![bad("again"); 7], vec![bad("stale")]].concat()); assert!(n == 8 && r.unwrap_err().1);
        let (r, n) = tried(vec![bad("stale"); 3]); assert!(n == 3 && r.unwrap_err().1); let (r, n) = tried(vec![bad("pair"); 2]); assert!(n == 2 && !r.unwrap_err().1); assert_eq!(tried(vec![bad("final")]), (Err(("why".into(), false)), 1));
    }
    #[test] fn talks() {
        let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
        let l: List = Default::default(); let s = scan(&l).unwrap(); heard(&json!({"what": "found", "address": "F0:AD:4E:11:22:33", "name": "Kova Proxy", "signal": -40})); heard(&json!({"what": "found", "address": "F0:AD:4E:11:22:33", "name": "", "signal": -50}));
        { let l = l.lock().unwrap(); let x = &l[&0xF0AD4E112233]; assert!(x.ours && x.name == "Kova Proxy" && x.signal == -50); } drop(s); heard(&json!({"what": "found", "address": "00:00:00:00:00:01", "name": "x"})); assert_eq!(l.lock().unwrap().len(), 1);
        assert!(problem().is_none()); heard(&json!({"what": "trouble", "msg": "off"})); assert_eq!(trouble().as_deref(), Some("off")); assert!(trouble().is_none());
        let (tx, rx) = channel(); *TO.lock().unwrap() = Some((900, tx)); let mut k = Link { n: 900, rx, seq: 6, size: 131 }; assert!(!k.alive()); assert!(k.call(1, &[]).is_err());
        heard(&json!({"what": "ready", "n": 899, "size": 50})); assert!(!k.alive()); heard(&json!({"what": "ready", "n": 900, "size": 131})); assert!(k.alive()); assert_eq!(k.most(), 128);
        let t = std::thread::spawn(|| { std::thread::sleep(Duration::from_millis(80)); heard(&json!({"what": "data", "n": 900, "hex": "0600002222"})); heard(&json!({"what": "data", "n": 900, "hex": "07000001ff"})); std::thread::sleep(Duration::from_millis(80)); heard(&json!({"what": "data", "n": 900, "hex": "080005"})); std::thread::sleep(Duration::from_millis(80)); heard(&json!({"what": "gone", "n": 900})); });
        assert_eq!(k.call(0x10, &[1]).unwrap(), vec![1, 255]); assert_eq!(k.call(0x10, &[1]), Err(Fail::No(5))); assert!(matches!(k.call(0x10, &[1]), Err(Fail::Gone(_)))); assert!(!k.alive()); t.join().unwrap(); drop(k); assert!(TO.lock().unwrap().is_none());
    }
}
