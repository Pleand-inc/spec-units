pub enum Verdict {
    Allowed,
    HeldByAnother,
    Gone,
}

#[must_use]
pub fn decide(stands: bool, holder: u64, unit: u64) -> Verdict {
    if !stands {
        return Verdict::Gone;
    }
    if holder == 0 || holder == unit {
        return Verdict::Allowed;
    }
    Verdict::HeldByAnother
}
