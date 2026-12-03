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
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! The Weather page.
//!
//! The game has two weather systems that do not share their files:
//!
//! - **Battle**: the weather of a battle (Rain, Hail...). Its effects are files of the archive of the battle backgrounds (`a/1/3/6`, the
//!   same archive as the Environment page). The game chooses the files of each weather in its code.
//! - **World**: the weather of a map (Rain, Fog...). Its effects are packs of the archive `a/0/6/0`: one pack for each weather, with the
//!   particles (an effect), a 3D model that covers the screen, and a 3D model for the splashes on the ground.
//!
//! The page edits the effects with the editor of the Effect page, and the pictures of the 3D parts of the world weather. A changed file
//! goes on the SD card (`battle/background/<n>.bin` for the battles, `weather/world/<n>.bin` for the world), and the plugin reads it in
//! place of the file of the game. The map that has a weather is chosen on the Zone page.

use sango_core::SdCard;
use sango_effect::{EffectPage, Source};
use sango_ui::theme::color;
use sango_ui::{egui, widget, Module, Session};

/// The archive of the battle backgrounds, with the effects of the weather of the battles.
const BATTLE_ARCHIVE: usize = 136;
/// The archive of the weather of the world.
const WORLD_ARCHIVE: usize = 60;
/// The folders of the SD card.
const BATTLE_FOLDER: &str = "battle/background";
/// The folder of the files of the world weather on the SD card.
pub const WORLD_FOLDER: &str = "weather/world";

/// The kind of a file of a weather.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// An effect: the page edits it.
    Effect,
    /// A 3D model: the Environment page edits its pictures.
    Model,
}

/// A weather: its name, what the game does with it, and its files.
struct Weather {
    name: &'static str,
    /// What the game does, in short sentences. Each one was checked in the files or in the code of the game.
    notes: &'static [&'static str],
    /// The files: the number in the archive, what the file is, and its kind.
    files: &'static [(usize, &'static str, Kind)],
}

/// The weathers of a battle, in the order of the rules of the abilities (the number of the weather is the place + 1).
const BATTLE: [Weather; 7] = [
    Weather { name: "Harsh sunlight", notes: &["The sun has one effect. The game plays no sound for it."], files: &[(20, "Sunlight", Kind::Effect)] },
    Weather { name: "Rain", notes: &["The rain has one effect (the streaks and their material). The game plays the sound of the rain."], files: &[(22, "Rain", Kind::Effect)] },
    Weather {
        name: "Hail",
        notes: &[
            "The hail is a 3D model (the ice chunk) with a material animation. The game makes the chunks itself: how many, how fast and how they fall is in the code.",
            "Change the picture of the chunk on the Environment page (the files 0 and 1 of the battle backgrounds).",
            "The game plays the sound of the hail.",
        ],
        files: &[(0, "Ice chunk (model)", Kind::Model), (1, "Ice chunk (material)", Kind::Model)],
    },
    Weather { name: "Sandstorm", notes: &["The sandstorm has one effect. The game plays the sound of the sandstorm."], files: &[(21, "Sandstorm", Kind::Effect)] },
    Weather {
        name: "Heavy rain",
        notes: &["Five files: the rain, a lightning for each size of Pokémon (small, medium, large), and a dark layer over the screen. The game plays the sound of the heavy rain."],
        files: &[(23, "Rain", Kind::Effect), (29, "Lightning (small)", Kind::Effect), (30, "Lightning (medium)", Kind::Effect), (31, "Lightning (large)", Kind::Effect), (33, "Dark layer", Kind::Effect)],
    },
    Weather {
        name: "Extremely harsh sunlight",
        notes: &["Five files: the sunlight, a fire for each size of Pokémon (small, medium, large), and a light layer over the screen. The game plays no sound for it."],
        files: &[(25, "Sunlight", Kind::Effect), (26, "Fire (small)", Kind::Effect), (27, "Fire (medium)", Kind::Effect), (28, "Fire (large)", Kind::Effect), (32, "Light layer", Kind::Effect)],
    },
    Weather { name: "Strong winds", notes: &["The strong winds have one effect (wind and sand). The game plays the sound of the sandstorm."], files: &[(24, "Wind and sand", Kind::Effect)] },
];

