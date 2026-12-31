//! Offline asset formats produced by tools/pack_assets.py.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::thread::JoinHandle;

fn root() -> PathBuf {
    if let Some(path) = std::env::var_os("NULL_ASSETS") {
        return path.into();
    }
    if let Ok(path) = std::env::current_exe() {
        let local = path.with_file_name("assets").join("packed");
        if local.is_dir() {
            return local;
        }
    }
    // A build that is handed to others must not carry the folder it was made in.
    #[cfg(windows)]
    return PathBuf::from("assets/packed");
    #[cfg(not(windows))]
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/packed")
}
type Fetched = Mutex<BTreeMap<String, JoinHandle<std::io::Result<Vec<u8>>>>>;
/// Files that are on their way, see [`early`].
static FETCHED: Fetched = Mutex::new(BTreeMap::new());
/// Begin to read these files, each on a thread of its own, while the start is busy with
/// something else. Whoever asks for one of them later gets it from here, once.
pub fn early(names: impl Iterator<Item = String>) {
    let mut all = FETCHED.lock().unwrap();
    for name in names {
        let path = root().join(&name);
        // Without a thread it is simply read when it is needed.
        if let Ok(reader) = std::thread::Builder::new().spawn(move || std::fs::read(path)) {
            all.insert(name, reader);
        }
    }
}
/// Everybody has what they wanted. Forget what nobody asked for.
pub fn enough() {
    FETCHED.lock().unwrap().clear();
}
fn fetch(name: &str) -> std::io::Result<Vec<u8>> {
    let reader = FETCHED.lock().unwrap().remove(name);
    reader.and_then(|r| r.join().ok()).unwrap_or_else(|| std::fs::read(root().join(name)))
}
pub fn read(name: &str) -> Vec<u8> {
    let path = root().join(name);
    fetch(name).unwrap_or_else(|err| {
        panic!(
            "{}: {err}. Run ./get-assets.sh or use --procedural",
            path.display()
        )
    })
}
/// All files with furniture and litter: the first one, and those of clutter::EXTRAS that
/// this copy of the game has.
pub fn furniture() -> Vec<(String, Vec<u8>)> {
    let there = extras().filter_map(|name| fetch(&name).ok().map(|bytes| (name, bytes)));
    std::iter::once(("clutter.ncl".to_string(), read("clutter.ncl"))).chain(there).collect()
}
fn extras() -> impl Iterator<Item = String> {
    crate::clutter::EXTRAS.iter().map(|name| format!("extra-{name}.ncl"))
}
/// The names of all files [`furniture`] reads.
pub fn furnishing() -> impl Iterator<Item = String> {
    std::iter::once("clutter.ncl".to_string()).chain(extras())
}
/// Are the big packed files there? They are too large for git, so a fresh copy of the
/// project comes without them and starts in its plain look, as with --procedural.
pub fn complete() -> bool {
    ["clips.nac", "null.nac", "clutter.ncl", "relief.ndh", "concrete_panels.nmt"]
        .iter()
        .all(|name| root().join(name).is_file())
}
/// Is this file there? Asked without reading it.
pub fn has(name: &str) -> bool {
    root().join(name).is_file()
}
/// Is there a model of this name in a file with furniture? Reads only the list at its start.
pub fn lists(file: &str, item: &str) -> bool {
    use std::io::Read;
    let Ok(data) = std::fs::File::open(root().join(file)) else { return false };
    let mut head = Vec::new();
    // 16 bytes, then at most 256 entries of 56 bytes that begin with a name.
    data.take(16 + 256 * 56).read_to_end(&mut head).is_ok()
        && head.get(16..).is_some_and(|list| list.chunks(56).any(|e| e.starts_with(item.as_bytes()) && e.get(item.len()) == Some(&0)))
}
/// Like [`read`], for files the game can do without.
pub fn find(name: &str) -> Option<Vec<u8>> {
    fetch(name).ok()
}
fn word(data: &[u8], offset: usize) -> Result<usize, &'static str> {
    let bytes = data.get(offset..offset + 4).ok_or("short header")?;
    Ok(u32::from_le_bytes(bytes.try_into().unwrap()) as usize)
}
pub struct Material<'a> {
    pub size: i32,
    pub layers: [&'a [u8]; 2],
}
pub fn material(data: &[u8]) -> Result<Material<'_>, &'static str> {
    if !data.starts_with(b"NMT1") {
        return Err("invalid material version");
    }
    let size = word(data, 4)?;
    if !size.is_power_of_two() || size > 4096 || data.len() != 8 + size * size * 8 {
        return Err("invalid material dimensions or payload");
    }
    let (a, b) = data[8..].split_at(size * size * 4);
    Ok(Material {
        size: size as i32,
        layers: [a, b],
    })
}
/// How deep the joints and dents of the interior materials are, one byte per texel
/// and one layer per material. 255 is the surface. Returns the size and the layers.
pub fn relief(data: &[u8]) -> Result<(usize, Vec<&[u8]>), &'static str> {
    if !data.starts_with(b"NDH1") {
        return Err("invalid relief version");
    }
    let (size, count) = (word(data, 4)?, word(data, 8)?);
    if !size.is_power_of_two() || size > 1024 || count > 64 || data.len() != 12 + size * size * count {
        return Err("invalid relief dimensions or payload");
    }
    Ok((size, data[12..].chunks(size * size).collect()))
}
/// The furniture and litter of tools/pack_clutter.py, all in one file.
pub struct Clutter<'a> {
    /// Name, lowest and highest corner, and the shape of every item. A vertex is
    /// position, normal, place on the picture, and number of the picture.
    pub items: Vec<Item<'a>>,
    /// Pictures of 1024 and of 512 pixels, as DXT5 with all mip levels.
    pub large: Pictures<'a>,
    pub small: Pictures<'a>,
}
pub struct Item<'a> {
    pub name: &'a str,
    pub low: [f32; 3],
    pub high: [f32; 3],
    pub vertices: Vec<[f32; 9]>,
    pub indices: Vec<u32>,
}
/// Colour and finish of a number of layers, layer after layer.
#[derive(Clone, Copy)]
pub struct Pictures<'a> {
    pub size: usize,
    pub levels: usize,
    pub count: usize,
    pub colour: &'a [u8],
    pub finish: &'a [u8],
}
impl<'a> Pictures<'a> {
    /// Bytes of one layer with all its levels.
    fn bytes(size: usize) -> usize {
        (0..=size.ilog2()).map(|i| (size >> i).div_ceil(4).pow(2) * 16).sum()
    }
    fn cut(data: &'a [u8], from: &mut usize, size: usize, count: usize) -> Result<Self, &'static str> {
        let all = Self::bytes(size) * count;
        let part = data.get(*from..*from + all * 2).ok_or("clutter pictures are cut off")?;
        *from += all * 2;
        let (colour, finish) = part.split_at(all);
        Ok(Self { size, levels: size.ilog2() as usize + 1, count, colour, finish })
    }
}
pub fn clutter(data: &[u8]) -> Result<Clutter<'_>, &'static str> {
    if !data.starts_with(b"NCL1") {
        return Err("invalid clutter version");
    }
    let (large, small, count) = (word(data, 4)?, word(data, 8)?, word(data, 12)?);
    if large > 99 || small > 256 || count > 256 {
        return Err("invalid clutter dimensions");
    }
    let number = |at: usize| word(data, at).map(|w| f32::from_bits(w as u32));
    let mut at = 16;
    let mut items = Vec::with_capacity(count);
    let mut sizes = Vec::with_capacity(count);
    for _ in 0..count {
        let name = data.get(at..at + 24).ok_or("clutter names are cut off")?;
        let name = std::str::from_utf8(name).map_err(|_| "invalid clutter name")?.trim_end_matches('\0');
        let mut corner = [[0f32; 3]; 2];
        for (k, x) in corner.iter_mut().flatten().enumerate() {
            *x = number(at + 24 + k * 4)?;
        }
        sizes.push((word(data, at + 48)?, word(data, at + 52)?));
        let [low, high] = corner;
        items.push(Item { name, low, high, vertices: Vec::new(), indices: Vec::new() });
        at += 56;
    }
    for (item, (nv, ni)) in items.iter_mut().zip(sizes) {
        if nv == 0 || nv > 100_000 || ni == 0 || ni > 600_000 || ni % 3 != 0 {
            return Err("invalid clutter shape");
        }
        let shape = data.get(at..at + nv * 36 + ni * 4).ok_or("clutter shapes are cut off")?;
        let (vertices, indices) = shape.split_at(nv * 36);
        for bytes in vertices.chunks_exact(36) {
            let v: [f32; 9] = std::array::from_fn(|k| f32::from_le_bytes(bytes[k * 4..k * 4 + 4].try_into().unwrap()));
            let layer = v[8] as usize;
            if !v.iter().all(|x| x.is_finite()) || !(layer < large || (100..100 + small).contains(&layer)) {
                return Err("invalid clutter vertex");
            }
            if (0..3).any(|k| v[k] < item.low[k] - 1e-3 || v[k] > item.high[k] + 1e-3) {
                return Err("clutter sticks out of its own size");
            }
            item.vertices.push(v);
        }
        for bytes in indices.chunks_exact(4) {
            let i = word(bytes, 0)?;
            if i >= nv {
                return Err("clutter index outside its shape");
            }
            item.indices.push(i as u32);
        }
        at += nv * 36 + ni * 4;
    }
    let large = Pictures::cut(data, &mut at, 1024, large)?;
    let small = Pictures::cut(data, &mut at, 512, small)?;
    if at != data.len() {
        return Err("clutter has leftovers");
    }
    Ok(Clutter { items, large, small })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_truncated_and_oversized_materials() {
        for invalid in [
            &b"NMT1"[..],
            b"NMT1\x00\x20\0\0",
            b"NMT1\x01\0\0\0xxx",
            b"NMT2",
        ] {
            assert!(material(invalid).is_err());
        }
        let m = material(b"NMT1\x01\0\0\0abcd1234").unwrap();
        assert_eq!(m.layers, [b"abcd", b"1234"]);
    }
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn clutter_matches_what_the_level_expects() {
        let files = furniture();
        assert!(clutter(&files[0].1[..files[0].1.len() - 1]).is_err());
        assert!(clutter(&files[0].1[..200]).is_err());
        let all: Vec<Item> = files.iter().flat_map(|(name, bytes)| clutter(bytes).expect(name).items).collect();
        if files.len() == 1 + crate::clutter::EXTRAS.len() {
            assert_eq!(all.len(), crate::clutter::Piece::ALL.len(), "a model without a line in the table, or twice");
        }
        for piece in crate::clutter::Piece::ALL {
            let found = all.iter().find(|i| i.name == piece.name());
            // A copy of the game may lack the newer files. Then boxes stand in their places.
            let Some(i) = found else { continue };
            // The level only knows sizes. They have to be true, up to a centimetre.
            let size = piece.size();
            for (k, side) in [size.0, size.1, size.2].into_iter().enumerate() {
                let real = i.high[k] - i.low[k];
                assert!((side - real).abs() < 0.021, "{} is {real} m, not {side} m", i.name);
            }
        }
    }
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn installed_materials_are_complete() {
        for name in [
            "asphalt_02",
            "concrete_panels",
            "blue_metal_plate",
            "portable_generator",
            "barrel_03",
            "brown_leather",
        ] {
            let bytes = read(&format!("{name}.nmt"));
            let m = material(&bytes).unwrap();
            assert_eq!(m.size, 2048);
            assert!(m.layers[0].chunks_exact(4).any(|p| p[3] > 0));
        }
    }
}

pub struct Mesh {
    pub vertices: Vec<[f32; 8]>,
    pub indices: Vec<u32>,
}
pub fn mesh(data: &[u8]) -> Result<Mesh, &'static str> {
    if !data.starts_with(b"NMS1") {
        return Err("invalid mesh version");
    }
    let nv = word(data, 4)?;
    let ni = word(data, 8)?;
    if nv == 0
        || nv > 1_000_000
        || ni == 0
        || ni > 6_000_000
        || ni % 3 != 0
        || data.len() != 12 + nv * 32 + ni * 4
    {
        return Err("invalid mesh dimensions");
    }
    let (v, i) = data[12..].split_at(nv * 32);
    let mut vertices = Vec::with_capacity(nv);
    for bytes in v.chunks_exact(32) {
        let vertex: [f32; 8] = std::array::from_fn(|j| {
            f32::from_le_bytes(bytes[j * 4..j * 4 + 4].try_into().unwrap())
        });
        if !vertex.iter().all(|f| f.is_finite()) {
            return Err("nonfinite vertex");
        }
        vertices.push(vertex);
    }
    let mut indices = Vec::with_capacity(ni);
    for index in i.chunks_exact(4) {
        let j = word(index, 0)?;
        if j >= nv {
            return Err("index outside mesh");
        }
        indices.push(j as u32);
    }
    Ok(Mesh { vertices, indices })
}

#[test]
#[cfg_attr(not(packed), ignore = "needs assets/packed")]
fn mesh_bounds_and_corruption() {
    for kind in crate::Prop::ALL {
        let mut bytes = read(&format!("{}.nms", kind.name()));
        let data = mesh(&bytes).unwrap();
        let h = kind.half();
        assert!(data
            .vertices
            .iter()
            .all(|v| v[0].abs() <= h.0 && v[1] >= -0.001 && v[1] <= 2. * h.1 && v[2].abs() <= h.2));
        assert!(mesh(&bytes[..bytes.len() - 1]).is_err());
        bytes[12..16].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(mesh(&bytes).is_err());
        bytes[12..16].fill(0);
        let end = bytes.len();
        bytes[end - 4..].fill(255);
        assert!(mesh(&bytes).is_err());
    }
}
