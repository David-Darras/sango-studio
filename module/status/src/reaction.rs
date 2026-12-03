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

//! The reactions of the status conditions in a battle.
//!
//! The game keeps these numbers in its code. The file `status/reaction.csv` of the SD card gives other numbers: each line is
//! `key,value`, and only the numbers that are not the ones of the game are written. The plugin reads the file when a battle starts.

use std::collections::BTreeMap;

/// Where the file is on the SD card.
pub const SD_PATH: &str = "status/reaction.csv";

/// One number of a reaction.
pub struct Def {
    /// The end of the key in the file, after the name of the condition.
    pub key: &'static str,
    pub label: &'static str,
    /// The number of the game.
    pub game: u32,
    pub min: u32,
    pub max: u32,
    /// What the number does, shown over its name.
    pub note: &'static str,
}

/// A status condition: its name, the number of its icon (none for a condition without icon), the start of its keys and its numbers.
pub struct Condition {
    pub name: &'static str,
    pub icon: Option<usize>,
    pub prefix: &'static str,
    pub defs: &'static [Def],
}

const fn def(key: &'static str, label: &'static str, game: u32, min: u32, max: u32, note: &'static str) -> Def {
    Def { key, label, game, min, max, note }
}

pub const CONDITIONS: [Condition; 8] = [
    Condition {
        name: "Paralysis",
        icon: Some(1),
        prefix: "paralysis",
        defs: &[
            def("cannot_move_percent", "Cannot move (%)", 25, 0, 100, "The chance that the Pokémon cannot move at its turn."),
            def("speed_percent", "Speed (%)", 25, 0, 255, "The Speed of the Pokémon, in percent of its normal Speed."),
        ],
    },
    Condition {
        name: "Sleep",
        icon: Some(2),
        prefix: "sleep",
        defs: &[
            def("min_turns", "Shortest sleep (turns)", 2, 1, 255, "The fewest turns that the Pokémon sleeps."),
            def("max_turns", "Longest sleep (turns)", 4, 1, 255, "The most turns that the Pokémon sleeps."),
        ],
    },
    Condition {
        name: "Freeze",
        icon: Some(3),
        prefix: "freeze",
        defs: &[def("thaw_percent", "Thaws each turn (%)", 20, 0, 100, "The chance that the Pokémon thaws at its turn.")],
    },
    Condition {
        name: "Burn",
        icon: Some(4),
        prefix: "burn",
        defs: &[
            def("physical_damage_percent", "Physical damage (%)", 50, 0, 255, "The damage of the physical moves of the Pokémon, in percent."),
            def("hp_loss_denominator", "HP lost each turn: 1 /", 8, 1, 255, "At the end of each turn the Pokémon loses this part of its maximum HP."),
        ],
    },
    Condition {
        name: "Poison",
        icon: Some(5),
        prefix: "poison",
        defs: &[def("hp_loss_denominator", "HP lost each turn: 1 /", 8, 1, 255, "At the end of each turn the Pokémon loses this part of its maximum HP.")],
    },
    Condition {
        name: "Bad poison",
        icon: Some(6),
        prefix: "bad_poison",
        defs: &[def("hp_loss_denominator", "HP lost each turn: 1 /", 16, 1, 255, "The part of its maximum HP that the Pokémon loses at the end of the first turn. Each turn after it loses one more time this part.")],
    },
    Condition {
        name: "Confusion",
        icon: None,
        prefix: "confusion",
        defs: &[
            def("hit_itself_percent", "Hits itself (%)", 50, 0, 100, "The chance that the Pokémon hurts itself instead of moving."),
            def("min_turns", "Shortest confusion (turns)", 2, 1, 255, "The fewest turns that the Pokémon is confused."),
            def("max_turns", "Longest confusion (turns)", 5, 1, 255, "The most turns that the Pokémon is confused."),
        ],
    },
    Condition {
        name: "Infatuation",
        icon: None,
        prefix: "infatuation",
        defs: &[def("cannot_move_percent", "Cannot move (%)", 50, 0, 100, "The chance that the Pokémon cannot move at its turn.")],
    },
];

/// The numbers of all the conditions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reactions {
    /// For each condition, a number for each of its definitions.
    values: Vec<Vec<u32>>,
}

impl Default for Reactions {
    fn default() -> Self {
        Reactions { values: CONDITIONS.iter().map(|c| c.defs.iter().map(|d| d.game).collect()).collect() }
    }
}

impl Reactions {
    pub fn get(&self, condition: usize, number: usize) -> u32 {
        self.values[condition][number]
    }

