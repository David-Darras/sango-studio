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

//! Draws the icon of a status condition in the style of the icons of the game (PARALYSIS, FROZEN, BURNED...): a bar of 50 × 10 pixels with a
//! dark border, a coloured cap at each end, and a word of 8 rows in pale letters with a dark shadow. One colour gives all the others.

use std::collections::HashSet;

pub const WIDTH: usize = 50;
pub const HEIGHT: usize = 10;
/// The most letters: the word is 5 pixels for each letter, and the bar has 40 pixels for it.
pub const MAX_LETTERS: usize = 8;
/// The width of a letter and the space that it takes.
const GLYPH_WIDTH: i32 = 4;
const ADVANCE: i32 = 5;
/// The first column of the word, and its first row.
const TEXT_LEFT: i32 = 5;
const TEXT_TOP: i32 = 1;

/// The letters, 4 × 7 pixels each: one text for each row, a `#` is a pixel.
const FONT: [&str; 26] = [
    ".##. #..# #..# #### #..# #..# #..#",
    "###. #..# #..# ###. #..# #..# ###.",
    ".### #... #... #... #... #... .###",
    "###. #..# #..# #..# #..# #..# ###.",
    "#### #... #... ###. #... #... ####",
    "#### #... #... ###. #... #... #...",
    ".### #... #... #.## #..# #..# .###",
    "#..# #..# #..# #### #..# #..# #..#",
    "#### .##. .##. .##. .##. .##. ####",
    "..## ...# ...# ...# #..# #..# .##.",
    "#..# #.#. ##.. ##.. #.#. #..# #..#",
    "#... #... #... #... #... #... ####",
    "#..# #### #### #..# #..# #..# #..#",
    "#..# ##.# ##.# #.## #.## #..# #..#",
    ".##. #..# #..# #..# #..# #..# .##.",
    "###. #..# #..# ###. #... #... #...",
    ".##. #..# #..# #..# #.## #..# .###",
    "###. #..# #..# ###. #.#. #..# #..#",
    ".### #... #... .##. ...# ...# ###.",
    "#### .##. .##. .##. .##. .##. .##.",
    "#..# #..# #..# #..# #..# #..# .##.",
    "#..# #..# #..# #..# #..# .##. .##.",
    "#..# #..# #..# #..# #### #### #..#",
    "#..# #..# .##. .##. .##. #..# #..#",
    "#..# #..# .##. .##. .##. .##. .##.",
    "#### ...# ..#. .#.. #... #... ####",
];

/// The letters of a text that the icon can show: A to Z in capitals, at most [`MAX_LETTERS`]. Other characters are left out.
pub fn letters(text: &str) -> String {
    text.chars().filter(|c| c.is_ascii_alphabetic()).map(|c| c.to_ascii_uppercase()).take(MAX_LETTERS).collect()
}

/// The colour `base` made lighter (`t` > 0, toward white) or darker (`t` < 0, toward black).
fn shade(base: [u8; 3], t: f32) -> [u8; 4] {
    let target = if t >= 0.0 { 255.0 } else { 0.0 };
    let t = t.abs();
    let at = |i: usize| (f32::from(base[i]) + (target - f32::from(base[i])) * t).round().clamp(0.0, 255.0) as u8;
    [at(0), at(1), at(2), 255]
}

fn put(pixels: &mut [u8], x: i32, y: i32, colour: [u8; 4]) {
    if (0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y) {
        let at = (y as usize * WIDTH + x as usize) * 4;
        pixels[at..at + 4].copy_from_slice(&colour);
    }
}

/// The bar without the word: the border, the two caps and the dark line after each cap.
fn draw_bar(pixels: &mut [u8], base: [u8; 3]) {
    let border = shade(base, -0.65);
    let line = shade(base, -0.5);
    let corner = shade(base, -0.4);
    let mid = shade(base, -0.2);
    let bright = shade(base, 0.0);
    let soft = shade(base, -0.07);
    for y in 0..HEIGHT as i32 {
        for x in 0..WIDTH as i32 {
            let edge = y == 0 || y == HEIGHT as i32 - 1 || x == 0 || x == WIDTH as i32 - 1;
            let colour = if edge {
                let mut border = border;
                // The four corners are half clear.
                if (x == 0 || x == WIDTH as i32 - 1) && (y == 0 || y == HEIGHT as i32 - 1) {
                    border[3] = 0x99;
                }
                border
            } else {
                // The caps: the first 3 columns and the last 3 columns (mirrored), then the dark line.
                let from_end = WIDTH as i32 - 1 - x;
                let column = x.min(from_end);
                let is_corner = y == 1 || y == HEIGHT as i32 - 2;
                match column {
                    1 if is_corner => corner,
                    1 => mid,
                    2 if is_corner => mid,
                    2 => bright,
                    3 if is_corner => mid,
                    3 => soft,
                    4 => line,
                    _ => bright,
                }
            };
            put(pixels, x, y, colour);
        }
    }
}

