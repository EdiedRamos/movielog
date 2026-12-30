use uuid::Uuid;

use crate::errors::{AppError, AppResult};

const MAX_REQUEST_ID_LEN: usize = 64;
const MAX_SETTING_KEY_LEN: usize = 64;

/// Validates an optional client-supplied correlation/request ID.
/// Treats all frontend input as untrusted: rejects control characters,
/// whitespace, oversized payloads, and unexpected punctuation.
pub fn validate_optional_request_id(raw: Option<String>) -> AppResult<Option<String>> {
    let Some(value) = raw else {
        return Ok(None);
    };

    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation("Request ID cannot be blank when provided."));
    }

    if trimmed.len() > MAX_REQUEST_ID_LEN {
        return Err(AppError::validation(format!(
            "Request ID exceeds maximum length of {MAX_REQUEST_ID_LEN} characters."
        )));
    }

    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(AppError::validation(
            "Request ID may only contain ASCII letters, digits, hyphens, and underscores.",
        ));
    }

    Ok(Some(trimmed.to_string()))
}

/// Validates that an untrusted identifier string is a canonical UUID v4.
#[allow(dead_code)]
pub fn validate_uuid_v4(raw: &str, field_name: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    let parsed = Uuid::parse_str(trimmed)
        .map_err(|_| AppError::validation(format!("{field_name} must be a valid UUID.")))?;

    if parsed.get_version_num() != 4 {
        return Err(AppError::validation(format!("{field_name} must be a UUID v4.")));
    }

    Ok(parsed.to_string())
}

/// Validates a setting key against a strict allowlist (`[a-z0-9._-]`, max 64 chars).
#[allow(dead_code)]
pub fn validate_setting_key(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_SETTING_KEY_LEN {
        return Err(AppError::validation(format!(
            "Setting key must be between 1 and {MAX_SETTING_KEY_LEN} characters."
        )));
    }

    if !trimmed
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_' || c == '-')
    {
        return Err(AppError::validation(
            "Setting key may only contain lowercase letters, digits, dots, underscores, and hyphens.",
        ));
    }

    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_request_id_and_none() {
        assert!(matches!(validate_optional_request_id(None), Ok(None)));
        assert!(matches!(
            validate_optional_request_id(Some("hc_2026-12-30_01".to_string())),
            Ok(Some(_))
        ));
    }

    #[test]
    fn rejects_malicious_or_oversized_request_id() {
        assert!(validate_optional_request_id(Some("   ".to_string())).is_err());
        assert!(validate_optional_request_id(Some("req; DROP TABLE movies;".to_string())).is_err());
        assert!(validate_optional_request_id(Some("a".repeat(65))).is_err());
    }

    #[test]
    fn validates_uuid_v4_and_setting_keys() {
        let valid_uuid = Uuid::new_v4().to_string();
        assert!(validate_uuid_v4(&valid_uuid, "movieId").is_ok());
        assert!(validate_uuid_v4("not-a-uuid", "movieId").is_err());

        assert!(validate_setting_key("ui.theme_mode").is_ok());
        assert!(validate_setting_key("INVALID KEY!").is_err());
    }
}