    pub fn set(&mut self, condition: usize, number: usize, value: u32) {
        let d = &CONDITIONS[condition].defs[number];
        self.values[condition][number] = value.clamp(d.min, d.max);
    }

    pub fn is_changed(&self, condition: usize, number: usize) -> bool {
        self.values[condition][number] != CONDITIONS[condition].defs[number].game
    }

    /// True when a number of the condition is not the one of the game.
    pub fn condition_changed(&self, condition: usize) -> bool {
        (0..CONDITIONS[condition].defs.len()).any(|n| self.is_changed(condition, n))
    }

    /// True when all the numbers are the ones of the game.
    pub fn is_game(&self) -> bool {
        *self == Reactions::default()
    }

    pub fn reset_condition(&mut self, condition: usize) {
        for (n, d) in CONDITIONS[condition].defs.iter().enumerate() {
            self.values[condition][n] = d.game;
        }
    }

    /// The text of the file: the numbers that are not the ones of the game.
    pub fn to_csv(&self) -> String {
        let mut text = String::from("# The reactions of the status conditions: key,value.\n");
        for (c, condition) in CONDITIONS.iter().enumerate() {
            for (n, d) in condition.defs.iter().enumerate() {
                if self.is_changed(c, n) {
                    text.push_str(&format!("{}.{},{}\n", condition.prefix, d.key, self.values[c][n]));
                }
            }
        }
        text
    }

    /// Reads the text of a file. A line that is not valid is an error.
    pub fn from_csv(text: &str) -> Result<Reactions, String> {
        let table: BTreeMap<String, (usize, usize)> = CONDITIONS
            .iter()
            .enumerate()
            .flat_map(|(c, condition)| condition.defs.iter().enumerate().map(move |(n, d)| (format!("{}.{}", condition.prefix, d.key), (c, n))))
            .collect();
        let mut reactions = Reactions::default();
        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line.split_once(',').ok_or(format!("Line {}: a key and a number are needed.", number + 1))?;
            let &(c, n) = table.get(key.trim()).ok_or(format!("Line {}: the key {} is not known.", number + 1, key.trim()))?;
            let value: u32 = value.trim().parse().map_err(|_| format!("Line {}: {} is not a number.", number + 1, value.trim()))?;
            let d = &CONDITIONS[c].defs[n];
            if value < d.min || value > d.max {
                return Err(format!("Line {}: the number of {} must be {} to {}.", number + 1, key.trim(), d.min, d.max));
            }
            reactions.values[c][n] = value;
        }
        for (c, condition) in CONDITIONS.iter().enumerate() {
            let at = |key: &str| condition.defs.iter().position(|d| d.key == key);
            if let (Some(low), Some(high)) = (at("min_turns"), at("max_turns")) {
                if reactions.values[c][low] > reactions.values[c][high] {
                    return Err(format!("The shortest {} is longer than the longest.", condition.name.to_lowercase()));
                }
            }
        }
        Ok(reactions)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn the_game_numbers_write_nothing_and_changes_come_back() {
        let mut reactions = Reactions::default();
        assert!(reactions.is_game());
        assert!(reactions.to_csv().lines().all(|line| line.starts_with('#')));
        reactions.set(3, 0, 25);
        reactions.set(0, 1, 50);
        reactions.set(2, 0, 1000);
        let text = reactions.to_csv();
        assert!(text.contains("burn.physical_damage_percent,25") && text.contains("paralysis.speed_percent,50") && text.contains("freeze.thaw_percent,100"));
        assert!(!text.contains("poison.hp_loss_denominator"));
        assert_eq!(Reactions::from_csv(&text).unwrap(), reactions);
        reactions.reset_condition(3);
        assert!(!reactions.condition_changed(3) && reactions.condition_changed(0));
    }

    #[test]
    fn a_wrong_file_is_refused() {
        assert!(Reactions::from_csv("burn.nothing,3").unwrap_err().contains("not known"));
        assert!(Reactions::from_csv("freeze.thaw_percent,101").unwrap_err().contains("0 to 100"));
        assert!(Reactions::from_csv("sleep.min_turns,5").unwrap_err().contains("longer"));
        assert!(Reactions::from_csv("freeze.thaw_percent").is_err());
        assert!(Reactions::from_csv("# comment\n\nfreeze.thaw_percent, 30").is_ok());
    }

    #[test]
    fn the_keys_are_unique_and_the_game_numbers_are_in_range() {
        let mut keys = std::collections::HashSet::new();
        for condition in &CONDITIONS {
            for d in condition.defs {
                assert!(keys.insert(format!("{}.{}", condition.prefix, d.key)));
                assert!(d.min <= d.game && d.game <= d.max, "{}", d.key);
            }
        }
    }
}
