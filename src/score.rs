//! The movements of an assassination, written down like notes: who is where at which moment.
//!
//! The notes are in `score.txt`, one part for each way to do it, and that file says how to
//! read them. This one turns them into places: between two notes, everything is on a smooth
//! way from the one to the other.
//!
//! To try something out without building the game again, copy `score.txt`, change it, and
//! make a film with the copy: `SCORE=/tmp/mine.txt dev/film slay-hush .04 32`.
use super::*;
use crate::assassin::Way;
use std::sync::OnceLock;

/// What a place is measured from: the spot where the victim stood, the player's eyes, or
/// one of the victim's bones as they are drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum On {
    Place,
    Eye,
    Head,
    Neck,
    Chest,
}
/// One note: a time, and up to nine numbers. What they mean depends on the part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub at: f32,
    pub on: On,
    pub p: V,
    pub q: V,
    pub r: V,
}
/// What moves. `score.txt` explains each of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Hips,
    Pelvis,
    Chest,
    Head,
    Left,
    Right,
    LeftFoot,
    RightFoot,
    Heels,
    Knees,
    Elbows,
    Fists,
    Eye,
    Look,
    Palm,
    Blade,
    Curl,
    PalmElbow,
    BladeElbow,
    LeftShoulder,
    RightShoulder,
}
/// Each part with its name in the text, and how many numbers a note of it has.
const PARTS: [(&str, Part, usize); 21] = [
    ("hips", Part::Hips, 3),
    ("pelvis", Part::Pelvis, 3),
    ("chest", Part::Chest, 3),
    ("head", Part::Head, 3),
    ("left", Part::Left, 3),
    ("right", Part::Right, 3),
    ("lfoot", Part::LeftFoot, 3),
    ("rfoot", Part::RightFoot, 3),
    ("heels", Part::Heels, 2),
    ("knees", Part::Knees, 2),
    ("elbows", Part::Elbows, 6),
    ("fists", Part::Fists, 3),
    ("eye", Part::Eye, 3),
    ("look", Part::Look, 3),
    ("palm", Part::Palm, 9),
    ("blade", Part::Blade, 9),
    ("curl", Part::Curl, 1),
    ("palmelbow", Part::PalmElbow, 3),
    ("bladeelbow", Part::BladeElbow, 3),
    ("lshoulder", Part::LeftShoulder, 3),
    ("rshoulder", Part::RightShoulder, 3),
];
/// The names of the ways in the text, in the order of [`Way`]. The last one is for whatever
/// a way does not mention.
const WAYS: [&str; 7] = ["hush", "through", "kneel", "rim", "chin", "seat", "usual"];

/// The important moments, in seconds, and what the scene needs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Beats {
    /// The hands touch, the blade is in, it is out again, the hands let go, all is over.
    pub touch: f32,
    pub into: f32,
    pub out: f32,
    pub let_go: f32,
    pub end: f32,
    /// Metres that have to be free ahead of the victim.
    pub room: f32,
    /// Where the player stands, seen from the victim.
    pub stand: V,
    /// How far the hands turn the victim to the left, in degrees.
    pub swivel: f32,
}

