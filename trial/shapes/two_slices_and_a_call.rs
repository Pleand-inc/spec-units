const WORKS: u64 = 2;

fn works(state: u64) -> bool {
    state == WORKS
}

#[must_use]
pub fn decide(leans: &[usize], states: &[u64]) -> bool {
    let mut at = 0;
    while at < leans.len() {
        let name = leans[at];
        if name >= states.len() {
            return false;
        }
        if !works(states[name]) {
            return false;
        }
        at += 1;
    }
    true
}
