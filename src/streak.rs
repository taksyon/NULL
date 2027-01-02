//! The smear behind a fast blade.
//!
//! A camera would see the steel blurred along its way. The game takes sharp pictures, so
//! this draws the missing part: a thin skin between the edge now and the edge a few
//! hundredths of a second ago. hero.rs works out where the edge was (`Figure::streak`),
//! by posing the arm for the very moments at which the clip has a pose of its own. So the way is
//! the one the hand really took, it is always as long as it should be, at every frame rate,
//! and always lies exactly behind the steel.
use super::*;

extern "C" {
    fn glUniform1f(at: i32, value: f32);
}

/// One line across the smear: the edge at one moment, low on the blade and at the point,
/// how fast the point was, 0..1, and how many seconds ago that was.
#[derive(Clone, Copy)]
pub(super) struct Row {
    pub low: V,
    pub tip: V,
    pub fast: f32,
    pub ago: f32,
}
/// How many moments there are at most, and the seconds between two of them. That is the beat
/// of the clips (FINE in tools/arm_right.py): in between the game goes straight from one pose
/// to the next, and moments in another beat would show every one of those corners.
pub(super) const ROWS: usize = 11;
pub(super) const STEP: f32 = 1. / 240.;
/// How old the oldest light is.
const LONG: f32 = (ROWS - 1) as f32 * STEP;
/// Lines drawn from one of those moments to the next. The point covers half a metre in a
/// picture, and the bend in its way has to look round.
const FINE: usize = 5;
/// The part of the edge that is drawn, in metres from the middle of the grip.
pub(super) const LOW: V = V(0., 0.170, 0.014);
pub(super) const TIP: V = V(0., 0.608, -0.012);

/// The moments to look at, `t` seconds into a cut: now, and then every pose the clip has had
/// just before, as seconds ago.
pub(super) fn moments(t: f32) -> impl Iterator<Item = f32> {
    let since = t - (t / STEP).floor() * STEP;
    // Two lines that nearly touch would make the curve between them wild.
    let first = if since < STEP * 0.25 { since + STEP } else { since };
    std::iter::once(0.).chain((0..ROWS - 1).map(move |i| first + i as f32 * STEP))
}

/// Only what is really fast leaves a trace: nothing at 5 m/s, everything at 20.
pub(super) fn only_fast(rows: &mut [Row]) {
    let last = rows.len().saturating_sub(2);
    for i in 0..rows.len() {
        let (a, b) = (rows[i.min(last)], rows[(i + 1).min(last + 1)]);
        let k = (((a.tip - b.tip).len() / (b.ago - a.ago).max(1e-4) - 5.) / 15.).clamp(0., 1.);
        rows[i].fast *= k * k * (3. - 2. * k);
    }
}

/// More lines in between, on a curve through all that are given. It knows that the first
/// piece is shorter than the others.
fn round(rows: &[Row]) -> Vec<Row> {
    let mut all = Vec::with_capacity(rows.len() * FINE);
    let last = rows.len().saturating_sub(1);
    // Which way and how fast it goes at one of the lines, from both neighbours.
    let speed = |i: usize, f: fn(&Row) -> V| {
        let pace = |i: usize| (f(&rows[i + 1]) - f(&rows[i])) * (1. / (rows[i + 1].ago - rows[i].ago));
        let span = |i: usize| rows[i + 1].ago - rows[i].ago;
        if last < 2 {
            return pace(0);
        }
        let k = i.clamp(1, last - 1);
        let (a, b, h, j) = (pace(k - 1), pace(k), span(k - 1), span(k));
        let middle = (a * j + b * h) * (1. / (h + j));
        // At both ends the bend goes on as it was.
        if i == 0 { a * 2. - middle } else if i == last { b * 2. - middle } else { middle }
    };
    for i in 0..last {
        let (a, b) = (rows[i], rows[i + 1]);
        let long = b.ago - a.ago;
        for k in 0..FINE {
            let t = k as f32 / FINE as f32;
            let (t2, t3) = (t * t, t * t * t);
            let through = |f: fn(&Row) -> V| {
                f(&a) * (2. * t3 - 3. * t2 + 1.) + speed(i, f) * (long * (t3 - 2. * t2 + t)) + f(&b) * (3. * t2 - 2. * t3) + speed(i + 1, f) * (long * (t3 - t2))
            };
            all.push(Row { low: through(|r| r.low), tip: through(|r| r.tip), fast: a.fast + (b.fast - a.fast) * t, ago: a.ago + long * t });
        }
    }
    all.extend(rows.last());
    all
}

