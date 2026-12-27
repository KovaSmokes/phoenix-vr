//! Works out where the hips, chest, knees, feet and elbows probably are, only from the head and the two wrists.
//! Meters, y up, z forward, x right, the way VRChat counts. Nothing here talks to anything, so all of it can be tested.
use crate::body::{Cfg, Own};
pub type V = [f64; 3];
pub type Q = [f64; 4];
pub const UP: V = [0.0, 1.0, 0.0];
pub fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mul(a: V, n: f64) -> V { [a[0] * n, a[1] * n, a[2] * n] }
fn at(a: V, d: V, n: f64) -> V { add(a, mul(d, n)) }
pub fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn size(a: V) -> f64 { dot(a, a).sqrt() }
fn unit(a: V, or: V) -> V { let n = size(a); if n < 1e-6 { or } else { mul(a, 1.0 / n) } }
pub fn mix(a: V, b: V, t: f64) -> V { at(a, sub(b, a), t) }
fn flat(a: V) -> V { [a[0], 0.0, a[2]] }
fn qmul(a: Q, b: Q) -> Q { [a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3], a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2], a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1], a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0]] }
pub fn turn(q: Q, v: V) -> V { let u = [q[1], q[2], q[3]]; let t = mul(cross(u, v), 2.0); add(at(v, t, q[0]), cross(u, t)) }
/// Degrees as VRChat sends them: around z first, then x, then y.
pub fn euler(e: V) -> Q { let h = |d: f64| { let r = d.to_radians() / 2.0; (r.cos(), r.sin()) }; let ((cx, sx), (cy, sy), (cz, sz)) = (h(e[0]), h(e[1]), h(e[2])); qmul(qmul([cy, 0.0, sy, 0.0], [cx, sx, 0.0, 0.0]), [cz, 0.0, 0.0, sz]) }
pub fn degrees(q: Q) -> V { let (r, u, f) = (turn(q, [1.0, 0.0, 0.0]), turn(q, UP), turn(q, [0.0, 0.0, 1.0])); [(-f[1]).clamp(-1.0, 1.0).asin().to_degrees(), f[0].atan2(f[2]).to_degrees(), r[1].atan2(u[1]).to_degrees()] }
/// A rotation from where its top and its front point.
fn stand(up: V, front: V) -> Q {
    let u = unit(up, UP); let r = unit(cross(u, front), [1.0, 0.0, 0.0]); let f = cross(r, u); let t = r[0] + u[1] + f[2];
    let q = if t > 0.0 { let s = (t + 1.0).sqrt() * 2.0; [s / 4.0, (u[2] - f[1]) / s, (f[0] - r[2]) / s, (r[1] - u[0]) / s] }
        else if r[0] > u[1] && r[0] > f[2] { let s = (1.0 + r[0] - u[1] - f[2]).sqrt() * 2.0; [(u[2] - f[1]) / s, s / 4.0, (u[0] + r[1]) / s, (f[0] + r[2]) / s] }
        else if u[1] > f[2] { let s = (1.0 + u[1] - r[0] - f[2]).sqrt() * 2.0; [(f[0] - r[2]) / s, (u[0] + r[1]) / s, s / 4.0, (f[1] + u[2]) / s] }
        else { let s = (1.0 + f[2] - r[0] - u[1]).sqrt() * 2.0; [(r[1] - u[0]) / s, (f[0] + r[2]) / s, (f[1] + u[2]) / s, s / 4.0] };
    let n = q.iter().map(|x| x * x).sum::<f64>().sqrt(); q.map(|x| x / n)
}
fn blend(a: Q, b: Q, t: f64) -> Q { let d: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum(); let s = if d < 0.0 { -1.0 } else { 1.0 }; let mut q = [0.0; 4]; for i in 0..4 { q[i] = a[i] * (1.0 - t) + b[i] * s * t; } let n = q.iter().map(|x| x * x).sum::<f64>().sqrt(); if n < 1e-6 { b } else { q.map(|x| x / n) } }
/// The joint between two ends, bent toward `pole`.
fn bend(a: V, b: V, la: f64, lb: f64, pole: V) -> V { let d = sub(b, a); let n = size(d).clamp((la - lb).abs() + 0.01, la + lb - 0.004); let u = unit(d, [0.0, -1.0, 0.0]); let x = (la * la - lb * lb + n * n) / (2.0 * n); let h = (la * la - x * x).max(0.0).sqrt(); let p = sub(pole, mul(u, dot(pole, u))); let p = unit(p, unit(cross(u, [1.0, 0.0, 0.0]), [0.0, 0.0, 1.0])); at(at(a, u, x), p, h) }
/// How much of the way to go this moment, for a change that takes about 1/k seconds.
fn ease(dt: f64, k: f64) -> f64 { 1.0 - (-dt * k).exp() }
fn soft(t: f64) -> f64 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn wrap(a: f64) -> f64 { let mut a = a % 360.0; if a > 180.0 { a -= 360.0; } if a < -180.0 { a += 360.0; } a }
pub fn dir(yaw: f64) -> V { let r = yaw.to_radians(); [r.sin(), 0.0, r.cos()] }
#[derive(Clone, Default)]
pub struct In { pub dt: f64, pub head: Option<(V, Q)>, pub hands: [Option<(V, Q)>; 2], /// The stick, in meters a second: right, up, forward.
    pub vel: V, pub air: bool, pub gest: [i32; 2] }
