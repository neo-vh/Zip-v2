
mod custom_prints;
mod helpers;
mod configs_defaults;

use std::path::{PathBuf};

use eframe::egui;
use screen_size;
use serde::{Deserialize, Serialize};

// ==================== UserConfig ====================
#[derive(Debug, Deserialize)]
#[serde(default)]
struct UserConfig { // centralised configs

    theme_configs: configs_defaults::ThemeConfigs,
    loaded_config: configs_defaults::LoadedFilesConfig,
    terminal_config: configs_defaults::TerminalConfig,
    editor_config: configs_defaults::EditorConfig,
    directory_config: configs_defaults::DirectoryViewConfig,

}

impl Default for UserConfig { // the default values for user config
    
    fn default() -> Self {
        Self {  
            
            editor_config: configs_defaults::EditorConfig::default(),
            terminal_config: configs_defaults::TerminalConfig::default(),
            theme_configs: configs_defaults::ThemeConfigs::default(),
            loaded_config: configs_defaults::LoadedFilesConfig::default(),
            directory_config: configs_defaults::DirectoryViewConfig::default(), 

        }
    }
}

// ==================== App ====================
struct App {

    config: UserConfig,
    current_dir: Option<PathBuf> // the currently open directory

}

impl eframe::App for App {

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {

        if ui.input_mut(|i| i.consume_key( // if ctrl shift r pressed (refresh config)
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT, 
            egui::Key::R
        )) {

            self.config = helpers::load_config(self.current_dir.as_ref()); // reload the users config

            println!("Reloaded Config {:#?}", self.config); // a cute little print teehee

        }

        egui::CentralPanel::default()
            .show(ui, |ui| {

                

            });

    }

}


fn main() { // run the app with options that may be customisable in the future

    let (width, height) =
        screen_size::get_primary_screen_size().unwrap_or((1920, 1080)); // how big is the screen

    let size = egui::vec2(width as f32, height as f32);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Zip")
            .with_inner_size(size)
            .with_decorations(false),

            ..Default::default()
    };  // options to load the thingy with

    
    if let Err(error) = eframe::run_native("zip", options, Box::new(|cc| { // create the window for the app

        Ok(Box::new(App { // if there was no error load the window with the app stuff in Struct app
            
            config: UserConfig::default(), // load the defualt configs
            current_dir: None // user changes ths when they open a dir so I make it none at the start load_config does handle this

        }))

    })) { // beacause there is a warning for an unhandled result this is added otherwise code becomes harder to read

        eprintln!("Error occured couldnt launch app\n   - {:?}", error); 

    }
        

}
