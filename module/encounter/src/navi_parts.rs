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

//! The parts of the DexNav screen that the Encounter page moves.
//!
//! A part of the layout has a number (the name of the pane in the file is that number in base 36). The list gives each part the name that the
//! page shows and the group that it is in. Made from the layout of the game.

/// A part: its number in the layout, its name and its group.
pub const PARTS: [(u32, &str, &str); 60] = [
    (4, "Pokémon 1", "The Pokémon of the list"),
    (8, "Pokémon 2", "The Pokémon of the list"),
    (14, "Pokémon 3", "The Pokémon of the list"),
    (20, "Pokémon 4", "The Pokémon of the list"),
    (26, "Pokémon 5", "The Pokémon of the list"),
    (32, "Pokémon 6", "The Pokémon of the list"),
    (38, "Pokémon 7", "The Pokémon of the list"),
    (44, "Pokémon 8", "The Pokémon of the list"),
    (50, "Pokémon 9", "The Pokémon of the list"),
    (56, "Pokémon 10", "The Pokémon of the list"),
    (62, "Pokémon 11", "The Pokémon of the list"),
    (68, "Pokémon 12", "The Pokémon of the list"),
    (74, "Pokémon 13", "The Pokémon of the list"),
    (80, "Pokémon 14", "The Pokémon of the list"),
    (86, "Pokémon 15", "The Pokémon of the list"),
    (92, "Pokémon 16", "The Pokémon of the list"),
    (98, "Pokémon 17", "The Pokémon of the list"),
    (104, "Pokémon 18", "The Pokémon of the list"),
    (151, "Pokémon 19", "The Pokémon of the list"),
    (157, "Pokémon 20", "The Pokémon of the list"),
    (112, "Ground place 1", "Places of the Pokémon of the ground"),
    (124, "Ground place 2", "Places of the Pokémon of the ground"),
    (125, "Ground place 3", "Places of the Pokémon of the ground"),
    (126, "Ground place 4", "Places of the Pokémon of the ground"),
    (127, "Ground place 5", "Places of the Pokémon of the ground"),
    (128, "Ground place 6", "Places of the Pokémon of the ground"),
    (129, "Ground place 7", "Places of the Pokémon of the ground"),
    (130, "Ground place 8", "Places of the Pokémon of the ground"),
    (131, "Ground place 9", "Places of the Pokémon of the ground"),
    (132, "Ground place 10", "Places of the Pokémon of the ground"),
    (133, "Ground place 11", "Places of the Pokémon of the ground"),
    (134, "Ground place 12", "Places of the Pokémon of the ground"),
    (135, "Ground place 13", "Places of the Pokémon of the ground"),
    (148, "Ground place 14", "Places of the Pokémon of the ground"),
    (149, "Ground place 15", "Places of the Pokémon of the ground"),
    (113, "Water place 1", "Places of the Pokémon of the water"),
    (119, "Water place 2", "Places of the Pokémon of the water"),
    (120, "Water place 3", "Places of the Pokémon of the water"),
    (121, "Water place 4", "Places of the Pokémon of the water"),
    (122, "Water place 5", "Places of the Pokémon of the water"),
    (123, "Water place 6", "Places of the Pokémon of the water"),
    (192, "Water place 7", "Places of the Pokémon of the water"),
    (193, "Water place 8", "Places of the Pokémon of the water"),
    (194, "Water place 9", "Places of the Pokémon of the water"),
    (114, "Fishing place 1", "Places of the Pokémon of the fishing rods"),
    (115, "Fishing place 2", "Places of the Pokémon of the fishing rods"),
    (116, "Fishing place 3", "Places of the Pokémon of the fishing rods"),
    (117, "Fishing place 4", "Places of the Pokémon of the fishing rods"),
    (118, "Fishing place 5", "Places of the Pokémon of the fishing rods"),
    (150, "Fishing place 6", "Places of the Pokémon of the fishing rods"),
    (146, "Name of the map", "Other parts"),
    (174, "Ball 1", "Other parts"),
    (176, "Ball 2", "Other parts"),
    (110, "Complete mark 1", "Other parts"),
    (188, "Complete mark 2", "Other parts"),
    (190, "Complete mark 3", "Other parts"),
    (216, "Complete mark 4", "Other parts"),
    (195, "Text", "Other parts"),
    (178, "Screen", "Other parts"),
    (171, "Frame", "Other parts"),
];
