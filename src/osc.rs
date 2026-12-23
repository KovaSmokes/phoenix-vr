use std::net::UdpSocket;
pub enum Arg<'a> { Str(&'a str), Bool(bool), Int(i32) }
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
        self.sock.as_ref().map(|s| s.send_to(&packet(addr, args), (host, port)).is_ok()).unwrap_or(false)
    }
}
