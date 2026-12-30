//! The pictures on the big screens of the city: the people of this game, photographed in the
//! lobby and shown again as tall as a house.
//!
//! Each picture is 160 x 240 shades of grey, one for every light point of a screen.
//! `tools/screens.py` makes them, ledwall.glsl gives them colour, movement and broken modules.
//! They are part of the program, so that no screen is ever empty.
use super::*;

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glTexImage3D(k: u32, l: i32, f: i32, w: i32, h: i32, d: i32, b: i32, format: u32, ty: u32, data: *const u8);
}
/// Texture unit and texture name of the pictures.
pub(super) const UNIT: u32 = slots::LEDWALL.unit;
const PICTURES: u32 = slots::LEDWALL.name;
/// Light points of a screen next to each other, and above each other.
const POINTS: (usize, usize) = (160, 240);
const FILE: &[u8] = include_bytes!("../assets/screens.bin");

pub(super) unsafe fn load() {
    const ARRAY: u32 = 0x8c1a;
    let (w, h) = POINTS;
    glActiveTexture(33984 + UNIT);
    glBindTexture(ARRAY, PICTURES);
    glTexImage3D(ARRAY, 0, 0x8040, w as i32, h as i32, (FILE.len() / (w * h)) as i32, 0, 6409, 5121, FILE.as_ptr());
    for (key, value) in [(10241, 9729), (10240, 9729), (10242, 33071), (10243, 33071)] {
        glTexParameteri(ARRAY, key, value);
    }
    glActiveTexture(33984);
    assert_eq!(glGetError(), 0, "the pictures for the screens failed to load");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_screen_has_a_picture_with_light_and_dark_in_it() {
        let size = POINTS.0 * POINTS.1;
        assert_eq!(FILE.len(), size * 8, "ledwall.glsl knows eight pictures");
        for (i, picture) in FILE.chunks_exact(size).enumerate() {
            let bright = picture.iter().filter(|x| **x > 150).count() * 100 / size;
            let dark = picture.iter().filter(|x| **x < 40).count() * 100 / size;
            assert!((4..60).contains(&bright), "picture {i}: {bright} % of it is bright");
            assert!((20..90).contains(&dark), "picture {i}: {dark} % of it is dark");
        }
    }
}
