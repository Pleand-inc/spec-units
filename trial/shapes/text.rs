#[must_use]
pub fn decide(one: &str, other: &str) -> bool {
    let left = one.as_bytes();
    let right = other.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut at = 0;
    while at < left.len() {
        if left[at] != right[at] {
            return false;
        }
        at += 1;
    }
    true
}
