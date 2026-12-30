use crate::domain::entities::DatabaseHealth;
use crate::errors::AppResult;

/// Domain contract for inspecting local storage connectivity and schema readiness.
pub trait HealthRepository: Send + Sync {
    /// Executes a lightweight liveness probe (`SELECT 1`) and returns current schema metadata.
    fn check_health(&self) -> AppResult<DatabaseHealth>;
}
