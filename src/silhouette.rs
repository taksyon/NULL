//! Measures how well the box that rounds are tested against (stature.rs) fits the body that is drawn.
use super::tests::{library, skin};
use super::*;
use crate::tests::arena;

const DT: f32 = 1. / 120.;

/// Somebody as drawn: the mesh with helmet and plates, and the skeleton.
struct Model {
    role: Role,
    skin: Vec<Vertex>,
    faces: Vec<[usize; 3]>,
    body: Body,
}
fn model(look: Look) -> Model {
    let role = role(look);
    let bytes = assets::read(&format!("{}.nac", MODELS[role.model].0));
    let mut a = Avatar::read(&bytes).unwrap();
    a.equip(look);
    let body = Body { bind: a.bind, offset: a.offset, hip: a.hip, lift: a.lift };
    // Without the weapon, which stops no round.
    let own = |i: &u32| (a.vertices[*i as usize].joints[0] as usize) < BONES;
    let faces = a.indices.chunks(3).filter(|f| f.iter().all(own)).map(|f| [f[0] as usize, f[1] as usize, f[2] as usize]).collect();
    Model { role, skin: std::mem::take(&mut a.vertices), faces, body }
}
impl Model {
    /// Every corner of the mesh of guard 1, in the world.
    fn drawn(&self, lib: &Library, g: &Game) -> Vec<V> {
        let who = &g.guards[1];
        let palette = self.body.place(lib, &who.motion, &self.role, who.b.p, who.face, None);
        self.skin.iter().map(|v| skin(&palette, v)).collect()
    }
    fn top(&self, at: &[V]) -> f32 {
        self.faces.iter().flatten().map(|&i| at[i].1).fold(-9., f32::max)
    }
    /// Whether a ray meets the body.
    fn meets(&self, at: &[V], e: V, d: V) -> bool {
        let cross = |a: V, b: V| V(a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0);
        self.faces.iter().any(|f| {
            let (a, ab, ac) = (at[f[0]], at[f[1]] - at[f[0]], at[f[2]] - at[f[0]]);
            let h = cross(d, ac);
            let det = ab.dot(h);
            if det.abs() < 1e-12 {
                return false;
            }
            let s = e - a;
            let u = s.dot(h) / det;
            let q = cross(s, ab);
            let v = d.dot(q) / det;
            u >= 0. && v >= 0. && u + v <= 1. && ac.dot(q) / det > 0.
        })
    }
}

/// Rounds from three sides, six centimetres apart, at guard 1 and at the air around him.
/// Counts: rounds that meet the body, air that the old box calls a hit, air that the new shape
/// calls a hit, body that the old box lets through, body that the new shape lets through.
fn volley(m: &Model, lib: &Library, g: &Game) -> [u32; 5] {
    let at = m.drawn(lib, g);
    let p = g.guards[1].b.p;
    let old = crate::physics::bounds(p, crate::physics::HUMAN);
    let mut n = [0; 5];
    for yaw in [0.35f32, 2.4, 4.6] {
        let way = V(yaw.sin(), 0., yaw.cos());
        let side = V(way.2, 0., -way.0);
        for (a, b) in (0..22).flat_map(|a| (0..36).map(move |b| (a, b))) {
            let aim = p + side * (a as f32 * 0.06 - 0.63) + Y * (b as f32 * 0.06 + 0.03);
            let e = p - way * 8. + Y * 1.5;
            let d = (aim - e).unit();
            let (body, was, is) = (m.meets(&at, e, d), old.ray(e, d) < 99., g.struck(1, e, d) < 99.);
            for (k, yes) in [body, was && !body, is && !body, body && !was, body && !is].into_iter().enumerate() {
                n[k] += yes as u32;
            }
        }
    }
    n
}

