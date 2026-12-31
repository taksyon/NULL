//! Which pieces of scenery lie wholly behind one flat wall, so that not even a question about them is needed.
//!
//! The graphics card finds out which chunks of scenery are hidden (hidden.rs), but its answer
//! is a picture or two old. So a chunk it called hidden is still handed over in every picture,
//! with its lamps and all, on condition that the card finds it hidden again. Seen from the
//! street that is every room of the tower and of the houses: more than four hundred chunks,
//! two thirds of the work, for nothing.
//!
//! For most of them plain geometry gives the answer at once. A wall of the level is a box. Cut
//! through its middle it is a rectangle, and all walls cut by the same plane make a `Plate`.
//! Seen from the eye a chunk throws a shadow on that plane. If the rectangles cover all of the
//! shadow, no line from the eye reaches the chunk, and it is left out: no question, no
//! distances, no lamps. That is exact, not a guess from a few lines of sight, so nothing can
//! turn up late. `storeys.rs` does the same for floors.
use super::*;

/// Walls that meet may miss each other by the last digit of a number. So each wall counts as
/// this much larger, in metres, and every shadow as twice that much larger: together that
/// hides less than the truth, never more.
const JOINT: f32 = 0.001;
/// A plate has to hold this many square metres of wall to be worth asking.
const WORTH: f32 = 40.;
/// So many plates are tried anew for a chunk in one picture. The others get their turn in the next ones.
const TRIES: usize = 2;

/// All walls that one upright plane cuts through.
struct Plate {
    /// 0: the plane lies across x, 2: across z.
    axis: usize,
    at: f32,
    /// What it covers at most: from, to along the other level direction, then from, to in height.
    reach: [f32; 4],
    walls: Vec<[f32; 4]>,
}

fn get(v: V, axis: usize) -> f32 {
    [v.0, v.1, v.2][axis]
}

fn plates() -> &'static [Plate] {
    static ALL: std::sync::OnceLock<Vec<Plate>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| build(&level().w))
}

/// Only what never moves, never breaks and cannot be looked through.
fn solid(b: &Block) -> bool {
    matches!(b.kind, Kind::Concrete | Kind::Panel | Kind::Marble | Kind::Carpet | Kind::Wood | Kind::Tile | Kind::Brick)
}

fn build(blocks: &[Block]) -> Vec<Plate> {
    let mut out = Vec::new();
    for axis in [0, 2] {
        let across = 2 - axis;
        let large = |b: &&Block| solid(b) && get(b.h, across) >= 0.5 && b.h.1 >= 0.5;
        // Every wall offers the plane through its middle. Walls of one front share it.
        let mut places: Vec<i32> = blocks.iter().filter(large).map(|b| (get(b.p, axis) * 50.).round() as i32).collect();
        places.sort();
        places.dedup();
        for place in places {
            let at = place as f32 / 50.;
            let mut walls: Vec<[f32; 4]> = blocks
                .iter()
                .filter(large)
                // The plane has to pass well inside the wall, or it would hide what stands in front of it.
                .filter(|b| (get(b.p, axis) - at).abs() < get(b.h, axis) - 0.011)
                .map(|b| [get(b.p, across) - get(b.h, across) - JOINT, get(b.p, across) + get(b.h, across) + JOINT, b.p.1 - b.h.1 - JOINT, b.p.1 + b.h.1 + JOINT])
                .collect();
            let area: f32 = walls.iter().map(|w| (w[1] - w[0]) * (w[3] - w[2])).sum();
            if area < WORTH {
                continue;
            }
            // The largest first: mostly one of them is enough.
            walls.sort_by(|a, b| ((b[1] - b[0]) * (b[3] - b[2])).total_cmp(&((a[1] - a[0]) * (a[3] - a[2]))));
            let reach = walls.iter().fold([f32::MAX, f32::MIN, f32::MAX, f32::MIN], |r, w| [r[0].min(w[0]), r[1].max(w[1]), r[2].min(w[2]), r[3].max(w[3])]);
            out.push(Plate { axis, at, reach, walls });
        }
    }
    out
}