/// A weather of the world: its name is the one of the Zone page. The pack of the weather is a file of the archive `a/0/6/0`.
struct WorldWeather {
    name: &'static str,
    /// The number of the file in the archive, when the weather has one.
    file: Option<usize>,
    notes: &'static [&'static str],
}

/// The weathers of the world, in the order of the Zone page (the number of the weather is the place).
const WORLD: [WorldWeather; 9] = [
    WorldWeather { name: "Sunny", file: None, notes: &["This weather has no effect in the game: nothing to change here."] },
    WorldWeather { name: "Rain", file: Some(4), notes: &["Rain streaks over the screen, drops and splashes on the ground. The game plays the sound of the rain."] },
    WorldWeather { name: "Thunderstorm", file: Some(7), notes: &["Like the rain, with lightning. The game plays the sound of the rain."] },
    WorldWeather { name: "Fog", file: Some(3), notes: &["A mist over the screen. No sound."] },
    WorldWeather { name: "Volcanic ash", file: Some(0), notes: &["Ash that falls. No sound."] },
    WorldWeather { name: "Sandstorm", file: Some(5), notes: &["Sand that crosses the screen. The game plays the sound of the sandstorm."] },
    WorldWeather { name: "Clouds", file: Some(1), notes: &["The effect of the clouds has one dummy emitter: the clouds themselves are part of the sky, which has its colours in the code."] },
    WorldWeather { name: "Downpour", file: Some(6), notes: &["A hard rain, with its splashes. The game plays the sound of the heavy rain."] },
    WorldWeather { name: "Harsh sunlight", file: Some(2), notes: &["Bands of light and heat over the screen. No sound."] },
];

/// What each part of a pack of the world weather is, from the part 1 (the part 0 is the effect).
const WORLD_PARTS: [&str; 6] = ["Screen layer (3D model)", "Screen layer (material)", "Screen layer (motion)", "Ground splash (3D model)", "Ground splash (material)", "Ground splash (motion)"];

/// A picture of a 3D part, with its texture.
struct Row {
    part: usize,
    name: String,
    width: usize,
    height: usize,
    rgba: Vec<u8>,
    texture: egui::TextureHandle,
}

/// The pictures of the 3D parts of the open world weather.
#[derive(Default)]
struct Pictures {
    /// What the rows were made for: the file and a sum of the bytes of the parts.
    made_for: Option<(usize, u64)>,
    rows: Vec<Row>,
    status: Option<(bool, String)>,
}

/// The Weather page.
pub struct WeatherPage {
    /// 0 for the battles, 1 for the world.
    tab: usize,
    chosen: [usize; 2],
    /// The file that is open, in the files of the weather (a battle weather has up to five).
    file: usize,
    battle: EffectPage,
    world: EffectPage,
    pictures: Pictures,
    retired: sango_ui::retired::Retired,
}

impl Default for WeatherPage {
    fn default() -> Self {
        let battle_files: Vec<(usize, String)> = BATTLE.iter().flat_map(|w| w.files.iter().filter(|f| f.2 == Kind::Effect).map(|f| (f.0, format!("{} - {}", w.name, f.1)))).collect();
        let world_files: Vec<(usize, String)> = WORLD.iter().filter_map(|w| w.file.map(|file| (file, w.name.to_string()))).collect();
        WeatherPage {
            tab: 0,
            chosen: [0, 1],
            file: 0,
            battle: EffectPage::with_source(Source { title: "Weather", archive: BATTLE_ARCHIVE, folder: BATTLE_FOLDER, files: Some(battle_files), packed: false, compressed: false }),
            world: EffectPage::with_source(Source { title: "Weather", archive: WORLD_ARCHIVE, folder: WORLD_FOLDER, files: Some(world_files), packed: true, compressed: true }),
            pictures: Pictures::default(),
            retired: Default::default(),
        }
    }
}

/// Turns a picture upside down: the pictures of the 3D models start from the bottom row.
fn flip_rows(rgba: &[u8], width: usize) -> Vec<u8> {
    rgba.chunks(width * 4).rev().flatten().copied().collect()
}

/// A sum that changes when a byte changes (to know when the pictures must be read again).
fn sum(parts: &[(usize, &[u8])]) -> u64 {
    parts.iter().flat_map(|(_, bytes)| bytes.iter()).fold(0xcbf29ce484222325u64, |hash, &byte| (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3))
}

impl WeatherPage {
    fn active(&mut self) -> &mut EffectPage {
        if self.tab == 0 { &mut self.battle } else { &mut self.world }
    }

