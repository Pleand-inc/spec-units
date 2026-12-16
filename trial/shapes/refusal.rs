pub enum Refusal {
    Held { by: u64 },
    Gone,
}

pub fn decide(stands: bool, holder: u64, unit: u64) -> Result<u64, Refusal> {
    if !stands {
        return Err(Refusal::Gone);
    }
    if holder == 0 || holder == unit {
        return Ok(unit);
    }
    Err(Refusal::Held { by: holder })
}
