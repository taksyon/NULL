//! The light worked out by bake.rs is kept on the disk, so that only the first start has to
//! wait for it.
//!
//! Two seconds of work on every core come out as fifty megabytes, and they are the same at
//! every start. They lie in the cache folder (`$XDG_CACHE_HOME/null`, usually
//! `~/.cache/null`), in a file whose name is a sum over everything that went into them: every
//! box, corner and lamp of the level, and the program's own source. When any of that changes,
//! the name does, and the light is worked out anew. A file that is damaged, cut off or of
//! another kind is as good as none. Whoever deletes the folder loses two seconds.
//!
//! `NULL_CACHE=off` neither reads nor writes, `NULL_CACHE=check` does the work anyway and
//! stops the program if the file says something else.
use super::bake::parallel;
use super::*;
use std::path::{Path, PathBuf};

/// The source of the whole program as one number, from build.rs. So nobody has to remember to
/// raise a version when a ray is cast differently.
const PROGRAM: &str = env!("NULL_SOURCE");
const MAGIC: &[u8; 8] = b"NULLLGT1";
/// Files of older builds that stay: going back to the last build is quick, too.
const STAY: usize = 3;

/// A sum over bytes, eight at a time. Not made to keep anybody from cheating, only to notice
/// what is different or broken.
#[derive(Clone, Copy)]
pub(super) struct Sum([u64; 4]);
impl Default for Sum {
    fn default() -> Self {
        Self([0x9e37_79b9_7f4a_7c15, 0xc2b2_ae3d_27d4_eb4f, 0x1656_67b1_9e37_79f9, 0x27d4_eb2f_1656_67c5])
    }
}
impl Sum {
    fn step(a: u64, x: u64) -> u64 {
        let m = (a ^ x).wrapping_mul(0x9fb2_1c65_1e98_df25);
        // Multiplying only moves a difference upwards. This brings it back down.
        (m ^ m >> 32).wrapping_mul(0xd6e8_feb8_6659_fd93).rotate_left(29)
    }
    pub fn add(&mut self, x: u64) {
        let [a, b, c, d] = self.0;
        self.0 = [b, c, d, Self::step(a, x).wrapping_add(d)];
    }
    pub fn bytes(&mut self, list: &[u8]) {
        let mut blocks = list.chunks_exact(32);
        for b in &mut blocks {
            for (i, a) in self.0.iter_mut().enumerate() {
                *a = Self::step(*a, u64::from_le_bytes(b[i * 8..i * 8 + 8].try_into().unwrap()));
            }
        }
        for b in blocks.remainder().chunks(8) {
            let mut x = [0; 8];
            x[..b.len()].copy_from_slice(b);
            self.add(u64::from_le_bytes(x));
        }
        self.add(list.len() as u64);
    }
    pub fn v(&mut self, v: V) {
        self.add((v.0.to_bits() as u64) << 32 | v.1.to_bits() as u64);
        self.add(v.2.to_bits() as u64);
    }
    pub fn total(&self) -> u64 {
        let mut all = self.0.iter().fold(0, |a, x| Self::step(a, *x));
        // Every bit of the sum depends on every bit before.
        all ^= all >> 32;
        all = all.wrapping_mul(0xd6e8_feb8_6659_fd93);
        all ^ all >> 32
    }
    /// The sum of something large, worked out on all cores.
    pub fn large(list: &[u8]) -> u64 {
        const PIECE: usize = 1 << 20;
        let parts = parallel(list.len().div_ceil(PIECE), |i| {
            let mut s = Self::default();
            s.bytes(&list[i * PIECE..((i + 1) * PIECE).min(list.len())]);
            s.total()
        });
        let mut s = Self::default();
        parts.into_iter().for_each(|p| s.add(p));
        s.add(list.len() as u64);
        s.total()
    }
}

/// What is kept, apart from anything that can be worked out in no time.
#[derive(PartialEq, Debug, Default)]
pub(super) struct Kept {
    pub height: usize,
    /// Four pictures of the same size.
    pub layers: Vec<Vec<u8>>,
    /// The lamps of every chunk, in the order of the chunks.
    pub lists: Vec<Vec<usize>>,
    /// Light, sky and openness of the air.
    pub cells: Vec<(V, f32, f32)>,
}

