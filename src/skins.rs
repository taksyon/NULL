//! Photographed skins of floors and walls, and the dirt that lies on them.
//!
//! Two files come out of `tools/pack_surfaces.py`. `skins.nsk` holds nine materials, sharp
//! enough for a nose at the wall. `soil.nsl` holds twelve masks: trodden dirt, drops, runs of
//! water, chips, greasy hands. A mask only knows where dirt lies first. How much of it there
//! is, hall.frag decides from the place: more below a pipe, less where nobody walks.
//!
//! A copy of the game without these files starts as well. Then the older photographs stand
//! in, bricks are drawn by formula, and noise takes the place of the masks.
use super::assets;

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glTexImage3D(k: u32, l: i32, f: i32, w: i32, h: i32, d: i32, b: i32, format: u32, ty: u32, data: *const u8);
    fn glCompressedTexImage3D(k: u32, l: i32, f: u32, w: i32, h: i32, d: i32, b: i32, bytes: i32, data: *const u8);
    fn glGenerateMipmap(k: u32);
}
use super::{glBindTexture, glGetError, glTexParameteri, slots};

const ARRAY: u32 = 0x8c1a;
/// Texture units.
pub const SKINS: u32 = slots::SKINS.unit;
pub const BUMPS: u32 = SKINS + 1;
pub const SOILS: u32 = SKINS + 2;
/// How many materials there are. hall.frag knows them by their place.
pub const COUNT: usize = 9;
/// Who stands in for them in a copy without `skins.nsk`: file, and metres per repeat. Nobody
/// does it for the last one, the bricks. The shader has a formula for those.
const OLDER: [(&str, f32); COUNT - 1] = [
    ("concrete_wall_008", 2.7),
    ("painted_plaster_wall", 2.4),
    ("concrete_wall_008", 2.7),
    ("metal_plate_02", 2.0),
    ("dirty_carpet", 0.9),
    ("painted_plaster_wall", 2.4),
    ("metal_plate_02", 2.0),
    ("smoked_walnut_veneer", 1.2),
];

fn word(data: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize)
}
/// What is in `skins.nsk`.
struct Skins<'a> {
    size: usize,
    levels: usize,
    /// Metres per repeat, and how much of the stored contrast is real. Zero if it is missing.
    coats: [[f32; 2]; COUNT],
    colour: Vec<&'a [u8]>,
    normal: Vec<&'a [u8]>,
}
fn skins(data: &[u8]) -> Option<Skins<'_>> {
    let (size, levels, count) = (word(data, 4)?, word(data, 8)?, word(data, 12)?);
    // The first files had no bricks.
    let known = (OLDER.len()..=COUNT).contains(&count);
    if !data.starts_with(b"NSK1") || !size.is_power_of_two() || size > 4096 || levels != size.ilog2() as usize + 1 || !known {
        return None;
    }
    let number = |i: usize| Some(f32::from_bits(word(data, 16 + i * 4)? as u32));
    let mut coats = [[0.; 2]; COUNT];
    for (i, c) in coats.iter_mut().take(count).enumerate() {
        *c = [number(i * 2)?, number(i * 2 + 1)?];
        if c.iter().any(|x| !(0.001..100.).contains(x)) {
            return None;
        }
    }
    let one = chain(size, levels);
    let all = data.get(16 + count * 8..).filter(|d| d.len() == one * count * 2)?;
    let mut parts = all.chunks_exact(one);
    let colour = parts.by_ref().take(count).collect();
    Some(Skins { size, levels, coats, colour, normal: parts.collect() })
}
/// Bytes of one picture with all its smaller copies, 16 for every block of 4 x 4.
fn chain(size: usize, levels: usize) -> usize {
    (0..levels).map(|i| (size >> i).div_ceil(4).pow(2) * 16).sum()
}
/// Size, number of layers and pixels of `soil.nsl`.
fn soil(data: &[u8]) -> Option<(usize, usize, &[u8])> {
    let (size, layers) = (word(data, 4)?, word(data, 8)?);
    let fits = data.starts_with(b"NSL1") && size.is_power_of_two() && size <= 4096 && layers == 3;
    let pixels = data.get(12..)?;
    (fits && pixels.len() == size * size * layers * 4).then_some((size, layers, pixels))
}

