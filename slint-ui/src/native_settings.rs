use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct NativeSettings {
    pub autostart: bool,
    pub autostart_admin: bool,
    pub tray: bool,
    pub notify: bool,
    pub autoupdate: bool,
    pub animations: bool,
    pub titlebar_style: String,
}

impl Default for NativeSettings {
    fn default() -> Self {
        Self {
            autostart: false,
            autostart_admin: false,
            tray: true,
            notify: true,
            autoupdate: true,
            animations: true,
            titlebar_style: "classic".into(),
        }
    }
}

impl NativeSettings {
    fn path() -> Option<PathBuf> {
        #[cfg(windows)]
        {
            std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .map(|dir| dir.join("dev.belka.bunt").join("settings.json"))
        }
        #[cfg(not(windows))]
        {
            std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config"))
                })
                .map(|dir| dir.join("dev.belka.bunt").join("settings.json"))
        }
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path =
            Self::path().ok_or_else(|| "Не удалось определить папку настроек".to_string())?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        fs::write(path, text).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_backend_schema() {
        let settings = NativeSettings::default();
        assert!(!settings.autostart);
        assert!(settings.tray && settings.notify && settings.autoupdate && settings.animations);
        assert_eq!(settings.titlebar_style, "classic");
    }
}
