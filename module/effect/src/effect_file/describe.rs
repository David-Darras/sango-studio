//! Every value of an effect file that Studio knows, with its place and what it means. The page Archive shows them.

use super::*;

/// A value of the file: its place, its number of bytes, its name, its type and its meaning.
pub struct Part {
    pub at: usize,
    pub len: usize,
    pub name: String,
    pub kind: &'static str,
    pub value: String,
    pub swatch: Option<[u8; 3]>,
}

/// What a stream of a particle holds, by its number.
fn stream(number: u32) -> String {
    let name = match number {
        0 => "place",
        1 => "size",
        2 => "turn",
        3 => "color",
        4 => "transparency",
        8 => "second size",
        11 => "life",
        12 => "speed",
        u32::MAX => "none",
        _ => return number.to_string(),
    };
    format!("{number} ({name})")
}

pub(super) struct Writer<'a> {
    pub(super) effect: &'a Effect,
    pub(super) out: Vec<Part>,
}

impl Writer<'_> {
    pub(super) fn push(&mut self, at: usize, len: usize, name: String, kind: &'static str, value: String) {
        if at + len <= self.effect.data.len() && len > 0 {
            self.out.push(Part { at, len, name, kind, value, swatch: None });
        }
    }

    pub(super) fn word(&self, at: usize) -> Option<u32> {
        (at + 4 <= self.effect.data.len()).then(|| self.effect.u32_at(at))
    }

    pub(super) fn int(&mut self, at: usize, name: String, unit: &str) {
        if let Some(n) = self.word(at) {
            let text = format!("{} {unit}", n as i32);
            self.push(at, 4, name, "i32", text.trim_end().to_string());
        }
    }

    pub(super) fn float(&mut self, at: usize, name: String) {
        if let Some(n) = self.word(at) {
            self.push(at, 4, name, "f32", format!("{}", f32::from_bits(n)));
        }
    }

    pub(super) fn angle(&mut self, at: usize, name: String) {
        if let Some(n) = self.word(at) {
            let radians = f32::from_bits(n);
            self.push(at, 4, name, "f32, radians", format!("{radians} ({:.1} degrees)", radians.to_degrees()));
        }
    }

    pub(super) fn vector(&mut self, at: usize, name: &str, count: usize) {
        for k in 0..count {
            self.float(at + 4 * k, format!("{name} {}", ["x", "y", "z", "w"][k % 4]));
        }
    }

    pub(super) fn switch(&mut self, at: usize, name: String) {
        if let Some(&b) = self.effect.data.get(at) {
            self.push(at, 1, name, "u8, yes or no", format!("{b} ({})", if b != 0 { "yes" } else { "no" }));
        }
    }

    /// A time of a curve of the life, in 16.16 fixed point.
    fn time(&mut self, at: usize, name: String) {
        if let Some(n) = self.word(at) {
            self.push(at, 4, name, "u32, 16.16", format!("{:.3} of the life", n as f32 / TIME_SCALE));
        }
    }

    /// The offset of a text: the value is the text.
    pub(super) fn text(&mut self, at: usize, name: String) {
        if rel_at(&self.effect.data, at).is_some() {
            let text = self.effect.text_at(at);
            self.push(at, 4, name, "offset of a text", format!("\"{text}\""));
        }
    }

    pub(super) fn offset(&mut self, at: usize, name: String) {
        if let Some(target) = rel_at(&self.effect.data, at) {
            self.push(at, 4, name, "offset from here", format!("to {target:#x}"));
        }
    }

    /// The signature and the name that start an object.
    pub(super) fn object(&mut self, at: usize, what: &str) {
        let signature = self.effect.data.get(at + 4..at + 8).map_or_else(String::new, |b| String::from_utf8_lossy(b).to_string());
        if let Some(n) = self.word(at) {
            self.push(at, 4, format!("{what}: type of object"), "u32", format!("{n:#010x}"));
        }
        self.push(at + 4, 4, format!("{what}: signature"), "text", format!("\"{signature}\""));
        self.text(at + NAME, format!("{what}: name"));
    }

    fn picture(&mut self, number: usize) {
        let p = &self.effect.pictures[number];
        let (at, what) = (p.object, format!("Texture \"{}\"", p.name));
        let (data, size) = (p.at, p.size);
        let format = ["RGBA8", "RGB8", "RGB5A1", "RGB565", "RGBA4", "LA8", "HILO8", "L8", "A8", "LA4", "L4", "A4", "ETC1", "ETC1A4"].get(p.format as usize).copied().unwrap_or("?");
        let number = p.format;
        self.object(at, &what);
        self.int(at + TEXTURE_LEVELS, format!("{what}: sizes of the picture (mipmaps)"), "");
        self.push(at + TEXTURE_FORMAT, 4, format!("{what}: format"), "u32, choice", format!("{number} ({format})"));
        self.int(at + TEXTURE_HEIGHT, format!("{what}: height"), "pixels");
        self.int(at + TEXTURE_WIDTH, format!("{what}: width"), "pixels");
        self.int(at + TEXTURE_SIZE, format!("{what}: size of the pixels"), "bytes");
        self.offset(at + TEXTURE_DATA, format!("{what}: offset of the pixels"));
        self.push(data, size, format!("{what}: pixels"), "picture", format!("{size} bytes"));
    }

    fn emitter(&mut self, layer: usize) {
        let at = self.effect.emitters[layer];
        let what = format!("Emitter \"{}\"", self.effect.emitter_name(layer));
        let name = |text: &str| format!("{what}: {text}");
        self.object(at, &what);
        self.vector(at + EMITTER_SCALE, &name("scale"), 3);
        for k in 0..3 {
            self.angle(at + EMITTER_ROTATION + 4 * k, name(&format!("turn {}", ["x", "y", "z"][k])));
        }
        self.vector(at + EMITTER_POSITION, &name("position"), 3);
        self.text(at + SET_PATH, name("particles that it makes"));
        self.offset(at + FORM, name("offset of its shape"));
        self.float(at + RATIO, name("particles at each emission"));
        self.float(at + RATIO_RANDOM, name("random part of the number of particles"));
        self.int(at + INTERVAL, name("time between two emissions"), "frames");
        self.float(at + INTERVAL_RANDOM, name("random part of the time between emissions"));
        self.switch(at + INFINITE, name("never stops"));
        self.int(at + SPAN, name("time that it works"), "frames");
        self.int(at + START, name("first frame"), "(frame)");
        if let Some(form) = self.effect.form_at(layer) {
            self.shape(form, &format!("{what}: shape"));
        }
    }

    /// The shape of the area where particles appear.
    fn shape(&mut self, at: usize, what: &str) {
        let Some(kind) = self.effect.shape_kind(at) else { return };
        self.push(at, 4, what.to_string(), "u32, choice", format!("{:#010x} ({})", self.effect.u32_at(at), kind.name()));
        for field in form_fields(kind) {
            let (place, name) = (at + field.at, format!("{what}: {}", field.name.to_lowercase()));
            match field.kind {
                FieldKind::Number => self.float(place, name),
                FieldKind::Angle => self.angle(place, name),
                FieldKind::Vec2 => self.vector(place, &name, 2),
                FieldKind::Vec3 => self.vector(place, &name, 3),
                FieldKind::Switch => self.switch(place, name),
            }
        }
    }

    fn set(&mut self, group: usize) {
        let at = self.effect.sets[group];
        let what = format!("Particles \"{}\"", self.effect.group_name(group));
        let name = |text: &str| format!("{what}: {text}");
        self.object(at, &what);
        self.offset(at + COLLECTION, name("offset of its constant values"));
        self.int(at + INITIALIZER_COUNT, name("rules of a new particle"), "rules");
        self.offset(at + INITIALIZER_TABLE, name("offset of the table of these rules"));
        self.int(at + UPDATER_COUNT, name("rules of each frame"), "rules");
        self.offset(at + UPDATER_TABLE, name("offset of the table of these rules"));
        self.offset(at + SET_BUILDER, name("offset of the way of drawing"));
        self.int(at + SET_SHAPE_INDEX, name("place among the shapes of the model"), "");
        self.int(at + SET_PRIORITY, name("drawing priority"), "");
        self.switch(at + SET_INHERIT_SPEED, name("a child particle starts with the speed of its parent"));
        if let Some(builder) = rel_at(&self.effect.data, at + SET_BUILDER) {
            if let Some(n) = self.word(builder) {
                let kind = match self.effect.group_builder(group) {
                    Builder::Billboard => "faces the screen",
                    Builder::WorldBillboard => "faces the screen, in the world",
                    Builder::UpBillboard => "upright, turns to the viewer",
                    Builder::Plane => "flat in the plane of the emitter",
                };
                self.push(builder, 4, name("way of drawing"), "u32, choice", format!("{n:#010x} ({kind})"));
            }
            self.switch(builder + 4, name("newest particles on top"));
            self.vector(builder + 8, &name("offset of the picture"), 3);
        }
        self.parameters(group, &what);
        let (initializers, updaters) = self.effect.group_rules(group);
        for (i, rule) in initializers.into_iter().enumerate() {
            self.initializer(rule, &format!("{what}: new particle rule {}", i + 1));
        }
        for (i, rule) in updaters.into_iter().enumerate() {
            self.updater(rule, &format!("{what}: frame rule {}", i + 1));
        }
    }

    fn parameters(&mut self, group: usize, what: &str) {
        let data = &self.effect.data;
        let Some(collection) = rel_at(data, self.effect.sets[group] + COLLECTION) else { return };
        let Some(count) = self.word(collection + 4).filter(|&n| n <= 32) else { return };
        self.int(collection + 4, format!("{what}: number of constant values"), "values");
        let Some(table) = rel_at(&self.effect.data, collection + 8) else { return };
        for k in 0..count as usize {
            let Some(attribute) = rel_at(&self.effect.data, table + 4 * k) else { continue };
            if self.word(attribute) != Some(0x4000_0000) {
                continue;
            }
            let (Some(target), Some(numbers)) = (self.word(attribute + 4), self.word(attribute + 12)) else { continue };
            let name = format!("{what}: constant {}", k + 1);
            self.push(attribute + 4, 4, format!("{name}, stream"), "u32, choice", stream(target));
            self.int(attribute + 8, format!("{name}, numbers for each particle"), "");
            self.int(attribute + 12, format!("{name}, numbers"), "");
            if let Some(values) = rel_at(&self.effect.data, attribute + 16) {
                for j in 0..numbers.min(16) as usize {
                    self.float(values + 4 * j, format!("{name}, value {} of the {}", j + 1, stream(target)));
                }
            }
        }
    }

    /// The start of a rule: its type, if it is on and the stream that it changes.
    fn rule_head(&mut self, at: usize, what: &str, kind: &str) {
        if let Some(n) = self.word(at) {
            self.push(at, 4, format!("{what}: type"), "u32, choice", format!("{n:#010x} ({kind})"));
        }
        self.switch(at + 5, format!("{what}: on"));
        if let Some(target) = self.word(at + 8) {
            self.push(at + 8, 4, format!("{what}: stream"), "u32, choice", stream(target));
        }
    }

    fn initializer(&mut self, at: usize, what: &str) {
        let Some(kind) = self.word(at) else { return };
        let (title, fields): (&str, &[(&str, usize)]) = match kind {
            0x8000_0000 => ("speed in a direction", &[("power", 1), ("direction", 3)]),
            0x4000_0000 => ("speed in a cone", &[("power", 1), ("direction", 3), ("angle", 1)]),
            0x2000_0000 => ("speed away from the center", &[("power", 1)]),
            0x1000_0000 => ("speed in a random direction", &[("power", 1)]),
            0x0800_0000 => ("speed away from the vertical axis", &[("power", 1)]),
            0x0400_0000 => ("three numbers", &[("value", 3)]),
            0x0200_0000 => ("number with a random part", &[("value", 1), ("random part", 1)]),
            0x0100_0000 => ("number between two", &[("highest", 1), ("lowest", 1)]),
            0x0080_0000 => ("one number", &[("value", 1)]),
            0x0040_0000 => ("two numbers", &[("value", 2)]),
            0x0020_0000 => ("three numbers, one random part", &[("value", 3), ("random part", 1)]),
            0x0010_0000 => ("three numbers, three random parts", &[("value", 3), ("random part", 3)]),
            0x0008_0000 => ("random speed", &[("random part", 1)]),
            _ => ("not known", &[]),
        };
        self.rule_head(at, what, title);
        let mut from = at + 12;
        for &(name, count) in fields {
            let label = format!("{what}: {name}");
            if count == 1 {
                self.float(from, label);
            } else {
                self.vector(from, &label, count);
            }
            from += 4 * count;
        }
    }

    fn updater(&mut self, at: usize, what: &str) {
        let Some(kind) = self.word(at) else { return };
        let title = match kind {
            0x8000_0000 => "multiplies the stream (air resistance)",
            0x4000_0000 => "moves the particle by its speed",
            0x2000_0000 => "gravity",
            0x1000_0000 => "turns around an axis",
            0x0800_0000 => "random change",
            0x0002_0000 => "magnet",
            0x0001_0000 => "collision",
            0x0080_0002 => "adds a value",
            0x0080_0004 => "adds a random value",
            0x0080_0001 => "gives three numbers",
            0x0040_0001 => "gives one number",
            0x0100_0000 => "gives two numbers",
            0x0020_0000 => "one number with keys",
            0x0010_0000 => "three numbers with keys",
            0x0004_0000 => "cell of the picture",
            0x0008_0000 => "turns to its movement",
            0x0400_0000 => "makes child particles",
            _ => "not known",
        };
        self.rule_head(at, what, title);
        let (data, name) = (at + 16, |text: &str| format!("{what}: {text}"));
        match kind {
            0x8000_0000 => self.float(data, name("factor")),
            0x2000_0000 | 0x1000_0000 => {
                self.float(data, name("power"));
                self.vector(data + 4, &name("direction"), 3);
            }
            0x0800_0000 => {
                self.vector(data, &name("power"), 3);
                self.int(data + 12, name("time between changes"), "frames");
            }
            0x0002_0000 => {
                self.float(data, name("power"));
                self.vector(data + 4, &name("place"), 3);
                self.int(data + 16, name("flags"), "");
            }
            0x0001_0000 => {
                self.float(data, name("power"));
                self.float(data + 4, name("height"));
                self.int(data + 8, name("flags"), "");
            }
            0x0080_0002 | 0x0080_0004 | 0x0080_0001 => self.vector(data, &name("value"), 3),
            0x0040_0001 => self.float(data, name("value")),
            0x0100_0000 => self.vector(data, &name("value"), 2),
            0x0020_0000 => {
                self.time(data, name("end of the first change"));
                self.time(data + 4, name("start of the last change"));
                for k in 0..5 {
                    if let Some(n) = self.word(data + 8 + 4 * k) {
                        let value = format!("{} ({:.3})", n as i32, n as i32 as f32 / 65535.0);
                        self.push(data + 8 + 4 * k, 4, name(&format!("key number {}", k + 1)), "i32, parts of 65535", value);
                    }
                }
            }
            0x0010_0000 => {
                self.time(data, name("end of the first change"));
                self.time(data + 4, name("start of the last change"));
                for k in 0..5 {
                    self.vector(data + 8 + 12 * k, &name(&format!("key vector {}", k + 1)), 3);
                }
            }
            0x0004_0000 => {
                self.int(data, name("columns of the picture"), "cells");
                self.int(data + 4, name("rows of the picture"), "cells");
                self.int(data + 8, name("cell"), "");
            }
            0x0008_0000 => self.int(data, name("what it follows (0 its speed, else its movement)"), ""),
            0x0400_0000 => {
                self.text(data, name("particles that it makes"));
                self.offset(data + 4, name("offset of their shape"));
                self.offset(data + 8, name("offset of the moment"));
                self.int(data + 12, name("number each time"), "particles");
                if let Some(shape) = rel_at(&self.effect.data, data + 4) {
                    self.shape(shape, &name("shape of the children"));
                }
                if let Some(moment) = rel_at(&self.effect.data, data + 8) {
                    self.moment(moment, what);
                }
            }
            _ => {}
        }
        if matches!(kind, 0x0080_0002 | 0x0080_0001 | 0x0040_0001 | 0x0100_0000 | 0x0004_0000) {
            self.animation(at, what);
        }
    }

    /// When a particle makes its child particles.
    fn moment(&mut self, at: usize, what: &str) {
        let Some(kind) = self.word(at) else { return };
        let title = match kind {
            0x8000_0000 => "at its birth",
            0x4000_0000 => "at its death",
            0x2000_0000 => "between two parts of its life",
            0x1000_0000 => "between two frames of its life",
            _ => "not known",
        };
        self.push(at, 4, format!("{what}: when it makes children"), "u32, choice", format!("{kind:#010x} ({title})"));
        match kind {
            0x2000_0000 => {
                self.float(at + 4, format!("{what}: from this part of the life"));
                self.float(at + 8, format!("{what}: to this part of the life"));
                self.int(at + 12, format!("{what}: time between two children"), "frames");
            }
            0x1000_0000 => {
                self.int(at + 4, format!("{what}: from this frame"), "(frame)");
                self.int(at + 8, format!("{what}: to this frame"), "(frame)");
                self.int(at + 12, format!("{what}: time between two children"), "frames");
            }
            _ => {}
        }
    }

    /// The curve that a rule follows.
    fn animation(&mut self, rule: usize, what: &str) {
        let Some(curve) = self.effect.animation_at(rule) else { return };
        let Some(object) = rel_at(&self.effect.data, rule + 12) else { return };
        let name = |text: &str| format!("{what}, curve: {text}");
        self.offset(rule + 12, name("offset"));
        if let Some(option) = rel_at(&self.effect.data, object + 4) {
            if let Some(kind) = self.word(option) {
                let title = match kind {
                    0x8000_0000 => "stretched over the life",
                    0x4000_0000 => "repeats",
                    0x2000_0000 => "one random frame",
                    _ => "frame since the birth",
                };
                self.push(option, 4, name("way of playing"), "u32, choice", format!("{kind:#010x} ({title})"));
                self.float(option + 4, name("duration"));
                if kind == 0x4000_0000 {
                    self.int(option + 8, name("length of a repeat"), "frames");
                    self.switch(option + 12, name("random start"));
                }
            }
        }
        self.int(object + 8, name("length"), "frames");
        self.int(object + 16, name("numbers for each frame"), "");
        self.int(object + 20, name("number of switches"), "");
        self.int(object + 28, name("number of values"), "values");
        if let Some(switches) = rel_at(&self.effect.data, object + 24) {
            for k in 0..curve.enabled.len() {
                self.switch(switches + k, name(&format!("gives the number {}", k + 1)));
            }
        }
        if let Some(values) = rel_at(&self.effect.data, object + 32) {
            for k in 0..curve.data.len() {
                self.float(values + 4 * k, name(&format!("frame {}, number {}", k / curve.stride, k % curve.stride + 1)));
            }
        }
    }

    fn color_bytes(&mut self, at: usize, name: String) {
        if let Some(&[r, g, b, a]) = self.effect.data.get(at..at + 4) {
            self.out.push(Part { at, len: 4, name, kind: "RGBA8", value: format!("#{r:02x}{g:02x}{b:02x}{a:02x}"), swatch: Some([r, g, b]) });
        }
    }

    fn material(&mut self, at: usize) {
        let data = &self.effect.data;
        if at + MATERIAL_MIX + 4 > data.len() {
            return;
        }
        let what = format!("Material \"{}\"", self.effect.text_at(at + NAME));
        let name = |text: &str| format!("{what}: {text}");
        self.object(at, &what);
        // The colors of the light, as numbers then as bytes.
        for (k, light) in ["emission", "ambient", "diffuse", "specular 1", "specular 2"].iter().enumerate() {
            self.vector(at + 0x24 + 16 * k, &name(&format!("{light} (numbers)")), 4);
            self.color_bytes(at + 0xD4 + 4 * k, name(light));
        }
        for colour in 0..6 {
            self.vector(at + MATERIAL_COLOR_NUMBERS + 16 * colour, &name(&format!("color {colour} (numbers)")), 4);
            self.color_bytes(at + MATERIAL_CONSTANTS + 4 * colour, name(&format!("color {colour}")));
        }
        if let Some(n) = self.word(at + MATERIAL_BLEND) {
            self.push(at + MATERIAL_BLEND, 4, name("blend function"), "u32, bits", format!("{n:#010x} (color: source factor {}, behind factor {})", (n >> 16) & 15, (n >> 20) & 15));
        }
        let matrix = at + MATERIAL_COORDINATES + 40;
        for k in 0..12 {
            self.float(matrix + 4 * k, name(&format!("picture coordinates, row {} number {}", k / 4 + 1, k % 4 + 1)));
        }
        for unit in 0..3 {
            let Some(mapper) = rel_at(&self.effect.data, at + MATERIAL_MAPPERS + 4 * unit).filter(|_| self.word(at + MATERIAL_MAPPERS + 4 * unit).is_some_and(|n| n != 0)) else { continue };
            let label = format!("texture {}", unit + 1);
            self.offset(at + MATERIAL_MAPPERS + 4 * unit, name(&format!("{label}, offset of the setting")));
            self.offset(mapper + 8, name(&format!("{label}, offset of the texture")));
            if let Some(texture) = rel_at(&self.effect.data, mapper + 8) {
                self.text(texture + REFERENCE_NAME, name(&format!("{label}, name of the picture")));
            }
            if let Some(n) = self.word(mapper + 36) {
                let wrap = |v: u32| ["edge goes on", "nothing", "repeats", "repeats turned over"].get(v as usize).copied().unwrap_or("?");
                self.push(mapper + 36, 4, name(&format!("{label}, unit setting")), "u32, bits", format!("{n:#010x} (outside of the picture: S {}, T {})", wrap((n >> 12) & 15), wrap((n >> 8) & 15)));
            }
        }
        self.offset(at + MATERIAL_MIX, name("offset of the color mixing"));
        if let Some(mix) = rel_at(&self.effect.data, at + MATERIAL_MIX) {
            for step in 0..6 {
                self.int(mix + MIX_STEPS + 28 * step, name(&format!("step {} uses the color", step + 1)), "");
                for k in 0..6 {
                    let place = mix + MIX_STEPS + 28 * step + 4 + 4 * k;
                    if let Some(n) = self.word(place) {
                        self.push(place, 4, name(&format!("step {}, command word {}", step + 1, k + 1)), "u32, GPU command", format!("{n:#010x}"));
                    }
                }
            }
            if let Some(n) = self.word(mix + MIX_ALPHA_TEST) {
                let value = if n & 1 == 0 { "off".to_string() } else { format!("function {}, limit {}", (n >> 4) & 7, (n >> 8) & 0xFF) };
                self.push(mix + MIX_ALPHA_TEST, 4, name("opacity test"), "u32, bits", format!("{n:#010x} ({value})"));
            }
        }
    }
}

impl Effect {
    /// The values of the file that Studio knows: the models, the materials and the textures of any file of this kind, then the
    /// emitters and the particles of a particle effect. Not in order of place.
    pub fn describe(&self) -> Vec<Part> {
        let mut writer = Writer { effect: self, out: Vec::new() };
        for layer in 0..self.emitters.len() {
            writer.emitter(layer);
        }
        for group in 0..self.sets.len() {
            writer.set(group);
        }
        for &material in &self.materials {
            writer.material(material);
        }
        writer.models();
        for number in 0..self.pictures.len() {
            writer.picture(number);
        }
        writer.out
    }
}
