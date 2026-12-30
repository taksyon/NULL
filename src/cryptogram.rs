//! Draws the player at the target of a Glitch as a signal that nobody can decrypt.
//! cipher.rs says when it breaks through.
//!
//! What breaks through is no hologram but the player: posed at the target, lit by the
//! lamps there, drawn by the same program as everybody else. Only the picture is ruined:
//!
//! 1. The body is photographed onto a small sheet of its own ([`Cryptogram::expose`]).
//! 2. [`Piece`]s cut out of that sheet are put upright into the world around the target,
//!    each where it belongs or where another one belongs.
//! 3. cryptogram.frag prints them in the three colours of the jump that will follow
//!    (glitchink.glsl), and the colours never quite meet: ice sticks out on the left, pink on
//!    the right.
//!
//! Most of the time somebody stands there who has been cut into slices, and the slices do not
//! lie on top of each other ([`sliced`]): clear outlines, and hardly anything inside them, so
//! that one can see what is behind. When the signal breaks through, there is a body for a few
//! pictures: in blocks, in columns, or as rows of signs ([`scrambled`]).
//!
//! The pieces are laid out in metres on a plane that stands on the feet and faces the
//! camera. So they stay on the body when the player looks around, and only their number
//! and size have to change with the distance.
//!
//! The player is busy with something else, so the figure keeps out of the way ([`holes`],
//! [`thinned`]): never at the crosshair, never in front of somebody who might shoot, less
//! of it at the edge of the picture and close by.
use super::*;
use actor::hero::afterimage::Arrival;
extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glTexImage2D(k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8);
    fn glActiveTexture(unit: u32);
    fn glDepthRange(near: f64, far: f64);
    fn glColorMask(r: u8, g: u8, b: u8, a: u8);
    fn glUniform4f(at: i32, x: f32, y: f32, z: f32, w: f32);
    fn glPushAttrib(bits: u32);
    fn glPopAttrib();
}
const FBO: u32 = 0x8d40;
/// Fixed texture names and units: the photograph and its depth. The third unit gets the
/// picture of what stands behind.
const PHOTO: u32 = slots::CIPHER.name;
const DEPTH: u32 = PHOTO + 1;
const UNIT: u32 = slots::CIPHER.unit;
pub(super) const BEHIND: u32 = UNIT + 2;
/// Size of the sheet. A body that appears larger than that is so close that it hardly
/// shows any more.
const SHEET: (i32, i32) = (640, 1024);

/// The body to be photographed.
#[derive(Clone, Copy)]
pub(super) struct Sitter {
    pub how: Arrival,
    /// Where the feet are, and which way it looks.
    pub feet: V,
    pub way: V,
}

/// Hand over the picture of what stands behind, unless there is none (0).
pub(super) unsafe fn bind(behind: u32) {
    if behind != 0 {
        glActiveTexture(33984 + BEHIND);
        glBindTexture(3553, behind);
        glActiveTexture(33984);
    }
}

/// Draw the body itself where it stands, in the light of that place, into whatever is being
/// drawn at the moment.
pub(super) unsafe fn stand(scene: &Scene, g: &Game, who: &Sitter, eye: V) {
    let light = lamps::at(g, who.feet + Y * 1.1);
    if let (Some(cast), Some(slots)) = (scene.cast.as_ref().filter(|c| c.has_player()), &scene.people) {
        slots.set(g, &light);
        cast.arrival(g, who.how, who.feet, who.way, eye);
    } else {
        // Without the packed files the player is a simple figure everywhere.
        scene.metal.set(g, &light);
        human(scene, who.feet, who.way, ICE, false, Gait::default());
    }
    glUseProgram(0);
}

/// How places on the plane through the body map to the photograph.
struct Sight {
    eye: V,
    feet: V,
    side: V,
    /// Distance of the body.
    far: f32,
    /// Start, one metre to the side and one metre up, on the photograph. The third number
    /// divides the other two, as always when things get smaller with the distance.
    maps: [V; 3],
}

impl Sight {
    /// A place on the plane, moved a little towards the eye along the line of sight. It
    /// looks the same from there, but a wall right next to the body cuts nothing off.
    fn place(&self, x: f32, y: f32) -> V {
        let to = self.feet + self.side * x + Y * y - self.eye;
        self.eye + to * (1. - (0.34 / self.far).min(0.5))
    }
}

/// What a piece shows. cryptogram.frag prints them.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    /// The body.
    Flesh,
    /// The body as rows of signs.
    Signs,
    /// A fault: what stands behind the body, a little beside its place.
    Air,
    /// A slice of the body: its outline in two colours, and little inside.
    Slice,
    /// A plain line.
    Carrier,
    /// The same as `Air`, but wider than the body: the picture itself is torn there.
    Crack,
    /// A splinter with three corners that has broken off the outline.
    Shard,
}
/// Colours of a piece: all three as a rule, each a little beside the others, and what slips in
/// once in a while is one of them alone. The last one is the body in its own colours.
const SPLIT: f32 = 0.;
const ICY: f32 = 1.;
const ACID: f32 = 2.;
const HOT: f32 = 3.;
const NATURAL: f32 = 4.;

/// A rectangle on the plane through the body, or something that was cut out along slanted lines.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Piece {
    kind: Kind,
    /// Left, bottom, right and top in metres from the feet.
    to: [f32; 4],
    /// How far away from there the part of the body is that it shows. For `Air`: how far
    /// the picture is shifted, in thousandths of its height.
    from: [f32; 2],
    light: f32,
    /// How much of what is behind it disappears.
    veil: f32,
    ink: f32,
    seed: f32,
    /// How far its lines are torn apart, and how high one line is. Without lines (0) its
    /// outline has no gaps either.
    tear: f32,
    line: f32,
    /// How much its lower and its upper edge rise per metre to the right, and where these edges
    /// were before anything was cut out of it (slices only).
    lean: [f32; 2],
    band: [f32; 2],
}
impl Default for Piece {
    fn default() -> Self {
        Self { kind: Kind::Flesh, to: [0.; 4], from: [0.; 2], light: 1., veil: 0.92, ink: SPLIT, seed: 0., tear: 0., line: 1., lean: [0.; 2], band: [0.; 2] }
    }
}

/// How high somebody reaches who arrives like that.
fn height(how: Arrival) -> f32 {
    match how {
        Arrival::Landing => 1.84,
        Arrival::Crouched => 1.30,
        Arrival::Falling => 1.88,
        Arrival::Hanging => 1.86,
    }
}