unsafe fn bind(unit: u32) {
    glActiveTexture(33984 + unit);
    glBindTexture(ARRAY, slots::SKINS.name + unit - SKINS);
}
unsafe fn finish(made: bool, slant: i32) {
    if made {
        glGenerateMipmap(ARRAY);
    }
    glTexParameteri(ARRAY, 10241, 9987); // trilinear
    glTexParameteri(ARRAY, 10240, 9729);
    glTexParameteri(ARRAY, 0x84fe, slant); // how sharp a floor stays that is seen from the side
}
/// Hands block-compressed pictures to the graphics card, which wants level by level what
/// the file has layer by layer.
unsafe fn compressed(unit: u32, format: u32, size: usize, levels: usize, layers: &[&[u8]]) {
    bind(unit);
    let mut from = 0;
    for level in 0..levels {
        let side = size >> level;
        let bytes = side.div_ceil(4).pow(2) * 16;
        let mut out = Vec::with_capacity(bytes * layers.len());
        for l in layers {
            out.extend_from_slice(&l[from..from + bytes]);
        }
        let (side, count) = (side as i32, layers.len() as i32);
        glCompressedTexImage3D(ARRAY, level as i32, format, side, side, count, 0, out.len() as i32, out.as_ptr());
        from += bytes;
    }
    finish(false, 8);
}
unsafe fn plain(unit: u32, size: usize, layers: usize, pixels: &[u8]) {
    bind(unit);
    glTexImage3D(ARRAY, 0, 0x8058, size as i32, size as i32, layers as i32, 0, 6408, 5121, pixels.as_ptr());
    // Stains have soft outlines anyway, and a floor asks for up to seven of them per pixel.
    finish(true, if unit == SOILS { 2 } else { 8 });
}

