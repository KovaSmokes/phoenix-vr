//! Small questions for Windows. On other systems these return test values.
#[cfg(windows)]
pub use imp::*;
#[cfg(windows)]
mod imp {
    use windows::core::{w, PCWSTR, PWSTR};
    use windows::Win32::Foundation::*;
    use windows::Win32::Storage::FileSystem::*;
    use windows::Win32::System::Registry::*;
    use windows::Win32::System::SystemInformation::*;
    use windows::Win32::System::Threading::*;
    use windows::Win32::System::Time::*;
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::WindowsAndMessaging::*;
    pub fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
    pub fn stamp() -> String { let t = unsafe { GetLocalTime() }; format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond) }
    pub fn clock() -> (u16, u16) { if cfg!(test) { return (0, 12); } let t = unsafe { GetLocalTime() }; (t.wHour, t.wMinute) }
    pub fn zone() -> String {
        let mut z = TIME_ZONE_INFORMATION::default();
        let r = unsafe { GetTimeZoneInformation(&mut z) };
        let n = if r == 2 { &z.DaylightName } else { &z.StandardName };
        let s = String::from_utf16_lossy(&n[..n.iter().position(|c| *c == 0).unwrap_or(n.len())]);
        if s.contains(' ') { s.split_whitespace().filter_map(|w| w.chars().next()).filter(|c| c.is_alphabetic()).collect::<String>().to_uppercase() } else { s }
    }
    /// Days since 1970 by this PC's calendar.
    pub fn day() -> i64 { let t = unsafe { GetLocalTime() }; super::day_number(t.wYear as i64, t.wMonth as i64, t.wDay as i64) }
    /// Hour, minute and short zone name, here or in one of the cities on the Options page.
    pub fn clock_in(city: &str) -> (u16, u16, String) {
        let here = || { let (h, m) = clock(); (h, m, zone()) };
        let Some((key, name)) = super::city(city) else { return here() };
        static FOUND: std::sync::Mutex<Option<(String, DYNAMIC_TIME_ZONE_INFORMATION)>> = std::sync::Mutex::new(None);
        let mut found = FOUND.lock().unwrap();
        unsafe {
            if found.as_ref().map(|f| f.0 != key).unwrap_or(true) {
                *found = None;
                for i in 0..400 {
                    let mut d = DYNAMIC_TIME_ZONE_INFORMATION::default();
                    if EnumDynamicTimeZoneInformation(i, &mut d) != 0 { break; }
                    let k = String::from_utf16_lossy(&d.TimeZoneKeyName[..d.TimeZoneKeyName.iter().position(|c| *c == 0).unwrap_or(0)]);
                    if k == key { *found = Some((k, d)); break; }
                }
            }
            if let Some((_, d)) = found.as_ref() {
                let (u, mut z, mut o) = (GetSystemTime(), TIME_ZONE_INFORMATION::default(), SYSTEMTIME::default());
                if GetTimeZoneInformationForYear(u.wYear, Some(d), &mut z).is_ok() && SystemTimeToTzSpecificLocalTime(Some(&z), &u, &mut o).is_ok() { return (o.wHour, o.wMinute, name.into()); }
            }
        }
        here()
    }
    pub fn foreground_title() -> String { let mut b = [0u16; 300]; let n = unsafe { GetWindowTextW(GetForegroundWindow(), &mut b) }; String::from_utf16_lossy(&b[..n.max(0) as usize]) }
    /// The clip Soundpad is playing, which it puts in its own window title.
    pub fn soundpad() -> Option<String> {
        unsafe extern "system" fn each(h: HWND, p: LPARAM) -> windows::core::BOOL {
            // Our own windows would have to answer first, and they may be busy.
            let mut pid = 0;
            GetWindowThreadProcessId(h, Some(&mut pid));
            if pid == std::process::id() { return true.into(); }
            let mut b = [0u16; 300];
            let n = GetWindowTextW(h, &mut b);
            let t = String::from_utf16_lossy(&b[..n.max(0) as usize]);
            if let Some(s) = t.strip_prefix("Soundpad - ") {
                if file_name(pid).map(|f| f.eq_ignore_ascii_case("Soundpad")).unwrap_or(false) { *(p.0 as *mut Option<String>) = Some(s.trim().to_string()); return false.into(); }
            }
            true.into()
        }
        let mut r: Option<String> = None;
        unsafe { let _ = EnumWindows(Some(each), LPARAM(&mut r as *mut _ as isize)); }
        r.filter(|s| !s.is_empty() && !s.starts_with("II"))
    }
    unsafe fn path_of(pid: u32) -> Option<String> {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut b = vec![0u16; 1024];
        let mut n = b.len() as u32;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        r.ok()?;
        Some(String::from_utf16_lossy(&b[..n as usize]))
    }
    fn file_name(pid: u32) -> Option<String> { Some(std::path::Path::new(&unsafe { path_of(pid) }?).file_stem()?.to_string_lossy().to_string()) }
    pub fn idle_secs() -> u64 {
        let mut l = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        unsafe { if GetLastInputInfo(&mut l).as_bool() { (GetTickCount().wrapping_sub(l.dwTime) / 1000) as u64 } else { 0 } }
    }
    pub fn foreground_pid() -> u32 { let mut pid = 0; unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid)); } pid }
    /// The program's own display name, falling back to its file name.
    /// An app's own level in the Windows volume mixer, on whichever speakers or headset it plays through.
    pub fn app_volume(app: &str, to: Option<u32>) -> Option<u32> {
        use windows::{core::Interface, Win32::{Media::Audio::*, System::Com::*}};
        let mut best: Option<(bool, u32)> = None;
        unsafe {
            let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let list = all.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE).ok()?;
            for d in 0..list.GetCount().ok()? {
                let Ok(d) = list.Item(d) else { continue }; let Ok(m) = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { continue };
                let Ok(l) = m.GetSessionEnumerator() else { continue };
                for i in 0..l.GetCount().unwrap_or(0) {
                    let Ok(s) = l.GetSession(i) else { continue }; let Ok(c) = s.cast::<IAudioSessionControl2>() else { continue };
                    let pid = c.GetProcessId().unwrap_or(0);
                    if pid == 0 || !exe(pid).map(|n| n.eq_ignore_ascii_case(app)).unwrap_or(false) { continue; }
                    let Ok(v) = s.cast::<ISimpleAudioVolume>() else { continue };
                    if let Some(t) = to { let _ = v.SetMasterVolume(t.min(100) as f32 / 100.0, std::ptr::null()); }
                    let now = (v.GetMasterVolume().unwrap_or(0.0) * 100.0).round() as u32; let on = s.GetState().map(|x| x == AudioSessionStateActive).unwrap_or(false);
                    if best.map(|b| on && !b.0).unwrap_or(true) { best = Some((on, now)); }
                }
            }
        }
        best.map(|b| b.1)
    }
    /// The name of a program's file, without .exe.
    unsafe fn exe(pid: u32) -> Option<String> {
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut b = vec![0u16; 1024]; let mut n = b.len() as u32;
            let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n); let _ = CloseHandle(h); r.ok()?;
            Some(std::path::Path::new(&String::from_utf16_lossy(&b[..n as usize])).file_stem()?.to_string_lossy().to_string())
        }
    }
    pub fn app_name(pid: u32) -> Option<String> {
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut b = vec![0u16; 1024];
            let mut n = b.len() as u32;
            let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
            let _ = CloseHandle(h);
            r.ok()?;
            b.truncate(n as usize);
            let path = String::from_utf16_lossy(&b);
            let stem = std::path::Path::new(&path).file_stem()?.to_string_lossy().to_string();
            Some(description(&path).filter(|d| !d.trim().is_empty() && d.chars().count() <= 40).unwrap_or(stem))
        }
    }
    unsafe fn description(path: &str) -> Option<String> {
        let p = wide(path);
        let n = GetFileVersionInfoSizeW(PCWSTR(p.as_ptr()), None);
        if n == 0 { return None; }
        let mut d = vec![0u8; n as usize];
        GetFileVersionInfoW(PCWSTR(p.as_ptr()), None, n, d.as_mut_ptr() as _).ok()?;
        let (mut q, mut l) = (std::ptr::null_mut(), 0u32);
        if !VerQueryValueW(d.as_ptr() as _, w!("\\VarFileInfo\\Translation"), &mut q, &mut l).as_bool() || l < 4 { return None; }
        let t = std::slice::from_raw_parts(q as *const u16, 2);
        let k = wide(&format!("\\StringFileInfo\\{:04x}{:04x}\\FileDescription", t[0], t[1]));
        if !VerQueryValueW(d.as_ptr() as _, PCWSTR(k.as_ptr()), &mut q, &mut l).as_bool() || l < 2 { return None; }
        let s = std::slice::from_raw_parts(q as *const u16, l as usize);
        Some(String::from_utf16_lossy(&s[..s.iter().position(|c| *c == 0).unwrap_or(s.len())]).trim().to_string())
    }
    /// Idle and total CPU time so far; usage is the change between two readings.
    pub fn cpu_times() -> Option<(u64, u64)> {
        let (mut i, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        unsafe { GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)).ok()?; }
        let n = |f: FILETIME| ((f.dwHighDateTime as u64) << 32) | f.dwLowDateTime as u64;
        Some((n(i), n(k) + n(u)))
    }
    /// VRChat's own switch for walking animations in full body. Nothing when VRChat never saved it. The number is part of its name.
    pub fn vrc_walks() -> Option<bool> {
        let (mut v, mut n) = (0u32, 4u32);
        let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, w!("Software\\VRChat\\VRChat"), w!("VRC_IK_FBT_LOCOMOTION_h2043840926"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as _), Some(&mut n)) };
        r.is_ok().then_some(v != 0)
    }
    pub fn cpu_name() -> String {
        let mut b = vec![0u16; 256];
        let mut n = (b.len() * 2) as u32;
        let r = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, w!("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"), w!("ProcessorNameString"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)) };
        if r.is_err() { return "CPU".into(); }
        String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)])
    }
    pub fn start_with_windows(on: bool) {
        unsafe {
            let mut k = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"), None, KEY_SET_VALUE, &mut k).is_err() { return; }
            let r = if on {
                let v = wide(&format!("\"{}\"", std::env::current_exe().unwrap_or_default().display()));
                RegSetValueExW(k, w!("PhoenixVR"), None, REG_SZ, Some(std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 2)))
            } else { RegDeleteValueW(k, w!("PhoenixVR")) };
            if on && r.is_err() { crate::log::write("could not set start with Windows"); }
            let _ = RegCloseKey(k);
        }
    }
    /// Lets Windows open party links with Phoenix VR, for this person only.
    pub fn party_links(on: bool) {
        unsafe {
            if !on { let _ = RegDeleteTreeW(HKEY_CURRENT_USER, w!("Software\\Classes\\phoenixvr")); return; }
            let put = |path: &str, name: PCWSTR, v: &str| { let (p, v) = (wide(path), wide(v)); RegSetKeyValueW(HKEY_CURRENT_USER, PCWSTR(p.as_ptr()), name, REG_SZ.0, Some(v.as_ptr() as _), (v.len() * 2) as u32).is_ok() };
            let ok = put("Software\\Classes\\phoenixvr", PCWSTR::null(), "URL:Phoenix VR party") && put("Software\\Classes\\phoenixvr", w!("URL Protocol"), "") && put("Software\\Classes\\phoenixvr\\shell\\open\\command", PCWSTR::null(), &format!("\"{}\" \"%1\"", std::env::current_exe().unwrap_or_default().display()));
            if !ok { crate::log::write("could not set up party links"); }
        }
    }
    pub fn alert(text: &str) { let t = wide(text); unsafe { MessageBoxW(None, PCWSTR(t.as_ptr()), w!("Phoenix VR"), MB_OK | MB_ICONINFORMATION); } }
    /// False when another copy is already open; that copy is brought forward.
    /// Asks Windows for a hotkey that works in every app. False when another app has it.
    pub fn hot(id: i32, mods: u32, key: u32) -> bool { unsafe { RegisterHotKey(None, id, HOT_KEY_MODIFIERS(mods) | MOD_NOREPEAT, key).is_ok() } }
    pub fn unhot(id: i32) { unsafe { let _ = UnregisterHotKey(None, id); } }
    /// Waits a moment for a hotkey to be pressed. Windows only tells the thread that asked for it.
    pub fn hot_wait(ms: u32) -> Option<i32> {
        unsafe {
            MsgWaitForMultipleObjects(None, false, ms, QS_ALLINPUT);
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { if m.message == WM_HOTKEY { return Some(m.wParam.0 as i32); } }
            None
        }
    }
    /// Opens a web page in the person's browser.
    pub fn open(u: &str) {
        #[cfg(feature = "spot-mock")] { let _ = std::fs::write(crate::log::dir().join("open.txt"), u); }
        unsafe { windows::Win32::UI::Shell::ShellExecuteW(None, w!("open"), PCWSTR(wide(u).as_ptr()), None, None, SW_SHOWNORMAL); }
    }
    /// Locks a few bytes so only this Windows account can read them.
    pub fn lock(b: &[u8]) -> Option<Vec<u8>> { crypt(b, true) }
    pub fn unlock(b: &[u8]) -> Option<Vec<u8>> { crypt(b, false) }
    fn crypt(b: &[u8], on: bool) -> Option<Vec<u8>> {
        use windows::Win32::Security::Cryptography::*;
        unsafe {
            let i = CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr() as *mut u8 };
            let mut o = CRYPT_INTEGER_BLOB::default();
            if on { CryptProtectData(&i, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut o) } else { CryptUnprotectData(&i, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut o) }.ok()?;
            let v = std::slice::from_raw_parts(o.pbData, o.cbData as usize).to_vec();
            let _ = LocalFree(Some(HLOCAL(o.pbData as *mut _)));
            Some(v)
        }
    }
    /// Asks for a folder. Nothing when the person closes the window.
    pub fn pick_folder() -> Option<String> {
        use windows::Win32::System::Com::*;
        use windows::Win32::UI::Shell::*;
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            d.SetOptions(d.GetOptions().ok()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
            d.Show(FindWindowW(None, w!("Phoenix VR")).ok()).ok()?;
            let p = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let t = p.to_string().ok(); CoTaskMemFree(Some(p.0 as *const _)); t
        }
    }
    /// The bell a second copy rings, so the first one shows its window itself.
    pub fn bell() -> Option<HANDLE> { unsafe { CreateEventW(None, false, false, w!("PhoenixVR-show")).ok() } }
    /// Waits until another copy was started. False when that can't be known.
    pub fn rung() -> bool { static B: std::sync::OnceLock<isize> = std::sync::OnceLock::new(); let h = *B.get_or_init(|| bell().map(|h| h.0 as isize).unwrap_or(0)); h != 0 && unsafe { WaitForSingleObject(HANDLE(h as _), INFINITE) == WAIT_OBJECT_0 } }
    /// After an update the old copy is still closing, so `wait` gives it a moment.
    pub fn only_copy(wait: bool) -> bool {
        unsafe {
            let mut tries = if wait { 100 } else { 0 };
            let again = loop {
                let m = CreateMutexW(None, false, w!("PhoenixVR-single"));
                let again = GetLastError() == ERROR_ALREADY_EXISTS;
                if again && tries > 0 { tries -= 1; if let Ok(h) = m { let _ = CloseHandle(h); } std::thread::sleep(std::time::Duration::from_millis(200)); continue; }
                std::mem::forget(m);
                break again;
            };
            if again { let _ = AllowSetForegroundWindow(ASFW_ANY); if let Some(h) = bell() { let _ = SetEvent(h); } }
            !again
        }
    }
}
#[cfg(feature = "quest")]
mod headset {
    pub use crate::quest::{clock_in, day, stamp, vrc_walks};
    pub fn open(u: &str) { crate::quest::act(serde_json::json!({"act": "open", "url": u})); }
    // Android already keeps the app's files away from other apps.
    pub fn lock(b: &[u8]) -> Option<Vec<u8>> { Some(b.to_vec()) }
    pub fn unlock(b: &[u8]) -> Option<Vec<u8>> { Some(b.to_vec()) }
    pub fn foreground_title() -> String { String::new() }
    pub fn soundpad() -> Option<String> { None }
    pub fn idle_secs() -> u64 { u64::MAX }
    pub fn foreground_pid() -> u32 { std::process::id() }
    pub fn app_name(_: u32) -> Option<String> { None }
    pub fn party_links(_: bool) {}
    pub fn start_with_windows(_: bool) {}
}
#[cfg(feature = "quest")]
pub use headset::*;
#[cfg(all(not(windows), not(feature = "quest")))]
mod other {
    pub fn open(u: &str) { let _ = std::fs::write(crate::log::dir().join("open.txt"), u); }
    pub fn lock(b: &[u8]) -> Option<Vec<u8>> { Some(b.iter().map(|x| x ^ 0x5a).collect()) }
    pub fn unlock(b: &[u8]) -> Option<Vec<u8>> { lock(b) }
    pub fn stamp() -> String { "test".into() }
    pub fn clock() -> (u16, u16) { (0, 12) }
    pub fn zone() -> String { "EST".into() }
    pub fn day() -> i64 { 20000 }
    pub fn vrc_walks() -> Option<bool> { None }
    pub fn clock_in(_: &str) -> (u16, u16, String) { (0, 39, "EST".into()) }
    pub fn foreground_title() -> String { "avatar_final.blend".into() }
    pub fn soundpad() -> Option<String> { std::env::var("PHOENIX_SOUND").ok() }
    pub fn idle_secs() -> u64 { std::env::var("PHOENIX_IDLE").ok().and_then(|v| v.parse().ok()).unwrap_or(0) }
    pub fn foreground_pid() -> u32 { 1 }
    pub fn app_name(_: u32) -> Option<String> { Some("Blender".into()) }
    pub fn party_links(_: bool) {}
    pub fn start_with_windows(_: bool) {}
    // A pretend Windows for tests. Another app has Ctrl + Shift + S.
    static HOT: std::sync::Mutex<Vec<(i32, u32, u32)>> = std::sync::Mutex::new(Vec::new());
    static HIT: std::sync::Mutex<Option<i32>> = std::sync::Mutex::new(None);
    pub fn hot(id: i32, m: u32, k: u32) -> bool { let mut h = HOT.lock().unwrap(); if (m, k) == (6, 83) || h.iter().any(|x| (x.1, x.2) == (m, k)) { return false; } h.push((id, m, k)); true }
    pub fn unhot(id: i32) { HOT.lock().unwrap().retain(|x| x.0 != id); }
    pub fn hot_wait(ms: u32) -> Option<i32> { std::thread::sleep(std::time::Duration::from_millis(ms.min(30) as u64)); HIT.lock().unwrap().take() }
    pub fn press(t: &str) { if let Ok((m, k)) = crate::keys::read(t) { *HIT.lock().unwrap() = HOT.lock().unwrap().iter().find(|x| (x.1, x.2) == (m, k)).map(|x| x.0); } }
}
#[cfg(all(not(windows), not(feature = "quest")))]
pub use other::*;

#[cfg_attr(not(windows), allow(dead_code))]
fn day_number(y: i64, m: i64, d: i64) -> i64 { let y = if m <= 2 { y - 1 } else { y }; let era = y.div_euclid(400); let yoe = y - era * 400; let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1; era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468 }
#[cfg_attr(not(windows), allow(dead_code))]
fn city(c: &str) -> Option<(&'static str, &'static str)> {
    Some(match c { "Los Angeles" => ("Pacific Standard Time", "PT"), "Denver" => ("Mountain Standard Time", "MT"), "Chicago" => ("Central Standard Time", "CT"), "New York" => ("Eastern Standard Time", "ET"), "London" => ("GMT Standard Time", "UK"), "Paris" => ("Romance Standard Time", "CET"), "Tokyo" => ("Tokyo Standard Time", "JST"), "Sydney" => ("AUS Eastern Standard Time", "AET"), _ => return None })
}
#[cfg(test)]
mod tests { #[test] fn days() { assert_eq!(super::day_number(1970, 1, 1), 0); assert_eq!(super::day_number(2026, 12, 23), 20810); assert_eq!(super::day_number(2027, 1, 1) - super::day_number(2026, 12, 31), 1); } }
