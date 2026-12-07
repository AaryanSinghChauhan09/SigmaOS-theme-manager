//! SigmaOS theme-manager — desktop theme management.
//!
//! Manages GTK, icon, cursor, and color themes with application
//! detection and JSON persistence.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ThemeError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Theme not found: {0}")]
    ThemeNotFound(String),
    #[error("Theme name must not be empty")]
    EmptyName,
    #[error("Duplicate theme: {0}")]
    Duplicate(String),
}

/// Theme type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ThemeType {
    Gtk,
    Icon,
    Cursor,
    Color,
}

/// Theme.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    /// Theme ID.
    pub id: String,
    /// Theme name.
    pub name: String,
    /// Theme type.
    pub kind: ThemeType,
    /// Description.
    pub description: String,
    /// Installed path.
    pub path: PathBuf,
    /// Enabled.
    pub enabled: bool,
    /// Installation timestamp.
    pub installed_at: DateTime<Utc>,
}

/// Application theme assignment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppTheme {
    /// Application ID.
    pub app_id: String,
    /// Theme ID.
    pub theme_id: String,
}

/// Theme manager state.
pub struct ThemeManager {
    /// Themes.
    pub themes: HashMap<String, Theme>,
    /// Active theme per type.
    pub active_themes: HashMap<ThemeType, String>,
    /// Application-specific themes.
    pub app_themes: Vec<AppTheme>,
    /// State file path.
    pub state_path: PathBuf,
}

impl ThemeManager {
    pub fn new(state_path: PathBuf) -> Result<Self, ThemeError> {
        let mut themes = HashMap::new();
        let mut active_themes = HashMap::new();
        let mut app_themes = Vec::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                themes: Vec<Theme>,
                active_themes: HashMap<ThemeType, String>,
                app_themes: Vec<AppTheme>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for t in p.themes {
                    themes.insert(t.id.clone(), t);
                }
                active_themes = p.active_themes;
                app_themes = p.app_themes;
            }
        }

        Ok(Self {
            themes,
            active_themes,
            app_themes,
            state_path,
        })
    }

    pub fn save(&self) -> Result<(), ThemeError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            themes: Vec<&'a Theme>,
            active_themes: &'a HashMap<ThemeType, String>,
            app_themes: &'a [AppTheme],
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            themes: self.themes.values().collect(),
            active_themes: &self.active_themes,
            app_themes: &self.app_themes,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    pub fn add_theme(&mut self, theme: Theme) -> Result<(), ThemeError> {
        if theme.name.trim().is_empty() {
            return Err(ThemeError::EmptyName);
        }
        let id = theme.id.clone();
        if self.themes.contains_key(&id) {
            return Err(ThemeError::Duplicate(id));
        }
        self.themes.insert(id, theme);
        Ok(())
    }

    pub fn remove_theme(&mut self, id: &str) -> Result<(), ThemeError> {
        self.themes
            .remove(id)
            .ok_or_else(|| ThemeError::ThemeNotFound(id.to_string()))?;
        self.active_themes.retain(|_, tid| tid != id);
        self.app_themes.retain(|a| a.theme_id != id);
        Ok(())
    }

    pub fn set_active(&mut self, kind: ThemeType, theme_id: &str) -> Result<(), ThemeError> {
        if !self.themes.contains_key(theme_id) {
            return Err(ThemeError::ThemeNotFound(theme_id.to_string()));
        }
        self.active_themes.insert(kind, theme_id.to_string());
        Ok(())
    }

    pub fn get_theme(&self, id: &str) -> Option<&Theme> {
        self.themes.get(id)
    }

    pub fn themes_by_type(&self, kind: &ThemeType) -> Vec<&Theme> {
        self.themes.values().filter(|t| &t.kind == kind).collect()
    }

    pub fn enabled_themes(&self) -> Vec<&Theme> {
        self.themes.values().filter(|t| t.enabled).collect()
    }

    pub fn set_app_theme(&mut self, app_id: String, theme_id: String) {
        self.app_themes.retain(|a| a.app_id != app_id);
        self.app_themes.push(AppTheme { app_id, theme_id });
    }

    pub fn get_app_theme(&self, app_id: &str) -> Option<&AppTheme> {
        self.app_themes.iter().find(|a| a.app_id == app_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("theme-manager.json");
        let mgr = ThemeManager::new(path).unwrap();
        assert_eq!(mgr.themes.len(), 0);
    }

    #[test]
    fn test_add_theme() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("theme-manager.json");
        let mut mgr = ThemeManager::new(path).unwrap();
        let theme = Theme {
            id: "adwaita".to_string(),
            name: "Adwaita".to_string(),
            kind: ThemeType::Gtk,
            description: "Default GNOME theme".to_string(),
            path: PathBuf::from("/usr/share/themes/Adwaita"),
            enabled: true,
            installed_at: Utc::now(),
        };
        mgr.add_theme(theme).unwrap();
        assert_eq!(mgr.themes.len(), 1);
    }

    #[test]
    fn test_duplicate_rejected() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("theme-manager.json");
        let mut mgr = ThemeManager::new(path).unwrap();
        let theme = Theme {
            id: "adwaita".to_string(),
            name: "Adwaita".to_string(),
            kind: ThemeType::Gtk,
            description: "Default".to_string(),
            path: PathBuf::from("/usr/share/themes/Adwaita"),
            enabled: true,
            installed_at: Utc::now(),
        };
        mgr.add_theme(theme.clone()).unwrap();
        assert!(mgr.add_theme(theme).is_err());
    }

    #[test]
    fn test_set_active() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("theme-manager.json");
        let mut mgr = ThemeManager::new(path).unwrap();
        mgr.add_theme(Theme {
            id: "adwaita".to_string(),
            name: "Adwaita".to_string(),
            kind: ThemeType::Gtk,
            description: "Default".to_string(),
            path: PathBuf::from("/usr/share/themes/Adwaita"),
            enabled: true,
            installed_at: Utc::now(),
        })
        .unwrap();
        mgr.set_active(ThemeType::Gtk, "adwaita").unwrap();
        assert_eq!(
            mgr.active_themes.get(&ThemeType::Gtk),
            Some(&"adwaita".to_string())
        );
    }

    #[test]
    fn test_app_theme() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("theme-manager.json");
        let mut mgr = ThemeManager::new(path).unwrap();
        mgr.set_app_theme("firefox".to_string(), "adwaita".to_string());
        assert!(mgr.get_app_theme("firefox").is_some());
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("theme-manager.json");
        let mut mgr = ThemeManager::new(path.clone()).unwrap();
        mgr.add_theme(Theme {
            id: "adwaita".to_string(),
            name: "Adwaita".to_string(),
            kind: ThemeType::Gtk,
            description: "Default".to_string(),
            path: PathBuf::from("/usr/share/themes/Adwaita"),
            enabled: true,
            installed_at: Utc::now(),
        })
        .unwrap();
        mgr.save().unwrap();
        let loaded = ThemeManager::new(path).unwrap();
        assert_eq!(loaded.themes.len(), 1);
    }
}

// Additional engine modules
pub mod sigmathemeinstaller;
