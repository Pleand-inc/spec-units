#[must_use]
pub fn decide(names: &[u64], gone: u64) -> Vec<u64> {
    let mut stay = Vec::new();
    let mut at = 0;
    while at < names.len() {
        if names[at] != gone {
            stay.push(names[at]);
        }
        at += 1;
    }
    stay
}
