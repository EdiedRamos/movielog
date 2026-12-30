use tauri::State;

use crate::application::dto::{HealthCheckInput, HealthCheckResponse};
use crate::errors::AppResult;
use crate::presentation::state::AppState;
use crate::presentation::validation::validate_optional_request_id;

/// Thin Tauri command exposing system & SQLite health diagnostics.
///
/// Validates any untrusted input payload, delegates to [`HealthCheckUseCase`],
/// and returns a controlled serializable DTO.
#[tauri::command]
pub fn health_check(
    state: State<'_, AppState>,
    input: Option<HealthCheckInput>,
) -> AppResult<HealthCheckResponse> {
    let validated_request_id = validate_optional_request_id(input.and_then(|i| i.request_id))?;
    state.health_check_use_case().execute(validated_request_id)
}