/// All of the body, where it belongs.
fn whole(how: Arrival) -> Piece {
    Piece { to: [-0.7, -0.1, 0.7, height(how) + 0.15], veil: 1., line: 0., ..Piece::default() }
}

/// Pieces grow with the distance, or they would melt into a grey blur. In three steps
/// rather than smoothly, so that nothing crawls while the player walks.
fn coarse(far: f32) -> f32 {
    match far {
        f if f < 6. => 1.,
        f if f < 11. => 1.35,
        _ => 1.7,
    }
}

/// What there is most of the time: somebody cut into slices, each a step beside the next one,
/// with a clear outline and hardly anything inside. Two or three slices have slipped far, one or
/// two are missing, and a few splinters lie beside the body. Behind some of them the picture is
/// torn as well. The head hardly moves: it is what makes this a person.
///
/// All of this holds still until the next interrupt, which leaves something else behind. Only
/// in a long pause it moves once. `much` is how strong it is, from 0 to 1.
fn sliced(f: &Fault, how: Arrival, much: f32) -> Vec<Piece> {
    const SLICES: u32 = 9;
    if much <= 0.01 {
        return Vec::new();
    }
    let tall = height(how);
    let mut out = Vec::new();
    // Where the cuts are. They are slanted, and never at equal distances.
    let cut = |i: u32| match i {
        0 => (-0.05, 0.),
        SLICES => (tall + 0.08, 0.),
        _ => {
            let even = tall * i as f32 / SLICES as f32;
            (even + tall / SLICES as f32 * 0.62 * (f.luck(i) - 0.5), 0.36 * (f.luck(20 + i) - 0.5))
        }
    };
    // Which of them slipped, one in each half of the body.
    let far = [1 + (f.luck(40) * 3.) as u32, 4 + (f.luck(41) * 3.) as u32];
    let gone = 1 + (f.luck(42) * (SLICES - 3) as f32) as u32;
    let mut side = if f.luck(43) < 0.5 { -1. } else { 1. };
    for i in 0..SLICES {
        let ((low, a), (high, b)) = (cut(i), cut(i + 1));
        let luck = |k: u32| f.luck(100 + i * 9 + k);
        if i == gone && !far.contains(&i) {
            continue;
        }
        side = -side;
        let slipped = far.contains(&i);
        let by = side * match i {
            _ if slipped => 0.09 + 0.10 * luck(0),
            0 => 0.,
            _ if i + 2 >= SLICES => 0.012 * luck(0),
            _ => 0.012 + 0.026 * luck(0),
        };
        if luck(1) < 0.30 {
            // What stands behind is shifted along with it.
            out.push(Piece { kind: Kind::Air, to: [-0.6, low, 0.6, high], from: [side * (2. + 2.5 * luck(2)), 0.], light: 0.80, veil: much, ..Piece::default() });
        }
        // Each in one of the three colours, and never both in the same.
        let first = (f.luck(44) * 2.999) as usize;
        let ink = match far.iter().position(|k| *k == i) {
            Some(n) => [ICY, ACID, HOT][(first + n * (1 + (f.luck(45) * 1.999) as usize)) % 3],
            None => SPLIT,
        };
        out.push(Piece {
            kind: Kind::Slice,
            to: [-0.62, low, 0.62, high],
            from: [-by, 0.],
            lean: [a, b],
            band: [low, high],
            // The boots stand in the middle of the mark, and that is the one to be read.
            light: much * if i == 0 { 0.42 } else if slipped { 1. } else { 0.80 },
            veil: 0.42 * much,
            ink,
            seed: luck(4),
            ..Piece::default()
        });
    }
    // Splinters beside the body, at the height of what has slipped.
    for i in 0..f.shards() + 1 {
        let luck = |k: u32| f.luck(300 + i * 9 + k);
        let side = if i % 2 == 0 { 1. } else { -1. };
        let x = side * (0.33 + 0.24 * f.away(i) + 0.05 * luck(0));
        let y = tall * (0.30 + 0.55 * luck(1));
        let (w, h) = (0.012 + 0.020 * luck(2), 0.035 + 0.055 * luck(3));
        out.push(Piece { kind: Kind::Shard, to: [x - w, y - h, x + w, y + h], light: much, veil: 0.7 * much, ink: [ICY, HOT, ACID][i as usize % 3], seed: luck(4), ..Piece::default() });
    }
    out
}

/// What an interrupt makes of the body.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// Blocks that are somewhere else, like those of a cipher.
    Blocks,
    /// Columns in the wrong order, each a little higher or lower. People wrote secret
    /// messages like that for hundreds of years.
    Columns,
    /// Slabs torn to the side.
    Slabs,
    /// Every line begins somewhere else: how films were once kept from those who had not paid.
    Lines,
    /// Written instead of drawn.
    Signs,
    /// Nothing but boots and the hem of a coat, right on the mark on the floor.
    Feet,
}
/// The interrupts that are certain to come (cipher.rs) are the ones that everybody sees, so
/// they are not left to luck. The very first thing is somebody made of signs.
const DEALT: [Way; 7] = [Way::Signs, Way::Blocks, Way::Columns, Way::Blocks, Way::Signs, Way::Slabs, Way::Blocks];

/// The others are dealt as well: these twelve in this order, but each round begins somewhere
/// else. No two neighbours are of the same kind.
const DECK: [Way; 12] = [
    Way::Blocks,
    Way::Slabs,
    Way::Signs,
    Way::Blocks,
    Way::Columns,
    Way::Lines,
    Way::Blocks,
    Way::Feet,
    Way::Slabs,
    Way::Blocks,
    Way::Signs,
    Way::Columns,
];

impl Way {
    /// `floor`: whether there is anything to be seen where the feet are.
    fn of(b: &cipher::Burst, floor: bool) -> Self {
        if let Some(n) = b.sure {
            return DEALT[n as usize % DEALT.len()];
        }
        let round = (chance((b.number / 12).wrapping_mul(61)) * 12.) as u32;
        match DECK[(b.number % 12 + round) as usize % 12] {
            Self::Feet if !floor => Self::Blocks,
            way => way,
        }
    }
}

/// How high the boots are that stand on the mark.
const BOOTS: f32 = 0.115;