/// Guard 1 of an empty plain in one of the postures, as the real minds and springs get him there.
/// `each` sees every twelfth step.
fn act_out(look: Look, what: &str, mut each: impl FnMut(&Game, usize)) {
    let mut g = arena();
    g.guards[1].look = look;
    g.guards[1].face = Z;
    g.b.p = V(0., 0., if what == "aims" { 7. } else { -30. });
    for i in 0..600 {
        match what {
            "staggers" if i % 200 == 120 => g.guards[1].stun = 0.9,
            "cowers" => (g.guards[1].mind, g.guards[1].role) = (crate::Mind::Cower, crate::Role::Civilian),
            _ => {}
        }
        g.hp = 100.;
        crate::tests::run(&mut g, DT);
        if i % 12 == 0 {
            each(&g, i);
        }
    }
}
const CASES: [(Look, &str); 7] = [
    (Look::Guard, "stands"),
    (Look::Guard, "aims"),
    (Look::Enforcer, "stands"),
    (Look::Enforcer, "aims"),
    (Look::Guard, "staggers"),
    (Look::Civilian(0), "cowers"),
    (Look::Scientist(1), "cowers"),
];

#[test]
#[cfg_attr(not(packed), ignore = "needs assets/packed")]
fn nobody_is_ever_taller_than_the_shape_that_rounds_are_tested_against() {
    let lib = library();
    for (look, what) in CASES {
        let m = model(look);
        let (mut over, mut air) = (0f32, 0f32);
        act_out(look, what, |g, i| {
            let (drawn, rule) = (m.top(&m.drawn(&lib, g)) - g.guards[1].b.p.1, g.guards[1].crown());
            over = over.max(drawn - rule);
            if i > 300 {
                air = air.max(rule - drawn);
            }
        });
        // Where the parts are, seen from the body: to the side, and behind to ahead.
        let mut parts = [[0f32; 3]; 3];
        act_out(look, what, |g, i| {
            let who = &g.guards[1];
            let (top, ahead) = (who.crown(), who.face.flat().unit());
            let side = V(ahead.2, 0., -ahead.0);
            for q in m.drawn(&lib, g).iter().map(|q| *q - who.b.p).filter(|_| i > 200) {
                let band = if q.1 > top - 0.30 { 2 } else if q.1 > 0.95 { 1 } else { 0 };
                let (x, z) = (q.dot(side).abs(), q.dot(ahead));
                parts[band] = [parts[band][0].max(x), parts[band][1].min(z), parts[band][2].max(z)];
            }
        });
        println!("   legs, trunk, head: {parts:.2?}");
        println!("{look:?} {what}: the body is at most {:.1} cm above the shape, the shape at most {:.1} cm above the body", over * 100., air * 100.);
        assert!(over < 0.012, "{look:?} {what}: {over} m of head above the shape");
    }
}

/// `dev/test -v near_misses` prints the table.
#[test]
#[cfg_attr(not(packed), ignore = "needs assets/packed")]
fn near_misses_miss_and_hits_still_hit() {
    let lib = library();
    let mut sum = [0; 5];
    for (look, what) in CASES {
        let m = model(look);
        let mut n = [0; 5];
        act_out(look, what, |g, i| {
            if i % 96 == 0 && i >= 192 {
                let more = volley(&m, &lib, g);
                (0..5).for_each(|k| n[k] += more[k]);
            }
        });
        let of = |k: usize| 100. * n[k] as f32 / n[0] as f32;
        println!("{look:?} {what}: {} rounds on the body. Air counted as a hit: {:.0} % of that before, {:.0} % now. Body let through: {:.1} % before, {:.1} % now", n[0], of(1), of(2), of(3), of(4));
        (0..5).for_each(|k| sum[k] += n[k]);
        // No body let through that was hit before. Less air is hit, except around the tallest
        // guard, whose box ended in the middle of his helmet.
        assert!(n[4] <= n[3] + n[0] / 500 && (n[2] < n[1] || look == Look::Enforcer), "{look:?} {what}");
        // Whoever kneels bends forward over the knees. One box around the heels let every tenth
        // round through beside it, and called more air a hit than the two that are there now.
        assert!(what != "cowers" || n[4] * 100 <= n[0] * 4 && n[2] * 100 < n[0] * 70, "{look:?} {what}: {n:?}");
    }
    // Fewer wrong hits, and not more hits lost than before.
    assert!(sum[2] * 10 < sum[1] * 8 && sum[4] <= sum[3], "{sum:?}");
}
