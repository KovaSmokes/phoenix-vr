use std::collections::VecDeque;
use std::time::{Duration, Instant};
#[derive(Clone, serde::Serialize)]
pub struct Found { pub address: String, pub name: String, pub hr: bool, pub signal: i16, #[serde(skip)] pub seen: Instant }
pub struct Hr { pub state: String, pub msg: String, pub found: Vec<Found>, pub battery: Option<u8>, pub samples: VecDeque<(Instant, u16)>, pub min: u16, pub max: u16, pub sum: u64, pub count: u64, pub beat: bool, pub days: std::collections::BTreeMap<i64, (u64, u64, u16, u16)>, pub today: i64 }
impl Default for Hr { fn default() -> Self { Hr { state: "off".into(), msg: String::new(), found: vec![], battery: None, samples: VecDeque::new(), min: 0, max: 0, sum: 0, count: 0, beat: false, days: Default::default(), today: 0 } } }
impl Hr {
    pub fn push(&mut self, bpm: u16, now: Instant, day: i64) {
        if !(25..=250).contains(&bpm) { return; }
        self.samples.push_back((now, bpm));
        while self.samples.front().map(|s| now.duration_since(s.0) > Duration::from_secs(600)).unwrap_or(false) { self.samples.pop_front(); }
        self.min = if self.min == 0 { bpm } else { self.min.min(bpm) };
        self.max = self.max.max(bpm);
        self.sum += bpm as u64;
        self.count += 1;
        self.today = day;
        let d = self.days.entry(day).or_insert((0, 0, bpm, bpm));
        *d = (d.0 + bpm as u64, d.1 + 1, d.2.min(bpm), d.3.max(bpm));
        while self.days.keys().next().map(|k| *k < day - 31).unwrap_or(false) { self.days.pop_first(); }
    }
    /// Average, lowest and highest over a stretch of time.
    pub fn period(&self, p: &str) -> Option<(u16, u16, u16)> {
        let back = match p { "Today" => 0, "Last 7 days" => 6, "Last 30 days" => 29, _ => return self.avg().map(|a| (a, self.min, self.max)) };
        let mut r = (0u64, 0u64, u16::MAX, 0u16);
        for (_, d) in self.days.range(self.today - back..) { r = (r.0 + d.0, r.1 + d.1, r.2.min(d.2), r.3.max(d.3)); }
        if r.1 == 0 { None } else { Some(((r.0 as f64 / r.1 as f64).round() as u16, r.2, r.3)) }
    }
    pub fn fresh(&self, now: Instant, gone: f64) -> bool { self.samples.back().map(|s| now.duration_since(s.0).as_secs_f64() < gone).unwrap_or(false) }
    fn mean(&self, now: Instant, from: u64, to: u64) -> Option<f64> {
        let v: Vec<f64> = self.samples.iter().filter(|s| { let a = now.duration_since(s.0).as_secs_f64(); a >= from as f64 && a < to as f64 }).map(|s| s.1 as f64).collect();
        if v.is_empty() { None } else { Some(v.iter().sum::<f64>() / v.len() as f64) }
    }
    pub fn bpm(&self, now: Instant, smooth: bool, fix: f64) -> Option<u16> {
        let last = self.samples.back()?.1 as f64;
        let v = if smooth { self.mean(now, 0, 5).unwrap_or(last) } else { last };
        Some((v + fix).round().clamp(1.0, 250.0) as u16)
    }
    pub fn trend(&self, now: Instant) -> &'static str {
        match (self.mean(now, 0, 6), self.mean(now, 6, 20)) { (Some(a), Some(b)) if a - b >= 3.0 => "↑", (Some(a), Some(b)) if b - a >= 3.0 => "↓", _ => "" }
    }
    pub fn avg(&self) -> Option<u16> { if self.count == 0 { None } else { Some((self.sum as f64 / self.count as f64).round() as u16) } }
    /// One point per 5 seconds over the last 10 minutes, oldest first; gaps are 0.
    pub fn graph(&self, now: Instant) -> Vec<u16> {
        let mut b = vec![(0u32, 0u32); 120];
        for (t, v) in &self.samples { let i = (now.duration_since(*t).as_secs() / 5) as usize; if i < 120 { b[119 - i].0 += *v as u32; b[119 - i].1 += 1; } }
        b.iter().map(|(s, n)| if *n == 0 { 0 } else { (*s / *n) as u16 }).collect()
    }
}
/// Standard Bluetooth heart rate measurement. None when the sensor reports no skin contact or no reading.
pub fn parse_hr(d: &[u8]) -> Option<u16> {
    let flags = *d.first()?;
    let bpm = if flags & 1 == 0 { *d.get(1)? as u16 } else { u16::from_le_bytes([*d.get(1)?, *d.get(2)?]) };
    if flags & 0b110 == 0b100 { return None; }
    if bpm == 0 { None } else { Some(bpm) }
}
#[derive(Default, Clone)]
pub struct Media { pub title: String, pub artist: String, pub album: String, pub shuffle: bool, /// 0 off, 1 this song, 2 the whole list.
    pub repeat: u8, pub playing: bool, pub pos: f64, pub dur: f64, pub at: Option<Instant>, pub changed: Option<Instant>, pub lyrics: Vec<(f64, String)>, pub lyric_note: String, /// The player's name, and whether it lets others change shuffle.
    pub from: String, pub can: bool }