    /// The pictures of the 3D parts of the open pack: they are read again when the parts or the file change.
    fn refresh_pictures(&mut self, ctx: &egui::Context) {
        let file = self.world.file();
        let parts = self.world.other_parts();
        let stamp = (file, sum(&parts));
        if self.pictures.made_for == Some(stamp) {
            return;
        }
        let mut rows = Vec::new();
        for (part, bytes) in &parts {
            if let Ok(list) = sango_core::model::parse_textures(bytes) {
                for texture in list {
                    let rgba = flip_rows(&texture.rgba, texture.width);
                    let image = egui::ColorImage::from_rgba_unmultiplied([texture.width, texture.height], &rgba);
                    let handle = ctx.load_texture(format!("weather/{file}/{part}/{}", texture.name), image, egui::TextureOptions::LINEAR);
                    rows.push(Row { part: *part, name: texture.name, width: texture.width, height: texture.height, rgba, texture: handle });
                }
            }
        }
        for old in self.pictures.rows.drain(..) {
            self.retired.keep(old.texture);
        }
        self.pictures.rows = rows;
        self.pictures.made_for = Some(stamp);
    }

    /// The card with the pictures of the 3D parts of the world weather: each one can be saved as a PNG and replaced by a PNG of the same size.
    fn pictures_card(&mut self, ui: &mut egui::Ui) {
        self.refresh_pictures(ui.ctx());
        let mut export: Option<usize> = None;
        let mut import: Option<usize> = None;
        let count = self.pictures.rows.len();
        widget::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(widget::title(&format!("Pictures of the 3D parts ({count})")));
            if count == 0 {
                ui.label(widget::hint("The 3D parts of this weather have no picture that can be read."));
                return;
            }
            ui.label(widget::hint("The layer that covers the screen and the splashes use these pictures. A new picture needs the same size."));
            for (at, row) in self.pictures.rows.iter().enumerate() {
                ui.horizontal(|ui| {
                    let side = 72.0;
                    let scale = (side / row.width as f32).min(side / row.height as f32).min(4.0);
                    ui.allocate_ui(egui::vec2(side, side), |ui| {
                        ui.centered_and_justified(|ui| {
                            ui.add(egui::Image::new((row.texture.id(), egui::vec2(row.width as f32 * scale, row.height as f32 * scale))));
                        });
                    });
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new(&row.name).strong());
                        ui.label(widget::hint(&format!("{} - {} x {} pixels", WORLD_PARTS.get(row.part - 1).copied().unwrap_or("3D part"), row.width, row.height)));
                        ui.horizontal(|ui| {
                            if widget::button(ui, "Export") {
                                export = Some(at);
                            }
                            if widget::button(ui, "Import") {
                                import = Some(at);
                            }
                        });
                    });
                });
            }
        });
        if let Some(at) = export {
            let row = &self.pictures.rows[at];
            if let Some(path) = rfd::FileDialog::new().set_file_name(format!("{}.png", row.name)).add_filter("PNG picture", &["png"]).save_file() {
                let result = image::RgbaImage::from_raw(row.width as u32, row.height as u32, row.rgba.clone()).ok_or("Bad picture.".to_string()).and_then(|img| img.save(&path).map_err(|e| e.to_string()));
                self.pictures.status = Some(match result {
                    Ok(()) => (true, format!("Saved {}.", path.display())),
                    Err(message) => (false, message),
                });
            }
        }
        if let Some(at) = import {
            let (part, name) = (self.pictures.rows[at].part, self.pictures.rows[at].name.clone());
            if let Some(path) = rfd::FileDialog::new().add_filter("PNG picture", &["png"]).pick_file() {
                let result = (|| -> Result<(), String> {
                    let image = image::open(&path).map_err(|e| e.to_string())?.to_rgba8();
                    let bytes = self.world.other_parts().into_iter().find(|(n, _)| *n == part).map(|(_, b)| b.to_vec()).ok_or("This part is not in the pack.")?;
                    let new = sango_core::model::replace_texture(&bytes, &name, &flip_rows(image.as_raw(), image.width() as usize))?;
                    self.world.set_part(part, &new)
                })();
                self.pictures.status = Some(match result {
                    Ok(()) => (true, format!("{name} is replaced. Save for the game to keep it.")),
                    Err(message) => (false, message),
                });
            }
        }
        if let Some((good, message)) = &self.pictures.status {
            ui.label(egui::RichText::new(message).color(if *good { color::GREEN } else { color::ROSE }));
        }
    }
}

