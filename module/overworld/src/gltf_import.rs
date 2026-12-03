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

//! Reads a .glb file that a 3D program wrote again after the export of the map, and tells where each object of the map went.
//!
//! A 3D program can change the order of the vertices and cut them in more vertices, so the file is not compared vertex by vertex. For
//! each object the reader gives the centre of the box of its vertices, and how much its node is turned around the vertical axis.

use glam::{Mat4, Quat, Vec3};
use serde_json::Value;

/// The mark of the two blocks of a .glb file.
const JSON_BLOCK: u32 = 0x4E4F534A;
const BINARY_BLOCK: u32 = 0x004E4942;
/// The number of glTF for a value that is a float.
const FLOAT: u64 = 5126;

/// An object of the file, as the 3D program left it.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// The name of the node.
    pub name: String,
    /// The centre of the box of the vertices of the object, in the world of the file.
    pub centre: [f32; 3],
    /// How much the node is turned around the vertical axis (radians), in the way that the editor turns its objects.
    pub turn: f32,
}

struct File {
    json: Value,
    data: Vec<u8>,
}

fn split(bytes: &[u8]) -> Result<File, String> {
    let word = |at: usize| -> Result<usize, String> { bytes.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or_else(|| "The file is cut.".to_string()) };
    if !bytes.starts_with(b"glTF") {
        return Err("This is not a .glb file.".into());
    }
    if word(4)? != 2 {
        return Err("Only glTF 2 is read.".into());
    }
    let (mut at, mut json, mut data) = (12, None, Vec::new());
    while at + 8 <= bytes.len() {
        let size = word(at)?;
        let kind = word(at + 4)? as u32;
        let block = bytes.get(at + 8..at + 8 + size).ok_or("The file is cut.")?;
        match kind {
            JSON_BLOCK => json = Some(serde_json::from_slice::<Value>(block).map_err(|e| format!("The file is not valid: {e}"))?),
            BINARY_BLOCK => data = block.to_vec(),
            _ => {}
        }
        at += 8 + size.div_ceil(4) * 4;
    }
    Ok(File { json: json.ok_or("The file has no description.")?, data })
}

fn list<'a>(json: &'a Value, key: &str) -> &'a [Value] {
    json.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

/// The positions that an accessor holds.
fn positions(file: &File, accessor: usize) -> Result<Vec<[f32; 3]>, String> {
    let bad = || "A list of positions does not hold together.".to_string();
    let accessor = list(&file.json, "accessors").get(accessor).ok_or_else(bad)?;
    if accessor.get("componentType").and_then(Value::as_u64) != Some(FLOAT) || accessor.get("type").and_then(Value::as_str) != Some("VEC3") {
        return Err("The positions must be 3 floats.".into());
    }
    let count = accessor.get("count").and_then(Value::as_u64).ok_or_else(bad)? as usize;
    let view = list(&file.json, "bufferViews").get(accessor.get("bufferView").and_then(Value::as_u64).ok_or_else(bad)? as usize).ok_or_else(bad)?;
    let start = view.get("byteOffset").and_then(Value::as_u64).unwrap_or(0) as usize + accessor.get("byteOffset").and_then(Value::as_u64).unwrap_or(0) as usize;
    let stride = view.get("byteStride").and_then(Value::as_u64).unwrap_or(12) as usize;
    (0..count)
        .map(|i| {
            let at = start + i * stride;
            let bytes = file.data.get(at..at + 12).ok_or_else(bad)?;
            let float = |k: usize| f32::from_le_bytes([bytes[k * 4], bytes[k * 4 + 1], bytes[k * 4 + 2], bytes[k * 4 + 3]]);
            Ok([float(0), float(1), float(2)])
        })
        .collect()
}

/// The matrix of a node, from its own place.
fn local_matrix(node: &Value) -> Mat4 {
    let numbers = |key: &str, count: usize| -> Option<Vec<f32>> {
        let values: Vec<f32> = node.get(key)?.as_array()?.iter().filter_map(|v| v.as_f64().map(|v| v as f32)).collect();
        (values.len() == count).then_some(values)
    };
    if let Some(m) = numbers("matrix", 16) {
        return Mat4::from_cols_slice(&m);
    }
    let scale = numbers("scale", 3).map_or(Vec3::ONE, |s| Vec3::new(s[0], s[1], s[2]));
    let turn = numbers("rotation", 4).map_or(Quat::IDENTITY, |q| Quat::from_xyzw(q[0], q[1], q[2], q[3]).normalize());
    let place = numbers("translation", 3).map_or(Vec3::ZERO, |t| Vec3::new(t[0], t[1], t[2]));
    Mat4::from_scale_rotation_translation(scale, turn, place)
}

fn visit(file: &File, node: usize, parent: Mat4, depth: usize, out: &mut Vec<Placed>) -> Result<(), String> {
    let Some(value) = list(&file.json, "nodes").get(node) else { return Ok(()) };
    if depth > 64 {
        return Err("The nodes of the file are too deep.".into());
    }
    let world = parent * local_matrix(value);
    if let Some(mesh) = value.get("mesh").and_then(Value::as_u64).and_then(|m| list(&file.json, "meshes").get(m as usize)) {
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for primitive in mesh.get("primitives").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]) {
            let Some(accessor) = primitive.get("attributes").and_then(|a| a.get("POSITION")).and_then(Value::as_u64) else { continue };
            for p in positions(file, accessor as usize)? {
                for axis in 0..3 {
                    low[axis] = low[axis].min(p[axis]);
                    high[axis] = high[axis].max(p[axis]);
                }
            }
        }
        if low[0] <= high[0] {
            let centre = world.transform_point3(Vec3::new((low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0, (low[2] + high[2]) / 2.0));
            let name = value.get("name").or_else(|| mesh.get("name")).and_then(Value::as_str).unwrap_or_default().to_string();
            // The image of the axis x tells the turn around the vertical axis.
            let turn = world.x_axis.z.atan2(world.x_axis.x);
            out.push(Placed { name, centre: centre.to_array(), turn });
        }
    }
    for child in value.get("children").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]) {
        if let Some(child) = child.as_u64() {
            visit(file, child as usize, world, depth + 1, out)?;
        }
    }
    Ok(())
}

