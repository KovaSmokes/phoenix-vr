//! Proves that the chatbox of somebody coming from 1.1.7 has not changed by a single letter.
use crate::{lines::{alone, away, takeover, Ctx}, x::everything, live::{Live, Media}, settings::*};
use std::time::{Duration, Instant};
fn live(now: Instant, k: usize) -> Live {
    let mut l = Live::default();
    l.media = Media { title: ["Night Drive", "A Very Long Song Title That Keeps Going (Official Video)", ""][k % 3].into(), artist: "Neon Harbor".into(), album: "City".into(), playing: k % 4 != 3, pos: 83.0, dur: 225.0, at: Some(now), lyrics: if k % 2 == 0 { vec![(80.0, "we ride until the morning comes".into()), (90.0, "and then again".into())] } else { vec![] }, ..Default::default() };
    if k % 5 == 1 { l.spot = Media { title: "Slow Synths".into(), artist: "Orbit".into(), playing: true, pos: 10.0, dur: 100.0, at: Some(now), ..Default::default() }; }
    l.app = "Blender".into(); l.title = "avatar.blend".into(); l.idle = 0; l.cur = k; l.icon = k; l.vrchat = true;
    l.stats.cpu_name = "i9 14900K".into(); l.stats.cpu = Some(7.0 + k as f32); l.stats.gpu_name = "RTX 5080".into(); l.stats.gpu = Some(64); l.stats.gpu_temp = Some(61); l.stats.vram = Some(5.7); l.stats.vram_total = Some(16.0); l.stats.ram = Some(18.3); l.stats.ram_total = Some(32.0); l.stats.down = Some(12.4); l.stats.up = Some(1.2);
    l.hr.push(84, now, 20000); l.wx.temp = Some(22.0); l.wx.sky = "Clear"; l.wx.icon = "☀"; l.fps = Some((90, 2, 90)); l.gear = vec![('h', "headset".into(), 82), ('c', "left".into(), 15)];
    l.radar.world = "Night Rooftop".into(); l
}
fn cases() -> Vec<String> {
    let now = Instant::now() + Duration::from_secs(1000); let mut out = vec![];
    let lays = [("", "", "", ""), ("★～～★", "★～～★", "★ ", " ★"), ("╭────────╮", "╰────────╯", "", ""), ("", "", "【", "】")];
    for k in 0..12 { for (n, y) in lays.iter().enumerate() { for all in [false, true] { for vr in [false, true] {
        let mut s = Settings { sep: ["\n", " | "][k % 2].into(), layout: Layout { id: "x".into(), name: "x".into(), top: y.0.into(), bot: y.1.into(), l: y.2.into(), r: y.3.into() }, ..Default::default() };
        s.normalize(); if all { for f in &mut s.features { f.on = ["status", "heart", "app", "music", "spotify", "pc", "time", "weather", "world", "fps", "battery", "net"].contains(&f.id.as_str()); } }
        for (key, v) in [("l_on", k % 3 != 1), ("small", k % 4 != 2), ("caps", k == 7), ("give", k % 2 == 0)] { s.opts.insert(key.into(), v.into()); }
        if k == 5 { s.features.iter_mut().find(|f| f.id == "time").unwrap().tpl = "it is {time}".into(); }
        let l = live(now, k + n); let b = everything(&s, &l, now, vr); out.push(format!("{}¦{:?}¦{:?}", b.text, b.parts, b.dropped)); assert_eq!(b.text, crate::lines::everything(&s, &l, now, vr).text);
        if !all && !vr { out.push(alone(&s, "say", "hello there ".repeat(k)).text); let c = Ctx { s: &s, l: &l, now, vr, short: false, song: 0, tight: 0 }; out.push(away(&c, 60 * k as u64)); out.push(takeover(&s, "peak", &["Heating".into(), "480 of 520".into()]).text); }
    } } } }
    out
}
#[test] fn as_before() {
    let got = cases(); let p = concat!(env!("CARGO_MANIFEST_DIR"), "/src/same.json");
    if std::env::var_os("SAME_WRITE").is_some() { std::fs::write(p, serde_json::to_string_pretty(&got).unwrap()).unwrap(); }
    let was: Vec<String> = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    assert_eq!(got.len(), was.len()); for (i, (a, b)) in got.iter().zip(&was).enumerate() { assert_eq!(a, b, "case {i}"); }
}
