#[must_use]
pub fn decide(holder: u64, unit: u64) -> bool {
    holder == 0 || holder == unit
}
