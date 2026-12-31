//! Shadows of people, crates, drones and hanging loads in the light of lamps.
//!
//! Once per picture, everybody near the camera is turned into a handful of tapered
//! rods: shins, thighs, back, shoulders, arms, head. They come from the same bones the
//! body is drawn with, so a shadow swings its arms and lies down when its owner does.
//! The rods go to the graphics card as a small texture, one row per body. For every
//! draw call a few rows are picked (`near`), and shades.glsl works out for every spot
//! how much of a lamp is hidden behind them. No picture of the scene from the lamp is
//! needed, and nothing has jagged edges. Rods are too coarse for the shadow of an arm on its
//! own chest: that one is in ownshade.rs, and what a shot or an explosion throws in flashshade.rs.
//!
//! This is only about the picture. How well guards see the player is decided by
//! `light_at` and does not know about these shadows.
use super::*;
use std::cell::RefCell;

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glTexImage2D(k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8);
    fn glUniform1i(loc: i32, i: i32);
}
/// Bodies that throw shadows on one thing. Must match CROWD in shades.glsl.
pub(super) const CROWD: usize = 8;
/// Size of the texture: two texels per rod and one in front, and one row per body.
/// Must match LIMBS_WIDE and LIMBS_HIGH in shades.glsl.
const WIDE: usize = 40;
const HIGH: usize = 40;
/// Texture unit and fixed name.
const UNIT: u32 = slots::SHADES.unit;
const NAME: u32 = slots::SHADES.name;
/// Beyond this many metres nobody throws a shadow. It fades out before that.
const FAR: f32 = 42.;

/// One end of a rod: where, and how thick. Below zero: another rod goes on from here.
pub(super) type End = (V, f32);
/// A piece of a body, thick at both ends in its own way.
pub(super) type Rod = [End; 2];

/// Something that throws a shadow.
struct Caster {
    /// A ball around everything.
    mid: V,
    ball: f32,
    /// Where its owner is. A body on the floor has its middle far from its feet.
    root: V,
    row: usize,
    square: bool,
}
thread_local! {
    /// The rods of everybody in this picture and how much of a shadow is left of them.
    static BODIES: RefCell<Vec<(Vec<Rod>, f32)>> = const { RefCell::new(Vec::new()) };
    static CASTERS: RefCell<Vec<Caster>> = const { RefCell::new(Vec::new()) };
}

/// The ball around some rods.
pub(super) fn around(rods: &[Rod]) -> (V, f32) {
    let ends = || rods.iter().flatten();
    let least = ends().fold(V(9e9, 9e9, 9e9), |m, (p, _)| V(m.0.min(p.0), m.1.min(p.1), m.2.min(p.2)));
    let most = ends().fold(V(-9e9, -9e9, -9e9), |m, (p, _)| V(m.0.max(p.0), m.1.max(p.1), m.2.max(p.2)));
    let mid = (least + most) * 0.5;
    (mid, ends().map(|(p, r)| (*p - mid).len() + r.abs()).fold(0., f32::max).min(7.9))
}

/// Everything that throws a shadow, collected for one picture.
struct Shelf {
    texels: Vec<[f32; 4]>,
    list: Vec<Caster>,
    eye: V,
}
impl Shelf {
    /// A row for something at `p`, or nothing if it is too far away or all are taken.
    fn fade(&self, p: V) -> Option<f32> {
        let left = ((FAR - closer::looks((p - self.eye).len())) / 10.).min(1.);
        (left > 0. && self.list.len() < HIGH).then_some(left)
    }
    fn body(&mut self, root: V, rods: &[Rod], left: f32) {
        let rods = &rods[..rods.len().min((WIDE - 1) / 2)];
        if rods.is_empty() || self.list.len() >= HIGH {
            return;
        }
        let (mid, ball) = around(rods);
        let row = self.list.len();
        let at = row * WIDE;
        self.texels[at] = [rods.len() as f32, left, 0., 0.];
        for (n, (p, r)) in rods.iter().flatten().enumerate() {
            self.texels[at + 1 + n] = [p.0, p.1, p.2, *r];
        }
        self.list.push(Caster { mid, ball, root, row, square: false });
    }
    fn square(&mut self, mid: V, half: V, turn: f32) {
        let Some(left) = self.fade(mid) else { return };
        let row = self.list.len();
        let at = row * WIDE;
        self.texels[at] = [1., left, 0., 0.];
        self.texels[at + 1] = [mid.0, mid.1, mid.2, 0.];
        self.texels[at + 2] = [half.0, half.1, half.2, turn];
        self.list.push(Caster { mid, ball: half.len().min(7.9), root: mid, row, square: true });
    }
}