impl Media {
    pub fn position(&self, now: Instant) -> f64 { self.pos + if self.playing { self.at.map(|a| now.duration_since(a).as_secs_f64()).unwrap_or(0.0) } else { 0.0 } }
    /// Seconds into the current line, and how long it lasts.
    pub fn within(&self, now: Instant, nudge: f64) -> (f64, f64) {
        let p = self.position(now) + 0.3 + nudge;
        let i = self.lyrics.iter().rposition(|l| l.0 <= p).unwrap_or(0);
        let a = self.lyrics.get(i).map(|l| l.0).unwrap_or(0.0);
        ((p - a).max(0.0), (self.lyrics.get(i + 1).map(|l| l.0).unwrap_or(a + 6.0) - a).clamp(0.5, 12.0))
    }
    /// Seconds since the current line began, and until the next one, for finding breaks.
    pub fn gap(&self, now: Instant, nudge: f64) -> (f64, f64) {
        let p = self.position(now) + 0.3 + nudge;
        let Some(i) = self.lyrics.iter().rposition(|l| l.0 <= p) else { return (p.max(0.0), self.lyrics.first().map(|l| l.0).unwrap_or(0.0)) };
        (p - self.lyrics[i].0, self.lyrics.get(i + 1).map(|l| l.0).unwrap_or(self.dur.max(self.lyrics[i].0)) - self.lyrics[i].0)
    }
    /// The line being sung; empty during a break, nothing before the first one.
    pub fn line(&self, now: Instant, nudge: f64) -> Option<String> {
        let p = self.position(now) + 0.3 + nudge;
        self.lyrics.iter().rev().find(|l| l.0 <= p).map(|l| l.1.clone())
    }
}
#[derive(Default, Clone)]
pub struct Stats { pub cpu_name: String, pub cpu: Option<f32>, pub gpu_name: String, pub gpu: Option<u32>, pub gpu_temp: Option<u32>, pub gpu_watt: Option<u32>, pub gpu_fan: Option<u32>, pub vram: Option<f64>, pub vram_total: Option<f64>, pub ram: Option<f64>, pub ram_total: Option<f64>, pub best: f64, pub total: f64, pub down: Option<f64>, pub up: Option<f64> }
#[derive(Default, Clone)]
pub struct Wx { pub temp: Option<f64>, pub feels: Option<f64>, pub sky: &'static str, pub icon: &'static str, pub wind: Option<f64>, pub humidity: Option<f64>, pub err: String }
#[derive(Default)]
pub struct Live { pub mix: Option<u32>, pub marked: (String, bool), pub update: crate::update::Update, #[cfg(not(feature = "quest"))] pub keys: crate::keys::Keys, #[cfg(not(feature = "quest"))] pub peak: crate::peak::Info, #[cfg(not(feature = "quest"))] pub party: crate::party::Party, pub auto_at: Option<Instant>,
    pub hr: Hr, pub media: Media, /// Spotify's song, and the two places it can come from.
    pub spot: Media, pub spot_win: Option<Media>, pub spot_api: Option<Media>, pub sp: crate::spotify::Info, pub stats: Stats, pub wx: Wx, pub app: String, pub title: String, pub seen_apps: Vec<String>, pub vr: bool, pub vrchat: bool, pub other: bool, pub idle: u64,
    pub away: bool, pub away_since: Option<Instant>, pub tick: u64, pub radar: crate::radar::Radar, pub tik: crate::tiktok::Tik, pub gear: Vec<(char, String, u8)>, pub fps: Option<(u32, u32, u32)>, pub vr_idle: Option<u64>, /// What a headset says about itself: temperature in °C, memory used in GB, and Android's heat level from 0 to 6.
    pub warm: Option<f64>, pub mem: Option<f64>, pub heat: u8, pub sound: Option<(String, Instant)>, pub sound_was: String, pub say: Option<(String, Instant)>, pub cur: usize, pub icon: usize, pub cur_at: Option<Instant>, pub towns: Vec<serde_json::Value>, pub town_msg: String, pub x: crate::x::States,
}
pub fn parse_lrc(t: &str) -> Vec<(f64, String)> {
    let mut v = vec![];
    for line in t.lines() {
        let (mut rest, mut times) = (line.trim(), vec![]);
        while let Some(r) = rest.strip_prefix('[') {
            let Some(e) = r.find(']') else { break };
            let mut p = r[..e].splitn(2, ':');
            if let (Some(Ok(m)), Some(Ok(s))) = (p.next().map(|x| x.parse::<f64>()), p.next().map(|x| x.parse::<f64>())) { times.push(m * 60.0 + s); }
            rest = r[e + 1..].trim_start();
        }
        for x in times { v.push((x, rest.trim().to_string())); }
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hr_bytes() {
        assert_eq!(parse_hr(&[0x00, 96]), Some(96)); assert_eq!(parse_hr(&[0x16, 72, 1, 2]), Some(72)); assert_eq!(parse_hr(&[0x01, 0x2c, 0x00]), Some(44));
        assert_eq!(parse_hr(&[0x04, 72]), None); assert_eq!(parse_hr(&[0x00, 0]), None); assert_eq!(parse_hr(&[0x01, 5]), None); assert_eq!(parse_hr(&[]), None);
    }
    #[test] fn hr_stats() {
        let t0 = Instant::now(); let mut h = Hr::default();
        for i in 0..30u64 { h.push(if i < 24 { 80 } else { 100 }, t0 + Duration::from_secs(i), 100); }
        let now = t0 + Duration::from_secs(29);
        assert_eq!(h.bpm(now, false, 0.0), Some(100)); assert_eq!(h.trend(now), "↑"); assert_eq!((h.min, h.max, h.avg()), (80, 100, Some(84)));
        assert!(h.fresh(now, 12.0)); assert!(!h.fresh(now + Duration::from_secs(12), 12.0)); h.push(50, now, 103); assert_eq!(h.period("Today"), Some((50, 50, 50))); assert_eq!(h.period("Last 7 days").unwrap().2, 100); h.push(100, now, 103); h.push(300, now, 103); assert_eq!(h.max, 100);
    }
    #[test] fn lrc() {
        let l = parse_lrc("[ar:x]\n[00:01.50]one\n[00:03.00][00:09.00] two\n[00:05.00]\n");
        assert_eq!(l.len(), 4); assert_eq!(l[0], (1.5, "one".into())); assert_eq!(l[3], (9.0, "two".into()));
        let now = Instant::now(); let m = Media { lyrics: l, pos: 3.0, playing: true, at: Some(now), ..Default::default() };
        assert_eq!(m.line(now, 0.0).unwrap(), "two"); assert_eq!(m.line(now + Duration::from_secs(3), 0.0).unwrap(), ""); assert!(m.line(now, -9.0).is_none());
    }
}
