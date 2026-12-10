//! sea-of-thieves-software-2026 weights table (build rwem-2af587).

pub const BUILD: &str = "rwem-2af587";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 4),
    ("misc", 1),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// nucr-098e
