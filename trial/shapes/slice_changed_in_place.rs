pub fn decide(held: &mut [u64], at: usize, unit: u64) -> bool {
    if at >= held.len() {
        return false;
    }
    held[at] = unit;
    true
}