/// The objects of a .glb file, with the place that each one has now.
pub fn read_objects(bytes: &[u8]) -> Result<Vec<Placed>, String> {
    let file = split(bytes)?;
    let scene = file.json.get("scene").and_then(Value::as_u64).unwrap_or(0) as usize;
    let roots: Vec<usize> = match list(&file.json, "scenes").get(scene).and_then(|s| s.get("nodes")).and_then(Value::as_array) {
        Some(nodes) => nodes.iter().filter_map(Value::as_u64).map(|n| n as usize).collect(),
        None => (0..list(&file.json, "nodes").len()).collect(),
    };
    let mut out = Vec::new();
    for root in roots {
        visit(&file, root, Mat4::IDENTITY, 0, &mut out)?;
    }
    Ok(out)
}

/// The number of the object of a block that a node is, from its name (`block_4_object_12`). A 3D program can add a number after a
/// name that it has already (`.001`): it is not read. None for the other nodes (the ground, the models, the other blocks).
pub fn object_number(name: &str, block: usize) -> Option<usize> {
    let rest = name.strip_prefix(&format!("block_{block}_object_"))?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (number, tail) = rest.split_at(digits);
    if number.is_empty() || !(tail.is_empty() || tail.starts_with('.')) {
        return None;
    }
    number.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gltf_export::{glb, Object, Part};
    use std::collections::HashMap;

    fn one_object() -> Vec<u8> {
        let part = Part {
            picture: String::new(),
            colour: [255; 4],
            positions: vec![[10.0, 0.0, 20.0], [30.0, 5.0, 20.0], [30.0, 5.0, 60.0]],
            uvs: vec![[0.0; 2]; 3],
            colours: vec![[255; 4]; 3],
            indices: vec![0, 1, 2],
        };
        glb(&[Object { name: "block_4_object_7".into(), parts: vec![part] }], &HashMap::new()).unwrap()
    }

    /// The same file with a change in its description.
    fn changed(bytes: &[u8], change: impl FnOnce(&mut Value)) -> Vec<u8> {
        let size = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
        let mut json: Value = serde_json::from_slice(&bytes[20..20 + size]).unwrap();
        change(&mut json);
        let mut text = serde_json::to_vec(&json).unwrap();
        while text.len() % 4 != 0 {
            text.push(b' ');
        }
        let rest = &bytes[20 + size..];
        let mut out = b"glTF".to_vec();
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&((12 + 8 + text.len() + rest.len()) as u32).to_le_bytes());
        out.extend_from_slice(&(text.len() as u32).to_le_bytes());
        out.extend_from_slice(&JSON_BLOCK.to_le_bytes());
        out.extend_from_slice(&text);
        out.extend_from_slice(rest);
        out
    }

    #[test]
    fn an_object_is_found_by_the_centre_of_its_box() {
        let placed = read_objects(&one_object()).unwrap();
        assert_eq!(placed, vec![Placed { name: "block_4_object_7".into(), centre: [20.0, 2.5, 40.0], turn: 0.0 }]);
    }

    #[test]
    fn the_node_of_a_program_moves_and_turns_the_object() {
        // A quarter turn about the vertical axis (the axis x goes to the axis -z in glTF), and a move.
        let half = std::f32::consts::FRAC_PI_4;
        let file = changed(&one_object(), |json| {
            json["nodes"][0]["rotation"] = serde_json::json!([0.0, half.sin(), 0.0, half.cos()]);
            json["nodes"][0]["translation"] = serde_json::json!([100.0, 0.0, 0.0]);
        });
        let placed = read_objects(&file).unwrap();
        // The turn of the node is a quarter turn to the right: x goes to -z.
        assert!((placed[0].turn + std::f32::consts::FRAC_PI_2).abs() < 1e-5, "{}", placed[0].turn);
        // The centre (20, 2.5, 40) goes to (40, 2.5, -20) and then 100 to the side.
        let c = placed[0].centre;
        assert!((c[0] - 140.0).abs() < 1e-3 && (c[1] - 2.5).abs() < 1e-3 && (c[2] + 20.0).abs() < 1e-3, "{c:?}");
    }

    #[test]
    fn a_file_that_is_cut_or_is_not_a_glb_is_refused() {
        let file = one_object();
        assert!(read_objects(&file[..30]).is_err());
        assert!(read_objects(b"{}").is_err());
    }

    #[test]
    fn the_names_of_the_objects_say_their_number() {
        assert_eq!(object_number("block_4_object_12", 4), Some(12));
        assert_eq!(object_number("block_4_object_12.001", 4), Some(12));
        assert_eq!(object_number("block_4_object_12", 5), None);
        assert_eq!(object_number("block_4_ground", 4), None);
        assert_eq!(object_number("block_4_object_", 4), None);
        assert_eq!(object_number("block_4_model_3_1", 4), None);
        assert_eq!(object_number("block_4_object_1_at_1_0", 4), None);
    }
}
