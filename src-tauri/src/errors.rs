use serde::Serialize;
use thiserror::Error;

/// Convenience result alias used across all backend layers.
pub type AppResult<T> = Result<T, AppError>;

/// Centralized application error type.
///
/// Internal infrastructure details (such as raw SQLite error messages or OS paths)
/// are intentionally withheld from [`Serialize`] output so the frontend only receives
/// controlled, user-safe error codes and messages.
#[derive(Debug, Error)]
pub enum AppError {
    /// Input supplied by the caller failed validation.
    #[error("Validation error: {message}")]
    Validation { message: String },

    /// Requested domain entity could not be found.
    #[error("{resource} not found")]
    NotFound { resource: String },

    /// Operation violated a uniqueness or state conflict constraint.
    #[error("Conflict: {message}")]
    Conflict { message: String },

    /// Local SQLite database failure (details kept internal).
    #[error("Database error: {internal}")]
    Database { internal: String },

    /// Application configuration or directory resolution failure (details kept internal).
    #[error("Configuration error: {internal}")]
    Configuration { internal: String },

    /// Unexpected internal error (details kept internal).
    #[error("Internal error: {internal}")]
    Internal { internal: String },
}

impl AppError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation {
            message: message.into(),
        }
    }

    pub fn not_found(resource: impl Into<String>) -> Self {
        Self::NotFound {
            resource: resource.into(),
        }
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict {
            message: message.into(),
        }
    }

    pub fn database(internal: impl Into<String>) -> Self {
        Self::Database {
            internal: internal.into(),
        }
    }

    pub fn configuration(internal: impl Into<String>) -> Self {
        Self::Configuration {
            internal: internal.into(),
        }
    }

    pub fn internal(internal: impl Into<String>) -> Self {
        Self::Internal {
            internal: internal.into(),
        }
    }

    /// Returns a stable machine-readable error code for the frontend.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation { .. } => "VALIDATION_ERROR",
            Self::NotFound { .. } => "NOT_FOUND",
            Self::Conflict { .. } => "CONFLICT",
            Self::Database { .. } => "DATABASE_ERROR",
            Self::Configuration { .. } => "CONFIGURATION_ERROR",
            Self::Internal { .. } => "INTERNAL_ERROR",
        }
    }

    /// Returns a sanitized message safe to display in the UI.
    pub fn safe_message(&self) -> String {
        match self {
            Self::Validation { message } => message.clone(),
            Self::NotFound { resource } => format!("{resource} was not found."),
            Self::Conflict { message } => message.clone(),
            Self::Database { .. } => {
                "A local database error occurred. Please try again.".to_string()
            }
            Self::Configuration { .. } => {
                "Application configuration could not be initialized.".to_string()
            }
            Self::Internal { .. } => {
                "An unexpected internal error occurred. Please try again.".to_string()
            }
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SerializedAppError {
    code: &'static str,
    message: String,
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        // Log internal error details strictly on the backend stderr, never across IPC.
        match self {
            Self::Database { internal }
            | Self::Configuration { internal }
            | Self::Internal { internal } => {
                eprintln!("[MovieLog][{}] {}", self.code(), internal);
            }
            Self::Validation { .. } | Self::NotFound { .. } | Self::Conflict { .. } => {}
        }

        let payload = SerializedAppError {
            code: self.code(),
            message: self.safe_message(),
        };
        payload.serialize(serializer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_error_redacts_internal_details_when_serialized() {
        let err = AppError::database("SQLITE_CORRUPT: /Users/secret/movielog.db page 42");
        let json = serde_json::to_string(&err);
        assert!(json.is_ok());
        if let Ok(serialized) = json {
            assert!(serialized.contains("DATABASE_ERROR"));
            assert!(!serialized.contains("SQLITE_CORRUPT"));
            assert!(!serialized.contains("/Users/secret"));
        }
    }

    #[test]
    fn validation_error_preserves_safe_message() {
        let err = AppError::validation("Request ID contains invalid characters.");
        let json = serde_json::to_string(&err);
        assert!(json.is_ok());
        if let Ok(serialized) = json {
            assert!(serialized.contains("VALIDATION_ERROR"));
            assert!(serialized.contains("Request ID contains invalid characters."));
        }
    }
}
