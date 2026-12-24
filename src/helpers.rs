use eframe::egui;
use std::{fs, path::{Path, PathBuf}};

use crate::UserConfig;

// needed for configs because json doesnt support colour 32s and hex is super easy could be rgb but whatevs
pub fn hex_to_colour(hex: &str) -> Option<egui::Color32> { // turn a string hex into its decoded rgb and then a color32

    let hex = hex.strip_prefix("#")?; // removes the hex prefix and checks if its there or not

    if hex.len() != 6 {
        return None;
    }


    // get the hex values seperately
    let red_string = &hex[0..2];
    let green_string = &hex[2..4];
    let blue_string = &hex[4..6];


    // turn them into usable (unsigned so cant be negative and 8 bit because hex has max values of 0-255) u8 integers
    let r = u8::from_str_radix(red_string, 16).ok()?;
    let g = u8::from_str_radix(green_string, 16).ok()?;
    let b = u8::from_str_radix(blue_string, 16).ok()?;

    Some(egui::Color32::from_rgb(r, g, b))

}

pub fn load_config(cwd: Option<&PathBuf>) -> UserConfig {

    let config = UserConfig::default(); // defualt values for the configs the code expects

    let Some(current_dir) = cwd else {
        return config;
    };

    let expected_config = current_dir.join("zip_config.json");

    // read the file contents into a string for serde

    let string_json = match fs::read_to_string(expected_config) {

        Ok(text) => text,
        Err(error) => {
            eprintln!("{error}");
            return config
        }

    }; // the string version of the config file

    let config: UserConfig = match serde_json::from_str(&string_json) {  // turn that shit into a config

        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return config
        }
    };

    config

}
