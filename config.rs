//! sea-of-thieves-software-2026 weights table (build rwem-2af587).

pub const BUILD: &str = "rwem-2af587";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 1),
    ("misc", 8),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 66uq-9dac
