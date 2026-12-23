use crate::engine::Shared;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use windows::Media::Control::*;
fn seconds(t: windows::Foundation::TimeSpan) -> f64 { t.Duration as f64 / 1e7 }
fn now_ticks() -> i64 { (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos() / 100) as i64 + 116_444_736_000_000_000 }
pub fn run(sh: Shared, rx: Receiver<String>) {
    unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
    let mut warned = false;
    loop {
        let m = match GlobalSystemMediaTransportControlsSessionManager::RequestAsync().and_then(|o| o.get()) {
            Ok(m) => m,
            Err(e) => { if !warned { crate::log::write(&format!("media: {e}")); warned = true; } std::thread::sleep(Duration::from_secs(10)); continue; }
        };
        loop {
            if let Ok(c) = rx.recv_timeout(Duration::from_millis(900)) {
                if let Ok(s) = pick(&sh, &m) {
                    let r = match c.as_str() { "next" => s.TrySkipNextAsync(), "prev" => s.TrySkipPreviousAsync(), _ => s.TryTogglePlayPauseAsync() };
                    let _ = r.and_then(|o| o.get());
                    std::thread::sleep(Duration::from_millis(200));
                }
            }
            let got = pick(&sh, &m).and_then(|s| {
                let p = s.TryGetMediaPropertiesAsync()?.get()?;
                let playing = s.GetPlaybackInfo()?.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
                let t = s.GetTimelineProperties()?;
                let (mut pos, dur) = (seconds(t.Position()?), seconds(t.EndTime()?));
                let updated = t.LastUpdatedTime()?.UniversalTime;
                if playing && updated > 0 { let d = (now_ticks() - updated) as f64 / 1e7; if (0.0..36000.0).contains(&d) { pos += d; } }
                if dur > 1.0 { pos = pos.min(dur); }
                Ok((p.Title()?.to_string(), p.Artist()?.to_string(), s.SourceAppUserModelId()?.to_string(), playing, pos, dur))
            });
            update(&sh, got.ok());
        }
    }
}
/// The player to follow: Windows' own choice, unless a kind of player was picked and one is playing.
fn pick(sh: &Shared, m: &GlobalSystemMediaTransportControlsSessionManager) -> windows::core::Result<GlobalSystemMediaTransportControlsSession> {
    let who = { let s = sh.settings.lock().unwrap(); crate::opts::Opts(&s.opts).s("m_who").to_string() };
    let names: &[&str] = match who.as_str() { "Spotify first" => &["spotify"], "Browser first" => &["chrome", "msedge", "firefox", "opera", "brave", "vivaldi"], _ => &[] };
    if !names.is_empty() {
        let l = m.GetSessions()?;
        for i in 0..l.Size()? {
            let s = l.GetAt(i)?;
            let id = s.SourceAppUserModelId()?.to_string().to_lowercase();
            if names.iter().any(|n| id.contains(n)) && s.GetPlaybackInfo()?.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing { return Ok(s); }
        }
    }
    m.GetCurrentSession()
}
fn update(sh: &Shared, got: Option<(String, String, String, bool, f64, f64)>) {
    let mut l = sh.live.lock().unwrap();
    let m = &mut l.media;
    let Some((title, artist, app, playing, pos, dur)) = got else { *m = Default::default(); return; };
    let new = m.title != title || m.artist != artist;
    if new {
        *m = crate::live::Media { changed: Some(Instant::now()), ..Default::default() };
        if !title.is_empty() {
            m.lyric_note = "Looking for lyrics".into();
            let (sh, t, a) = (sh.clone(), title.clone(), artist.clone());
            std::thread::spawn(move || {
                if !sh.wants_lyrics() { sh.live.lock().unwrap().media.lyric_note.clear(); return; }
                std::thread::sleep(Duration::from_millis(1200));
                let d = sh.live.lock().unwrap().media.dur;
                let (own, dir, within) = { let s = sh.settings.lock().unwrap(); let o = crate::opts::Opts(&s.opts); (o.b("l_own"), o.s("l_dir").to_string(), match o.s("l_match") { "Strict" => 3.0, "Loose" => 45.0, _ => 12.0 }) };
                let r = match if own && !dir.is_empty() { crate::web::own_lyrics(&dir, &t, &a) } else { None } { Some(v) => Ok(v), None => crate::web::lyrics(&t, &a, d, within) };
                let mut l = sh.live.lock().unwrap();
                if l.media.title != t { return; }
                match r {
                    Ok(v) if v.is_empty() => l.media.lyric_note = "No synced lyrics for this one".into(),
                    Ok(v) => { l.media.lyrics = v; l.media.lyric_note.clear(); }
                    Err(e) => l.media.lyric_note = format!("Lyrics: {e}"),
                }
            });
        }
    }
    m.title = title; m.artist = artist; m.app = app; m.playing = playing; m.pos = pos; m.dur = dur; m.at = Some(Instant::now());
}
