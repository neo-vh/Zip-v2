use crate::{PanelKind, UserConfig, custom_prints, hex_to_colour, AppInfo};
use egui::{Key::E, epaint::tessellator::path};
use serde_json::{self, error};
use std::{collections::HashSet, error::Error, fs, path::{Path, PathBuf}};
use eframe::egui;

pub fn save_file(path: &Option<PathBuf>, new_contents: &str) {

    // write to the path to fix the contents

    let Some(path) = path.as_deref() else { // is path none?
        eprintln!("No file selected");
        return;
    };

    if let Err(error) = fs::write(path, new_contents) {
        eprintln!("Unable to save {:?} due to {:?}", path, error);
    }

}

pub fn valid_order(order: &[PanelKind]) -> bool { // to ensure the custom render order is valid

    let unique_count = order
        .iter()
        .collect::
            <HashSet<_>>()
            .len();

    order.len() == 5
        && unique_count == 5
        // && order.last() == Some(&PanelKind::Editor) this can be used to ensure no panel gets shoved behind the central panel
}

pub fn render_directory(
    ui: &mut egui::Ui, // current ui context
    path: &Path, // path currently being rendered
    app: &mut AppInfo, // hand it a mutable instance to the current app instance (so it has variables like memo text)
) { // handle recursively rendering the directory view contents

    // read the current directory we're on walk the results until a folder is found when a folder is found then do another render direct
    
    // non cached paths 

    // let contents = dir_contents(path); // get the paths inside the current directory

    // for c in &contents {

    //     let name = c.file_name()
    //         .unwrap()
    //         .to_string_lossy()
    //         .to_string();

    //     // file or folder

    //     if c.is_file() {

    //         // what colour does the user want this to be

    //         let colour = app.config.file_colours
    //             .get(&name)
    //             .and_then(|hex| hex_to_colour(hex))
    //             .unwrap_or(hex_to_colour(&app.config.text_colour)
    //                 .unwrap_or(ui.visuals().text_color())
    //             );

    //         // make a selectable label for the file

    //         if ui.selectable_label(
    //                 app.current_file.as_ref() == Some(c),
    //                 egui::RichText::new(&name)
    //                     .color(colour)
    //             ).clicked() {

    //                 app.editor_text = match fs::read_to_string(c) { // change the text currently displayed
    //                     Ok(text) => text,
    //                     Err(error) => {
    //                         eprintln!("Couldnt read file {:?}, due to {:?}", c, error);
    //                         String::new() // just make it an empty string
    //                     }
    //                 };

    //                 app.current_file = Some(c.clone()); // change the current file

    //                 app.loaded_files.insert(c.clone(), app.editor_text.clone()); // add it to the loaded files

    //             }

    //     } else if c.is_dir() {

    //         // make a collapseable header for it and call the function with this path

    //         let colour = app.config.folder_colours
    //             .get(&name)
    //             .and_then(|hex| hex_to_colour(hex))
    //             .unwrap_or(hex_to_colour(&app.config.text_colour)
    //                 .unwrap_or(ui.visuals().text_color())
    //             );

    //         egui::CollapsingHeader::new(
    //             egui::RichText::new(
    //                 &name
    //             ).color(colour)
    //         ).default_open(true) // change depending on config
    //         .id_salt(c.as_path())
    //         .show(ui, |ui| {

    //             render_directory(ui, c, app); // recursive rendering works using a DFS search

    //         });

    //     }

        

    // }

    // using the cache

    // check if the cache is filled or not
    
    if let Some(children) = app.cached_directory.get(path).cloned() {

            for p in children {

                let name = p.file_name()
                    .map(|name| name.to_string_lossy().to_string())
                    .unwrap_or_default();

                if p.is_file() {

                    let colour = app.config.file_colours
                        .get(&name)
                        .and_then(|hex| hex_to_colour(hex))
                        .unwrap_or(hex_to_colour(&app.config.text_colour)
                            .unwrap_or(ui.visuals().text_color())
                        );

                    if ui.selectable_label(
                        app.current_file.as_ref() == Some(&p),
                        egui::RichText::new(
                            &name
                        ).color(colour)
                    ).clicked() {
                        
                        app.current_file = Some(p.clone());
                        app.editor_text = match fs::read_to_string(p.clone()) {
                            Ok(text) => {
                                app.loaded_files.insert(p.clone(), text.clone());
                                text
                            },
                            Err(error) => {
                                eprintln!("Unable to read file {:?} due to {:?}", p, error);
                                String::new()
                            }
                        };

                    }


                } else if p.is_dir()
                    && !app.config.ignored_folders.contains(&name)
                {

                    let colour = app.config.folder_colours
                        .get(&name)
                        .and_then(|hex| hex_to_colour(hex))
                        .unwrap_or(hex_to_colour(&app.config.text_colour)
                            .unwrap_or(ui.visuals().text_color())
                        );

                    ui.visuals_mut().widgets.inactive.weak_bg_fill =
                        hex_to_colour(&app.config.directory_background_colour)
                            .unwrap_or(ui.visuals().widgets.inactive.weak_bg_fill);


                    let width = ui.available_width();
                    ui.set_min_width(width); // make em fill the whole thingy

                    egui::CollapsingHeader::new(
                        egui::RichText::new(
                            &name
                        ).color(colour)
                    ).show_background(app.config.directory_backgrounds)
                    .show(ui, |ui| {

                        render_directory(ui, &p, app);

                    });
                        

                }

            }

    } else {

        let contents = dir_contents(path);

        app.cached_directory.insert(path.into(), contents.clone()); // cache it

        for p in contents { // loop through the paths we found in the fuckin thingy

            // for every path get the name

            let name = p.file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap();

            // check the path type file or dir

            if p.is_file() {

                // what colour should this little guy be

                let colour = app.config.file_colours
                    .get(&name)
                    .and_then(|hex| hex_to_colour(hex))
                    .unwrap_or(hex_to_colour(&app.config.text_colour)
                        .unwrap_or(ui.visuals().text_color())
                    );

                // make the selectable label thing


                if ui.selectable_label(
                    app.current_file.as_ref() == Some(&p), 
                    egui::RichText::new(

                        &name

                    ).color(colour)
                ).clicked() {

                    app.current_file = Some(p.clone());

                    app.editor_text = match fs::read_to_string(p.clone()) {

                        Ok(text) => {
                            app.loaded_files.insert(p.clone(), text.clone());
                            text
                        },
                        Err(error) => {
                            eprintln!("Unable to read {:?} due to error {:?}", p.clone(), error);
                            String::new()
                        }

                    }

                }


            } else if p.is_dir() 
                && !app.config.ignored_folders.contains(&name) // not deliberately ignored
            {

                // what colour should this big guy be

                let colour = app.config.folder_colours
                    .get(&name)
                    .and_then(|colour| hex_to_colour(colour))
                    .unwrap_or(hex_to_colour(&app.config.text_colour)
                        .unwrap_or(ui.visuals().text_color())
                    );

                ui.visuals_mut().widgets.inactive.weak_bg_fill =
                        hex_to_colour(&app.config.directory_background_colour)
                            .unwrap_or(ui.visuals().widgets.inactive.weak_bg_fill);


                let width = ui.available_width();
                ui.set_min_width(width); // make em fill the whole thingy

                // make the header

                egui::CollapsingHeader::new(
                    egui::RichText::new(
                        &name
                    ).color(colour)
                )
                .default_open(app.config.open_folders.contains(&name)) // does the user want this open by default?
                .show(ui, |ui| {

                    render_directory(ui, &p, app); // recrusiveness is awesome :)

                });

            }

        }

    }


}

