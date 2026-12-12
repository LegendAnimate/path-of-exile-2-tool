//! path-of-exile-2-tool weights table (build uk4c-4aef8f).

pub const BUILD: &str = "uk4c-4aef8f";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 7),
    ("misc", 8),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// qnzy-6ecd
# p7egpw
