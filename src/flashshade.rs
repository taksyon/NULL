//! Shadows of the one flash at a time: a shot, the arc, an explosion, a burning puddle.
//!
//! For the moment in which `lamps::flash` has such a light, everything around it is drawn once
//! more as the light sees it, in six directions like the inside of a cube. The six pictures lie
//! next to each other in the texture of ownshade.rs, and `glareShade` in lighting.glsl looks
//! into the one that points at a place. So people, crates, pillars and railings throw hard
//! shadows that jump with the light, and none of it gets through a wall into the next room.
//!
//! What never moves are the boxes that bake.rs also uses for the light of the lamps. They lie on
//! the card once and for all, sorted into cubes, and only cubes in reach are drawn. Somebody
//! who has chosen LIGHTNING / SOFT gets no jumping shadows, and low quality has none.
use super::*;

extern "C" {
    fn glGenVertexArrays(n: i32, ids: *mut u32);
    fn glBindVertexArray(id: u32);
    fn glGenBuffers(n: i32, ids: *mut u32);
    fn glBindBuffer(target: u32, id: u32);
    fn glBufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    fn glEnableClientState(array: u32);
    fn glVertexPointer(size: i32, kind: u32, stride: i32, ptr: *const c_void);
    fn glDrawElements(mode: u32, count: i32, kind: u32, indices: *const c_void);
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glFrontFace(mode: u32);
    fn glCullFace(mode: u32);
}
/// Width and height of one of the six pictures, in pixels. Also in lighting.glsl, as a share.
pub(super) const FACE: i32 = 640;
/// They look a little to the side of their own part, so that a blurred edge finds all it needs.
const SPREAD: f32 = 1.03;
/// Whatever is closer to the light than this stops nothing: the muzzle, the bottle that burns.
const NEAR: f32 = 0.16;
/// Edge of the cubes, in metres.
const CUBE: f32 = 8.;
/// People who throw such a shadow at once.
const PEOPLE: usize = 12;

/// The six directions, and what is right and up in their pictures.
const VIEWS: [(V, V, V); 6] = [
    (X, Y, Z),
    (V(-1., 0., 0.), Y, Z),
    (Y, Z, X),
    (V(0., -1., 0.), Z, X),
    (Z, X, Y),
    (V(0., 0., -1.), X, Y),
];

/// All boxes with their middle in one cube of space.
struct Cube {
    low: V,
    high: V,
    first: usize,
    count: i32,
}
pub(super) struct Still {
    vao: u32,
    cubes: Vec<Cube>,
}

/// Can any part of a box be in the picture that looks along `view` from `eye`?
fn in_view((ahead, right, up): (V, V, V), eye: V, low: V, high: V) -> bool {
    // The corner that lies furthest in a direction decides for each border of the picture.
    let most = |n: V| {
        let far = |n: f32, a: f32, b: f32| if n > 0. { n * b } else { n * a };
        let (a, b) = (low - eye, high - eye);
        far(n.0, a.0, b.0) + far(n.1, a.1, b.1) + far(n.2, a.2, b.2)
    };
    let wide = ahead * SPREAD;
    most(ahead) > 0. && [right, right * -1., up, up * -1.].iter().all(|side| most(wide + *side) > 0.)
}