/// What breaks through in one interrupt. Always the same for the same number. `room` is the
/// part of the body's height that it may use.
fn scrambled(b: &cipher::Burst, how: Arrival, far: f32, room: [f32; 2]) -> Vec<Piece> {
    let tall = height(how);
    let luck = |k: u32| chance(b.number.wrapping_mul(61).wrapping_add(k));
    // The longer ones try a second key: the same pieces in another order.
    let key = if b.long > 0.046 && b.since > b.long * (0.35 + 0.3 * luck(20)) { 7000 } else { 0 };
    let between = |k: u32, low: f32, high: f32| low + (high - low) * luck(k);
    const HALF: f32 = 0.5;
    if b.whole {
        return vec![Piece { ink: NATURAL, ..whole(how) }];
    }
    let grow = coarse(far);
    let way = Way::of(b, room[0] == 0.);
    // Never the whole body, only a part of its height: a larger one where the body is small,
    // and a slice of it where it would fill the picture. Those that everybody sees show
    // enough of it to be known for a person.
    let (free, away) = (room[1] - room[0], ((far - 5.) / 8.).clamp(0., 1.));
    let share = if b.sure.is_some() { between(2, 0.74, 0.92) } else { between(2, 0.46 + 0.22 * away, 0.84 + 0.08 * away) };
    let part = (share * (0.35 + 0.65 * apart(far)) * tall).min(free);
    // Somebody stands there, so two out of three times it begins at the feet. Close by it
    // does not: the crosshair is on the floor, and that is where the player is looking.
    let stands = luck(3) < 0.64 * apart(far) && b.sure != Some(0);
    let above = if stands { 0. } else { (free - part) * (0.35 + 0.65 * luck(9)) };
    // A gap of a hand's breadth looks like a mistake, not like something missing.
    let bottom = room[0] + if above < BOOTS + 0.105 { 0. } else { above };
    let top = bottom + part;
    let mut out = Vec::new();
    // Otherwise the boots as a rule are there all the same, right on the mark. Without them
    // the rest would hang in the air and have nothing to do with it. Signs are too large
    // for boots, and columns in the wrong order leave none in their place.
    let often = if b.sure.is_some() { (2. * apart(far)).min(1.) } else { 0.78 * apart(far) };
    let gone = bottom > 0. || matches!(way, Way::Signs | Way::Columns);
    let boots = room[0] == 0. && way != Way::Feet && gone && luck(40) < often;
    if boots {
        out.push(Piece { to: [-HALF, -0.05, HALF, BOOTS], ..Piece::default() });
    }
    match way {
        Way::Blocks => {
            let (mut y, mut k) = (bottom, 100);
            while y < top {
                let high = ([0.07, 0.10, 0.10, 0.16, 0.22][(luck(k) * 5.) as usize % 5] * grow).min(top - y + 0.01);
                // Cut up at one or two places, never into equal parts.
                let mut cuts = vec![-HALF];
                for i in 0..1 + (luck(k + 1) * 2.) as u32 {
                    cuts.push(between(k + 2 + i, -0.24, 0.24));
                }
                cuts.push(HALF);
                cuts.sort_by(f32::total_cmp);
                for (i, w) in cuts.windows(2).enumerate() {
                    let m = k + 5 + 6 * i as u32;
                    let from = match (luck(m + key) * 100.) as u32 {
                        // The boots stay where they are, or the mark would have nobody on it.
                        _ if y < 0.12 => [0., 0.],
                        0..=27 => continue,
                        28..=64 => [between(m + 1, -0.03, 0.03), 0.],
                        // From anywhere else in the body.
                        _ => [between(m + 1, -0.16, 0.16), between(m + 2 + key, 0.1, tall - high) - y],
                    };
                    out.push(Piece { to: [w[0], y, w[1], y + high], from, ..Piece::default() });
                }
                y += high;
                k += 30;
            }
        }
        Way::Columns => {
            let n = 5 + (luck(5) * 4.) as u32;
            let wide = 0.84 / n as f32;
            for i in 0..n {
                let k = 100 + i * 6;
                if luck(k) < 0.14 {
                    continue;
                }
                let x = wide * i as f32 - 0.42;
                let other = (luck(k + 1 + key) * n as f32).floor() - i as f32;
                let ends = [bottom + 0.3 * part * luck(k + 2).powi(2), top - 0.3 * part * luck(k + 3).powi(2)];
                out.push(Piece { to: [x, ends[0], x + wide, ends[1]], from: [other * wide, between(k + 4, -0.2, 0.2)], ..Piece::default() });
            }
        }
        Way::Slabs => {
            let (mut y, mut k) = (bottom, 100);
            while y < top {
                let high = ((0.018 + 0.13 * luck(k).powi(2)) * grow).min(top - y + 0.01);
                let slip = if luck(k + 1) > 0.72 { between(k + 2 + key, -0.30, 0.30) } else { between(k + 2, -0.025, 0.025) };
                if luck(k + 3) > 0.26 {
                    out.push(Piece { to: [-HALF - 0.2, y, HALF + 0.2, y + high], from: [slip, 0.], ..Piece::default() });
                }
                y += high;
                k += 5;
            }
        }
        Way::Lines => out.push(Piece { to: [-HALF, bottom, HALF, top], seed: luck(1 + key), tear: between(5 + key, 0.2, 0.5), line: between(6, 0.016, 0.042) * grow, ..Piece::default() }),
        Way::Signs => {
            let mid = between(5, bottom + part * 0.3, top - part * 0.3);
            let hem = if boots { bottom.max(BOOTS + between(41, 0.06, 0.18)).min(mid - 0.1) } else { bottom };
            out.push(Piece { kind: Kind::Signs, to: [-HALF, hem, HALF, mid], seed: luck(1 + key), veil: 0.66, ..Piece::default() });
            out.push(Piece { to: [-HALF, mid, HALF, top], from: [between(6, -0.08, 0.08), 0.], ..Piece::default() });
        }
        Way::Feet => {
            let knee = between(5, 0.20, 0.30) * tall;
            out.push(Piece { to: [-HALF, -0.05, HALF, knee * 0.55], ..Piece::default() });
            out.push(Piece { to: [-HALF, knee * 0.55, HALF, knee], from: [between(6 + key, -0.12, 0.12), 0.], ..Piece::default() });
            let y = between(7, 0.45, 0.75) * tall;
            out.push(Piece { to: [-HALF, y, HALF, y + between(8, 0.03, 0.07) * grow], from: [between(9 + key, -0.2, 0.2), 0.], ..Piece::default() });
        }
    }
    let (low, high) = if way == Way::Feet { (0., 0.3 * tall) } else { (bottom, top) };
    // Now and then a line with nothing in it, or a slip of the wrong colour. The line reaches
    // farther to the left, because the distance is written on the right (callout.rs).
    if luck(10) < 0.24 {
        let y = between(11, low, high);
        let thin = 0.0035 * (far / 4.).max(1.);
        out.push(Piece { kind: Kind::Carrier, to: [between(12, -0.95, -0.55), y, between(13, 0.40, 0.62), y + thin], light: 0.36, veil: 0.8, ..Piece::default() });
    }
    // What stands behind is torn as well, in thin strips that reach beyond the body.
    for i in 0..(luck(21) * 4.) as u32 {
        let n = 22 + i * 5;
        let y = between(n, low, high);
        let (mid, half) = (between(n + 1, -0.25, 0.12), between(n + 2, 0.25, 0.52));
        let shift = between(n + 3, 4., 11.) * if luck(n + 4) < 0.5 { -1. } else { 1. };
        out.insert(0, Piece { kind: Kind::Crack, to: [mid - half, y, mid + half, y + between(n + 5, 0.012, 0.05) * grow], from: [shift, 0.], veil: 1., ..Piece::default() });
    }
    if luck(14) < 0.35 {
        let y = between(15, low, high - 0.1);
        let ink = [HOT, ACID, ICY][(luck(16) * 2.999) as usize];
        out.push(Piece { to: [-HALF, y, HALF, y + between(17, 0.03, 0.09) * grow], from: [between(18, -0.12, 0.12), 0.], ink, ..Piece::default() });
    }
    for p in out.iter_mut().filter(|p| p.seed == 0.) {
        p.seed = luck(1);
    }
    out
}

