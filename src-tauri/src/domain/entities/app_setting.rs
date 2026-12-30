use serde::{Deserialize, Serialize};

use crate::domain::entities::movie::format_utc_now;
use crate::errors::{AppError, AppResult};

/// Represents a persisted key-value application setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSetting {
    pub key: String,
    pub value: String,
    pub updated_at: String,
}

impl AppSetting {
    /// Creates a new validated [`AppSetting`] with an ISO-8601 UTC timestamp.
    pub fn new(key: String, value: String) -> AppResult<Self> {
        let trimmed_key = key.trim();
        if trimmed_key.is_empty() {
            return Err(AppError::validation("Setting key cannot be empty."));
        }

        Ok(Self {
            key: trimmed_key.to_string(),
            value,
            updated_at: format_utc_now(),
        })
    }
}
