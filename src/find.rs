//! How VRChat finds Phoenix VR (OSCQuery). We answer on the local network who we are, a tiny page on this device says what we
//! would like to hear, and VRChat then sends it to a port of our own. Nobody else's port is taken.
use serde_json::{json, Value};
use socket2::{Domain, Protocol, Socket, Type};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddrV4, TcpListener, UdpSocket};
use std::sync::{atomic::{AtomicBool, AtomicU64, Ordering::Relaxed}, Arc};
use std::time::{Duration, Instant};
const GROUP: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 251);
pub struct Net { pub ears: UdpSocket, pub port: u16, stop: Arc<AtomicBool>, /// How often VRChat asked for our page.
    pub asked: Arc<AtomicU64> }
impl Drop for Net { fn drop(&mut self) { self.stop.store(true, Relaxed); } }
fn node(path: &str, d: &str) -> Value { json!({"DESCRIPTION": d, "FULL_PATH": path, "ACCESS": 2}) }
/// What the page answers.
fn page(ask: &str, port: u16) -> Option<Value> {
    let path = ask.split('?').next().unwrap_or("");
    if ask.contains("HOST_INFO") { return Some(json!({"NAME": "Phoenix VR", "OSC_IP": "127.0.0.1", "OSC_PORT": port, "OSC_TRANSPORT": "UDP", "EXTENSIONS": {"ACCESS": true, "CLIPMODE": false, "RANGE": true, "TYPE": true, "VALUE": true}})); }
    let (a, v) = (node("/avatar", "Avatar parameters"), node("/tracking/vrsystem", "Head and wrists"));
    let t = json!({"DESCRIPTION": "Tracking", "FULL_PATH": "/tracking", "ACCESS": 0, "CONTENTS": {"vrsystem": v}});
    match path { "/" => Some(json!({"DESCRIPTION": "root node", "FULL_PATH": "/", "ACCESS": 0, "CONTENTS": {"avatar": a, "tracking": t}})), "/avatar" => Some(a), "/tracking" => Some(t), "/tracking/vrsystem" => Some(v), _ => None }
}
fn serve(l: TcpListener, port: u16, stop: Arc<AtomicBool>, asked: Arc<AtomicU64>) {
    let _ = l.set_nonblocking(true);
    while !stop.load(Relaxed) {
        let Ok((mut c, _)) = l.accept() else { std::thread::sleep(Duration::from_millis(60)); continue };
        let _ = c.set_nonblocking(false); let _ = c.set_read_timeout(Some(Duration::from_millis(500))); let _ = c.set_write_timeout(Some(Duration::from_millis(500)));
        let (mut b, mut got) = ([0u8; 2048], vec![]); while got.len() < 8192 && !got.windows(4).any(|w| w == b"\r\n\r\n") { match c.read(&mut b) { Ok(n) if n > 0 => got.extend(&b[..n]), _ => break } }
        let t = String::from_utf8_lossy(&got); let mut w = t.split_whitespace(); if w.next() != Some("GET") { continue; }
        let (code, body) = match page(w.next().unwrap_or("/"), port) { Some(v) => ("200 OK", v.to_string()), None => ("404 Not Found", String::new()) }; asked.fetch_add(1, Relaxed);
        let _ = c.write_all(format!("HTTP/1.1 {code}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
    }
}
fn name(b: &mut Vec<u8>, n: &[&str]) { for p in n { b.push(p.len() as u8); b.extend(p.as_bytes()); } b.push(0); }
/// The answer for one of our two services, as the local network wants it. `ttl` 0 says goodbye.
fn answer(me: &str, kind: [&str; 2], port: u16, ttl: u32) -> Vec<u8> {
    let mut b = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 3]; let host = [me, "local"]; let full = [me, kind[0], kind[1], "local"];
    let rec = |b: &mut Vec<u8>, n: &[&str], t: u16, class: u16, d: Vec<u8>| { name(b, n); b.extend(t.to_be_bytes()); b.extend(class.to_be_bytes()); b.extend(ttl.to_be_bytes()); b.extend((d.len() as u16).to_be_bytes()); b.extend(d); };
    let mut to = vec![]; name(&mut to, &full); rec(&mut b, &[kind[0], kind[1], "local"], 12, 1, to);
    let mut srv = vec![0, 0, 0, 0]; srv.extend(port.to_be_bytes()); name(&mut srv, &host); rec(&mut b, &full, 33, 0x8001, srv);
    rec(&mut b, &full, 16, 0x8001, b"\x09txtvers=1".to_vec()); rec(&mut b, &host, 1, 0x8001, vec![127, 0, 0, 1]); b
}
/// Whether somebody asks for one of our services.
fn wants(b: &[u8]) -> bool { if b.len() < 12 || b[2] & 0x80 != 0 { return false; } let has = |w: &[u8]| b.windows(w.len()).any(|x| x.eq_ignore_ascii_case(w)); has(b"\x08_oscjson\x04_tcp") || has(b"\x04_osc\x04_udp") }
fn homes() -> Vec<Ipv4Addr> {
    let mut v = vec![Ipv4Addr::LOCALHOST]; let n = sysinfo::Networks::new_with_refreshed_list();
    for (_, d) in &n { for i in d.ip_networks() { if let std::net::IpAddr::V4(a) = i.addr { if !v.contains(&a) && v.len() < 12 { v.push(a); } } } } v
}
fn call(stop: Arc<AtomicBool>, osc: u16, http: u16) {
    let open = || -> std::io::Result<Socket> { let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?; s.set_reuse_address(true)?; #[cfg(unix)] let _ = s.set_reuse_port(true); s.set_multicast_loop_v4(true)?; let _ = s.set_multicast_ttl_v4(255); s.set_read_timeout(Some(Duration::from_millis(250)))?; Ok(s) };
    // Listening can fail when the system keeps that port for itself. Calling out regularly still works then.
    let ears = open().ok().filter(|s| s.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 5353).into()).is_ok()); if ears.is_none() { crate::log::write("full body: cannot listen for VRChat's question, calling out instead"); }
    let Ok(out) = open() else { crate::log::write("full body: no way to call VRChat"); return }; let _ = out.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, if ears.is_some() { 5353 } else { 0 }).into());
    let me = format!("Phoenix-VR-{:04X}", rand::random::<u16>()); let (mut ips, mut looked) = (homes(), Instant::now()); let join = |ips: &[Ipv4Addr]| if let Some(e) = &ears { for i in ips { let _ = e.join_multicast_v4(&GROUP, i); } }; join(&ips);
    let tell = |ips: &[Ipv4Addr], ttl| for i in ips { let _ = out.set_multicast_if_v4(i); for p in [answer(&me, ["_oscjson", "_tcp"], http, ttl), answer(&me, ["_osc", "_udp"], osc, ttl)] { let _ = out.send_to(&p, &SocketAddrV4::new(GROUP, 5353).into()); } };
    let (mut said, mut b) = (None::<Instant>, [0u8; 4096]);
    while !stop.load(Relaxed) {
        let mut ask = false;
        match &ears { Some(e) => if let Ok(n) = (&mut &*e).read(&mut b) { ask = wants(&b[..n]); }, None => std::thread::sleep(Duration::from_millis(250)) }
        if looked.elapsed() > Duration::from_secs(30) { ips = homes(); join(&ips); looked = Instant::now(); }
        let old = said.map(|t| t.elapsed()).unwrap_or(Duration::MAX); if old > Duration::from_secs(5) || ask && old > Duration::from_millis(400) { tell(&ips, 120); said = Some(Instant::now()); }
    }
    tell(&ips, 0);
}
impl Net {
    pub fn open() -> std::io::Result<Net> {
        let ears = UdpSocket::bind("127.0.0.1:0")?; ears.set_nonblocking(true)?; let port = ears.local_addr()?.port(); let l = TcpListener::bind("127.0.0.1:0")?; let http = l.local_addr()?.port();
        let (stop, asked) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicU64::new(0)));
        let (s, a) = (stop.clone(), asked.clone()); std::thread::spawn(move || serve(l, port, s, a)); let s = stop.clone(); std::thread::spawn(move || call(s, port, http));
        crate::log::write("full body: ready for VRChat"); Ok(Net { ears, port, stop, asked })
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn pages() { assert_eq!(page("/?HOST_INFO", 7).unwrap()["OSC_PORT"], 7); assert_eq!(page("/", 7).unwrap()["CONTENTS"]["tracking"]["CONTENTS"]["vrsystem"]["FULL_PATH"], "/tracking/vrsystem"); assert!(page("/nope", 7).is_none());
        let mut q = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]; name(&mut q, &["_oscjson", "_tcp", "local"]); q.extend([0, 12, 0, 1]); assert!(wants(&q)); assert!(!wants(&answer("me", ["_oscjson", "_tcp"], 1, 120))); assert!(!wants(&[0; 5])); }
}
