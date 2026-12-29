#![cfg_attr(windows, windows_subsystem = "windows")]
mod compose; mod engine; mod gpu; #[cfg(not(feature = "quest"))] mod keys; mod lines; mod opts; mod radar; mod live; mod log; mod osc; #[cfg(not(feature = "quest"))] mod panel; mod party; mod peak; mod settings; mod song; mod spotify; mod stats; mod tiktok; mod update; mod web; mod win;
mod x; mod style; mod frame; mod looks; mod talk; mod preset; mod tunes; mod hub; mod watch; mod alert; mod glide; mod pose; mod voice; mod overlay; mod trips; mod vrc; mod shell; mod bones; mod body; mod find; #[cfg(not(feature = "quest"))] mod vrkit;
#[cfg(all(test, not(windows), not(feature = "quest")))] mod same;
#[cfg(windows)] mod hr;
#[cfg(windows)] mod media;
#[cfg(windows)] mod puffco;
#[cfg(feature = "quest")] mod puffq;
#[cfg(any(windows, feature = "quest"))] mod seek;
#[cfg(windows)] mod vr;
#[cfg(windows)] mod wrist;
#[cfg(windows)] mod stage;
#[cfg(windows)] mod window;
#[cfg(feature = "quest")] mod quest;
use engine::{Shared, Ticker};
fn start() -> Shared {
    let sh = Shared::new(settings::Settings::load());
    { let mut l = sh.live.lock().unwrap(); l.hr.days = engine::load_hearts(); l.hr.today = win::day(); }
    #[cfg(not(feature = "quest"))] { let a = sh.clone(); std::thread::spawn(move || stats::run(a)); let a = sh.clone(); std::thread::spawn(move || radar::run(a)); let a = sh.clone(); std::thread::spawn(move || tiktok::run(a)); let a = sh.clone(); std::thread::spawn(move || keys::run(a)); }
    #[cfg(feature = "quest")] quest::begin(&sh);
    { let (a, n) = { let s = sh.settings.lock().unwrap(); (s.peak.address.clone(), s.peak.name.clone()) }; sh.live.lock().unwrap().peak = peak::load(&a, &n); let (tx, rx) = std::sync::mpsc::channel(); *sh.peak.lock().unwrap() = Some(tx); let a = sh.clone(); std::thread::spawn(move || { #[cfg(any(windows, feature = "quest"))] seek::run(a, rx); #[cfg(not(any(windows, feature = "quest")))] peak::pretend::run(a, rx); }); let (tx, rx) = std::sync::mpsc::channel(); *sh.party.lock().unwrap() = Some(tx); let a = sh.clone(); std::thread::spawn(move || party::run(a, rx)); if sh.settings.lock().unwrap().peak.on { win::party_links(true); } }
    update::begin(&sh); x::begin(&sh);
    let a = sh.clone(); std::thread::spawn(move || engine::weather_loop(a));
    let (tx, rx) = std::sync::mpsc::channel(); *sh.ask.lock().unwrap() = Some(tx); let a = sh.clone(); std::thread::spawn(move || spotify::run(a, rx));
    #[cfg(windows)] { let a = sh.clone(); std::thread::spawn(move || vr::run(a)); }
    #[cfg(windows)] {
        let (tx, rx) = std::sync::mpsc::channel(); *sh.media.lock().unwrap() = Some(tx); let a = sh.clone(); std::thread::spawn(move || media::run(a, rx));
        let (tx, rx) = std::sync::mpsc::channel(); *sh.hr.lock().unwrap() = Some(tx); let a = sh.clone(); std::thread::spawn(move || hr::run(a, rx));
    }
    sh
}
/// Used for testing: commands in on stdin, state out on stdout.
fn headless() {
    let sh = start();
    let a = sh.clone();
    std::thread::spawn(move || { for l in std::io::stdin().lines().map_while(Result::ok) { a.command(&l); } #[cfg(feature = "quest")] quest::bye(&a); std::process::exit(0); });
    let mut t = Ticker::new();
    loop { println!("{}", t.tick(&sh)); if update::LEAVE.load(std::sync::atomic::Ordering::SeqCst) { sh.settings.lock().unwrap().save(); std::process::exit(0); } engine::rest(&sh); }
}
fn main() {
    std::panic::set_hook(Box::new(|i| { log::write(&format!("crash: {i}")); }));
    #[cfg(not(feature = "quest"))] party::leave_link(std::env::args().skip(1));
    if std::env::args().any(|a| a == "--headless") { return headless(); }
    #[cfg(windows)] {
        if !win::only_copy(std::env::args().any(|a| a == "--updated")) { return; }
        log::write(&format!("Phoenix VR {} started", env!("CARGO_PKG_VERSION")));
        window::run(start());
    }
    #[cfg(feature = "quest")] log::write(&format!("Phoenix VR for Quest {} started", env!("CARGO_PKG_VERSION")));
    #[cfg(not(windows))] headless();
}
