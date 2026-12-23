//! Finds new versions on GitHub, downloads them and puts them in place of this one.
use crate::engine::Shared;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
pub const NOW: &str = env!("CARGO_PKG_VERSION");
pub const NEWS: &str = include_str!("../RELEASE_NOTES.md");
const REPO: &str = "KovaSmokes/phoenix-vr";
const FILE: &str = if cfg!(feature = "quest") { "PhoenixVR-Quest.apk" } else { "PhoenixVR.zip" };
const BIGGEST: u64 = 200 * 1024 * 1024;
static BUSY: AtomicBool = AtomicBool::new(false);
/// Set once the new version has been started, so this one closes.
pub static LEAVE: AtomicBool = AtomicBool::new(false);
#[derive(Default, Clone)]
pub struct Update { pub phase: &'static str, pub to: String, pub msg: String, pub notes: String, pub done: u64, pub total: u64, pub at: Option<Instant> }
impl Update {
    pub fn state(&self) -> Value { json!({ "phase": self.phase, "to": self.to, "msg": self.msg, "notes": self.notes, "done": self.done, "total": self.total, "ago": self.at.map(|t| t.elapsed().as_secs()) }) }
}
/// "v1.2.0" as numbers. Test releases have more after the numbers and are never offered.
fn numbers(v: &str) -> Option<[u32; 3]> {
    let mut p = v.trim().trim_start_matches('v').split('.');
    let n = [p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?];
    if p.next().is_some() { None } else { Some(n) }
}
fn newer(a: &str, b: &str) -> bool { matches!((numbers(a), numbers(b)), (Some(a), Some(b)) if a > b) }
fn hosts() -> (String, String) {
    #[cfg(feature = "update-mock")] if let Ok(u) = std::env::var("PHOENIX_UPDATE") { return (format!("{u}/latest"), format!("{u}/download/")); }
    (format!("https://api.github.com/repos/{REPO}/releases/latest"), format!("https://github.com/{REPO}/releases/download/"))
}
struct Found { to: String, notes: String, file: Option<(String, u64, String)> }
/// Reads GitHub's answer. A file only counts when it comes from this project and has a fingerprint to check it against.
fn read(v: &Value, from: &str) -> Option<Found> {
    let to = v["tag_name"].as_str()?.trim_start_matches('v').to_string();
    if numbers(&to).is_none() || v["draft"] == true || v["prerelease"] == true { return None; }
    let file = v["assets"].as_array().and_then(|a| a.iter().find(|x| x["name"] == FILE)).and_then(|x| {
        let (u, sum) = (x["browser_download_url"].as_str()?, x["digest"].as_str()?.strip_prefix("sha256:")?.to_lowercase());
        if !u.starts_with(from) || sum.len() != 64 { return None; }
        Some((u.to_string(), x["size"].as_u64()?, sum))
    });
    Some(Found { to, notes: v["body"].as_str().unwrap_or("").to_string(), file })
}
fn agent() -> ureq::Agent { crate::web::builder().timeout_connect(Duration::from_secs(12)).timeout_read(Duration::from_secs(30)).user_agent(concat!("PhoenixVR/", env!("CARGO_PKG_VERSION"))).build() }
fn plain(e: ureq::Error) -> String { match e { ureq::Error::Status(403 | 429, _) => "GitHub is busy. Try again in a while".into(), ureq::Error::Status(c, _) => format!("GitHub answered with an error ({c})"), _ => "Could not reach GitHub. Check your internet".into() } }
fn set(sh: &Shared, f: impl FnOnce(&mut Update)) { f(&mut sh.live.lock().unwrap().update); }
/// Checks, and carries on by itself when there is something new. `start` is the check made when the app opens.
pub fn check(sh: &Shared, start: bool) {
    if BUSY.swap(true, Ordering::SeqCst) { return; }
    let was = { let mut l = sh.live.lock().unwrap(); let w = l.update.clone(); if w.phase == "ready" { BUSY.store(false, Ordering::SeqCst); return; } if !(start && w.phase == "updated") { l.update = Update { phase: "checking", ..Default::default() }; } w };
    let sh = sh.clone();
    std::thread::spawn(move || {
        if let Err(e) = go(&sh, start, &was) {
            crate::log::write(&format!("update: {e}"));
            set(&sh, |u| { if !(start && u.phase == "updated") { u.phase = "error"; u.msg = e; u.at = Some(Instant::now()); } });
        }
        BUSY.store(false, Ordering::SeqCst);
    });
}
fn go(sh: &Shared, start: bool, was: &Update) -> Result<(), String> {
    let (ask, from) = hosts();
    let a = agent();
    let v: Value = a.get(&ask).set("Accept", "application/vnd.github+json").call().map_err(plain)?.into_json().map_err(|_| "GitHub sent something unexpected".to_string())?;
    let f = read(&v, &from).ok_or("GitHub sent something unexpected")?;
    if !newer(&f.to, NOW) {
        crate::log::write(&format!("update: {NOW} is the latest"));
        set(sh, |u| if start && was.phase == "updated" { *u = was.clone() } else { *u = Update { phase: "latest", at: Some(Instant::now()), ..Default::default() } });
        return Ok(());
    }
    let Some((url, size, sum)) = f.file else {
        crate::log::write(&format!("update: {} has no {FILE}", f.to));
        set(sh, |u| *u = Update { phase: "latest", msg: format!("Version {} is out, but its download is not ready yet", f.to), at: Some(Instant::now()), ..Default::default() });
        return Ok(());
    };
    if size == 0 || size > BIGGEST { return Err("The download has an unexpected size".into()); }
    crate::log::write(&format!("update: found {}, downloading", f.to));
    set(sh, |u| *u = Update { phase: "downloading", to: f.to.clone(), notes: f.notes, total: size, ..Default::default() });
    let dir = crate::log::dir().join("update"); let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not save the download: {e}"))?;
    let got = dir.join(FILE);
    download(sh, &a, &url, size, &sum, &got).inspect_err(|_| { let _ = std::fs::remove_dir_all(&dir); })?;
    #[cfg(feature = "quest")] { set(sh, |u| u.phase = "ready"); crate::log::write("update: ready to install"); let _ = got; }
    #[cfg(not(feature = "quest"))] {
        set(sh, |u| u.phase = "installing");
        let r = swap(&got).and_then(|(exe, undo)| std::process::Command::new(&exe).arg("--updated").current_dir(exe.parent().unwrap_or(Path::new("."))).spawn().map(|_| ()).map_err(|e| { back(&undo); format!("The new version did not start: {e}") }));
        let _ = std::fs::remove_dir_all(&dir);
        r?;
        crate::log::write(&format!("update: {} is in place, closing {NOW}", f.to));
        LEAVE.store(true, Ordering::SeqCst);
    }
    Ok(())
}
fn download(sh: &Shared, a: &ureq::Agent, url: &str, size: u64, sum: &str, to: &Path) -> Result<(), String> {
    let mut r = a.get(url).call().map_err(plain)?.into_reader().take(size + 1);
    let mut out = std::fs::File::create(to).map_err(|e| format!("Could not save the download: {e}"))?;
    let (mut h, mut n, mut b) = (Sha256::new(), 0u64, vec![0u8; 64 * 1024]);
    loop {
        let k = r.read(&mut b).map_err(|_| "The download stopped before it finished".to_string())?;
        if k == 0 { break; }
        out.write_all(&b[..k]).map_err(|e| format!("Could not save the download: {e}"))?;
        h.update(&b[..k]); n += k as u64; set(sh, |u| u.done = n.min(size));
    }
    let _ = out.sync_all();
    if n != size { return Err("The download stopped before it finished".into()); }
    if h.finalize().iter().map(|x| format!("{x:02x}")).collect::<String>() != sum { return Err("The download did not match the one on GitHub, so it was thrown away".into()); }
    Ok(())
}
/// The files in a zip. Folders are dropped, so nothing can land outside the app's own folder.
fn unzip(z: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    let two = |i: usize| Some(u16::from_le_bytes(z.get(i..i + 2)?.try_into().ok()?) as usize);
    let four = |i: usize| Some(u32::from_le_bytes(z.get(i..i + 4)?.try_into().ok()?) as usize);
    let end = (0..=z.len().checked_sub(22)?).rev().take(66000).find(|i| z[*i..].starts_with(b"PK\x05\x06"))?;
    let (count, mut at, mut all) = (two(end + 10)?, four(end + 16)?, vec![]);
    for _ in 0..count {
        if !z.get(at..)?.starts_with(b"PK\x01\x02") { return None; }
        let (how, crc, packed, full, name, more, note, start) = (two(at + 10)?, four(at + 16)?, four(at + 20)?, four(at + 24)?, two(at + 28)?, two(at + 30)?, two(at + 32)?, four(at + 42)?);
        let path = std::str::from_utf8(z.get(at + 46..at + 46 + name)?).ok()?.to_string();
        at += 46 + name + more + note;
        if path.ends_with('/') { continue; }
        let base = path.rsplit(['/', '\\']).next()?.to_string();
        if base.is_empty() || base.starts_with('.') || base.contains(':') || full as u64 > BIGGEST { return None; }
        let from = start + 30 + two(start + 26)? + two(start + 28)?;
        let raw = z.get(from..from.checked_add(packed)?)?;
        let mut body = Vec::with_capacity(full);
        match how { 0 => body.extend_from_slice(raw), 8 => { flate2::read::DeflateDecoder::new(raw).take(full as u64 + 1).read_to_end(&mut body).ok()?; } _ => return None }
        let mut c = flate2::Crc::new(); c.update(&body);
        if body.len() != full || c.sum() as usize != crc { return None; }
        all.push((base, body));
    }
    Some(all)
}
type Undo = Vec<(PathBuf, Option<PathBuf>)>;
fn old(p: &Path) -> PathBuf { let mut n = p.file_name().unwrap_or_default().to_os_string(); n.push(".old"); p.with_file_name(n) }
/// Puts every file back the way it was.
fn back(u: &Undo) { for (now, was) in u.iter().rev() { let _ = std::fs::remove_file(now); if let Some(w) = was { if let Err(e) = std::fs::rename(w, now) { crate::log::write(&format!("update: could not put {} back: {e}", now.display())); } } } }
/// Windows lets a running program be renamed but not deleted. So the old files step aside, the new ones take their place,
/// and the new version deletes the old ones when it starts.
#[cfg_attr(feature = "quest", allow(dead_code))]
fn swap(zip: &Path) -> Result<(PathBuf, Undo), String> {
    let files = std::fs::read(zip).ok().and_then(|z| unzip(&z)).ok_or("The download could not be opened")?;
    if !files.iter().any(|(n, b)| n == "PhoenixVR.exe" && b.starts_with(b"MZ")) { return Err("The download has no app in it".into()); }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("no folder")?.to_path_buf();
    let stuck = |e: std::io::Error| if e.kind() == std::io::ErrorKind::PermissionDenied { "Windows did not let Phoenix VR change its own folder. Move the folder somewhere like Documents and try again".to_string() } else { format!("Could not replace the old files: {e}") };
    // Everything is written next to the app first, so a full disk or a locked folder stops it before anything is touched.
    let new = |n: &str| dir.join(format!("{n}.new"));
    for (n, b) in &files { if let Err(e) = std::fs::write(new(n), b) { for (n, _) in &files { let _ = std::fs::remove_file(new(n)); } return Err(stuck(e)); } }
    let mut undo: Undo = vec![];
    for (n, _) in &files {
        // Some people rename the app, and shortcuts should keep working.
        let to = if n == "PhoenixVR.exe" { exe.clone() } else { dir.join(n) };
        let was = old(&to); let _ = std::fs::remove_file(&was);
        let r = (|| { if to.exists() { std::fs::rename(&to, &was)?; undo.push((to.clone(), Some(was.clone()))); } else { undo.push((to.clone(), None)); } std::fs::rename(new(n), &to) })();
        if let Err(e) = r { back(&undo); for (n, _) in &files { let _ = std::fs::remove_file(new(n)); } return Err(stuck(e)); }
    }
    Ok((exe, undo))
}
/// Deletes what the old version left behind, and tells the window when this is the first start of a newer one.
pub fn begin(sh: &Shared) {
    let note = crate::log::dir().join("version.txt");
    let was = std::fs::read_to_string(&note).unwrap_or_default();
    if was.trim() != NOW { let _ = std::fs::write(&note, NOW); }
    if newer(NOW, &was) { crate::log::write(&format!("update: {} became {NOW}", was.trim())); set(sh, |u| { u.phase = "updated"; }); }
    let _ = std::fs::remove_dir_all(crate::log::dir().join("update"));
    let sh = sh.clone();
    std::thread::spawn(move || {
        #[cfg(not(feature = "quest"))] sweep();
        std::thread::sleep(Duration::from_secs(4));
        if sh.settings.lock().unwrap().auto_update { check(&sh, true); }
    });
}
/// Only ever removes the app's own files, by name.
#[cfg(not(feature = "quest"))]
fn sweep() {
    let Ok(exe) = std::env::current_exe() else { return }; let Some(dir) = exe.parent() else { return };
    let mut left: Vec<PathBuf> = ["WebView2Loader.dll", "openvr_api.dll", "README.txt", "LICENSES.txt"].iter().map(|n| old(&dir.join(n))).chain([old(&exe)]).filter(|p| p.exists()).collect();
    if left.is_empty() { return; }
    for _ in 0..40 { left.retain(|p| std::fs::remove_file(p).is_err() && p.exists()); if left.is_empty() { crate::log::write("update: old version deleted"); return; } std::thread::sleep(Duration::from_millis(500)); }
    crate::log::write(&format!("update: {} old files could not be deleted yet", left.len()));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn versions() {
        assert!(newer("1.10.0", "1.9.9") && newer("v2.0.0", "1.9.9") && !newer("1.1.1", "1.1.1") && !newer("1.0.0", "1.1.1") && !newer("1.2.0-test.1", "1.1.1") && !newer("", "1.0.0") && !newer("1.1.1", ""));
        let d = "https://github.com/KovaSmokes/phoenix-vr/releases/download/"; let sum = "a".repeat(64);
        let one = |url: &str, digest: &str| read(&json!({"tag_name":"v1.2.0","body":"x","assets":[{"name":FILE,"size":5,"digest":digest,"browser_download_url":url}]}), d).unwrap().file;
        assert!(one(&format!("{d}v1.2.0/{FILE}"), &format!("sha256:{sum}")).is_some());
        assert!(one("https://example.com/PhoenixVR.zip", &format!("sha256:{sum}")).is_none()); assert!(one(&format!("{d}v1.2.0/{FILE}"), "").is_none());
        assert!(read(&json!({"tag_name":"v1.2.0","prerelease":true}), d).is_none()); assert!(read(&json!({"message":"Not Found"}), d).is_none());
    }
    #[test] fn zips() {
        // One stored file, "a/b.txt" holding "hi", made by hand.
        let mut c = flate2::Crc::new(); c.update(b"hi"); let crc = c.sum().to_le_bytes(); let name = b"a/b.txt";
        let mut z = b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0".to_vec(); z.extend(crc); z.extend([2, 0, 0, 0, 2, 0, 0, 0, 7, 0, 0, 0]); z.extend(name); z.extend(b"hi"); let dir = z.len() as u32;
        z.extend(b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0"); z.extend(crc); z.extend([2, 0, 0, 0, 2, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]); z.extend(name); let n = z.len() as u32 - dir;
        z.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0"); z.extend(n.to_le_bytes()); z.extend(dir.to_le_bytes()); z.extend([0, 0]);
        assert_eq!(unzip(&z).unwrap(), vec![("b.txt".to_string(), b"hi".to_vec())]);
        let mut bad = z.clone(); bad[38] = b'x'; assert!(unzip(&bad).is_none()); assert!(unzip(b"nope").is_none()); assert!(unzip(&z[..z.len() - 30]).is_none());
    }
}
