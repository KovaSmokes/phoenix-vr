use std::io::Write;
use std::path::PathBuf;
pub fn dir() -> PathBuf {
    let base = std::env::var_os("PHOENIX_DATA").map(PathBuf::from).or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("PhoenixVR"))).unwrap_or_else(|| PathBuf::from("phoenix-data"));
    let _ = std::fs::create_dir_all(&base);
    base
}
pub fn write(msg: &str) {
    let p = dir().join("log.txt");
    if std::fs::metadata(&p).map(|m| m.len() > 512 * 1024).unwrap_or(false) { let _ = std::fs::rename(&p, dir().join("log-old.txt")); }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p) { let _ = writeln!(f, "{} {}", crate::win::stamp(), msg); }
}
