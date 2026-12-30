pub mod application;
pub mod domain;
pub mod errors;
pub mod infrastructure;
pub mod presentation;

use std::sync::Arc;

use tauri::Manager;

use crate::application::use_cases::HealthCheckUseCase;
use crate::infrastructure::config::AppPaths;
use crate::infrastructure::db::SqlitePool;
use crate::infrastructure::db::repositories::SqliteHealthRepository;
use crate::presentation::commands::health::health_check;
use crate::presentation::state::AppState;

/// Entry point for the Tauri v2 desktop application.
/// Wires Clean Architecture dependencies (Infrastructure -> Application -> Presentation).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .setup(|app| {
            let app_paths = AppPaths::resolve_from_app_handle(app.handle())
                .map_err(|err| Box::new(err) as Box<dyn std::error::Error>)?;

            let sqlite_pool = SqlitePool::open_file(app_paths.database_path())
                .map_err(|err| Box::new(err) as Box<dyn std::error::Error>)?;

            let health_repository = Arc::new(SqliteHealthRepository::new(sqlite_pool));
            let health_use_case = Arc::new(HealthCheckUseCase::new(
                health_repository,
                app_paths.safe_display_dir().to_string(),
            ));

            app.manage(AppState::new(health_use_case));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![health_check]);

    if let Err(err) = builder.run(tauri::generate_context!()) {
        eprintln!("[MovieLog][FATAL] Failed to launch Tauri application: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::application::dto::HealthStatus;
    use crate::application::use_cases::HealthCheckUseCase;
    use crate::domain::entities::{AppSetting, Movie, VocabularyItem};
    use crate::domain::repositories::{MovieRepository, SettingsRepository, VocabularyRepository};
    use crate::infrastructure::config::AppPaths;
    use crate::infrastructure::db::SqlitePool;
    use crate::infrastructure::db::migrations::run_migrations;
    use crate::infrastructure::db::repositories::{
        SqliteHealthRepository, SqliteMovieRepository, SqliteSettingsRepository,
        SqliteVocabularyRepository,
    };

    #[test]
    fn in_memory_sqlite_initializes_schema_and_passes_health_check()
    -> Result<(), Box<dyn std::error::Error>> {
        let pool = SqlitePool::open_in_memory()?;

        // Verify migrations are idempotent when executed again.
        {
            let mut conn = pool.get()?;
            let version = run_migrations(&mut conn)?;
            assert_eq!(version, 1);
        }

        let health_repo = Arc::new(SqliteHealthRepository::new(pool));
        let use_case = HealthCheckUseCase::new(
            health_repo,
            "~/Library/Application Support/com.movielog.app".to_string(),
        );

        let response = use_case.execute(Some("test_probe_01".to_string()))?;
        assert_eq!(response.status, HealthStatus::Healthy);
        assert!(response.database_connected);
        assert_eq!(response.schema_version, 1);
        assert_eq!(response.request_id.as_deref(), Some("test_probe_01"));
        assert!(!response.checked_at_utc.is_empty());

        Ok(())
    }

    #[test]
    fn file_backed_sqlite_enables_wal_mode() -> Result<(), Box<dyn std::error::Error>> {
        let temp_dir = std::env::temp_dir().join(format!("movielog_test_{}", uuid::Uuid::new_v4()));
        let paths = AppPaths::from_base_dir(temp_dir.clone())?;
        let pool = SqlitePool::open_file(paths.database_path())?;

        let health_repo = Arc::new(SqliteHealthRepository::new(pool));
        let use_case = HealthCheckUseCase::new(health_repo, paths.safe_display_dir().to_string());

        let response = use_case.execute(None)?;
        assert_eq!(response.status, HealthStatus::Healthy);
        assert_eq!(response.journal_mode.to_lowercase(), "wal");
        assert_eq!(response.schema_version, 1);

        let _ = std::fs::remove_dir_all(&temp_dir);
        Ok(())
    }

    #[test]
    fn repositories_use_parameterized_queries_and_enforce_foreign_keys()
    -> Result<(), Box<dyn std::error::Error>> {
        let pool = SqlitePool::open_in_memory()?;
        let movie_repo = SqliteMovieRepository::new(pool.clone());
        let vocab_repo = SqliteVocabularyRepository::new(pool.clone());
        let settings_repo = SqliteSettingsRepository::new(pool);

        // Include SQL injection payloads as literal values to verify parameterized binding.
        let movie = Movie::new(
            "Inception'; DROP TABLE movies; --".to_string(),
            "/media/inception.mkv".to_string(),
            8_880_000,
        )?;
        movie_repo.insert(&movie)?;

        let loaded = movie_repo.find_by_id(&movie.id)?;
        assert_eq!(loaded.as_ref().map(|m| m.title.as_str()), Some("Inception'; DROP TABLE movies; --"));

        let vocab = VocabularyItem::new(
            movie.id.clone(),
            "kick back".to_string(),
            "Let's kick back and watch the scene.".to_string(),
            "Phrasal verb meaning to relax.".to_string(),
            42_500,
        )?;
        vocab_repo.insert(&vocab)?;

        let items = vocab_repo.find_by_movie_id(&movie.id)?;
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].term, "kick back");

        // Deleting movie must cascade-delete associated vocabulary items.
        assert!(movie_repo.delete_by_id(&movie.id)?);
        let items_after_delete = vocab_repo.find_by_movie_id(&movie.id)?;
        assert!(items_after_delete.is_empty());

        // Settings upsert and retrieval.
        let setting = AppSetting::new("ui.theme".to_string(), "dark".to_string())?;
        settings_repo.upsert(&setting)?;
        let stored_setting = settings_repo.get("ui.theme")?;
        assert_eq!(stored_setting.map(|s| s.value), Some("dark".to_string()));

        Ok(())
    }
}
