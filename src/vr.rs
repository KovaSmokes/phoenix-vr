//! Reads frame rate and batteries from SteamVR, using Valve's OpenVR library. Never starts SteamVR itself.
use crate::engine::Shared;
use std::ffi::{c_char, c_void, CStr, CString};
use std::time::{Duration, Instant};
pub type P = *const *const c_void;
pub struct Vr { lib: libloading::Library, pub sys: P, comp: P, apps: P, pub over: Option<P> }
pub unsafe fn f<T: Copy>(t: P, i: usize) -> T { let p = *t.add(i); std::mem::transmute_copy::<*const c_void, T>(&p) }
impl Vr {
    unsafe fn open(panel: bool) -> Result<Vr, String> {
        let path = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("openvr_api.dll"))).ok_or("no folder")?;
        let lib = libloading::Library::new(path).map_err(|e| format!("openvr_api.dll: {e}"))?;
        let init: libloading::Symbol<unsafe extern "C" fn(*mut i32, i32, *const c_char) -> u32> = lib.get(b"VR_InitInternal2\0").map_err(|e| e.to_string())?;
        let mut e = 0;
        // 3 only looks around in the background, 2 may also show a panel.
        init(&mut e, if panel { 2 } else { 3 }, std::ptr::null());
        if e != 0 { return Err(format!("SteamVR said {e}")); }
        let get = |n: &str| -> Result<P, String> {
            let g: libloading::Symbol<unsafe extern "C" fn(*const c_char, *mut i32) -> isize> = lib.get(b"VR_GetGenericInterface\0").map_err(|e| e.to_string())?;
            let c = CString::new(format!("FnTable:{n}")).unwrap();
            let mut e = 0;
            let p = g(c.as_ptr(), &mut e);
            if e != 0 || p == 0 { Err(format!("{n} not available ({e})")) } else { Ok(p as P) }
        };
        let t = get("IVRSystem_026").and_then(|s| Ok((s, get("IVRCompositor_029")?, get("IVRApplications_008")?)));
        let over = if panel { get("IVROverlay_029").map_err(|e| crate::log::write(&format!("wrist panel: {e}"))).ok() } else { None };
        match t { Ok((sys, comp, apps)) => Ok(Vr { lib, sys, comp, apps, over }), Err(e) => { if let Ok(s) = lib.get::<unsafe extern "C" fn()>(b"VR_ShutdownInternal\0") { s(); } Err(e) } }
    }
    /// Another of SteamVR's own interfaces.
    pub unsafe fn face(&self, n: &str) -> Result<P, String> { let g: libloading::Symbol<unsafe extern "C" fn(*const c_char, *mut i32) -> isize> = self.lib.get(b"VR_GetGenericInterface\0").map_err(|e| e.to_string())?; let c = CString::new(format!("FnTable:{n}")).unwrap(); let mut e = 0; let p = g(c.as_ptr(), &mut e); if e != 0 || p == 0 { Err(format!("{n} not available ({e})")) } else { Ok(p as P) } }
    unsafe fn close(self) { if let Ok(s) = self.lib.get::<unsafe extern "C" fn()>(b"VR_ShutdownInternal\0") { s(); } }
    unsafe fn quitting(&self) -> bool {
        let poll: extern "system" fn(*mut u64, u32) -> bool = f(self.sys, 30);
        let mut e = [0u64; 16];
        let mut quit = false;
        for _ in 0..200 { if !poll(e.as_mut_ptr(), 64) { break; } if (e[0] & 0xffff_ffff) == 700 { quit = true; } }
        if quit { let ack: extern "system" fn() = f(self.sys, 47); ack(); }
        quit
    }
    unsafe fn active(&self) -> bool { let a: extern "system" fn(u32) -> i32 = f(self.sys, 16); a(0) == 1 }
    unsafe fn float(&self, d: u32, p: i32) -> Option<f32> { let g: extern "system" fn(u32, i32, *mut i32) -> f32 = f(self.sys, 23); let mut e = 0; let v = g(d, p, &mut e); if e == 0 { Some(v) } else { None } }
    unsafe fn flag(&self, d: u32, p: i32) -> bool { let g: extern "system" fn(u32, i32, *mut i32) -> bool = f(self.sys, 22); let mut e = 0; g(d, p, &mut e) && e == 0 }
    pub unsafe fn text(&self, d: u32, p: i32) -> String {
        let g: extern "system" fn(u32, i32, *mut c_char, u32, *mut i32) -> u32 = f(self.sys, 28);
        let (mut b, mut e) = ([0 as c_char; 256], 0);
        if g(d, p, b.as_mut_ptr(), 255, &mut e) == 0 || e != 0 { return String::new(); }
        CStr::from_ptr(b.as_ptr()).to_string_lossy().to_string()
    }
    unsafe fn batteries(&self) -> Vec<(char, String, u8)> {
        let on: extern "system" fn(u32) -> bool = f(self.sys, 21);
        let class: extern "system" fn(u32) -> i32 = f(self.sys, 20);
        let role: extern "system" fn(u32) -> i32 = f(self.sys, 19);
        let mut v = vec![];
        for d in 0..64u32 {
            if !on(d) || !self.flag(d, 1026) { continue; }
            let Some(p) = self.float(d, 1012) else { continue };
            let (k, n) = match class(d) { 1 => ('h', "headset".to_string()), 2 => ('c', match role(d) { 1 => "left", 2 => "right", _ => "controller" }.to_string()), 3 => ('t', tracker(&self.text(d, 7000))), _ => continue };
            if (0.0..=1.0).contains(&p) { v.push((k, n, (p * 100.0).round() as u8)); }
        }
        v
    }
    unsafe fn frames(&self) -> (u32, u32, u32) { let g: extern "system" fn(*mut u64, u32) = f(self.comp, 13); let mut s = [0u64; 32]; g(s.as_mut_ptr(), 112); ((s[0] & 0xffff_ffff) as u32, (s[0] >> 32) as u32, (s[1] & 0xffff_ffff) as u32) }
    unsafe fn auto_start(&self, on: bool) -> Result<(), String> {
        const KEY: &[u8] = b"kova.phoenixvr\0";
        let p = crate::log::dir().join("phoenix.vrmanifest");
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let m = serde_json::json!({"source": "builtin", "applications": [{"app_key": "kova.phoenixvr", "launch_type": "binary", "binary_path_windows": exe, "is_dashboard_overlay": true, "strings": {"en_us": {"name": "Phoenix VR", "description": "VRChat chatbox"}}}]});
        std::fs::write(&p, m.to_string()).map_err(|e| e.to_string())?;
        let path = CString::new(p.to_string_lossy().to_string()).map_err(|e| e.to_string())?;
        let add: extern "system" fn(*const c_char, bool) -> i32 = f(self.apps, 0);
        let auto: extern "system" fn(*const c_char, bool) -> i32 = f(self.apps, 17);
        let a = add(path.as_ptr(), false);
        let b = auto(KEY.as_ptr() as _, on);
        if a == 0 && b == 0 { Ok(()) } else { Err(format!("{a}, {b}")) }
    }
}
pub fn tracker(kind: &str) -> String { let k = kind.rsplit("tracker_").next().unwrap_or("").replace('_', " "); if k.is_empty() || k == kind || k == "undefined" || k == "handed" { "tracker".into() } else { k } }
pub fn run(sh: Shared) {
    let (mut vr, mut next, mut last_err, mut second) = (None::<Vr>, Instant::now(), String::new(), Instant::now());
    let (mut was, mut still, mut auto) = (None::<((u32, u32, u32), Instant)>, Instant::now(), None::<bool>); let mut wrist: Option<crate::wrist::Wrist> = None; let mut guests = false; let mut panel = (false, false); let mut nap = 200; let mut party = crate::vrkit::Party::new(); let mut stage: Option<crate::stage::Real> = None; let mut known = crate::stage::Known::default(); let mut due = Instant::now();
    // A game always comes first.
    unsafe { use windows::Win32::System::Threading::*; let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL); }
    loop {
        std::thread::sleep(Duration::from_millis(if wrist.is_some() || stage.is_some() { nap } else { 200 }));
        let running = sh.live.lock().unwrap().vr; let want = { let s = sh.settings.lock().unwrap(); s.peak.on && s.peak.wrist.on };
        if !want || vr.is_none() { sh.live.lock().unwrap().peak.wrist = if want { "steamvr" } else { "" }; }
        if second.elapsed() > Duration::from_millis(400) || vr.is_none() { guests = party.wants(&sh); }
        let asked = (want, guests);
        if asked != panel { if let Some(v) = vr.take() { drop(wrist.take()); if let Some(mut k) = stage.take() { party.leave(&mut k, &sh); } unsafe { v.close(); } next = Instant::now(); } panel = asked; }
        if vr.is_none() {
            { let mut l = sh.live.lock().unwrap(); l.gear = vec![]; l.fps = None; l.vr_idle = None; }
            if !running || Instant::now() < next { continue; }
            match unsafe { Vr::open(panel.0 || panel.1) } {
                Ok(v) => { crate::log::write("connected to SteamVR"); vr = Some(v); was = None; auto = None; still = Instant::now(); last_err.clear(); stage = vr.as_ref().filter(|_| panel.1).and_then(|v| unsafe { crate::stage::Real::new(v) }); wrist = vr.as_ref().filter(|_| panel.0).and_then(|v| match unsafe { crate::wrist::Wrist::new(v) } { Ok(w) => { crate::log::write("wrist panel ready"); Some(w) } Err(e) => { crate::log::write(&format!("wrist panel: {e}")); sh.live.lock().unwrap().peak.wrist = "error"; None } }); }
                Err(e) => { if e != last_err { crate::log::write(&format!("SteamVR: {e}")); last_err = e; } next = Instant::now() + Duration::from_secs(10); continue; }
            }
        }
        let v = vr.as_ref().unwrap();
        if unsafe { v.quitting() } || !running {
            crate::log::write("SteamVR closed"); drop(wrist.take()); if let Some(mut k) = stage.take() { party.leave(&mut k, &sh); }
            unsafe { vr.take().unwrap().close(); }
            next = Instant::now() + Duration::from_secs(20);
            continue;
        }
        // The Puffco panel keeps its own pace, however often the others look.
        nap = 200; if let Some(w) = wrist.as_mut() { if Instant::now() >= due { due = Instant::now() + Duration::from_millis(unsafe { w.tick(v, &sh) }); } nap = (due.saturating_duration_since(Instant::now()).as_millis() as u64).max(5); }
        if let Some(k) = stage.as_mut() { let ms = party.tick(k, &mut || unsafe { crate::stage::snap(v, &mut known) }, &sh); nap = nap.min(ms); }
        if second.elapsed() < Duration::from_secs(1) { continue; }
        second = Instant::now();
        unsafe {
            if v.active() { still = Instant::now(); }
            crate::hub::look(v.apps, v.text(0, 1000), &sh);
            let (b, n, hz) = (v.batteries(), v.frames(), v.float(0, 2002).unwrap_or(0.0));
            let at = Instant::now();
            let rate = was.filter(|w| w.0 .0 == n.0 && n.0 != 0).map(|w| { let d = at.duration_since(w.1).as_secs_f32(); (n.1.wrapping_sub(w.0 .1) as f32 / d, n.2.wrapping_sub(w.0 .2)) }).filter(|r| r.0 > 0.0 && r.0 < 500.0);
            was = Some((n, at));
            let want = { let s = sh.settings.lock().unwrap(); crate::opts::Opts(&s.opts).b("z_vr") };
            if auto != Some(want) && (want || auto.is_some() || crate::log::dir().join("phoenix.vrmanifest").exists()) { match v.auto_start(want) { Ok(()) => crate::log::write(&format!("start with SteamVR: {want}")), Err(e) => crate::log::write(&format!("could not change start with SteamVR: {e}")) } }
            auto = Some(want);
            let mut l = sh.live.lock().unwrap();
            l.gear = b; l.vr_idle = Some(still.elapsed().as_secs()); l.fps = rate.map(|r| (r.0.round() as u32, r.1, hz.round() as u32));
        }
    }
}