/// The older photographs in the new form: every channel compared with its average, as
/// `spread` in tools/pack_surfaces.py does it.
fn older() -> ([[f32; 2]; COUNT], usize, Vec<u8>, Vec<u8>) {
    const GAIN: f32 = 4.;
    let (mut size, mut colour, mut normal) = (0, Vec::new(), Vec::new());
    let mut coats = [[0.; 2]; COUNT];
    for (c, (name, metres)) in coats.iter_mut().zip(OLDER) {
        let bytes = assets::read(&format!("{name}.nmt"));
        let m = assets::material(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        size = m.size as usize;
        let mean = |layer: usize, k: usize| {
            let sum: u64 = m.layers[layer].iter().skip(k).step_by(4).map(|v| *v as u64).sum();
            (sum as f32 / (size * size) as f32).max(12.)
        };
        let tables = [0, 1, 2].map(|k| {
            let middle = mean(0, k);
            std::array::from_fn::<u8, 256, _>(|v| {
                let x = GAIN * (v as f32 / middle - 1.);
                (255. * (0.5 + 0.5 * x / (1. + x.abs()))) as u8
            })
        });
        let dull = mean(1, 2);
        for (c, f) in m.layers[0].chunks_exact(4).zip(m.layers[1].chunks_exact(4)) {
            let gloss = (127.5 + 1.5 * (f[2] as f32 - dull)).clamp(0., 255.) as u8;
            colour.extend([tables[0][c[0] as usize], tables[1][c[1] as usize], tables[2][c[2] as usize], gloss]);
            normal.extend([f[0], f[1], 0, 0]);
        }
        *c = [metres, 1. / GAIN];
    }
    (coats, size, colour, normal)
}
/// Smooth noise that repeats, `a` times as coarse as the picture across and `b` down.
fn noise(x: f32, y: f32, a: u32, b: u32) -> f32 {
    let (x, y) = (x * a as f32, y * b as f32);
    let at = |i: u32, j: u32| {
        let mut z = ((i % a) + (j % b) * 1021 + a * 7919).wrapping_mul(0x9e37_79b1);
        z = (z ^ (z >> 16)).wrapping_mul(0x85eb_ca6b);
        (z ^ (z >> 13)) as f32 / u32::MAX as f32
    };
    let mix = |p: f32, q: f32, v: f32| p + (q - p) * v * v * (3. - 2. * v);
    let (i, j) = (x as u32, y as u32);
    mix(mix(at(i, j), at(i + 1, j), x.fract()), mix(at(i, j + 1), at(i + 1, j + 1), x.fract()), y.fract())
}
/// Masks out of noise: `size` pixels square, sorted by rank like the photographed ones.
fn invented(size: usize) -> Vec<u8> {
    // Coarseness of three layers of noise across and down, and how much each counts.
    const KINDS: [[(u32, u32, f32); 3]; 12] = [
        // Trodden, spatter, blotches, clouds.
        [(6, 6, 0.4), (30, 30, 0.3), (110, 110, 0.4)],
        [(5, 5, 0.3), (40, 40, 0.8), (90, 90, 0.3)],
        [(5, 5, 0.6), (17, 17, 0.5), (60, 60, 0.2)],
        [(3, 3, 0.7), (9, 9, 0.4), (60, 60, 0.2)],
        // Runs, chips, hands, scratches.
        [(40, 2, 0.8), (90, 3, 0.4), (17, 5, 0.3)],
        [(9, 9, 0.6), (40, 30, 0.6), (110, 60, 0.3)],
        [(14, 14, 0.7), (40, 40, 0.4), (90, 90, 0.2)],
        [(3, 60, 0.6), (50, 4, 0.6), (90, 90, 0.1)],
        // Flakes, hair, wiped, debris.
        [(5, 5, 0.7), (19, 19, 0.4), (70, 70, 0.2)],
        [(4, 5, 0.6), (13, 11, 0.3), (47, 47, 0.1)],
        [(12, 40, 0.7), (40, 9, 0.6), (90, 90, 0.2)],
        [(30, 30, 0.7), (60, 60, 0.5), (110, 110, 0.3)],
    ];
    let mut out = vec![0; size * size * 12];
    for (k, layers) in KINDS.iter().enumerate() {
        let value = |i: usize| {
            let (x, y) = ((i % size) as f32 / size as f32, (i / size) as f32 / size as f32);
            let n = layers.iter().map(|&(a, b, w)| noise(x, y, a, b) * w).sum::<f32>();
            // Hair cracks run where noise passes through its middle, like a line on a map.
            if k == 9 { -(n - 0.5).abs() } else { n }
        };
        let values: Vec<f32> = (0..size * size).map(value).collect();
        let mut order: Vec<usize> = (0..values.len()).collect();
        order.sort_by(|a, b| values[*a].total_cmp(&values[*b]));
        for (rank, i) in order.into_iter().enumerate() {
            let share = rank as f32 / values.len() as f32;
            // Lines and drops are rare, the rest covers everything sooner or later.
            let from = match k {
                5 | 7 | 11 => 0.8,
                9 => 0.93,
                _ => 0.,
            };
            let v = ((share - from) / (1. - from)).max(0.);
            out[(k / 4 * size * size + i) * 4 + k % 4] = (v * 255.) as u8;
        }
    }
    out
}

/// Fills the three texture units. Returns for every material how many metres it covers before
/// it repeats, and how much of the stored contrast is real.
pub unsafe fn load(imported: bool) -> [[f32; 2]; COUNT] {
    let file = if imported { assets::find("skins.nsk") } else { None };
    let coats = if let Some(s) = file.as_deref().and_then(skins) {
        compressed(SKINS, 0x83f3, s.size, s.levels, &s.colour);
        compressed(BUMPS, 0x8dbd, s.size, s.levels, &s.normal);
        s.coats
    } else if imported {
        let (coats, size, colour, normal) = older();
        plain(SKINS, size, OLDER.len(), &colour);
        plain(BUMPS, size, OLDER.len(), &normal);
        coats
    } else {
        plain(SKINS, 4, COUNT, &[128, 128, 128, 128].repeat(16 * COUNT));
        plain(BUMPS, 4, COUNT, &[128, 128, 0, 0].repeat(16 * COUNT));
        std::array::from_fn(|i| if i < OLDER.len() { [1., 1.] } else { [0., 0.] })
    };
    let file = if imported { assets::find("soil.nsl") } else { None };
    if let Some((size, layers, pixels)) = file.as_deref().and_then(soil) {
        plain(SOILS, size, layers, pixels);
    } else {
        plain(SOILS, 256, 3, &invented(256));
    }
    glActiveTexture(33984);
    assert_eq!(glGetError(), 0, "the skins of walls and floors failed to upload");
    coats
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_file_of_skins_is_refused_and_the_game_starts_with_the_older_ones() {
        assert!(skins(b"NSK1").is_none());
        assert!(soil(b"NSL1\x04\0\0\0\x03\0\0\0").is_none());
        let packed = |count: usize| {
            let mut file = b"NSK1".to_vec();
            for n in [4u32, 3, count as u32] {
                file.extend(n.to_le_bytes());
            }
            file.extend(0.5f32.to_le_bytes().repeat(count * 2));
            file.extend(vec![7; chain(4, 3) * count * 2]);
            file
        };
        let mut file = packed(COUNT);
        assert!(skins(&file).is_some_and(|s| s.colour.len() == COUNT && s.normal.len() == COUNT));
        file.pop();
        assert!(skins(&file).is_none(), "one byte is missing");
        assert!(skins(&packed(COUNT + 1)).is_none(), "nobody knows what the tenth one is");
        // The first files had no bricks. The shader sees that by the zero and draws them itself.
        let first = packed(COUNT - 1);
        assert!(skins(&first).is_some_and(|s| s.normal.len() == COUNT - 1 && s.coats[COUNT - 1] == [0., 0.]));
    }
    #[test]
    fn asking_an_invented_mask_for_a_fifth_of_the_wall_gives_a_fifth_of_the_wall() {
        let size = 64;
        let masks = invented(size);
        for k in [0, 2, 3, 6, 8] {
            let layer = &masks[k / 4 * size * size * 4..][..size * size * 4];
            let over = layer.iter().skip(k % 4).step_by(4).filter(|v| **v > 204).count();
            let share = over as f32 / (size * size) as f32;
            assert!((share - 0.2).abs() < 0.02, "mask {k} covers {share}");
        }
    }
    #[test]
    fn the_packed_skins_and_the_dirt_on_them_can_be_read() {
        // Both are optional, see above.
        if let Some(file) = assets::find("skins.nsk") {
            let s = skins(&file).expect("skins.nsk is damaged");
            assert!(s.size >= 1024 && s.coats.iter().take(OLDER.len()).all(|c| c[0] > 0.3 && c[0] < 6.));
        }
        if let Some(file) = assets::find("soil.nsl") {
            assert!(soil(&file).is_some(), "soil.nsl is damaged");
        }
    }
}