impl Still {
    unsafe fn load() -> Self {
        // Doors open and lids come off: those are drawn as they are at the moment.
        let moving: Vec<(V, V)> = level().w.iter().filter(|b| moves(b)).map(|b| (b.p - b.h, b.p + b.h)).collect();
        let same = |a: V, b: V| (a - b).len() < 1e-3;
        let mut sorted: std::collections::BTreeMap<[i32; 3], Vec<(V, V)>> = Default::default();
        for s in bake::air().map_or(&[][..], |a| a.tracer.solids()) {
            let size = s.high - s.low;
            // Nobody misses the shadow of a pen.
            if size.0.max(size.1).max(size.2) < 0.10 || moving.iter().any(|(a, b)| same(*a, s.low) && same(*b, s.high)) {
                continue;
            }
            let mid = (s.low + s.high) * (0.5 / CUBE);
            sorted.entry([mid.0, mid.1, mid.2].map(|x| x.floor() as i32)).or_default().push((s.low, s.high));
        }
        let (mut corners, mut indices, mut cubes) = (Vec::<[f32; 3]>::new(), Vec::<u32>::new(), Vec::new());
        for boxes in sorted.into_values() {
            let first = indices.len();
            let (mut least, mut most) = boxes[0];
            for (low, high) in boxes {
                least = V(least.0.min(low.0), least.1.min(low.1), least.2.min(low.2));
                most = V(most.0.max(high.0), most.1.max(high.1), most.2.max(high.2));
                let at = corners.len() as u32;
                for k in 0..8 {
                    let pick = |bit: usize, a: f32, b: f32| if k >> bit & 1 == 1 { b } else { a };
                    corners.push([pick(0, low.0, high.0), pick(1, low.1, high.1), pick(2, low.2, high.2)]);
                }
                indices.extend(SIDES.iter().flat_map(|q| [q[0], q[1], q[2], q[0], q[2], q[3]]).map(|k| at + k));
            }
            cubes.push(Cube { low: least, high: most, first, count: (indices.len() - first) as i32 });
        }
        let (mut vao, mut buffers) = (0, [0u32; 2]);
        glGenVertexArrays(1, &mut vao);
        glGenBuffers(2, buffers.as_mut_ptr());
        glBindVertexArray(vao);
        glBindBuffer(0x8892, buffers[0]);
        glBindBuffer(0x8893, buffers[1]);
        glBufferData(0x8892, size_of_val(&corners[..]) as isize, corners.as_ptr().cast(), 0x88e4);
        glBufferData(0x8893, size_of_val(&indices[..]) as isize, indices.as_ptr().cast(), 0x88e4);
        glEnableClientState(0x8074);
        glVertexPointer(3, 0x1406, 12, std::ptr::null());
        glBindVertexArray(0);
        glBindBuffer(0x8892, 0);
        Self { vao, cubes }
    }
}
/// The six sides of a box, each counter-clockwise from outside. Corner 1 is +x, 2 is +y, 4 is +z.
const SIDES: [[u32; 4]; 6] = [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]];
/// Doors and whatever else is not where it was when the level was built.
fn moves(b: &Block) -> bool {
    matches!(b.kind, Kind::Door | Kind::Vault | Kind::Vent)
}

