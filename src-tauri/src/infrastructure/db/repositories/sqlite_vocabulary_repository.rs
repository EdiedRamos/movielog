use rusqlite::params;

use crate::domain::entities::VocabularyItem;
use crate::domain::repositories::VocabularyRepository;
use crate::errors::{AppError, AppResult};
use crate::infrastructure::db::connection::SqlitePool;

/// SQLite implementation of [`VocabularyRepository`] using strictly parameterized queries.
pub struct SqliteVocabularyRepository {
    pool: SqlitePool,
}

impl SqliteVocabularyRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl VocabularyRepository for SqliteVocabularyRepository {
    fn insert(&self, item: &VocabularyItem) -> AppResult<()> {
        let conn = self.pool.get()?;
        let mut stmt = conn
            .prepare_cached(
                "INSERT INTO vocabulary_items (
                    id, movie_id, term, context_sentence, explanation,
                    timestamp_ms, mastery_level, created_at, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )
            .map_err(|err| {
                AppError::database(format!("Failed to prepare vocabulary insert: {err}"))
            })?;

        stmt.execute(params![
            item.id,
            item.movie_id,
            item.term,
            item.context_sentence,
            item.explanation,
            item.timestamp_ms,
            item.mastery_level,
            item.created_at,
            item.updated_at,
        ])
        .map_err(|err| {
            if let rusqlite::Error::SqliteFailure(code, _) = &err {
                if code.code == rusqlite::ErrorCode::ConstraintViolation {
                    return AppError::conflict(
                        "Vocabulary item violates a foreign key or integrity constraint.",
                    );
                }
            }
            AppError::database(format!("Failed to insert vocabulary item: {err}"))
        })?;

        Ok(())
    }

    fn find_by_movie_id(&self, movie_id: &str) -> AppResult<Vec<VocabularyItem>> {
        let conn = self.pool.get()?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT id, movie_id, term, context_sentence, explanation,
                        timestamp_ms, mastery_level, created_at, updated_at
                 FROM vocabulary_items
                 WHERE movie_id = ?1
                 ORDER BY timestamp_ms ASC",
            )
            .map_err(|err| {
                AppError::database(format!("Failed to prepare vocabulary query: {err}"))
            })?;

        let rows = stmt
            .query_map(params![movie_id], |row| {
                Ok(VocabularyItem {
                    id: row.get(0)?,
                    movie_id: row.get(1)?,
                    term: row.get(2)?,
                    context_sentence: row.get(3)?,
                    explanation: row.get(4)?,
                    timestamp_ms: row.get(5)?,
                    mastery_level: row.get(6)?,
                    created_at: row.get(7)?,
                    updated_at: row.get(8)?,
                })
            })
            .map_err(|err| AppError::database(format!("Failed to query vocabulary items: {err}")))?;

        let mut items = Vec::new();
        for row in rows {
            items.push(row.map_err(|err| {
                AppError::database(format!("Failed to decode vocabulary row: {err}"))
            })?);
        }
        Ok(items)
    }

    fn delete_by_id(&self, id: &str) -> AppResult<bool> {
        let conn = self.pool.get()?;
        let mut stmt = conn
            .prepare_cached("DELETE FROM vocabulary_items WHERE id = ?1")
            .map_err(|err| {
                AppError::database(format!("Failed to prepare vocabulary delete: {err}"))
            })?;

        let affected = stmt
            .execute(params![id])
            .map_err(|err| AppError::database(format!("Failed to delete vocabulary item: {err}")))?;

        Ok(affected > 0)
    }
}
