//! Turns live values and the user's templates into the one message VRChat shows.
use std::collections::HashMap;
pub type Vals = HashMap<String, String>;
pub const LIMIT: usize = 144;
pub const LINES: usize = 9;
/// Lines, also an empty one at the end.
pub fn rows(t: &str) -> usize { if t.is_empty() { 0 } else { t.split('\n').count() } }
pub fn len(s: &str) -> usize { s.encode_utf16().count() }
/// Fills {tokens}. A token with no value also takes the joining word in front of it ("by", "in", "|", "-").
/// Returns nothing when the template has tokens but none of them has a value.
pub fn fill(tpl: &str, vals: &Vals) -> Option<String> {
    let (mut out, mut rest) = (String::new(), tpl);
    let (mut any, mut hit) = (false, false);
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let Some(j) = after.find('}') else { out.push_str(&rest[i..]); rest = ""; break; };
        let key = &after[..j];
        any = true;
        match vals.get(key) {
            Some(v) if !v.trim().is_empty() => { hit = true; out.push_str(v.trim()); }
            _ => {
                let t = out.trim_end().to_string();
                let cut = ["by", "in", "on", "-", "|", "/", "•", ",", "from"].iter().find(|w| t.ends_with(*w) && (t.len() == w.len() || t[..t.len() - w.len()].ends_with(' ')));
                if let Some(w) = cut { out = t[..t.len() - w.len()].to_string(); }
            }
        }
        rest = &after[j + 1..];
    }
    out.push_str(rest);
    if any && !hit { return None; }
    let s = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.is_empty() { None } else { Some(s) }
}
pub fn clip(s: &str, max: usize) -> String {
    if len(s) <= max { return s.to_string(); }
    let (mut o, mut n) = (String::new(), 0);
    for c in s.chars() { let w = c.len_utf16(); if n + w > max - 1 { break; } n += w; o.push(c); }
    format!("{}…", o.trim_end())
}
pub struct Built { pub text: String, pub parts: Vec<(String, String)>, pub dropped: Vec<String>, /// The frame around it has to do without its gaps.
    pub close: bool }
#[cfg(test)]
mod tests {
    use super::*;
    fn v(p: &[(&str, &str)]) -> Vals { p.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }
    #[test] fn fills() {
        assert_eq!(fill("♪ {song} by {artist}", &v(&[("song", "A"), ("artist", "B")])).unwrap(), "♪ A by B");
        assert_eq!(fill("♪ {song} by {artist} {lyric}", &v(&[("song", "Baby")])).unwrap(), "♪ Baby");
        assert_eq!(fill("♪ {song} by {artist}", &v(&[("song", "Stand by"), ("artist", "")])).unwrap(), "♪ Stand by");
        assert_eq!(fill("♪ {song}", &v(&[])), None);
        assert_eq!(fill("plain", &v(&[])).unwrap(), "plain");
        assert_eq!(fill("odd {song", &v(&[])).unwrap(), "odd {song");
    }
    #[test] fn clips() { assert_eq!(len(&clip(&"x".repeat(200), 144)), 144); assert_eq!(clip("ab", 5), "ab"); }
}
