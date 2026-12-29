use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct GeneralSettings {
    pub language: String, // "auto" | "zh-CN" | "en"
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            language: "auto".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AppearanceSettings {
    pub theme: String,
    pub dark_theme: String,
    pub mode: String, // "auto" | "light" | "dark"
    pub font_family: String,
    pub mono_font_family: String,
    pub font_size: u32,
    pub line_height: f32,
    pub content_width: u32,
    pub auto_fit_width: bool,
    pub paragraph_spacing: f32,
    pub show_toolbar: bool,
    pub status_bar: bool,
    pub status_bar_auto_hide: bool,
    pub custom_css: String,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme: "github".to_string(),
            dark_theme: "github".to_string(),
            mode: "auto".to_string(),
            font_family: String::new(),
            mono_font_family: String::new(),
            font_size: 16,
            line_height: 1.65,
            content_width: 820,
            auto_fit_width: true,
            paragraph_spacing: 0.85,
            show_toolbar: false,
            status_bar: true,
            status_bar_auto_hide: false,
            custom_css: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct EditorSettings {
    pub auto_pair_brackets: bool,
    pub auto_pair_markdown: bool,
    pub smart_quotes: bool,
    pub smart_dashes: bool,
    pub cjk_spacing: bool,
    pub indent_size: u32,
    pub line_ending: String, // "lf" | "crlf"
    pub insert_final_newline: bool,
    pub auto_numbering: bool,
    pub show_line_numbers_for_fence: bool,
    pub wrap_long_lines_in_fence: bool,
    pub spell_check: bool,
    pub indent_first_line: bool,
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            auto_pair_brackets: true,
            auto_pair_markdown: true,
            smart_quotes: false,
            smart_dashes: false,
            cjk_spacing: false,
            indent_size: 2,
            line_ending: "lf".to_string(),
            insert_final_newline: true,
            auto_numbering: false,
            show_line_numbers_for_fence: true,
            wrap_long_lines_in_fence: true,
            spell_check: false,
            indent_first_line: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct FilesSettings {
    pub auto_save: bool,
    pub show_hidden_files: bool,
    pub tree_sort_by: String,        // "name" | "modified"
    pub tree_sort_direction: String, // "asc" | "desc"
    pub recent_files: Vec<String>,
    pub recent_folders: Vec<String>,
    pub last_folder: Option<String>,
    pub image_assets_folder: String,
}

impl Default for FilesSettings {
    fn default() -> Self {
        Self {
            auto_save: true,
            show_hidden_files: false,
            tree_sort_by: "name".to_string(),
            tree_sort_direction: "asc".to_string(),
            recent_files: Vec::new(),
            recent_folders: Vec::new(),
            last_folder: None,
            image_assets_folder: "./assets".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ViewSettings {
    pub sidebar_open: bool,
    pub sidebar_width: u32,
    pub detail_open: bool,
    pub detail_width: u32,
    pub detail_tab: String,
    pub zoom_level: f32,
}

impl Default for ViewSettings {
    fn default() -> Self {
        Self {
            sidebar_open: true,
            sidebar_width: 248,
            detail_open: true,
            detail_width: 256,
            detail_tab: "outline".to_string(),
            zoom_level: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub general: GeneralSettings,
    pub appearance: AppearanceSettings,
    pub editor: EditorSettings,
    pub files: FilesSettings,
    pub view: ViewSettings,
}

pub fn config_dir() -> PathBuf {
    let base = dirs::home_dir()
        .map(|h| h.join(".config").join("jotmd"))
        .or_else(|| dirs::config_dir().map(|c| c.join("jotmd")))
        .unwrap_or_else(|| PathBuf::from(".jotmd"));
    let _ = fs::create_dir_all(&base);
    base
}

pub fn settings_path() -> PathBuf {
    config_dir().join("settings.toml")
}

pub fn load_settings() -> AppSettings {
    let path = settings_path();
    if let Ok(raw) = fs::read_to_string(&path)
        && let Ok(parsed) = toml::from_str::<AppSettings>(&raw)
    {
        return parsed;
    }
    AppSettings::default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let content = toml::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, content).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_default_settings_toml() {
        let defaults = AppSettings::default();
        assert!(defaults.appearance.auto_fit_width);
        let serialized = toml::to_string_pretty(&defaults).expect("serialize toml");
        let parsed: AppSettings = toml::from_str(&serialized).expect("deserialize toml");
        assert_eq!(parsed, defaults);
    }

    #[test]
    fn legacy_settings_toml_defaults_to_auto_fit_width() {
        let legacy = r#"
[appearance]
contentWidth = 960
"#;
        let parsed: AppSettings = toml::from_str(legacy).expect("deserialize legacy toml");
        assert!(parsed.appearance.auto_fit_width);
        assert_eq!(parsed.appearance.content_width, 960);

        let fixed = r#"
[appearance]
contentWidth = 760
autoFitWidth = false
"#;
        let parsed_fixed: AppSettings = toml::from_str(fixed).expect("deserialize fixed toml");
        assert!(!parsed_fixed.appearance.auto_fit_width);
        assert_eq!(parsed_fixed.appearance.content_width, 760);
    }
}
