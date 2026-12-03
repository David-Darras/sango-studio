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

//! The two other pictures of a trainer class, made from the picture of the whole body: the upper body, which is the whole body made
//! larger, and its shadow, which is the upper body in black with soft edges. The measures are the ones of the pictures of the game.

use image::{imageops, GrayImage, Luma, Rgba, RgbaImage};

/// How much larger the character is on the picture of the upper body.
const ZOOM: f32 = 2.12;
/// The line of the picture of the upper body where the top of the character goes.
const HEAD_LINE: f32 = 20.0;
/// How soft the edges of the shadow are, in pixels.
const SOFTNESS: f32 = 4.0;

/// The first line of a picture that shows a part of the character.
fn top_of(picture: &RgbaImage) -> Option<u32> {
    picture.enumerate_pixels().find(|(_, _, pixel)| pixel[3] >= 128).map(|(_, y, _)| y)
}

/// The upper body of a picture of the whole body, in a picture of `width` × `height`. `source` can be larger than the picture of the
/// game: the upper body is then made from all its pixels.
pub fn upper_body(source: &RgbaImage, width: u32, height: u32) -> Result<RgbaImage, String> {
    if source.width() == 0 || source.height() == 0 || width == 0 || height == 0 {
        return Err("The picture has no pixel.".into());
    }
    let whole = imageops::resize(source, width, height, imageops::FilterType::Lanczos3);
    let top = top_of(&whole).ok_or("The picture of the whole body is empty.")? as f32;
    // The window of the whole body that fills the new picture, in the pixels of the source.
    let (across, down) = (source.width() as f32 / width as f32, source.height() as f32 / height as f32);
    let half = width as f32 / 2.0;
    let left = (half - half / ZOOM) * across;
    let above = (top - HEAD_LINE / ZOOM) * down;
    let (wide, tall) = ((width as f32 / ZOOM * across).round().max(1.0) as u32, (height as f32 / ZOOM * down).round().max(1.0) as u32);
    // The colours are weighed by the opacity: a clear pixel gives no colour to its neighbours.
    let mut window = RgbaImage::new(wide, tall);
    for (x, y, pixel) in window.enumerate_pixels_mut() {
        let (from_x, from_y) = ((left + x as f32).round(), (above + y as f32).round());
        if from_x >= 0.0 && from_y >= 0.0 && (from_x as u32) < source.width() && (from_y as u32) < source.height() {
            let Rgba([r, g, b, a]) = *source.get_pixel(from_x as u32, from_y as u32);
            let weigh = |v: u8| ((u16::from(v) * u16::from(a) + 127) / 255) as u8;
            *pixel = Rgba([weigh(r), weigh(g), weigh(b), a]);
        }
    }
    let mut upper = imageops::resize(&window, width, height, imageops::FilterType::Lanczos3);
    for pixel in upper.pixels_mut() {
        let Rgba([r, g, b, a]) = *pixel;
        let back = |v: u8| if a == 0 { 0 } else { ((u32::from(v) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8 };
        *pixel = Rgba([back(r), back(g), back(b), a]);
    }
    Ok(upper)
}

/// The shadow of a picture of the upper body: black, with its shape and soft edges.
pub fn shadow(upper: &RgbaImage) -> RgbaImage {
    let shape = GrayImage::from_fn(upper.width(), upper.height(), |x, y| Luma([upper.get_pixel(x, y)[3]]));
    let soft = imageops::blur(&shape, SOFTNESS);
    RgbaImage::from_fn(upper.width(), upper.height(), |x, y| Rgba([0, 0, 0, soft.get_pixel(x, y)[0]]))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn the_upper_body_is_larger_and_starts_near_the_top() {
        // A red column, 40 wide, from the line 100 to the bottom.
        let whole = RgbaImage::from_fn(512, 256, |x, y| if (236..276).contains(&x) && y >= 100 { Rgba([200, 0, 0, 255]) } else { Rgba([0, 0, 0, 0]) });
        let upper = upper_body(&whole, 512, 256).unwrap();
        assert!((18..=22).contains(&top_of(&upper).unwrap()), "{:?}", top_of(&upper));
        let wide = (0..512).filter(|&x| upper.get_pixel(x, 128)[3] >= 128).count();
        assert!((82..=88).contains(&wide), "40 × 2.12: {wide}");
        // The edge keeps its colour: no dark line from the clear pixels.
        let edge = (0..512).find(|&x| upper.get_pixel(x, 128)[3] >= 128).unwrap();
        assert!(upper.get_pixel(edge, 128)[0] > 180);
        let dark = shadow(&upper);
        assert_eq!(dark.get_pixel(256, 128).0, [0, 0, 0, 255]);
        assert!((1..255).contains(&dark.get_pixel(edge - 2, 128)[3]), "a soft edge");
        assert!(upper_body(&RgbaImage::new(512, 256), 512, 256).is_err());
    }
}
