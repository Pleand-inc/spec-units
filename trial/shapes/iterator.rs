#[must_use]
pub fn decide(names: &[u64], name: u64) -> bool {
    names.iter().any(|one| *one == name)
}
