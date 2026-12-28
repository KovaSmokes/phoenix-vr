use std::net::UdpSocket;
pub enum Arg<'a> { Str(&'a str), Bool(bool), Int(i32), Float(f32) }
fn pad(b: &mut Vec<u8>) { b.push(0); while b.len() % 4 != 0 { b.push(0); } }
pub fn packet(addr: &str, args: &[Arg]) -> Vec<u8> {
    let mut b = addr.as_bytes().to_vec();
    pad(&mut b);
    let mut tags = String::from(",");
    let mut data = vec![];
    for a in args {
        match a {
            Arg::Str(s) => { tags.push('s'); let mut d = s.as_bytes().to_vec(); pad(&mut d); data.extend(d); }
            Arg::Bool(v) => tags.push(if *v { 'T' } else { 'F' }),
            Arg::Float(f) => { tags.push('f'); data.extend(f.to_be_bytes()); }
            Arg::Int(i) => { tags.push('i'); data.extend(i.to_be_bytes()); }
        }
    }
    let mut t = tags.into_bytes();
    pad(&mut t);
    b.extend(t);
    b.extend(data);
    b
}
pub struct Osc { sock: Option<UdpSocket> }
impl Osc {
    pub fn new() -> Osc { Osc { sock: UdpSocket::bind("0.0.0.0:0").ok() } }
    pub fn send(&self, host: &str, port: u16, addr: &str, args: &[Arg]) -> bool {
        #[cfg(test)] if port == 9000 { return true; } // Tests never write into a VRChat that is open on this PC.
        self.sock.as_ref().map(|s| s.send_to(&packet(addr, args), (host, port)).is_ok()).unwrap_or(false)
    }
}
/// Several messages that belong to one moment, so VRChat never sees half a body.
pub fn bundle(v: &[Vec<u8>]) -> Vec<u8> { let mut b = b"#bundle\0\0\0\0\0\0\0\0\x01".to_vec(); for m in v { b.extend((m.len() as i32).to_be_bytes()); b.extend(m); } b }
/// One value out of a message.
#[derive(Clone, Debug, PartialEq)]
pub enum Got { F(f64), B(bool), S(String) }
impl Got { pub fn num(&self) -> f64 { match self { Got::F(f) => *f, Got::B(b) => *b as u8 as f64, _ => 0.0 } } }
/// Reads a message or a bundle. Anything odd is left out.
pub fn read(b: &[u8], out: &mut Vec<(String, Vec<Got>)>, deep: u8) {
    if b.starts_with(b"#bundle\0") { if deep > 3 { return; } let mut i = 16; while i + 4 <= b.len() { let n = u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize; i += 4; if n == 0 || n > b.len() - i { return; } read(&b[i..i + n], out, deep + 1); i += n; } return; }
    let text = |i: &mut usize| -> Option<String> { let r = b.get(*i..)?; let n = r.iter().position(|c| *c == 0)?; let t = std::str::from_utf8(&r[..n]).ok()?.to_string(); *i += (n / 4 + 1) * 4; Some(t) };
    let mut i = 0; let Some(a) = text(&mut i) else { return }; if !a.starts_with('/') { return; } let Some(t) = text(&mut i) else { return }; let mut v = vec![];
    for c in t.chars().skip(1) { match c {
        'f' | 'i' => { let Some(x) = b.get(i..i + 4) else { return }; let x = [x[0], x[1], x[2], x[3]]; i += 4; let f = if c == 'f' { f32::from_be_bytes(x) as f64 } else { i32::from_be_bytes(x) as f64 }; if !f.is_finite() { return; } v.push(Got::F(f)); }
        'T' => v.push(Got::B(true)), 'F' => v.push(Got::B(false)), 's' => { let Some(x) = text(&mut i) else { return }; v.push(Got::S(x)); } _ => return } }
    out.push((a, v));
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn there_and_back() {
        let a = packet("/tracking/vrsystem/head/pose", &[Arg::Float(1.5), Arg::Int(-2), Arg::Bool(true), Arg::Str("abcd")]); let b = packet("/x", &[]);
        let mut o = vec![]; read(&bundle(&[a.clone(), b]), &mut o, 0); assert_eq!(o.len(), 2); assert_eq!(o[0].1, [Got::F(1.5), Got::F(-2.0), Got::B(true), Got::S("abcd".into())]);
        for n in 0..a.len() { read(&a[..n], &mut o, 0); } let mut x = a; for i in 0..x.len() { x[i] ^= 0xff; read(&x, &mut o, 0); x[i] ^= 0xff; }
    }
}
