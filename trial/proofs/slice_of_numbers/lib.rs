#[must_use]
pub fn decide(leaned_on: &[u64], name: u64) -> bool {
    let mut at = 0;
    while at < leaned_on.len() {
        if leaned_on[at] == name {
            return false;
        }
        at += 1;
    }
    true
}
