//! Keeps track of the song in Media player and the one in Spotify, and finds their lyrics.
use crate::engine::Shared;
use crate::live::{Live, Media};
use crate::opts::Opts;
use std::time::{Duration, Instant};
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Which { Main, Spot }
impl Live {
    pub fn song(&mut self, w: Which) -> &mut Media { if w == Which::Main { &mut self.media } else { &mut self.spot } }
}
/// Windows and Spotify can write the artists a little differently, which doesn't make it another song.
fn same(a: &Media, b: &Media) -> bool { a.title == b.title && (a.artist == b.artist || (!a.artist.is_empty() && !b.artist.is_empty() && (a.artist.contains(&b.artist) || b.artist.contains(&a.artist)))) }
pub fn update(sh: &Shared, w: Which, got: Option<Media>) {
    let mut l = sh.live.lock().unwrap();
    let m = l.song(w);
    let Some(n) = got else { *m = Default::default(); return; };
    if same(m, &n) {
        *m = Media { at: n.at.or(Some(Instant::now())), changed: m.changed, lyrics: std::mem::take(&mut m.lyrics), lyric_note: std::mem::take(&mut m.lyric_note), ..n };
        return;
    }
    let (title, artist) = (n.title.clone(), n.artist.clone());
    *m = Media { at: n.at.or(Some(Instant::now())), changed: Some(Instant::now()), lyrics: vec![], lyric_note: if title.is_empty() { "" } else { "Looking for lyrics" }.into(), ..n };
    if !title.is_empty() { let sh = sh.clone(); std::thread::spawn(move || find(sh, w, title, artist)); }
}
fn find(sh: Shared, w: Which, t: String, a: String) {
    if !sh.wants_lyrics(w) { sh.live.lock().unwrap().song(w).lyric_note.clear(); return; }
    std::thread::sleep(Duration::from_millis(1200));
    let d = { let mut l = sh.live.lock().unwrap(); let m = l.song(w); if m.title != t { return; } m.dur };
    let (own, dir, within, again) = { let s = sh.settings.lock().unwrap(); let o = Opts(&s.opts); (o.b("l_own"), o.s("l_dir").to_string(), match o.s("l_match") { "Strict" => 3.0, "Loose" => 45.0, _ => 12.0 }, o.b("l_again")) };
    let r = match if own && !dir.is_empty() { crate::web::own_lyrics(&dir, &t, &a) } else { None } { Some(v) => Ok(v), None => crate::web::lyrics(&t, &a, d, within, again, w == Which::Spot) };
    let mut l = sh.live.lock().unwrap();
    let m = l.song(w);
    if m.title != t { return; }
    match r {
        Ok(v) if v.is_empty() => m.lyric_note = "No synced lyrics for this one".into(),
        Ok(v) => { m.lyrics = v; m.lyric_note.clear(); }
        Err(e) => m.lyric_note = format!("Lyrics: {e}"),
    }
}
/// Picks between what Windows says Spotify is playing on this PC and what Spotify itself says, which can be a phone.
pub fn spot(sh: &Shared) {
    let got = {
        let l = sh.live.lock().unwrap();
        let live = |m: &&Media| m.playing;
        l.spot_win.as_ref().filter(live).or(l.spot_api.as_ref().filter(live)).or(l.spot_win.as_ref()).or(l.spot_api.as_ref()).cloned()
    };
    update(sh, Which::Spot, got);
}
