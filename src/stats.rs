use crate::engine::Shared;
use std::time::{Duration, Instant};
use sysinfo::{Networks, ProcessRefreshKind, ProcessesToUpdate, System};
pub fn short_cpu(n: &str) -> String {
    let n = n.replace("(R)", "").replace("(TM)", "").replace("(tm)", "").replace("Intel", "").replace("AMD", "").replace(" CPU", "").replace("Core", "").replace(" Processor", "");
    let n = n.split('@').next().unwrap_or("").to_string();
    n.split_whitespace().filter(|w| !w.ends_with("-Core") && !w.ends_with("Gen") && !(w.ends_with("th") && w.starts_with(|c: char| c.is_ascii_digit())) && !w.ends_with("-")).collect::<Vec<_>>().join(" ")
}
pub fn run(sh: Shared) {
    let mut s = System::new();
    #[cfg(windows)]
    let (cpu_name, mut before) = (short_cpu(&crate::win::cpu_name()), crate::win::cpu_times());
    #[cfg(not(windows))]
    let cpu_name = short_cpu("Intel(R) Core(TM) i9-14900K");
    let mut nets = Networks::new_with_refreshed_list();
    let mut last = Instant::now();
    let (mut best, mut total) = (0.0f64, 0.0f64);
    #[cfg(windows)]
    let mut card = crate::gpu::Reader::new();
    let mut tick = 0u32;
    loop {
        std::thread::sleep(Duration::from_secs(1));
        #[cfg(windows)]
        let cpu = { let t = crate::win::cpu_times(); let r = before.zip(t).and_then(|(a, b)| { let (i, n) = (b.0.saturating_sub(a.0), b.1.saturating_sub(a.1)); if n == 0 { None } else { Some(100.0 - i.min(n) as f32 * 100.0 / n as f32) } }); before = t; r };
        #[cfg(not(windows))]
        let cpu = Some(12.0f32);
        s.refresh_memory();
        nets.refresh(true);
        let dt = last.elapsed().as_secs_f64().max(0.2);
        last = Instant::now();
        let busiest = nets.iter().filter(|(n, _)| !n.to_lowercase().contains("loopback") && n.as_str() != "lo").max_by_key(|(_, d)| d.total_received());
        #[cfg(windows)]
        let g = card.read();
        #[cfg(not(windows))]
        let g = crate::gpu::Reading::default();
        if tick % 3 == 0 {
            s.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
            let has = |n: &str| s.processes().values().any(|p| p.name().to_string_lossy().eq_ignore_ascii_case(n));
            let (vr, vrc, other) = (has("vrserver.exe"), has("VRChat.exe"), has("MagicChatbox.exe"));
            let progs = crate::hub::progs(&has);
            let mut l = sh.live.lock().unwrap(); l.x.hub.progs = progs;
            l.vr = vr; l.vrchat = vrc || l.app.eq_ignore_ascii_case("vrchat"); l.other = other;
        }
        tick += 1;
        let mut l = sh.live.lock().unwrap();
        let t = &mut l.stats;
        t.cpu_name = cpu_name.clone();
        t.cpu = cpu;
        t.ram = Some(s.used_memory() as f64 / 1073741824.0);
        t.gpu_name = g.name; t.gpu = g.load; t.gpu_temp = g.temp; t.vram = g.vram.map(|x| x.0); t.vram_total = g.vram.map(|x| x.1); t.gpu_watt = g.watt; t.gpu_fan = g.fan; t.ram_total = Some(s.total_memory() as f64 / 1073741824.0);
        if let Some((_, d)) = busiest { best = best.max(d.received() as f64 * 8.0 / dt / 1e6); total += d.received() as f64 / 1073741824.0; }
        t.best = best; t.total = total;
        t.down = busiest.map(|(_, d)| d.received() as f64 * 8.0 / dt / 1e6);
        t.up = busiest.map(|(_, d)| d.transmitted() as f64 * 8.0 / dt / 1e6);
    }
}
#[cfg(test)]
mod tests {
    #[test] fn names() {
        assert_eq!(super::short_cpu("Intel(R) Core(TM) i9-14900K"), "i9-14900K"); assert_eq!(super::short_cpu("AMD Ryzen 7 5800X 8-Core Processor"), "Ryzen 7 5800X"); assert_eq!(super::short_cpu("12th Gen Intel(R) Core(TM) i5-12400F @ 2.50GHz"), "i5-12400F");
    }
}