/// Reads one thing after the other and gives up at the end of the file.
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = self.0.split_at_checked(n)?;
        self.0 = b;
        Some(a)
    }
    fn number(&mut self) -> Option<usize> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?) as usize)
    }
}
impl Kept {
    fn write(&self, key: u64) -> Vec<u8> {
        let size: usize = self.layers.iter().map(Vec::len).sum();
        let mut out = Vec::with_capacity(size + self.cells.len() * 20 + self.lists.len() * 48 + 64);
        out.extend(MAGIC);
        out.extend(key.to_le_bytes());
        let number = |out: &mut Vec<u8>, n: usize| out.extend((n as u32).to_le_bytes());
        number(&mut out, self.height);
        number(&mut out, self.layers.len());
        for l in &self.layers {
            number(&mut out, l.len());
            out.extend(l);
        }
        number(&mut out, self.lists.len());
        for l in &self.lists {
            number(&mut out, l.len());
            l.iter().for_each(|i| number(&mut out, *i));
        }
        number(&mut out, self.cells.len());
        for (v, sky, open) in &self.cells {
            [v.0, v.1, v.2, *sky, *open].iter().for_each(|x| out.extend(x.to_le_bytes()));
        }
        let sum = Sum::large(&out);
        out.extend(sum.to_le_bytes());
        out
    }
    /// None for anything that is not exactly what `write` has made with the same key.
    fn read(bytes: &[u8], key: u64) -> Option<Self> {
        let (body, sum) = bytes.split_at_checked(bytes.len().checked_sub(8)?)?;
        if !body.starts_with(MAGIC) || body.get(8..16)? != key.to_le_bytes() || Sum::large(body).to_le_bytes() != sum {
            return None;
        }
        let mut r = Reader(&body[16..]);
        let mut out = Self { height: r.number()?, ..Self::default() };
        for _ in 0..r.number()? {
            let n = r.number()?;
            out.layers.push(r.take(n)?.to_vec());
        }
        for _ in 0..r.number()? {
            let n = r.number()?;
            out.lists.push((0..n).map(|_| r.number()).collect::<Option<_>>()?);
        }
        let n = r.number()?;
        out.cells = r.take(n.checked_mul(20)?)?.chunks_exact(20).map(|c| {
            let x = |i: usize| f32::from_le_bytes(c[i * 4..i * 4 + 4].try_into().unwrap());
            (V(x(0), x(1), x(2)), x(3), x(4))
        }).collect();
        r.0.is_empty().then_some(out)
    }
}

fn folder() -> Option<PathBuf> {
    // A path that is not absolute has to be ignored, says the standard.
    let of = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    #[cfg(windows)]
    if let Some(p) = of("LOCALAPPDATA") {
        return Some(p.join("NULL").join("cache"));
    }
    of("XDG_CACHE_HOME").or_else(|| of("HOME").map(|h| h.join(".cache"))).map(|p| p.join("null"))
}
fn name(key: u64) -> String {
    format!("light-{key:016x}.bin")
}
/// Is this one of our own names, and is it a finished file? Nothing else is ever touched.
fn ours(name: &str) -> Option<bool> {
    let rest = name.strip_prefix("light-")?;
    let (key, end) = rest.split_at_checked(16)?;
    let hex = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    match end {
        _ if !hex(key) => None,
        ".bin" => Some(true),
        _ => end.strip_prefix('-')?.strip_suffix(".part").filter(|n| number(n)).map(|_| false),
    }
}
/// The kept light with this key, if there is any and it is whole.
fn load(dir: &Path, key: u64) -> Option<Kept> {
    let path = dir.join(name(key));
    let kept = Kept::read(&std::fs::read(&path).ok()?, key)?;
    // The oldest go first, and this one was of use today.
    if let Ok(f) = std::fs::File::options().append(true).open(&path) {
        f.set_modified(std::time::SystemTime::now()).ok();
    }
    Some(kept)
}
/// Write beside it first and rename then, so nobody ever finds half a file.
fn store(dir: &Path, key: u64, kept: &Kept) -> bool {
    let part = dir.join(format!("light-{key:016x}-{}.part", std::process::id()));
    let done = std::fs::create_dir_all(dir).is_ok()
        && std::fs::write(&part, kept.write(key)).is_ok()
        && std::fs::rename(&part, dir.join(name(key))).is_ok();
    if !done {
        std::fs::remove_file(&part).ok();
    }
    tidy(dir);
    done
}
/// Remove what older builds have left, and pieces of a start that was broken off.
fn tidy(dir: &Path) {
    let mut whole = Vec::new();
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let Some(finished) = f.file_name().to_str().and_then(ours) else { continue };
        // Links and folders are not from here.
        let Some(m) = f.metadata().ok().filter(|m| m.is_file()) else { continue };
        let Ok(time) = m.modified() else { continue };
        if finished {
            whole.push((time, f.path()));
        } else if time.elapsed().is_ok_and(|t| t.as_secs() > 3600) {
            std::fs::remove_file(f.path()).ok();
        }
    }
    whole.sort();
    let many = whole.len().saturating_sub(STAY);
    for (_, path) in &whole[..many] {
        std::fs::remove_file(path).ok();
    }
}

