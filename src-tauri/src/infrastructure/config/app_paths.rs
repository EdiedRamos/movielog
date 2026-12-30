use std::fs;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

use crate::errors::{AppError, AppResult};

const DATABASE_FILENAME: &str = "movielog.db";

/// Resolved, validated filesystem locations for MovieLog's local application data.
#[derive(Debug, Clone)]
pub struct AppPaths {
    app_data_dir: PathBuf,
    database_path: PathBuf,
    safe_display_dir: String,
}

impl AppPaths {
    /// Resolves and initializes the application data directory using Tauri's platform resolver.
    pub fn resolve_from_app_handle(app_handle: &AppHandle) -> AppResult<Self> {
        let base_dir = app_handle
            .path()
            .app_data_dir()
            .map_err(|err| AppError::configuration(format!("Failed to resolve app_data_dir: {err}")))?;

        Self::from_base_dir(base_dir)
    }

    /// Initializes and validates an [`AppPaths`] instance from an explicit base directory.
    /// Useful for both production startup and isolated integration tests.
    pub fn from_base_dir(base_dir: PathBuf) -> AppResult<Self> {
        fs::create_dir_all(&base_dir).map_err(|err| {
            AppError::configuration(format!("Failed to create app data directory: {err}"))
        })?;

        restrict_directory_permissions(&base_dir)?;

        let canonical_dir = fs::canonicalize(&base_dir).unwrap_or(base_dir);
        let database_path = canonical_dir.join(DATABASE_FILENAME);
        let safe_display_dir = sanitize_path_for_display(&canonical_dir);

        Ok(Self {
            app_data_dir: canonical_dir,
            database_path,
            safe_display_dir,
        })
    }

    pub fn app_data_dir(&self) -> &Path {
        &self.app_data_dir
    }

    pub fn database_path(&self) -> &Path {
        &self.database_path
    }

    /// Returns a display-safe representation of the app data directory
    /// with the OS home directory redacted to `~`.
    pub fn safe_display_dir(&self) -> &str {
        &self.safe_display_dir
    }
}

/// Applies owner-only (`0700`) permissions on Unix platforms for the local data directory.
fn restrict_directory_permissions(path: &Path) -> AppResult<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permissions = fs::Permissions::from_mode(0o700);
        fs::set_permissions(path, permissions).map_err(|err| {
            AppError::configuration(format!(
                "Failed to apply restricted permissions to app data directory: {err}"
            ))
        })?;
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

/// Redacts the user's home directory prefix to `~` so system account names
/// are not unnecessarily exposed in UI diagnostics or copied logs.
fn sanitize_path_for_display(path: &Path) -> String {
    let home_dir = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);

    if let Some(home) = home_dir {
        if let Ok(relative) = path.strip_prefix(&home) {
            if relative.as_os_str().is_empty() {
                return "~".to_string();
            }
            return format!("~/{}", relative.to_string_lossy().replace('\\', "/"));
        }
    }

    path.to_string_lossy().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_path_redacts_home_prefix_when_matching() {
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            let sample = home.join("Library").join("Application Support").join("com.movielog.app");
            let display = sanitize_path_for_display(&sample);
            assert_eq!(display, "~/Library/Application Support/com.movielog.app");
        }
    }
}
