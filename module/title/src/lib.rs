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

//! The Title Screen page: the screen that the game shows when it starts.
//!
//! A title screen is two sequences that play at the same time, one for each screen. The archive 162 has the title screen of Alpha
//! Sapphire (files 3 and 86) and the one of Omega Ruby (files 2 and 85): the settings of the plugin (the tab Options of the page) choose the one
//! that plays, also on Alpha Sapphire. A sequence is a list of steps with their first and last frame: it makes the camera, the light, the 3D models, the particles, the Pokémon, the logo and
//! the music. The files that the steps name are in the archive 152. See `sequence.rs` for the format and `store.rs` for the files.

mod commands;
mod pokemon;
mod sequence;
mod store;

mod page;
mod preview;

pub use page::TitlePage;
