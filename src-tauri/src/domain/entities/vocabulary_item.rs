use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::entities::movie::format_utc_now;
use crate::errors::{AppError, AppResult};

/// Maximum mastery level supported by the spaced-repetition scale (`0..=5`).
pub const MAX_MASTERY_LEVEL: i32 = 5;

/// Represents a saved English word, phrasal verb, or expression linked to a movie scene.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VocabularyItem {
    pub id: String,
    pub movie_id: String,
    pub term: String,
    pub context_sentence: String,
    pub explanation: String,
    pub timestamp_ms: i64,
    pub mastery_level: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl VocabularyItem {
    /// Creates a new validated [`VocabularyItem`] entity with a fresh UUID v4 and UTC timestamps.
    pub fn new(
        movie_id: String,
        term: String,
        context_sentence: String,
        explanation: String,
        timestamp_ms: i64,
    ) -> AppResult<Self> {
        if Uuid::parse_str(&movie_id).is_err() {
            return Err(AppError::validation("Movie ID must be a valid UUID."));
        }

        let trimmed_term = term.trim();
        if trimmed_term.is_empty() {
            return Err(AppError::validation("Vocabulary term cannot be empty."));
        }

        if timestamp_ms < 0 {
            return Err(AppError::validation("Timestamp cannot be negative."));
        }

        let now = format_utc_now();
        Ok(Self {
            id: Uuid::new_v4().to_string(),
            movie_id,
            term: trimmed_term.to_string(),
            context_sentence: context_sentence.trim().to_string(),
            explanation: explanation.trim().to_string(),
            timestamp_ms,
            mastery_level: 0,
            created_at: now.clone(),
            updated_at: now,
        })
    }

    /// Validates that a mastery level lies within the allowed `0..=5` range.
    pub fn validate_mastery_level(level: i32) -> AppResult<i32> {
        if !(0..=MAX_MASTERY_LEVEL).contains(&level) {
            return Err(AppError::validation(format!(
                "Mastery level must be between 0 and {MAX_MASTERY_LEVEL}."
            )));
        }
        Ok(level)
    }
}
