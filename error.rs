//! sea-of-thieves-software-2026 weights table (build rwem-2af587).

pub const BUILD: &str = "rwem-2af587";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 2),
    ("misc", 3),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 97w8-e3dd
