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

//! The settings file of a Pokémon model (the file 7 of the model, from its first file).
//!
//! It is a bundle with two resources:
//!
//! - The resource 0 has the numbers of the model (64 bytes): the height, the size category, the box of the collisions, the camera
//!   of the Pokémon-Amie and of the Pokédex, and the two chances of the waiting motions.
//! - The resource 1 has the color changes of the shiny Pokémon: a count (1 byte), then for each change the name of a material
//!   (ends with a zero), the number of its constant color (1 byte), padding to 4 bytes from the start of the resource, and
//!   4 numbers (`f32`) that the game adds to the constant color. The colors have values from 0 to 1.
//!
//! All the numbers are little-endian.

use serde::{Deserialize, Serialize};

/// The file of the settings, from the first file of a model.
pub const FILE_OFFSET: usize = 7;
/// The size of the numbers of the model, in bytes.
const NUMBERS_SIZE: usize = 64;
/// The longest name of a material that the game reads.
pub const MAX_MATERIAL_NAME: usize = 31;

/// The numbers of the model.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelNumbers {
    /// The height of the Pokémon, in cm.
    pub height: i32,
    /// The height that the game uses to show the Pokémon, in cm.
    pub display_height: i32,
    /// The size category: 0 small, 1 medium, 2 large.
    pub size: u32,
    /// The lowest corner of the box of the collisions.
    pub box_min: [f32; 3],
    /// The highest corner of the box of the collisions.
    pub box_max: [f32; 3],
    /// The camera: zoom, height offset, turn, turn to the right, turn on the X axis.
    pub camera: [f32; 5],
    /// The chances (in percent) of the second and of the third waiting motion.
    pub wait_chance: [i16; 2],
}

impl ModelNumbers {
    /// Reads the numbers of the resource 0.
    pub fn parse(bytes: &[u8]) -> Result<ModelNumbers, String> {
        if bytes.len() < NUMBERS_SIZE {
            return Err("The numbers of the model are too short.".into());
        }
        let int = |at: usize| i32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        let float = |at: usize| f32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        let short = |at: usize| i16::from_le_bytes([bytes[at], bytes[at + 1]]);
        Ok(ModelNumbers {
            height: int(0),
            display_height: int(4),
            size: int(8) as u32,
            box_min: [float(12), float(16), float(20)],
            box_max: [float(24), float(28), float(32)],
            camera: [float(36), float(40), float(44), float(48), float(52)],
            wait_chance: [short(56), short(58)],
        })
    }

    /// Writes the numbers over the resource 0 and keeps the bytes that this program does not know.
    pub fn write_over(&self, bytes: &[u8]) -> Vec<u8> {
        let mut out = bytes.to_vec();
        out.resize(out.len().max(NUMBERS_SIZE), 0);
        out[0..4].copy_from_slice(&self.height.to_le_bytes());
        out[4..8].copy_from_slice(&self.display_height.to_le_bytes());
        out[8..12].copy_from_slice(&self.size.to_le_bytes());
        for (k, value) in self.box_min.iter().chain(&self.box_max).chain(&self.camera).enumerate() {
            out[12 + 4 * k..16 + 4 * k].copy_from_slice(&value.to_le_bytes());
        }
        out[56..58].copy_from_slice(&self.wait_chance[0].to_le_bytes());
        out[58..60].copy_from_slice(&self.wait_chance[1].to_le_bytes());
        out
    }
}

/// A change of a constant color of a material for the shiny Pokémon: the game adds `offset` to the color.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColorChange {
    pub material: String,
    /// The number of the constant color of the material (0 to 5).
    pub constant: u8,
    /// Red, green, blue and alpha. The values are from -1 to 1.
    pub offset: [f32; 4],
}

/// Reads the color changes of the resource 1.
pub fn parse_changes(bytes: &[u8]) -> Result<Vec<ColorChange>, String> {
    let Some(&count) = bytes.first() else { return Ok(Vec::new()) };
    let mut at = 1;
    let mut changes = Vec::new();
    for _ in 0..count {
        let end = bytes.get(at..).and_then(|rest| rest.iter().position(|b| *b == 0)).ok_or("A material name is cut.")? + at;
        let material = String::from_utf8_lossy(&bytes[at..end]).to_string();
        at = end + 1;
        let constant = *bytes.get(at).ok_or("A color change is cut.")?;
        at += 1;
        at = (at + 3) & !3;
        let values = bytes.get(at..at + 16).ok_or("A color change is cut.")?;
        let offset = std::array::from_fn(|k| f32::from_le_bytes([values[4 * k], values[4 * k + 1], values[4 * k + 2], values[4 * k + 3]]));
        at += 16;
        changes.push(ColorChange { material, constant, offset });
    }
    Ok(changes)
}

/// The bytes of the resource 1 for a list of color changes, with the size a multiple of 4.
pub fn changes_bytes(changes: &[ColorChange]) -> Vec<u8> {
    let mut out = vec![changes.len().min(255) as u8];
    for change in changes.iter().take(255) {
        let name: Vec<u8> = change.material.bytes().take(MAX_MATERIAL_NAME).collect();
        out.extend_from_slice(&name);
        out.push(0);
        out.push(change.constant);
        while out.len() % 4 != 0 {
            out.push(0);
        }
        for value in change.offset {
            out.extend_from_slice(&value.to_le_bytes());
        }
    }
    while out.len() % 4 != 0 {
        out.push(0);
    }
    out
}

