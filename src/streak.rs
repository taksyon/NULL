//! The smear behind a fast blade.
//!
//! A camera would see the steel blurred along its way. The game takes sharp pictures, so
//! this draws the missing part: a thin skin between the edge now and the edge a few
//! hundredths of a second ago. hero.rs works out where the edge was (`Figure::streak`),
//! by posing the arm for those earlier moments. So it is always as long as it should be,
//! at every frame rate, and always lies exactly behind the steel.
use super::*;

extern "C" {
    fn glUniform1f(at: i32, value: f32);
}

/// One line across the smear: the edge at one moment, low on the blade and at the point,
/// and how fast the point was, 0..1.
#[derive(Clone, Copy)]
pub(super) struct Row {
    pub low: V,
    pub tip: V,
    pub fast: f32,
}
/// How many moments, and the seconds between two of them.
pub(super) const ROWS: usize = 9;
pub(super) const STEP: f32 = 0.0035;
/// The part of the edge that is drawn, in metres from the middle of the grip.
pub(super) const LOW: V = V(0., 0.290, 0.013);
pub(super) const TIP: V = V(0., 0.608, -0.012);

pub(super) struct Streak {
    program: u32,
    quality: i32,
    /// Blood on the steel, in metal.frag.
    blood: i32,
}
impl Streak {
    /// `metal` is the program that draws the blade.
    pub(super) unsafe fn load(metal: u32) -> Self {
        let program = compile(include_str!("world.vert"), include_str!("streak.frag"));
        Self {
            program,
            quality: glGetUniformLocation(program, b"quality\0".as_ptr()),
            blood: glGetUniformLocation(metal, b"blood\0".as_ptr()),
        }
    }
    /// How much blood is on the blade drawn next, 0..1. The program of the blade has to be
    /// the current one, and afterwards this has to be 0 again.
    pub(super) unsafe fn redden(&self, much: f32) {
        glUniform1f(self.blood, much);
    }
    /// Add it to the picture, over the finished blade. `rows` begin with the present.
    /// `light` is what the steel has to reflect here. Leaves no program behind.
    pub(super) unsafe fn draw(&self, stream: &mut geometry::Stream, legacy: bool, rows: &[Row], light: V, low: bool) {
        if rows.iter().all(|r| r.fast <= 0.) {
            return;
        }
        let last = (rows.len() - 1).max(1) as f32;
        for (i, pair) in rows.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let (u, v) = (i as f32 / last, (i + 1) as f32 / last);
            for (p, x, y, fast) in [(a.low, u, 0., a.fast), (a.tip, u, 1., a.fast), (b.tip, v, 1., b.fast), (b.low, v, 0., b.fast)] {
                let batch = &mut stream.batch;
                batch.tint([light.0, light.1, light.2, fast]);
                batch.tex(x, y, 0.);
                batch.vertex(p);
            }
        }
        glUseProgram(self.program);
        glUniform3f(self.quality, !low as u8 as f32, 0., 0.);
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
