#[must_use]
pub fn decide(names: &[u64], name: u64) -> bool {
    for at in 0..names.len() {
        if names[at] == name {
            return true;
        }
    }
    false
}
