use crate::domain::entities::AppSetting;
use crate::errors::AppResult;

/// Domain contract for reading and updating persisted application settings.
pub trait SettingsRepository: Send + Sync {
    fn get(&self, key: &str) -> AppResult<Option<AppSetting>>;
    fn upsert(&self, setting: &AppSetting) -> AppResult<()>;
    fn delete(&self, key: &str) -> AppResult<bool>;
}
