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
    pub fn clock() -> (u16, u16) { let t = unsafe { GetLocalTime() }; (t.wHour, t.wMinute) }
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
            let mut b = [0u16; 300];
            let n = GetWindowTextW(h, &mut b);
            let t = String::from_utf16_lossy(&b[..n.max(0) as usize]);
            if let Some(s) = t.strip_prefix("Soundpad - ") {
                let mut pid = 0;
                GetWindowThreadProcessId(h, Some(&mut pid));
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
    pub fn alert(text: &str) { let t = wide(text); unsafe { MessageBoxW(None, PCWSTR(t.as_ptr()), w!("Phoenix VR"), MB_OK | MB_ICONINFORMATION); } }
    /// False when another copy is already open; that copy is brought forward.
    pub fn only_copy() -> bool {
        unsafe {
            let m = CreateMutexW(None, false, w!("PhoenixVR-single"));
            let again = GetLastError() == ERROR_ALREADY_EXISTS;
            std::mem::forget(m);
            if again { if let Ok(h) = FindWindowW(None, w!("Phoenix VR")) { let _ = ShowWindow(h, SW_SHOW); let _ = ShowWindow(h, SW_RESTORE); let _ = SetForegroundWindow(h); } }
            !again
        }
    }
}
#[cfg(not(windows))]
mod other {
    pub fn stamp() -> String { "test".into() }
    pub fn clock() -> (u16, u16) { (0, 12) }
    pub fn zone() -> String { "EST".into() }
    pub fn day() -> i64 { 20000 }
    pub fn clock_in(_: &str) -> (u16, u16, String) { (0, 39, "EST".into()) }
    pub fn foreground_title() -> String { "avatar_final.blend".into() }
    pub fn soundpad() -> Option<String> { std::env::var("PHOENIX_SOUND").ok() }
    pub fn idle_secs() -> u64 { std::env::var("PHOENIX_IDLE").ok().and_then(|v| v.parse().ok()).unwrap_or(0) }
    pub fn foreground_pid() -> u32 { 1 }
    pub fn app_name(_: u32) -> Option<String> { Some("Blender".into()) }
    pub fn start_with_windows(_: bool) {}
}
#[cfg(not(windows))]
pub use other::*;

#[cfg_attr(not(windows), allow(dead_code))]
fn day_number(y: i64, m: i64, d: i64) -> i64 { let y = if m <= 2 { y - 1 } else { y }; let era = y.div_euclid(400); let yoe = y - era * 400; let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1; era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468 }
#[cfg_attr(not(windows), allow(dead_code))]
fn city(c: &str) -> Option<(&'static str, &'static str)> {
    Some(match c { "Los Angeles" => ("Pacific Standard Time", "PT"), "Denver" => ("Mountain Standard Time", "MT"), "Chicago" => ("Central Standard Time", "CT"), "New York" => ("Eastern Standard Time", "ET"), "London" => ("GMT Standard Time", "UK"), "Paris" => ("Romance Standard Time", "CET"), "Tokyo" => ("Tokyo Standard Time", "JST"), "Sydney" => ("AUS Eastern Standard Time", "AET"), _ => return None })
}
#[cfg(test)]
mod tests { #[test] fn days() { assert_eq!(super::day_number(1970, 1, 1), 0); assert_eq!(super::day_number(2026, 12, 23), 20810); assert_eq!(super::day_number(2027, 1, 1) - super::day_number(2026, 12, 31), 1); } }