pub const NECK: usize = 0; pub const CHEST: usize = 1; pub const HIP: usize = 2; pub const FOOT: usize = 3; pub const KNEE: usize = 5; pub const ELBOW: usize = 7; pub const HAND: usize = 9;
pub const N: usize = 11;
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Kind { #[default] Stand, Chair, Cross, Kneel, Lounge, Back, Left, Right, Front, Own(usize) }
use Kind::*;
impl Kind {
    pub const ALL: [(&'static str, Kind); 9] = [("auto", Stand), ("chair", Chair), ("cross", Cross), ("kneel", Kneel), ("lounge", Lounge), ("back", Back), ("left", Left), ("right", Right), ("front", Front)];
    pub fn id(self) -> &'static str { match self { Stand => "stand", Own(_) => "own", k => Self::ALL.iter().find(|x| x.1 == k).unwrap().0 } }
    pub fn lies(self) -> bool { matches!(self, Back | Left | Right | Front) }
    /// How far the body has rolled over, in degrees: 0 on the back, 90 on the left side, 180 on the belly.
    fn roll(self) -> f64 { match self { Left => 90.0, Right => -90.0, Front => 180.0, _ => 0.0 } }
}
#[derive(Clone, Copy, Default)]
struct Foot { at: V, yaw: f64, from: V, from_yaw: f64, to: V, to_yaw: f64, t: f64, moving: bool, long: f64, far: f64, gap: f64 }
#[derive(Clone, Copy)]
struct Act { id: usize, t: f64, side: usize }
pub const MOVES: [&str; 6] = ["kick", "high", "spin", "stomp", "ankles", "kneel"];
const LONG: [f64; 6] = [0.7, 0.9, 0.8, 0.55, 3.0, 3.0];
pub struct Body {
    pub at: [V; N], pub rot: [Q; N], pub kind: Kind, pub ready: bool, /// Steps taken in the room, and meters walked there.
    pub steps: u32, pub far: f64, pub locked: Option<V>, pub walking: bool, pub crouch: bool,
    pub yaw: f64, feet: [Foot; 2], want: (Kind, f64), off: [V; N], off_t: f64, last: V, drift: V, phase: f64, gait: f64, time: f64, sway: f64, tap: f64, low: f64, beat: f64, was_low: bool, side: f64, dip: f64, fly: f64, flew: bool, act: Option<Act>, grab: [Option<(V, V)>; 2], held: [i32; 2], hold: [f64; 2], lock_ready: [bool; 2], still: f64, floor: V, rest: f64, fours: f64, /// Lying: how far it has rolled over, which way the feet are, and how high the floor or the bed is.
    roll: f64, lay: V, bed: Option<f64>, nudge: f64, hand_was: [Option<V>; 2], /// In a real bed. Its height is the floor then, and `ground` glides there.
    pub abed: bool, ground: f64, bed_t: f64, up_t: f64, was_down: bool, stay_out: bool, spot: V, tap_low: bool, tap_t: f64, /// The last place where the head was up, how long ago, and whether it went back and down onto a seat.
    tall: V, tall_t: f64, seat: bool, /// The height set for the bed, and how high it can be at most, going by where the head was in it.
    bed_for: f64, most: f64, /// Lying: where the hips and feet rest.
    keep: Option<[V; 3]>,
}
impl Default for Body { fn default() -> Self { Body { at: [[0.0; 3]; N], rot: [[1.0, 0.0, 0.0, 0.0]; N], kind: Stand, ready: false, steps: 0, far: 0.0, locked: None, walking: false, crouch: false, yaw: 0.0, feet: Default::default(), want: (Stand, 0.0), off: [[0.0; 3]; N], off_t: 1.0, last: [0.0; 3], drift: [0.0; 3], phase: 0.0, gait: 0.0, time: 0.0, sway: 0.0, tap: 0.0, low: 0.0, beat: 0.0, was_low: false, side: 1.0, dip: 0.0, fly: 0.0, flew: false, act: None, grab: [None; 2], held: [0; 2], hold: [0.0; 2], lock_ready: [true; 2], still: 0.0, floor: [0.0; 3], rest: 0.0, fours: 0.0, roll: 0.0, lay: [0.0; 3], bed: None, nudge: 0.0, hand_was: [None; 2], abed: false, ground: 0.0, bed_t: 0.0, up_t: 0.0, was_down: false, stay_out: false, spot: [0.0; 3], tap_low: false, tap_t: 9.0, tall: [0.0; 3], tall_t: 9.0, seat: false, bed_for: 0.0, most: 9.0, keep: None } } }
/// Which way the head faces along the floor, also when looking straight up or down.
fn facing(q: Q) -> f64 { let (f, u) = (turn(q, [0.0, 0.0, 1.0]), turn(q, UP)); let v = at(f, u, -f[1]); v[0].atan2(v[2]).to_degrees() }
/// One way of walking: step length, lift, width, toes out, bounce, hip swing, pace.
fn style(n: &str) -> [f64; 7] { match n { "relaxed" => [0.9, 0.7, 1.15, 8.0, 0.012, 0.03, 0.9], "sporty" => [1.1, 1.4, 0.9, -2.0, 0.024, 0.012, 1.15], "sneaky" => [0.7, 1.9, 0.9, 0.0, 0.0, 0.01, 0.7], "confident" => [1.15, 1.0, 1.2, 6.0, 0.014, 0.036, 0.95], "stiff" => [0.8, 0.45, 1.0, 0.0, 0.0, 0.0, 1.0], _ => [1.0, 1.0, 1.0, 2.0, 0.014, 0.016, 1.0] } }
/// Where the pelvis is and how the legs go, for one moment.
struct Plan { hip: V, up: V, front: V, feet: [V; 2], pole: [V; 2], toes: [V; 2], sole: [V; 2] }
impl Body {
    pub fn play(&mut self, id: usize, side: usize) { if id < MOVES.len() && self.act.is_none() { self.act = Some(Act { id, t: 0.0, side: side.min(1) }); } }
    /// Puts the feet back under the body.
    pub fn plant(&mut self) { self.ready = false; self.locked = None; }
    pub fn lock(&mut self) { self.locked = if self.locked.is_some() { None } else { Some(self.last) }; }
    /// What somebody is doing when nobody has said it. Low and still for a moment is sitting.
    fn guess(&self, h: f64, n: V, q: Q, c: &Cfg, crawl: bool, hands: [Option<V>; 2]) -> Kind {
        if crawl { return Kneel; }
        let r = n[1] / (0.936 * h - 0.05); let (f, u, s) = (turn(q, [0.0, 0.0, 1.0]), turn(q, UP), turn(q, [1.0, 0.0, 0.0]));
        let lies = self.kind.lies(); let more = |x: f64, y: f64| if lies { x + y } else { x };
        // With the head propped up on a hand or a pillow it is still the same side, until the head is level again.
        if matches!(self.kind, Left | Right) && r < 0.74 && u[1] >= 0.45 && s[1].abs() > f[1].abs().max(0.42) && (s[1] > 0.0) == (self.kind == Left) { return self.kind; }
        // A real bed is higher than the floor, so there a head that clearly lies down counts as well.
        let bed = r < 0.62 && (lies || self.still > 0.9) && (s[1].abs() > 0.7 || f[1] > 0.7) || r < if lies { 0.78 } else { 0.74 } && s[1].abs() > if lies { 0.7 } else { 0.82 };
        if (r < more(0.5, 0.03) || bed) && u[1] < more(0.5, 0.12) {
            // Bent over low, but not on the belly yet.
            if f[1] < -0.5 && s[1].abs() <= 0.55 && r > 0.4 && self.kind != Front { return if self.kind == Stand && self.still < 0.9 { Stand } else if matches!(self.kind, Chair | Kneel | Lounge) { self.kind } else { Cross }; }
            if let Some(k) = self.lying(h, n, f, s, hands) { return k; }
        }
        // Up on an elbow the head is about level, but nobody sits this low.
        if r < more(0.36, 0.06) && u[1] >= 0.45 && f[1] > -0.6 { if let Some(k) = self.propped(h, n, f, s, hands) { return k; } if lies && (r < 0.27 || u[1] < 0.93 || !self.abed) { return self.kind; } }
        if !c.spine { return Stand; }
        // Upright in a bed, the legs are on the bed too.
        if self.abed && r < 0.6 && (self.still > 0.5 || matches!(self.kind, Lounge | Cross) || lies) { return if c.bed_sit == "cross" { Cross } else { Lounge }; }
        let calm = self.still > 0.9 || self.seat; let sat = matches!(self.kind, Chair | Cross | Kneel | Lounge);
        let hi = if sat { 0.88 } else { 0.84 };
        if r > hi || !(calm || sat) { return Stand; }
        if u[1] < 0.8 && f[1] > 0.45 && r < 0.75 { return Lounge; }
        // What somebody already does counts a little more, so the edge between two poses doesn't flicker.
        let edge = |x: f64, above: bool| if above { x - 0.03 } else if sat { x + 0.04 } else { x };
        // Slouching on a chair or on the edge of a bed is still sitting there.
        if r > if self.kind == Chair { 0.56 } else { edge(0.66, false) } { Chair } else if r > edge(0.585, matches!(self.kind, Chair | Kneel)) { Kneel } else { Cross }
    }
    /// Back, side or belly, from the head. The hands say whether only the head has turned.
    fn lying(&self, h: f64, n: V, f: V, s: V, hands: [Option<V>; 2]) -> Option<Kind> {
        if s[1].hypot(f[1]) < 0.3 { return self.kind.lies().then_some(self.kind); }
        let head = s[1].atan2(f[1]).to_degrees(); let far = |k: Kind| wrap(head - k.roll()).abs() - if k == self.kind { 14.0 } else { 0.0 };
        let k = [Back, Left, Right, Front].into_iter().min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap();
        // On a side both hands are in front of the body. A hand behind the head's back means the body still lies flat.
        if matches!(k, Left | Right) { if let [Some(a), Some(b)] = hands { let to = unit(flat(f), [0.0; 3]); let least = dot(sub(a, n), to).min(dot(sub(b, n), to)); if least < if self.kind == k { -0.17 } else { -0.12 } * h { return Some(if self.kind == Front { Front } else { Back }); } } }
        Some(k)
    }
    /// Leaning on one elbow is on that side, leaning on both is on the belly.
    fn propped(&self, h: f64, n: V, f: V, s: V, hands: [Option<V>; 2]) -> Option<Kind> {
        if s[1].abs() > 0.3 { return Some(if s[1] > 0.0 { Left } else { Right }); }
        let [Some(l), Some(r)] = hands else { return None }; let to = unit(flat(f), [0.0; 3]); let low = 0.12 * h; let ahead = |x: V| dot(sub(x, n), to) > 0.02 * h;
        if l[1] < low && r[1] < low && ahead(l) && ahead(r) && !matches!(self.kind, Left | Right) { Some(Front) } else if l[1] < low && r[1] - l[1] > 0.06 * h { Some(Left) } else if r[1] < low && l[1] - r[1] > 0.06 * h { Some(Right) } else { None }
    }
    /// Rolls over the way a person does, and keeps the feet where they are when only the head moves.
    fn settle(&mut self, dt: f64, h: f64, n: V, q: Q, kind: Kind, auto: bool, fresh: bool, hands: [Option<V>; 2], push: bool) {
        let (f, u, s) = (turn(q, [0.0, 0.0, 1.0]), turn(q, UP), turn(q, [1.0, 0.0, 0.0])); let mut to = kind.roll();
        // Between two poses the body turns along a little, less on the back, where the head turns alone.
        if auto { let sure = soft((s[1].hypot(f[1]) - 0.3) / 0.4); to += wrap(s[1].atan2(f[1]).to_degrees() - to).clamp(-40.0, 40.0) * sure * if matches!(kind, Left | Right) { 0.5 } else { 0.2 }; }
        let mut d = wrap(to - self.roll); if d.abs() > 140.0 && self.roll.abs() < 130.0 && to.abs() < 130.0 { d = to - self.roll; }
        if fresh { self.roll = to; } else { self.roll = wrap(self.roll + (d * ease(dt, 4.5)).clamp(-200.0 * dt, 200.0 * dt)); }
        // The top of the head points away from the feet. A head that is up says it with its face instead.
        let face = dir(facing(q)); let right = dir(facing(q) + 90.0); let usual = if !auto { face } else { match kind { Left => right, Right => mul(right, -1.0), Front => mul(face, -1.0), _ => face } };
        let k = soft((size(flat(u)) - 0.3) / 0.3); let to = unit(mix(usual, mul(unit(flat(u), mul(usual, -1.0)), -1.0), k), usual);
        // Pushing the hips with a hand turns the body around the neck.
        if fresh { self.nudge = 0.0; } else if push { let hip = self.at[HIP]; for k in 0..2 { if let (Some(x), Some(w)) = (hands[k], self.hand_was[k]) { let away = unit(flat(sub(hip, x)), [0.0; 3]); let v = dot(sub(x, w), away); if size(sub(hip, x)) < 0.22 && v > 0.15 * dt { let y = |v: V| v[0].atan2(v[2]).to_degrees(); let a = wrap(y(flat(sub(at(hip, away, v.min(0.05)), n))) - y(flat(sub(hip, n)))).clamp(-6.0, 6.0); self.nudge = (self.nudge + a).clamp(-80.0, 80.0); self.lay = dir(y(self.lay) + a); } } } }
        let to = dir(to[0].atan2(to[2]).to_degrees() + self.nudge);
        if fresh || size(self.lay) < 0.5 { self.lay = to; } else { let yaw = |v: V| v[0].atan2(v[2]).to_degrees(); let gap = wrap(yaw(to) - yaw(self.lay)); let free = 22.0; if gap.abs() > free { self.lay = dir(yaw(self.lay) + (gap - free * gap.signum()) * ease(dt, 2.5)); } }
        // What the hands lie on is remembered, so lifting one doesn't lift the body.
        let low = hands.iter().flatten().filter(|x| size(flat(sub(**x, n))) < 0.6 * h).map(|x| x[1]).reduce(f64::min); if fresh { self.bed = None; }
        self.bed = match (self.bed, low) { (Some(b), Some(y)) => Some(if y < b { b + (y - b) * ease(dt, 6.0) } else { (b + 0.03 * dt).min(y) }), (None, y) => y, (b, None) => b };
    }
    /// Into bed or out of it, by hand. Getting up starts it over.
    pub fn sleep(&mut self, on: bool) { self.abed = on; self.stay_out = !on; self.was_down = false; self.bed_t = 0.0; self.up_t = 0.0; }
    /// How high the bed is.
    fn top(&self, c: &Cfg) -> f64 { (c.bed_h / 100.0).min(self.most) }
    /// Whether somebody is in bed: noticed when they lie at its height, and over when they stand next to it.
    fn in_bed(&mut self, dt: f64, h: f64, n: V, q: Q, c: &Cfg, hands: [Option<V>; 2]) {
        if c.bed_h <= 0.0 { self.abed = false; return; } let up = turn(q, UP)[1];
        // The bed can't be higher than a head that lies on it, or than somebody who sits on it. A height set with the controller still in the hand comes down by itself.
        if c.bed_h != self.bed_for { self.bed_for = c.bed_h; self.most = 9.0; }
        // A head propped up on a hand is higher above the bed than one that lies on it.
        let flat_ = self.kind.lies() && up < if matches!(self.kind, Left | Right) { 0.8 } else { 0.35 }; let lying = n[1] - (0.07 + 0.17 * soft((up - 0.3) / 0.4)) * h;
        let mut bed = self.top(c); if self.still > 0.5 { let fits = if flat_ && (self.abed && up < 0.35 || !self.abed && c.bed_auto && !self.stay_out && lying > 0.24) { lying } else if self.abed && !self.kind.lies() && up > 0.8 && n[1] < bed + 0.22 * h { n[1] - 0.4 * h } else { 9.0 }; if fits < bed - 0.06 { self.most = fits.max(0.05); bed = self.top(c); } }
        let r = n[1] / (0.936 * h - 0.05); if r > 0.88 { self.stay_out = false; }
        // Tapping the bed twice with both hands.
        self.tap_t += dt; if let ([Some(a), Some(b)], true) = (hands, c.bed_tap) { let (lo, hi) = (a[1].min(b[1]) - bed, a[1].max(b[1]) - bed); if !self.tap_low && lo > -0.15 && hi < 0.08 { self.tap_low = true; if self.tap_t < 0.8 { self.tap_t = 9.0; self.sleep(!self.abed); return; } self.tap_t = 0.0; } else if lo > 0.12 { self.tap_low = false; } }
        if !self.abed {
            let low = hands.iter().flatten().map(|x| x[1]).fold(9.0, f64::min); let there = c.bed_auto && !self.stay_out && flat_ && lying > 0.24_f64.min(bed - 0.15) && (bed + 0.02..bed + 0.5).contains(&n[1]) && low > bed - 0.12;
            self.bed_t = if there { self.bed_t + dt } else { 0.0 }; if self.bed_t > 0.5 { self.sleep(true); }
        } else {
            if r < 0.8 { self.was_down = true; self.spot = n; } let gone = size(flat(sub(n, self.spot)));
            // Standing on the bed is higher than standing next to it.
            self.up_t = if c.bed_leave && self.was_down && ((0.88..1.08).contains(&r) || n[1] < bed - 0.05) { self.up_t + dt } else { 0.0 }; if self.up_t > if gone > 0.3 || n[1] < bed { 0.5 } else { 3.0 } { self.sleep(false); }
        }
    }
    /// In bed everything is worked out from the bed instead of the floor.
    pub fn step(&mut self, i: &In, c: &Cfg, pick: Kind) {
        let Some((head, q)) = i.head else { return }; let dt = i.dt.clamp(0.001, 0.1); let h = c.height.clamp(100.0, 230.0) / 100.0;
        self.in_bed(dt, h, add(head, turn(q, [0.0, -0.05, -0.09])), q, c, i.hands.map(|x| x.map(|x| x.0)));
        let to = if self.abed { self.top(c) } else { 0.0 }; let was = self.ground; self.ground = if !self.ready || (to - was).abs() < 0.002 { to } else { was + (to - was) * ease(dt, 6.0) }; let (g, d) = (self.ground, self.ground - was);
        let mut i = i.clone(); let down = |x: &mut (V, Q)| x.0[1] -= g; i.head.as_mut().map(down); for x in i.hands.iter_mut().flatten() { x.0[1] -= g; } for x in &mut self.at { x[1] -= g; } self.last[1] -= d; self.low -= d; self.tall[1] -= d; for x in self.keep.iter_mut().flatten() { x[1] -= d; } self.bed = self.bed.map(|x| x - d); for x in self.hand_was.iter_mut().flatten() { x[1] -= d; }
        self.pose(&i, c, pick); for x in &mut self.at { x[1] += g; } self.hand_was = i.hands.map(|x| x.map(|x| x.0));
    }
    fn pose(&mut self, i: &In, c: &Cfg, pick: Kind) {
        let Some((head, q)) = i.head else { return }; let dt = i.dt.clamp(0.001, 0.1); let h = c.height.clamp(100.0, 230.0) / 100.0; self.time += dt; let adv = c.adv;
        let n = add(head, turn(q, [0.0, -0.05, -0.09])); let look = facing(q);
        if !self.ready { self.yaw = look; self.last = n; self.drift = [0.0; 3]; self.low = n[1]; }
        let go = mul(sub(n, self.last), 1.0 / dt); self.last = n; if size(go) < 8.0 { self.drift = mix(self.drift, go, ease(dt, 7.0)); }
        let pace = size(flat(self.drift)); if size(self.drift) < 0.16 { self.still += dt; } else if size(self.drift) > 0.35 { self.still = 0.0; }
        // Really standing still, not only swaying slowly.
        if pace < 0.07 { self.rest += dt; } else if pace > 0.12 { self.rest = 0.0; }
        // Sitting down on something takes the head back as well as down. A crouch goes straight down.
        let r = n[1] / (0.936 * h - 0.05); if r > 0.93 || !self.ready { self.tall = n; self.tall_t = 0.0; self.seat = false; } else { self.tall_t += dt; if c.seat_k > 0.0 && self.tall_t < 4.0 && (0.62..0.86).contains(&r) && self.drift[1].abs() < 0.2 && pace < 0.3 && dot(sub(self.tall, n), dir(self.yaw)) > 0.24 - 0.0024 * c.seat_k { self.seat = true; } }
        // The stick moves the avatar, not the room.
        let v = flat(i.vel); let ride = size(v); let steer = c.stick && ride > 0.3; self.walking = pace > 0.35 || steer;
        // Which way the body faces: it follows the head once that has turned far enough, and leans toward where the hands are.
        let mut aim = look; if let [Some(l), Some(r)] = i.hands { let d = flat(sub(r.0, l.0)); if size(d) > 0.3 && !self.kind.lies() { let y = (-d[2]).atan2(d[0]).to_degrees(); let x = wrap(y - look); if x.abs() < 80.0 { aim = look + x * 0.35; } } }
        let gap = wrap(aim - self.yaw); let free = if self.walking || steer { 4.0 } else { 28.0 }; if gap.abs() > free { self.yaw = wrap(self.yaw + (gap - free * gap.signum()) * ease(dt, 7.0)); } else if self.still < 1.5 { self.yaw = wrap(self.yaw + gap * ease(dt, 0.8)); }
        // What pose. A new one has to last a moment, except getting up.
        let crawl = c.spine && pick == Stand && match i.hands { [Some(l), Some(r)] => { let low = l.0[1].max(r.0[1]) / h; let tall = n[1] / h; if self.fours > 0.5 { low < 0.2 && (0.27..0.66).contains(&tall) } else { low < 0.14 && (0.3..0.6).contains(&tall) && turn(q, UP)[1] < 0.87 && turn(q, [1.0, 0.0, 0.0])[1].abs() < 0.4 } } _ => false };
        self.fours += (crawl as u8 as f64 - self.fours) * ease(dt, 7.0);
        let mut kind = pick; if pick == Stand { let g = self.guess(h, n, q, c, crawl, i.hands.map(|x| x.map(|x| x.0))); if g != self.want.0 { self.want = (g, 0.0); } self.want.1 += dt; let wait = if g == Stand { 0.12 } else if crawl { 0.2 } else if g.lies() && self.kind.lies() { 0.6 } else if g.lies() { 0.4 } else if matches!(self.kind, Chair | Cross | Kneel) && matches!(g, Chair | Cross | Kneel) { 1.2 } else if self.seat { 0.15 } else { 0.5 }; kind = if self.want.1 >= wait { g } else if matches!(self.kind, Own(_)) { Stand } else { self.kind }; }
        // Only somebody who stands or sits on a chair starts walking. Lying down or on the floor the stick just moves the avatar.
        let steer = steer && !self.abed && matches!(kind, Stand | Chair | Own(_)); if steer && kind == Chair { kind = Stand; }
        if let Some(a) = self.act { if a.id == 5 && kind == Stand { kind = Kneel; } }
        let was = self.kind; let mut changed = kind != self.kind; self.kind = kind; let own = match kind { Own(x) => c.own.get(x), _ => None };
        let base = own.map(|o| Kind::ALL.iter().find(|k| k.0 == o.base).map(|k| k.1).unwrap_or(Stand)).unwrap_or(kind);
        if base.lies() { let fresh = !self.ready || !was.lies(); if was.lies() && kind.lies() { changed = false; } self.settle(dt, h, n, q, base, pick == Stand, fresh, i.hands.map(|x| x.map(|x| x.0)), c.push); }
        let mut p = if base == Stand { self.on_feet(dt, h, n, q, c, i, own, steer, ride, v) } else { self.gait = 0.0; self.walking = steer; seated(base, h, n, q, self.yaw, c, own, self.fours, (self.roll, self.lay, self.bed), self.abed) };
        // Moving only the head while lying down leaves the hips and legs where they are.
        if base.lies() && self.nudge == 0.0 { let to = [p.hip, p.feet[0], p.feet[1]]; let mut at_ = if self.ready && was.lies() { self.keep.unwrap_or(to) } else { to }; for k in 0..3 { let d = sub(to[k], at_[k]); let far = size(d); if far > 0.07 { at_[k] = at(at_[k], d, 1.0 - 0.07 / far); } } p.hip = at_[0]; p.feet = [at_[1], at_[2]]; self.keep = Some(at_); } else { self.keep = None; }
        if base != Stand { for k in 0..2 { self.feet[k] = Foot { at: flat(p.feet[k]), yaw: self.yaw, ..Default::default() }; } }
        let side = cross(p.up, p.front); self.extras(dt, h, c, i, base, &mut p, side);
        // Moving the body from where it was worked out to be.
        let (f, s) = (dir(self.yaw), dir(self.yaw + 90.0)); let shift = |m: &[f64; 3]| add(add(mul(s, m[0] / 100.0), mul(UP, m[1] / 100.0)), mul(f, m[2] / 100.0)); let mut lift = [0.0; 3];
        if adv { let all = shift(&c.move_all); p.hip = add(p.hip, add(all, shift(&c.move_hips))); for k in 0..2 { p.feet[k] = add(p.feet[k], add(all, shift(&c.move_feet))); } if base != Stand { let i = Kind::ALL.iter().position(|k| k.1 == base).unwrap_or(1) - 1; lift = mul(UP, c.rise.get(i).copied().unwrap_or(0.0) / 100.0); p.hip = add(p.hip, lift); for k in 0..2 { p.feet[k] = add(p.feet[k], lift); } } }
        let _ = lift;
        // Knees, chest and elbows follow from the ends.
        let mut a = [[0.0; 3]; N]; let mut r = [[1.0, 0.0, 0.0, 0.0]; N]; let (thigh, shin) = (0.245 * h, 0.245 * h); let side = cross(p.up, p.front);
        a[NECK] = n; a[HIP] = p.hip; a[CHEST] = at(mix(p.hip, n, 0.62), p.front, -0.015 * h); r[HIP] = stand(p.up, p.front);
        let up = unit(sub(n, a[CHEST]), p.up); let twist = if adv && c.hips { c.twist / 50.0 * c.hips_k / 100.0 + 1.0 - c.hips_k / 100.0 } else { 1.0 }; let cf = if base == Stand { dir(self.yaw + wrap(look - self.yaw).clamp(-60.0, 60.0) * 0.35 * twist) } else { p.front }; r[CHEST] = stand(up, cf);
        for k in 0..2 {
            let sg = [-1.0, 1.0][k]; let j = at(p.hip, side, sg * 0.05 * h); let mut foot = p.feet[k]; let d = sub(foot, j); let most = thigh + shin - 0.01; if size(d) > most { foot = at(j, unit(d, [0.0, -1.0, 0.0]), most); }
            let mut knee = bend(j, foot, thigh, shin, p.pole[k]); knee[1] = knee[1].max(if base == Cross { 0.085 } else { 0.04 } * h); a[FOOT + k] = foot; a[KNEE + k] = knee; r[KNEE + k] = stand(sub(j, knee), p.pole[k]); r[FOOT + k] = stand(p.sole[k], p.toes[k]);
            if let Some((w, wq)) = i.hands[k] { let sh = add(at(mix(p.hip, n, 0.86), side, sg * 0.1 * h), [0.0; 3]); let e = bend(sh, w, 0.172 * h, 0.157 * h, add(add(mul(p.up, -1.0), mul(side, sg * 0.5)), mul(p.front, -0.45))); a[ELBOW + k] = e; r[ELBOW + k] = stand(sub(sh, e), cross(sub(w, e), side)); a[HAND + k] = w; r[HAND + k] = wq; }
        }
        if c.collide { for k in CHEST..=ELBOW + 1 { a[k][1] = a[k][1].max(0.02); } }
        // Locked: everything below the neck stays where it is until the head goes away or the stick is used.
        self.gestures(dt, i, c);
        if let Some(from) = self.locked { if size(flat(sub(n, from))) > c.lock_far || i.vel[0].hypot(i.vel[2]) > 0.6 { self.locked = None; self.off_t = 0.0; for k in 0..N { self.off[k] = sub(self.at[k], a[k]); } } else { for k in CHEST..=KNEE + 1 { if k != CHEST { a[k] = self.at[k]; r[k] = self.rot[k]; } } a[CHEST] = mix(a[HIP], n, 0.62); } }
        // A new pose flows in instead of jumping.
        if !self.ready { self.at = a; self.rot = r; self.off_t = 1.0; self.ready = true; return; }
        if changed { for k in 0..N { self.off[k] = sub(self.at[k], a[k]); } self.off_t = 0.0; }
        self.off_t = (self.off_t + dt / if base == Stand { 0.5 } else { 0.65 }).min(1.0); let left = 1.0 - soft(self.off_t);
        for k in 0..N { let to = if (CHEST..=KNEE + 1).contains(&k) { at(a[k], self.off[k], left) } else { a[k] }; 
            // Steady while still, quick once it moves. Up and down is never held back for hips and chest, or a crouch would squash them.
            let d = size(sub(to, self.at[k])); let hold = c.smooth / 100.0 * (1.0 - soft(d * 34.0 / 0.6)); let kp = ease(dt, 34.0 * (1.0 - 0.8 * hold)); let y = if k == HIP || k == CHEST { ease(dt, 34.0) } else { kp };
            self.at[k] = if d > 1.5 { to } else { let m = mix(self.at[k], to, kp); [m[0], self.at[k][1] + (to[1] - self.at[k][1]) * y, m[2]] }; self.rot[k] = blend(self.rot[k], r[k], ease(dt, 20.0 * (1.0 - 0.6 * hold))); }
    }
    /// Standing, crouching, walking.
    #[allow(clippy::too_many_arguments)]
    fn on_feet(&mut self, dt: f64, h: f64, n: V, q: Q, c: &Cfg, i: &In, own: Option<&Own>, steer: bool, ride: f64, v: V) -> Plan {
        let (f, s) = (dir(self.yaw), dir(self.yaw + 90.0)); let own_k = |g: fn(&Own) -> f64| own.map(g).unwrap_or(0.0) / 100.0;
        let k = if c.adv && c.hips { c.hips_k / 100.0 } else { 0.0 }; let dial = |x: f64| 1.0 + (x / 50.0 - 1.0) * k; let (spine, tall) = (0.378 * h, 0.53 * h);
        let drop = (0.936 * h - 0.05 - n[1]).clamp(-0.05, 0.7 * h); self.crouch = drop > 0.16 * h; let down = (-turn(q, [0.0, 0.0, 1.0])[1]).clamp(0.0, 1.0);
        // Bending over keeps the hips up and back. A squat takes them straight down.
        let fold = (0.12 + 0.55 * down * dial(c.bend)).clamp(0.0, 0.85); let mut y = tall - drop * (1.0 - fold); y = y.clamp(0.15 * h, tall + 0.03);
        let gone = n[1] - y; let back = (spine * spine - gone * gone).max(0.0).sqrt().min(0.3 * h); if gone > spine { y = n[1] - spine; }
        let mid = mix(self.feet[0].at, self.feet[1].at, 0.5); let lean = if self.ready { flat(sub(n, mid)) } else { [0.0; 3] };
        let to = unit(add(mul(f, 0.25 + down), if size(lean) < 0.7 { lean } else { [0.0; 3] }), f);
        let mut hip = [n[0] - to[0] * back, y, n[2] - to[2] * back]; if self.ready && !steer { let w = 0.2 * dial(c.lean); if size(lean) < 0.5 { hip = at(hip, lean, -w.min(0.6)); } }
        hip = add(hip, add(mul(UP, own_k(|o| o.up)), mul(f, own_k(|o| o.fwd))));
        // Feet stay where they are until the body has gone too far from them.
        let width = 0.075 * h * dial(c.stance) + own_k(|o| o.apart) / 2.0; let out = 13.0 * dial(c.angle); let ground = mix(flat(hip), flat(n), 0.5); let ideal = |k: usize, lead: f64| at(at(ground, s, [-1.0, 1.0][k] * width * (1.0 + 0.5 * (drop / h).max(0.0))), flat(self.drift), lead); let ideal = |k: usize, lead: f64| at(ideal(k, lead), f, [0.014, -0.014][k] * h);
        if !self.ready { for k in 0..2 { self.feet[k] = Foot { at: ideal(k, 0.0), yaw: self.yaw + [-1.0, 1.0][k] * out, ..Default::default() }; } }
        // A foot never comes closer to the other one than this, sideways, so the legs can't close or cross while stepping.
        let least = (1.5 * width).max(0.05 * h); let sg = [-1.0, 1.0]; let across = |k: usize, x: V, other: V| dot(sub(x, other), s) * sg[k]; let clear = |k: usize, x: V, other: V, min: f64| at(x, s, sg[k] * (min - across(k, x, other)).max(0.0));
        // Where a foot should land: under where the body will be by then. Hardly ahead of it sideways, or it ends up on the other foot.
        let speed = size(flat(self.drift)).min(1.6); let stride = c.length / 100.0; let land = |k: usize, left: f64, other: V| { let d = flat(self.drift); let x = dot(d, s); let l = left + 0.12 * stride; let side = (x * l).clamp(-0.07 * h, 0.07 * h); clear(k, at(at(ideal(k, 0.0), at(d, s, -x), l), s, side), other, least) };
        for k in 0..2 { if self.feet[k].moving { let other = self.feet[1 - k].at; let mut g = self.feet[k]; g.t += dt / g.long; let left = (1.0 - g.t).max(0.0) * g.long;
            // The body may slow down or turn while the foot is in the air.
            if g.t < 0.7 { g.to = mix(g.to, land(k, left, other), ease(dt, 10.0)); g.to_yaw = g.to_yaw + wrap(self.yaw + sg[k] * out - g.to_yaw) * ease(dt, 10.0); }
            let t = soft(g.t); g.at = clear(k, mix(g.from, g.to, t), other, g.gap + (least - g.gap).max(0.0) * t); g.yaw = g.from_yaw + wrap(g.to_yaw - g.from_yaw) * t; if g.t >= 1.0 { g.moving = false; } self.feet[k] = g; } }
        if !self.feet[0].moving && !self.feet[1].moving && !steer {
            let gap = across(1, self.feet[1].at, self.feet[0].at); let side = dot(self.drift, s);
            let need = |k: usize| { let g = &self.feet[k]; let d = sub(ideal(k, 0.0), g.at);
                // Moving sideways, the leading foot goes first, and the other one only follows once there is room.
                let turn_ = if side.abs() < 0.12 { 0.0 } else if side * sg[k] > 0.0 { 0.15 } else if gap < 2.4 * width { -0.5 } else { 0.0 };
                size(d) / ((0.19 - 0.05 * speed.min(1.0) + 0.12 * speed.min(1.4)) * c.length.max(30.0) / 100.0).max(0.06) + wrap(self.yaw + sg[k] * out - g.yaw).abs() / 38.0 + if gap < 0.7 * least { 1.0 } else { 0.0 } + turn_ };
            let k = if need(0) > need(1) { 0 } else { 1 }; let much = need(k); if much > 1.0 || self.rest > 0.8 && much > 0.7 { let g = self.feet[k]; let other = self.feet[1 - k].at; let guess = land(k, 0.3, other); let d = size(sub(guess, g.at)); if d > 1.2 { for j in 0..2 { self.feet[j].at = ideal(j, 0.0); self.feet[j].moving = false; } } else {
                // A long step takes longer than a small one.
                let long = (0.26 + 0.14 * d.min(0.8)) * (1.0 - 0.18 * speed) / (c.speed / 100.0).max(0.3); self.feet[k] = Foot { at: g.at, yaw: g.yaw, from: g.at, from_yaw: g.yaw, to: land(k, long, other), to_yaw: self.yaw + sg[k] * out, t: 0.0, moving: true, long, far: d, gap: across(k, g.at, other).min(least) }; if d > 0.17 && speed > 0.25 { self.steps += 1; self.far += size(sub(ground, self.floor)).min(1.0); self.floor = ground; } } }
        }
        if size(sub(ground, self.floor)) > 2.0 { self.floor = ground; }
        // Sole height: the ankle sits a little above the floor.
        let sole = 0.045 * h; let up = 0.075 * c.lift / 100.0; let mut feet = [[0.0; 3]; 2]; let mut toes = [f; 2]; let mut soles = [UP; 2]; let mut pole = [f; 2]; let apart = if c.adv && c.hips { c.knees / 100.0 * k * (drop / (0.3 * h)).clamp(0.0, 1.0) * 1.2 } else { 0.0 } + 0.35 * (drop / (0.3 * h)).clamp(0.0, 1.0) + own_k(|o| o.knees) * 2.0;
        for k in 0..2 { let sg = [-1.0, 1.0][k]; let g = &self.feet[k]; let l = if g.moving { (g.t.clamp(0.0, 1.0) * std::f64::consts::PI).sin() } else { 0.0 }; feet[k] = add(at(g.at, UP, sole + l * up), mul(f, own_k(|o| o.feet))); let big = (0.3 + g.far / 0.4).min(1.0); let l = l * big; let roll = (g.t.clamp(0.0, 1.0) * std::f64::consts::PI).cos(); let tip = l * if roll > 0.0 { 0.45 } else { 0.25 } * roll; let d = dir(g.yaw); toes[k] = at(d, UP, -tip); soles[k] = at(UP, d, tip); pole[k] = unit(add(d, mul(s, sg * apart)), f); }
        // Walking with the stick happens on the spot, because the world moves instead.
        self.gait += ((steer && !i.air) as u8 as f64 - self.gait) * ease(dt, 8.0);
        if self.gait > 0.01 {
            let plain = style("natural"); let mut w = plain; if c.adv && c.walk { let t = style(&c.walk_style); let k = c.walk_k / 100.0; for j in 0..7 { w[j] += (t[j] - plain[j]) * k.max(0.0) * 1.25; } } let run = c.adv && c.walk && c.run && ride > 3.0;
            let cad = (0.75 + 0.28 * ride.min(5.0)) * w[6] * c.speed / 100.0; self.phase = (self.phase + dt * cad) % 1.0; let reach = (ride / (4.0 * cad)).min(if run { 0.42 } else { 0.32 } * h / 1.7) * w[0] * c.length / 100.0;
            let d = unit(add(mul(s, v[0]), mul(f, v[2])), f); let bob = (self.phase * 4.0 * std::f64::consts::PI).cos() * w[4] * if run { 1.6 } else { 1.0 };
            hip = at(at(hip, UP, bob * self.gait), s, (self.phase * 2.0 * std::f64::consts::PI).sin() * w[5] * self.gait);
            for k in 0..2 { let t = (self.phase + k as f64 * 0.5) % 1.0; let (x, l) = if t < 0.5 { (1.0 - 4.0 * t, 0.0) } else { let u = (t - 0.5) * 2.0; (-1.0 + 2.0 * soft(u), (u * std::f64::consts::PI).sin()) };
                let g = at(at(ground, s, [-1.0, 1.0][k] * width * w[2]), d, x * reach); let high = l * (0.085 * w[1] * c.lift / 100.0 + if run { 0.14 } else { 0.0 }); let yaw = dir(self.yaw + [-1.0, 1.0][k] * (out + w[3])); let tip = if t >= 0.5 { 0.42 - 0.57 * soft((t - 0.5) * 2.0) } else { 0.42 * soft((t - 0.34) / 0.16) - 0.15 * (1.0 - soft(t / 0.1)) };
                feet[k] = mix(feet[k], at(g, UP, sole + high), self.gait); toes[k] = mix(toes[k], at(yaw, UP, -tip), self.gait); soles[k] = mix(soles[k], at(UP, yaw, tip), self.gait); }
            if !steer { for k in 0..2 { if !self.feet[k].moving { self.feet[k].at = mix(self.feet[k].at, ideal(k, 0.0), 0.3); } } }
        } else { self.phase = 0.0; }
        Plan { hip, up: unit(sub(n, hip), UP), front: f, feet, pole, toes, sole: soles }
    }
    /// The things that make it look alive, and the moves.
    fn extras(&mut self, dt: f64, h: f64, c: &Cfg, i: &In, base: Kind, p: &mut Plan, side: V) {
        if !c.adv { self.act = None; return; } let tau = 2.0 * std::f64::consts::PI; let f = p.front;
        // Jumping: legs tuck in the air and give way on landing.
        let j = c.jump_k / 100.0; let up = c.jump && i.air && base == Stand; self.fly += (up as u8 as f64 - self.fly) * ease(dt, 9.0); if self.flew && !up { self.dip = 1.0; } self.flew = up; self.dip = (self.dip - dt / 0.35).max(0.0);
        if self.fly > 0.01 { for k in 0..2 { p.feet[k] = add(p.feet[k], add(mul(UP, self.fly * j * (0.13 + 0.05 * k as f64) * h), mul(f, -0.05 * h * self.fly * j))); p.toes[k] = at(p.toes[k], UP, -0.5 * self.fly * j); p.sole[k] = at(p.sole[k], f, 0.5 * self.fly * j); } }
        if self.dip > 0.0 && c.jump { p.hip[1] -= (self.dip * std::f64::consts::PI).sin() * 0.07 * h * j; }
        // Breathing, and shifting weight now and then.
        if c.idle { let k = c.idle_k / 50.0 * (1.0 - self.gait); p.hip = add(p.hip, add(mul(UP, (self.time * tau * 0.23).sin() * 0.003 * k), mul(side, if base == Stand { ((self.time * tau * 0.07).sin() + 0.5 * (self.time * tau * 0.031 + 1.0).sin()) * 0.009 * k } else { 0.0 })));
            if base == Chair { if c.sit_idle == "bounce" { let l = (self.time * tau * 3.6).sin().max(-0.4) + 0.4; p.feet[1] = at(p.feet[1], UP, l * 0.018 * k.max(0.3)); p.toes[1] = at(p.toes[1], UP, -0.35); p.sole[1] = at(p.sole[1], f, 0.35); } else if c.sit_idle == "swing" { for q in 0..2 { p.feet[q] = at(at(p.feet[q], f, (self.time * tau * 0.55 + q as f64 * 3.0).sin() * 0.07), UP, 0.05); } } } }
        // Dancing: the head's own bounce says when, the hips and a heel answer.
        let y = self.last[1]; self.low += (y - self.low) * ease(dt, 2.0); let hp = y - self.low; self.beat += (hp.abs() - self.beat) * ease(dt, 1.5); let under = hp < -0.004; if under && !self.was_low { self.side = -self.side; self.tap = 1.0; } self.was_low = if hp > 0.002 { false } else { self.was_low || under }; self.tap = (self.tap - dt / 0.32).max(0.0);
        let on = c.dance && base == Stand && self.gait < 0.2 && self.beat > 0.006 && size(flat(self.drift)) < 0.45; let much = if on { (self.beat * 5.0).min(0.075) * c.dance_k / 60.0 } else { 0.0 }; self.sway += (self.side * much - self.sway) * ease(dt, 9.0);
        if self.sway.abs() > 0.0005 { p.hip = at(p.hip, side, self.sway); if on { let k = if self.side > 0.0 { 0 } else { 1 }; let l = (self.tap * std::f64::consts::PI).sin() * 0.045; p.feet[k] = at(p.feet[k], UP, l); p.toes[k] = at(p.toes[k], UP, -l * 9.0); p.sole[k] = at(p.sole[k], f, l * 9.0); } }
        // A foot that follows the hand while a gesture is held.
        for k in 0..2 { let on = c.leg && c.leg_g[k] > 0 && i.gest[k] == c.leg_g[k]; match (on, i.hands[k]) { (true, Some((w, _))) => { let (from, foot) = *self.grab[k].get_or_insert((w, p.feet[k])); p.feet[k] = at(foot, sub(w, from), c.leg_k / 50.0 * 1.4); p.feet[k][1] = p.feet[k][1].max(0.045 * h); } _ => self.grab[k] = None } }
        // Moves, on a gesture that has just been made.
        if c.moves { for k in 0..2 { if i.gest[k] != self.held[k] && i.gest[k] > 0 { if let Some(m) = c.play.iter().position(|m| m.0 == i.gest[k] && m.1 as usize == k) { self.play(m, k); } } } } self.held = i.gest;
        if let Some(mut a) = self.act { a.t += dt / LONG[a.id]; if a.t >= 1.0 { self.act = None; } else {
            self.act = Some(a); let e = (a.t * std::f64::consts::PI).sin(); let w = soft((a.t * 5.0).min((1.0 - a.t) * 5.0)); let k = a.side; let m = c.moves_k / 100.0; let sg = [-1.0, 1.0][k];
            match a.id {
                0 => { p.feet[k] = add(p.feet[k], add(mul(f, 0.30 * h * e * m), mul(UP, 0.20 * h * e * m))); p.toes[k] = at(p.toes[k], UP, 0.5 * e); p.sole[k] = at(p.sole[k], f, -0.5 * e); }
                1 => { p.feet[k] = add(p.feet[k], add(mul(f, 0.36 * h * e * m), mul(UP, 0.50 * h * e * m))); p.hip = at(p.hip, f, 0.03 * h * e); p.toes[k] = at(p.toes[k], UP, 1.2 * e); p.sole[k] = at(p.sole[k], f, -1.2 * e); }
                2 => { let r = (a.t * 360.0).to_radians(); let (sn, cs) = r.sin_cos(); let mid = flat(p.hip); let spin = |v: V| [v[0] * cs + v[2] * sn, v[1], v[2] * cs - v[0] * sn]; p.front = spin(p.front); for j in 0..2 { let d = sub(p.feet[j], mid); p.feet[j] = add(add(mid, spin(d)), mul(UP, 0.08 * h * e * m)); p.toes[j] = spin(p.toes[j]); p.sole[j] = spin(p.sole[j]); p.pole[j] = spin(p.pole[j]); } }
                3 => { let l = if a.t < 0.55 { soft(a.t / 0.55) } else { 1.0 - ((a.t - 0.55) / 0.16).min(1.0) }; p.feet[k] = add(p.feet[k], add(mul(UP, 0.17 * h * l * m), mul(f, 0.05 * h * l))); }
                4 => { p.feet[k] = mix(p.feet[k], add(at(p.feet[1 - k], side, -sg * 0.05 * h), mul(f, 0.07 * h)), w * m); }
                _ => {}
            }
        } }
    }
    /// Locking with a gesture held for a moment.
    fn gestures(&mut self, dt: f64, i: &In, c: &Cfg) { for k in 0..2 { let on = c.adv && c.lock_g[k] > 0 && i.gest[k] == c.lock_g[k]; if !on { self.hold[k] = 0.0; self.lock_ready[k] = true; continue; } self.hold[k] += dt; if self.hold[k] > 0.7 && self.lock_ready[k] { self.lock_ready[k] = false; self.lock(); } } }
}
/// Sitting, kneeling and lying. The hips hang from the neck, the legs follow.
fn seated(kind: Kind, h: f64, n: V, q: Q, yaw: f64, c: &Cfg, own: Option<&Own>, fours: f64, lay: (f64, V, Option<f64>), abed: bool) -> Plan {
    let (f, s) = (dir(yaw), dir(yaw + 90.0)); let spine = 0.368 * h; let floor = 0.045 * h; let sg = [-1.0, 1.0]; let o = own.cloned().unwrap_or_default(); let (ou, of, oe, oa, ok) = (o.up / 100.0, o.fwd / 100.0, o.feet / 100.0, o.apart / 200.0, o.knees / 50.0);
    let mut p = if kind.lies() {
        let (roll, a, low) = lay; let u = turn(q, UP); let (sn, cs) = roll.to_radians().sin_cos(); let (back, belly, aside) = (cs.max(0.0).powi(2), cs.min(0.0).powi(2), sn * sn);
        // Propped up on an arm, only the back slopes up: the hips and legs stay on the floor or the bed. How far shows in the head and in the lower hand.
        let flat_ = (n[1] - 0.03).max(0.09 * h); let sit = soft((u[1] - 0.08) / 0.4) * 0.9; let held = belly * soft((u[1] + 0.25) / 0.3) + (1.0 - belly) * soft(u[1] / 0.3); let arm = low.map(|y| ((n[1] - y - 0.12) / spine).clamp(0.0, 0.9) * held).unwrap_or(0.0); let slope = sit.max(arm);
        let y = (n[1] - 0.03 - spine * slope).clamp(0.09 * h, flat_); let d = (n[1] - y).min(0.95 * spine); let mut hip = at(n, a, (spine * spine - d * d).sqrt()); hip[1] = y;
        // Which way the belly points, all the way around.
        let up = unit(sub(n, hip), mul(a, -1.0)); let top = unit(sub(UP, mul(up, up[1])), a); let front = add(mul(top, cs), mul(cross(top, up), sn)); let right = cross(up, front); let bent = c.bed == "bent"; let upper = if sn > 0.0 { 1 } else { 0 };
        // On a side the knees are bent, and the upper leg lies a bit further in front.
        let on = |b: V, f: V, s: V| add(add(mul(b, back), mul(f, belly)), mul(s, aside));
        let feet = |k: usize| { let j = at(hip, right, sg[k] * (0.055 * h * (1.0 - 0.35 * aside) + oa)); let level = |mut x: V| { x[1] = hip[1] - 0.05 * h; x }; let long = at(j, a, 0.475 * h); let (l, w) = if k == upper { (0.33, 0.06) } else { (0.385, -0.02) }; on(level(if bent { at(j, a, 0.27 * h) } else { long }), level(long), at(at(j, a, l * h), front, w * h)) };
        let toes = on(if bent { a } else { at(UP, a, 0.5) }, at(a, UP, -0.4), at(front, a, 0.6)); let sole = on(if bent { UP } else { at(up, UP, 0.5) }, at(UP, up, 0.4), at(up, front, 0.6));
        Plan { hip, up, front, feet: [feet(0), feet(1)], pole: [add(front, mul(right, -0.12 - ok)), add(front, mul(right, 0.12 + ok))], toes: [toes; 2], sole: [sole; 2] }
    } else {
        // Against the headboard the hips stay on the bed, however far somebody leans back.
        let tilt = match kind { Lounge if abed => (1.0 - ((n[1] - 0.09 * h) / spine).clamp(0.3, 0.998).powi(2)).sqrt(), Lounge => 0.75, Chair => 0.03, _ => 0.05 }; let down = (1.0f64 - tilt * tilt).sqrt(); let mut hip = add(n, add(mul(UP, -spine * down), mul(f, if kind == Lounge { spine * tilt } else { -spine * tilt }))); hip[1] = hip[1].max(0.085 * h);
        // On hands and knees the back lies flat and the hips stay above the knees.
        if kind == Kneel && fours > 0.01 { let y = (0.285 * h).min(n[1] + 0.05 * h); let d = n[1] - y; let mut x = at(n, f, -(spine * spine - d * d).max(0.0).sqrt()); x[1] = y; hip = mix(hip, x, fours); }
        let up = unit(sub(n, hip), UP);
        let front = unit(sub(f, mul(up, dot(f, up))), f); let on = |k: usize, fw: f64, sd: f64, y: f64| { let mut x = add(hip, add(mul(f, fw * h), mul(s, sg[k] * (sd * h + oa)))); x[1] = y; x }; let mut toes = [f; 2]; let mut sole = [UP; 2]; let mut pole = [unit(add(add(UP, f), mul(s, -0.12 - ok)), UP), unit(add(add(UP, f), mul(s, 0.12 + ok)), UP)];
        let seat = (hip[1] - 0.245 * h).max(floor);
        let mut feet = match kind {
            Chair => match c.chair.as_str() { "out" => { toes = [at(f, UP, 0.5); 2]; sole = [at(UP, f, -0.5); 2]; [on(0, 0.43, 0.05, seat), on(1, 0.43, 0.05, seat)] } "under" => { toes = [at(f, UP, -0.6); 2]; sole = [at(UP, f, 0.6); 2]; [on(0, 0.13, 0.05, seat), on(1, 0.13, 0.05, seat)] } "crossed" => [on(0, 0.26, 0.03, seat), { toes[1] = at(f, UP, -0.2); pole[1] = unit(add(UP, mul(s, -0.05)), UP); on(1, 0.37, -0.10, seat + 0.17 * h) }], _ => { for k in 0..2 { pole[k] = unit(add(add(UP, f), mul(s, sg[k] * (0.42 + ok))), UP); toes[k] = at(f, s, sg[k] * 0.24); } [on(0, 0.255, 0.12, seat), on(1, 0.29, 0.112, seat)] } },
            Cross => { for k in 0..2 { pole[k] = unit(add(add(mul(s, sg[k]), mul(f, 0.45)), mul(UP, 0.12)), f); toes[k] = add(mul(s, -sg[k]), mul(f, 0.3)); sole[k] = add(UP, mul(s, sg[k] * 0.6)); } [on(0, 0.15, -0.07, floor), on(1, 0.19, -0.07, floor)] }
            Kneel => { let high = ((hip[1] / h - 0.12) / 0.15).clamp(0.0, 1.0); for k in 0..2 { pole[k] = unit(add(f, mul(s, sg[k] * (0.12 + ok))), f); toes[k] = add(mul(f, -1.0), mul(UP, -0.35)); sole[k] = add(mul(UP, -0.35), f); } let b = (-0.03 - 0.19 * high) * (1.0 - fours) - 0.235 * fours; [on(0, b, 0.05, 0.03 * h), on(1, b, 0.05, 0.03 * h)] }
            _ => { toes = [at(f, UP, 0.7); 2]; sole = [at(UP, f, -0.7); 2]; let y = (hip[1] - 0.12 * h).max(floor); [on(0, 0.42, 0.06, y), on(1, 0.40, 0.06, y)] }
        }; for x in &mut feet { x[1] = x[1].max(0.03 * h); } if kind == Cross { for x in &mut feet { x[1] = x[1].max(0.055 * h); } } Plan { hip, up, front, feet, pole, toes, sole }
    };
    let ff = if kind.lies() { mul(p.up, -1.0) } else { f }; p.hip = add(p.hip, add(mul(UP, ou), mul(ff, of))); for x in &mut p.feet { *x = at(*x, ff, oe); } p
}
#[cfg(test)]
mod tests { use super::*;
    fn close(a: V, b: V) -> bool { size(sub(a, b)) < 1e-6 }
    fn hold(b: &mut Body, c: &Cfg, pos: V, e: V, secs: f64, pick: Kind) { let i = In { dt: 1.0 / 60.0, head: Some((pos, euler(e))), ..Default::default() }; for _ in 0..(secs * 60.0) as usize { b.step(&i, c, pick); } }
    #[test] fn turns() { for e in [[0.0, 0.0, 0.0], [20.0, 130.0, -40.0], [-70.0, -10.0, 170.0]] { let q = euler(e); let b = euler(degrees(q)); assert!(close(turn(q, [0.3, 1.0, 2.0]), turn(b, [0.3, 1.0, 2.0]))); let s = stand(turn(q, UP), turn(q, [0.0, 0.0, 1.0])); assert!(close(turn(q, [0.3, 1.0, 2.0]), turn(s, [0.3, 1.0, 2.0]))); } assert!(turn(euler([30.0, 0.0, 0.0]), [0.0, 0.0, 1.0])[1] < 0.0); assert!(close(turn(euler([0.0, 90.0, 0.0]), [0.0, 0.0, 1.0]), [1.0, 0.0, 0.0])); }
    /// How the legs behave while somebody moves like `at` says: smallest gap between the feet sideways (cm), share of time they nearly touch, fastest foot (m/s), hardest foot jolt (m/s2), lowest knee (cm), steps.
    fn study(secs: f64, at: impl Fn(f64) -> (V, V)) -> [f64; 6] {
        let c = Cfg { height: 170.0, ..Default::default() }; let mut b = Body::default(); let dt = 1.0 / 60.0; let (p, e) = at(0.0); hold(&mut b, &c, p, e, 1.0, Stand); let (mut gap, mut near, mut fast, mut jolt, mut knee) = (9.0f64, 0.0, 0.0f64, 0.0f64, 9.0f64); let mut was = b.at; let mut v = [[0.0; 3]; 2]; let n = (secs / dt) as usize; let s0 = b.steps;
        for k in 0..n { let (p, e) = at(k as f64 * dt); b.step(&In { dt, head: Some((p, euler(e))), ..Default::default() }, &c, Stand); let side = dir(b.yaw + 90.0); let g = dot(sub(b.at[FOOT + 1], b.at[FOOT]), side); gap = gap.min(g); if g < 0.12 { near += 1.0 / n as f64; } for f in 0..2 { let w = mul(sub(b.at[FOOT + f], was[FOOT + f]), 1.0 / dt); fast = fast.max(size(w)); jolt = jolt.max(size(sub(w, v[f])) / dt); v[f] = w; knee = knee.min(b.at[KNEE + f][1]); } was = b.at; }
        [gap * 100.0, near * 100.0, fast, jolt, knee * 100.0, (b.steps - s0) as f64]
    }
    #[test] fn feet_stay_apart() {
        let w = |t: f64, hz: f64| (t * hz * 2.0 * std::f64::consts::PI).sin(); let up = 1.59; let show = |n: &str, r: [f64; 6]| { println!("{n:<16} gap {:6.1} cm  near {:5.1}%  fastest {:5.2} m/s  jolt {:6.0}  knee {:5.1} cm  steps {}", r[0], r[1], r[2], r[3], r[4], r[5]); r };
        // Shifting weight is not a step.
        for a in [0.06, 0.12, 0.2] { let r = show("sway", study(20.0, |t| ([a * w(t, 0.4), up, 0.0], [0.0; 3]))); assert_eq!(r[5], 0.0); assert!(r[0] > 18.0); }
        for (n, r, most) in [("fast sway", study(20.0, |t| ([0.25 * w(t, 0.7), up, 0.0], [0.0; 3])), 3.0), ("side walk", study(4.0, |t| ([0.6 * t, up, 0.0], [0.0; 3])), 3.5), ("forward walk", study(6.0, |t| ([0.0, up, t], [0.0; 3])), 5.5), ("turning", study(20.0, |t| ([0.0, up, 0.0], [0.0, 70.0 * w(t, 0.2), 0.0])), 2.0), ("squats", study(20.0, |t| ([0.05 * w(t, 0.3), up - 0.4 * w(t, 0.25).max(0.0), 0.0], [0.0; 3])), 2.0)] { show(n, r); assert!(r[0] > 12.0, "{n} {r:?}"); assert!(r[2] < most, "{n} {r:?}"); }
        let r = show("sit on floor", study(8.0, |t| ([0.0, up - (up - 0.72) * soft(t / 1.5), 0.0], [0.0; 3]))); assert!(r[4] > 14.0);
    }
    #[test] fn leaning_on_arms() {
        let c = Cfg { height: 170.0, ..Default::default() }; let go = |b: &mut Body, y: f64, e: V, hand: [V; 2], secs: f64| { let i = In { dt: 1.0 / 60.0, head: Some(([0.0, y, 0.0], euler(e))), hands: hand.map(|h| Some((h, euler([0.0; 3])))), ..Default::default() }; for _ in 0..(secs * 60.0) as usize { b.step(&i, &c, Stand); } };
        // Hands and knees: hips over the knees, back about flat, shins on the floor.
        let mut b = Body::default(); go(&mut b, 1.59, [0.0; 3], [[-0.3, 0.8, 0.0], [0.3, 0.8, 0.0]], 0.5); go(&mut b, 0.7, [50.0, 0.0, 0.0], [[-0.2, 0.05, 0.0], [0.2, 0.05, 0.0]], 3.0); assert_eq!(b.kind, Kneel); println!("fours {:?}", b.at); assert!((0.38..0.6).contains(&b.at[HIP][1]) && b.at[HIP][2] < -0.35, "{:?}", b.at); assert!(b.at[KNEE][1] < 0.15 && (b.at[KNEE][2] - b.at[HIP][2]).abs() < 0.2 && b.at[FOOT][2] < b.at[KNEE][2] - 0.2, "{:?}", b.at);
        // On one side, up on an elbow: the hips and feet lie on the floor instead of floating.
        for (e, k) in [([0.0, 0.0, 65.0], [-0.2, 0.05, 0.1]), ([-62.0, 0.0, 0.0], [-0.2, 0.05, 0.1])] { let mut b = Body::default(); go(&mut b, 0.55, e, [k, [0.2, 0.3, 0.2]], 3.0); assert!(b.kind.lies(), "{:?}", b.kind); println!("{:?} {:?}", b.kind, b.at); assert!(b.at[HIP][1] < 0.25 && b.at[FOOT][1] < 0.25 && b.at[FOOT + 1][1] < 0.25, "{:?}", b.at); }
        // Flat in a real bed it still lies as high as the bed.
        let mut b = Body::default(); go(&mut b, 0.7, [-90.0, 0.0, 0.0], [[-0.3, 0.62, 0.2], [0.3, 0.62, 0.2]], 3.0); assert_eq!(b.kind, Back); assert!(b.at[HIP][1] > 0.55, "{:?}", b.at);
    }
    /// Lying down, on an elbow, and rolling over, the way it looked in two recordings.
    #[test] fn lying_on_a_side() {
        let c = Cfg { height: 170.0, ..Default::default() }; let head = |up: V, front: V| stand(up, front);
        let go = |b: &mut Body, y: f64, q: Q, hand: Option<[V; 2]>, secs: f64| { let mut fast = 0.0f64; let i = In { dt: 1.0 / 60.0, head: Some((sub([0.0, y, 0.0], turn(q, [0.0, -0.05, -0.09])), q)), hands: match hand { Some(x) => x.map(|p| Some((p, euler([0.0; 3])))), None => [None; 2] }, ..Default::default() }; for _ in 0..(secs * 60.0) as usize { let was = b.at; b.step(&i, &c, Stand); for k in [HIP, KNEE, KNEE + 1, FOOT, FOOT + 1] { fast = fast.max(size(sub(b.at[k], was[k])) * 60.0); } } fast };
        let start = || { let mut b = Body::default(); let q = euler([0.0; 3]); let i = In { dt: 1.0 / 60.0, head: Some(([0.0, 1.59, 0.0], q)), ..Default::default() }; for _ in 0..30 { b.step(&i, &c, Stand); } b };
        // The feet are at +z here, and `front` is where somebody on that side looks.
        let feet = [0.0, 0.0, 1.0]; let top = mul(feet, -1.0);
        for (k, sg) in [(Left, 1.0), (Right, -1.0)] {
            let front = mul(cross(UP, top), sg); let near = |x: f64, y: f64, z: f64| at(at([0.0, y, 0.0], front, x), feet, z);
            // Flat on the side: with hands, without them, and in a real bed.
            for (y, hands) in [(0.22, None), (0.22, Some([near(0.3, 0.1, 0.1), near(0.3, 0.25, 0.3)])), (0.75, Some([near(0.3, 0.65, 0.1), near(0.3, 0.8, 0.3)]))] {
                let mut b = start(); go(&mut b, y, head(top, front), hands, 3.0); assert_eq!(b.kind, k, "{y}"); let (hip, knee, foot) = (b.at[HIP], b.at[KNEE], b.at[FOOT]); println!("{k:?} {y} hip {hip:.2?} knees {:.2?} feet {:.2?}", &b.at[KNEE..KNEE + 2], &b.at[FOOT..FOOT + 2]);
                assert!((hip[1] - y).abs() < 0.1 && hip[2] > 0.5 && foot[2] > 1.0 && dot(knee, front) > 0.12, "{:?}", b.at); assert!(dot(turn(b.rot[HIP], [0.0, 0.0, 1.0]), front) > 0.9); for j in 0..2 { let l = size(sub(b.at[KNEE + j], b.at[FOOT + j])); assert!((0.36..0.46).contains(&l), "{l}"); }
            }
            // Head up on a hand or an elbow: about level, and only that hand is down.
            let low = if k == Left { [near(0.1, 0.05, -0.1), near(0.3, 0.35, 0.3)] } else { [near(0.3, 0.35, 0.3), near(0.1, 0.05, -0.1)] };
            for lean in [0.0, 0.25, 0.7, 1.2] { let mut b = start(); go(&mut b, 0.45, head(at(UP, top, lean), front), Some(low), 3.0); println!("elbow {k:?} {lean} {:?} hip {:.2?} feet {:.2?}", b.kind, b.at[HIP], &b.at[FOOT..FOOT + 2]); assert_eq!(b.kind, k, "{lean}"); assert!(b.at[HIP][1] < 0.25 && b.at[HIP][2] > 0.35 && b.at[FOOT][1] < 0.25 && b.at[FOOT][2] > 0.8, "{:?}", b.at); let l = size(sub(b.at[NECK], b.at[HIP])); assert!((0.55..0.66).contains(&l), "{l}");
                // Lifting that hand to wave doesn't make the body float.
                let was = b.at[HIP]; go(&mut b, 0.45, head(at(UP, top, lean), front), Some(low.map(|x| at(x, UP, 0.4))), 2.0); assert!(size(sub(b.at[HIP], was)) < 0.08, "{was:?} {:?}", b.at[HIP]); }
            // On the back, only the head turned: the hands are left and right of the body.
            let mut b = start(); let spread = Some([near(0.3, 0.1, 0.5), near(-0.3, 0.1, 0.5)]); go(&mut b, 0.2, head(top, UP), spread, 2.0); assert_eq!(b.kind, Back); go(&mut b, 0.2, head(top, front), spread, 3.0); assert_eq!(b.kind, Back); assert!(turn(b.rot[HIP], [0.0, 0.0, 1.0])[1] > 0.9);
            // Then really rolling over, and on to the other side. Nothing jumps, and the feet stay at the same end.
            let both = Some([near(0.3, 0.1, 0.1), near(0.3, 0.25, 0.3)]); let a = go(&mut b, 0.22, head(top, front), both, 3.0); assert_eq!(b.kind, k); let there = go(&mut b, 0.22, head(top, mul(front, -1.0)), both.map(|x| x.map(|x| [-x[0], x[1], x[2]])), 3.0); assert_eq!(b.kind, if k == Left { Right } else { Left }); println!("rolling over, fastest {a:.2} and {there:.2} m/s"); assert!(a < 2.5 && there < 2.5 && b.at[FOOT][2] > 0.9);
            // The head moves on its pillow, the legs don't swing along.
            let was = b.at[FOOT]; go(&mut b, 0.22, head(at(top, front, 0.35), mul(front, -1.0)), None, 2.0); assert!(size(sub(b.at[FOOT], was)) < 0.12, "{was:?} {:?}", b.at[FOOT]);
        }
        // Belly, on both elbows, looking ahead.
        let mut b = start(); go(&mut b, 0.42, head(UP, [0.0, 0.0, 1.0]), Some([[-0.2, 0.05, 0.25], [0.2, 0.05, 0.25]]), 3.0); assert_eq!(b.kind, Front); assert!(b.at[HIP][2] < -0.35 && b.at[HIP][1] < 0.25 && b.at[FOOT][2] < -1.0, "{:?}", b.at);
        // Sitting on the floor stays sitting, with the head tilted, one hand down or hunched over.
        for (y, up) in [(0.76, UP), (0.72, [0.5, 0.86, 0.0]), (0.66, [0.0, 0.9, 0.4])] { let mut b = start(); go(&mut b, y, head(up, [0.0, 0.0, 1.0]), Some([[-0.35, 0.05, 0.0], [0.2, 0.4, 0.3]]), 3.0); assert_eq!(b.kind, Cross, "{y}"); }
        // And a glance to the side while standing changes nothing.
        let mut b = start(); go(&mut b, 1.5, head([0.7, 0.7, 0.0], [0.0, 0.0, 1.0]), None, 2.0); assert_eq!(b.kind, Stand);
    }
    /// A bed of half a meter: noticed when lying on it, sitting up in it, and left by standing next to it.
    #[test] fn in_a_real_bed() {
        let c = Cfg { height: 170.0, bed_h: 50.0, ..Default::default() }; let up = [0.0, 0.0, 1.0]; let feed = |b: &mut Body, c: &Cfg, p: V, q: Q, hands: Option<[V; 2]>, secs: f64| { let mut fast = 0.0f64; for _ in 0..(secs * 60.0) as usize { let was = b.at; b.step(&In { dt: 1.0 / 60.0, head: Some((sub(p, turn(q, [0.0, -0.05, -0.09])), q)), hands: hands.map(|x| x.map(|p| Some((p, euler([0.0; 3]))))).unwrap_or([None; 2]), ..Default::default() }, c, Stand); for k in CHEST..=KNEE + 1 { fast = fast.max(size(sub(b.at[k], was[k])) * 60.0); } } fast }; let level = euler([0.0; 3]); let flat_ = stand([0.0, 0.0, -1.0], UP);
        let mut b = Body::default(); feed(&mut b, &c, [0.0, 1.54, 0.0], level, None, 1.0); assert!(!b.abed); let lie = Some([[-0.3, 0.55, 0.4], [0.3, 0.55, 0.4]]); feed(&mut b, &Cfg { bed_auto: false, ..c.clone() }, [0.0, 0.68, 0.0], flat_, lie, 2.0); assert!(!b.abed); let fast = feed(&mut b, &c, [0.0, 0.68, 0.0], flat_, lie, 3.0); println!("into bed, fastest {fast:.2} m/s"); assert!(b.abed && b.kind == Back, "{:?}", b.kind); for k in CHEST..=ELBOW + 1 { assert!(b.at[k][1] > 0.51, "{k} {:?}", b.at); } assert!(fast < 1.0, "{fast}");
        // Up on an elbow in bed, which is far too high for the floor.
        feed(&mut b, &c, [0.0, 0.95, 0.0], stand([-0.25, 0.97, 0.0], up), Some([[-0.1, 0.55, 0.1], [0.2, 0.85, 0.3]]), 3.0); assert_eq!(b.kind, Left); assert!((0.6..0.75).contains(&b.at[HIP][1]) && b.at[FOOT][1] < 0.72, "{:?}", b.at);
        // Sitting up: legs along the bed, hips on it.
        feed(&mut b, &c, [0.0, 1.2, 0.0], level, None, 3.0); assert_eq!(b.kind, Lounge); assert!((0.6..0.72).contains(&b.at[HIP][1]) && b.at[FOOT][2] > b.at[HIP][2] + 0.6 && b.at[FOOT][1] < 0.65, "{:?}", b.at); let l = size(sub(b.at[NECK], b.at[HIP])); assert!((0.55..0.66).contains(&l), "{l}");
        let mut x = b; feed(&mut x, &Cfg { bed_sit: "cross".into(), ..c.clone() }, [0.0, 1.2, 0.0], level, None, 3.0); assert_eq!(x.kind, Cross); assert!(x.at[KNEE][1] > 0.55);
        // Standing next to it.
        feed(&mut x, &c, [0.8, 1.54, 0.0], level, None, 2.0); assert!(!x.abed && x.kind == Stand); assert!(x.at[FOOT][1] < 0.12 && x.at[HIP][1] > 0.8, "{:?}", x.at);
        // On the floor beside the bed is not in bed, and neither is a chair.
        feed(&mut x, &c, [0.8, 0.2, 0.0], flat_, None, 3.0); assert!(!x.abed && x.kind == Back && x.at[HIP][1] < 0.25); feed(&mut x, &c, [0.8, 1.54, 0.0], level, None, 1.0); feed(&mut x, &c, [0.8, 1.2, 0.0], level, None, 3.0); assert!(!x.abed && x.kind == Chair);
        // By hand it stays the way somebody wants it, until they get up.
        let mut b = Body::default(); feed(&mut b, &c, [0.0, 1.54, 0.0], level, None, 0.5); b.sleep(true); feed(&mut b, &c, [0.0, 1.54, 0.0], level, None, 4.0); assert!(b.abed); feed(&mut b, &c, [0.0, 0.68, 0.0], flat_, None, 1.0); b.sleep(false); feed(&mut b, &c, [0.0, 0.68, 0.0], flat_, None, 3.0); assert!(!b.abed);
        // Two taps with both hands, not one, and not two slow ones.
        let t = Cfg { bed_tap: true, ..c.clone() }; let hands = |y: f64| Some([[-0.2, y, 0.3], [0.2, y, 0.3]]); let tap = |b: &mut Body, gap: f64| { feed(b, &t, [0.0, 1.3, 0.0], level, hands(0.52), 0.1); feed(b, &t, [0.0, 1.3, 0.0], level, hands(0.7), gap); };
        let mut b = Body::default(); feed(&mut b, &t, [0.0, 1.3, 0.0], level, hands(0.9), 1.0); tap(&mut b, 1.5); assert!(!b.abed); tap(&mut b, 0.2); assert!(!b.abed); tap(&mut b, 1.5); assert!(b.abed); tap(&mut b, 0.2); tap(&mut b, 0.2); assert!(!b.abed);
        // Without a bed height nothing of this happens.
        let mut b = Body::default(); let n = Cfg { height: 170.0, ..Default::default() }; b.sleep(true); feed(&mut b, &n, [0.0, 0.68, 0.0], flat_, None, 2.0); assert!(!b.abed);
    }
    #[test] fn bed_set_too_high() {
        // From a clip: the height was set at 93 cm with the controller in the hand, the bed is about 35 cm high.
        let c = Cfg { height: 169.0, bed_h: 93.0, bed_sit: "cross".into(), ..Default::default() }; let feed = |b: &mut Body, p: V, q: Q, secs: f64| { let (mut kinds, mut last) = (0, b.kind); for _ in 0..(secs * 60.0) as usize { b.step(&In { dt: 1.0 / 60.0, head: Some((sub(p, turn(q, [0.0, -0.05, -0.09])), q)), ..Default::default() }, &c, Stand); if b.kind != last { kinds += 1; last = b.kind; } } kinds }; let level = euler([0.0; 3]); let side = |s: f64| stand([-s, 0.0, 0.0], [0.0, 0.0, 1.0]);
        for (s, k) in [(1.0, Left), (-1.0, Right)] {
            let mut b = Body::default(); feed(&mut b, [0.0, 1.53, 0.0], level, 1.0); feed(&mut b, [0.0, 1.12, -0.3], level, 2.0); assert_eq!(b.kind, Chair);
            // Slouching and wobbling there is still the same pose.
            let mut flips = 0; for j in 0..12 { flips += feed(&mut b, [0.0, if j % 2 == 0 { 0.99 } else { 0.91 }, -0.3], level, 1.0); } assert_eq!((flips, b.kind), (0, Chair));
            // Lying down on a side, first propped up on a pillow or an elbow.
            feed(&mut b, [0.0, 0.98, -0.3], side(s), 1.0); assert_eq!(b.kind, k, "{:?}", b.at); feed(&mut b, [0.0, 0.5, -0.3], side(s), 2.5); assert_eq!(b.kind, k); assert!(b.abed && (0.3..0.45).contains(&b.ground), "{} {}", b.abed, b.ground); assert!((0.35..0.6).contains(&b.at[HIP][1]) && size(flat(sub(b.at[HIP], b.at[NECK]))) > 0.5, "{:?}", b.at);
            feed(&mut b, [0.0, 1.12, -0.3], level, 2.5); assert!(b.abed && b.kind == Cross && (0.38..0.6).contains(&b.at[HIP][1]), "{:?} {:?}", b.kind, b.at); feed(&mut b, [0.6, 1.53, 0.0], level, 2.0); assert!(!b.abed && b.kind == Stand && b.at[HIP][1] > 0.8);
        }
        // Pressed "In bed" while sitting on it.
        let mut b = Body::default(); feed(&mut b, [0.0, 1.12, 0.0], level, 1.0); b.sleep(true); feed(&mut b, [0.0, 1.12, 0.0], level, 3.0); assert!(b.abed && (0.38..0.75).contains(&b.at[HIP][1]) && size(sub(b.at[NECK], b.at[HIP])) > 0.5, "{} {:?}", b.ground, b.at);
        // Looking down or tilting the head a bit on a chair is not lying down.
        let mut b = Body::default(); feed(&mut b, [0.0, 1.53, 0.0], level, 1.0); feed(&mut b, [0.0, 1.12, -0.3], level, 2.0); for q in [euler([0.0, 0.0, 45.0]), euler([60.0, 0.0, 0.0]), euler([-15.0, 0.0, -45.0])] { feed(&mut b, [0.0, 1.08, -0.3], q, 2.0); assert_eq!(b.kind, Chair); }
    }
    #[test] fn stays_on_its_side_with_the_head_up() {
        // From a clip: lying on a side with the head propped up on a hand, it kept jumping to sitting and back.
        for bed_h in [97.0, 33.0, 0.0] { let c = Cfg { height: 169.0, bed_h, ..Default::default() }; for (sg, k) in [(1.0, Left), (-1.0, Right)] { for y in [0.55f64, 0.65, 0.75, 0.85] {
            let mut b = Body::default(); let now = std::cell::Cell::new((1.53, 0.0)); let feed = |b: &mut Body, y: f64, deg: f64, secs: f64| { let (y0, d0) = now.get(); now.set((y, deg)); let (mut odd, mut fast) = (0, 0.0f64); for j in 0..(secs * 60.0) as usize { let t = soft(j as f64 / 24.0); let (y, deg) = (y0 + (y - y0) * t, d0 + (deg - d0) * t); let (sn, cs) = f64::to_radians(deg).sin_cos(); let q = stand([-sg * sn, cs, 0.0], [0.0, 0.0, 1.0]); let was = b.at; b.step(&In { dt: 1.0 / 60.0, head: Some((sub([0.0, y, 0.0], turn(q, [0.0, -0.05, -0.09])), q)), ..Default::default() }, &c, Stand); if b.kind != k { odd += 1; } fast = fast.max(size(sub(b.at[FOOT], was[FOOT])) * 60.0); } (odd, fast) };
            feed(&mut b, 1.53, 0.0, 1.0); feed(&mut b, y.min(0.7), 66.0, 3.0); assert_eq!(b.kind, k, "{bed_h} {y}"); assert!(b.abed == (bed_h > 0.0 && y > 0.6) || bed_h > 0.0 && y < 0.6, "{bed_h} {y} {}", b.abed); let mut all = (0, 0.0f64); for deg in [70.0, 55.0, 48.0, 40.0, 52.0, 35.0, 45.0, 60.0] { let x = feed(&mut b, y, deg, 1.5); all = (all.0 + x.0, all.1.max(x.1)); }
            println!("bed {bed_h} {k:?} head {y}: {} frames sitting, feet up to {:.1} m/s", all.0, all.1); assert_eq!(all.0, 0); assert!(all.1 < 3.0);
            // Really sitting up still counts.
            feed(&mut b, 1.05, 3.0, 2.0); assert!(!b.kind.lies(), "{:?}", b.kind);
        } } }
    }
    #[test] fn stick_leaves_lying_legs_alone() {
        // From a clip: the stick, or VRChat reporting speed, made somebody lying on a side stand up and lie down again.
        let mut c = Cfg { height: 169.0, bed_h: 83.0, stick: true, ..Default::default() }; let q = |deg: f64| { let (sn, cs) = f64::to_radians(deg).sin_cos(); stand([-sn, cs, 0.0], [0.0, 0.0, 1.0]) };
        for bed_auto in [true, false] { c.bed_auto = bed_auto; let mut b = Body::default(); let run = |b: &mut Body, c: &Cfg, p: V, deg: f64, vel: V, secs: f64| { let (mut most, mut odd) = (0.0f64, 0); let from = [b.at[FOOT], b.at[FOOT + 1], b.at[HIP]]; for j in 0..(secs * 60.0) as usize { let w = (j as f64 * 0.05).sin(); b.step(&In { dt: 1.0 / 60.0, head: Some((add(p, [0.03 * w, 0.02 * w, 0.0]), q(deg + 8.0 * w))), vel: if j / 20 % 2 == 0 { vel } else { [0.0; 3] }, ..Default::default() }, c, Stand); if b.kind != Left { odd += 1; } for (k, f) in [FOOT, FOOT + 1, HIP].into_iter().zip(from) { most = most.max(size(sub(b.at[k], f))); } } (odd, most) };
            run(&mut b, &c, [0.0, 1.59, 0.0], 0.0, [0.0; 3], 1.0); run(&mut b, &c, [0.0, 0.52, 0.0], 60.0, [0.0; 3], 4.0); assert_eq!(b.kind, Left); let (odd, most) = run(&mut b, &c, [0.0, 0.52, 0.0], 60.0, [0.4, 0.0, 1.2], 8.0); println!("stick while lying, bed {bed_auto}: {odd} frames up, legs moved {:.1} cm", most * 100.0); assert_eq!(odd, 0); assert!(most < 0.09, "{most}"); }
        // Standing with the stick: legs still when it's off, walking when it's on.
        let legs = |stick: bool| { let c = Cfg { stick, ..Cfg::default() }; let mut b = Body::default(); let mut far = 0.0f64; for j in 0..300 { let was = b.at[FOOT]; b.step(&In { dt: 1.0 / 60.0, head: Some(([0.0, 1.59, 0.0], euler([0.0; 3]))), vel: [0.0, 0.0, 2.0], ..Default::default() }, &c, Stand); if j > 30 { far += size(sub(b.at[FOOT], was)); } } far }; assert!(legs(false) < 0.01, "{}", legs(false)); assert!(legs(true) > 1.0);
    }
    #[test] fn sits_down_steady_and_can_be_pushed() {
        let c = Cfg { height: 170.0, ..Default::default() }; let run = |b: &mut Body, c: &Cfg, p: V, e: V, hands: [Option<(V, Q)>; 2]| b.step(&In { dt: 1.0 / 60.0, head: Some((p, euler(e))), hands, ..Default::default() }, c, Stand);
        // Back and down onto a chair is noticed sooner than straight down.
        let wait = |back: f64, c: &Cfg| { let mut b = Body::default(); for _ in 0..60 { run(&mut b, c, [0.0, 1.59, 0.0], [0.0; 3], [None; 2]); } for k in 0..400 { let t = soft(k as f64 / 48.0); run(&mut b, c, [0.0, 1.59 - 0.35 * t, -back * t], [0.0; 3], [None; 2]); if b.kind == Chair { return k as f64 / 60.0; } } 9.0 };
        let (seat, crouch, off) = (wait(0.3, &c), wait(0.0, &c), wait(0.3, &Cfg { seat_k: 0.0, ..c.clone() })); println!("chair after {seat:.2} s, straight down {crouch:.2} s, off {off:.2} s"); assert!(seat < 1.3 && seat + 0.4 < crouch && seat + 0.4 < off);
        // A trembling headset shows less in the feet and hips, and a real move is not late.
        let shake = |smooth: f64| { let c = Cfg { smooth, ..c.clone() }; let mut b = Body::default(); let (mut s, mut was) = (0.0, b.at); for k in 0..600 { let w = (k as f64 * 2.1).sin() * 0.003; run(&mut b, &c, [w, 1.59, w], [0.0; 3], [None; 2]); if k > 120 { s += size(sub(b.at[HIP], was[HIP])); } was = b.at; } let from = b.at[HIP][2]; for k in 0..30 { run(&mut b, &c, [0.0, 1.59, k as f64 / 30.0 * 0.5], [0.0; 3], [None; 2]); } (s, b.at[HIP][2] - from) }; let (a, z) = (shake(0.0), shake(100.0)); println!("tremble {:.3} -> {:.3} m, move {:.3} -> {:.3} m", a.0, z.0, a.1, z.1); assert!(z.0 < 0.6 * a.0 && z.1 > a.1 - 0.03);
        // Lying on the back, a hand pushes the hips aside, and only when that is on.
        for on in [false, true] { let c = Cfg { push: on, ..c.clone() }; let mut b = Body::default(); for _ in 0..120 { run(&mut b, &c, [0.0, 0.2, 0.0], [-90.0, 0.0, 0.0], [None; 2]); } let hip = b.at[HIP]; for k in 0..40 { let x = -0.35 + k as f64 * 0.01; run(&mut b, &c, [0.0, 0.2, 0.0], [-90.0, 0.0, 0.0], [Some(([hip[0] + x, hip[1], hip[2]], euler([0.0; 3]))), None]); } let moved = size(flat(sub(b.at[HIP], hip))); println!("pushed {on}: {moved:.2} m"); assert!(if on { (0.08..0.5).contains(&moved) } else { moved < 0.03 }); }
    }
    #[test] fn poses() {
        let c = Cfg { height: 170.0, ..Default::default() }; let mut b = Body::default(); hold(&mut b, &c, [0.0, 1.59, 0.0], [0.0; 3], 1.0, Stand);
        assert_eq!(b.kind, Stand); assert!((0.82..0.95).contains(&b.at[HIP][1]), "{:?}", b.at[HIP]); assert!(b.at[FOOT][0] < -0.05 && b.at[FOOT + 1][0] > 0.05 && b.at[FOOT][1] < 0.1, "{:?}", b.at); assert!(b.at[KNEE][2] > b.at[FOOT][2] - 0.02);
        hold(&mut b, &c, [0.0, 1.25, 0.0], [0.0; 3], 2.0, Stand); assert_eq!(b.kind, Chair); assert!((0.4..0.7).contains(&b.at[HIP][1])); assert!(b.at[KNEE][2] > b.at[HIP][2] + 0.25, "{:?} {:?}", b.at[KNEE], b.at[HIP]);
        hold(&mut b, &c, [0.0, 0.85, 0.0], [0.0; 3], 2.0, Stand); assert_eq!(b.kind, Cross); assert!(b.at[KNEE + 1][0] > b.at[FOOT + 1][0] + 0.1);
        hold(&mut b, &c, [0.0, 0.2, 0.0], [-90.0, 0.0, 0.0], 2.0, Stand); assert_eq!(b.kind, Back); assert!(b.at[HIP][1] < 0.3); let away = b.at[FOOT][2] - b.at[NECK][2]; assert!(away.abs() > 1.2, "{away}"); assert!(turn(b.rot[HIP], [0.0, 0.0, 1.0])[1] > 0.9);
        hold(&mut b, &c, [0.0, 1.59, 0.0], [0.0; 3], 1.0, Stand); assert_eq!(b.kind, Stand); assert!(b.at[HIP][1] > 0.8);
        // Turned the other way, everything turns along.
        hold(&mut b, &c, [0.0, 1.59, 0.0], [0.0, 180.0, 0.0], 3.0, Stand); assert!(b.at[FOOT][0] > 0.03 && b.at[FOOT + 1][0] < -0.03, "{:?}", b.at);
    }
    #[test] fn walks_the_room_and_plants_its_feet() {
        let c = Cfg { height: 170.0, ..Default::default() }; let mut b = Body::default(); hold(&mut b, &c, [0.0, 1.59, 0.0], [0.0; 3], 0.5, Stand); let (mut slid, mut last) = (0.0f64, b.at);
        for k in 0..360 { let i = In { dt: 1.0 / 60.0, head: Some(([0.0, 1.59, k as f64 / 60.0], euler([0.0; 3]))), ..Default::default() }; b.step(&i, &c, Stand); for f in 0..2 { if b.at[FOOT + f][1] < 0.078 { slid += (b.at[FOOT + f][2] - last[FOOT + f][2]).abs(); } } last = b.at; assert!((b.at[HIP][2] - k as f64 / 60.0).abs() < 0.45); }
        assert!((8..24).contains(&b.steps), "{}", b.steps); assert!((4.0..7.0).contains(&b.far), "{}", b.far); assert!(slid < 1.6, "{slid}"); assert!((b.at[FOOT][2] - 6.0).abs() < 0.6);
    }
    #[test] fn stays_human_whatever_comes() {
        use rand::{rngs::StdRng, Rng, SeedableRng}; let mut r = StdRng::seed_from_u64(4);
        for round in 0..60 { let mut c = Cfg { height: r.random_range(100.0..230.0), adv: true, stick: true, dance: true, leg: true, moves: true, hips: true, elbows: true, leg_g: [1, 2], lock_g: [5, 0], ..Default::default() }; c.play[0] = (3, 1); c.play[2] = (4, 0); c.knees = 100.0; c.bend = 100.0; c.bed_h = r.random_range(0.0..120.0); c.bed_tap = true; c.push = true; c.smooth = r.random_range(0.0..100.0); c.own.push(Own { base: "kneel".into(), up: 20.0, ..Default::default() }); let mut b = Body::default(); let mut p = [0.0, 1.5, 0.0]; let pick = if round % 3 == 0 { Kind::ALL[r.random_range(0..9)].1 } else if round % 7 == 0 { Own(0) } else { Stand }; if round % 5 == 0 { b.play(round % 6, 1); }
            for t in 0..900 { for k in 0..3 { p[k] = (p[k] + r.random_range(-0.03..0.03f64)).clamp([-3.0, 0.05, -3.0][k], [3.0, 2.2, 3.0][k]); } if t == 500 { p = [2.0, 1.0, 2.0]; } let any = |r: &mut StdRng| euler([r.random_range(-90.0..90.0), r.random_range(-180.0..180.0), r.random_range(-180.0..180.0)]); let hq = any(&mut r); let i = In { dt: r.random_range(0.005..0.05), head: Some((p, hq)), hands: [Some((add(p, [-0.3, -0.4, 0.2]), hq)), if t % 2 == 0 { None } else { Some((p, hq)) }], vel: [r.random_range(-5.0..5.0), 0.0, r.random_range(-5.0..5.0)], air: r.random_bool(0.2), gest: [r.random_range(0..8), r.random_range(0..8)] };
                b.step(&i, &c, pick); for k in 0..N { assert!(b.at[k].iter().chain(b.rot[k].iter()).all(|x| x.is_finite()), "{k}"); assert!(size(sub(b.at[k], p)) < 5.0 && b.at[k][1] > -0.6, "{k} {:?} {p:?}", b.at[k]); assert!((b.rot[k].iter().map(|x| x * x).sum::<f64>() - 1.0).abs() < 1e-6); } } }
    }
}
