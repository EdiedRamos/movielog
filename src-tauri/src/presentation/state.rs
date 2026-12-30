use std::sync::Arc;

use crate::application::use_cases::HealthCheckUseCase;

/// Application state managed by Tauri and injected into thin presentation commands.
pub struct AppState {
    health_check_use_case: Arc<HealthCheckUseCase>,
}

impl AppState {
    pub fn new(health_check_use_case: Arc<HealthCheckUseCase>) -> Self {
        Self {
            health_check_use_case,
        }
    }

    pub fn health_check_use_case(&self) -> &HealthCheckUseCase {
        self.health_check_use_case.as_ref()
    }
}