/// The value of a movement at time `t`: a smooth way through all keys that never swings
/// past one of them, and that rests where two of them are the same.
pub fn through<const N: usize>(n: usize, key: impl Fn(usize) -> (f32, [f32; N]), t: f32) -> [f32; N] {
    if n == 0 {
        return [0.; N];
    }
    let (first, last) = (key(0), key(n - 1));
    if t <= first.0 {
        return first.1;
    }
    if t >= last.0 {
        return last.1;
    }
    let k = (0..n - 1).rev().find(|&k| key(k).0 <= t).unwrap_or(0);
    let (a, b) = (key(k), key(k + 1));
    let h = (b.0 - a.0).max(1e-4);
    let before = (k > 0).then(|| key(k - 1));
    let after = (k + 2 < n).then(|| key(k + 2));
    let s = (t - a.0) / h;
    let mut out = [0.; N];
    for i in 0..N {
        let d = (b.1[i] - a.1[i]) / h;
        // How steep the way is at a key: between the slopes on both sides, and level where
        // it turns back. That is what keeps it from swinging past (Fritsch and Butland).
        let slope = |other: Option<(f32, f32)>| {
            let Some((width, e)) = other else { return 0. };
            if d * e <= 0. {
                return 0.;
            }
            let (w1, w2) = (2. * h + width, h + 2. * width);
            (w1 + w2) / (w1 / e + w2 / d)
        };
        let m0 = slope(before.map(|p| ((a.0 - p.0).max(1e-4), (a.1[i] - p.1[i]) / (a.0 - p.0).max(1e-4))));
        let m1 = slope(after.map(|p| ((p.0 - b.0).max(1e-4), (p.1[i] - b.1[i]) / (p.0 - b.0).max(1e-4))));
        let (s2, s3) = (s * s, s * s * s);
        out[i] = a.1[i] * (2. * s3 - 3. * s2 + 1.) + m0 * h * (s3 - 2. * s2 + s) + b.1[i] * (3. * s2 - 2. * s3) + m1 * h * (s3 - s2);
    }
    out
}
fn along(keys: &[Key], t: f32, of: impl Fn(&Key) -> V) -> V {
    let [x, y, z] = through(keys.len(), |k| (keys[k].at, { let v = of(&keys[k]); [v.0, v.1, v.2] }), t);
    V(x, y, z)
}
/// The first three numbers of a part at time `t`.
pub fn flow(keys: &[Key], t: f32) -> V {
    along(keys, t, |k| k.p)
}
/// The next three.
pub fn flow_q(keys: &[Key], t: f32) -> V {
    along(keys, t, |k| k.q)
}

