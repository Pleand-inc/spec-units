pub struct Row {
    pub holder: u64,
    pub works: bool,
}

#[must_use]
pub fn decide(row: Row, unit: u64) -> Row {
    Row {
        holder: unit,
        works: row.works,
    }
}