/// Look up who is around and send their shapes to the graphics card. Once per picture,
/// before anything is drawn. `rods` turns a person into rods.
pub(super) unsafe fn prepare(g: &Game, eye: V, actors: &[stage::Actor], cast: Option<&actor::Cast>, figure: &actor::hero::Figure) {
    let mut shelf = Shelf { texels: vec![[0.; 4]; WIDE * HIGH], list: Vec::new(), eye };
    // Blackout turns the player into a hologram, and that stops no light.
    let there = 1. - g.veil.gone();
    let mut bodies = Vec::new();
    let mut body = |shelf: &mut Shelf, root: V, rods: Vec<Rod>, left: f32| {
        shelf.body(root, &rods, left);
        bodies.push((rods, left));
    };
    if there > 0. {
        match cast.filter(|c| c.has_player()) {
            Some(_) => body(&mut shelf, g.b.p, figure.rods(), there),
            None => body(&mut shelf, g.b.p, upright(g.b.p, g.stance().1 * 2.), there),
        }
    }
    let mut people: Vec<&stage::Actor> = actors.iter().filter(|a| closer::looks((a.p - eye).len()) < FAR).collect();
    people.sort_by(|a, b| (a.p - eye).len().total_cmp(&(b.p - eye).len()));
    // Leave some rows for things.
    people.truncate(HIGH - 16);
    for a in people {
        let Some(mut left) = shelf.fade(a.p) else { continue };
        if a.slung() {
            // Whoever is carried shares the player's veil.
            left *= there;
        }
        match cast {
            Some(cast) => body(&mut shelf, a.p, cast.rods(a), left),
            None => body(&mut shelf, a.p, upright(a.p, 1.8), left),
        }
    }
    BODIES.set(bodies);
    for v in g.guards.iter().filter(|v| v.role == Role::Drone && v.up()) {
        if let Some(left) = shelf.fade(v.b.p) {
            shelf.body(v.b.p, &drone(v.b.p + Y * 0.3, v.face.0.atan2(v.face.2)), left);
        }
    }
    for b in &g.boxes {
        shelf.square(b.p + Y * BOX.1, BOX, 0.);
    }
    for (rig, s) in crate::loads::RIGS.iter().zip(&g.slings) {
        // The chandelier is only thin wire.
        if s.hold != crate::loads::Hold::Down && rig.what != crate::loads::Load::Chandelier {
            shelf.square(g.w[s.block].p, rig.half * 0.9, 0.);
        }
    }
    glActiveTexture(33984 + UNIT);
    glBindTexture(3553, NAME);
    // Four numbers per texel, at full precision, never blurred.
    glTexImage2D(3553, 0, 0x8814, WIDE as i32, HIGH as i32, 0, 6408, 0x1406, shelf.texels.as_ptr().cast());
    for (key, value) in [(10240, 9728), (10241, 9728), (10242, 33071), (10243, 33071)] {
        glTexParameteri(3553, key, value);
    }
    glActiveTexture(33984);
    CASTERS.set(shelf.list);
}

/// Everybody in this picture as rods, with how much of their shadow is left.
pub(super) fn bodies(mut each: impl FnMut(&[Rod], f32)) {
    BODIES.with_borrow(|all| all.iter().for_each(|(rods, left)| each(rods, *left)));
}

/// Tell a program where the texture is. It has to be the current one.
pub(super) unsafe fn plug(program: u32) {
    glUniform1i(glGetUniformLocation(program, b"rodMap\0".as_ptr()), UNIT as i32);
}

