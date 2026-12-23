//! Graphics card readings. NVIDIA cards answer through their own library. Every other card is read through
//! Windows itself, and AMD's driver adds temperature, power and fan speed.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Reading { pub name: String, pub load: Option<u32>, pub temp: Option<u32>, pub vram: Option<(f64, f64)>, pub watt: Option<u32>, pub fan: Option<u32> }
pub fn short_gpu(n: &str) -> String {
    let n = n.replace("(R)", "").replace("(TM)", "").replace("NVIDIA", "").replace("GeForce", "").replace("AMD", "").replace("Intel", "");
    let mut w: Vec<&str> = n.split_whitespace().collect();
    if w.len() > 2 && w[0] == "Radeon" { w.remove(0); }
    if w.len() > 2 && w.last() == Some(&"Graphics") { w.pop(); }
    w.join(" ")
}
/// How busy the card is: the work of every program is added up for each engine, and the busiest engine counts.
/// Windows names them like `pid_12_luid_0x00000000_0x0000C5F5_phys_0_eng_3_engtype_3D`.
#[cfg_attr(not(windows), allow(dead_code))]
fn busiest(rows: &[(String, f64)], luid: &str) -> Option<u32> {
    let mut e = std::collections::HashMap::<&str, f64>::new();
    for (n, v) in rows { if let Some(i) = n.find(luid) { *e.entry(&n[i..]).or_default() += v; } }
    e.values().cloned().reduce(f64::max).map(|v| v.round().clamp(0.0, 100.0) as u32)
}
#[cfg(windows)]
pub use windows_side::Reader;
#[cfg(windows)]
mod windows_side {
    use super::*;
    use std::ffi::{c_char, c_void, CStr};
    use windows::core::{w, PCWSTR, PWSTR};
    use windows::Wdk::Graphics::Direct3D::*;
    use windows::Win32::Foundation::LUID;
    use windows::Win32::Graphics::Dxgi::*;
    use windows::Win32::System::Performance::*;
    const GB: f64 = 1073741824.0;
    pub struct Reader { nvml: Option<nvml_wrapper::Nvml>, card: Option<Card>, count: Option<Counters>, amd: Option<Amd>, looked: u32, #[cfg(feature = "gpu-check")] checked: u32 }
    struct Card { name: String, vendor: u32, device: u32, luid: LUID, total: f64, key: String }
    impl Reader {
        pub fn new() -> Reader {
            Reader { nvml: nvml_wrapper::Nvml::init().ok(), card: None, count: None, amd: None, looked: 0, #[cfg(feature = "gpu-check")] checked: 0 }
        }
        pub fn read(&mut self) -> Reading {
            let own = self.nvml.as_ref().and_then(nvidia);
            #[cfg(feature = "gpu-check")] self.check(&own);
            own.unwrap_or_else(|| self.windows())
        }
        /// Test builds only: for the first few seconds, reads the card both ways and writes them down to compare.
        #[cfg(feature = "gpu-check")]
        fn check(&mut self, own: &Option<Reading>) {
            self.checked += 1;
            if self.checked > 15 { return; }
            let w = self.windows();
            if self.checked % 5 == 0 {
                let say = |r: &Reading| { let n = |v: Option<u32>| v.map(|v| v.to_string()).unwrap_or("none".into()); format!("{}, load {}%, vram {}, temp {}C", r.name, n(r.load), r.vram.map(|v| format!("{:.1} of {:.1} GB", v.0, v.1)).unwrap_or("none".into()), n(r.temp)) };
                crate::log::write(&format!("card check {} of 3, NVIDIA way: {}", self.checked / 5, own.as_ref().map(say).unwrap_or("not available".into())));
                crate::log::write(&format!("card check {} of 3, AMD and Intel way: {}", self.checked / 5, say(&w)));
                if own.is_some() && self.checked == 15 { self.count = None; self.card = None; }
            }
        }
        fn windows(&mut self) -> Reading {
            // Looks again now and then, in case a driver was updated or a card was switched on.
            if self.looked % 120 == 0 { self.look(); }
            self.looked += 1;
            let Some(c) = &self.card else { return Default::default() };
            let mut r = Reading { name: short_gpu(&c.name), temp: warmth(c.luid), ..Default::default() };
            if let Some(q) = &self.count { let (load, used) = q.read(&c.key); r.load = load; r.vram = used.filter(|_| c.total > 0.0).map(|u| (u / GB, c.total / GB)); }
            if let Some(a) = &self.amd { a.read(&mut r); }
            r
        }
        fn look(&mut self) {
            let c = cards().into_iter().max_by(|a, b| a.total.total_cmp(&b.total));
            let new = c.as_ref().map(|c| &c.key) != self.card.as_ref().map(|c| &c.key);
            if new || self.count.is_none() { self.count = c.as_ref().and_then(|_| Counters::new()); }
            if new {
                self.amd = c.as_ref().filter(|c| c.vendor == 0x1002).and_then(|c| match Amd::new(&c.name, c.device) { Ok(a) => Some(a), Err(e) => { crate::log::write(&format!("AMD driver readings unavailable: {e}")); None } });
                crate::log::write(&match &c { Some(c) => format!("graphics card: {}{}{}", c.name, if self.count.is_some() { "" } else { ", no Windows counters" }, if self.amd.is_some() { ", AMD driver" } else { "" }), None => "no graphics card found".into() });
            }
            self.card = c;
        }
    }
    fn nvidia(n: &nvml_wrapper::Nvml) -> Option<Reading> {
        use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
        let d = n.device_by_index(0).ok()?;
        Some(Reading { name: short_gpu(&d.name().unwrap_or_default()), load: d.utilization_rates().ok().map(|u| u.gpu), temp: d.temperature(TemperatureSensor::Gpu).ok(), vram: d.memory_info().ok().map(|m| (m.used as f64 / GB, m.total as f64 / GB)), watt: d.power_usage().ok().map(|w| w / 1000), fan: d.fan_speed(0).ok() })
    }
    fn cards() -> Vec<Card> {
        let mut v = vec![];
        unsafe {
            let Ok(f) = CreateDXGIFactory1::<IDXGIFactory1>() else { return v };
            let mut i = 0;
            while let Ok(a) = f.EnumAdapters1(i) {
                i += 1;
                let Ok(d) = a.GetDesc1() else { continue };
                if d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 { continue; }
                let n = d.Description.iter().position(|c| *c == 0).unwrap_or(d.Description.len());
                v.push(Card { name: String::from_utf16_lossy(&d.Description[..n]).trim().into(), vendor: d.VendorId, device: d.DeviceId, luid: d.AdapterLuid, total: d.DedicatedVideoMemory as f64, key: format!("luid_0x{:08X}_0x{:08X}", d.AdapterLuid.HighPart, d.AdapterLuid.LowPart) });
            }
        }
        v
    }
    /// The temperature Windows shows in Task Manager.
    fn warmth(luid: LUID) -> Option<u32> {
        unsafe {
            let mut o = D3DKMT_OPENADAPTERFROMLUID { AdapterLuid: luid, ..Default::default() };
            if D3DKMTOpenAdapterFromLuid(&mut o).is_err() { return None; }
            let mut p = D3DKMT_ADAPTER_PERFDATA::default();
            let mut q = D3DKMT_QUERYADAPTERINFO { hAdapter: o.hAdapter, Type: KMTQAITYPE_ADAPTERPERFDATA, pPrivateDriverData: &mut p as *mut _ as *mut c_void, PrivateDriverDataSize: size_of::<D3DKMT_ADAPTER_PERFDATA>() as u32 };
            let ok = D3DKMTQueryAdapterInfo(&mut q).is_ok();
            let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: o.hAdapter });
            Some(p.Temperature / 10).filter(|t| ok && (1..150).contains(t))
        }
    }
    struct Counters { q: PDH_HQUERY, load: PDH_HCOUNTER, mem: PDH_HCOUNTER }
    impl Counters {
        fn new() -> Option<Counters> {
            unsafe {
                let mut c = Counters { q: Default::default(), load: Default::default(), mem: Default::default() };
                if PdhOpenQueryW(PCWSTR::null(), 0, &mut c.q) != 0 { return None; }
                if PdhAddEnglishCounterW(c.q, w!("\\GPU Engine(*)\\Utilization Percentage"), 0, &mut c.load) != 0 { return None; }
                let _ = PdhAddEnglishCounterW(c.q, w!("\\GPU Adapter Memory(*)\\Dedicated Usage"), 0, &mut c.mem);
                PdhCollectQueryData(c.q);
                Some(c)
            }
        }
        fn read(&self, key: &str) -> (Option<u32>, Option<f64>) {
            unsafe { if PdhCollectQueryData(self.q) != 0 { return (None, None); } }
            let used: Vec<f64> = rows(self.mem).into_iter().filter(|r| r.0.contains(key)).map(|r| r.1).collect();
            (busiest(&rows(self.load), key), if used.is_empty() { None } else { Some(used.iter().sum()) })
        }
    }
    impl Drop for Counters { fn drop(&mut self) { unsafe { if !self.q.is_invalid() { PdhCloseQuery(self.q); } } } }
    fn rows(c: PDH_HCOUNTER) -> Vec<(String, f64)> {
        unsafe {
            if c.is_invalid() { return vec![]; }
            let (mut size, mut n) = (0u32, 0u32);
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut n, None) != PDH_MORE_DATA || size == 0 { return vec![]; }
            // Whole items, so the start is aligned for them.
            let mut b: Vec<PDH_FMT_COUNTERVALUE_ITEM_W> = vec![Default::default(); size as usize / size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>() + 1];
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut n, Some(b.as_mut_ptr())) != 0 { return vec![]; }
            b.iter().take(n as usize).filter(|i| i.FmtValue.CStatus <= PDH_CSTATUS_NEW_DATA).map(|i| (PWSTR(i.szName.0).to_string().unwrap_or_default(), i.FmtValue.Anonymous.doubleValue)).collect()
        }
    }
    // AMD Display Library, laid out as in adl_structures.h.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Info { size: i32, index: i32, udid: [c_char; 256], bus: i32, dev: i32, func: i32, vendor: i32, name: [c_char; 256], display: [c_char; 256], present: i32, exist: i32, path: [c_char; 256], path_ext: [c_char; 256], pnp: [c_char; 256], os_display: i32 }
    #[repr(C)]
    struct Log { size: i32, sensors: [[i32; 2]; 256] }
    type Ctx = *mut c_void;
    type Query = unsafe extern "system" fn(Ctx, i32, *mut Log) -> i32;
    struct Amd { lib: libloading::os::windows::Library, ctx: Ctx, index: i32, query: Query }
    unsafe extern "system" fn give(n: i32) -> *mut c_void { let l = std::alloc::Layout::from_size_align(n.max(1) as usize, 16).unwrap(); unsafe { std::alloc::alloc_zeroed(l) as *mut c_void } }
    impl Amd {
        fn new(card: &str, device: u32) -> Result<Amd, String> {
            unsafe {
                // Only from the Windows folder, where the driver puts it.
                let lib = libloading::os::windows::Library::load_with_flags("atiadlxx.dll", 0x800).map_err(|e| e.to_string())?;
                let f = |n: &[u8]| lib.get::<*const c_void>(n).map(|s| *s).map_err(|e| e.to_string());
                let create: unsafe extern "system" fn(unsafe extern "system" fn(i32) -> *mut c_void, i32, *mut Ctx) -> i32 = std::mem::transmute(f(b"ADL2_Main_Control_Create\0")?);
                let count: unsafe extern "system" fn(Ctx, *mut i32) -> i32 = std::mem::transmute(f(b"ADL2_Adapter_NumberOfAdapters_Get\0")?);
                let info: unsafe extern "system" fn(Ctx, *mut Info, i32) -> i32 = std::mem::transmute(f(b"ADL2_Adapter_AdapterInfo_Get\0")?);
                let query: Query = std::mem::transmute(f(b"ADL2_New_QueryPMLogData_Get\0")?);
                let mut ctx: Ctx = std::ptr::null_mut();
                if create(give, 1, &mut ctx) != 0 { return Err("could not start".into()); }
                let mut a = Amd { lib, ctx, index: -1, query };
                let mut n = 0;
                if count(ctx, &mut n) != 0 || !(1..=250).contains(&n) { return Err("no cards listed".into()); }
                let mut v: Vec<Info> = vec![std::mem::zeroed(); n as usize];
                if info(ctx, v.as_mut_ptr(), (size_of::<Info>() * v.len()) as i32) != 0 { return Err("no card details".into()); }
                let mut fit: Vec<&Info> = v.iter().collect();
                // The same card Windows picked, by its hardware ID and then its name, so a processor's own graphics aren't read instead.
                let id = format!("DEV_{device:04X}"); let text = |s: &[c_char; 256]| CStr::from_ptr(s.as_ptr()).to_string_lossy().trim().to_string();
                fit.sort_by_key(|i| (!text(&i.pnp).to_uppercase().contains(&id), text(&i.name) != card, i.present == 0));
                for i in fit { a.index = i.index; let mut r = Reading::default(); a.read(&mut r); if r != Reading::default() { return Ok(a); } }
                Err("this card does not share readings".into())
            }
        }
        fn read(&self, r: &mut Reading) {
            let mut d = Log { size: size_of::<Log>() as i32, sensors: [[0; 2]; 256] };
            if unsafe { (self.query)(self.ctx, self.index, &mut d) } != 0 { return; }
            let get = |ids: &[usize], lo: i32, hi: i32| ids.iter().find_map(|&i| { let [ok, v] = d.sensors[i]; if ok != 0 && (lo..=hi).contains(&v) { Some(v as u32) } else { None } });
            // Edge, then the graphics part, then the hot spot. Whole chip power, then whole board.
            if let Some(v) = get(&[8, 28, 27], 1, 150) { r.temp = Some(v); }
            if let Some(v) = get(&[19], 0, 100) { r.load = Some(v); }
            if let Some(v) = get(&[23, 73], 1, 1500) { r.watt = Some(v); }
            if let Some(v) = get(&[15], 0, 100) { r.fan = Some(v); }
        }
    }
    impl Drop for Amd { fn drop(&mut self) { unsafe { if let Ok(f) = self.lib.get::<unsafe extern "system" fn(Ctx) -> i32>(b"ADL2_Main_Control_Destroy\0") { f(self.ctx); } } } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cards() {
        for (a, b) in [("NVIDIA GeForce RTX 5080", "RTX 5080"), ("AMD Radeon RX 7800 XT", "RX 7800 XT"), ("AMD Radeon(TM) Graphics", "Radeon Graphics"), ("AMD Radeon VII", "Radeon VII"), ("Radeon RX 580 Series", "RX 580 Series"), ("Intel(R) Arc(TM) B580 Graphics", "Arc B580"), ("Intel(R) UHD Graphics 770", "UHD Graphics 770")] { assert_eq!(short_gpu(a), b); }
        let r = |n: &str, v: f64| (n.to_string(), v); let k = "luid_0x00000000_0x0000C5F5";
        let rows = [r("pid_1_luid_0x00000000_0x0000C5F5_phys_0_eng_0_engtype_3D", 30.4), r("pid_2_luid_0x00000000_0x0000C5F5_phys_0_eng_0_engtype_3D", 21.0), r("pid_2_luid_0x00000000_0x0000C5F5_phys_0_eng_1_engtype_Copy", 40.0), r("pid_2_luid_0x00000000_0x0000AAAA_phys_0_eng_0_engtype_3D", 99.0)];
        assert_eq!(busiest(&rows, k), Some(51)); assert_eq!(busiest(&rows[3..], k), None); assert_eq!(busiest(&[r("pid_1_luid_0x00000000_0x0000C5F5_phys_0_eng_0_engtype_3D", 130.0)], k), Some(100));
    }
}