/// The changes of a model file of settings, with its numbers.
pub fn read(bundle: &[u8]) -> Result<(ModelNumbers, Vec<ColorChange>), String> {
    let (_, parts) = crate::bundle::split(bundle)?;
    let numbers = ModelNumbers::parse(parts.first().ok_or("The file of settings is empty.")?)?;
    let changes = parse_changes(parts.get(1).copied().unwrap_or(&[]))?;
    Ok((numbers, changes))
}

/// The file of settings with new numbers and/or new color changes. A `None` keeps what the file has.
pub fn rewrite(bundle: &[u8], numbers: Option<&ModelNumbers>, changes: Option<&[ColorChange]>) -> Result<Vec<u8>, String> {
    let mut out = bundle.to_vec();
    if let Some(numbers) = numbers {
        let (_, parts) = crate::bundle::split(&out)?;
        let part = numbers.write_over(parts.first().ok_or("The file of settings is empty.")?);
        out = crate::bundle::replace_part_with(&out, 0, &part, 4)?;
    }
    if let Some(changes) = changes {
        out = crate::bundle::replace_part_with(&out, 1, &changes_bytes(changes), 4)?;
    }
    Ok(out)
}

/// The steps of the mix of each material of a model, to give back to [`shade`].
pub fn steps_of(model: &crate::model::Model) -> Vec<Vec<crate::model::Stage>> {
    model.materials.iter().map(|material| material.stages.clone()).collect()
}

/// The steps of the materials with new constant colors (material, color number, color): the steps that take a color get it.
pub fn recolor(model: &crate::model::Model, base: &[Vec<crate::model::Stage>], colors: &[(String, u8, [u8; 3])]) -> Vec<Vec<crate::model::Stage>> {
    let mut out = base.to_vec();
    for (material, steps) in model.materials.iter().zip(out.iter_mut()) {
        for (_, constant, rgb) in colors.iter().filter(|c| c.0 == material.name) {
            for (place, stage) in steps.iter_mut().enumerate() {
                if material.colour_slots.get(place) == Some(constant) {
                    stage.constant[..3].copy_from_slice(rgb);
                }
            }
        }
    }
    out
}

/// Gives the model the colors of a shiny Pokémon: the steps of each material start from `base` (see [`steps_of`]), and each change adds
/// its numbers to the color of the steps that use the constant color of the change.
pub fn shade(model: &mut crate::model::Model, base: &[Vec<crate::model::Stage>], changes: &[ColorChange]) {
    for (material, steps) in model.materials.iter_mut().zip(base) {
        material.stages = steps.clone();
        for change in changes.iter().filter(|c| c.material == material.name) {
            for (place, stage) in material.stages.iter_mut().enumerate() {
                if material.colour_slots.get(place) == Some(&change.constant) {
                    for channel in 0..3 {
                        stage.constant[channel] = (f32::from(stage.constant[channel]) + change.offset[channel] * 255.0).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn bundle(numbers: &[u8], changes: &[u8]) -> Vec<u8> {
        let head = 4 + 4 * 3;
        let mut out = vec![b'S', b'T', 2, 0];
        let offsets = [head, head + numbers.len(), head + numbers.len() + changes.len()];
        for o in offsets {
            out.extend_from_slice(&(o as u32).to_le_bytes());
        }
        out.extend_from_slice(numbers);
        out.extend_from_slice(changes);
        out
    }

    #[test]
    fn color_changes_make_the_same_bytes_again() {
        let changes = vec![
            ColorChange { material: "FireStenA".into(), constant: 3, offset: [-0.66, 0.12, 0.73, 0.0] },
            ColorChange { material: "Body".into(), constant: 0, offset: [0.1, 0.0, -0.1, 0.0] },
        ];
        let bytes = changes_bytes(&changes);
        assert_eq!(bytes.len() % 4, 0);
        assert_eq!(parse_changes(&bytes).unwrap(), changes);
        assert_eq!(&bytes[1..11], b"FireStenA ");
    }

    #[test]
    fn the_numbers_are_changed_and_the_rest_stays() {
        let mut numbers = vec![0u8; 64];
        numbers[0..4].copy_from_slice(&97i32.to_le_bytes());
        numbers[8..12].copy_from_slice(&1u32.to_le_bytes());
        numbers[60] = 0xAB;
        let file = bundle(&numbers, &changes_bytes(&[]));
        let (mut read_numbers, changes) = read(&file).unwrap();
        assert_eq!((read_numbers.height, read_numbers.size, changes.len()), (97, 1, 0));
        read_numbers.height = 150;
        read_numbers.camera[0] = 2.5;
        let again = rewrite(&file, Some(&read_numbers), Some(&[ColorChange { material: "X".into(), constant: 4, offset: [1.0, 0.0, 0.0, 0.0] }])).unwrap();
        let (back, changes) = read(&again).unwrap();
        assert_eq!(back, read_numbers);
        assert_eq!(changes[0].constant, 4);
        let (_, parts) = crate::bundle::split(&again).unwrap();
        assert_eq!(parts[0][60], 0xAB);
    }
}