/// Do the walls cover all of this area?
fn covered(area: [f32; 4], walls: &[[f32; 4]]) -> bool {
    if area[1] <= area[0] || area[3] <= area[2] {
        return true;
    }
    for (k, w) in walls.iter().enumerate() {
        if w[0] >= area[1] || w[1] <= area[0] || w[2] >= area[3] || w[3] <= area[2] {
            continue;
        }
        // What this wall leaves over has to be covered by the others: the strips beside it,
        // and between them the ones below and above it.
        let rest = &walls[k + 1..];
        let (from, to) = (area[0].max(w[0]), area[1].min(w[1]));
        return covered([area[0], w[0], area[2], area[3]], rest)
            && covered([w[1], area[1], area[2], area[3]], rest)
            && covered([from, to, area[2], w[2]], rest)
            && covered([from, to, w[3], area[3]], rest);
    }
    false
}

impl Plate {
    /// Does it stand between the eye and all of the box, and cover it?
    fn hides(&self, eye: V, low: V, high: V) -> bool {
        let (e, a, b) = (get(eye, self.axis), get(low, self.axis), get(high, self.axis));
        let near = if e < self.at { a } else { b };
        // Eye and box on different sides, and neither of them close to the plane.
        if (self.at - e) * (near - self.at) <= 0. || (self.at - e).abs() < 0.05 || (near - self.at).abs() < 0.05 {
            return false;
        }
        let across = 2 - self.axis;
        let (eu, up) = (get(eye, across), self.at - e);
        // The shadow of the box on the plane, with the eye as the lamp.
        let mut area = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
        for depth in [a, b] {
            let k = up / (depth - e);
            for u in [get(low, across), get(high, across)] {
                let u = eu + (u - eu) * k;
                area[0] = area[0].min(u);
                area[1] = area[1].max(u);
            }
            for y in [low.1, high.1] {
                let y = eye.1 + (y - eye.1) * k;
                area[2] = area[2].min(y);
                area[3] = area[3].max(y);
            }
        }
        let area = [area[0] - 2. * JOINT, area[1] + 2. * JOINT, area[2] - 2. * JOINT, area[3] + 2. * JOINT];
        let r = &self.reach;
        area[0] >= r[0] && area[1] <= r[1] && area[2] >= r[2] && area[3] <= r[3] && covered(area, &self.walls)
    }
}

/// Is the box between `low` and `high` behind one of the plates, seen from `eye`?
#[cfg(test)]
fn hides(eye: V, low: V, high: V) -> bool {
    plates().iter().any(|p| p.hides(eye, low, high))
}

