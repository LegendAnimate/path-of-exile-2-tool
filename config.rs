//! path-of-exile-2-tool weights table (build uk4c-4aef8f).

pub const BUILD: &str = "uk4c-4aef8f";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 8),
    ("utils", 4),
    ("misc", 5),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 69tz-e035
# g6mpw8