/// Draw what the flash sees. The caller has bound the texture and cleared its part of it, which
/// begins at the height `base`.
pub(super) unsafe fn draw(still: &mut Option<Still>, g: &Game, scene: &Scene, bodies: &ownshade::Bodies, (eye, reach): (V, f32), program: u32, base: i32, stream: &mut geometry::Stream) {
    let still = still.get_or_insert_with(|| Still::load());
    let p = eye;
    let near = |mid: V, half: V| lamps::gap(p, mid - half, mid + half) < reach;
    let movers: Vec<(V, V)> = g
        .w
        .iter()
        .filter(|b| (moves(b) || b.kind == Kind::Lift) && near(b.p, b.h))
        .map(|b| (b.p, b.h))
        .chain(g.boxes.iter().map(|b| (b.p + Y * BOX.1, BOX)).filter(|(p, h)| near(*p, *h)))
        .collect();
    let mut people: Vec<(f32, usize)> = bodies.actors.iter().enumerate().map(|(i, a)| ((a.p + Y - p).len(), i)).filter(|(far, _)| *far < reach + 1.2).collect();
    people.sort_by(|a, b| a.0.total_cmp(&b.0));
    people.truncate(PEOPLE);
    // The player in the light of the own shot: the light sits on the arm that would be in its way.
    let own = !bodies.gone && scene.cast.as_ref().is_some_and(|c| c.has_player()) && (g.b.p + Y * 1.1 - p).len() > 1.4;
    let around = |mid: V| (mid - V(1.1, 1.1, 1.1), mid + V(1.1, 1.1, 1.1));
    for (n, view) in VIEWS.into_iter().enumerate() {
        let (ahead, right, up) = view;
        let n = n as i32;
        glViewport(n % 3 * FACE, base + n / 3 * FACE, FACE, FACE);
        let row = |axis: V, k: f32| [axis.0 * k, axis.1 * k, axis.2 * k, -axis.dot(p) * k];
        let rows = [row(right, 1. / SPREAD), row(up, 1. / SPREAD), row(ahead, 1.)];
        let range = [NEAR, 1. / (reach - NEAR), 0., 0.];
        for program in [Some(program), scene.cast.as_ref().map(|c| c.lamp_program())].into_iter().flatten() {
            glUseProgram(program);
            glUniform4fv(glGetUniformLocation(program, b"own\0".as_ptr()), 3, rows.as_ptr());
            glUniform4fv(glGetUniformLocation(program, b"ownRange\0".as_ptr()), 1, &range);
        }
        glUseProgram(program);
        // A light inside of a box, such as the fire in a barrel, sees only the back of its
        // sides. Those are left out, or it would shine on nothing. Every second view is a
        // mirror image, in which the sides turn the other way round.
        glEnable(0x0b44);
        glCullFace(0x0405);
        glFrontFace(if n % 2 == 0 { 0x0900 } else { 0x0901 });
        glBindVertexArray(still.vao);
        for c in &still.cubes {
            if lamps::gap(p, c.low, c.high) < reach && in_view(view, p, c.low, c.high) {
                meter::drew(1, c.count);
                glDrawElements(4, c.count, 0x1405, (c.first * 4) as *const c_void);
            }
        }
        glBindVertexArray(0);
        glDisable(0x0b44);
        glFrontFace(0x0901);
        for (mid, half) in movers.iter().filter(|(p, h)| in_view(view, eye, *p - *h, *p + *h)) {
            box_faces(&mut stream.batch, *mid, *half * 2.);
        }
        stream.flush(scene.legacy);
        let Some(cast) = &scene.cast else { continue };
        for (_, i) in &people {
            let a = &bodies.actors[*i];
            let (a_low, a_high) = around(a.p + Y * 0.9);
            if in_view(view, p, a_low, a_high) {
                // As coarse as somebody 5 m away is enough.
                cast.draw_for_lamp(a, a.p + X * 5.);
            }
        }
        let (a, b) = around(g.b.p + Y * 0.9);
        if own && in_view(view, p, a, b) {
            cast.draw_player_for_lamp(bodies.figure, g.b.p + X * 5.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_direction_is_in_one_of_the_six_pictures() {
        for n in 0..400 {
            let a = n as f32 * 2.4;
            let y = 1. - 2. * (n as f32 + 0.5) / 400.;
            let q = V(a.cos() * (1. - y * y).sqrt(), y, a.sin() * (1. - y * y).sqrt()) * 5.;
            let small = V(0.01, 0.01, 0.01);
            let count = VIEWS.iter().filter(|v| in_view(**v, O, q - small, q + small)).count();
            assert!((1..=3).contains(&count), "{q:?}: {count}");
            assert!(VIEWS.iter().any(|(f, r, u)| q.dot(*f) >= q.dot(*r).abs() && q.dot(*f) >= q.dot(*u).abs()));
        }
    }
    /// Otherwise the back of a box would be left out where its front should be.
    #[test]
    fn the_sides_of_a_box_look_outwards() {
        let at = |k: u32| V((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2 & 1) as f32);
        for q in SIDES {
            let [a, b, c, d] = q.map(at);
            let out = armor::cross(b - a, c - a);
            let mid = (a + b + c + d) * 0.25 - V(0.5, 0.5, 0.5);
            assert!(out.dot(mid) > 0., "{q:?}");
        }
    }
}