/// Remembers for one camera which plate hid which chunk, because it mostly does so again.
#[derive(Default)]
pub(super) struct Behind {
    /// For every chunk the number of its plate plus one.
    last: std::cell::RefCell<Vec<u16>>,
    turn: std::cell::Cell<usize>,
}
impl Behind {
    /// Take out of `list` what stands behind a wall. `boxes` holds the box of every chunk,
    /// `asks` tells which ones are worth the trouble.
    pub(super) fn sift(&self, eye: V, list: &mut Vec<usize>, boxes: impl Fn(usize) -> (V, V), asks: impl Fn(usize) -> bool) {
        let plates = plates();
        if plates.is_empty() {
            return;
        }
        let mut last = self.last.borrow_mut();
        let turn = self.turn.get();
        self.turn.set(turn.wrapping_add(TRIES));
        list.retain(|&i| {
            if !asks(i) {
                return true;
            }
            if last.len() <= i {
                last.resize(i + 1, 0);
            }
            let (low, high) = boxes(i);
            if last[i] > 0 && plates[last[i] as usize - 1].hides(eye, low, high) {
                return false;
            }
            last[i] = 0;
            for n in 0..TRIES {
                let k = (turn + i + n) % plates.len();
                if plates[k].hides(eye, low, high) {
                    last[i] = k as u16 + 1;
                    return false;
                }
            }
            true
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall(p: V, h: V) -> Block {
        Block { p, h, kind: Kind::Concrete }
    }

    #[test]
    fn two_walls_side_by_side_hide_what_one_alone_does_not() {
        // A front along x at z = -10, in two halves that meet at x = 0.
        let left = wall(V(-5., 5., -10.), V(5., 5., 0.2));
        let right = wall(V(5., 5., -10.), V(5., 5., 0.2));
        let eye = V(0., 1.6, 0.);
        let (low, high) = (V(-1., 0.5, -14.), V(1., 2.5, -12.));
        let both = build(&[left, right]);
        assert!(both.iter().any(|p| p.hides(eye, low, high)));
        let one = build(&[left]);
        assert!(!one.iter().any(|p| p.hides(eye, low, high)), "half of it shows beside the wall");
    }

    #[test]
    fn a_doorway_in_the_wall_shows_what_is_behind() {
        // The same front with an opening one metre wide and two high.
        let parts = [
            wall(V(-5.25, 5., -10.), V(4.75, 5., 0.2)),
            wall(V(5.25, 5., -10.), V(4.75, 5., 0.2)),
            wall(V(0., 6., -10.), V(0.5, 4., 0.2)),
        ];
        let plates = build(&parts);
        let eye = V(0., 1.6, 0.);
        assert!(!plates.iter().any(|p| p.hides(eye, V(-1., 0.5, -14.), V(1., 2.5, -12.))), "seen through the door");
        assert!(plates.iter().any(|p| p.hides(eye, V(4., 0.5, -14.), V(6., 2.5, -12.))), "this one stands beside the door");
        // From further to the left the line through the door reaches it.
        assert!(!plates.iter().any(|p| p.hides(V(-3., 1.6, -9.), V(4., 0.5, -14.), V(6., 2.5, -12.))));
    }

    #[test]
    fn nothing_in_front_of_a_wall_or_in_it_is_hidden() {
        let plates = build(&[wall(V(0., 5., -10.), V(10., 5., 0.2))]);
        let eye = V(0., 1.6, 0.);
        assert!(!plates.iter().any(|p| p.hides(eye, V(-1., 0., -6.), V(1., 2., -4.))));
        assert!(!plates.iter().any(|p| p.hides(eye, V(-1., 0., -11.), V(1., 2., -9.))), "the wall runs through it");
        assert!(!plates.iter().any(|p| p.hides(eye, V(-1., 0., -30.), V(1., 40., -28.))), "it is taller than the wall");
    }

    /// The level itself: whatever is called hidden has no clear line to any of its corners,
    /// middles of edges and faces, from wherever somebody may stand.
    #[test]
    fn no_line_of_sight_reaches_what_the_plates_of_the_level_hide() {
        let l = level();
        let posts: Vec<V> = l.cast.iter().flat_map(|c| &c.route).map(|post| post.p + Y * 1.62).collect();
        let (mut hidden, mut all) = (0, 0);
        for (n, eye) in posts.iter().enumerate().step_by(7) {
            for b in l.w.iter().skip(n % 13).step_by(13) {
                let (low, high) = (b.p - b.h, b.p + b.h);
                all += 1;
                if !hides(*eye, low, high) {
                    continue;
                }
                hidden += 1;
                for k in 0..27 {
                    let corner = V((k % 3) as f32 - 1., (k / 3 % 3) as f32 - 1., (k / 9) as f32 - 1.);
                    let p = b.p + V(corner.0 * b.h.0, corner.1 * b.h.1, corner.2 * b.h.2);
                    let (way, far) = ((p - *eye).unit(), (p - *eye).len() - 0.01);
                    assert!(l.w.iter().any(|w| solid(w) && w.ray(*eye, way) < far), "{p:?} of {b:?} is in view from {eye:?}");
                }
            }
        }
        println!("{hidden} of {all} boxes hidden by {} plates", plates().len());
        assert!(hidden * 10 > all, "only {hidden} of {all} boxes are hidden");
    }
}