/// Parts of the plane where nothing may be: wherever somebody is to be seen who might
/// shoot, and around the crosshair (`aim`). Whoever aims looks there, and nothing may
/// flicker there.
fn holes(g: &Game, c: &hall::Camera, feet: V, aim: bool) -> Vec<[f32; 4]> {
    let far = (feet - c.eye).flat().len();
    let side = V(c.right.0, 0., c.right.2).unit();
    let out = armor::cross(side, Y);
    let gap = (feet - c.eye).dot(out);
    // Where on the plane something appears that lies in this direction.
    let seen = |d: V| {
        let t = gap / d.dot(out);
        let p = c.eye + d * t - feet;
        (t > 0. && t.is_finite()).then(|| (p.dot(side), p.1))
    };
    let mut all = Vec::new();
    if aim {
        if let Some((x, y)) = seen(c.forward) {
            let r = AIM / 360. * c.tall * (feet - c.eye).len();
            all.push([x - r, y - r, x + r, y + r]);
        }
    }
    for b in g.guards.iter().filter(|b| b.up()) {
        let size = b.size();
        let to = b.b.p + Y * size.1 - c.eye;
        // The depth of the picture sees to those who stand in front of it.
        if to.len() > 30. || to.flat().len() < far - 0.3 {
            continue;
        }
        let corner = |x: f32, y: f32| seen(b.b.p + side * x + Y * y - c.eye);
        let (Some(low), Some(high)) = (corner(-size.0 - 0.14, -0.05), corner(size.0 + 0.14, size.1 * 2. + 0.14)) else { continue };
        let hole = [low.0, low.1.min(high.1), high.0, high.1.max(low.1)];
        // Nobody can be hidden who is behind a wall anyway.
        if hole[0] < 0.7 && hole[2] > -0.7 && hole[1] < 2.2 && hole[3] > 0. && wall(&g.w, c.eye, to.unit()) > to.len() - 0.4 {
            all.push(hole);
        }
    }
    all
}
/// Half the size of the crosshair with a little room around it, in units of the display, which
/// is 720 of them high.
const AIM: f32 = 12.5;

/// The part of the body's height that an interrupt may use. Usually all of it: a crosshair is
/// small, and there is enough of the body beside it. But where somebody stands behind the
/// figure, or it is so far away that the crosshair covers half of it, only the longest
/// stretch without a hole is left.
fn room(holes: &[[f32; 4]], tall: f32) -> [f32; 2] {
    let mid = || holes.iter().filter(|h| h[0] < 0.1 && h[2] > -0.1);
    let hidden: f32 = mid().map(|h| (h[3].min(tall) - h[1].max(0.)).max(0.)).sum();
    if hidden < 0.45 * tall {
        return [0., tall];
    }
    let above = |low: f32| {
        let low = low.max(0.);
        [low, mid().filter(|h| h[3] > low + 1e-3).map(|h| h[1]).fold(tall, f32::min).max(low)]
    };
    let size = |r: &[f32; 2]| r[1] - r[0];
    let best = mid().map(|h| above(h[3])).fold(above(0.), |a, b| if size(&b) > size(&a) { b } else { a });
    if size(&best) < 0.4 { [0., tall] } else { best }
}

/// The pieces without those parts of them that lie in one of the holes.
fn cut(mut pieces: Vec<Piece>, holes: &[[f32; 4]]) -> Vec<Piece> {
    for h in holes {
        let mut rest = Vec::with_capacity(pieces.len() + 4);
        for p in pieces {
            let [l, b, r, t] = p.to;
            // Slanted edges reach a little higher on one side than their numbers say.
            let up = p.lean[0].abs().max(p.lean[1].abs()) * l.abs().max(r.abs());
            let h = [h[0], h[1] - up, h[2], h[3] + up];
            if h[0] >= r || h[2] <= l || h[1] >= t || h[3] <= b {
                rest.push(p);
                continue;
            }
            // Below it, above it, and on both sides in between.
            let (low, high) = (b.max(h[1]), t.min(h[3]));
            let left = [[l, b, r, low], [l, high, r, t], [l, low, h[0], high], [h[2], low, r, high]];
            // Half a splinter is no splinter.
            if p.kind == Kind::Shard {
                continue;
            }
            // Only the outer edges of a slice are slanted, those of the hole are not.
            let lean = |to: &[f32; 4]| [if to[1] > b { 0. } else { p.lean[0] }, if to[3] < t { 0. } else { p.lean[1] }];
            rest.extend(left.into_iter().filter(|q| q[2] - q[0] > 1e-3 && q[3] - q[1] > 1e-3).map(|to| Piece { to, lean: lean(&to), ..p }));
        }
        pieces = rest;
    }
    pieces
}

