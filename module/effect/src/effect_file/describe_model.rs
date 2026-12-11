//! The models of a `CGFX` file: their meshes, and for each shape its box, its triangles and its points.

use super::describe::Writer;
use super::rel_at;

/// What a number of a point is for, by the number of its attribute.
const USAGES: [&str; 9] = ["position", "normal", "tangent", "color", "picture coordinates 1", "picture coordinates 2", "picture coordinates 3", "bones", "bone weights"];

/// The most points and indices that are given one by one, for the whole file.
const MOST_VALUES: usize = 400_000;

/// How a number of a point is stored: its name and its bytes.
fn number_kind(kind: u32) -> Option<(&'static str, usize)> {
    Some(match kind {
        0x1400 => ("i8", 1),
        0x1401 => ("u8", 1),
        0x1402 => ("i16", 2),
        0x1403 => ("u16", 2),
        0x1406 => ("f32", 4),
        _ => return None,
    })
}

/// An attribute of a vertex buffer: where its numbers are in a point.
struct Attribute {
    usage: &'static str,
    kind: u32,
    count: usize,
    scale: f32,
    offset: usize,
}

impl Writer<'_> {
    /// The place that an offset of the file points to.
    fn target(&self, at: usize) -> Option<usize> {
        (self.word(at)? != 0).then(|| rel_at(&self.effect.data, at)).flatten()
    }

    /// The places that a table of offsets points to.
    fn table(&self, count_at: usize) -> Vec<usize> {
        let count = self.word(count_at).unwrap_or(0).min(4096) as usize;
        let Some(table) = self.target(count_at + 4) else { return Vec::new() };
        (0..count).filter_map(|k| self.target(table + 4 * k)).collect()
    }

    /// The names and the places of the things of a dictionary.
    fn dictionary(&self, offset_at: usize) -> Vec<(String, usize)> {
        let Some(dictionary) = self.target(offset_at).filter(|&d| self.effect.data.get(d..d + 4) == Some(b"DICT")) else { return Vec::new() };
        let count = self.word(dictionary + 8).unwrap_or(0).min(4096) as usize;
        (0..count).filter_map(|i| Some((self.effect.text_at(dictionary + 28 + 16 * i + 8), self.target(dictionary + 28 + 16 * i + 12)?))).collect()
    }

    /// Every model of the file.
    pub(super) fn models(&mut self) {
        // The first list of the data block, after the header of 20 bytes, is the one of the models.
        if self.word(28).unwrap_or(0) == 0 {
            return;
        }
        for (_, model) in self.dictionary(32) {
            self.model(model);
        }
    }

    fn model(&mut self, at: usize) {
        if self.effect.data.get(at + 4..at + 8) != Some(b"CMDL") {
            return;
        }
        let what = format!("Model \"{}\"", self.effect.text_at(at + 12));
        let name = |text: &str| format!("{what}: {text}");
        self.object(at, &what);
        self.int(at + 0x10, name("number of user values"), "");
        self.int(at + 0x28, name("number of animation groups"), "");
        self.vector(at + 0x30, &name("scale"), 3);
        for (k, axis) in ["x", "y", "z"].iter().enumerate() {
            self.angle(at + 0x3C + 4 * k, name(&format!("turn {axis}")));
        }
        self.vector(at + 0x48, &name("position"), 3);
        for (start, matrix) in [(0x54, "local matrix"), (0x84, "world matrix")] {
            for k in 0..12 {
                self.float(at + start + 4 * k, name(&format!("{matrix}, row {} number {}", k / 4 + 1, k % 4 + 1)));
            }
        }
        self.int(at + 0xB4, name("number of meshes"), "meshes");
        self.int(at + 0xBC, name("number of materials"), "materials");
        self.int(at + 0xC4, name("number of shapes"), "shapes");
        let materials: Vec<String> = self.dictionary(at + 0xC0).into_iter().map(|(name, _)| name).collect();
        let shapes = self.table(at + 0xC4);
        for (i, mesh) in self.table(at + 0xB4).into_iter().enumerate() {
            let mesh_name = name(&format!("mesh {}", i + 1));
            self.object(mesh, &mesh_name);
            let shape = self.word(mesh + 0x18).unwrap_or(0);
            self.push(mesh + 0x18, 4, format!("{mesh_name}: shape"), "u32, number in the model", shape.to_string());
            if let Some(n) = self.word(mesh + 0x1C) {
                let material = materials.get(n as usize).map_or_else(|| n.to_string(), |m| format!("{n} ({m})"));
                self.push(mesh + 0x1C, 4, format!("{mesh_name}: material"), "u32, number in the model", material);
            }
            self.offset(mesh + 0x20, format!("{mesh_name}: offset of its model"));
            self.switch(mesh + 0x24, format!("{mesh_name}: visible"));
            if let Some(&priority) = self.effect.data.get(mesh + 0x25) {
                self.push(mesh + 0x25, 1, format!("{mesh_name}: drawing priority"), "u8", priority.to_string());
            }
        }
        for (i, shape) in shapes.into_iter().enumerate() {
            self.model_shape(shape, &name(&format!("shape {i}")));
        }
    }

    fn model_shape(&mut self, at: usize, what: &str) {
        // The other kind of shape is the empty one of the particles.
        if self.word(at) != Some(0x1000_0001) {
            return;
        }
        let name = |text: &str| format!("{what}: {text}");
        self.object(at, what);
        self.offset(at + 0x1C, name("offset of its box"));
        self.vector(at + 0x20, &name("position offset"), 3);
        self.int(at + 0x2C, name("number of sub-meshes"), "sub-meshes");
        self.int(at + 0x38, name("number of vertex buffers"), "buffers");
        if let Some(bounds) = self.target(at + 0x1C) {
            self.vector(bounds + 4, &name("box, center"), 3);
            for k in 0..9 {
                self.float(bounds + 16 + 4 * k, name(&format!("box, direction, row {} number {}", k / 3 + 1, k % 3 + 1)));
            }
            self.vector(bounds + 52, &name("box, size"), 3);
        }
        for (s, submesh) in self.table(at + 0x2C).into_iter().enumerate() {
            let sub = name(&format!("sub-mesh {}", s + 1));
            let bones = self.word(submesh).unwrap_or(0).min(256) as usize;
            self.int(submesh, format!("{sub}: number of bones"), "bones");
            if let Some(list) = self.target(submesh + 4) {
                for k in 0..bones {
                    self.int(list + 4 * k, format!("{sub}: bone {}", k + 1), "");
                }
            }
            self.int(submesh + 8, format!("{sub}: way of skinning"), "");
            for face in self.table(submesh + 0x0C) {
                for (f, descriptor) in self.table(face).into_iter().enumerate() {
                    self.triangles(descriptor, &format!("{sub}, triangles {}", f + 1));
                }
            }
        }
        for (b, buffer) in self.table(at + 0x38).into_iter().enumerate() {
            self.vertex_buffer(buffer, &name(&format!("vertex buffer {}", b + 1)));
        }
    }

    /// The indices of the triangles.
    fn triangles(&mut self, at: usize, what: &str) {
        let Some((kind, width)) = self.word(at).and_then(number_kind) else { return };
        self.push(at, 4, format!("{what}: type of the indices"), "u32, choice", kind.to_string());
        self.int(at + 8, format!("{what}: size of the indices"), "bytes");
        self.offset(at + 12, format!("{what}: offset of the indices"));
        let (Some(size), Some(data)) = (self.word(at + 8), self.target(at + 12)) else { return };
        for i in 0..(size as usize / width).min(MOST_VALUES) {
            let place = data + i * width;
            let Some(bytes) = self.effect.data.get(place..place + width) else { break };
            let value = bytes.iter().rev().fold(0u32, |all, &b| all << 8 | u32::from(b));
            self.push(place, width, format!("{what}: triangle {}, corner {}", i / 3 + 1, i % 3 + 1), kind, format!("point {value}"));
        }
    }

    fn vertex_buffer(&mut self, at: usize, what: &str) {
        let name = |text: &str| format!("{what}: {text}");
        // 0x40000002: the attributes are mixed in one buffer. 0x80000000: one value for all the points.
        match self.word(at) {
            Some(0x4000_0002) => {}
            Some(0x8000_0000) => {
                let usage = self.word(at + 4).and_then(|n| USAGES.get(n as usize)).copied().unwrap_or("value");
                let count = self.word(at + 0x18).unwrap_or(0).min(16) as usize;
                self.float(at + 0x14, name(&format!("{usage}, scale")));
                if let Some(values) = self.target(at + 0x1C) {
                    for k in 0..count {
                        self.float(values + 4 * k, name(&format!("{usage} of all the points, number {}", k + 1)));
                    }
                }
                return;
            }
            _ => return,
        }
        self.int(at + 0x14, name("size of the points"), "bytes");
        self.offset(at + 0x18, name("offset of the points"));
        self.int(at + 0x24, name("size of one point"), "bytes");
        self.int(at + 0x28, name("number of attributes"), "attributes");
        let mut attributes = Vec::new();
        for (i, attribute) in self.table(at + 0x28).into_iter().enumerate() {
            let (Some(usage), Some(kind), Some(count), Some(scale), Some(offset)) = (self.word(attribute + 4), self.word(attribute + 0x24), self.word(attribute + 0x28), self.word(attribute + 0x2C), self.word(attribute + 0x30)) else { continue };
            let usage_name = USAGES.get(usage as usize).copied().unwrap_or("value");
            let text = name(&format!("attribute {}", i + 1));
            self.push(attribute + 4, 4, format!("{text}: use"), "u32, choice", format!("{usage} ({usage_name})"));
            let type_name = number_kind(kind).map_or("?", |k| k.0);
            self.push(attribute + 0x24, 4, format!("{text}: type of the numbers"), "u32, choice", format!("{kind:#06x} ({type_name})"));
            self.int(attribute + 0x28, format!("{text}: numbers for each point"), "numbers");
            self.float(attribute + 0x2C, format!("{text}: scale"));
            self.int(attribute + 0x30, format!("{text}: place in the point"), "bytes");
            attributes.push(Attribute { usage: usage_name, kind, count: count.min(4) as usize, scale: f32::from_bits(scale), offset: offset as usize });
        }
        let (Some(size), Some(stride), Some(data)) = (self.word(at + 0x14), self.word(at + 0x24), self.target(at + 0x18)) else { return };
        if stride == 0 {
            return;
        }
        for point in 0..(size / stride) as usize {
            if self.out.len() >= MOST_VALUES {
                return;
            }
            for attribute in &attributes {
                let Some((kind, width)) = number_kind(attribute.kind) else { continue };
                for k in 0..attribute.count {
                    let place = data + point * stride as usize + attribute.offset + k * width;
                    let Some(bytes) = self.effect.data.get(place..place + width) else { return };
                    let raw = bytes.iter().rev().fold(0u32, |all, &b| all << 8 | u32::from(b));
                    let number = match attribute.kind {
                        0x1400 => f32::from(raw as u8 as i8),
                        0x1402 => f32::from(raw as u16 as i16),
                        0x1406 => f32::from_bits(raw),
                        _ => raw as f32,
                    };
                    let value = number * attribute.scale;
                    let axis = ["x", "y", "z", "w"][k];
                    self.push(place, width, name(&format!("point {point}, {} {axis}", attribute.usage)), kind, format!("{value}"));
                }
            }
        }
    }
}
