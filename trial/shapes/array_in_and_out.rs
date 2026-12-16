#[must_use]
pub fn decide(mut held: [u64; 8], at: usize, unit: u64) -> [u64; 8] {
    if at < 8 {
        held[at] = unit;
    }
    held
}
