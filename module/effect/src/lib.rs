//! The Effect page: the particle effects of the battles (the archive 31).
//!
//! An effect has layers. A layer is an emitter (how many particles, when, in which shape) with the set of particles that it makes (their
//! colour, their transparency, their size, their life). The page edits these numbers in place; a file that the user changes goes on the SD card
//! (`effect/<number>.bin`, compressed as in the archive) and the plugin reads it instead of the file of the game. See `effect_file.rs`.

mod effect_file;
mod preview;

/// What the viewer of the choreographies needs to draw the effects of the game in a battle.
pub use effect_file::Effect;
pub use preview::{length, looks, mix, seen, turned_axes, Look, Placed, Seen, View};

use effect_file::{ColorCurve, FieldKind, NumberCurve};
use sango_core::{Dump, Garc, SdCard};
use sango_ui::theme::color;
use sango_ui::{egui, widget, Module, Session};

/// The archive of the particle effects.
const ARCHIVE: usize = 31;
/// The folder of the SD card.
const FOLDER: &str = "effect";

/// The page.
pub struct EffectPage {
    /// The window of the button Reset.
    reset_open: bool,
    /// The file that the user chose while the open effect had changes that were not saved: the window asks first.
    pending_file: Option<usize>,
    garc: Option<Garc>,
    root: Option<std::path::PathBuf>,
    error: Option<String>,
    /// The name of each file (the menu counts from 1: the name at the place n is the one of the file n).
    names: Vec<String>,
    /// The new effects of the studio (the files after the ones of the game): the number of the file and its name.
    extra: Vec<(usize, String)>,
    extra_for: Option<u64>,
    /// The window of the button New, when it is open: the effect that the new one starts from (0 is not chosen).
    new_window: Option<usize>,
    file: usize,
    effect: Option<Effect>,
    baseline: Vec<u8>,
    layer: usize,
    status: Option<(bool, String)>,
    /// The pictures of the open effect, as textures.
    textures: Vec<Option<egui::TextureHandle>>,
    retired: sango_ui::retired::Retired,
    /// The preview of the open effect.
    view: PreviewState,
    /// The places in front of the camera that the choreographies give to the effects.
    places: std::collections::HashMap<i32, Vec<sango_choreography::ScreenPlacement>>,
    /// Undo and redo of the open effect.
    history: sango_ui::history::History<Option<Effect>>,
}

impl Default for EffectPage {
    fn default() -> Self {
        EffectPage { reset_open: false, garc: None, root: None, error: None, names: Vec::new(), extra: Vec::new(), extra_for: None, new_window: None, file: 723, effect: None, baseline: Vec::new(), layer: 0, status: None, textures: Vec::new(), retired: Default::default(), view: PreviewState::default(), places: Default::default(), pending_file: None, history: Default::default() }
    }
}

/// The state of the preview: the frame, the point of view, and the picture.
struct PreviewState {
    frame: f32,
    playing: bool,
    repeat: bool,
    camera: preview::Camera,
    last_tick: Option<std::time::Instant>,
    texture: Option<egui::TextureHandle>,
    /// What the picture shows: the file, the frame, the point of view, the place on the top screen and the bytes of the
    /// effect (a change of one of them draws it again).
    shown: Option<Shown>,
    pictures: Vec<preview::Look>,
    extent: f32,
    /// The view that the user chose: `SCREEN` or `FREE`.
    mode: usize,
    /// The place on the top screen that the user chose, among the ones of the effect.
    place: usize,
    /// The file whose view was chosen: a new file starts with the view that suits it.
    viewed: Option<usize>,
}

/// What a picture of the preview shows.
#[derive(Clone, PartialEq)]
struct Shown {
    file: usize,
    frame: f32,
    camera: preview::Camera,
    place: Option<preview::Place>,
    bytes: Vec<u8>,
}

impl Default for PreviewState {
    fn default() -> Self {
        PreviewState { frame: 0.0, playing: true, repeat: true, camera: preview::Camera::default(), last_tick: None, texture: None, shown: None, pictures: Vec::new(), extent: 10.0, mode: FREE, place: 0, viewed: None }
    }
}

/// The side of the picture of the free view, in pixels.
const PREVIEW_SIDE: usize = 380;
/// The top screen of the console, in pixels, and the size of its picture on the page.
const SCREEN_SIZE: (usize, usize) = (400, 240);
const SCREEN_SHOWN: (f32, f32) = (600.0, 360.0);
/// The two views, in the order of their tabs.
/// From this width of the page, the preview is at the left of the settings.
const TWO_COLUMNS: f32 = 780.0;
const SCREEN: usize = 0;
const FREE: usize = 1;
/// The frames each second.
const FRAMES_PER_SECOND: f32 = 30.0;

fn path(file: usize) -> String {
    format!("{FOLDER}/{file}.bin")
}

/// A white box with an outline, like the number boxes of the other pages: the user sees that it can be edited.
fn field<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        widgets.inactive.weak_bg_fill = color::WHITE;
        widgets.inactive.bg_fill = color::WHITE;
        widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, color::FIELD_BORDER);
        widgets.hovered.weak_bg_fill = color::WHITE;
        widgets.hovered.bg_fill = color::WHITE;
        add(ui)
    })
    .inner
}

/// A number box with a tip and the limits of the value.
fn number(ui: &mut egui::Ui, value: &mut f32, speed: f64, min: f64, max: f64) -> bool {
    field(ui, |ui| ui.add(egui::DragValue::new(value).speed(speed).range(min..=max).clamp_existing_to_range(false)).on_hover_text("Click to type a number, or drag to change it.").changed())
}

fn rgb(value: [f32; 3]) -> egui::Color32 {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    egui::Color32::from_rgb(byte(value[0]), byte(value[1]), byte(value[2]))
}

/// The colour of a curve at a moment of the life (0 to 1).
fn color_at(curve: &ColorCurve, at: f32) -> [f32; 3] {
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t.clamp(0.0, 1.0));
    if curve.fixed {
        curve.middle
    } else if at < curve.in_time {
        mix(curve.start, curve.middle, if curve.in_time > 0.0 { at / curve.in_time } else { 1.0 })
    } else if at > curve.out_time {
        mix(curve.middle, curve.end, if curve.out_time < 1.0 { (at - curve.out_time) / (1.0 - curve.out_time) } else { 1.0 })
    } else {
        curve.middle
    }
}

