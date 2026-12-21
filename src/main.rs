use eframe::{egui};// gui rendering framework
use serde_json; // json reading
use screen_size;
use rfd; // file and folder picking lib god bless whoever made this 
use std::path::{self, PathBuf};
use std::collections::HashMap;

use crate::helpers::{refresh_config, render_directory, valid_order};

mod helpers; // helper functions that would make it impossible to read this file
mod custom_prints; // custom print functions that print to the gui terminal instead of the vs code one


enum BottomPanelState {
    Terminal,
    Warnings,
    Output
}

#[derive(Clone, Copy, serde::Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
enum PanelKind { // editor may behave weirdly because its in the central panel and the panel is meant to take the space remaining
    MenuBar,
    Directory,
    Bottom,
    Editor,

}

struct AppInfo {

    editor_text: String,
    terminal_state: BottomPanelState,
    config: UserConfig,
    current_file: Option<PathBuf>, // the current path open in the editor
    current_directory: Option<PathBuf>, // the current working directory
    loaded_files: HashMap<PathBuf, String>, // the path and the contents of files the user has openewd and loaded previously 
    bottom_panel_texts: HashMap<String, String>,
    cached_directory: HashMap<PathBuf, Vec<PathBuf>> // cache the directory on the first scan then refresh it along with the config stuff
}

#[derive(serde::Deserialize)]
#[serde(default)]
struct UserConfig { // users custom configs in the json

    open_folders: Vec<String>, // which folders are open by default
    theme: String, // dark or light
    text_colour: String,
    panel_colour: String,
    editor_bg: String,
    terminal_bg: String,

    default_open_tab: String, // the default bottom panel tab to open
    component_render_order: Vec<PanelKind>, // a string containing one entry for the central panel the bottom panel the side panel and the top panel each panel will be rendered in the order of this list
    ignored_folders: Vec<String>,
    folder_colours: HashMap<String, String>,
    file_colours: HashMap<String, String>,
    directory_backgrounds: bool,
    directory_background_colour: String

}

impl Default for UserConfig { // give user config a default option to save my fingers
    
    fn default() -> Self {
        Self {
            directory_background_colour: "#2A3344".into(),
            directory_backgrounds: true,
            open_folders: Vec::from(["src".into()]),
            theme: "dark".into(),
            text_colour: "#D8DEE9".into(),
            panel_colour: "#202636".into(),
            editor_bg: "#181C26".into(),
            terminal_bg: "#181C26".into(),
            default_open_tab: "terminal".into(),
            component_render_order: Vec::from([
                PanelKind::MenuBar,
                PanelKind::Bottom,
                PanelKind::Directory,
                PanelKind::Editor // editor should be last otherwise components get hidden
            ]),
            folder_colours: HashMap::new(),
            ignored_folders: Vec::from([
                ".git".into(),
                "target".into()
            ]),
            file_colours: HashMap::new()
        }
    }

}

