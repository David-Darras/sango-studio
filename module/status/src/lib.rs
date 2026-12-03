// Copyright (C) 2026  David Darras
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License

//! The Status Condition page.
//!
//! The game draws six icons for the status conditions (paralysis, sleep, freeze, burn, poison, bad poison), one set for each language.
//! The page shows them and lets the user give each one another picture. The files go on the SD card, in `status/icon`: the romfs is
//! never changed. The reactions of the conditions in battle are not on the page yet, and the game has no reaction in the world.

mod icons;

use icons::{StatusIcons, COUNT, NAMES};
use sango_core::Dump;
use sango_species_base::battle_icons;
use sango_ui::theme::color;
use sango_ui::{egui, picker, widget, Module, Session};
use std::path::PathBuf;

/// How many times the icon is enlarged in the big view.
const ZOOM: f32 = 4.0;

pub struct StatusPage {
    root: Option<PathBuf>,
    loaded: bool,
    icons: StatusIcons,
    /// The condition that is open: 0 to 5.
    chosen: usize,
    /// The language of the icons that the page shows (the place in the languages of the game).
    language: usize,
    reset_open: bool,
    /// Which window of Export or Import is open: 1 export, 2 import. The choice: false is the icon that is shown, true is all.
    transfer: u8,
    transfer_all: bool,
    reset_this: bool,
    reset_all: bool,
    status: Option<(bool, String)>,
}

impl Default for StatusPage {
    fn default() -> Self {
        StatusPage { root: None, loaded: false, icons: StatusIcons::default(), chosen: 0, language: icons::ENGLISH, reset_open: false, transfer: 0, transfer_all: false, reset_this: true, reset_all: false, status: None }
    }
}

impl StatusPage {
    fn open(&mut self, dump: &Dump) {
        self.root = Some(dump.root().to_path_buf());
        battle_icons::load(dump);
        self.loaded = false;
    }

    fn save(&mut self, session: &Session) {
        let Some(sd) = session.sd.as_ref() else { return };
        self.status = Some(match self.icons.save(sd) {
            Ok(()) => (true, "Saved. The files are on the SD card.".into()),
            Err(message) => (false, message),
        });
    }

    fn number(&self) -> usize {
        self.chosen + 1
    }

    fn file_name(number: usize) -> String {
        format!("status_{}_{}.png", number, NAMES[number - 1].to_lowercase().replace(' ', "_"))
    }

    fn export(&mut self, all: bool) {
        let result = if all {
            rfd::FileDialog::new().pick_folder().map(|folder| {
                let failed: Vec<String> = (1..=COUNT).filter_map(|n| self.icons.export(n, self.language, &folder.join(Self::file_name(n))).err()).collect();
                match failed.first() {
                    Some(message) => (false, message.clone()),
                    None => (true, format!("The {COUNT} icons are in {}.", folder.display())),
                }
            })
        } else {
            let number = self.number();
            rfd::FileDialog::new().set_file_name(Self::file_name(number)).add_filter("PNG picture", &["png"]).save_file().map(|path| match self.icons.export(number, self.language, &path) {
                Ok(()) => (true, format!("The icon is in {}.", path.display())),
                Err(message) => (false, message),
            })
        };
        if result.is_some() {
            self.status = result;
        }
    }

    fn import(&mut self, all: bool) {
        let result = if all {
            rfd::FileDialog::new().pick_folder().map(|folder| {
                let mut done = 0;
                for n in 1..=COUNT {
                    let path = folder.join(Self::file_name(n));
                    if path.exists() {
                        if let Err(message) = self.icons.import(n, self.language, &path) {
                            return (false, message);
                        }
                        done += 1;
                    }
                }
                (done > 0, if done > 0 { format!("{done} icons were changed. Save to keep them.") } else { format!("The folder has no file named like {}.", Self::file_name(1)) })
            })
        } else {
            rfd::FileDialog::new().add_filter("PNG picture", &["png"]).pick_file().map(|path| match self.icons.import(self.number(), self.language, &path) {
                Ok(()) => (true, "The icon was changed. Save to keep it.".to_string()),
                Err(message) => (false, message),
            })
        };
        if result.is_some() {
            self.status = result;
        }
    }