/// The transparency of a curve at a moment of the life.
fn alpha_at(curve: &NumberCurve, at: f32) -> f32 {
    if curve.fixed {
        curve.peak
    } else if at < curve.in_time {
        curve.start + (curve.peak - curve.start) * if curve.in_time > 0.0 { at / curve.in_time } else { 1.0 }
    } else if at > curve.out_time {
        curve.peak + (curve.end - curve.peak) * if curve.out_time < 1.0 { (at - curve.out_time) / (1.0 - curve.out_time) } else { 1.0 }
    } else {
        curve.peak
    }
}

/// The picture of the colour and of the transparency of the particles during their life.
fn life_strip(ui: &mut egui::Ui, color_curve: Option<&ColorCurve>, alpha_curve: Option<&NumberCurve>) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(320.0, 26.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, egui::Color32::from_gray(60));
    let steps = 64;
    for step in 0..steps {
        let t = step as f32 / (steps - 1) as f32;
        let base = rgb(color_curve.map_or([1.0; 3], |c| color_at(c, t)));
        let alpha = alpha_curve.map_or(1.0, |a| alpha_at(a, t)).clamp(0.0, 1.0);
        let left = rect.left() + rect.width() * step as f32 / steps as f32;
        let cell = egui::Rect::from_min_max(egui::pos2(left, rect.top()), egui::pos2(left + rect.width() / steps as f32 + 0.5, rect.bottom()));
        painter.rect_filled(cell, 0.0, egui::Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (alpha * 255.0) as u8));
    }
    painter.rect_stroke(rect, 4.0, egui::Stroke::new(1.0_f32, color::BORDER));
}

impl EffectPage {
    fn open(&mut self, dump: &Dump) {
        self.error = None;
        match Garc::open(&dump.archive(ARCHIVE)) {
            Ok(garc) => {
                self.names = (1..garc.file_count()).map(|id| sango_choreography::EFFECT_NAMES.iter().find(|(number, _)| *number as usize == id).map_or_else(|| format!("Effect {id}"), |(_, name)| name.to_string())).collect();
                self.garc = Some(garc);
            }
            Err(message) => self.error = Some(message),
        }
        self.places = sango_choreography::screen_placements(dump);
        self.view.viewed = None;
        self.effect = None;
        self.history.clear();
    }

    fn load(&mut self, sd: Option<&SdCard>) {
        let Some(garc) = self.garc.as_ref() else { return };
        let bytes = sd.and_then(|sd| sd.read(&path(self.file))).map(|b| if sango_core::lz::is_compressed(&b) { sango_core::lz::decompress(&b).unwrap_or_default() } else { b }).or_else(|| garc.first_file_decompressed(self.file));
        match bytes.map(|b| (Effect::parse(&b), b)) {
            Some((Ok(effect), bytes)) => {
                self.effect = Some(effect);
                self.baseline = bytes;
                self.layer = 0;
                self.status = None;
                self.forget_textures();
            }
            Some((Err(message), _)) => {
                self.effect = None;
                self.status = Some((false, message));
            }
            None => {
                self.effect = None;
                self.status = Some((false, "This effect is not in the archive.".to_string()));
            }
        }
    }

    /// The textures of the pictures are made again at the next frame.
    fn forget_textures(&mut self) {
        for texture in self.textures.drain(..).flatten() {
            self.retired.keep(texture);
        }
    }

    fn dirty(&self) -> bool {
        self.effect.as_ref().is_some_and(|e| e.bytes() != self.baseline.as_slice())
    }

    fn save(&mut self, sd: &SdCard) {
        let Some(effect) = self.effect.as_ref() else { return };
        let bytes = effect.bytes().to_vec();
        match sd.write(&path(self.file), &sango_core::lz::compress_lz11(&bytes)) {
            Ok(_) => {
                self.baseline = bytes;
                self.status = Some((true, "Saved. Restart the game to see the effect.".to_string()));
            }
            Err(message) => self.status = Some((false, message)),
        }
    }

    fn reset(&mut self, sd: &SdCard) {
        match sd.remove(&path(self.file)) {
            Ok(_) => {
                self.load(Some(sd));
                self.status = Some((true, "The effect of the game is back. Restart the game to see it.".to_string()));
            }
            Err(message) => self.status = Some((false, message)),
        }
    }

    /// Reads the new effects again when the files of the studio changed.
    fn read_new_files(&mut self, session: &Session) {
        let (Some(sd), Some(garc)) = (session.sd.as_ref(), self.garc.as_ref()) else { return };
        let stamp = sango_core::change_count();
        if self.extra_for == Some(stamp) {
            return;
        }
        self.extra_for = Some(stamp);
        let count = garc.file_count();
        let mut files: Vec<usize> = sd.files_in(FOLDER).iter().filter_map(|file| file.strip_prefix("effect/")?.strip_suffix(".bin")?.parse::<usize>().ok()).filter(|&number| number >= count).collect();
        files.sort_unstable();
        self.extra = files.into_iter().map(|number| (number, format!("New effect {number}"))).collect();
    }

    /// The number of the next new effect: after the effects of the game and after the new ones.
    fn next_new_effect(&self) -> usize {
        let count = self.garc.as_ref().map_or(0, |garc| garc.file_count());
        self.extra.last().map_or(count, |(number, _)| number + 1).max(count)
    }

