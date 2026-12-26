use crate::engine::Shared;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use windows::Media::{Control::*, MediaPlaybackAutoRepeatMode};
use crate::live::Media;
fn seconds(t: windows::Foundation::TimeSpan) -> f64 { t.Duration as f64 / 1e7 }
fn now_ticks() -> i64 { (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos() / 100) as i64 + 116_444_736_000_000_000 }
pub fn run(sh: Shared, rx: Receiver<String>) {
    unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
    let mut warned = false; let mut seen = None::<(Vec<String>, bool)>;
    loop {
        let m = match GlobalSystemMediaTransportControlsSessionManager::RequestAsync().and_then(|o| o.get()) {
            Ok(m) => m,
            Err(e) => { if !warned { crate::log::write(&format!("media: {e}")); warned = true; } std::thread::sleep(Duration::from_secs(10)); continue; }
        };
        loop {
            // With the Spotify feature on, its songs stay out of Media player unless both were asked for.
            let apart = { let s = sh.settings.lock().unwrap(); crate::opts::Opts(&s.opts).s("sp_both") == "Spotify only" && s.features.iter().any(|f| f.id == "spotify" && f.on) };
            if let Ok(c) = rx.recv_timeout(Duration::from_millis(900)) {
                if let Some(v) = c.strip_prefix("vol ") { let v = crate::win::app_volume("spotify", v.parse().ok()); sh.live.lock().unwrap().mix = v; continue; }
                let (s, c) = match c.strip_prefix("spot ") { Some(c) => (spotify(&m), c.to_string()), None => (pick(&sh, &m, apart), c) };
                if let Some(s) = s {
                    let r = match c.as_str() { "next" => s.TrySkipNextAsync(), "prev" => s.TrySkipPreviousAsync(), "shuffle" => s.TryChangeShuffleActiveAsync(!s.GetPlaybackInfo().and_then(|i| i.IsShuffleActive()).and_then(|v| v.Value()).unwrap_or(false)), _ => s.TryTogglePlayPauseAsync() };
                    let _ = r.and_then(|o| o.get());
                    std::thread::sleep(Duration::from_millis(200));
                }
            }
            crate::song::update(&sh, crate::song::Which::Main, pick(&sh, &m, apart).and_then(|s| read(&s).ok()));
            let got = spotify(&m).and_then(|s| read(&s).ok()).filter(|x| !x.title.is_empty());
            // Only the players' names go in the log, never what is playing.
            let now = { let mut n: Vec<String> = all(&m).iter().map(name).collect(); n.sort(); (n, got.is_some()) };
            if seen.as_ref() != Some(&now) { crate::log::write(&format!("media players: {}{}", if now.0.is_empty() { "none".into() } else { now.0.join(", ") }, if now.1 { ", Spotify song found" } else { "" })); seen = Some(now); }
            let mix = if got.is_some() { crate::win::app_volume("spotify", None) } else { None };
            { let mut l = sh.live.lock().unwrap(); l.spot_win = got; l.mix = mix; }
            crate::song::spot(&sh);
        }
    }
}
type Session = GlobalSystemMediaTransportControlsSession;
fn playing(s: &Session) -> bool { s.GetPlaybackInfo().and_then(|i| i.PlaybackStatus()).map(|p| p == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing).unwrap_or(false) }
fn name(s: &Session) -> String { s.SourceAppUserModelId().map(|n| n.to_string().to_lowercase()).unwrap_or_default() }
fn all(m: &GlobalSystemMediaTransportControlsSessionManager) -> Vec<Session> { m.GetSessions().and_then(|l| Ok((0..l.Size()?).filter_map(|i| l.GetAt(i).ok()).collect())).unwrap_or_default() }
fn spotify(m: &GlobalSystemMediaTransportControlsSessionManager) -> Option<Session> { all(m).into_iter().find(|s| name(s).contains("spotify")) }
fn read(s: &Session) -> windows::core::Result<Media> {
    let p = s.TryGetMediaPropertiesAsync()?.get()?;
    let info = s.GetPlaybackInfo()?;
    let playing = info.PlaybackStatus()? == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing;
    let t = s.GetTimelineProperties()?;
    let (mut pos, dur) = (seconds(t.Position()?), seconds(t.EndTime()?));
    let updated = t.LastUpdatedTime()?.UniversalTime;
    if playing && updated > 0 { let d = (now_ticks() - updated) as f64 / 1e7; if (0.0..36000.0).contains(&d) { pos += d; } }
    if dur > 1.0 { pos = pos.min(dur); }
    // Not every player shares these three.
    let shuffle = info.IsShuffleActive().and_then(|v| v.Value()).unwrap_or(false);
    let repeat = match info.AutoRepeatMode().and_then(|v| v.Value()) { Ok(MediaPlaybackAutoRepeatMode::Track) => 1, Ok(MediaPlaybackAutoRepeatMode::List) => 2, _ => 0 };
    Ok(Media { title: p.Title()?.to_string(), artist: p.Artist()?.to_string(), album: p.AlbumTitle().map(|a| a.to_string()).unwrap_or_default(), shuffle, repeat, playing, pos, dur, at: Some(Instant::now()), from: crate::tunes::source(&name(s)), can: info.Controls().and_then(|c| c.IsShuffleEnabled()).unwrap_or(false), ..Default::default() })
}
/// The player to follow: Windows' own choice while it plays, then any that plays, unless a kind of player was picked and one is playing.
fn pick(sh: &Shared, m: &GlobalSystemMediaTransportControlsSessionManager, apart: bool) -> Option<Session> {
    let who = { let s = sh.settings.lock().unwrap(); crate::opts::Opts(&s.opts).s("m_who").to_string() };
    let names: &[&str] = match who.as_str() { "Spotify first" => &["spotify"], "Browser first" => &["chrome", "msedge", "firefox", "opera", "brave", "vivaldi"], _ => &[] };
    let ok = |s: &Session| !apart || !name(s).contains("spotify");
    if !names.is_empty() { if let Some(s) = all(m).into_iter().find(|s| ok(s) && names.iter().any(|n| name(s).contains(n)) && playing(s)) { return Some(s); } }
    // Windows can keep pointing at a paused player, like a video in another tab, while music plays somewhere else.
    let own = m.GetCurrentSession().ok().filter(|s| ok(s)); if own.as_ref().is_some_and(playing) { return own; }
    let l: Vec<Session> = all(m).into_iter().filter(|s| ok(s)).collect();
    l.iter().find(|s| playing(s)).cloned().or(own).or(l.first().cloned())
}
