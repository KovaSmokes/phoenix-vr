use crate::engine::{Shared, Ticker};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, WindowBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{TrayIconBuilder, TrayIconEvent};
use wry::{WebContext, WebViewBuilder};
enum Ev { State(String), Show, Quit }
const ICON: &[u8] = include_bytes!("../assets/icon64.rgba");
fn file(p: &str) -> Option<(&'static str, &'static [u8])> {
    Some(match p {
        "/" | "/index.html" => ("text/html; charset=utf-8", include_bytes!("../ui/index.html")),
        "/app.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/app.js")),
        "/kit.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/kit.js")),
        "/boot.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/boot.js")),
        "/pages/home.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/home.js")),
        "/pages/find.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/find.js")),
        "/pages/chatbox.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/chatbox.js")),
        "/pages/appearance.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/appearance.js")),
        "/pages/addons.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/addons.js")),
        "/pages/music.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/music.js")),
        "/pages/myvr.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/myvr.js")),
        "/pages/glide.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/glide.js")),
        "/pages/body.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/body.js")),
        "/pages/heat.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/heat.js")),
        "/pages/rig.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/rig.js")),
        "/pages/photos.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/photos.js")),
        "/pages/vrc.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/vrc.js")),
        "/pages/watch.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/watch.js")),
        "/pages/overlay.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/overlay.js")),
        "/pages/voice.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/pages/voice.js")),
        "/kit.css" => ("text/css; charset=utf-8", include_bytes!("../ui/kit.css")),
        "/style.css" => ("text/css; charset=utf-8", include_bytes!("../ui/style.css")),
        "/preact.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/preact.js")),
        "/glyphs.js" => ("text/javascript; charset=utf-8", include_bytes!("../ui/glyphs.js")),
        "/logo.png" => ("image/png", include_bytes!("../ui/logo.png")),
        "/geist-400.woff2" => ("font/woff2", include_bytes!("../ui/geist-400.woff2")),
        "/geist-500.woff2" => ("font/woff2", include_bytes!("../ui/geist-500.woff2")),
        "/geist-600.woff2" => ("font/woff2", include_bytes!("../ui/geist-600.woff2")),
        _ => return None,
    })
}
/// The icon drawn for exactly this many pixels, so Windows never has to shrink a bigger one.
#[cfg(windows)]
fn icon(size: f64) -> Option<Icon> { use tao::platform::windows::IconExtWindows; let n = size.round() as u32; Icon::from_resource(1, Some(tao::dpi::PhysicalSize::new(n, n))).map_err(|e| crate::log::write(&format!("icon: {e}"))).ok() }
#[cfg(windows)]
fn set_icons(win: &tao::window::Window, scale: f64) { use tao::platform::windows::WindowExtWindows; if let Some(i) = icon(16.0 * scale) { win.set_window_icon(Some(i)); } win.set_taskbar_icon(icon(32.0 * scale)); }
#[cfg(not(windows))]
fn set_icons(_: &tao::window::Window, _: f64) {}
pub fn run(sh: Shared) {
    let el = EventLoopBuilder::<Ev>::with_user_event().build();
    let win = WindowBuilder::new().with_title("Phoenix VR").with_inner_size(LogicalSize::new(1360.0, 860.0)).with_min_inner_size(LogicalSize::new(760.0, 560.0)).with_window_icon(Icon::from_rgba(ICON.to_vec(), 64, 64).ok()).build(&el).expect("window");
    set_icons(&win, win.scale_factor());
    let mut ctx = WebContext::new(Some(crate::log::dir().join("browser")));
    let ipc = sh.clone();
    let view = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_custom_protocol("phoenix".into(), |_, r| {
            if let Some((k, b)) = crate::shell::picture(r.uri().path()) { return wry::http::Response::builder().header("Content-Type", k).body(std::borrow::Cow::Owned(b)).unwrap(); }
            #[cfg(not(feature = "quest"))] if let Some(b) = crate::peak::photo(r.uri().path()) { return wry::http::Response::builder().header("Content-Type", "image/png").header("Cache-Control", "no-store").body(std::borrow::Cow::Owned(b)).unwrap(); }
            if let Some((k, b)) = crate::vrc::picture(r.uri().path()) { return wry::http::Response::builder().header("Content-Type", k).body(std::borrow::Cow::Owned(b)).unwrap(); }
            if let Some(b) = crate::trips::picture(r.uri().path()) { return wry::http::Response::builder().header("Content-Type", "image/png").header("Cache-Control", "no-store").body(std::borrow::Cow::Owned(b)).unwrap(); }
            let (code, kind, body) = match file(r.uri().path()) { Some((k, b)) => (200, k, b), None => (404, "text/plain", &b"not found"[..]) };
            wry::http::Response::builder().status(code).header("Content-Type", kind).header("Content-Security-Policy", crate::shell::RULES).header("X-Content-Type-Options", "nosniff").body(std::borrow::Cow::Borrowed(body)).unwrap()
        })
        // Only the app's own pages may be shown, and only they are listened to.
        .with_ipc_handler(move |r| if crate::shell::ours(&r.uri().to_string()) { ipc.command(r.body()) } else { crate::log::write("window: something else tried to give orders") })
        .with_navigation_handler(|u| crate::shell::ours(&u))
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_background_color(sh.settings.lock().unwrap().theme.back())
        .with_url("phoenix://localhost/")
        .build(&win);
    let view = match view {
        Ok(v) => v,
        Err(e) => { crate::log::write(&format!("window failed: {e}")); crate::win::alert("Phoenix VR could not open its window.\n\nIt needs Microsoft Edge WebView2, which comes with Windows 11. You can get it free from Microsoft by searching for \"WebView2 Runtime\".\n\nIf you already have it, check that WebView2Loader.dll is in the same folder as PhoenixVR.exe."); return; }
    };
    let menu = Menu::new();
    let (open, quit) = (MenuItem::new("Open Phoenix VR", true, None), MenuItem::new("Quit", true, None));
    let _ = menu.append_items(&[&open, &quit]);
    let tray_pic = tray_icon::Icon::from_rgba(ICON.to_vec(), 64, 64).unwrap();
    #[cfg(windows)]
    let tray_pic = { let n = (16.0 * win.scale_factor()).round() as u32; tray_icon::Icon::from_resource(1, Some((n, n))).unwrap_or(tray_pic) };
    let _tray = TrayIconBuilder::new().with_tooltip("Phoenix VR").with_menu(Box::new(menu)).with_menu_on_left_click(false).with_icon(tray_pic).build().map_err(|e| crate::log::write(&format!("tray: {e}"))).ok();
    let (qid, p) = (quit.id().clone(), el.create_proxy());
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| { let _ = p.send_event(if e.id == qid { Ev::Quit } else { Ev::Show }); }));
    let p = el.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |e| { if let TrayIconEvent::Click { button: tray_icon::MouseButton::Left, button_state: tray_icon::MouseButtonState::Up, .. } = e { let _ = p.send_event(Ev::Show); } }));
    let p = el.create_proxy();
    std::thread::spawn(move || while crate::win::rung() { if p.send_event(Ev::Show).is_err() { return; } });
    let (p, s2) = (el.create_proxy(), sh.clone());
    std::thread::spawn(move || { let mut t = Ticker::new(); loop { let v = t.tick(&s2); if crate::update::LEAVE.load(std::sync::atomic::Ordering::SeqCst) { let _ = p.send_event(Ev::Quit); return; } if p.send_event(Ev::State(v.to_string())).is_err() { return; } crate::engine::rest(&s2); } });
    let left = std::cell::Cell::new(false);
    let bye = move |sh: &Shared| {
        if left.replace(true) { return; }
        crate::hub::bye(sh);
        crate::glide::bye(sh); crate::pose::bye(); crate::trips::bye();
        { let l = sh.live.lock().unwrap(); if l.hr.count > 0 { crate::engine::save_hearts(&l.hr.days); } }
        let s = sh.settings.lock().unwrap(); s.save();
        // Clears the chatbox on the way out.
        crate::shell::out(sh, &s, ""); drop(s);
        crate::vrc::bye(sh);
    };
    el.run(move |e, _, flow| {
        *flow = ControlFlow::Wait;
        let _keep = (&_tray, &ctx);
        match e {
            Event::UserEvent(Ev::State(j)) => { let _ = view.evaluate_script(&format!("window.phx&&window.phx({j})")); }
            Event::UserEvent(Ev::Show) => { win.set_visible(true); win.set_minimized(false); win.set_focus(); let _ = view.evaluate_script("window.back&&window.back()"); }
            Event::UserEvent(Ev::Quit) => { win.set_visible(false); bye(&sh); *flow = ControlFlow::Exit; }
            Event::WindowEvent { event: WindowEvent::ScaleFactorChanged { scale_factor, .. }, .. } => set_icons(&win, scale_factor),
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => { if sh.settings.lock().unwrap().close_to_tray && _tray.is_some() { win.set_visible(false); let _ = view.evaluate_script("window.shut&&window.shut()"); } else { win.set_visible(false); bye(&sh); *flow = ControlFlow::Exit; } }
            // Windows is shutting down.
            Event::LoopDestroyed => bye(&sh),
            _ => {}
        }
    });
}