    /// The window of the button New: the effect that the new one is copied from.
    fn new_window(&mut self, ctx: &egui::Context, session: &Session) {
        let Some(mut from) = self.new_window.take() else { return };
        let Some(sd) = session.sd.as_ref() else { return };
        let (mut open, mut make, mut cancel) = (true, false, false);
        let number = self.next_new_effect();
        egui::Window::new("New effect").open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0)).show(ctx, |ui| {
            ui.label(widget::hint(&format!("The new effect is the number {number}. It starts as a copy of the effect that you choose: change its layers, then use it in a choreography.")));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Starts from");
                let names: Vec<&str> = self.names.iter().map(String::as_str).collect();
                sango_species_base::searchable_picker(ui, "effect_new_from", &mut from, &names, 280.0);
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                make = widget::button_styled(ui, egui::RichText::new("Make it").color(color::WHITE), Some(color::ACCENT));
                cancel = widget::button(ui, "Cancel");
            });
        });
        if make {
            // The bytes of the effect that it starts from: the SD card first, then the game.
            let bytes = sd.read(&path(from)).map(|b| if sango_core::lz::is_compressed(&b) { sango_core::lz::decompress(&b).unwrap_or_default() } else { b }).or_else(|| self.garc.as_ref().and_then(|garc| garc.first_file_decompressed(from)));
            match bytes {
                Some(bytes) => match sd.write(&path(number), &sango_core::lz::compress_lz11(&bytes)) {
                    Ok(_) => {
                        self.file = number;
                        self.extra_for = None;
                        self.load(Some(sd));
                        self.history.clear();
                        self.status = Some((true, format!("The new effect {number} is made. Change it, then use it in a choreography.")));
                    }
                    Err(message) => self.status = Some((false, message)),
                },
                None => self.status = Some((false, "This effect is not in the archive.".to_string())),
            }
        } else if open && !cancel {
            self.new_window = Some(from);
        }
    }

    /// The preview of the open effect: the particles at a frame, with the buttons of the time.
    fn preview_card(&mut self, ui: &mut egui::Ui) {
        let Some(effect) = &self.effect else { return };
        let (file, view) = (self.file, &mut self.view);
        let length = preview::length(effect);
        let places = self.places.get(&(file as i32)).map_or(&[][..], Vec::as_slice);
        // A screen effect starts with the view of the top screen, the others with the free view.
        if view.viewed != Some(file) {
            view.viewed = Some(file);
            view.mode = if places.is_empty() { FREE } else { SCREEN };
            view.place = 0;
            view.camera = preview::Camera::default();
        }
        view.place = view.place.min(places.len().saturating_sub(1));
        widget::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(widget::title("Preview"));
            ui.horizontal_wrapped(|ui| {
                if widget::button(ui, if view.playing { "Pause" } else { "Play" }) {
                    view.playing = !view.playing;
                    view.last_tick = None;
                }
                if widget::button(ui, "Restart") {
                    view.frame = 0.0;
                }
                ui.checkbox(&mut view.repeat, "Repeat");
                ui.add(egui::Slider::new(&mut view.frame, 0.0..=length).text("frame").integer());
            });
            // The time goes on.
            let now = std::time::Instant::now();
            if view.playing {
                let seconds = view.last_tick.map_or(0.0, |t| now.duration_since(t).as_secs_f32().min(0.25));
                view.frame += seconds * FRAMES_PER_SECOND;
                if view.frame > length {
                    view.frame = if view.repeat { 0.0 } else { length };
                    view.playing = view.repeat;
                }
                ui.ctx().request_repaint();
            }
            view.last_tick = Some(now);
            widget::tabs(ui, "effect_view", &["Top screen", "Free view"], &mut view.mode);
            let on_screen = view.mode == SCREEN;
            if on_screen && places.len() > 1 {
                let label = |at: usize| places.get(at).map_or_else(String::new, |p| format!("{} (choreography {}, distance {})", p.name, p.choreography, p.distance));
                ui.horizontal(|ui| {
                    ui.label("Place");
                    let mut chosen = view.place as u16;
                    let entries = || vec![sango_ui::picker::Group { title: String::new(), entries: (0..places.len()).map(|at| (at as u16, label(at))).collect() }];
                    let width = (ui.available_width() - 10.0).clamp(160.0, 420.0);
                    if sango_ui::picker::picker(ui, "effect_place", &label(view.place), width, &mut chosen, None, entries) {
                        view.place = usize::from(chosen);
                    }
                });
            }
            // The picture is as wide as its column, at most.
            let natural = if on_screen { egui::vec2(SCREEN_SHOWN.0, SCREEN_SHOWN.1) } else { egui::vec2(PREVIEW_SIDE as f32, PREVIEW_SIDE as f32) };
            let size = natural * (ui.available_width() / natural.x).min(1.0);
            let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
            if response.dragged() && !on_screen {
                let delta = response.drag_delta();
                view.camera.yaw -= delta.x * 0.01;
                view.camera.pitch = (view.camera.pitch + delta.y * 0.01).clamp(-1.4, 1.4);
            }
            if response.hovered() {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                ui.input_mut(|i| {
                    i.smooth_scroll_delta = egui::Vec2::ZERO;
                    i.raw_scroll_delta = egui::Vec2::ZERO;
                });
                if scroll != 0.0 {
                    view.camera.zoom = (view.camera.zoom * (1.0 + scroll * 0.002)).clamp(0.3, 6.0);
                }
            }
            // Draw again when the file, the frame, the point of view or the effect changed.
            let bytes = effect.bytes();
            let new_effect = !view.shown.as_ref().is_some_and(|s| s.file == file && s.bytes.as_slice() == bytes);
            if new_effect {
                view.pictures = preview::looks(effect);
                view.extent = preview::extent(effect);
            }
            // The place on the top screen: the one of a choreography, else one that holds the whole effect.
            let place = on_screen.then(|| places.get(view.place).map_or_else(|| preview::Place::holding(view.extent), |p| preview::Place { distance: p.distance, scale: p.scale, shift: p.shift, turn: p.turn }));
            let same = view.shown.as_ref().is_some_and(|s| !new_effect && s.frame == view.frame && s.camera == view.camera && s.place == place);
            if !same || view.texture.is_none() {
                let (pixels, width, height) = match &place {
                    Some(place) => preview::render_screen(effect, &view.pictures, view.frame, place, view.camera.zoom, SCREEN_SIZE.0, SCREEN_SIZE.1),
                    None => (preview::render(effect, &view.pictures, view.frame, view.camera, view.extent, PREVIEW_SIDE), PREVIEW_SIDE, PREVIEW_SIDE),
                };
                view.texture = Some(sango_ui::textures::load(ui.ctx(), "effect_preview", egui::ColorImage::from_rgba_unmultiplied([width, height], &pixels), egui::TextureOptions::LINEAR));
                view.shown = Some(Shown { file, frame: view.frame, camera: view.camera, place, bytes: bytes.to_vec() });
            }
            if let Some(texture) = &view.texture {
                let full = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                ui.painter().image(texture.id(), rect, full, egui::Color32::WHITE);
            }
            response.on_hover_text(if on_screen { "Scroll to zoom." } else { "Drag to turn the view, scroll to zoom." });
        });
    }

    fn tool_bar(&mut self, ui: &mut egui::Ui, session: &Session) {
        if let Some(file) = self.pending_file {
            let what = format!("the effect {}", self.file);
            match widget::unsaved_window(ui.ctx(), &what) {
                Some(widget::Unsaved::Save) => {
                    if let Some(sd) = session.sd.as_ref() {
                        self.save(sd);
                    }
                    if !self.dirty() {
                        self.file = file;
                        self.load(session.sd.as_ref());
                    }
                    self.pending_file = None;
                }
                Some(widget::Unsaved::Discard) => {
                    self.file = file;
                    self.load(session.sd.as_ref());
                    self.pending_file = None;
                }
                Some(widget::Unsaved::Stay) => self.pending_file = None,
                None => {}
            }
        }
        let dirty = self.dirty();
        let from_card = session.sd.as_ref().is_some_and(|sd| sd.read(&path(self.file)).is_some());
        self.read_new_files(session);
        widget::card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                // The effects of the archive, then the new effects.
                let count = self.names.len();
                let mut names: Vec<&str> = self.names.iter().map(String::as_str).collect();
                names.extend(self.extra.iter().map(|(_, label)| label.as_str()));
                let mut place = if self.file <= count { self.file } else { self.extra.iter().position(|(file, _)| *file == self.file).map_or(self.file, |at| count + 1 + at) };
                sango_species_base::searchable_picker(ui, "effect_file", &mut place, &names, 320.0);
                let file = if place <= count { place } else { self.extra.get(place - count - 1).map_or(place, |(file, _)| *file) };
                if file != self.file && place >= 1 && place <= names.len() {
                    if dirty {
                        // The changes of the open file would be lost: the window asks first.
                        self.pending_file = Some(file);
                    } else {
                        self.file = file;
                        self.load(session.sd.as_ref());
                    }
                }
                let has_card = session.sd.is_some();
                let notes = widget::ActionNotes { new: "Makes a new effect: a copy of an effect that you change. A choreography can use it.", ..Default::default() };
                let clicks = widget::action_bar(ui, widget::ActionBar { new: Some(("+ New", has_card)), export: Some(self.effect.is_some()), import: Some(true), reset: Some(has_card && from_card), save: Some(has_card && dirty), notes, ..Default::default() });
                if clicks.new {
                    self.new_window = Some(self.file);
                }
                self.history.buttons(ui, self.effect.is_some());
                if clicks.export {
                    if let Some(effect) = self.effect.as_ref() {
                        self.status = export_bytes("Export the effect", &format!("effect_{}.bin", self.file), ("Effect", &["bin"]), effect.bytes()).or(self.status.take());
                    }
                }
                if clicks.import {
                    match import_bytes("Import an effect", ("Effect", &["bin"])) {
                        Some(Ok(bytes)) => match Effect::parse(&bytes) {
                            Ok(effect) => {
                                self.effect = Some(effect);
                                self.layer = 0;
                                self.forget_textures();
                                self.status = Some((true, "Imported. Save to keep it.".to_string()));
                            }
                            Err(message) => self.status = Some((false, format!("This file is not an effect: {message}"))),
                        },
                        Some(Err(message)) => self.status = Some((false, message)),
                        None => {}
                    }
                }
                self.reset_open |= clicks.reset;
                if let (true, Some(sd)) = (clicks.save, session.sd.as_ref()) {
                    self.save(sd);
                }
                if dirty {
                    widget::badge(ui, "Not saved", color::AMBER);
                } else if from_card {
                    widget::badge(ui, "From the SD card", color::TEAL);
                } else {
                    widget::badge(ui, "From the romfs", color::GREEN);
                }
            });
            if session.sd.is_none() {
                ui.label(egui::RichText::new("The SD card is not chosen: you can look at the effects, but nothing can be saved.").color(color::AMBER));
            }
            if let Some((good, message)) = &self.status {
                ui.label(egui::RichText::new(message).color(if *good { color::GREEN } else { color::ROSE }));
            }
        });
        self.new_window(ui.ctx(), session);
        if widget::reset_window(ui.ctx(), &mut self.reset_open, &format!("The effect {}", self.file), &mut []) {
            if let Some(sd) = session.sd.as_ref() {
                self.reset(sd);
            }
        }
    }

    /// The layers of the effect, as buttons, and the cards of the open layer.
    fn layers(&mut self, ui: &mut egui::Ui) {
        let Some(effect) = self.effect.as_mut() else { return };
        let count = effect.layer_count();
        if count == 0 {
            ui.label(widget::hint("This effect has no layer."));
            return;
        }
        self.layer = self.layer.min(count - 1);
        widget::card(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let labels: Vec<String> = (0..count)
                .map(|layer| {
                    let name = effect.emitter_name(layer);
                    if name.is_empty() { format!("Layer {}", layer + 1) } else { format!("{}  {}", layer + 1, name) }
                })
                .collect();
            ui.horizontal(|ui| {
                ui.label("Layer").on_hover_text("An effect is made of layers. Each layer makes its own particles: choose one to change it.");
                let width = (ui.available_width() - 20.0).clamp(160.0, 420.0);
                let combo = egui::ComboBox::from_id_salt("effect_layer").width(width).selected_text(labels[self.layer].as_str()).show_ui(ui, |ui| {
                    for (layer, label) in labels.iter().enumerate() {
                        ui.selectable_value(&mut self.layer, layer, label);
                    }
                });
                let places: Vec<usize> = (0..count).collect();
                sango_ui::focus::combo_arrows(ui, &combo.response, &mut self.layer, &places);
            });
        });
        let layer = self.layer;
        // The particles of the layer, then the particles that these ones make: they have their own look.
        let mut groups: Vec<(usize, String)> = Vec::new();
        if let Some(group) = effect.group_of(layer) {
            groups.push((group, "Particles".to_string()));
            for child in effect.child_groups(group) {
                groups.push((child, format!("Child particles: {}", effect.group_name(child))));
            }
        }
        let salt = format!("effect_cards_{}_{layer}", self.file);
        widget::card_columns(ui, &salt, 380.0, 560.0, 2 + groups.len(), |ui, number| match number {
            0 => emission_card(ui, effect, layer),
            1 => shape_card(ui, effect, layer),
            _ => {
                let (group, title) = &groups[number - 2];
                particles_card(ui, effect, *group, title);
            }
        });
    }

    /// The pictures that the particles are drawn with.
    fn pictures(&mut self, ui: &mut egui::Ui) {
        let Some(effect) = self.effect.as_mut() else { return };
        if effect.layer_count() == 0 {
            return;
        }
        if pictures_card(ui, effect, &mut self.textures, &mut self.status) {
            for texture in self.textures.drain(..).flatten() {
                self.retired.keep(texture);
            }
        }
    }
}

