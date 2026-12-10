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


//! The fields of the files of the interface of the game.
//!
//! A pack of an interface is a number of files, their names (64 bytes each), a second number, a list of short texts (32
//! bytes each), zeros, then a `darc` archive that holds the files: screens (BCLYT), animations (BCLAN) and pictures (BCLIM).

use super::{picture, Reader, Value};

/// The size of a name in the first list of a pack.
const NAME: usize = 64;
/// The size of a text of the second list.
const SHORT: usize = 32;

/// The places in a pack: the number of names, the number of short texts and where the `darc` starts.
fn places(data: &[u8]) -> Option<(usize, usize, usize)> {
    let word = |at: usize| data.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let names = word(0).filter(|n| (1..4096).contains(n))?;
    let second = 4 + NAME * names;
    let texts = word(second).filter(|&n| n < 65536)?;
    let end = second + 4 + SHORT * texts;
    // Zeros, then the archive.
    let start = end + data.get(end..)?.iter().position(|&b| b != 0)?;
    (data.get(start..start + 4)? == b"darc").then_some((names, texts, start))
}

/// A pack of an interface. True when the bytes are one.
pub(super) fn pack(r: &mut Reader) -> bool {
    let Some((names, texts, start)) = places(r.data) else { return false };
    r.field(0, "Number of file names", Value::U32);
    for i in 0..names {
        r.text(4 + NAME * i, NAME, format!("File name {i}"));
    }
    let second = 4 + NAME * names;
    r.field(second, "Number of short texts", Value::U32);
    for i in 0..texts {
        r.text(second + 4 + SHORT * i, SHORT, format!("Short text {i}"));
    }
    let end = second + 4 + SHORT * texts;
    r.block(end, start - end, "Padding", "Zeros, so that the archive starts at a round offset");
    let data = r.data;
    let mut inner = Reader { data: &data[start..], base: r.base + start, names: r.names, out: Vec::new() };
    if darc(&mut inner) {
        r.out.append(&mut inner.out);
    }
    true
}

/// The characters of a name of a `darc`, and their size with the 0 that ends them.
fn wide_name(data: &[u8], at: usize) -> (String, usize) {
    let units: Vec<u16> = data.get(at..).unwrap_or_default().chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).take_while(|&u| u != 0).collect();
    (String::from_utf16_lossy(&units), 2 * units.len() + 2)
}

/// The header that the files of the interface share: a signature, then the same fields.
fn header(r: &mut Reader) {
    r.text(0, 4, "Signature");
    r.field(4, "Byte order mark", Value::U16);
    r.field(6, "Size of the header", Value::U16);
    r.field(8, "Version", Value::U32);
    r.field(12, "Size of the file", Value::U32);
}

/// A `darc` archive: its header, its tree of nodes, their names and its files. True when the bytes are one.
pub(super) fn darc(r: &mut Reader) -> bool {
    let data = r.data;
    if data.len() < 0x1C || !data.starts_with(b"darc") {
        return false;
    }
    header(r);
    r.field(16, "Offset of the table of the nodes", Value::U32);
    r.field(20, "Size of the table (nodes and names)", Value::U32);
    r.field(24, "Offset of the data of the files", Value::U32);
    let word = |at: usize| r.number(at, 4).map(|v| v as usize);
    let (Some(table), Some(table_size)) = (word(16), word(20)) else { return true };
    let Some(count) = word(table + 8).filter(|&n| n >= 1 && n <= data.len() / 12) else { return true };
    let names = table + 12 * count;
    let mut files = Vec::new();
    for node in 0..count {
        let at = table + 12 * node;
        let (Some(first), Some(second), Some(third)) = (r.number(at, 4), r.number(at + 4, 4), r.number(at + 8, 4)) else { break };
        let (name, length) = wide_name(data, names + (first & 0xFF_FFFF) as usize);
        let folder = first >> 24 == 1;
        let label = if node == 0 { "Root".to_string() } else if folder { format!("Folder {name}") } else { format!("File {name}") };
        r.push(at, 3, format!("{label}: offset of its name"), "u24", (first & 0xFF_FFFF).to_string());
        r.push(at + 3, 1, format!("{label}: kind"), "u8", if folder { "1 (folder)".into() } else { "0 (file)".into() });
        if folder {
            r.field(at + 4, format!("{label}: node of its parent"), Value::U32);
            r.field(at + 8, format!("{label}: node after its last child"), Value::U32);
        } else {
            r.field(at + 4, format!("{label}: offset of its data"), Value::U32);
            r.field(at + 8, format!("{label}: size of its data"), Value::U32);
            files.push((name.clone(), second as usize, third as usize));
        }
        r.push(names + (first & 0xFF_FFFF) as usize, length, format!("Name of node {node}"), "string, UTF-16", format!("\"{name}\""));
    }
    let mut end = table + table_size;
    files.sort_by_key(|f| f.1);
    for (name, start, length) in files {
        let Some(bytes) = data.get(start..start + length) else { continue };
        if start > end && data[end..start].iter().all(|&b| b == 0) {
            r.block(end, start - end, "Padding", "Zeros, so that the next file starts at a round offset");
        }
        end = start + length;
        let mut inner = Reader { data: bytes, base: r.base + start, names: r.names, out: Vec::new() };
        if layout(&mut inner) || picture(&mut inner) {
            for field in &mut inner.out {
                field.name = format!("{name} › {}", field.name);
            }
            r.out.append(&mut inner.out);
        } else {
            r.block(start, length, name, format!("{length} bytes"));
        }
    }
    true
}

