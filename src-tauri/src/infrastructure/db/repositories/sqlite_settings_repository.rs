use rusqlite::{OptionalExtension, params};

use crate::domain::entities::AppSetting;
use crate::domain::repositories::SettingsRepository;
use crate::errors::{AppError, AppResult};
use crate::infrastructure::db::connection::SqlitePool;

/// SQLite implementation of [`SettingsRepository`] using strictly parameterized queries.
pub struct SqliteSettingsRepository {
    pool: SqlitePool,
}

impl SqliteSettingsRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl SettingsRepository for SqliteSettingsRepository {
    fn get(&self, key: &str) -> AppResult<Option<AppSetting>> {
        let conn = self.pool.get()?;
        let mut stmt = conn
            .prepare_cached("SELECT key, value, updated_at FROM app_settings WHERE key = ?1")
            .map_err(|err| AppError::database(format!("Failed to prepare setting lookup: {err}")))?;

        stmt.query_row(params![key], |row| {
            Ok(AppSetting {
                key: row.get(0)?,
                value: row.get(1)?,
                updated_at: row.get(2)?,
            })
        })
        .optional()
        .map_err(|err| AppError::database(format!("Failed to read app setting: {err}")))
    }

    fn upsert(&self, setting: &AppSetting) -> AppResult<()> {
        let conn = self.pool.get()?;
        let mut stmt = conn
            .prepare_cached(
                "INSERT INTO app_settings (key, value, updated_at)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(key) DO UPDATE SET
                     value = excluded.value,
                     updated_at = excluded.updated_at",
            )
            .map_err(|err| AppError::database(format!("Failed to prepare setting upsert: {err}")))?;

        stmt.execute(params![setting.key, setting.value, setting.updated_at])
            .map_err(|err| AppError::database(format!("Failed to upsert app setting: {err}")))?;

        Ok(())
    }

    fn delete(&self, key: &str) -> AppResult<bool> {
        let conn = self.pool.get()?;
        let mut stmt = conn
            .prepare_cached("DELETE FROM app_settings WHERE key = ?1")
            .map_err(|err| AppError::database(format!("Failed to prepare setting delete: {err}")))?;

        let affected = stmt
            .execute(params![key])
            .map_err(|err| AppError::database(format!("Failed to delete app setting: {err}")))?;

        Ok(affected > 0)
    }
}
