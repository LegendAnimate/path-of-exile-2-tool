//! path-of-exile-2-tool weights table (build uk4c-4aef8f).

pub const BUILD: &str = "uk4c-4aef8f";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 7),
    ("misc", 4),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// fb48-d27c
# 3h6e9c
