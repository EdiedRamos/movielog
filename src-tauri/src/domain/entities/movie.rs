use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};

/// Represents a local `.mkv` movie tracked by MovieLog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Movie {
    pub id: String,
    pub title: String,
    pub file_path: String,
    pub duration_ms: i64,
    pub last_position_ms: i64,
    pub last_played_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Movie {
    /// Creates a new validated [`Movie`] entity with a fresh UUID v4 and UTC timestamps.
    pub fn new(title: String, file_path: String, duration_ms: i64) -> AppResult<Self> {
        let trimmed_title = title.trim();
        if trimmed_title.is_empty() {
            return Err(AppError::validation("Movie title cannot be empty."));
        }

        let trimmed_path = file_path.trim();
        if trimmed_path.is_empty() {
            return Err(AppError::validation("Movie file path cannot be empty."));
        }

        if duration_ms < 0 {
            return Err(AppError::validation("Movie duration cannot be negative."));
        }

        let now = format_utc_now();
        Ok(Self {
            id: Uuid::new_v4().to_string(),
            title: trimmed_title.to_string(),
            file_path: trimmed_path.to_string(),
            duration_ms,
            last_position_ms: 0,
            last_played_at: None,
            created_at: now.clone(),
            updated_at: now,
        })
    }
}

/// Formats the current UTC timestamp in canonical ISO-8601 format (`YYYY-MM-DDTHH:MM:SSZ`).
pub fn format_utc_now() -> String {
    let now: DateTime<Utc> = Utc::now();
    now.to_rfc3339_opts(SecondsFormat::Secs, true)
}
