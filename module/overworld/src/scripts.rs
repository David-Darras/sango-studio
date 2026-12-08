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

//! The scripts that the plugin runs from a text file, without code.
//!
//! The plugin has 12 scripts, numbers 32000 to 32011. Each one is a list of at
//! most 8 steps (show a text, ask yes or no, give an item...). They are in the
//! file `scripts.txt` of the folder of the SD card; the plugin reads the file
//! again when it changes. A sign, a trigger or a character that has one of
//! these numbers as its script starts the script.
//!
//! A line of the file is `script step action parameter1 parameter2 text`.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// How many scripts the plugin has, and the number of the first one.
pub const COUNT: usize = 12;
pub const FIRST: u16 = 32000;
/// How many steps a script has.
pub const STEPS: usize = 8;
/// The text of a step: two parts of 31 characters.
pub const TEXT_LENGTH: usize = 62;

/// What a step does, in the order of the numbers of the file.
pub const ACTIONS: [&str; 12] = [
    "(end of the script)",
    "Say a text",
    "Ask yes or no (no ends the script)",
    "Give an item",
    "Give or take money",
    "Set a flag",
    "Reset a flag",
    "Stop when a flag is not set",
    "Play a sound",
    "Wait",
    "Start a script of the game",
    "Give a Pokemon of the table of gifts",
];

/// One step of a script.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    pub action: u8,
    pub parameter_1: u16,
    pub parameter_2: u16,
    pub text: String,
}

/// The twelve scripts.
#[derive(Clone, Debug, PartialEq)]
pub struct DataScripts {
    pub scripts: Vec<Vec<Step>>,
}

impl Default for DataScripts {
    fn default() -> Self {
        DataScripts { scripts: vec![vec![Step::default(); STEPS]; COUNT] }
    }
}

impl DataScripts {
    /// Reads the text of the file. A line that is not understood is left out.
    pub fn parse(text: &str) -> DataScripts {
        let mut out = DataScripts::default();
        for line in text.lines() {
            let mut rest = line.trim_end();
            let mut numbers = [0u32; 5];
            let mut ok = true;
            for slot in numbers.iter_mut() {
                let trimmed = rest.trim_start();
                let end = trimmed.find(' ').unwrap_or(trimmed.len());
                match trimmed[..end].parse::<u32>() {
                    Ok(v) => *slot = v,
                    Err(_) => {
                        ok = false;
                        break;
                    }
                }
                rest = &trimmed[end..];
            }
            if !ok || numbers[0] as usize >= COUNT || numbers[1] as usize >= STEPS || numbers[2] as usize >= ACTIONS.len() {
                continue;
            }
            let text: String = rest.strip_prefix(' ').unwrap_or(rest).chars().take(TEXT_LENGTH).collect();
            out.scripts[numbers[0] as usize][numbers[1] as usize] =
                Step { action: numbers[2] as u8, parameter_1: numbers[3].min(65535) as u16, parameter_2: numbers[4].min(65535) as u16, text };
        }
        out
    }

    /// The text of the file: only the steps that do something.
    pub fn to_text(&self) -> String {
        let mut out = String::from("# Sango scripts. script step action parameter1 parameter2 text\n");
        for (s, script) in self.scripts.iter().enumerate() {
            for (i, step) in script.iter().enumerate() {
                if step.action == 0 {
                    continue;
                }
                let text: String = step.text.chars().take(TEXT_LENGTH).collect();
                out += &format!("{s} {i} {} {} {} {text}\n", step.action, step.parameter_1, step.parameter_2);
            }
        }
        out
    }

    /// True when at least one step does something.
    pub fn is_used(&self, script: usize) -> bool {
        self.scripts.get(script).is_some_and(|steps| steps.iter().any(|s| s.action != 0))
    }

    /// The number and the first text of each script, for the lists.
    pub fn labels(&self) -> Vec<(u16, String)> {
        (0..COUNT)
            .map(|s| {
                let first = self.scripts[s].iter().find(|st| st.action == 1).map(|st| st.text.clone()).unwrap_or_default();
                let label = if self.is_used(s) {
                    if first.is_empty() { format!("script {} of Sango", s + 1) } else { format!("script {} of Sango: \"{first}\"", s + 1) }
                } else {
                    format!("script {} of Sango (empty)", s + 1)
                };
                (FIRST + s as u16, label)
            })
            .collect()
    }
}

fn file_path(sd_dir: &str) -> PathBuf {
    // The folder that was chosen for the plugin, else the folder that was given.
    crate::plugin_dir::get(Path::new(sd_dir)).join("scripts.txt")
}

/// Reads the scripts that the tool or the plugin wrote on the SD card (none when there is no file).
pub fn read(sd_dir: &str) -> DataScripts {
    std::fs::read_to_string(file_path(sd_dir)).map(|t| DataScripts::parse(&t)).unwrap_or_default()
}

