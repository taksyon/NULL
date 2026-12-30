//! Hair that grows out of a head: which colour the scalp has below every strand.
//!
//! The hair of a scanned person is a scalp with sheets of paper on it that carry pictures of
//! strands. Both were photographed apart from each other, and nowhere do they have quite the
//! same colour. Where a sheet ends, one would see the cut: a grey head looks as if somebody had
//! glued strips of wool to it. So every corner of a sheet learns while the game starts what lies
//! below it, and actor.frag lets the strands end in that colour.
use super::*;
use std::collections::HashMap;

/// The fourth number of a corner's colour says how much the hair is missing there, from 0 to
/// this. Everything below 38 still counts as photographed (actor.frag).
pub(super) const BARE: u8 = 30;
/// Hair that hangs farther from the scalp than this, in metres, has no root here.
const REACH: f32 = 0.05;
/// The copy of the picture that is asked: one of its blocks is as wide as a finger.
const LEVEL: usize = 3;

/// The average colour of a block of 4 x 4 pixels, as the graphics card would unpack it (BC3).
fn unpacked(block: &[u8]) -> [f32; 3] {
    let end = |i: usize| {
        let c = u16::from_le_bytes([block[i], block[i + 1]]);
        [(c >> 11) as f32 / 31., (c >> 5 & 63) as f32 / 63., (c & 31) as f32 / 31.]
    };
    let (a, b) = (end(8), end(10));
    let picks = u32::from_le_bytes([block[12], block[13], block[14], block[15]]);
    // How much of the second colour each of the four choices has.
    let share = (0..16).map(|i| [0., 1., 1. / 3., 2. / 3.][(picks >> (i * 2) & 3) as usize]).sum::<f32>() / 16.;
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * share)
}

/// The colour of the picture around a place, from 0 to 1.
fn photographed(a: &Avatar, uv: [f32; 2]) -> [f32; 3] {
    let level = LEVEL.min(a.mips.saturating_sub(1));
    let before: usize = (0..level).map(|l| level_bytes(a.size, l)).sum();
    let blocks = |size: i32| ((size >> level).max(1) as usize).div_ceil(4);
    let (w, h) = (blocks(a.size.0), blocks(a.size.1));
    let pick = |at: f32, n: usize| ((at * n as f32).max(0.) as usize).min(n - 1);
    let first = before + (pick(uv[1], h) * w + pick(uv[0], w)) * 16;
    a.images[0].get(first..first + 16).map_or([1.; 3], unpacked)
}

/// Write the colour of the scalp into every corner of the sheets of hair.
pub(super) fn grow(a: &mut Avatar) {
    let border = a.size.1 as f32 / a.size.0 as f32;
    let at = |v: &Vertex| V(v.position[0], v.position[1], v.position[2]);
    // Two centimetres wide, so whatever is nearest lies in a cell close by.
    const CELL: f32 = 0.02;
    let cell = |p: V| [p.0, p.1, p.2].map(|x| (x / CELL).floor() as i32);
    let mut scalp: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
    for (i, v) in a.vertices.iter().enumerate() {
        if v.uv[0] > border && v.uv[0] <= border * 2. {
            scalp.entry(cell(at(v))).or_default().push(i as u32);
        }
    }
    let below = |p: V| {
        let home = cell(p);
        let far = (REACH / CELL).ceil() as i32;
        let mut best = (REACH, None);
        for step in 0..=far {
            // Ring by ring, and no farther than needed.
            if best.1.is_some() && best.0 < (step - 1) as f32 * CELL {
                break;
            }
            for x in -step..=step {
                for y in -step..=step {
                    for z in -step..=step {
                        if x.abs().max(y.abs()).max(z.abs()) != step {
                            continue;
                        }
                        for &i in scalp.get(&[home[0] + x, home[1] + y, home[2] + z]).into_iter().flatten() {
                            let d = (at(&a.vertices[i as usize]) - p).len();
                            if d < best.0 {
                                best = (d, Some(i));
                            }
                        }
                    }
                }
            }
        }
        let uv = a.vertices[best.1? as usize].uv;
        // Lashes grow from the edge of a lid and stay dark.
        let (x, y) = (uv[0] / border - 1., uv[1]);
        let lid = (0.33..0.67).contains(&x) && (0.22..0.32).contains(&y);
        (!lid).then(|| photographed(a, uv))
    };
    let mut known: HashMap<[u32; 3], [u8; 3]> = HashMap::new();
    let roots: Vec<(usize, [u8; 3])> = (0..a.vertices.len())
        .filter(|&i| a.vertices[i].uv[0] > border * 2.)
        .map(|i| {
            let v = &a.vertices[i];
            let color = *known.entry(v.position.map(f32::to_bits)).or_insert_with(|| {
                // What hangs free keeps its own colour up to the ends.
                below(at(v)).unwrap_or_else(|| photographed(a, v.uv)).map(|c| (c * 250.) as u8)
            });
            (i, color)
        })
        .collect();
    for (i, [r, g, b]) in roots {
        a.vertices[i].tint[..3].copy_from_slice(&[r, g, b]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_of_the_picture_unpacks_to_its_average() {
        // Red and blue, half of the pixels each.
        let mut block = [0u8; 16];
        block[8..10].copy_from_slice(&(31u16 << 11).to_le_bytes());
        block[10..12].copy_from_slice(&31u16.to_le_bytes());
        block[12..16].copy_from_slice(&0x5555_0000u32.to_le_bytes());
        let c = unpacked(&block);
        assert!((c[0] - 0.5).abs() < 0.01 && c[1] == 0. && (c[2] - 0.5).abs() < 0.01, "{c:?}");
    }
    #[test]
    fn hair_knows_the_colour_of_the_scalp_below_it() {
        let Some(bytes) = assets::find("voss.nac") else { return };
        let mut a = Avatar::read(&bytes).unwrap();
        a.fray();
        grow(&mut a);
        let beyond = 2. * a.size.1 as f32 / a.size.0 as f32;
        let hair: Vec<_> = a.vertices.iter().filter(|v| v.uv[0] > beyond).collect();
        assert!(hair.len() > 100);
        for v in &hair {
            assert!(v.tint[3] <= BARE && v.tint[..3].iter().any(|&c| c < 245), "{:?}", v.tint);
        }
        assert!(hair.iter().any(|v| v.tint[3] == BARE) && hair.iter().any(|v| v.tint[3] == 0));
        // Everything else is photographed as it is.
        assert!(a.vertices.iter().filter(|v| v.uv[0] <= beyond).all(|v| v.tint == [255, 255, 255, 0]));
    }
}