pub(super) struct Streak {
    program: u32,
    quality: i32,
    /// Blood on the steel, in metal.frag.
    blood: i32,
    /// The light on a blade that is flipped, in metal.frag.
    whirl: i32,
}
impl Streak {
    /// `metal` is the program that draws the blade.
    pub(super) unsafe fn load(metal: u32) -> Self {
        let program = compile(include_str!("world.vert"), include_str!("streak.frag"));
        Self {
            program,
            quality: glGetUniformLocation(program, b"quality\0".as_ptr()),
            blood: glGetUniformLocation(metal, b"blood\0".as_ptr()),
            whirl: glGetUniformLocation(metal, b"whirl\0".as_ptr()),
        }
    }
    /// How much blood is on the blade drawn next, 0..1. The program of the blade has to be
    /// the current one, and afterwards this has to be 0 again.
    pub(super) unsafe fn redden(&self, much: f32) {
        glUniform1f(self.blood, much);
    }
    /// The light that the blade drawn next catches while it is flipped: how bright and where
    /// along it (arms::glint). Same conditions as `redden`. With little to spare and for
    /// somebody who wants no flashes, the whole blade is a little lighter for that moment
    /// and no bright place runs along it (CALM): told by a place below 0.
    pub(super) unsafe fn gleam(&self, (much, at): (f32, f32), quiet: bool) {
        const CALM: f32 = 0.3;
        if quiet {
            glUniform2f(self.whirl, much * CALM, -1.);
        } else {
            glUniform2f(self.whirl, much, at);
        }
    }
    /// Add it to the picture, over the finished blade. `rows` begin with the present.
    /// `light` is what the steel has to reflect here. Leaves no program behind.
    pub(super) unsafe fn draw(&self, stream: &mut geometry::Stream, legacy: bool, rows: &[Row], light: V, low: bool, calm: bool) {
        if rows.iter().all(|r| r.fast <= 0.) {
            return;
        }
        let rows = round(rows);
        for pair in rows.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (u, v) = ((a.ago / LONG).min(1.), (b.ago / LONG).min(1.));
            for (p, x, y, fast) in [(a.low, u, 0., a.fast), (a.tip, u, 1., a.fast), (b.tip, v, 1., b.fast), (b.low, v, 0., b.fast)] {
                let batch = &mut stream.batch;
                batch.tint([light.0, light.1, light.2, fast]);
                batch.tex(x, y, 0.);
                batch.vertex(p);
            }
        }
        glUseProgram(self.program);
        glUniform3f(self.quality, !low as u8 as f32, calm as u8 as f32, 0.);
        glEnable(3042);
        glBlendFunc(1, 1);
        glDepthMask(0);
        stream.flush(legacy);
        glDepthMask(1);
        glBlendFunc(770, 771);
        glDisable(3042);
        glUseProgram(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The smear is rounder than what it is made of, but goes through the same places and
    /// ends where the blade was. Whenever the picture happens to be taken.
    #[test]
    fn the_smear_follows_the_blade_on_a_round_way() {
        // Three degrees in a thousandth of a second, as in a real cut.
        let at = |ago: f32| V((ago * 52.).sin(), (ago * 52.).cos(), 0.);
        for i in 0..40 {
            let t = 0.09 + i as f32 * 0.00071;
            let rows: Vec<Row> = moments(t).map(|ago| Row { low: at(ago) * 0.3, tip: at(ago), fast: 1., ago }).collect();
            assert_eq!(rows.len(), ROWS);
            assert!(rows.windows(2).all(|r| r[1].ago - r[0].ago > STEP * 0.24), "{t}");
            assert!(rows[1..].iter().all(|r| ((t - r.ago) / STEP - ((t - r.ago) / STEP).round()).abs() < 0.01), "{t}: not a pose of the clip");
            let fine = round(&rows);
            assert_eq!(fine.len(), (ROWS - 1) * FINE + 1);
            for (i, r) in rows.iter().enumerate() {
                assert!((fine[i * FINE].tip - r.tip).len() < 1e-5);
            }
            assert!(fine.iter().all(|r| (r.tip - at(r.ago)).len() < 0.0015), "straight lines would be 0.006 off");
        }
    }
}
