use rusqlite::{OptionalExtension, params};

use crate::domain::entities::Movie;
use crate::domain::repositories::MovieRepository;
use crate::errors::{AppError, AppResult};
use crate::infrastructure::db::connection::SqlitePool;

/// SQLite implementation of [`MovieRepository`] using strictly parameterized queries.
pub struct SqliteMovieRepository {
    pool: SqlitePool,
}

impl SqliteMovieRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl MovieRepository for SqliteMovieRepository {
    fn insert(&self, movie: &Movie) -> AppResult<()> {
        let conn = self.pool.get()?;
        let mut stmt = conn
            .prepare_cached(
                "INSERT INTO movies (
                    id, title, file_path, duration_ms, last_position_ms,
                    last_played_at, created_at, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )
            .map_err(|err| AppError::database(format!("Failed to prepare movie insert: {err}")))?;

        stmt.execute(params![
            movie.id,
            movie.title,
            movie.file_path,
            movie.duration_ms,
            movie.last_position_ms,
            movie.last_played_at,
            movie.created_at,
            movie.updated_at,
        ])
        .map_err(|err| map_sqlite_write_error("Movie", err))?;

        Ok(())
    }

    fn find_by_id(&self, id: &str) -> AppResult<Option<Movie>> {
        let conn = self.pool.get()?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT id, title, file_path, duration_ms, last_position_ms,
                        last_played_at, created_at, updated_at
                 FROM movies
                 WHERE id = ?1",
            )
            .map_err(|err| AppError::database(format!("Failed to prepare movie lookup: {err}")))?;

        stmt.query_row(params![id], map_movie_row)
            .optional()
            .map_err(|err| AppError::database(format!("Failed to query movie by id: {err}")))
    }

    fn list_all(&self) -> AppResult<Vec<Movie>> {
        let conn = self.pool.get()?;
        let mut stmt = conn
            .prepare_cached(
                "SELECT id, title, file_path, duration_ms, last_position_ms,
                        last_played_at, created_at, updated_at
                 FROM movies
                 ORDER BY updated_at DESC",
            )
            .map_err(|err| AppError::database(format!("Failed to prepare movie list: {err}")))?;

        let rows = stmt
            .query_map([], map_movie_row)
            .map_err(|err| AppError::database(format!("Failed to query movie list: {err}")))?;

        let mut movies = Vec::new();
        for row in rows {
            movies.push(
                row.map_err(|err| AppError::database(format!("Failed to decode movie row: {err}")))?,
            );
        }
        Ok(movies)
    }

    fn delete_by_id(&self, id: &str) -> AppResult<bool> {
        let conn = self.pool.get()?;
        let mut stmt = conn
            .prepare_cached("DELETE FROM movies WHERE id = ?1")
            .map_err(|err| AppError::database(format!("Failed to prepare movie delete: {err}")))?;

        let affected = stmt
            .execute(params![id])
            .map_err(|err| AppError::database(format!("Failed to delete movie: {err}")))?;

        Ok(affected > 0)
    }
}

fn map_movie_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Movie> {
    Ok(Movie {
        id: row.get(0)?,
        title: row.get(1)?,
        file_path: row.get(2)?,
        duration_ms: row.get(3)?,
        last_position_ms: row.get(4)?,
        last_played_at: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

fn map_sqlite_write_error(entity: &str, err: rusqlite::Error) -> AppError {
    if let rusqlite::Error::SqliteFailure(code, _) = &err {
        if code.code == rusqlite::ErrorCode::ConstraintViolation {
            return AppError::conflict(format!("{entity} violates a uniqueness or integrity constraint."));
        }
    }
    AppError::database(format!("Failed to persist {entity}: {err}"))
}
