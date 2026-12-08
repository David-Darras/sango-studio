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

//! The Map Properties page: what the game knows of each map besides its ground and its events.
//!
//! For each map: its name on the screen, the music, the weather, the battle background, what the player can do there (Fly, Bicycle,
//! Escape Rope...), how it looks, where Fly puts the player, the water, and the camera. See `data.rs` for the files.

pub mod data;
mod lists;
mod page;

pub use page::ZonePage;