/// The word: pale letters with a dark shadow to the right and to the bottom.
fn draw_text(pixels: &mut [u8], text: &str, base: [u8; 3]) {
    let glyphs: Vec<Vec<&str>> = text.bytes().map(|letter| FONT[usize::from(letter - b'A')].split(' ').collect()).collect();
    if glyphs.is_empty() {
        return;
    }
    // A short word has wider letters and more space: the word fills the 40 pixels of the bar, as in the game.
    let advance = (40 / glyphs.len() as i32).clamp(ADVANCE, 7);
    let glyph_width = advance - 1;
    let width = (glyphs.len() as i32 - 1) * advance + glyph_width;
    let start_x = TEXT_LEFT + (40 - width) / 2;
    let mut mask: HashSet<(i32, i32)> = HashSet::new();
    for (index, glyph) in glyphs.iter().enumerate() {
        for (gy, row) in glyph.iter().enumerate() {
            let bits = row.as_bytes();
            for x in 0..glyph_width {
                // The letter is stretched to its width.
                if bits[(x * GLYPH_WIDTH / glyph_width) as usize] == b'#' {
                    mask.insert((start_x + index as i32 * advance + x, TEXT_TOP + gy as i32));
                }
            }
        }
    }
    let shadow = shade(base, -0.55);
    let letter = shade(base, 0.72);
    for &(x, y) in &mask {
        for (dx, dy) in [(1, 1), (0, 1), (1, 0)] {
            if !mask.contains(&(x + dx, y + dy)) {
                put(pixels, x + dx, y + dy, shadow);
            }
        }
    }
    for &(x, y) in &mask {
        put(pixels, x, y, letter);
    }
}

/// The RGBA pixels of an icon: `text` (see [`letters`]) on a bar of the colour `base`.
pub fn make_icon(text: &str, base: [u8; 3]) -> Vec<u8> {
    let mut pixels = vec![0u8; WIDTH * HEIGHT * 4];
    draw_bar(&mut pixels, base);
    draw_text(&mut pixels, &letters(text), base);
    pixels
}

/// The colour of the caps of an icon of the game: the one that the page uses to draw again.
pub fn colour_of(rgba: &[u8]) -> Option<[i32; 3]> {
    if rgba.len() != WIDTH * HEIGHT * 4 {
        return None;
    }
    let start = (HEIGHT / 2 * WIDTH + 2) * 4;
    Some([i32::from(rgba[start]), i32::from(rgba[start + 1]), i32::from(rgba[start + 2])])
}

#[cfg(test)]
mod test {
    use super::*;

    fn pixel(pixels: &[u8], x: usize, y: usize) -> [u8; 4] {
        let at = (y * WIDTH + x) * 4;
        [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]]
    }

    #[test]
    fn the_text_keeps_the_letters_only() {
        assert_eq!(letters("b-u r n!"), "BURN");
        assert_eq!(letters("abcdefghijk"), "ABCDEFGH");
    }

    #[test]
    fn the_bar_has_the_colour_in_its_caps_and_a_dark_border() {
        let pixels = make_icon("", [200, 20, 60]);
        assert_eq!(pixels.len(), WIDTH * HEIGHT * 4);
        assert_eq!(pixel(&pixels, 0, 0)[3], 0x99, "the corner is half clear");
        assert_eq!(pixel(&pixels, 2, 5)[..3], [200, 20, 60]);
        assert_eq!(colour_of(&pixels), Some([200, 20, 60]));
        assert!(pixel(&pixels, 10, 0)[0] < 100, "the border is dark");
    }

    #[test]
    fn the_word_is_drawn_in_pale_letters() {
        let pixels = make_icon("BLEEDING", [170, 10, 60]);
        let pale = (0..WIDTH).filter(|&x| pixel(&pixels, x, 1)[1] > 120).count();
        assert!(pale >= 8, "{pale} pale pixels in the first row of the letters");
    }
}