/// The pictures of the effect: each one is shown and can be exported as a PNG file, or replaced by a PNG file of the same size.
/// Gives true when a picture changed.
fn pictures_card(ui: &mut egui::Ui, effect: &mut Effect, textures: &mut Vec<Option<egui::TextureHandle>>, status: &mut Option<(bool, String)>) -> bool {
    let mut changed = false;
    textures.resize(effect.pictures().len(), None);
    widget::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(widget::title("Pictures of the particles"));
            widget::help(ui, "Export a picture as a PNG file, change it, and import it back: it must keep its size.");
        });
        if effect.pictures().is_empty() {
            ui.label(widget::hint("This effect has no picture."));
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for place in 0..effect.pictures().len() {
                let picture = effect.pictures()[place].clone();
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(if picture.name.is_empty() { format!("Picture {}", place + 1) } else { picture.name.clone() }).strong());
                    ui.label(widget::hint(&format!("{} x {}", picture.width, picture.height)));
                    if textures[place].is_none() {
                        if let Some(rgba) = effect.picture_rgba(place) {
                            textures[place] = Some(sango_ui::textures::load(ui.ctx(), format!("effect_picture_{place}"), egui::ColorImage::from_rgba_unmultiplied([picture.width, picture.height], &rgba), egui::TextureOptions::NEAREST));
                        }
                    }
                    let size = egui::vec2(112.0, 84.0);
                    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    // A dark chequer behind the picture shows the transparent parts.
                    ui.painter().rect_filled(rect, 6.0, egui::Color32::from_gray(70));
                    if let Some(texture) = &textures[place] {
                        let scale = (size.x / picture.width as f32).min(size.y / picture.height as f32);
                        let shown = egui::Rect::from_center_size(rect.center(), egui::vec2(picture.width as f32 * scale, picture.height as f32 * scale));
                        ui.painter().image(texture.id(), shown, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                    }
                    ui.horizontal(|ui| {
                        if widget::button(ui, "Export") {
                            *status = export_picture(effect, place, &picture.name);
                        }
                        if widget::button(ui, "Import") {
                            let result = import_picture(effect, place);
                            if matches!(result, Some((true, _))) {
                                changed = true;
                            }
                            if result.is_some() {
                                *status = result;
                            }
                        }
                    });
                });
            }
        });
    });
    changed
}

