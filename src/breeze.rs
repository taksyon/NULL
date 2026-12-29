//! Wind for small things that hang: washing on its lines, paper lanterns, the cloths in
//! the doors of Market Row.
//!
//! eastfront.rs builds each of them once, around the point it hangs from. Hall::hanging in
//! hall.rs draws them, tilted by what `lean` says. They share the way loads on a cable are
//! tilted (rigging.rs), so no shader had to learn anything new.
use super::*;
use geometry::Batch;

/// One thing on its hook.
pub(super) struct Hanging {
    pub hook: V,
    /// Which way it swings.
    pub way: V,
    /// How far it swings in a strong gust, in radians, and how quickly.
    pub far: f32,
    pub pace: f32,
    /// Its shape, relative to the hook.
    pub batch: Batch,
    /// Middle and radius when it hangs still.
    pub mid: V,
    pub radius: f32,
}
impl Hanging {
    pub fn new(hook: V, way: V, far: f32, pace: f32, draw: impl FnOnce(&mut fittings::Builder)) -> Self {
        let mut b = fittings::Builder::default();
        draw(&mut b);
        let mut batch = Batch::default();
        let (mut low, mut high) = (hook, hook);
        for cell in b.cells.into_values() {
            low = V(low.0.min(cell.low.0), low.1.min(cell.low.1), low.2.min(cell.low.2));
            high = V(high.0.max(cell.high.0), high.1.max(cell.high.1), high.2.max(cell.high.2));
            batch.append(cell.batch, hook * -1.);
        }
        Self { hook, way: way.flat().unit(), far, pace, batch, mid: (low + high) * 0.5, radius: (high - low).len() * 0.5 }
    }
    /// Where `down` is for it at this moment. `passer` and `speed` belong to the player:
    /// whoever runs through a cloth takes it along.
    pub fn lean(&self, clock: f32, passer: V, speed: V) -> V {
        let seed = self.hook.0 * 1.7 + self.hook.2 * 2.3;
        // Gusts travel along the street. Between them everything only trembles.
        let gust = (clock * 0.43 - self.hook.2 * 0.11 + self.hook.0 * 0.07).sin() * 0.5 + 0.5;
        let t = clock * self.pace + seed;
        let swing = t.sin() * 0.62 + (t * 1.73 + seed).sin() * 0.26 + (t * 0.31).sin() * 0.12;
        let mut angle = self.far * (0.22 + 0.78 * gust * gust) * swing;
        let near = 1. - ((passer - self.mid).len() / (self.radius + 0.9)).min(1.);
        angle += (speed.dot(self.way) * 0.09).clamp(-0.6, 0.6) * near * near * (3. - 2. * near);
        let (s, c) = angle.sin_cos();
        self.way * s - Y * c
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cloth() -> Hanging {
        Hanging { hook: V(9., 4., 9.), way: X, far: 0.1, pace: 1.6, batch: Batch::default(), mid: V(9., 3.3, 9.), radius: 0.8 }
    }

    #[test]
    fn washing_moves_gently_and_never_jumps() {
        let h = cloth();
        let mut last = h.lean(0., O, O);
        let mut most = 0f32;
        for i in 1..120 * 60 {
            let now = h.lean(i as f32 / 120., O, O);
            assert!((now.len() - 1.).abs() < 1e-4 && now.1 < -0.99);
            assert!((now - last).len() < 0.004);
            most = most.max(now.0.abs());
            last = now;
        }
        assert!(most > 0.05 && most < 0.11, "{most}");
    }
    #[test]
    fn whoever_runs_through_a_cloth_takes_it_along() {
        let h = cloth();
        let still = h.lean(3., O, O);
        let run = h.lean(3., h.mid, X * 7.);
        assert!(run.0 > still.0 + 0.3 && run.1 < -0.7);
        assert_eq!(h.lean(3., V(20., 0., 9.), X * 7.), still);
    }
}
