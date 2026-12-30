//! The guards as they really look: photographed uniforms with modelled armour, all in one file.
//!
//! tools/pack_guards.py makes security.nac. Everybody in it shares two pictures of 8192 by
//! 4096 pixels, so six kinds of guards cost hardly more than one. A copy of the game that
//! lacks the file still starts: then the guards wear the plain plates of armor.rs.
use super::*;

/// The name in the file for everybody who can be in it.
pub(super) const NAMES: [(&str, Look); 6] = [
    ("guard", Look::Guard),
    ("enforcer", Look::Enforcer),
    ("marksman", Look::Marksman),
    ("warden", Look::Warden),
    ("hunter", Look::Hunter),
    ("protector", Look::Protector),
];

/// Passed to actor.frag in place of the border between body and head: these pictures are
/// laid out differently.
pub(super) const CLOTHES: f32 = 2.;

/// What the fourth number of a corner's colour says about status lights (actor.frag).
pub(super) const LAMP: u8 = 115;
/// The same for the glass of a flashlight.
const TORCH: u8 = 100;

/// A status light on somebody's gear: the bone that carries it, where it is on the unposed
/// body, the way it faces, and its colour.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lamp {
    pub bone: usize,
    pub at: V,
    pub out: V,
    pub color: u32,
}

/// Whose clothes have a file of their own. From this one they only get what they wear on top,
/// and the hood that belongs to it replaces their head.
pub(super) fn on_top(look: Look) -> bool {
    look == Look::Protector
}

/// What a model has besides a mesh and two pictures.
pub(super) struct Kit {
    pub lamps: Vec<Lamp>,
    /// The flashlight on the shoulder. torch.rs decides whether it is on.
    pub torch: Option<Lamp>,
    pub mesh: thin::Levels,
    /// A second mesh with the two common pictures, for whoever wears the gear on top.
    pub gear: Option<(u32, [u32; 2], thin::Levels)>,
    /// A telephone on the right hand, for whoever may own one.
    pub phone: Option<(u32, i32)>,
    /// The lamp on the chest of a technician.
    pub worklight: Option<(u32, i32)>,
}

/// The status lights in a mesh.
pub(super) fn lamps(a: &Avatar) -> Vec<Lamp> {
    shining(a, LAMP)
}
/// The flashlight in a mesh.
pub(super) fn torch(a: &Avatar) -> Option<Lamp> {
    shining(a, TORCH).pop()
}
/// Find lamps of one kind. Triangles of one lamp lie close together. Large ones count more,
/// and as a lamp has no back, the sum of all of them points the way it shines.
fn shining(a: &Avatar, kind: u8) -> Vec<Lamp> {
    let mut found: Vec<(Lamp, f32)> = Vec::new();
    for t in a.indices.chunks_exact(3) {
        let [p, q, r] = std::array::from_fn(|k| &a.vertices[t[k] as usize]);
        if p.tint[3] != kind {
            continue;
        }
        let at = |v: &Vertex| V(v.position[0], v.position[1], v.position[2]);
        let (mid, face) = ((at(p) + at(q) + at(r)) * (1. / 3.), cross(at(q) - at(p), at(r) - at(p)));
        let (bone, area) = (p.joints[0] as usize, face.len());
        let color = u32::from_be_bytes([0, p.tint[0], p.tint[1], p.tint[2]]);
        match found.iter_mut().find(|(l, all)| l.bone == bone && (l.at * (1. / all.max(1e-12)) - mid).len() < 0.035) {
            Some((l, all)) => {
                l.at = l.at + mid * area;
                l.out = l.out + face;
                *all += area;
            }
            None => found.push((Lamp { bone, at: mid * area, out: face, color }, area)),
        }
    }
    found.into_iter().filter(|(_, all)| *all > 0.).map(|(l, all)| Lamp { at: l.at * (1. / all), out: (l.out * (1. / all)).unit(), ..l }).collect()
}

