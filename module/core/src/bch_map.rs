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


//! The places of the things of a model file (BCH): its header, its sections, the colors of its materials, its tables of the
//! light and its pictures. The page Archive shows them over the bytes.

use crate::model::File;

/// What a region holds, to show its value.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// Characters, with the 0 that ends them.
    Text,
    U8,
    U16,
    U32,
    /// A color: red, green, blue, opacity.
    Color,
    /// Bytes that are described by the note only.
    Data(String),
}

/// A part of a model file.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub start: usize,
    pub length: usize,
    pub name: String,
    pub content: Content,
}

fn region(start: usize, length: usize, name: impl Into<String>, content: Content) -> Region {
    Region { start, length, name: name.into(), content }
}

/// The regions of a model file: the precise ones first, then the sections, which cover what the others do not.
pub fn regions(data: &[u8]) -> Result<(Vec<Region>, Vec<Region>), String> {
    let file = File::new(data)?;
    let word = |at: usize| file.u32(at).unwrap_or(0) as usize;
    let mut fields = vec![
        region(0, 4, "Signature", Content::Text),
        region(4, 1, "Oldest reader version", Content::U8),
        region(5, 1, "Newest reader version", Content::U8),
        region(6, 2, "Version of the converter", Content::U16),
    ];
    const SECTIONS: [&str; 6] = ["Contents", "Strings", "GPU commands", "Raw data", "Second raw data", "Relocation table"];
    let mut sections = Vec::new();
    for (k, name) in SECTIONS.iter().enumerate() {
        let (at, length_at) = (8 + 4 * k, 32 + 4 * k);
        fields.push(region(at, 4, format!("Offset of the section {name}"), Content::U32));
        fields.push(region(length_at, 4, format!("Size of the section {name}"), Content::U32));
        let (start, length) = (word(at), word(length_at));
        if length > 0 && start + length <= data.len() {
            sections.push(region(start, length, *name, Content::Data(format!("Section {name}"))));
        }
    }
    fields.push(region(56, 4, "Size of the data made at load", Content::U32));
    fields.push(region(60, 4, "Size of the commands made at load", Content::U32));
    fields.push(region(64, 2, "Flags", Content::U16));
    fields.push(region(66, 2, "Number of addresses made at load", Content::U16));
    let content = file.content;
    // The first words of the contents: for each kind of thing, the table, the number and the names.
    const KINDS: [&str; 15] = ["models", "materials", "shaders", "textures", "light tables", "lights", "cameras", "fogs", "environments", "skeleton animations", "material animations", "visibility animations", "light animations", "camera animations", "fog animations"];
    for (k, kind) in KINDS.iter().enumerate() {
        let at = content + 12 * k;
        fields.push(region(at, 4, format!("Table of the {kind}"), Content::U32));
        fields.push(region(at + 4, 4, format!("Number of {kind}"), Content::U32));
        fields.push(region(at + 8, 4, format!("Names of the {kind}"), Content::U32));
    }
    // The strings, one by one.
    let strings = word(12);
    let mut at = strings;
    let end = strings + word(36);
    while at < end.min(data.len()) {
        let length = data[at..end.min(data.len())].iter().position(|&b| b == 0).map_or(end - at, |n| n + 1);
        if length > 1 {
            fields.push(region(at, length, "Name", Content::Text));
        }
        at += length;
    }
    // The colors of the materials.
    if let Ok(places) = crate::model_colors::places(&file) {
        for place in places {
            for k in 0..6 {
                fields.push(region(place.params + 0x6c + 4 * k, 4, format!("Material {}: color {k}", place.name), Content::Color));
            }
        }
    }
    // The tables of the light.
    let (list, count) = (content + word(content + 48), word(content + 52));
    for set in 0..count.min(64) {
        let at = content + word(list + 4 * set);
        let (samplers, length, set_name) = (content + word(at), word(at + 4), file.name(word(at + 8) as u32));
        for k in 0..length.min(64) {
            let sampler = samplers + 16 * k;
            let start = file.commands + word(sampler + 4);
            let name = file.name(word(sampler + 12) as u32);
            fields.push(region(start, 4 * word(sampler + 8), format!("Light table {set_name} / {name}"), Content::Data("256 values of 12 bits, each with its difference to the next one, as GPU commands".into())));
        }
    }
    // The pictures.
    for (name, start, length, width, height, format) in crate::model::texture_places(data).unwrap_or_default() {
        const FORMATS: [&str; 14] = ["RGBA8", "RGB8", "RGBA5551", "RGB565", "RGBA4", "LA8", "HILO8", "L8", "A8", "LA4", "L4", "A4", "ETC1", "ETC1A4"];
        let format = FORMATS.get(format as usize).copied().unwrap_or("unknown format");
        fields.push(region(start, length, format!("Picture {name}"), Content::Data(format!("{width} × {height} pixels, {format}, in tiles of 8 × 8"))));
    }
    fields.retain(|f| f.length > 0 && f.start + f.length <= data.len());
    Ok((fields, sections))
}
