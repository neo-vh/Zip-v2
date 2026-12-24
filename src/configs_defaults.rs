// The default configs stuff for each of the categories split up so that they dont clutter main.rs 
    // each struct has its own default and will then be centralised inside of UserConfig in main.rs

use serde::Deserialize;

// ==================== ThemeConfigs ====================
#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct ThemeConfigs {

    pub theme: String, // the theme of the current app dark or light
    pub panel_colour: String, // the colour of the panels used for the app backgrounds of every section

}

impl Default for ThemeConfigs {
    fn default() -> Self {
        Self {

            theme: "dark".into(),
            panel_colour: "#000000".into()
        }
    }
}

// ==================== DirectoryViewConfig ====================
#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct DirectoryViewConfig {

    

}

impl Default for DirectoryViewConfig {
    fn default() -> Self {
        Self { 

        }
    }
}

// ==================== TerminalConfig ====================
#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct TerminalConfig {



}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self { 

        }
    }
}

// ==================== LoadedFilesConfig ====================
#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct LoadedFilesConfig {



}

impl Default for LoadedFilesConfig {

    fn default() -> Self {
        Self { 

        }
    }

}

// ==================== EditorConfig ====================

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct EditorConfig {



}

impl Default for EditorConfig {

    fn default() -> Self {
        Self {

        }
    }

}