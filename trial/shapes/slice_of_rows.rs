pub struct Lean {
    pub user: u64,
    pub on: u64,
}

#[must_use]
pub fn decide(leans: &[Lean], name: u64) -> bool {
    let mut at = 0;
    while at < leans.len() {
        if leans[at].on == name {
            return false;
        }
        at += 1;
    }
    true
}
