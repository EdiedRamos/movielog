/// Value object summarizing the health of the local SQLite database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseHealth {
    pub connected: bool,
    pub schema_version: u32,
    pub journal_mode: String,
}
