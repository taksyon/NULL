//! Which things stand behind the walls and floors of the tower, so that nobody has to draw them.
//!
//! The graphics card finds out by itself which walls are hidden behind others (hidden.rs). Cups,
//! chairs and boxes are far more in number, and each of them is a request of its own. So a few
//! lines of sight are drawn here, from the eye past the thing on all sides. If every one of them
//! ends in a wall or in a floor, the thing is left out until the eye has moved on a little.
//! That also holds for what stands outside: nobody in the lobby sees the tyres in the street
//! behind the tower.
//! The houses at the start do the same with their own walls (`eastside::hides`).
use super::*;

/// The tower is cut into slices of this height, or every line would have to ask every wall.
const SLICE: f32 = 5.;
const SLICES: usize = 7;
fn slice(y: f32) -> usize {
    ((y / SLICE).max(0.) as usize).min(SLICES - 1)
}
/// The walls and floors in each slice. They never move.
static WALLS: std::sync::OnceLock<[Vec<Block>; SLICES]> = std::sync::OnceLock::new();
fn walls() -> &'static [Vec<Block>; SLICES] {
    WALLS.get_or_init(|| {
        let mut out = [const { Vec::new() }; SLICES];
        for b in &level().w {
            // Nothing that can be looked through, that opens, or that only lies on a wall.
            let solid = matches!(b.kind, Kind::Concrete | Kind::Panel | Kind::Marble | Kind::Carpet | Kind::Wood | Kind::Tile | Kind::Brick);
            let thin = b.h.0.min(b.h.1).min(b.h.2) < 0.035;
            if solid && !thin && b.h.0.max(b.h.2) > 0.9 && inside(b.p) {
                for list in &mut out[slice(b.p.1 - b.h.1)..=slice(b.top())] {
                    list.push(*b);
                }
            }
        }
        out
    })
}

/// Does this place lie in the tower?
pub(super) fn inside(p: V) -> bool {
    p.0.abs() < 19. && (-71.5..-33.).contains(&p.2) && (-0.4..30.).contains(&p.1)
}

/// Does the tower stand between the eye and something, so that one cannot see it? The thing
/// may be inside, in the street behind the tower or in the tunnels below its floor.
pub(super) fn between(eye: V, p: V, radius: f32) -> bool {
    let tower = Block { p: V(0., 14.8, -52.25), h: V(19., 15.2, 19.25), kind: Kind::Concrete };
    let far = (p - eye).len();
    far > 0.1 && tower.ray(eye, (p - eye) * (1. / far)) < far && hides(eye, p, radius)
}

/// Do its walls hide something of this size? The lines pass it at a distance greater than the
/// eye moves until somebody asks again, so that nothing turns up late.
pub(super) fn hides(eye: V, p: V, radius: f32) -> bool {
    let near = &walls()[slice(eye.1.min(p.1))..=slice(eye.1.max(p.1))];
    // Mostly one and the same wall stops them all.
    let mut last: Option<Block> = None;
    let mut stopped = |from: V, q: V| {
        let (way, far) = ((q - from).unit(), (q - from).len() - 0.01);
        if !last.is_some_and(|w| w.ray(from, way) < far) {
            last = near.iter().flatten().find(|w| w.ray(from, way) < far).copied();
        }
        last.is_some()
    };
    let to = (p - eye).flat();
    let side = V(-to.2, 0., to.0).unit();
    // Two rings, because a gap between two walls can be narrow.
    let ring = |wide: f32, n: i32| {
        let (s, c) = (n as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        p + (side * c + Y * s) * wide
    };
    stopped(eye, p)
        && (0..8).all(|n| stopped(eye, ring(radius + 0.4, n)))
        && (0..8).all(|n| stopped(eye, ring(radius * 0.5 + 0.1, n)))
        // Around the edge of a wall or a window right beside the eye a small step shows a lot,
        // the more the further away it is.
        && [-0.3, 0.3].iter().all(|step| [0., radius, -radius].iter().all(|out| stopped(eye + side * *step, p + side * *out)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many things the walls hide from everybody who stands at `posts`, how many of those a
    /// step to the side would show, and how many were asked about.
    fn tried(posts: &[V], things: fn(V) -> bool) -> (usize, usize, usize) {
        let l = level();
        let everything: Vec<Block> = walls().iter().flatten().copied().collect();
        let (mut hidden, mut wrong, mut all) = (0, 0, 0);
        for (i, foot) in posts.iter().enumerate() {
            let eye = *foot + Y * 1.62;
            for t in l.things.iter().skip(i % 5).step_by(5).filter(|t| things(t.p) && (t.p - eye).len() < 75.) {
                let b = t.bounds();
                all += 1;
                if (b.p - eye).len() < 6. || !between(eye, b.p, b.h.len()) {
                    continue;
                }
                hidden += 1;
                let step = V((i as f32 * 2.4).sin(), 0., (i as f32 * 2.4).cos()) * 0.3;
                let seen = (0..27).any(|k| {
                    let corner = V((k % 3) as f32 - 1., (k / 3 % 3) as f32 - 1., (k / 9) as f32 - 1.);
                    clear(&everything, eye + step, b.p + V(corner.0 * b.h.0, corner.1 * b.h.1, corner.2 * b.h.2) * 0.98)
                });
                wrong += seen as usize;
                if seen { println!("WRONG {:?} at {:?} r {:.2} from {:?} d {:.1}", t.item, b.p, b.h.len(), eye, (b.p - eye).len()); }
            }
        }
        println!("{hidden} of {all} things hidden, {wrong} of them wrongly");
        (hidden, wrong, all)
    }

    /// Wherever somebody stands: in the tower, or outside.
    fn posts(indoors: bool) -> Vec<V> {
        level().cast.iter().flat_map(|c| &c.route).map(|post| post.p).filter(|p| inside(*p) == indoors && p.1 > -1.).collect()
    }

    #[test]
    fn what_the_walls_hide_cannot_be_seen_from_a_step_away_either() {
        let (hidden, wrong, all) = tried(&posts(true), inside);
        assert!(hidden * 2 > all, "only {hidden} of {all} things are left out");
        assert!(wrong * 500 < hidden, "{wrong} of {hidden} hidden things can be seen");
    }

    #[test]
    fn the_tower_hides_the_street_behind_it_and_the_tunnels_below() {
        let outside = |p: V| !inside(p);
        let (hidden, wrong, all) = tried(&posts(true), outside);
        assert!(hidden * 2 > all, "only {hidden} of {all} things outside are left out");
        assert!(wrong * 500 < hidden, "{wrong} of {hidden} hidden things can be seen from the tower");
        // And from the street one does not see through it either. The step to the side depends on the place
        // of a thing in the list, so four or five slivers in 2000, all more than fifty metres away, come
        // and go whenever something new is put anywhere.
        let (hidden, wrong, _) = tried(&posts(false), outside);
        assert!(hidden > 0 && wrong * 330 < hidden, "{wrong} of {hidden} hidden things can be seen from outside");
    }
}