struct Book {
    notes: [[Vec<Key>; PARTS.len()]; WAYS.len()],
    beats: [Beats; WAYS.len()],
}
fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        // A copy is for films only. In play the game has to be the same for everybody.
        let films = std::env::args().any(|a| a == "--tour");
        let copy = std::env::var("SCORE").ok().filter(|_| films);
        let copy = copy.map(|path| std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}")));
        read(copy.as_deref().unwrap_or(include_str!("score.txt"))).unwrap_or_else(|e| panic!("score.txt, {e}"))
    })
}
/// Read the notes. Says which line is wrong and why.
fn read(text: &str) -> Result<Book, String> {
    let mut book = Book { notes: Default::default(), beats: Default::default() };
    let mut way = None;
    for (n, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or_default().trim();
        let wrong = |what: &str| format!("line {}: {what}", n + 1);
        let number = |x: &str| x.parse::<f32>().ok().filter(|x| x.is_finite()).ok_or_else(|| wrong(&format!("{x} is no number")));
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            way = Some(WAYS.iter().position(|w| *w == name).ok_or_else(|| wrong("no such way"))?);
            continue;
        }
        let way = way.ok_or_else(|| wrong("before the first way"))?;
        let (name, rest) = line.split_once(' ').ok_or_else(|| wrong("no notes"))?;
        if name == "beats" {
            let b: Vec<f32> = rest.split_whitespace().map(number).collect::<Result<_, _>>()?;
            let [touch, into, out, let_go, end, room, x, y, z, swivel] = b[..] else { return Err(wrong("ten numbers belong here")) };
            book.beats[way] = Beats { touch, into, out, let_go, end, room, stand: V(x, y, z), swivel };
            continue;
        }
        let &(_, part, count) = PARTS.iter().find(|p| p.0 == name).ok_or_else(|| wrong("no such part"))?;
        let keys = &mut book.notes[way][part as usize];
        for note in rest.split('|') {
            let mut words = note.split_whitespace().peekable();
            let at = number(words.next().unwrap_or_default())?;
            let on = match words.peek().copied() {
                Some("place") => Some(On::Place),
                Some("eye") => Some(On::Eye),
                Some("head") => Some(On::Head),
                Some("neck") => Some(On::Neck),
                Some("chest") => Some(On::Chest),
                _ => None,
            };
            if on.is_some() {
                words.next();
            }
            let v: Vec<f32> = words.map(number).collect::<Result<_, _>>()?;
            if v.len() != count {
                return Err(wrong(&format!("{} numbers instead of {count} at {at}", v.len())));
            }
            if keys.last().is_some_and(|k| k.at >= at) {
                return Err(wrong(&format!("{at} is not later than the note before")));
            }
            let v = |k: usize| v.get(k).copied().unwrap_or(0.);
            keys.push(Key { at, on: on.unwrap_or(On::Place), p: V(v(0), v(1), v(2)), q: V(v(3), v(4), v(5)), r: V(v(6), v(7), v(8)) });
        }
    }
    Ok(book)
}
/// The notes of one part.
pub fn keys(way: Way, part: Part) -> &'static [Key] {
    let own = &book().notes[way as usize][part as usize];
    if own.is_empty() { &book().notes[WAYS.len() - 1][part as usize] } else { own }
}
pub fn beats(way: Way) -> Beats {
    book().beats[way as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    const ALL: [Way; 6] = [Way::Hush, Way::Through, Way::Kneel, Way::Rim, Way::Chin, Way::Seat];

    #[test]
    fn every_assassination_is_written_down_from_the_first_step_to_the_last() {
        for (way, name) in ALL.into_iter().zip(WAYS) {
            assert_eq!(format!("{way:?}").to_lowercase(), name);
            let b = beats(way);
            let order = [0., b.touch, b.into, b.out, b.let_go, b.end];
            assert!(order.windows(2).all(|t| t[0] < t[1]) && b.end <= 1.3, "{name}: {b:?}");
            assert!((0.28..=0.40).contains(&b.into) && (0.3..0.9).contains(&b.stand.len()), "{name}: {b:?}");
            for (part, p, _) in PARTS {
                let k = keys(way, p);
                assert!(k.first().is_some_and(|k| k.at == 0.), "{name}: {part}");
            }
            // The victim acts until the hands let go, and the player until the end.
            for p in [Part::Hips, Part::Chest, Part::Head, Part::Left, Part::Right] {
                assert!(keys(way, p).last().unwrap().at > b.let_go - 0.15, "{name}: {p:?} stops too early");
            }
            for p in [Part::Palm, Part::Blade] {
                let k = keys(way, p);
                assert!(k[0].on == On::Eye && k[k.len() - 1].on == On::Eye && k[k.len() - 1].at <= b.end, "{name}: {p:?}");
            }
        }
    }
    #[test]
    fn a_movement_goes_through_its_notes_and_never_past_them() {
        for way in ALL {
            for (name, part, _) in PARTS {
                for pair in keys(way, part).windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    assert!((flow(pair, a.at) - a.p).len() < 1e-5 && (flow(keys(way, part), b.at) - b.p).len() < 1e-4, "{way:?} {name}");
                    for k in 1..8 {
                        let p = flow(keys(way, part), a.at + (b.at - a.at) * k as f32 / 8.);
                        let inside = |x: f32, a: f32, b: f32| x >= a.min(b) - 1e-3 && x <= a.max(b) + 1e-3;
                        assert!(inside(p.0, a.p.0, b.p.0) && inside(p.1, a.p.1, b.p.1) && inside(p.2, a.p.2, b.p.2), "{way:?} {name} after {}: {p:?}", a.at);
                    }
                }
            }
        }
    }
    #[test]
    fn a_wrong_note_is_named_with_its_line() {
        let wrong = |text: &str| read(text).err().unwrap_or_default();
        assert_eq!(wrong("[hush]\nhips 0 0 .8 0 | .1 0 .8"), "line 2: 2 numbers instead of 3 at 0.1");
        assert_eq!(wrong("[hush]\n\nhips 0 0 .8 0 | 0 0 .8 0"), "line 3: 0 is not later than the note before");
        assert_eq!(wrong("[hush]\nhisp 0 0 .8 0"), "line 2: no such part");
        assert_eq!(wrong("[hash]"), "line 1: no such way");
        assert_eq!(wrong("[hush]\nhips 0 0 .8 O"), "line 2: O is no number");
        assert!(wrong(include_str!("score.txt")).is_empty());
    }
}
