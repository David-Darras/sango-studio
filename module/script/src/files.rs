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

//! The script files of the game (the archive 29) and the numbers of the scripts that each one holds.
//!
//! Generated from the data of the game. Do not edit by hand.

/// A script file: its place in the archive, the first and the last number of its scripts, and what it is for.
#[derive(Clone, Copy, Debug)]
pub struct ScriptFile {
    pub index: usize,
    pub first: u32,
    pub last: u32,
    pub help: &'static str,
}

pub const FILES: &[ScriptFile] = &[
    ScriptFile { index: 15, first: 2000, last: 2099, help: "Common scripts" },
    ScriptFile { index: 63, first: 2100, last: 2199, help: "Pokémon Center" },
    ScriptFile { index: 77, first: 2200, last: 2224, help: "Day Care" },
    ScriptFile { index: 59, first: 2225, last: 2249, help: "Name rater" },
    ScriptFile { index: 34, first: 2250, last: 2259, help: "Egg hatching" },
    ScriptFile { index: 62, first: 2260, last: 2299, help: "Forgetting, teaching and remembering moves" },
    ScriptFile { index: 4, first: 2500, last: 2799, help: "Talking to a part of the map (attributes of the background)" },
    ScriptFile { index: 53, first: 2800, last: 2819, help: "Items that are found (common events)" },
    ScriptFile { index: 81, first: 3000, last: 4999, help: "Trainers" },
    ScriptFile { index: 81, first: 5000, last: 6999, help: "Trainers of the double battles (2 against 2)" },
    ScriptFile { index: 39, first: 7000, last: 7998, help: "Items on the map" },
    ScriptFile { index: 45, first: 7999, last: 7999, help: "Hidden items" },
    ScriptFile { index: 51, first: 9600, last: 9699, help: "Initialization script" },
    ScriptFile { index: 12, first: 9720, last: 9729, help: "Shared script of Mossdeep City" },
    ScriptFile { index: 2, first: 9730, last: 9739, help: "Shared script of the battle places" },
    ScriptFile { index: 3, first: 9740, last: 9749, help: "Shared script of the battle places (second part)" },
    ScriptFile { index: 13, first: 9750, last: 9759, help: "Shared script of Sootopolis City" },
    ScriptFile { index: 14, first: 9760, last: 9769, help: "Shared script of Sootopolis City (second part)" },
    ScriptFile { index: 5, first: 9770, last: 9779, help: "Shared script of Petalburg City" },
    ScriptFile { index: 7, first: 9780, last: 9789, help: "Shared script of Slateport City" },
    ScriptFile { index: 8, first: 9790, last: 9799, help: "Shared script of Mauville City" },
    ScriptFile { index: 9, first: 9800, last: 9809, help: "Shared script of Mauville City (second part)" },
    ScriptFile { index: 10, first: 9810, last: 9819, help: "Shared script of Rustboro City" },
    ScriptFile { index: 11, first: 9820, last: 9829, help: "Shared script of Lilycove City" },
    ScriptFile { index: 28, first: 9830, last: 9839, help: "Shared script of a cave (first one)" },
    ScriptFile { index: 30, first: 9840, last: 9849, help: "Shared script of a cave" },
    ScriptFile { index: 31, first: 9850, last: 9859, help: "Shared script of a cave (second part)" },
    ScriptFile { index: 55, first: 9860, last: 9869, help: "Shared script of a special place" },
    ScriptFile { index: 67, first: 9870, last: 9879, help: "Shared script of Route 118" },
    ScriptFile { index: 78, first: 9880, last: 9889, help: "Shared script of Littleroot Town" },
    ScriptFile { index: 46, first: 10050, last: 10089, help: "Hidden Machine moves" },
    ScriptFile { index: 64, first: 10090, last: 10093, help: "Distribution event: Diancie" },
    ScriptFile { index: 43, first: 10094, last: 10096, help: "Distribution event: Hoopa" },
    ScriptFile { index: 42, first: 10097, last: 10099, help: "Distribution event: Volcanion" },
    ScriptFile { index: 80, first: 10105, last: 10109, help: "Payment of the tips (common)" },
    ScriptFile { index: 75, first: 10110, last: 10159, help: "Poké Mart" },
    ScriptFile { index: 36, first: 10160, last: 10179, help: "Various map events" },
    ScriptFile { index: 35, first: 10200, last: 10249, help: "Elevators (common)" },
    ScriptFile { index: 57, first: 10250, last: 10269, help: "Mega Stones (common)" },
    ScriptFile { index: 32, first: 10270, last: 10279, help: "Deoxys form change" },
    ScriptFile { index: 40, first: 10280, last: 10289, help: "Fossil revival" },
    ScriptFile { index: 41, first: 10290, last: 10309, help: "Old man of the ship" },
    ScriptFile { index: 54, first: 10310, last: 10314, help: "Judge event" },
    ScriptFile { index: 69, first: 10315, last: 10324, help: "Rotom form change" },
    ScriptFile { index: 50, first: 10325, last: 10329, help: "Item gift of the Pokémon ID lottery" },
    ScriptFile { index: 33, first: 10330, last: 10349, help: "Battle Subway" },
    ScriptFile { index: 76, first: 10350, last: 10379, help: "Sky Battle" },
    ScriptFile { index: 49, first: 10380, last: 10389, help: "Pokédex rating" },
    ScriptFile { index: 60, first: 10390, last: 10399, help: "PGL delivery person" },
    ScriptFile { index: 66, first: 10400, last: 10409, help: "Mystery Gift delivery person" },
    ScriptFile { index: 33, first: 10410, last: 10424, help: "Dummy" },
    ScriptFile { index: 70, first: 10425, last: 10429, help: "Inverse Battle" },
    ScriptFile { index: 79, first: 10430, last: 10439, help: "Boarding the Tidal ship" },
    ScriptFile { index: 29, first: 10440, last: 10449, help: "Shoal Cave: Shell Bell old man" },
    ScriptFile { index: 68, first: 10450, last: 10469, help: "Legendary Pokémon of the secret places (first in the team)" },
    ScriptFile { index: 6, first: 10470, last: 10479, help: "Petalburg Gym: door connection" },
    ScriptFile { index: 83, first: 10480, last: 10489, help: "Vending machines" },
    ScriptFile { index: 52, first: 10490, last: 10499, help: "Interviews" },
    ScriptFile { index: 56, first: 10500, last: 10509, help: "Ladders" },
    ScriptFile { index: 74, first: 10510, last: 10519, help: "Secret Base: tutorial" },
    ScriptFile { index: 27, first: 10520, last: 10539, help: "Contest: reception and other events" },
    ScriptFile { index: 38, first: 10540, last: 10579, help: "Berry plants (talking to a tree)" },
    ScriptFile { index: 47, first: 10580, last: 10609, help: "Events of the player's house" },
    ScriptFile { index: 61, first: 10640, last: 10649, help: "Pokémon memories" },
    ScriptFile { index: 82, first: 10650, last: 10654, help: "Television" },
    ScriptFile { index: 65, first: 10660, last: 10684, help: "Pop-up messages of the map devices" },
    ScriptFile { index: 44, first: 10780, last: 10784, help: "Hidden Power" },
    ScriptFile { index: 58, first: 10830, last: 10839, help: "Minstrel event" },
    ScriptFile { index: 1, first: 10840, last: 10844, help: "O-Powers" },
    ScriptFile { index: 37, first: 10845, last: 10864, help: "Item use on the map (messages of the Bag)" },
    ScriptFile { index: 71, first: 10865, last: 10879, help: "Secret Base: common events" },
    ScriptFile { index: 73, first: 10880, last: 10899, help: "Secret Base: events of the characters" },
    ScriptFile { index: 72, first: 10900, last: 11099, help: "Secret Base: decoration events" },
    ScriptFile { index: 16, first: 12000, last: 12009, help: "Contest: events" },
    ScriptFile { index: 17, first: 12010, last: 12019, help: "Contest: reception and other events (event 2)" },
    ScriptFile { index: 18, first: 12020, last: 12029, help: "Contest: reception and other events (event 3)" },
    ScriptFile { index: 19, first: 12030, last: 12039, help: "Contest: reception and other events (event 4)" },
    ScriptFile { index: 20, first: 12040, last: 12049, help: "Contest: reception and other events (event 5)" },
    ScriptFile { index: 21, first: 12050, last: 12059, help: "Contest: reception and other events (event 6)" },
    ScriptFile { index: 22, first: 12060, last: 12069, help: "Contest: reception and other events (event 7)" },
    ScriptFile { index: 23, first: 12070, last: 12079, help: "Contest: reception and other events (event 8)" },
    ScriptFile { index: 24, first: 12080, last: 12089, help: "Contest: reception and other events (event 9)" },
    ScriptFile { index: 25, first: 12090, last: 12099, help: "Contest: reception and other events (event 10)" },
    ScriptFile { index: 26, first: 12100, last: 12109, help: "Contest: reception and other events (Master rank, event 11)" },
    ScriptFile { index: 0, first: 20000, last: 20009, help: "Common AI of the characters that move by themselves" },
    ScriptFile { index: 84, first: 20010, last: 20010, help: "Friend AI of the Pokémon that follows the player" },
];