/// Writes a picture as a PNG file, in a place that the user chooses.
fn export_picture(effect: &Effect, place: usize, name: &str) -> Option<(bool, String)> {
    let picture = &effect.pictures()[place];
    let file_name = if name.is_empty() { format!("picture_{}.png", place + 1) } else { format!("{name}.png") };
    let path = rfd::FileDialog::new().set_title("Export the picture").set_file_name(file_name).add_filter("PNG picture", &["png"]).save_file()?;
    let result = effect.picture_rgba(place).ok_or_else(|| "The picture cannot be read.".to_string()).and_then(|rgba| image::save_buffer(&path, &rgba, picture.width as u32, picture.height as u32, image::ColorType::Rgba8).map_err(|e| format!("{}: {e}", path.display())));
    Some(match result {
        Ok(()) => (true, format!("Exported {}.", path.display())),
        Err(message) => (false, message),
    })
}

/// Replaces a picture by a PNG file that the user chooses. The file must have the size of the picture.
fn import_picture(effect: &mut Effect, place: usize) -> Option<(bool, String)> {
    let path = rfd::FileDialog::new().set_title("Import a picture").add_filter("PNG picture", &["png"]).pick_file()?;
    let picture = effect.pictures()[place].clone();
    let result = image::open(&path).map_err(|e| format!("{}: {e}", path.display())).and_then(|image| {
        let image = image.to_rgba8();
        if (image.width() as usize, image.height() as usize) != (picture.width, picture.height) {
            return Err(format!("The picture has {} x {} pixels: it must have {} x {}.", image.width(), image.height(), picture.width, picture.height));
        }
        effect.set_picture_rgba(place, image.as_raw())
    });
    Some(match result {
        Ok(()) => (true, format!("Imported {}. Save to keep it.", path.display())),
        Err(message) => (false, message),
    })
}

fn emission_card(ui: &mut egui::Ui, effect: &mut Effect, layer: usize) {
    let mut emission = effect.emission(layer);
    let before = emission.clone();
    widget::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(widget::title("Emission"));
        egui::Grid::new(("effect_emission", layer)).num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            ui.label("Particles at each emission");
            number(ui, &mut emission.ratio, 0.05, 0.0, 10_000.0);
            ui.end_row();
            ui.label("Random part of the number");
            number(ui, &mut emission.ratio_random, 0.05, 0.0, 10_000.0);
            ui.end_row();
            ui.label("Frames between two emissions");
            widget::spin(ui, &mut emission.interval, 1.0, 10_000.0);
            ui.end_row();
            ui.label("Random part of the interval");
            number(ui, &mut emission.interval_random, 0.05, 0.0, 10_000.0);
            ui.end_row();
            ui.label("First frame");
            widget::spin(ui, &mut emission.start, 0.0, 100_000.0);
            ui.end_row();
            ui.label("Never stops");
            ui.checkbox(&mut emission.infinite, "").on_hover_text("The layer makes particles as long as the effect lives.");
            ui.end_row();
            ui.add_enabled_ui(!emission.infinite, |ui| ui.label("Frames of work"));
            ui.add_enabled_ui(!emission.infinite, |ui| widget::spin(ui, &mut emission.span, 0.0, 100_000.0));
            ui.end_row();
        });
    });
    if emission != before {
        effect.set_emission(layer, &emission);
    }
}