impl Module for WeatherPage {
    fn title(&self) -> &str {
        "Weather"
    }

    fn icon(&self) -> &str {
        "🌧"
    }

    fn unsaved(&self) -> bool {
        self.battle.unsaved() || self.world.unsaved()
    }

    fn save_changes(&mut self, ctx: &egui::Context, session: &mut Session) {
        self.battle.save_changes(ctx, session);
        self.world.save_changes(ctx, session);
    }

    fn ui(&mut self, ui: &mut egui::Ui, session: &mut Session) {
        self.retired.tick(ui.ctx());
        ui.heading("Weather");
        if session.dump.is_none() {
            widget::missing_card(ui, session.missing().unwrap_or("Choose the dump of the game on the Home page."));
            return;
        }
        widget::tabs(ui, "weather_system", &["Battle", "World"], &mut self.tab);
        let tab = self.tab;
        let names: Vec<&str> = if tab == 0 { BATTLE.iter().map(|w| w.name).collect() } else { WORLD.iter().map(|w| w.name).collect() };
        let mut chosen = self.chosen[tab];
        if widget::tabs(ui, if tab == 0 { "weather_battle" } else { "weather_world" }, &names, &mut chosen) {
            self.file = 0;
        }
        self.chosen[tab] = chosen;
        // What the game does with this weather.
        let (notes, files): (&[&str], Vec<(usize, &str, Kind)>) = if tab == 0 {
            (BATTLE[chosen].notes, BATTLE[chosen].files.to_vec())
        } else {
            let weather = &WORLD[chosen];
            (weather.notes, weather.file.map(|file| (file, weather.name, Kind::Effect)).into_iter().collect())
        };
        widget::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            for note in notes {
                ui.label(widget::hint(note));
            }
            if tab == 1 {
                ui.label(widget::hint("The weather of a map is chosen on the Zone page. The game changes it itself on some routes (a story event, a flag): that is in the code."));
            } else {
                ui.label(widget::hint("The rules of the weather (what it does to the Pokémon) are on the Ability page and in the code."));
            }
            if files.len() > 1 {
                self.file = self.file.min(files.len() - 1);
                let labels: Vec<&str> = files.iter().map(|f| f.1).collect();
                widget::tabs(ui, "weather_file", &labels, &mut self.file);
            }
        });
        let Some(&(number, _, kind)) = files.get(self.file.min(files.len().saturating_sub(1))) else {
            return;
        };
        match kind {
            Kind::Model => {
                widget::card(ui, |ui| ui.label(widget::hint("This file is a 3D model, not an effect. Its pictures are on the Environment page.")));
            }
            Kind::Effect => {
                let page = self.active();
                page.choose(number);
                if tab == 1 {
                    egui::CollapsingHeader::new("3D parts").id_salt("weather_pictures").show(ui, |ui| self.pictures_card(ui));
                }
                self.active().show(ui, session, false);
            }
        }
    }
}

/// The files of the weather on the SD card, for the tests of other crates.
pub fn sd_files(sd: &SdCard) -> Vec<String> {
    let mut files = sd.files_in(WORLD_FOLDER);
    files.extend(sd.files_in(BATTLE_FOLDER));
    files
}

#[cfg(test)]
mod test {
    use super::*;
    use sango_core::{Dump, Garc};

    #[test]
    fn the_names_are_the_ones_of_the_rules() {
        for (place, weather) in BATTLE.iter().enumerate() {
            let (number, name) = sango_rules::WEATHERS[place];
            assert_eq!(number as usize, place + 1);
            assert_eq!(weather.name, name);
        }
    }