/// Could a ball around `mid` throw a shadow from the lamp at `lamp` onto something?
/// `gap` says how far a point is from that. Follow the shadow away from the lamp: it gets
/// wider in proportion to its way. How far its edge is from the thing first falls and then
/// rises, so the smallest distance is quickly found by cutting the way into thirds.
fn shaded(lamp: V, reach: f32, mid: V, ball: f32, gap: impl Fn(V) -> f32) -> bool {
    let way = mid - lamp;
    let far = way.len();
    if far <= ball * 1.05 {
        return true;
    }
    if far - ball > reach {
        return false;
    }
    let edge = |s: f32| gap(lamp + way * s) - ball * s;
    // From the near side of the ball to where the light ends.
    let (mut a, mut b) = (1. - ball / far, (reach + ball) / far);
    for _ in 0..14 {
        let (p, q) = (a + (b - a) / 3., b - (b - a) / 3.);
        let (x, y) = (edge(p), edge(q));
        if x.min(y) <= 0. {
            return true;
        }
        // Most shadows pass by with room to spare, and the first look already shows it: one
        // step along the way brings the edge no closer than the step and the growing width.
        if x.min(y) - (far + ball) * (b - a) / 3. > 0.1 {
            return false;
        }
        if x < y { b = q } else { a = p }
    }
    // A little to be on the safe side, for what the search has not cut away.
    edge((a + b) * 0.5) < 0.05
}