/// Everybody in a file, with what `names` calls them. Machines have a file of this kind as
/// well (machines.rs).
pub(super) fn read<'a, T: Copy>(bytes: &'a [u8], names: &[(&str, T)]) -> Result<Vec<(T, Avatar<'a>)>, &'static str> {
    let mut r = Reader(bytes);
    if r.take(4)? != b"NAG2" {
        return Err("not a file of guards");
    }
    let size = (r.count(16_384)? as i32, r.count(16_384)? as i32);
    let (mips, count) = (r.count(14)?, r.count(names.len())?);
    let mut all = Vec::new();
    for _ in 0..count {
        let name = r.take(12)?;
        let look = names.iter().find(|(n, _)| name.starts_with(n.as_bytes())).ok_or("an unknown rank")?.1;
        let (nv, ni) = (r.count(200_000)?, r.count(900_000)?);
        let far = r.count(900_000)?;
        if r.count(100)? != BONES || ni % 3 != 0 || far % 3 != 0 {
            return Err("unexpected bone or index count");
        }
        let [hip, lift] = r.floats()?;
        if !(0.5..2.).contains(&hip) || lift.abs() > 0.2 {
            return Err("implausible proportions");
        }
        let mut bind = [Frame { turn: Quat::NONE, at: O }; BONES];
        let mut offset = [O; BONES];
        for i in 0..BONES {
            bind[i] = r.frame()?;
            let [x, y, z] = r.floats()?;
            offset[i] = V(x, y, z);
        }
        let mut vertices = Vec::with_capacity(nv);
        for _ in 0..nv {
            let [x, y, z, a, b, c, u, v] = r.floats()?;
            let mut four = || Ok::<[u8; 4], &'static str>(r.take(4)?.try_into().unwrap());
            let (joints, weights, tint) = (four()?, four()?, four()?);
            // The bone after the last one carries the weapon.
            if joints.iter().any(|&j| j as usize > WEAPON) || weights.iter().map(|&w| w as u32).sum::<u32>() != 255 {
                return Err("bad skin weights");
            }
            if [x, y, z].iter().any(|p| p.abs() > 4.) {
                return Err("a corner far away from its body");
            }
            vertices.push(Vertex { position: [x, y, z], normal: [a, b, c], uv: [u, v], joints, weights, tint });
        }
        let (indices, coarse) = (r.indices(ni, nv)?, r.indices(far, nv)?);
        all.push((look, Avatar { vertices, indices, coarse, bind, offset, hip, lift, chains: Vec::new(), size, mips, images: [&[]; 2] }));
    }
    let total = (0..mips).map(|l| level_bytes(size, l)).sum();
    let images = [r.take(total)?, r.take(total)?];
    if !r.0.is_empty() {
        return Err("trailing data");
    }
    for (_, a) in &mut all {
        a.images = images;
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn files_of_gear_are_valid_and_damage_is_rejected() {
        let file = assets::read("security.nac");
        let all = read(&file, &NAMES).unwrap();
        for (_, look) in NAMES {
            assert!(all.iter().any(|(l, _)| *l == look), "{look:?} is missing");
        }
        assert!(read(&file[..file.len() - 1], &NAMES).is_err());
        assert!(read(&file[..90], &NAMES).is_err() && read(b"NAG2", &NAMES).is_err() && read(b"", &NAMES).is_err());
        assert!(read(&file, &NAMES[1..]).is_err(), "somebody nobody knows");
        // The first corner of the first person, behind the names, the numbers and the bones.
        let corner = 56 + 60 * BONES;
        let head = &file[..4_000_000];
        for (at, value) in [(0, 0u8), (20, b'x'), (44, 200), (corner + 3, 0x7f), (corner + 32, BONES as u8 + 1), (corner + 36, 1)] {
            let mut b = head.to_vec();
            b[at] = value;
            let why = read(&b, &NAMES).err().unwrap();
            assert!(!why.contains("cut"), "byte {at} was not noticed");
        }
    }

    /// Whether nothing of the mesh is in the way of light that leaves `from`.
    fn free(a: &Avatar, from: V, way: V) -> bool {
        let at = |i: u32| {
            let [x, y, z] = a.vertices[i as usize].position;
            V(x, y, z)
        };
        !a.indices.chunks(3).any(|t| {
            let (p, q, r) = (at(t[0]), at(t[1]), at(t[2]));
            let (e, f) = (q - p, r - p);
            let n = cross(way, f);
            let det = e.dot(n);
            if det.abs() < 1e-12 {
                return false;
            }
            let s = from - p;
            let u = s.dot(n) / det;
            let m = cross(s, e);
            let v = way.dot(m) / det;
            u >= 0. && v >= 0. && u + v <= 1. && f.dot(m) / det > 0.02
        })
    }

    /// Close by the light tells who that is, from wherever one comes.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn every_rank_shows_a_light_to_every_side() {
        let file = assets::read("security.nac");
        for (look, a) in read(&file, &NAMES).unwrap() {
            // Those on arms and weapons swing about, so they do not count.
            let fixed: Vec<Lamp> = lamps(&a).into_iter().filter(|l| l.bone <= Bone::HEAD).collect();
            assert!(!fixed.is_empty(), "{look:?} has no lights");
            for k in 0..12 {
                let (x, z) = (k as f32 * std::f32::consts::TAU / 12.).sin_cos();
                let eye = V(x * 5., 1.62, z * 5.);
                let best = fixed
                    .iter()
                    .filter(|l| free(&a, l.at, (eye - l.at).unit()))
                    .map(|l| beacon::strength(&beacon::Light { at: l.at, out: l.out, color: l.color, on: 1., reach: beacon::Reach::Worn(0.) }, (eye - l.at).unit(), 5.))
                    .fold(0., f32::max);
                assert!(best > 0.08, "{look:?} is dark from {} degrees: {best}", k * 30);
            }
        }
    }
}