/// Fewer pieces towards the edge of the picture, where every flicker catches the eye.
/// `seed` decides which of them go, so that it is not another one in every picture.
fn thinned(pieces: Vec<Piece>, c: &hall::Camera, feet: V, seed: u32) -> Vec<Piece> {
    let side = V(c.right.0, 0., c.right.2).unit();
    let up = c.up();
    let keep = |(i, p): (usize, Piece)| {
        let mid = feet + side * ((p.to[0] + p.to[2]) * 0.5) + Y * ((p.to[1] + p.to[3]) * 0.5) - c.eye;
        let z = mid.dot(c.forward).max(0.01);
        let aside = (mid.dot(c.right) / z).hypot(mid.dot(up) / z);
        (chance(seed.wrapping_mul(577).wrapping_add(i as u32)) > (aside - 0.42) / 0.30).then_some(p)
    };
    pieces.into_iter().enumerate().filter_map(keep).collect()
}

/// How much of the figure is left at this distance. It gets weaker when it stands close and
/// fills the picture, not stronger.
fn apart(far: f32) -> f32 {
    ((far - 1.3) / 2.7).clamp(0., 1.)
}

pub(super) struct Cryptogram {
    program: u32,
    fb: u32,
}

impl Cryptogram {
    pub unsafe fn load() -> Self {
        let program = compile(include_str!("marker.vert"), &include_str!("cryptogram.frag").replace("// SHARED_INK", include_str!("glitchink.glsl")));
        glUseProgram(program);
        for (name, i) in [("photo", 0), ("behind", 2)] {
            surface::sampler(program, name, UNIT as i32 + i);
        }
        let mut fb = 0;
        glGenFramebuffers(1, &mut fb);
        let mut before = 0;
        glGetIntegerv(0x8ca6, &mut before);
        glBindFramebuffer(FBO, fb);
        for (i, (name, format, kind, at)) in [(PHOTO, 0x881a, 6408, 0x8ce0), (DEPTH, 0x81a6, 6402, 0x8d00)].into_iter().enumerate() {
            glActiveTexture(33984 + UNIT + i as u32);
            glBindTexture(3553, name);
            for (key, value) in [(10240, 9729), (10241, 9729), (10242, 33071), (10243, 33071)] {
                glTexParameteri(3553, key, if name == DEPTH && value == 9729 { 9728 } else { value });
            }
            glTexImage2D(3553, 0, format, SHEET.0, SHEET.1, 0, kind, 5126, std::ptr::null());
            glFramebufferTexture2D(FBO, at, 3553, name, 0);
        }
        assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "photograph of the player");
        glBindFramebuffer(FBO, before as u32);
        glActiveTexture(33984);
        glUseProgram(0);
        Self { program, fb }
    }

    /// Photograph the body onto the sheet, seen from where the camera is. Nothing if it is
    /// out of the picture, or so close that there is nothing to see but cloth.
    unsafe fn expose(&self, scene: &Scene, g: &Game, f: &Frame, who: &Sitter) -> Option<Sight> {
        let c = &f.camera;
        let side = V(c.right.0, 0., c.right.2).unit();
        let to = who.feet - c.eye;
        let up = c.up();
        // Any place as the camera sees it: right and up as parts of the picture, and ahead.
        let seen = |d: V| V(d.dot(c.right) / c.wide, d.dot(up) / c.tall, d.dot(c.forward));
        let ahead = to.flat().unit();
        let (mut low, mut high, mut near, mut away) = ([f32::MAX; 2], [f32::MIN; 2], f32::MAX, 0f32);
        for i in 0..8 {
            let pick = |bit: i32, a: f32, b: f32| if i & bit == 0 { a } else { b };
            let p = seen(to + side * pick(1, -0.62, 0.62) + Y * pick(2, -0.12, 2.25) + ahead * pick(4, -0.45, 0.45));
            if p.2 < 0.2 {
                return None;
            }
            for (k, x) in [p.0 / p.2, p.1 / p.2].into_iter().enumerate() {
                (low[k], high[k]) = (low[k].min(x), high[k].max(x));
            }
            (near, away) = (near.min(p.2), away.max(p.2));
        }
        if low[0] > 1. || low[1] > 1. || high[0] < -1. || high[1] < -1. {
            return None;
        }
        // One dot of the sheet for each of the picture, as long as it is large enough.
        let span = [high[0] - low[0], high[1] - low[1]];
        let dots = [span[0] * f.size.0 as f32 * 0.5, span[1] * f.size.1 as f32 * 0.5];
        let fit = (SHEET.0 as f32 / dots[0]).min(SHEET.1 as f32 / dots[1]).min(1.);
        let (w, h) = ((dots[0] * fit) as i32, (dots[1] * fit) as i32);

        let mut before = 0;
        glGetIntegerv(0x8ca6, &mut before);
        // Everything that is set below: viewport, masks, tests and the colour of nothing.
        glPushAttrib(0x800 | 0x4000 | 0x100 | 0x2000);
        glBindFramebuffer(FBO, self.fb);
        glViewport(0, 0, w, h);
        glDepthRange(0., 1.);
        glColorMask(1, 1, 1, 1);
        glDepthMask(1);
        glDepthFunc(513);
        glEnable(2929);
        glDisable(3042);
        glClearColor(0., 0., 0., 0.);
        glClear(16640);
        glMatrixMode(5889);
        glPushMatrix();
        glLoadIdentity();
        let (n, a) = ((near * 0.8).max(0.05) as f64, away as f64 * 1.2);
        let edge = |x: f32, slope: f32| (x * slope) as f64 * n;
        glFrustum(edge(low[0], c.wide), edge(high[0], c.wide), edge(low[1], c.tall), edge(high[1], c.tall), n, a);
        glMatrixMode(5888);
        stand(scene, g, who, c.eye);
        glMatrixMode(5889);
        glPopMatrix();
        glMatrixMode(5888);
        // In this order: the state that comes back includes the target's own draw buffer.
        glBindFramebuffer(FBO, before as u32);
        glPopAttrib();

        let used = [w as f32 / SHEET.0 as f32, h as f32 / SHEET.1 as f32];
        let map = |d: V| {
            let p = seen(d);
            let at = |k: usize, x: f32| (x - low[k] * p.2) / span[k] * used[k];
            V(at(0, p.0), at(1, p.1), p.2)
        };
        Some(Sight { eye: c.eye, feet: who.feet, side, far: to.len(), maps: [map(to), map(side), map(Y)] })
    }

    /// Print the pieces.
    unsafe fn print(&self, stream: &mut geometry::Stream, legacy: bool, sight: &Sight, f: &Frame, behind: u32, pieces: &[Piece]) {
        if pieces.is_empty() {
            return;
        }
        glUseProgram(self.program);
        let at = |name: &[u8]| glGetUniformLocation(self.program, name.as_ptr());
        for (name, m) in [(b"start\0".as_slice(), sight.maps[0]), (b"aside\0", sight.maps[1]), (b"upward\0", sight.maps[2])] {
            glUniform3f(at(name), m.0, m.1, m.2);
        }
        glUniform4f(at(b"lens\0"), 1. / f.size.0 as f32, 1. / f.size.1 as f32, f.size.1 as f32, f.plain as u8 as f32);
        bind(behind);
        // Dots of the display to a metre. The size of a dot in a sign follows the size of the
        // body and not that of the display: letters large enough to be read are cheap.
        let dots = f.size.1 as f32 * 0.5 / f.camera.tall / sight.far;
        let sign = (0.004 * dots).round().clamp(1., 2.);
        // How thick an outline is and how far the colours of a body are apart: a line of a
        // display that has 900 of them, in metres.
        let unit = (f.size.1 as f32 / 900.).max(1.) / dots;
        let batch = &mut stream.batch;
        for p in pieces {
            batch.normal(p.kind as u8 as f32, p.seed, p.ink);
            batch.tint([p.from[0], p.from[1], p.light, p.veil]);
            let [x0, y0, x1, y1] = p.to;
            let (tear, line) = match p.kind {
                Kind::Signs => (sign, p.line),
                Kind::Slice => (0., unit),
                Kind::Shard => (0., 0.),
                _ => (p.tear, p.line),
            };
            // The third corner of a splinter lies somewhere along its upper edge.
            let top = x0 + (x1 - x0) * p.seed;
            for (i, (x, y)) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].into_iter().enumerate() {
                let (mut x, y) = (x, y + p.lean[i / 2] * x);
                let (mut tear, mut line) = (tear, line);
                if p.kind == Kind::Slice {
                    // Where between its two cuts this is, from 0 to 1.
                    tear = ((y - p.lean[i / 2] * x - p.band[0]) / (p.band[1] - p.band[0])).clamp(0., 1.);
                } else if p.kind == Kind::Shard {
                    // How far from two of its sides, each from 0 to 1.
                    (tear, line) = [(1., 0.), (0., 1.), (0., 0.), (0., 0.)][i];
                    x = if i > 1 { top } else { x };
                }
                batch.tag([x, y, tear, line]);
                batch.vertex(sight.place(x, y));
            }
        }
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        stream.flush(legacy);
        glDepthMask(1);
        glUseProgram(0);
    }

    /// The figure while a jump is being aimed.
    /// `lens` is how many times larger things are than usual: what counts is how large the body
    /// is on the display.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn draw(&self, stream: &mut geometry::Stream, scene: &Scene, g: &Game, f: &Frame, who: &Sitter, behind: u32, lens: f32) {
        let (c, eye) = (&g.cipher, f.camera.eye);
        let real = (who.feet + Y * 0.9 - eye).len();
        let far = real * lens;
        // Whoever looks at it through a lens wants to see it, however large it gets.
        let much = apart(far).max(0.45 * apart(real));
        // Behind a menu time stands still, and an interrupt would stay for good.
        let burst = c.burst().filter(|_| !g.frozen() && !f.calm);
        let holes = holes(g, &f.camera, who.feet, !burst.is_some_and(|b| b.whole));
        let mut all;
        let fault = Fault::now(c, f.calm, g.frozen());
        if f.calm {
            // For eyes that flashes hurt (LIGHTNING / SOFT): the same slices from the button to
            // the jump, and they take half a second to appear.
            let there = if c.owed { 0. } else { (c.answer / 0.5).min(1.) };
            all = sliced(&fault, who.how, much * there * (0.45 + 0.35 * c.rest));
        } else {
            // While hand or feet move there is less of it, but it does not go away.
            all = sliced(&fault, who.how, much * (0.40 + 0.40 * c.rest));
            if let Some(b) = burst {
                let parts = scrambled(&b, who.how, far, room(&holes, height(who.how)));
                let left = |i: usize| chance(b.number.wrapping_mul(83).wrapping_add(i as u32)) < 0.12 + 0.88 * much;
                // It hits hard: the first picture of it is overexposed. Far away it is small,
                // and has to be brighter to be noticed at all.
                let hit = if b.since < 0.014 && !b.whole { 1.8 } else { 1. };
                let light = (0.35 + 0.65 * much + 0.8 * ((far - 5.) / 8.).clamp(0., 1.)) * hit;
                // Nobody is there and in slices at the same time. Close by, where an interrupt
                // has only a few pieces, the slices stay.
                if much > 0.6 {
                    all.clear();
                }
                all.extend(parts.into_iter().enumerate().filter(|(i, _)| much > 0. && left(*i)).map(|(_, p)| Piece { light: p.light * light, ..p }));
            }
            all = thinned(all, &f.camera, who.feet, c.key);
        }
        let all = self::cut(all, &holes);
        if all.is_empty() {
            return;
        }
        if let Some(sight) = self.expose(scene, g, f, who) {
            self.print(stream, scene.legacy, &sight, f, behind, &all);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const POSES: [Arrival; 4] = [Arrival::Landing, Arrival::Crouched, Arrival::Falling, Arrival::Hanging];

    fn burst(number: u32) -> cipher::Burst {
        cipher::Burst { number, since: 0.02, long: 0.05, whole: false, sure: None }
    }
    fn area(all: &[Piece]) -> f32 {
        all.iter().map(|p| (p.to[2] - p.to[0]) * (p.to[3] - p.to[1])).sum()
    }
    /// How much of the body's height is covered by something that shows the body.
    fn covered(all: &[Piece], tall: f32) -> f32 {
        let body = |k: Kind| matches!(k, Kind::Flesh | Kind::Signs);
        let at = |y: f32| all.iter().any(|p| body(p.kind) && p.to[1] <= y && p.to[3] > y);
        (0..200).filter(|i| at(tall * *i as f32 / 200.)).count() as f32 / 200.
    }

    /// Whatever breaks through stays around the body, and it is never all of it.
    #[test]
    fn interrupts_show_parts_of_the_body_where_it_stands() {
        for how in POSES {
            let tall = height(how);
            for n in 0..2000 {
                let all = scrambled(&burst(n), how, 3. + (n % 12) as f32, [0., tall]);
                assert!(!all.is_empty());
                assert_eq!(all, scrambled(&burst(n), how, 3. + (n % 12) as f32, [0., tall]));
                for p in &all {
                    let [l, b, r, t] = p.to;
                    assert!(l < r && b < t && l > -1.05 && r < 1.05 && b > -0.1 && t < tall + 0.4, "{p:?}");
                }
                assert!(covered(&all, tall) < 0.95, "{n}: all of {how:?}");
            }
        }
    }

    /// The same trick twice in a row would be noticed as a trick.
    #[test]
    fn neighbours_differ_and_every_way_has_its_turn() {
        let ways: Vec<Way> = (0..12_000).map(|n| Way::of(&burst(n), true)).collect();
        let same = ways.windows(2).filter(|w| w[0] == w[1]).count();
        assert!(same < 12_000 / 40, "{same} of 12000 like the one before");
        for (way, part) in [(Way::Blocks, 4), (Way::Signs, 2), (Way::Slabs, 2), (Way::Columns, 2), (Way::Lines, 1), (Way::Feet, 1)] {
            assert_eq!(ways.iter().filter(|w| **w == way).count(), part * 1000, "{way:?}");
        }
        // Nobody can see the feet: no use in showing them.
        assert!((0..100).all(|n| Way::of(&burst(n), false) != Way::Feet));
    }

    /// Most of the time somebody can be made out: a head where a head belongs, most of the body
    /// from top to bottom, and it is always cut somewhere. Yet it never covers what is behind it.
    #[test]
    fn between_the_interrupts_there_is_somebody_in_slices() {
        let tall = height(Arrival::Landing);
        for n in 0..500 {
            let mut c = Cipher { key: n / 50, ..Cipher::default() };
            c.lull(n as usize % 50, 0.);
            let all = sliced(&Fault::now(&c, false, false), Arrival::Landing, 1.);
            let slices: Vec<&Piece> = all.iter().filter(|p| p.kind == Kind::Slice).collect();
            assert!(all.iter().all(|p| matches!(p.kind, Kind::Slice | Kind::Shard | Kind::Air)));
            assert!(slices.iter().all(|p| p.veil < 0.5), "{n}: nobody can see through it");
            let high: f32 = slices.iter().map(|p| p.to[3] - p.to[1]).sum();
            assert!(high > 0.72 * tall, "{n}: only {high} m of it");
            // The slices with the head in them are close to their place.
            let head = slices.iter().filter(|p| p.to[3] > 0.93 * tall);
            assert!(head.clone().count() > 0 && head.clone().all(|p| p.from[0].abs() < 0.03), "{n}: no head");
            // Two have slipped far, and they do not have the same colour.
            let far: Vec<f32> = slices.iter().filter(|p| p.from[0].abs() > 0.08).map(|p| p.ink).collect();
            assert!(far.len() == 2 && far[0] != far[1], "{n}: {far:?}");
            assert!(all.iter().all(|p| p.to[0] > -0.8 && p.to[2] < 0.8));
            assert!(sliced(&Fault::now(&c, false, false), Arrival::Landing, 0.).is_empty());
        }
    }

    /// Something that moves all the time is a distraction, however faint it is.
    #[test]
    fn between_two_interrupts_it_holds_still() {
        let (mut pauses, mut steps) = (0, 0);
        for key in 1..30 {
            let mut c = Cipher { key, ..Cipher::default() };
            c.lull(3, 0.);
            let mut before: Option<(u32, Vec<Piece>)> = None;
            for _ in 0..1200 {
                (c.calm, c.age) = (c.calm + 1. / 120., c.age + 1. / 120.);
                let (number, since) = c.last();
                let now = sliced(&Fault::now(&c, false, false), Arrival::Landing, 1.);
                match &before {
                    // The first tenth of a second belongs to the interrupt itself.
                    Some((n, all)) if *n == number => {
                        assert!(!(0.11..1.).contains(&since) || *all == now, "after {since} s");
                        steps += (since > 0.11 && *all != now) as u32;
                    }
                    _ => pauses += 1,
                }
                before = Some((number, now));
            }
        }
        assert!(pauses > 500 && steps < pauses / 5, "{steps} changes in {pauses} pauses");
    }

    /// The option LIGHTNING / SOFT: from the button to the jump it is the same picture, however
    /// the hand moves.
    #[test]
    fn the_soft_version_never_changes() {
        let mut c = Cipher::default();
        let mut first: Option<Vec<Piece>> = None;
        for i in 0..6000 {
            let yaw = if i % 400 < 60 { c.yaw + 0.01 } else { c.yaw };
            c.follow(true, yaw, 0., O, 1. / 120.);
            let now = sliced(&Fault::now(&c, true, false), Arrival::Landing, 1.);
            assert!(now == *first.get_or_insert_with(|| now.clone()), "after {} s", c.age);
        }
    }

    /// Cutting a hole into a slanted slice leaves the rest of it where it was.
    #[test]
    fn a_hole_in_a_slice_leaves_its_edges_alone() {
        let p = Piece { kind: Kind::Slice, to: [-0.6, 1., 0.6, 1.4], lean: [0.1, -0.1], band: [1., 1.4], ..Piece::default() };
        let all = cut(vec![p], &[[-0.1, 1.15, 0.1, 1.25]]);
        assert_eq!(all.len(), 4);
        for q in &all {
            assert_eq!(q.lean[0] != 0., q.to[1] == 1.);
            assert_eq!(q.lean[1] != 0., q.to[3] == 1.4);
            assert_eq!(q.band, p.band);
        }
        // What is left in the middle stays out of the hole even where the edges are slanted.
        assert!(all.iter().all(|q| q.to[2] <= -0.1 || q.to[0] >= 0.1 || q.to[3] + 0.06 <= 1.15 + 1e-3 || q.to[1] - 0.06 >= 1.25 - 1e-3));
    }

    /// Whoever aims looks at the crosshair, so nothing is printed there.
    #[test]
    fn nothing_flickers_at_the_crosshair() {
        let mut g = Game::new();
        g.guards.clear();
        let eye = V(0., 1.6, 0.);
        for feet in [V(0., 0., -5.), V(1.2, 0., -8.), V(-0.4, 1., -12.)] {
            let way = (feet + Y * 0.4 - eye).unit();
            let (yaw, pitch) = (way.0.atan2(-way.2), way.1.asin());
            let camera = hall::Camera::new(eye, yaw, pitch, 1.6, 0.75);
            let holes = holes(&g, &camera, feet, true);
            assert_eq!(holes.len(), 1);
            let [l, b, r, t] = holes[0];
            assert!(l < 0. && r > 0. && b < 0.4 && t > 0.4, "{:?}", holes[0]);
            for n in 0..300 {
                let before = scrambled(&burst(n), Arrival::Landing, 6., [0., 1.84]);
                let after = cut(before.clone(), &holes);
                let clear = |p: &Piece| p.to[0] >= r - 1e-3 || p.to[2] <= l + 1e-3 || p.to[1] >= t - 1e-3 || p.to[3] <= b + 1e-3;
                assert!(after.iter().all(clear));
                assert!(area(&after) <= area(&before) + 1e-3);
            }
        }
    }

    /// Whoever aims straight ahead has the crosshair in the middle of a figure that is far
    /// away and small. There has to be something left of it on both sides, from the hood down
    /// to the mark, or nobody ever sees it in the most common aim of all.
    #[test]
    fn from_afar_there_is_enough_of_it_around_the_crosshair() {
        let mut g = Game::new();
        g.guards.clear();
        let (eye, tall) = (V(0., 1.6, 0.), height(Arrival::Landing));
        let body = |p: &Piece| matches!(p.kind, Kind::Flesh | Kind::Signs);
        // The body is about half a metre wide.
        let slim = |mut p: Piece| {
            (p.to[0], p.to[2]) = (p.to[0].max(-0.27), p.to[2].min(0.27));
            p
        };
        for pitch in -10..=3 {
            // As far as a Glitch goes, or where the floor gets in the way.
            let down = (-pitch as f32).to_radians();
            let far = if down > 0. { (eye.1 / down.tan()).min(11.) } else { 11. };
            let feet = V(0., 0., -far);
            let camera = hall::Camera::new(eye, 0., -down, 1.6, 0.75);
            let holes = holes(&g, &camera, feet, true);
            let free = room(&holes, tall);
            let whole = Piece { to: [-0.27, 0., 0.27, tall], ..Piece::default() };
            let left = area(&cut(vec![whole], &holes)) / area(&[whole]);
            assert!(left > 0.6, "{pitch} degrees: only {left} of it is free");
            let one = |n: u32| cut(scrambled(&burst(n), Arrival::Landing, far, free), &holes);
            let seen = |n: u32| one(n).into_iter().filter(body).map(slim).filter(|p| p.to[2] > p.to[0]).collect::<Vec<_>>();
            let shown = (0..300).map(|n| area(&seen(n)) / area(&[whole])).sum::<f32>() / 300.;
            assert!(shown > 0.33, "{pitch} degrees: an interrupt shows {shown} of it");
            // And most of them stand on the floor instead of hovering above it.
            let stands = (0..300).filter(|n| one(*n).iter().any(|p| body(p) && p.to[1] < 0.02)).count();
            assert!(stands > 230, "{pitch} degrees: only {stands} of 300 have feet");
            // Those that everybody sees always do, though torn slabs leave a crack below them.
            let sure = |n: u32| scrambled(&cipher::Burst { sure: Some(n), ..burst(n * 7) }, Arrival::Landing, far, [0., tall]);
            assert!((0..60).all(|n| sure(n).iter().any(|p| body(p) && p.to[1] < 0.05)));
        }
    }

    /// Where somebody else stands behind it, an interrupt moves to what is left of the body.
    #[test]
    fn an_interrupt_uses_the_part_of_the_body_that_is_free() {
        let tall = height(Arrival::Landing);
        assert_eq!(room(&[], tall), [0., tall]);
        // The crosshair alone is too small to make a difference.
        assert_eq!(room(&[[-0.3, 0.7, 0.3, 1.2]], tall), [0., tall]);
        assert_eq!(room(&[[-0.3, -0.1, 0.3, 1.0]], tall), [1.0, tall]);
        assert_eq!(room(&[[-0.3, 0.9, 0.3, 2.0]], tall), [0., 0.9]);
        // Beside the body, and all of it: no need to move, and no place to go.
        assert_eq!(room(&[[0.4, 0., 0.9, 1.8]], tall), [0., tall]);
        assert_eq!(room(&[[-0.4, 0., 0.4, 1.7]], tall), [0., tall]);
        for n in 0..400 {
            let all = scrambled(&burst(n), Arrival::Landing, 9., [1.0, tall]);
            let body = |p: &&Piece| matches!(p.kind, Kind::Flesh | Kind::Signs);
            assert!(all.iter().filter(body).all(|p| p.to[1] >= 0.99), "{n}");
        }
    }

    /// Whoever might shoot must not disappear behind a decoration.
    #[test]
    fn the_figure_leaves_room_for_people_behind_it() {
        let mut g = Game::new();
        g.guards.truncate(1);
        g.w.clear();
        let camera = hall::Camera::new(V(0., 1.6, 0.), 0., 0., 1.6, 0.75);
        let mut at = |p: V| {
            g.guards[0].b.p = p;
            let body = vec![Piece { to: [-0.3, 0., 0.3, 1.8], ..Piece::default() }];
            area(&cut(body.clone(), &holes(&g, &camera, V(0., 0., -6.), false))) / area(&body)
        };
        // Right behind it, in front of it, and far beside it.
        assert!(at(V(0., 0., -7.)) < 0.2);
        assert_eq!(at(V(0., 0., -3.)), 1.);
        assert_eq!(at(V(6., 0., -9.)), 1.);
    }

    /// It gets weaker when it fills the picture, not stronger.
    #[test]
    fn close_by_there_is_less_of_it() {
        assert_eq!((apart(1.3), apart(5.)), (0., 1.));
        assert!((0..40).all(|i| apart(1.5 + i as f32 * 0.1) <= apart(1.6 + i as f32 * 0.1)));
        // Nor is there any interrupt that fills it: they get smaller.
        let all = |far: f32| (0..400).map(move |n| scrambled(&burst(n), Arrival::Landing, far, [0., 1.84]));
        let mean = |far: f32| all(far).map(|p| covered(&p, 1.84)).sum::<f32>() / 400.;
        assert!(mean(2.7) < 0.8 * mean(5.), "{} and {}", mean(2.7), mean(5.));
    }
}