fn shape_card(ui: &mut egui::Ui, effect: &mut Effect, layer: usize) {
    let Some(kind) = effect.form_kind(layer) else { return };
    let fields = effect.form_values(layer);
    let mut changes = Vec::new();
    widget::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(widget::title(&format!("Shape: {}", kind.name().to_lowercase()))).on_hover_text("The area where the particles appear.");
        if fields.is_empty() {
            ui.label(widget::hint("A point has no number to change."));
            return;
        }
        egui::Grid::new(("effect_shape", layer)).num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            for (field, values) in &fields {
                let mut values = *values;
                ui.label(field.name).on_hover_text(field.help);
                let changed = match field.kind {
                    FieldKind::Number => number(ui, &mut values[0], 0.01, 0.0, 1.0),
                    FieldKind::Angle => {
                        let mut degrees = values[0].to_degrees();
                        let changed = ui.add(egui::DragValue::new(&mut degrees).speed(1.0).range(0.0..=360.0).clamp_existing_to_range(false).suffix("°")).changed();
                        values[0] = degrees.to_radians();
                        changed
                    }
                    FieldKind::Vec2 | FieldKind::Vec3 => {
                        let count = if field.kind == FieldKind::Vec2 { 2 } else { 3 };
                        let mut changed = false;
                        ui.horizontal(|ui| {
                            for (axis, part) in ["X", "Y", "Z"].iter().zip(values.iter_mut()).take(count) {
                                ui.label(widget::hint(axis));
                                changed |= ui.add(egui::DragValue::new(part).speed(0.05)).changed();
                            }
                        });
                        changed
                    }
                    FieldKind::Switch => {
                        let mut on = values[0] != 0.0;
                        let changed = ui.checkbox(&mut on, "").changed();
                        values[0] = f32::from(u8::from(on));
                        changed
                    }
                };
                if changed {
                    changes.push((*field, values));
                }
                ui.end_row();
            }
        });
    });
    for (field, values) in changes {
        effect.set_form_value(layer, &field, values);
    }
}

fn color_row(ui: &mut egui::Ui, label: &str, value: &mut [f32; 3]) {
    ui.label(label);
    ui.horizontal(|ui| {
        // The picker rounds the colour when it draws: the value changes only when the user changes it.
        let mut shown = *value;
        if egui::color_picker::color_edit_button_rgb(ui, &mut shown).changed() {
            *value = shown;
        }
        for part in value.iter_mut() {
            ui.add(egui::DragValue::new(part).speed(0.01).range(0.0..=8.0).clamp_existing_to_range(false)).on_hover_text("Red, green and blue from 0 to 1 (more than 1 is brighter).");
        }
    });
}

fn particles_card(ui: &mut egui::Ui, effect: &mut Effect, group: usize, title: &str) {
    let mut color_curve = effect.color(group);
    let mut alpha_curve = effect.alpha(group);
    let mut size = effect.size(group);
    let mut life = effect.life(group);
    let mut capacity = effect.capacity(group);
    let one_life = effect.life_is_one_number(group);
    let mut mixed = effect.material_colors(group);
    let m0 = mixed.clone();
    let (c0, a0, s0, l0, k0) = (color_curve.clone(), alpha_curve.clone(), size.clone(), life, capacity);
    widget::card(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(widget::title(title));
            widget::help(ui, "The bar shows the colour and the transparency of a particle, from its birth (left) to its end (right).");
        });
        life_strip(ui, color_curve.as_ref(), alpha_curve.as_ref());
        egui::Grid::new(("effect_particles", group)).num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
            if let Some(curve) = color_curve.as_mut() {
                if curve.fixed {
                    color_row(ui, "Colour", &mut curve.middle);
                    curve.start = curve.middle;
                    curve.end = curve.middle;
                    ui.end_row();
                } else {
                    color_row(ui, "Colour at the birth", &mut curve.start);
                    ui.end_row();
                    color_row(ui, "Colour in the middle", &mut curve.middle);
                    ui.end_row();
                    color_row(ui, "Colour at the end", &mut curve.end);
                    ui.end_row();
                    ui.label("Middle colour from");
                    ui.horizontal(|ui| {
                        number(ui, &mut curve.in_time, 0.01, 0.0, 1.0);
                        ui.label(widget::hint("to"));
                        number(ui, &mut curve.out_time, 0.01, 0.0, 1.0);
                        widget::help(ui, "Parts of the life of the particle, from 0 to 1.");
                    });
                    ui.end_row();
                }
            } else {
                ui.label("Colour");
                ui.label(widget::hint("A curve of the file"));
                ui.end_row();
            }
            for (place, (_, value)) in mixed.iter_mut().enumerate() {
                let label = if place == 0 { "Picture colour".to_string() } else { format!("Picture colour {}", place + 1) };
                color_row(ui, &label, value);
                ui.end_row();
            }
            if let Some(curve) = alpha_curve.as_mut() {
                if curve.fixed {
                    ui.label("Opacity");
                    number(ui, &mut curve.peak, 0.01, 0.0, 1.0);
                    curve.start = curve.peak;
                    curve.end = curve.peak;
                    ui.end_row();
                } else {
                    ui.label("Opacity at the birth");
                    number(ui, &mut curve.start, 0.01, 0.0, 1.0);
                    ui.end_row();
                    ui.label("Opacity at the peak");
                    number(ui, &mut curve.peak, 0.01, 0.0, 1.0);
                    ui.end_row();
                    ui.label("Opacity at the end");
                    number(ui, &mut curve.end, 0.01, 0.0, 1.0);
                    ui.end_row();
                    ui.label("Peak from");
                    ui.horizontal(|ui| {
                        number(ui, &mut curve.in_time, 0.01, 0.0, 1.0);
                        ui.label(widget::hint("to"));
                        number(ui, &mut curve.out_time, 0.01, 0.0, 1.0);
                    });
                    ui.end_row();
                }
            }
            if let Some(curve) = size.as_mut() {
                let fixed = curve.fixed;
                let labels: &[&str] = if fixed { &["Size"] } else { &["Size at the birth", "Size in the middle", "Size at the end"] };
                for (place, label) in labels.iter().enumerate() {
                    let value = match (fixed, place) {
                        (true, _) | (false, 1) => &mut curve.middle,
                        (false, 0) => &mut curve.start,
                        _ => &mut curve.end,
                    };
                    ui.label(*label);
                    ui.horizontal(|ui| {
                        for (axis, part) in ["X", "Y", "Z"].iter().zip(value.iter_mut()) {
                            ui.label(widget::hint(axis));
                            ui.add(egui::DragValue::new(part).speed(0.05));
                        }
                    });
                    ui.end_row();
                }
                if fixed {
                    curve.start = curve.middle;
                    curve.end = curve.middle;
                }
            }
            if let Some((shortest, longest)) = life.as_mut() {
                ui.label("Life of a particle");
                ui.horizontal(|ui| {
                    if one_life {
                        number(ui, longest, 0.5, 0.0, 100_000.0);
                        *shortest = *longest;
                    } else {
                        number(ui, shortest, 0.5, 0.0, 100_000.0);
                        ui.label(widget::hint("to"));
                        number(ui, longest, 0.5, 0.0, 100_000.0);
                    }
                    ui.label(widget::hint("frames"));
                });
                ui.end_row();
            }
            if let Some(count) = capacity.as_mut() {
                ui.label("Most particles at once");
                widget::spin(ui, count, 1.0, 100_000.0);
                ui.end_row();
            }
        });
    });
    if color_curve != c0 {
        if let Some(curve) = &color_curve {
            effect.set_color(group, curve);
        }
    }
    if alpha_curve != a0 {
        if let Some(curve) = &alpha_curve {
            effect.set_alpha(group, curve);
        }
    }
    if size != s0 {
        if let Some(curve) = &size {
            effect.set_size(group, curve);
        }
    }
    if life != l0 {
        if let Some((shortest, longest)) = life {
            effect.set_life(group, shortest, longest);
        }
    }
    if capacity != k0 {
        if let Some(count) = capacity {
            effect.set_capacity(group, count);
        }
    }
    for (&(colour, value), &(_, old)) in mixed.iter().zip(&m0) {
        if value != old {
            effect.set_material_color(group, colour, value);
        }
    }
}

