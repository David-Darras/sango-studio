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

//! The Menu page: the maker of a ROM sets the credits of the splash screen and chooses the entries of the plugin menu that the player
//! does not see. The page writes `rom.ini`. The list of the entries comes with the studio (`data/menu_tree.txt`, written from the source code of the plugin by `tools/gen_menu_tree.py`).

mod page;
pub mod rom;

pub use page::MenuPage;