/// A screen (BCLYT) or an animation (BCLAN): a header, then blocks. True when the bytes are one.
pub(super) fn layout(r: &mut Reader) -> bool {
    let data = r.data;
    if data.len() < 20 || !(data.starts_with(b"CLYT") || data.starts_with(b"CLAN")) {
        return false;
    }
    header(r);
    r.field(16, "Number of blocks", Value::U16);
    let mut at = r.number(6, 2).unwrap_or(20) as usize;
    while let (Some(tag), Some(size)) = (data.get(at..at + 4), r.number(at + 4, 4)) {
        let size = size as usize;
        if size < 8 || at + size > data.len() {
            break;
        }
        let tag = String::from_utf8_lossy(tag).into_owned();
        r.text(at, 4, "Kind of the block");
        r.field(at + 4, format!("Size of the block {tag}"), Value::U32);
        block(r, &tag, at, size);
        at += size;
    }
    true
}

/// The fields of one block of a screen; what has no field of its own is one part.
fn block(r: &mut Reader, tag: &str, at: usize, size: usize) {
    let before = r.out.len();
    match tag {
        "lyt1" if size >= 20 => {
            r.field(at + 8, "Origin of the screen", Value::U8);
            r.float(at + 12, "Width of the screen");
            r.float(at + 16, "Height of the screen");
        }
        "txl1" | "fnl1" => {
            let kind = if tag == "txl1" { "Picture" } else { "Font" };
            r.field(at + 8, format!("Number of {}s", kind.to_lowercase()), Value::U16);
            for i in 0..r.number(at + 8, 2).unwrap_or(0) as usize {
                r.field(at + 12 + 4 * i, format!("{kind} {i}: offset of its name"), Value::U32);
                let Some(offset) = r.number(at + 12 + 4 * i, 4) else { break };
                r.zero_text(at + 12 + offset as usize, at + size, format!("{kind} {i}: name"));
            }
        }
        "mat1" => {
            r.field(at + 8, "Number of materials", Value::U16);
            for i in 0..r.number(at + 8, 2).unwrap_or(0) as usize {
                r.field(at + 12 + 4 * i, format!("Material {i}: offset"), Value::U32);
                let Some(offset) = r.number(at + 12 + 4 * i, 4) else { break };
                r.text(at + offset as usize, 20, format!("Material {i}: name"));
            }
        }
        "pan1" | "pic1" | "txt1" | "wnd1" | "bnd1" if size >= 76 => {
            r.field(at + 8, "Flags (1 visible, 2 opacity of the parent, 4 fit to the screen)", Value::U8);
            r.field(at + 9, "Origin (3 × row + column)", Value::U8);
            r.field(at + 10, "Opacity", Value::U8);
            r.text(at + 12, 16, "Name of the element");
            r.text(at + 28, 8, "User data");
            for (offset, name) in [(36, "Position x"), (40, "Position y"), (44, "Position z"), (48, "Rotation x (degrees)"), (52, "Rotation y (degrees)"), (56, "Rotation z (degrees)"), (60, "Scale x"), (64, "Scale y"), (68, "Width"), (72, "Height")] {
                r.float(at + offset, name);
            }
            if tag == "pic1" && size >= 96 {
                for (i, corner) in ["top left", "top right", "bottom left", "bottom right"].iter().enumerate() {
                    r.color(at + 76 + 4 * i, format!("Color of the corner {corner}"));
                }
                r.field(at + 92, "Material", Value::U16);
                r.field(at + 94, "Number of sets of picture coordinates", Value::U8);
                if size >= 128 && r.number(at + 94, 1).is_some_and(|n| n >= 1) {
                    for i in 0..8 {
                        r.float(at + 96 + 4 * i, format!("Picture coordinate {} of corner {}", if i % 2 == 0 { "x" } else { "y" }, i / 2 + 1));
                    }
                }
            }
            if tag == "txt1" && size >= 82 {
                r.field(at + 80, "Material", Value::U16);
            }
        }
        _ => {}
    }
    // The parts of the block that have no field.
    let mut taken: Vec<(usize, usize)> = r.out[before..].iter().map(|f| (f.start - r.base, f.end - r.base)).collect();
    taken.sort_unstable();
    let mut free = at + 8;
    for (start, end) in taken.into_iter().chain(std::iter::once((at + size, at + size))) {
        if start > free {
            r.block(free, start - free, format!("Block {tag}"), format!("The rest of the block {tag}"));
        }
        free = free.max(end);
    }
}
