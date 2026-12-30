use rusqlite::{Connection, params};

use crate::domain::entities::movie::format_utc_now;
use crate::errors::{AppError, AppResult};

/// Represents a single immutable, versioned SQL schema migration.
struct Migration {
    version: u32,
    name: &'static str,
    sql: &'static str,
}

/// Ordered registry of all schema migrations compiled into the binary.
const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "001_initial_schema",
    sql: include_str!("migrations/001_initial_schema.sql"),
}];

/// Ensures the `schema_migrations` ledger table exists and atomically applies
/// all pending migrations in ascending version order.
pub fn run_migrations(conn: &mut Connection) -> AppResult<u32> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version    INTEGER PRIMARY KEY NOT NULL,
            name       TEXT    NOT NULL,
            applied_at TEXT    NOT NULL
        );",
    )
    .map_err(|err| AppError::database(format!("Failed to initialize schema_migrations: {err}")))?;

    let mut current_version = current_schema_version(conn)?;

    for migration in MIGRATIONS {
        if migration.version <= current_version {
            continue;
        }

        let tx = conn.transaction().map_err(|err| {
            AppError::database(format!(
                "Failed to begin transaction for migration {}: {err}",
                migration.name
            ))
        })?;

        tx.execute_batch(migration.sql).map_err(|err| {
            AppError::database(format!(
                "Failed to execute migration {}: {err}",
                migration.name
            ))
        })?;

        let applied_at = format_utc_now();
        {
            let mut stmt = tx
                .prepare("INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, ?3)")
                .map_err(|err| {
                    AppError::database(format!(
                        "Failed to prepare migration record insert for {}: {err}",
                        migration.name
                    ))
                })?;

            stmt.execute(params![migration.version, migration.name, applied_at])
                .map_err(|err| {
                    AppError::database(format!(
                        "Failed to record migration {}: {err}",
                        migration.name
                    ))
                })?;
        }

        tx.commit().map_err(|err| {
            AppError::database(format!(
                "Failed to commit migration {}: {err}",
                migration.name
            ))
        })?;

        current_version = migration.version;
    }

    Ok(current_version)
}

/// Queries the highest applied schema migration version using a prepared statement.
pub fn current_schema_version(conn: &Connection) -> AppResult<u32> {
    let mut stmt = conn
        .prepare("SELECT COALESCE(MAX(version), 0) FROM schema_migrations")
        .map_err(|err| {
            AppError::database(format!("Failed to prepare schema version query: {err}"))
        })?;

    let version: u32 = stmt
        .query_row([], |row| row.get(0))
        .map_err(|err| AppError::database(format!("Failed to read schema version: {err}")))?;

    Ok(version)
}