/// The bodies whose shadows can fall on a place, for the `crowd` uniform, and for each of
/// the lamps there whether any of them is in its way.
pub(super) fn near(eye: V, light: &lamps::Light, lamps: &[usize], shining: impl Fn(usize) -> bool) -> ([[f32; 4]; CROWD], [f32; lamps::LAMPS]) {
    let mut out = [[0f32; 4]; CROWD];
    let mut busy = [0f32; lamps::LAMPS];
    if light.wide <= 0. {
        return (out, busy);
    }
    // A lamp is as wide as in `pastCrowd`, and a tube is longer.
    // Most places have nobody near them, so the list is only made for the first who is.
    let lit = std::cell::OnceCell::new();
    let lit = || {
        lit.get_or_init(|| {
            (0..lamps.len())
                .filter(|n| shining(*n))
                .map(|n| (n, &level().lamps[lamps[n]]))
                .map(|(n, l)| (n, l, 0.2 + lamps::tube(l).map_or(0., |t| t.len())))
                .collect::<Vec<(usize, &level::Lamp, f32)>>()
        })
    };
    CASTERS.with_borrow(|list| {
        let mut found: Vec<(f32, &Caster, u32)> = list
            .iter()
            .filter_map(|c| {
                let d = c.mid - light.mid;
                // Nobody stands in their own shadow. Things that small are people.
                let mine = |p: V| (p - light.mid).flat().len() < 0.5 && (p - light.mid).1.abs() < 1.3;
                let own = light.wide < 1.4 && (mine(c.mid) || mine(c.root));
                let gap = (d.len() - light.wide - c.ball).max(0.);
                if gap >= 5. || own {
                    return None;
                }
                // Which lamps does it stand in front of?
                let mut ways = 0u32;
                for &(n, l, wide) in lit() {
                    ways |= (shaded(l.p, l.reach + wide, c.mid, c.ball + wide, |p| light.gap(p)) as u32) << n;
                }
                // Without any it still darkens what it touches (`besideCrowd`).
                let touches = !c.square && light.gap(c.mid) < c.ball + 0.3;
                if ways == 0 && !touches {
                    return None;
                }
                // Whoever is close to the camera must not lose a place to somebody else.
                Some((gap + 0.5 * (c.mid - eye).len(), c, ways))
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (slot, (_, c, ways)) in out.iter_mut().zip(found) {
            busy.iter_mut().enumerate().filter(|(n, _)| ways >> n & 1 == 1).for_each(|(_, b)| *b = 1.);
            let w = c.row as f32 * 8. + c.ball;
            *slot = [c.mid.0, c.mid.1, c.mid.2, if c.square { -w } else { w }];
        }
    });
    (out, busy)
}

/// A figure without bones, for when the files with the people are missing.
fn upright(feet: V, tall: f32) -> Vec<Rod> {
    vec![
        [(feet + Y * (tall * 0.5), 0.15), (feet + Y * (tall * 0.78), 0.19)],
        [(feet + Y * (tall * 0.93), 0.1), (feet + Y * (tall * 0.94), 0.1)],
        [(feet + Y * 0.05, 0.08), (feet + Y * (tall * 0.5), 0.13)],
    ]
}
/// The body of a drone and its two pairs of arms.
fn drone(mid: V, turn: f32) -> Vec<Rod> {
    let (s, c) = turn.sin_cos();
    let at = |x: f32, z: f32| mid + V(c * x + s * z, 0.05, c * z - s * x);
    vec![
        [(at(0., -0.16), 0.17), (at(0., 0.16), 0.17)],
        [(at(-0.46, -0.38), 0.05), (at(0.46, 0.38), 0.05)],
        [(at(0.46, -0.38), 0.05), (at(-0.46, 0.38), 0.05)],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_ball_holds_every_rod() {
        let rods = upright(V(3., 1., -2.), 1.8);
        let (mid, ball) = around(&rods);
        for (p, r) in rods.iter().flatten() {
            assert!((*p - mid).len() + r <= ball + 1e-4);
        }
        assert!(ball < 1.3, "{ball}");
    }
    #[test]
    fn numbers_match_the_shader() {
        let code = include_str!("shades.glsl");
        for line in [format!("#define CROWD {CROWD}\n"), format!("#define LIMBS_WIDE {WIDE}."), format!("#define LIMBS_HIGH {HIGH}.")] {
            assert!(code.contains(&line), "{line}");
        }
    }
    /// Drivers on the slow machine refuse a program in which one name means two things.
    #[test]
    fn the_name_of_the_texture_is_not_taken() {
        assert!(include_str!("shades.glsl").contains("uniform sampler2D rodMap;"));
        for code in [include_str!("actor.vert"), include_str!("hall.vert"), include_str!("actor.frag"), include_str!("hall.frag")] {
            assert!(!code.contains("rodMap"));
        }
    }
    #[test]
    fn nobody_shades_themselves_but_everybody_shades_the_floor() {
        CASTERS.set(vec![Caster { mid: V(0., 0.95, 0.), ball: 1.1, root: O, row: 3, square: false }]);
        let place = |mid, wide| lamps::Light { mid, wide, ..lamps::Light::default() };
        let near = |light: &lamps::Light| near(O, light, &[], |_| true).0;
        assert_eq!(near(&place(Y * 1.1, 1.06))[0][3], 0.);
        assert!((near(&place(O, 6.))[0][3] - 25.1).abs() < 1e-4);
        assert_eq!(near(&place(X * 20., 6.))[0][3], 0.);
        // Somebody lying down is their own shadow's owner too, although they reach far.
        CASTERS.set(vec![Caster { mid: V(0.9, 0.1, 0.), ball: 1.1, root: O, row: 3, square: false }]);
        assert_eq!(near(&place(Y * 1.1, 1.06))[0][3], 0.);
        CASTERS.set(Vec::new());
    }
    #[test]
    fn shadows_fall_away_from_the_lamp() {
        let lamp = Y * 3.;
        let floor = |x: f32| move |p: V| lamps::gap(p, V(x, -0.2, -2.), V(x + 4., 0., 2.));
        let hit = |mid: V, x: f32| shaded(lamp, 12., mid, 0.9, floor(x));
        assert!(hit(V(2., 1., 0.), 2.));
        assert!(hit(V(2., 1., 0.), 5.), "a long shadow at the edge of the light");
        assert!(!hit(V(2., 1., 0.), -8.), "not back past the lamp");
        assert!(!hit(V(20., 1., 0.), 18.), "too far from the lamp");
        assert!(hit(V(0.1, 2.8, 0.), 2.), "in the lamp itself");
        // Compared with trying many places on the way.
        for n in 0..500 {
            let r = |k: u32| (((n * 37 + k * 101) as f32 * 0.731).sin() * 997.).fract();
            let (mid, x) = (V(r(1) * 9., 1.5 + r(2) * 2., r(3) * 9.), r(4) * 12.);
            let way = mid - lamp;
            let slow = way.len() > 1. && way.len() < 12. && (0..4000).any(|k| {
                let s = 1. - 0.9 / way.len() + k as f32 * 0.004;
                s * way.len() < 12. && floor(x)(lamp + way * s) < 0.9 * s
            });
            assert!(!slow || hit(mid, x), "missed one: {mid:?} {x}");
        }
    }
}
