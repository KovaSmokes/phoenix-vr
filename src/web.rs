use crate::live::{parse_lrc, Wx};
use crate::settings::Weather;
use serde_json::Value;
use std::time::Duration;
pub fn builder() -> ureq::AgentBuilder {
    let b = ureq::AgentBuilder::new();
    #[cfg(feature = "quest")] let b = b.resolver(crate::quest::find);
    b
}
fn get(url: &str, q: &[(&str, &str)]) -> Result<Value, String> {
    let agent = builder().timeout(Duration::from_secs(12)).user_agent(concat!("PhoenixVR/", env!("CARGO_PKG_VERSION"))).build();
    let mut r = agent.get(url);
    for (k, v) in q { r = r.query(k, v); }
    r.call().map_err(|e| match e { ureq::Error::Status(c, _) => format!("status {c}"), e => format!("no connection ({:?})", e.kind()) })?.into_json().map_err(|e| e.to_string())
}
pub fn towns(name: &str) -> Result<Vec<Value>, String> {
    let mut p = name.splitn(2, ',');
    let city = p.next().unwrap_or("").trim();
    let more = p.next().unwrap_or("").trim().to_lowercase();
    let v = get("https://geocoding-api.open-meteo.com/v1/search", &[("name", city), ("count", "20"), ("language", "en")])?;
    Ok(pick_towns(&v, &more))
}
const STATES: &str = "al:alabama ak:alaska az:arizona ar:arkansas ca:california co:colorado ct:connecticut de:delaware fl:florida ga:georgia hi:hawaii id:idaho il:illinois in:indiana ia:iowa ks:kansas ky:kentucky la:louisiana me:maine md:maryland ma:massachusetts mi:michigan mn:minnesota ms:mississippi mo:missouri mt:montana ne:nebraska nv:nevada nh:new_hampshire nj:new_jersey nm:new_mexico ny:new_york nc:north_carolina nd:north_dakota oh:ohio ok:oklahoma or:oregon pa:pennsylvania ri:rhode_island sc:south_carolina sd:south_dakota tn:tennessee tx:texas ut:utah vt:vermont va:virginia wa:washington wv:west_virginia wi:wisconsin wy:wyoming";
pub fn pick_towns(v: &Value, more: &str) -> Vec<Value> {
    let full = STATES.split(' ').find_map(|s| s.strip_prefix(&format!("{more}:"))).map(|s| s.replace('_', " ")).unwrap_or_else(|| more.to_string());
    let s = |r: &Value, k: &str| r[k].as_str().unwrap_or("").to_string();
    v["results"].as_array().map(|a| a.iter().filter_map(|r| {
        let (region, country) = (s(r, "admin1"), s(r, "country"));
        if !more.is_empty() && !region.to_lowercase().contains(&full) && !country.to_lowercase().contains(&full) && s(r, "country_code").to_lowercase() != more { return None; }
        let label = [s(r, "name"), region, country].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ");
        Some(serde_json::json!({ "label": label, "lat": r["latitude"].as_f64()?, "lon": r["longitude"].as_f64()? }))
    }).take(6).collect()).unwrap_or_default()
}
fn sky(code: u64) -> &'static str {
    match code { 0 => "clear", 1 => "mostly clear", 2 => "partly cloudy", 3 => "cloudy", 45 | 48 => "foggy", 51..=57 => "drizzle", 61..=67 | 80..=82 => "rain", 71..=77 | 85 | 86 => "snow", 95..=99 => "thunderstorm", _ => "" }
}
pub fn weather(w: &Weather) -> Result<Wx, String> {
    let v = get("https://api.open-meteo.com/v1/forecast", &[("latitude", &w.lat.to_string()), ("longitude", &w.lon.to_string()), ("current", "temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m,is_day")])?;
    read_weather(&v)
}
pub fn read_weather(v: &Value) -> Result<Wx, String> {
    let c = &v["current"];
    let n = |k: &str| c[k].as_f64();
    let (code, day) = (c["weather_code"].as_u64().unwrap_or(999), c["is_day"].as_u64() != Some(0));
    let icon = match code { 0 | 1 => if day { "☀" } else { "🌙" }, 2 | 3 => "☁", 45 | 48 => "🌫", 51..=67 | 80..=82 => "🌧", 71..=77 | 85 | 86 => "❄", 95..=99 => "⛈", _ => "" };
    Ok(Wx { temp: Some(n("temperature_2m").ok_or("no reading")?), feels: n("apparent_temperature"), sky: sky(code), icon, wind: n("wind_speed_10m"), humidity: n("relative_humidity_2m"), err: String::new() })
}
/// Strips the extras video sites put in titles, so the lyrics search has a chance.
pub fn clean(title: &str) -> String {
    let mut o = String::new();
    let mut depth = 0;
    for c in title.chars() { match c { '(' | '[' => depth += 1, ')' | ']' => depth = (depth - 1).max(0), _ if depth == 0 => o.push(c), _ => {} } }
    let o = o.split_whitespace().collect::<Vec<_>>().join(" ");
    if o.is_empty() { title.to_string() } else { o }
}
/// Looks in the person's own folder for "Artist - Song.lrc" or "Song.lrc".
/// Looks a song up in Apple's and Deezer's public catalogs. Neither needs an account.
pub fn explicit(title: &str, artist: &str) -> bool {
    let (t, a) = (clean(title), artist.split([',', ';', '&']).next().unwrap_or("").trim().to_string());
    if a.is_empty() { return false; }
    let one = get("https://itunes.apple.com/search", &[("term", &format!("{a} {t}")), ("entity", "song"), ("limit", "10")]).map(|v| said(&v["results"], &t, &a)).unwrap_or(false);
    one || get("https://api.deezer.com/search", &[("q", &format!("artist:\"{a}\" track:\"{t}\"")), ("limit", "10")]).map(|v| said(&v["data"], &t, &a)).unwrap_or(false)
}
/// Only counts a result with the same name and artist.
fn said(v: &Value, title: &str, artist: &str) -> bool {
    let k = |x: &str| clean(x).to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    v.as_array().map(|l| l.iter().any(|x| {
        let t = x["trackName"].as_str().or(x["title"].as_str()).unwrap_or(""); let a = x["artistName"].as_str().or(x["artist"]["name"].as_str()).unwrap_or("");
        k(t) == k(title) && k(a).contains(&k(artist)) && !k(artist).is_empty() && (x["trackExplicitness"] == "explicit" || x["explicit_lyrics"] == true)
    })).unwrap_or(false)
}
#[cfg(test)]
#[test] fn explicit_marks() {
    let v = serde_json::json!([{"trackName":"Loud Song (feat. B)","artistName":"Some Band","trackExplicitness":"explicit"},{"title":"Calm Song","artist":{"name":"Some Band"},"explicit_lyrics":false},{"title":"Other","artist":{"name":"Some Band"},"explicit_lyrics":true}]);
    assert!(said(&v, "Loud Song", "Some Band") && said(&v, "Other", "some band") && !said(&v, "Calm Song", "Some Band") && !said(&v, "Loud Song", "Nobody") && !said(&Value::Null, "x", "y"));
}
pub fn own_lyrics(dir: &str, title: &str, artist: &str) -> Option<Vec<(f64, String)>> {
    let t = clean(title).to_lowercase();
    let a = artist.trim_end_matches(" - Topic").to_lowercase();
    let want = [format!("{a} - {t}"), t.clone(), format!("{t} - {a}")];
    let f = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| p.extension().map(|x| x.eq_ignore_ascii_case("lrc")).unwrap_or(false) && p.file_stem().map(|s| want.contains(&s.to_string_lossy().to_lowercase())).unwrap_or(false))?;
    let v = parse_lrc(&String::from_utf8_lossy(&std::fs::read(f).ok()?));
    if v.is_empty() { None } else { Some(v) }
}
/// Words that mark another version of a song, like "Remastered 2011" or "Live at Home".
fn version(t: &str) -> bool { let t = t.to_lowercase(); ["remaster", "remix", "live", "version", "edit", "mono", "stereo", "acoustic", "demo", "bonus", "deluxe", "instrumental", "sped up", "slowed", "mix"].iter().any(|w| t.contains(w)) }
/// What to search for: the song as it is named, then without the version in its name.
fn names(title: &str, artist: &str, exact: bool) -> [(String, String); 2] {
    let artist = artist.trim_end_matches(" - Topic").trim();
    // Drops only the bracketed bits that say nothing about which version it is.
    let mut t = String::new();
    let mut rest = title;
    while let Some(i) = rest.find(['(', '[']) {
        t.push_str(&rest[..i]);
        let Some(j) = rest[i..].find([')', ']']) else { break };
        let bit = &rest[i..i + j + 1]; if version(bit) { t.push_str(bit); }
        rest = &rest[i + j + 1..];
        if !rest.contains(['(', '[']) { break; }
    }
    if !rest.contains(['(', '[']) { t.push_str(rest); }
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    let t = if t.is_empty() { title.to_string() } else { t };
    let squash = |x: &str| x.to_lowercase().replace(' ', "");
    let (t, a) = match t.split_once(" - ") {
        Some((x, y)) if !version(y) && (!exact || (!artist.is_empty() && squash(x).contains(&squash(artist)))) => (y.trim().to_string(), x.trim().to_string()),
        _ => (t, artist.to_string()),
    };
    let plain = clean(&t);
    let plain = match plain.rsplit_once(" - ") { Some((x, y)) if version(y) => x.trim().to_string(), _ => plain };
    let first = a.split(", ").next().unwrap_or("").to_string();
    [(t, a), (plain, first)]
}
pub fn lyrics(title: &str, artist: &str, dur: f64, within: f64, again: bool, exact: bool) -> Result<Vec<(f64, String)>, String> {
    let n = names(title, artist, exact);
    for (i, (t, a)) in n.iter().enumerate() {
        if i == 1 && (!again || n[0] == n[1]) { break; }
        // The plain name can belong to several versions, so its length has to be close.
        let within = if i == 1 { within.min(5.0) } else { within };
        let v = get("https://lrclib.net/api/search", &[("track_name", t), ("artist_name", a)])?;
        let off = |r: &Value| if dur > 1.0 { (r["duration"].as_f64().unwrap_or(9999.0) - dur).abs() } else { 0.0 };
        let best = v.as_array().and_then(|l| l.iter().filter(|r| r["syncedLyrics"].as_str().map(|s| !s.is_empty()).unwrap_or(false)).min_by(|x, y| off(x).total_cmp(&off(y))));
        if let Some(r) = best.filter(|r| off(r) < within) { return Ok(parse_lrc(r["syncedLyrics"].as_str().unwrap_or(""))); }
    }
    Ok(vec![])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn web() {
        let v = serde_json::json!({"results":[{"name":"Holton","admin1":"Michigan","country":"United States","country_code":"US","latitude":43.4,"longitude":-86.0},{"name":"Holton","admin1":"Kansas","country":"United States","country_code":"US","latitude":39.4,"longitude":-95.7}]});
        assert_eq!(pick_towns(&v, "mi").len(), 1); assert_eq!(pick_towns(&v, "").len(), 2); assert_eq!(pick_towns(&v, "us").len(), 2); assert!(pick_towns(&serde_json::json!({}), "").is_empty());
        let w = read_weather(&serde_json::json!({"current":{"temperature_2m":-2.2,"weather_code":0,"is_day":0}})).unwrap(); assert_eq!((w.icon, w.sky), ("🌙", "clear")); assert!(read_weather(&serde_json::json!({})).is_err());
        assert_eq!(clean("Song (Official Video) [4K]"), "Song"); assert_eq!(clean("(Intro)"), "(Intro)");
        let n = |t: &str, a: &str, e: bool| { let [x, y] = names(t, a, e); (x.0, x.1, y.0, y.1) }; let s = |a: &str, b: &str, c: &str, d: &str| (a.to_string(), b.to_string(), c.to_string(), d.to_string());
        assert_eq!(n("Night Drive - Remastered 2011", "Someone, Friend", true), s("Night Drive - Remastered 2011", "Someone, Friend", "Night Drive", "Someone"));
        assert_eq!(n("Someone - Night Drive (Official Video)", "SomeoneVEVO", false), s("Night Drive", "Someone", "Night Drive", "Someone"));
        assert_eq!(n("Night Drive (Big Remix) [Audio]", "Someone", true), s("Night Drive (Big Remix)", "Someone", "Night Drive", "Someone")); assert_eq!(n("One - Two", "Someone", true).0, "One - Two"); assert_eq!(n("(Intro)", "Someone", true).0, "(Intro)"); assert_eq!(n("Odd (name", "X", true).0, "Odd");
    }
}