fn hex_to_colour(hex: &str) -> Option<egui::Color32> { // turn a string hex into its decoded rgb and then a color32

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

// the app itself visual and non visual components

impl eframe::App for AppInfo {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        // inputs and non visual things


        // save the current file
        if ui.input_mut(|i| {
            i.consume_key(
                egui::Modifiers::CTRL, 
                egui::Key::S
            )   
        })  {
            helpers::save_file(&self.current_file, &self.editor_text); // save the file this does nothing at the moment
        }

        if ui.input_mut(|i|
            i.consume_key(
                egui::Modifiers::CTRL|egui::Modifiers::SHIFT, 
                egui::Key::R
            )
        ) {
            self.config = refresh_config(ui, &self.current_directory);
        }


        // panels etc (the order could be customised but it would be miserable)

        // first verify the list is perfectly flawless

        let render_order = if valid_order(&self.config.component_render_order) { // confirm the render order
            self.config.component_render_order.clone() // user had a correct order
        } else {
            UserConfig::default().component_render_order // not a correct order naughty user
        };
        
        for p in  render_order{ // check for the render order if there are mistakes just go to default render order

            match p { // depending on the name do the thingy (this monstrosity checks which component is next and runs its render code)
                
                PanelKind::Bottom => {
                    egui::Panel::bottom("bottom_panel")
                        .resizable(true)
                        .show(ui, |ui| {

                            ui.vertical(|ui| {

                                ui.horizontal(|ui| { // switch the terminal state

                                    if ui.add(
                                        egui::Button::new("Terminal")
                                    ).clicked() {
                                        
                                        self.terminal_state = BottomPanelState::Terminal;

                                    }

                                    if ui.add(
                                        egui::Button::new("Output")

                                    ).clicked() {

                                        self.terminal_state = BottomPanelState::Output;

                                    }

                                    if ui.add(
                                        egui::Button::new("Warnings")
                                    ).clicked() {

                                        self.terminal_state = BottomPanelState::Warnings;

                                    }

                                });

                                let tab = match &self.terminal_state {
                                    BottomPanelState::Terminal => "terminal",
                                    _ => "terminal"
                                };

                                let terminal_text = self.bottom_panel_texts
                                    .entry(tab.to_owned())
                                    .or_default();

                                ui.add_sized(
                                    ui.available_size(),
                                    egui::TextEdit::multiline(
                                        terminal_text    
                                    ).text_color(hex_to_colour(&self.config.text_colour)
                                        .unwrap_or(ui.visuals().text_color())
                                    )
                                    .background_color(hex_to_colour(&self.config.terminal_bg)
                                        .unwrap_or(ui.visuals().text_edit_bg_color())
                                    )
                                )


                            })

                        });

                        let mut visuals = match self.config.theme.as_str() {
                            "light" => {
                                egui::Visuals::light()
                            },
                            _ => {
                                egui::Visuals::dark()
                            }
                        };

                        if let Some(colour) = hex_to_colour(&self.config.panel_colour) {

                            visuals.panel_fill = colour

                        }

                        ui.ctx().set_visuals(visuals);

                        continue;
                }

                PanelKind::Directory => {
                    egui::Panel::left("directory_view") // directory view code
                        .resizable(true)
                        .show(ui, |ui| {

                            ui.vertical(|ui| {

                                ui.heading(
                                    "Directory View"
                                );

                                ui.separator();

                                if let Some(root) = self.current_directory.clone() {

                                    egui::ScrollArea::vertical()
                                        .show(ui, |ui| {

                                            let name = root.file_name()
                                                .map(|name| name.to_string_lossy().to_string())
                                                .unwrap_or_default();

                                            let colour = self.config.folder_colours
                                                .get(&name)
                                                .and_then(|hex| hex_to_colour(hex))
                                                .unwrap_or(hex_to_colour(&self.config.text_colour)
                                                    .unwrap_or(ui.visuals().text_color())
                                                );
                                            
                                            ui.visuals_mut().widgets.inactive.weak_bg_fill =
                                                hex_to_colour(&self.config.directory_background_colour)
                                                    .unwrap_or(ui.visuals().widgets.inactive.weak_bg_fill);

                                            egui::CollapsingHeader::new(
                                                egui::RichText::new(
                                                    &name
                                                ).color(colour)
                                            ).show_background(self.config.directory_backgrounds)
                                            .default_open(true)
                                            .show(ui, |ui| {
                                                render_directory(ui, &root, self);
                                            })

                                        });

                                    }

                            })

                        });

                         let mut visuals = match self.config.theme.as_str() {
                            "light" => {
                                egui::Visuals::light()
                            },
                            _ => {
                                egui::Visuals::dark()
                            }
                        };

                        if let Some(colour) = hex_to_colour(&self.config.panel_colour) {

                            visuals.panel_fill = colour

                        }

                        ui.ctx().set_visuals(visuals);

                    continue;
                }

                PanelKind::Editor => {
                    egui::CentralPanel::default()
                        .show(ui, |ui| {

                            // still needs the custom font size stuff

                            ui.add_sized(
                                ui.available_size(),
                                egui::TextEdit::multiline(
                                    &mut self.editor_text
                                ).text_color(hex_to_colour(&self.config.text_colour)
                                    .unwrap_or(ui.visuals().text_color())
                                )
                                .background_color(hex_to_colour(&self.config.editor_bg)
                                    .unwrap_or(ui.visuals().text_edit_bg_color())
                                )
                                .code_editor()
                            );

                        });

                         let mut visuals = match self.config.theme.as_str() {
                            "light" => {
                                egui::Visuals::light()
                            },
                            _ => {
                                egui::Visuals::dark()
                            }
                        };

                        if let Some(colour) = hex_to_colour(&self.config.panel_colour) {

                            visuals.panel_fill = colour

                        }

                        ui.ctx().set_visuals(visuals);

                        continue;
                }

                PanelKind::MenuBar => {
                    egui::Panel::top("MenuBar")
                        .show(ui, |ui| {
                            egui::MenuBar::new().ui(ui, |ui| {
                                ui.menu_button("File", |ui| {
                                    if ui.button("Open Folder").clicked() {
                                        // rfd stuff goes here 

                                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                            self.current_directory = Some(folder);
                                        }

                                    }
                                });

                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {

                                    ui.scope(|ui| { // good for adding fields only to specific areas

                                        let inactive = ui.visuals().widgets.inactive;
                                        let visuals = ui.visuals_mut();

                                        // remove the hover animations that make the close buttons and stuff move when hovered

                                        visuals.widgets.hovered = inactive; 
                                        visuals.widgets.active = inactive;

                                        if ui.add(
                                        egui::Button::new("X")
                                            .fill(egui::Color32::TRANSPARENT)
                                            .stroke(egui::Stroke::NONE)
                                        ).clicked() {

                                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close); // close the app

                                        }

                                        if ui.add(
                                            egui::Button::new("+")
                                            .stroke(egui::Stroke::NONE)
                                            .fill(egui::Color32::TRANSPARENT)
                                        ).clicked() {

                                            let maximised = ui.ctx().input(|i| {
                                                i.viewport().maximized
                                                    .unwrap_or(false)
                                            });

                                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maximised)); // flip maximised

                                        }

                                        if ui.add(

                                            egui::Button::new("-")
                                                .stroke(egui::Stroke::NONE)
                                                .fill(egui::Color32::TRANSPARENT)

                                        ).clicked() {

                                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));

                                        }

                                        // drag area

                                        let drag_area = ui.allocate_response(
                                            egui::vec2(ui.available_width(), ui.spacing().interact_size.y), 
                                            egui::Sense::drag()
                                        );

                                        if drag_area.drag_started() {
                                            ui.ctx()
                                                .send_viewport_cmd(egui::ViewportCommand::StartDrag);
                                        }
                                    })

                                    

                                })
                            })
                        });

                         let mut visuals = match self.config.theme.as_str() {
                            "light" => {
                                egui::Visuals::light()
                            },
                            _ => {
                                egui::Visuals::dark()
                            }
                        };

                        if let Some(colour) = hex_to_colour(&self.config.panel_colour) {

                            visuals.panel_fill = colour

                        }

                        ui.ctx().set_visuals(visuals);

                }

                _ => {
                    eprintln!("How the fuck did this happen?");
                    continue;
                }

            }

        }

    }
}

// render the app

fn main() -> eframe::Result {

    let (width, height) =
        screen_size::get_primary_screen_size().unwrap_or((1920, 1080));

    let window_size = egui::vec2(width as f32, height as f32);
    
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(window_size)
            .with_title("Zip Code Editor")
            .with_decorations(false),

        ..Default::default()
    };

    eframe::run_native(
        "Zip", 
        options, 
        Box::new(|cc| {
            let config = UserConfig::default();

            match config.theme.as_str() {
                "dark" => cc.egui_ctx.set_visuals(egui::Visuals::dark()),
                "light" => cc.egui_ctx.set_visuals(egui::Visuals::light()),
                _ => cc.egui_ctx.set_visuals(egui::Visuals::dark())
            }

            Ok(Box::new(AppInfo {
                cached_directory: HashMap::new(),
                bottom_panel_texts: HashMap::new(),
                loaded_files: HashMap::new(),
                current_file: None,
                current_directory: None,
                config: UserConfig::default(),
                terminal_state: BottomPanelState::Terminal,
                editor_text: String::new(),

            }))
        })
    )

}