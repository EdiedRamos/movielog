use crate::domain::entities::DatabaseHealth;
use crate::domain::repositories::HealthRepository;
use crate::errors::{AppError, AppResult};
use crate::infrastructure::db::connection::SqlitePool;
use crate::infrastructure::db::migrations::current_schema_version;

/// SQLite implementation of [`HealthRepository`] using prepared statements.
pub struct SqliteHealthRepository {
    pool: SqlitePool,
}

impl SqliteHealthRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl HealthRepository for SqliteHealthRepository {
    fn check_health(&self) -> AppResult<DatabaseHealth> {
        let conn = self.pool.get()?;

        let mut ping_stmt = conn
            .prepare_cached("SELECT 1")
            .map_err(|err| AppError::database(format!("Failed to prepare health probe: {err}")))?;
        let probe: i32 = ping_stmt
            .query_row([], |row| row.get(0))
            .map_err(|err| AppError::database(format!("Failed to execute health probe: {err}")))?;

        let journal_mode: String = conn
            .pragma_query_value(None, "journal_mode", |row| row.get(0))
            .map_err(|err| AppError::database(format!("Failed to query journal_mode: {err}")))?;

        let schema_version = current_schema_version(&conn)?;

        Ok(DatabaseHealth {
            connected: probe == 1,
            schema_version,
            journal_mode,
        })
    }
}
