use serde::{Deserialize, Serialize};

/// Optional validated input payload for the `health_check` command.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HealthCheckInput {
    /// Optional client-supplied correlation ID (alphanumeric, hyphens, underscores; max 64 chars).
    pub request_id: Option<String>,
}

/// High-level backend & database operational state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Healthy,
    Degraded,
}

/// Output DTO returned by the `health_check` use case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthCheckResponse {
    pub status: HealthStatus,
    pub database_connected: bool,
    pub schema_version: u32,
    pub journal_mode: String,
    pub app_data_dir: String,
    pub checked_at_utc: String,
    pub request_id: Option<String>,
}