impl Module for EffectPage {
    fn save_changes(&mut self, _ctx: &egui::Context, session: &mut Session) {
        if let Some(sd) = session.sd.as_ref() {
            self.save(sd);
        }
    }

    fn unsaved(&self) -> bool {
        self.dirty()
    }

    fn title(&self) -> &str {
        "Effect"
    }

    fn icon(&self) -> &str {
        "💫"
    }

    fn ui(&mut self, ui: &mut egui::Ui, session: &mut Session) {
        self.retired.tick(ui.ctx());
        ui.heading("Effect");
        let Some(dump) = session.dump.as_ref() else {
            widget::missing_card(ui, session.missing().unwrap_or("Choose the dump of the game on the Home page."));
            return;
        };
        let root = dump.root().to_path_buf();
        if self.root.as_deref() != Some(root.as_path()) {
            self.root = Some(root);
            self.open(dump);
        }
        if let Some(message) = &self.error {
            ui.label(egui::RichText::new(message).color(color::ROSE));
            return;
        }
        if self.effect.is_none() && self.status.is_none() {
            self.load(session.sd.as_ref());
        }
        self.tool_bar(ui, session);
        ui.add_space(8.0);
        let room = ui.available_size();
        if room.x >= TWO_COLUMNS {
            // The preview stays in sight at the left, while the settings scroll at the right.
            let left = (room.x * 0.36).clamp(340.0, PREVIEW_SIDE as f32 + 22.0).floor();
            let height = room.y.min(ui.ctx().screen_rect().height());
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(egui::vec2(left, height), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                    ui.set_width(left);
                    egui::ScrollArea::vertical().id_salt("effect_view_side").auto_shrink([false, false]).show(ui, |ui| {
                        self.preview_card(ui);
                        self.pictures(ui);
                    });
                });
                ui.vertical(|ui| {
                    egui::ScrollArea::vertical().id_salt("effect_page").auto_shrink([false, false]).show(ui, |ui| self.layers(ui));
                });
            });
        } else {
            egui::ScrollArea::vertical().id_salt("effect_page").auto_shrink([false, false]).show(ui, |ui| {
                self.preview_card(ui);
                self.pictures(ui);
                self.layers(ui);
            });
        }
        // Ctrl+Z, Ctrl+Y and the buttons on the open effect. A drag is one step: nothing while the mouse button is down.
        if !ui.input(|i| i.pointer.any_down()) && self.history.track(ui, self.file as u64, &mut self.effect) {
            let count = self.effect.as_ref().map_or(0, |effect| effect.layer_count());
            self.layer = self.layer.min(count.saturating_sub(1));
            self.forget_textures();
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    /// With the dump: a new effect is a file after the ones of the archive. The page lists it, and the next one comes after it.
    #[test]
    fn a_new_effect_is_a_file_after_the_ones_of_the_game() {
        let Ok(root) = std::env::var("SANGO_DUMP") else { return };
        let folder = std::env::temp_dir().join(format!("sango_effect_new_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let sd = SdCard::open_with(&folder.to_string_lossy(), Some(folder.join("work"))).unwrap();
        let session = Session { dump: Some(Dump::open(&root).unwrap()), sd: Some(sd.clone()), focus_page: true, ..Session::default() };
        let mut page = EffectPage::default();
        page.open(session.dump.as_ref().unwrap());
        let count = page.garc.as_ref().unwrap().file_count();
        assert_eq!(page.next_new_effect(), count);
        let source = page.garc.as_ref().unwrap().first_file_decompressed(1).unwrap();
        sd.write(&path(count), &sango_core::lz::compress_lz11(&source)).unwrap();
        page.read_new_files(&session);
        assert_eq!(page.extra, vec![(count, format!("New effect {count}"))]);
        assert_eq!(page.next_new_effect(), count + 1);
        // The file is an effect like the others.
        page.file = count;
        page.load(Some(&sd));
        assert!(page.effect.is_some(), "{:?}", page.status);
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// With the dump: the page opens an effect, a change is saved on the SD card, read back, and reset.
    #[test]
    fn an_effect_is_edited_saved_and_reset() {
        let Ok(root) = std::env::var("SANGO_DUMP") else { return };
        let folder = std::env::temp_dir().join(format!("sango_effect_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let sd = SdCard::open_with(&folder.to_string_lossy(), Some(folder.join("work"))).unwrap();
        let mut session = Session { dump: Some(Dump::open(&root).unwrap()), sd: Some(sd), focus_page: true, ..Session::default() };
        let mut page = EffectPage::default();
        let ctx = egui::Context::default();
        for _ in 0..3 {
            let _ = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| page.ui(ui, &mut session));
            });
        }
        assert!(page.effect.as_ref().is_some_and(|e| e.layer_count() > 0), "the effect is open");
        let moved: Vec<usize> = page.effect.as_ref().unwrap().bytes().iter().zip(&page.baseline).enumerate().filter(|(_, (a, b))| a != b).map(|(at, _)| at).collect();
        assert!(moved.is_empty(), "the page changed the file by itself at {moved:x?}");
        let mut emission = page.effect.as_ref().unwrap().emission(0);
        emission.ratio += 2.0;
        page.effect.as_mut().unwrap().set_emission(0, &emission);
        assert!(page.dirty());
        // Ctrl+Z and Ctrl+Y on the change.
        for (input, undone) in [(Default::default(), false), (sango_ui::history::test_keys(egui::Key::Z), true), (sango_ui::history::test_keys(egui::Key::Y), false)] {
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| page.ui(ui, &mut session));
            });
            assert_eq!(!page.dirty(), undone);
        }
        page.save(session.sd.as_ref().unwrap());
        assert!(!page.dirty());
        assert!(session.sd.as_ref().unwrap().read("effect/index.bin").is_some(), "the list of the files is written");
        page.effect = None;
        page.status = None;
        page.load(session.sd.as_ref());
        assert_eq!(page.effect.as_ref().unwrap().emission(0), emission);
        page.reset(session.sd.as_ref().unwrap());
        assert!(!page.dirty());
        assert_ne!(page.effect.as_ref().unwrap().emission(0), emission);
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// With the dump of the game: a screen effect opens on the view of the top screen, the keys change the view, and the
    /// file does not change.
    #[test]
    fn a_screen_effect_opens_on_the_top_screen() {
        let Ok(root) = std::env::var("SANGO_DUMP") else { return };
        let mut session = Session { dump: Some(Dump::open(&root).unwrap()), focus_page: true, ..Session::default() };
        let mut page = EffectPage::default();
        let ctx = egui::Context::default();
        let mut frame = |page: &mut EffectPage, keys: &[egui::Key]| {
            let events = keys.iter().map(|&key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }).collect();
            let _ = ctx.run(egui::RawInput { events, ..Default::default() }, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    page.ui(ui, &mut session);
                    // The app moves the keys between the widgets after the page.
                    widget::update_navigation(ui);
                });
            });
        };
        frame(&mut page, &[]);
        for (file, mode) in [(464, SCREEN), (0, FREE)] {
            page.file = file;
            page.effect = None;
            page.load(None);
            frame(&mut page, &[]);
            frame(&mut page, &[]);
            assert_eq!(page.view.mode, mode, "the effect {file}");
            assert!(page.view.texture.is_some() && !page.dirty());
        }
        // The arrows go down to the tabs of the view, and left to the view of the top screen.
        let mut changed = false;
        for _ in 0..30 {
            frame(&mut page, &[egui::Key::ArrowLeft]);
            frame(&mut page, &[]);
            if page.view.mode == SCREEN {
                changed = true;
                break;
            }
            frame(&mut page, &[egui::Key::ArrowDown]);
            frame(&mut page, &[]);
        }
        assert!(changed && !page.dirty(), "the view is chosen with the keys");
    }

    /// With the dump of the game: the page shows an effect with child particles and material colours, and does not change
    /// the file by itself. Only the keyboard is used to reach a number of the cards.
    #[test]
    fn the_cards_of_the_child_particles_do_not_change_the_file() {
        let Ok(root) = std::env::var("SANGO_DUMP") else { return };
        let mut session = Session { dump: Some(Dump::open(&root).unwrap()), focus_page: true, ..Session::default() };
        let mut page = EffectPage::default();
        let ctx = egui::Context::default();
        let mut frame = |page: &mut EffectPage, input: egui::RawInput| {
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| page.ui(ui, &mut session));
                });
            });
        };
        frame(&mut page, Default::default());
        // The thunder 337 makes child particles, and its materials have colours.
        page.file = 337;
        page.effect = None;
        page.load(None);
        let effect = page.effect.as_ref().expect("the effect is open");
        assert!((0..effect.layer_count()).any(|layer| !effect.child_groups(effect.group_of(layer).unwrap()).is_empty()));
        for layer in 0..effect.layer_count() {
            page.layer = layer;
            for _ in 0..3 {
                frame(&mut page, Default::default());
            }
            // The Tab key goes through the controls of the page.
            for _ in 0..60 {
                let tab = egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
                frame(&mut page, egui::RawInput { events: vec![tab], ..Default::default() });
            }
            assert!(!page.dirty(), "the page changed the file by itself (layer {layer})");
        }
    }
}

/// Writes bytes in a file that the user chooses. Gives what happened, or `None` when the user closed the window.
fn export_bytes(title: &str, name: &str, filter: (&str, &[&str]), bytes: &[u8]) -> Option<(bool, String)> {
    let path = rfd::FileDialog::new().set_title(title).set_file_name(name).add_filter(filter.0, filter.1).save_file()?;
    Some(match std::fs::write(&path, bytes) {
        Ok(()) => (true, format!("Exported to {}.", path.display())),
        Err(e) => (false, format!("{}: {e}", path.display())),
    })
}

/// Reads a file that the user chooses (decompressed when it is compressed like the files of the game).
fn import_bytes(title: &str, filter: (&str, &[&str])) -> Option<Result<Vec<u8>, String>> {
    let path = rfd::FileDialog::new().set_title(title).add_filter(filter.0, filter.1).pick_file()?;
    Some(std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display())).map(|b| if sango_core::lz::is_compressed(&b) { sango_core::lz::decompress(&b).unwrap_or(b) } else { b }))
}