    /// With the dump: every effect of the weather opens as an effect, the packs of the world have the parts that the page names, and a new
    /// first part of another size keeps the pack readable.
    #[test]
    fn the_files_of_the_weather_are_read_and_a_pack_is_made_again() {
        let Ok(root) = std::env::var("SANGO_DUMP") else { return };
        let dump = Dump::open(&root).unwrap();
        let battle = Garc::open(&dump.archive(BATTLE_ARCHIVE)).unwrap();
        for weather in &BATTLE {
            for &(file, label, kind) in weather.files {
                let bytes = battle.first_file_decompressed(file).unwrap();
                match kind {
                    Kind::Effect => assert!(sango_effect::Effect::parse(&bytes).is_ok(), "{} {label}", weather.name),
                    Kind::Model => assert_eq!(&bytes[..4], b"BCH\0", "{} {label}", weather.name),
                }
            }
        }
        let world = Garc::open(&dump.archive(WORLD_ARCHIVE)).unwrap();
        let mut checked = 0;
        for weather in &WORLD {
            let Some(file) = weather.file else { continue };
            let pack = world.first_file_decompressed(file).unwrap();
            let parts = sango_effect::pack_parts(&pack).unwrap();
            assert!(parts.len() == 4 || parts.len() == 7, "{}: {} parts", weather.name, parts.len());
            assert!(sango_effect::Effect::parse(&pack[parts[0].0..parts[0].1]).is_ok(), "{}", weather.name);
            assert_eq!(&pack[parts[1].0..parts[1].0 + 4], b"BCH\0");
            // The same bytes in the first part give the same pack.
            assert_eq!(sango_effect::with_first_part(&pack, &pack[parts[0].0..parts[0].1]).unwrap(), pack);
            checked += 1;
        }
        assert_eq!(checked, 8, "the eight packs of the world weather were checked");
    }

    /// With the dump: with the keys alone, the tabs of the systems, of the weathers and of the files open.
    #[test]
    fn the_keys_reach_the_tabs() {
        let Ok(root) = std::env::var("SANGO_DUMP") else { return };
        let folder = std::env::temp_dir().join(format!("sango_weather_keys_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let sd = SdCard::open_with(&folder.to_string_lossy(), Some(folder.join("work"))).unwrap();
        let mut session = Session { dump: Some(Dump::open(&root).unwrap()), sd: Some(sd), focus_page: true, ..Session::default() };
        let mut page = WeatherPage::default();
        let ctx = egui::Context::default();
        let mut frame = |page: &mut WeatherPage, key: Option<(egui::Key, egui::Modifiers)>| {
            let events = key.map(|(key, modifiers)| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers });
            let modifiers = key.map_or_else(Default::default, |(_, modifiers)| modifiers);
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1326.0, 785.0))), events: events.into_iter().collect(), modifiers, ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    widget::update_navigation(ui);
                    page.ui(ui, &mut session);
                });
            });
        };
        let active = || ctx.data(|d| d.get_temp::<egui::Id>(egui::Id::new("sango_active_widget")));
        let right = (egui::Key::ArrowRight, egui::Modifiers::NONE);
        let jump = (egui::Key::ArrowDown, egui::Modifiers::CTRL);
        for _ in 0..3 {
            frame(&mut page, None);
        }
        // The focus starts on the tabs of the systems; Right opens the world.
        assert_eq!(active(), Some(widget::tab_id("weather_system", 0)));
        frame(&mut page, Some(right));
        frame(&mut page, None);
        assert_eq!(page.tab, 1);
        // The next row of tabs: the weathers of the world; Right chooses the next weather.
        for _ in 0..3 {
            if active() == Some(widget::tab_id("weather_world", page.chosen[1])) {
                break;
            }
            frame(&mut page, Some(jump));
            frame(&mut page, None);
        }
        assert_eq!(active(), Some(widget::tab_id("weather_world", page.chosen[1])), "the tabs of the weathers are reached");
        let before = page.chosen[1];
        frame(&mut page, Some(right));
        frame(&mut page, None);
        assert_eq!(page.chosen[1], before + 1);
        // The battle weather with five files: its tabs of files change the file.
        page.tab = 0;
        page.chosen[0] = 4;
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("sango_active_widget"), widget::tab_id("weather_battle", 4)));
        frame(&mut page, None);
        frame(&mut page, None);
        for _ in 0..3 {
            if active() == Some(widget::tab_id("weather_file", page.file)) {
                break;
            }
            frame(&mut page, Some(jump));
            frame(&mut page, None);
        }
        assert_eq!(active(), Some(widget::tab_id("weather_file", page.file)), "the tabs of the files are reached");
        frame(&mut page, Some(right));
        frame(&mut page, None);
        assert_eq!(page.file, 1);
        assert!(!page.unsaved(), "the keys that choose change nothing");
        let _ = std::fs::remove_dir_all(&folder);
    }
}
