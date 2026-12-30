use std::path::{Path, PathBuf};
use std::time::Duration;

use r2d2::{ManageConnection, Pool, PooledConnection};
use rusqlite::{Connection, OpenFlags};

use crate::errors::{AppError, AppResult};
use crate::infrastructure::db::migrations::run_migrations;

const DEFAULT_POOL_MAX_SIZE: u32 = 8;
const CONNECTION_TIMEOUT_SECS: u64 = 5;

#[derive(Debug, Clone)]
enum DatabaseTarget {
    File(PathBuf),
    InMemory,
}

/// Custom `r2d2` connection manager for `rusqlite` that enforces WAL mode,
/// foreign keys, and safe performance pragmas on every opened connection.
#[derive(Debug, Clone)]
pub struct SqliteConnectionManager {
    target: DatabaseTarget,
}

impl SqliteConnectionManager {
    fn file(path: PathBuf) -> Self {
        Self {
            target: DatabaseTarget::File(path),
        }
    }

    fn memory() -> Self {
        Self {
            target: DatabaseTarget::InMemory,
        }
    }

    fn configure_connection(&self, conn: &Connection) -> Result<(), rusqlite::Error> {
        conn.busy_timeout(Duration::from_millis(5_000))?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "temp_store", "MEMORY")?;

        if matches!(self.target, DatabaseTarget::File(_)) {
            conn.pragma_update(None, "journal_mode", "WAL")?;
        }

        Ok(())
    }
}

impl ManageConnection for SqliteConnectionManager {
    type Connection = Connection;
    type Error = rusqlite::Error;

    fn connect(&self) -> Result<Self::Connection, Self::Error> {
        let conn = match &self.target {
            DatabaseTarget::File(path) => Connection::open_with_flags(
                path,
                OpenFlags::SQLITE_OPEN_READ_WRITE
                    | OpenFlags::SQLITE_OPEN_CREATE
                    | OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )?,
            DatabaseTarget::InMemory => Connection::open_in_memory()?,
        };

        self.configure_connection(&conn)?;
        Ok(conn)
    }

    fn is_valid(&self, conn: &mut Self::Connection) -> Result<(), Self::Error> {
        let mut stmt = conn.prepare_cached("SELECT 1")?;
        let probe: i32 = stmt.query_row([], |row| row.get(0))?;
        if probe == 1 {
            Ok(())
        } else {
            Err(rusqlite::Error::InvalidQuery)
        }
    }

    fn has_broken(&self, _conn: &mut Self::Connection) -> bool {
        false
    }
}

/// Thread-safe SQLite connection pool wrapper.
#[derive(Clone)]
pub struct SqlitePool {
    pool: Pool<SqliteConnectionManager>,
}

impl SqlitePool {
    /// Opens a persistent file-backed SQLite database with WAL mode enabled
    /// and applies all pending versioned migrations.
    pub fn open_file(path: &Path) -> AppResult<Self> {
        let manager = SqliteConnectionManager::file(path.to_path_buf());
        let pool = Pool::builder()
            .max_size(DEFAULT_POOL_MAX_SIZE)
            .connection_timeout(Duration::from_secs(CONNECTION_TIMEOUT_SECS))
            .build(manager)
            .map_err(|err| AppError::database(format!("Failed to build SQLite pool: {err}")))?;

        let sqlite_pool = Self { pool };
        {
            let mut conn = sqlite_pool.get()?;
            run_migrations(&mut conn)?;
        }

        restrict_database_file_permissions(path)?;
        Ok(sqlite_pool)
    }

    /// Opens an isolated in-memory SQLite database (single shared pooled connection)
    /// and applies all versioned migrations. Designed for fast unit & integration tests.
    pub fn open_in_memory() -> AppResult<Self> {
        let manager = SqliteConnectionManager::memory();
        let pool = Pool::builder()
            .max_size(1)
            .connection_timeout(Duration::from_secs(CONNECTION_TIMEOUT_SECS))
            .build(manager)
            .map_err(|err| {
                AppError::database(format!("Failed to build in-memory SQLite pool: {err}"))
            })?;

        let sqlite_pool = Self { pool };
        {
            let mut conn = sqlite_pool.get()?;
            run_migrations(&mut conn)?;
        }

        Ok(sqlite_pool)
    }

    /// Checks out a pooled SQLite connection.
    pub fn get(&self) -> AppResult<PooledConnection<SqliteConnectionManager>> {
        self.pool
            .get()
            .map_err(|err| AppError::database(format!("Failed to acquire SQLite connection: {err}")))
    }
}

/// Applies owner-only (`0600`) permissions on Unix platforms for the SQLite database file.
fn restrict_database_file_permissions(path: &Path) -> AppResult<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path.exists() {
            let permissions = std::fs::Permissions::from_mode(0o600);
            std::fs::set_permissions(path, permissions).map_err(|err| {
                AppError::configuration(format!(
                    "Failed to apply restricted permissions to database file: {err}"
                ))
            })?;
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}