/// Writes the scripts. The file is taken away when no script does anything (as the plugin does).
pub fn write(sd_dir: &str, scripts: &DataScripts) -> Result<(), String> {
    let path = file_path(sd_dir);
    if (0..COUNT).all(|s| !scripts.is_used(s)) {
        if path.exists() {
            std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        return Ok(());
    }
    std::fs::create_dir_all(sd_dir).map_err(|e| format!("{sd_dir}: {e}"))?;
    sango_core::write_whole(&path, scripts.to_text()).map_err(|e| format!("{}: {e}", path.display()))
}

/// The scripts of the lists: the ones of Sango (changed by the user) and the ones that
/// the game uses (found once, in the background).
static DATA_LABELS: Mutex<Vec<(u16, String)>> = Mutex::new(Vec::new());
static GAME_LABELS: Mutex<Vec<(u16, String)>> = Mutex::new(Vec::new());
/// The scripts made on the tab "Create a script" of the Script page: the script `32100 + n` for the script `n`.
static CREATED_LABELS: Mutex<Vec<(u16, String)>> = Mutex::new(Vec::new());
static CREATED_CHECKED: Mutex<Option<std::time::Instant>> = Mutex::new(None);

/// The text of the first "Say" block of a script (in the file of the tab "Create a script"), at any depth.
fn first_text(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Object(map) => {
            if let Some(text) = map.get("Say").and_then(|say| say.get("text")).and_then(|t| t.as_str()).filter(|t| !t.trim().is_empty()) {
                return Some(text.trim().chars().take(32).collect());
            }
            map.values().find_map(first_text)
        }
        serde_json::Value::Array(list) => list.iter().find_map(first_text),
        _ => None,
    }
}

/// Reads the names of the scripts that the user made (`event_source/<n>.json`), at most once each second and a half.
pub fn refresh_created(sd: &sango_core::SdCard) {
    let Ok(mut checked) = CREATED_CHECKED.lock() else { return };
    if checked.is_some_and(|at| at.elapsed() < std::time::Duration::from_millis(1500)) {
        return;
    }
    *checked = Some(std::time::Instant::now());
    let mut labels = Vec::new();
    for number in 0..256usize {
        let Some(bytes) = sd.read(&format!("event_source/{number}.json")) else { continue };
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else { continue };
        let name = value.get("name").and_then(|n| n.as_str()).map(str::trim).filter(|n| !n.is_empty()).map(str::to_string);
        let what = name.or_else(|| first_text(&value).map(|t| format!("\"{t}\""))).unwrap_or_default();
        labels.push((32100 + number as u16, format!("script {} made in Sango Studio{}{what}", number + 1, if what.is_empty() { "" } else { ": " })));
    }
    if let Ok(mut slot) = CREATED_LABELS.lock() {
        *slot = labels;
    }
}

pub fn set_data_labels(scripts: &DataScripts) {
    if let Ok(mut labels) = DATA_LABELS.lock() {
        *labels = scripts.labels();
    }
}

/// Looks in all the maps of the game for the scripts that the signs, the triggers and the
/// characters use, with how many times and an example. Takes a second or two: use it in a thread.
pub fn find_game_scripts(arc_dir: &str) {
    let mut found: std::collections::BTreeMap<u16, (usize, String)> = Default::default();
    for map in 0..crate::names::MAP_NAMES.len() {
        let Ok(events) = crate::events::read_map_events(arc_dir, map) else { continue };
        let place = crate::names::MAP_NAMES.get(map).copied().unwrap_or("?");
        let mut note = |id: u16, what: String| {
            if id == 65535 || (FIRST..FIRST + COUNT as u16).contains(&id) {
                return;
            }
            let entry = found.entry(id).or_insert((0, format!("{what} in {place}")));
            entry.0 += 1;
        };
        for c in &events.characters {
            note(c.script, format!("character {}", crate::names::MODEL_NAMES.get(c.model as usize).copied().unwrap_or("?")));
        }
        for s in &events.signs {
            note(s.id, "sign".into());
        }
        for t in &events.triggers {
            note(t.id, "trigger".into());
        }
    }
    let list: Vec<(u16, String)> = found
        .into_iter()
        .map(|(id, (n, example))| {
            let kind = if (3000..4000).contains(&id) { format!("trainer {}, ", id - 3000) } else { String::new() };
            (id, format!("{kind}used {n} time(s), for example a {example}"))
        })
        .collect();
    if let Ok(mut labels) = GAME_LABELS.lock() {
        *labels = list;
    }
}

/// The scripts that the code of the plugin has ready: the number and the name.
/// A script of Sango cannot start one of them, only an event of a map can.
pub const PLUGIN_SCRIPTS: [(u16, &str); 1] = [(30510, "Who's that Pokémon? game")];

/// The choices for the script of an event: none, the scripts of Sango, the scripts of the game.
pub fn choices() -> Vec<(u16, String)> {
    let mut out = vec![(65535u16, "none (the game ignores the event)".to_string())];
    out.extend(PLUGIN_SCRIPTS.iter().map(|(id, name)| (*id, name.to_string())));
    if let Ok(labels) = DATA_LABELS.lock() {
        out.extend(labels.iter().cloned());
    }
    if let Ok(labels) = CREATED_LABELS.lock() {
        out.extend(labels.iter().cloned());
    }
    if let Ok(labels) = GAME_LABELS.lock() {
        out.extend(labels.iter().cloned());
    }
    out
}