pub fn refresh_config(ctx: &egui::Context, working_directory: &Option<PathBuf>) -> UserConfig { // recieves the working directory and the context for the current gui

    // unwrap the path first

    let Some(working_directory) = working_directory else {

        return UserConfig::default(); // exit if the path is empty default settings are already being used

    }; // basically says hey if this isnt none remove the option otherwise oopsies default


    // load the json and check get the contents

    let config_path = working_directory.join("zip_config.json"); // the path to the json

    let config=match load_config(&config_path) {

        Ok(config) => config,
        Err(error) => {
            eprintln!("Unable to reload config due to {:?}", error);
            return UserConfig::default(); // exit because the default or previously applied settings still exist after this failure
        }

    };


    let mut visuals = match config.theme.as_str() {
        "light" => egui::Visuals::light(),
        _ => egui::Visuals::dark()
    };

    visuals.override_text_color = hex_to_colour(&config.text_colour);

    if let Some(colour) = hex_to_colour(&config.panel_colour) {
        visuals.panel_fill = colour;
    }

    ctx.set_visuals(visuals);

    return config; // give main the config to use
    

}

pub fn dir_contents(path: &Path) -> Vec<PathBuf> { // read the top level of a dir meant to be recursive (path is borrowed because ownership should stay with main)
    
    let mut found_paths = Vec::new(); // list containing the paths found within the dir

    if let Ok(entries) = fs::read_dir(path) {

        for e in entries.flatten() { // loop through paths in entires

            found_paths.push(e.path()); // add the path to the vec

        }

    }

    found_paths // return the paths found


}

fn load_config(path: &Path) -> Result<UserConfig, Box<dyn Error>> { // load the json contents as the config

    // load the config and give it to refresh

    let json_string = fs::read_to_string(path)?;

    let config: UserConfig = serde_json::from_str(&json_string)?;

    Ok(config)

}