/// The light for this key: from the disk, or from `work`, which is then written down while
/// the start goes on.
pub(super) fn light(mut key: Sum, work: impl Fn() -> Kept) -> Kept {
    key.bytes(PROGRAM.as_bytes());
    let key = key.total();
    let wish = std::env::var("NULL_CACHE").unwrap_or_default();
    // Tests must not depend on what lies around, nor leave anything behind.
    let Some(dir) = folder().filter(|_| wish != "off" && !cfg!(test)) else { return work() };
    if let Some(kept) = load(&dir, key) {
        if wish == "check" {
            assert!(kept == work(), "the kept light is not the one that belongs here");
            println!("The kept light is right to the last byte.");
        }
        return kept;
    }
    let kept = std::sync::Arc::new(work());
    let copy = Kept { height: kept.height, layers: kept.layers.clone(), lists: kept.lists.clone(), cells: kept.cells.clone() };
    std::thread::spawn(move || store(&dir, key, &kept));
    copy
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some() -> Kept {
        Kept {
            height: 3,
            layers: (0..4).map(|k| (0..3000u32).map(|i| (i * 7 + k) as u8).collect()).collect(),
            lists: vec![vec![], vec![4, 70000, 2]],
            cells: vec![(V(0.1, -0., 3.), 0.5, 1.), (O, 0., 0.)],
        }
    }
    fn place(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("null-kept-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }
    #[test]
    fn what_was_kept_comes_back_the_same() {
        let dir = place("back");
        assert!(store(&dir, 7, &some()));
        assert_eq!(load(&dir, 7), Some(some()));
        assert_eq!(load(&dir, 8), None, "nobody has kept that");
        std::fs::rename(dir.join(name(7)), dir.join(name(8))).unwrap();
        assert_eq!(load(&dir, 8), None, "a file under a wrong name");
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_damaged_file_is_as_good_as_none() {
        let whole = some().write(9);
        assert!(Kept::read(&whole, 9).is_some());
        for at in (0..whole.len()).step_by(97).chain([whole.len() - 1]) {
            let mut broken = whole.clone();
            broken[at] ^= 16;
            assert!(Kept::read(&broken, 9).is_none(), "byte {at}");
        }
        for long in [0, 5, 16, 24, 400, whole.len() - 1] {
            assert!(Kept::read(&whole[..long], 9).is_none(), "cut off after {long}");
        }
        assert!(Kept::read(&[&whole[..], b"x"].concat(), 9).is_none());
    }
    #[test]
    fn only_old_files_of_our_own_are_removed() {
        let dir = place("tidy");
        std::fs::create_dir_all(&dir).unwrap();
        let theirs = ["notes.txt", "light-of-my-life.bin", "light-0123456789abcdef.bin.bak", "light-0123456789ABCDEF.bin", "light-0123456789abcdef-.part"];
        for f in theirs {
            std::fs::write(dir.join(f), b"mine").unwrap();
        }
        let old = |file: &Path, hours: u64| {
            let f = std::fs::File::options().append(true).open(file).unwrap();
            f.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(hours * 3600)).unwrap();
        };
        for key in 1..=5 {
            store(&dir, key, &some());
            old(&dir.join(name(key)), 9 - key);
        }
        // Another start may still be writing the second one.
        for (part, hours) in [("light-0000000000000001-77.part", 5), ("light-0000000000000001-78.part", 0)] {
            std::fs::write(dir.join(part), b"half").unwrap();
            old(&dir.join(part), hours);
        }
        store(&dir, 6, &some());
        let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        left.sort();
        let mut right: Vec<String> = theirs.map(String::from).into_iter().chain([4, 5, 6].map(name)).chain(["light-0000000000000001-78.part".into()]).collect();
        right.sort();
        assert_eq!(left, right);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn a_folder_that_cannot_be_written_harms_nobody() {
        assert!(!store(Path::new("/proc/null-kept"), 1, &some()));
        assert_eq!(load(Path::new("/proc/null-kept"), 1), None);
    }
    /// The sum notices a changed bit anywhere, and two values that change places.
    #[test]
    fn different_things_have_different_sums() {
        let of = |b: &[u8]| { let mut s = Sum::default(); s.bytes(b); s.total() };
        let list: Vec<u8> = (0..200).collect();
        let mut seen = std::collections::HashSet::from([of(&list)]);
        for bit in 0..200 * 8 {
            let mut other = list.clone();
            other[bit / 8] ^= 1 << (bit % 8);
            assert!(seen.insert(of(&other)), "bit {bit}");
        }
        let mut swapped = list.clone();
        swapped.swap(0, 32);
        assert!(seen.insert(of(&swapped)) && seen.insert(of(&list[..199])));
    }
    /// Two starts work out the same light, to the last byte. Without that a kept file would be
    /// a different picture from a fresh one.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn light_comes_out_the_same_every_time() {
        let once = || {
            let mut b = fittings::scenery(level());
            let (key, kept) = bake::work_out(&mut b);
            (key.total(), Sum::large(&kept.write(0)))
        };
        assert_eq!(once(), once());
    }
}