    /// The small window that asks what Export or Import is for.
    fn transfer_window(&mut self, ctx: &egui::Context) {
        if self.transfer == 0 {
            return;
        }
        let import = self.transfer == 2;
        let (mut run, mut close) = (false, false);
        egui::Window::new(if import { "Import" } else { "Export" }).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.radio_value(&mut self.transfer_all, false, "The icon that is shown");
            ui.radio_value(&mut self.transfer_all, true, "All the icons");
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                run = widget::button(ui, if import { "Import" } else { "Export" });
                close = widget::button(ui, "Cancel");
            });
        });
        if run {
            self.transfer = 0;
            if import {
                self.import(self.transfer_all);
            } else {
                self.export(self.transfer_all);
            }
        } else if close {
            self.transfer = 0;
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui, session: &Session) {
        let mut clicks = widget::ActionClicks::default();
        widget::card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                let has_card = session.sd.is_some();
                clicks = widget::action_bar(
                    ui,
                    widget::ActionBar {
                        new: Some(("+ New status condition", false)),
                        delete: Some(false),
                        all: true,
                        export: Some(true),
                        import: Some(has_card),
                        reset: Some(has_card),
                        save: has_card.then(|| self.icons.changed()),
                        notes: widget::ActionNotes {
                            new: "A new status condition needs rules in the plugin. It is not possible yet.",
                            export: "Writes the icons as PNG files.",
                            import: "Reads PNG files, in the language that is shown.",
                            reset: "Puts the icons of the game back.",
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                );
                if self.icons.changed() {
                    widget::badge(ui, "Not saved", color::AMBER);
                } else if self.icons.from_card() {
                    widget::badge(ui, "From the SD card", color::TEAL);
                } else {
                    widget::badge(ui, "Icons of the game", color::GREEN);
                }
            });
            if let Some((ok, message)) = &self.status {
                ui.add_space(4.0);
                ui.label(egui::RichText::new(message).color(if *ok { color::GREEN } else { color::ROSE }).size(13.5));
            }
        });
        if clicks.export {
            self.transfer = 1;
        }
        if clicks.import {
            self.transfer = 2;
        }
        if clicks.reset {
            self.reset_open = true;
        }
        if clicks.save {
            self.save(session);
        }
    }

    fn reset_window(&mut self, ctx: &egui::Context) {
        let (mut this, mut all) = (self.reset_this, self.reset_all);
        let confirmed = widget::reset_window(ctx, &mut self.reset_open, "Status condition icons", &mut [("The icon that is shown, in this language", &mut this), ("All the icons, in all the languages", &mut all)]);
        self.reset_this = this;
        self.reset_all = all;
        if confirmed {
            if all {
                self.icons.reset_all();
            } else if this {
                self.icons.reset(self.number(), self.language);
            }
            self.status = Some((true, "The icons of the game are back. Save to keep them.".into()));
        }
    }

    fn icon_card(&mut self, ui: &mut egui::Ui) {
        let number = self.number();
        let language = self.language;
        widget::card(ui, |ui| {
            if let (Some(texture), Some((width, height))) = (self.icons.texture(ui.ctx(), number, language), icons::game_size(number)) {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(width as f32, height as f32) * ZOOM, egui::Sense::hover());
                ui.painter().rect_filled(rect, 4.0, color::BORDER);
                ui.painter().image(texture.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
            }
            if self.icons.has_override(number, language) {
                ui.add_space(4.0);
                widget::badge(ui, "Changed in this language", color::AMBER);
            }
        });
    }
}

impl Module for StatusPage {
    fn title(&self) -> &str {
        "Status Condition"
    }

    fn icon(&self) -> &str {
        "💤"
    }

    fn unsaved(&self) -> bool {
        self.icons.changed()
    }

    fn save_changes(&mut self, _ctx: &egui::Context, session: &mut Session) {
        self.save(session);
    }

    fn ui(&mut self, ui: &mut egui::Ui, session: &mut Session) {
        widget::set_page_focus(ui.ctx(), session.focus_page);
        widget::update_navigation(ui);
        ui.add_space(8.0);
        ui.heading("Status Condition");
        ui.add_space(8.0);
        let (None, Some(dump)) = (session.missing(), session.dump.clone()) else {
            if let Some(message) = session.missing() {
                widget::missing_card(ui, message);
            }
            return;
        };
        if self.root.as_deref() != Some(dump.root()) {
            self.open(&dump);
        }
        if !self.loaded {
            self.icons.load_card(session.sd.as_ref());
            self.loaded = true;
        }
        let session: &Session = session;
        self.top_bar(ui, session);
        self.reset_window(ui.ctx());
        self.transfer_window(ui.ctx());
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let mut value = self.chosen as u16;
            let shown = NAMES[self.chosen];
            if picker::picker(ui, "status_menu", shown, 220.0, &mut value, None, || vec![picker::Group { title: "Status conditions".into(), entries: NAMES.iter().enumerate().map(|(i, name)| (i as u16, name.to_string())).collect() }]) {
                self.chosen = (value as usize).min(COUNT - 1);
            }
            ui.add_space(12.0);
            ui.label("Language").on_hover_text("The language of the icons that the page shows and changes.");
            sango_ui::language::bar(ui, "status_language", &mut self.language);
        });
        ui.add_space(6.0);
        ui.add_space(8.0);
        self.icon_card(ui);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use sango_core::SdCard;

    /// With the dump of the game: the page draws, and an icon is changed and saved.
    #[test]
    fn the_page_draws_and_saves_an_icon() {
        let Ok(root) = std::env::var("SANGO_DUMP") else { return };
        let folder = std::env::temp_dir().join(format!("sango_status_page_{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut session = Session { dump: Some(Dump::open(&root).unwrap()), sd: Some(SdCard::open(folder.to_str().unwrap()).unwrap()), ..Session::default() };
        session.focus_page = true;
        let mut page = StatusPage::default();
        let ctx = egui::Context::default();
        let frame = |page: &mut StatusPage, session: &mut Session, keys: Vec<egui::Event>| {
            let _ = ctx.run(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1326.0, 785.0))), events: keys, ..Default::default() }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| page.ui(ui, session));
            });
        };
        for _ in 0..3 {
            frame(&mut page, &mut session, vec![]);
        }
        assert!(page.loaded && icons::game_size(1).is_some());
        let (width, height) = icons::game_size(2).unwrap();
        page.icons.import_rgba(2, icons::ENGLISH, &[0u8, 255, 0, 255].repeat(width * height)).unwrap();
        assert!(page.unsaved());
        page.save(&session);
        assert!(!page.unsaved() && session.sd.as_ref().unwrap().read("status/icon/2.bclim").is_some());
        let _ = std::fs::remove_dir_all(&folder);
    }
}
