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

//! The wallpapers of the boxes: their names and their pictures, from the files of the game.

use sango_core::text::{TextFile, LANGUAGES};
use sango_core::{Dump, Garc, SdCard};
use sango_layout::bundle::Bundle;
use sango_ui::egui;
use std::collections::HashMap;

/// The number of wallpapers that a box can have.
pub const COUNT: usize = 24;

/// The archive of the screen of the boxes: its first file has the pictures.
const ARCHIVE: usize = 103;
/// The same file on the SD card, when the page Layout changed it.
const ON_CARD: &str = "layout/103/0.bin";
/// The file of the texts of the screen of the boxes, and the line of the name of the first wallpaper.
const NAMES: usize = 152;
const FIRST_NAME: usize = 51;

/// The wallpapers of the game.
#[derive(Default)]
pub struct Wallpapers {
    pub names: Vec<String>,
    /// The picture files, in the order of the numbers.
    files: Vec<Vec<u8>>,
    textures: HashMap<usize, egui::TextureHandle>,
}

/// A text in capitals as a name: "POKÉ CENTER" gives "Poké Center".
fn as_name(text: &str) -> String {
    let words = text.split(' ').map(|word| {
        let mut letters = word.chars();
        letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters.flat_map(char::to_lowercase)).collect())
    });
    words.collect::<Vec<String>>().join(" ")
}

impl Wallpapers {
    /// Reads the names (English) and the picture files. A name or a picture that is not there stays empty.
    pub fn read(dump: &Dump, sd: Option<&SdCard>) -> Wallpapers {
        const ENGLISH: usize = 2;
        let on_card = sd.and_then(|sd| sd.read(&sango_core::text::sd_path(ENGLISH, NAMES)));
        let text = on_card
            .or_else(|| Garc::open(&dump.archive(LANGUAGES[ENGLISH].archive)).ok()?.first_file(NAMES).map(<[u8]>::to_vec))
            .and_then(|bytes| TextFile::from_bytes(&bytes).ok());
        let names = (0..COUNT)
            .map(|n| text.as_ref().and_then(|file| file.text(FIRST_NAME + n)).map_or_else(|| format!("Wallpaper {}", n + 1), |name| as_name(&name)))
            .collect();
        let bundle = sd
            .and_then(|sd| sd.read(ON_CARD))
            .or_else(|| Garc::open(&dump.archive(ARCHIVE)).ok()?.first_file(0).map(<[u8]>::to_vec))
            .and_then(|bytes| Bundle::parse(&bytes).ok());
        let files = (0..COUNT)
            .map(|n| bundle.as_ref().and_then(|bundle| bundle.darc.find(&format!("box_wp{:02}.bclim", n + 1))).map_or_else(Vec::new, |file| file.data.clone()))
            .collect();
        Wallpapers { names, files, textures: HashMap::new() }
    }

    /// The picture of a wallpaper.
    pub fn picture(&mut self, ctx: &egui::Context, number: usize) -> Option<&egui::TextureHandle> {
        if !self.textures.contains_key(&number) {
            let picture = sango_layout::tex::decode(self.files.get(number)?).ok()?;
            let image = egui::ColorImage::from_rgba_unmultiplied([picture.width, picture.height], &picture.rgba);
            self.textures.insert(number, sango_ui::textures::load(ctx, format!("box_wallpaper_{number}"), image, egui::TextureOptions::LINEAR));
        }
        self.textures.get(&number)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn the_game_has_a_name_and_a_picture_for_each_wallpaper() {
        let Ok(root) = std::env::var("SANGO_DUMP") else { return };
        let wallpapers = Wallpapers::read(&Dump::open(&root).unwrap(), None);
        assert_eq!((wallpapers.names[0].as_str(), wallpapers.names[12].as_str(), wallpapers.names[23].as_str()), ("Forest", "Poké Center", "Special 8"));
        for file in &wallpapers.files {
            let picture = sango_layout::tex::decode(file).unwrap();
            assert_eq!((picture.width, picture.height), (220, 210));
        }
    }
}
