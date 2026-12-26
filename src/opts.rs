use serde_json::{Map, Value};
use std::sync::OnceLock;
pub const SCHEMA: &str = include_str!("../ui/options.json");
fn defaults() -> &'static Map<String, Value> {
    static D: OnceLock<Map<String, Value>> = OnceLock::new();
    D.get_or_init(|| {
        let v: Value = serde_json::from_str(SCHEMA).expect("options.json");
        let mut m = Map::new();
        for s in v.as_array().unwrap() { for g in s["groups"].as_array().unwrap() { for i in g["items"].as_array().unwrap() { let old = m.insert(i["k"].as_str().unwrap().into(), i["v"].clone()); assert!(old.is_none() || old.as_ref() == Some(&i["v"]), "two defaults: {}", i["k"]); } } }
        m
    })
}
/// Numbers stay between the smallest and the biggest the window offers.
pub fn limit(m: &mut Map<String, Value>) {
    let v: Value = serde_json::from_str(SCHEMA).expect("options.json");
    for i in v.as_array().into_iter().flatten().flat_map(|s| s["groups"].as_array().into_iter().flatten()).flat_map(|g| g["items"].as_array().into_iter().flatten()) {
        let (Some(lo), Some(hi), Some(x)) = (i["min"].as_f64(), i["max"].as_f64(), i["k"].as_str().and_then(|k| m.get_mut(k))) else { continue };
        if let Some(n) = x.as_f64() { if n < lo { *x = i["min"].clone(); } else if n > hi { *x = i["max"].clone(); } }
    }
}
#[derive(Clone, Copy)]
pub struct Opts<'a>(pub &'a Map<String, Value>);
impl<'a> Opts<'a> {
    fn get(&self, k: &str) -> &'a Value {
        let d = defaults().get(k).unwrap_or_else(|| panic!("no option {k}"));
        match self.0.get(k) { Some(v) if std::mem::discriminant(v) == std::mem::discriminant(d) => v, _ => d }
    }
    pub fn b(&self, k: &str) -> bool { self.get(k).as_bool().unwrap_or(false) }
    pub fn s(&self, k: &str) -> &'a str { self.get(k).as_str().unwrap_or("").trim() }
    pub fn n(&self, k: &str) -> f64 { self.get(k).as_f64().unwrap_or(0.0) }
    /// A label that its own switch can turn back into normal letters.
    pub fn lab(&self, k: &str, t: &str) -> String { if self.b(k) { self.l(t) } else { t.to_string() } }
    /// A label: small raised letters when that is switched on.
    pub fn l(&self, t: &str) -> String { if self.b("small") { small(t) } else { t.to_string() } }
}
pub fn small(t: &str) -> String {
    const A: &str = "abcdefghijklmnoprstuvwxyz0123456789%+-";
    const B: &str = "ᵃᵇᶜᵈᵉᶠᵍʰⁱʲᵏˡᵐⁿᵒᵖʳˢᵗᵘᵛʷˣʸᶻ⁰¹²³⁴⁵⁶⁷⁸⁹﹪⁺⁻";
    t.chars().flat_map(|c| c.to_lowercase()).map(|c| A.chars().position(|x| x == c).and_then(|i| B.chars().nth(i)).unwrap_or(c)).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn options() {
        let mut m = Map::new(); assert_eq!(small("i9 14900K 5%"), "ⁱ⁹ ¹⁴⁹⁰⁰ᵏ ⁵﹪"); assert!(Opts(&m).b("small")); assert_eq!(Opts(&m).n("a_sec"), 300.0);
        m.insert("small".into(), Value::from("oops")); m.insert("i_time".into(), Value::from("")); assert!(Opts(&m).b("small")); assert_eq!(Opts(&m).s("i_time"), "");
        assert_eq!("abcdefghijklmnoprstuvwxyz0123456789%+-".chars().count(), "ᵃᵇᶜᵈᵉᶠᵍʰⁱʲᵏˡᵐⁿᵒᵖʳˢᵗᵘᵛʷˣʸᶻ⁰¹²³⁴⁵⁶⁷⁸⁹﹪⁺⁻".chars().count());
    }
}
