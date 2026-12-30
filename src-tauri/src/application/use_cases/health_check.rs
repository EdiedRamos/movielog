use std::sync::Arc;

use crate::application::dto::{HealthCheckResponse, HealthStatus};
use crate::domain::entities::movie::format_utc_now;
use crate::domain::repositories::HealthRepository;
use crate::errors::AppResult;

/// Use case responsible for verifying SQLite connectivity and returning safe runtime diagnostics.
pub struct HealthCheckUseCase {
    health_repository: Arc<dyn HealthRepository>,
    safe_app_data_dir: String,
}

impl HealthCheckUseCase {
    pub fn new(health_repository: Arc<dyn HealthRepository>, safe_app_data_dir: String) -> Self {
        Self {
            health_repository,
            safe_app_data_dir,
        }
    }

    /// Executes the health check against the configured repository.
    pub fn execute(&self, request_id: Option<String>) -> AppResult<HealthCheckResponse> {
        let db_health = self.health_repository.check_health()?;
        let status = if db_health.connected && db_health.schema_version > 0 {
            HealthStatus::Healthy
        } else {
            HealthStatus::Degraded
        };

        Ok(HealthCheckResponse {
            status,
            database_connected: db_health.connected,
            schema_version: db_health.schema_version,
            journal_mode: db_health.journal_mode,
            app_data_dir: self.safe_app_data_dir.clone(),
            checked_at_utc: format_utc_now(),
            request_id,
        })
    }
}
