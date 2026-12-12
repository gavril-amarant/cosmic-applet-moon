use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoonConfig {
    /// `None` = automatic OS timezone detection; `Some("Europe/Bucharest")` = manual override.
    pub manual_tz: Option<String>,
        /// Stores e.g. `"Full Moon:2026-11-24T14:53:00+00:00"` so each event only notifies once.
    pub last_notified_event: Option<String>,
    #[serde(default = "default_notifications_enabled")]
    pub notifications_enabled: bool,
    #[serde(default = "default_notify_days")]
    pub notify_days: u32,
    #[serde(default = "default_notify_hours")]
    pub notify_hours: u32,  
}
fn default_notifications_enabled() -> bool { true }
fn default_notify_days() -> u32 { 1 }
fn default_notify_hours() -> u32 { 0 }

impl Default for MoonConfig {
    fn default() -> Self {
        Self {
            manual_tz: None,
            last_notified_event: None,
            notifications_enabled: true,
            notify_days: 1,
            notify_hours: 0,
        }
    }
}

impl MoonConfig {
    fn file_path(app_id: &str) -> Option<PathBuf> {
        // Maps to ~/.config/ on Linux and %APPDATA%\ on Windows
        dirs::config_dir().map(|base| base.join(app_id).join("settings.ron"))
    }

    pub fn load(app_id: &str) -> Self {
        Self::file_path(app_id)
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| ron::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn persist(&self, app_id: &str) {
        if let Some(path) = Self::file_path(app_id) {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(serialized) = ron::to_string(self) {
                let _ = std::fs::write(path, serialized);
            }
        }
    }

    pub fn set_notified(&mut self, event_key: String) {
        self.last_notified_event = Some(event_key);
        self.persist(crate::utils::APP_ID);
    }

    pub fn save(&mut self) {
        self.persist(crate::utils::APP_ID);
    }
}

pub fn has_saved_config(app_id: &str) -> bool {
    dirs::config_dir()
        .map(|base| base.join(app_id).join("settings.ron").exists())
        .unwrap_or(false)
}