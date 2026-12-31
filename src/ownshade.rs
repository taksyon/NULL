//! Shadows that people throw on themselves: the arm on the chest, the chin on the neck, the
//! helmet on the shoulders, the launcher on the player's own sleeve.
//!
//! The rods of shades.rs are far too coarse for that, a body would sit in its own rods. So
//! the few people close to the camera, and the arms in front of it, are drawn once more in
//! small, as the strongest lamp near them sees them: one tile of a texture for each body.
//! ownshade.glsl and `ownShade` in lighting.glsl compare with it. Only that one lamp has such
//! shadows. The others are weaker, and what they throw nobody would miss.
//!
//! When somebody walks on and another lamp gets stronger, the old shadow fades out before
//! the new one fades in. The blur is as wide as a real lamp of that shape would make it.
//!
//! Low quality does without.
use super::*;
use std::collections::HashMap;

extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glDeleteFramebuffers(n: i32, ids: *const u32);
    fn glDrawBuffer(buf: u32);
    fn glReadBuffer(buf: u32);
    fn glTexImage2D(k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8);
    fn glActiveTexture(unit: u32);
    fn glUniform1i(loc: i32, i: i32);
    fn glDepthRange(min: f64, max: f64);
    fn glScissor(x: i32, y: i32, w: i32, h: i32);
    fn glUniform1f(loc: i32, x: f32);
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
}
const FBO: u32 = 0x8d40;
const UNIT: u32 = slots::OWN.unit;
const MAP: u32 = slots::OWN.name;
/// The texture: one large tile on the left for the player, small ones for the others.
const WIDE: i32 = 2560;
const HIGH: i32 = 1024 + 2 * flashshade::FACE;
/// Height of the part for bodies. Above it is the flash of the moment (flashshade.rs).
const BODIES: i32 = 1024;
const SMALL: i32 = 512;
/// People with such a shadow at once.
const MOST: usize = 6;
/// Beyond this many metres it is gone. It fades out before that.
const FAR: f32 = 13.;
/// How long one lamp takes to hand over to another one, in seconds of the game.
const CHANGE: f32 = 0.22;

/// Whose shadow it is: somebody of the list of people, or the player.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Who {
    Actor(usize),
    Player,
}
/// The lamp somebody's shadow comes from at the moment.
struct Known {
    lamp: usize,
    share: f32,
    clock: f32,
}
/// One body as one lamp sees it, in the form the shaders want.
struct Tile {
    who: Who,
    /// Which lamp in the list of that place, from 1.
    lamp: f32,
    share: f32,
    rows: [[f32; 4]; 3],
    range: [f32; 4],
    /// Corner and size, in pixels.
    at: [i32; 3],
    /// How the shadow is blurred: two directions, in parts of the texture.
    blur: [f32; 4],
    /// Six centimetres on the body, in the same measure.
    near: [f32; 2],
}
#[derive(Default)]
pub(super) struct OwnShades {
    gpu: Option<Gpu>,
    known: HashMap<Who, Known>,
    tiles: Vec<Tile>,
    /// The player is a pair of arms in this picture.
    arms: bool,
}
struct Gpu {
    fb: u32,
    /// For things that are not people: the blade and the launcher.
    program: u32,
    still: Option<flashshade::Still>,
}

/// The strongest lamp at a place, by its number in the list of that light, and how strong
/// it is. A tube that stutters counts as if it did not, or the shadow would jump.
fn strongest(g: &Game, light: &lamps::Light, at: V) -> Vec<(usize, usize, f32)> {
    let mut all: Vec<(usize, usize, f32)> = light
        .lamps
        .iter()
        .take(lamps::LAMPS)
        .enumerate()
        .filter(|(_, i)| g.lit(**i))
        .map(|(n, &i)| {
            let l = &lamps::drawn()[i];
            let V(r, green, b) = lamps::light(l);
            (n, i, r.max(green).max(b) * lamps::falloff(l, at) * light.seen.get(n).copied().unwrap_or(1.))
        })
        .filter(|(_, _, much)| *much > 1e-3)
        .collect();
    all.sort_by(|a, b| b.2.total_cmp(&a.2));
    all
}
impl Known {
    /// Move on to the present: keep to the lamp unless another one is clearly stronger.
    fn follow(&mut self, all: &[(usize, usize, f32)], clock: f32) {
        let step = ((clock - self.clock).clamp(0., 0.1)) / CHANGE;
        self.clock = clock;
        let best = all.first().map(|b| (b.1, b.2));
        let mine = all.iter().find(|b| b.1 == self.lamp).map_or(0., |b| b.2);
        let stay = best.is_none_or(|(i, much)| i == self.lamp || much < mine * 1.25);
        self.share = if stay && mine > 0. { (self.share + step).min(1.) } else { (self.share - step).max(0.) };
        if let Some((i, _)) = best.filter(|_| !stay && self.share <= 0.) {
            self.lamp = i;
        }
    }
}

/// What a lamp has to look at to see all of a ball.
fn look(lamp: &level::Lamp, mid: V, ball: f32, at: [i32; 3]) -> ([[f32; 4]; 3], [f32; 4], [f32; 4], [f32; 2]) {
    let to = mid - lamp.p;
    // Right below or inside of a lamp not all of the body fits into the picture.
    let d = to.len().max(ball * 1.25);
    let f = if to.len() > 0.01 { to.unit() } else { Y * -1. };
    let side = if f.1.abs() > 0.9 { X } else { Y };
    let r = armor::cross(f, side).unit();
    let u = armor::cross(r, f);
    let slope = ball / (d * d - ball * ball).sqrt();
    let row = |axis: V, k: f32| [axis.0 * k, axis.1 * k, axis.2 * k, -axis.dot(lamp.p) * k];
    let near = (to.len() - ball).max(0.06);
    let range = [near, 1. / (to.len() + ball - near), 0., 0.];
    // From the thing in the way to where its shadow falls, on a body: about that far. The
    // edge of the shadow is as much smaller than the lamp as this way is shorter than d.
    let part = 0.16 / d;
    let size = lamps::breadth(lamp) * 0.6 * part;
    // One metre at the body, as a part of the texture.
    let metre = at[2] as f32 * 0.5 / (d * slope);
    let (wide, high) = (metre / WIDE as f32, metre / HIGH as f32);
    let least = 0.007;
    let along = lamps::tube(lamp).map_or(V(0., 0., 0.), |t| V(t.dot(r), t.dot(u), 0.) * part);
    let long = along.len();
    let (a, b) = if long > 0.002 {
        let way = along * (1. / long);
        ((way * (long + size).clamp(least, 0.05)), V(-way.1, way.0, 0.) * size.clamp(least, 0.05))
    } else {
        (X * size.clamp(least, 0.05), Y * size.clamp(least, 0.05))
    };
    ([row(r, 1. / slope), row(u, 1. / slope), row(f, 1.)], range, [a.0 * wide, a.1 * high, b.0 * wide, b.1 * high], [0.06 * wide, 0.06 * high])
}

impl OwnShades {
    /// Choose who gets such a shadow in this picture, and draw what their lamps see.
    /// `arms` is where the arms in front of the camera are, if they are in the picture, and
    /// `fresh` says that this picture stands alone, so nothing fades.
    pub unsafe fn prepare(&mut self, targets: Bodies, scene: &Scene, g: &Game, camera: &hall::Camera, stream: &mut geometry::Stream, fresh: bool) {
        self.tiles.clear();
        self.arms = targets.arms;
        let Some(cast) = &scene.cast else { return };
        let gpu = self.gpu.get_or_insert_with(|| Gpu::load());
        let mut wanted: Vec<(f32, Who, V, V, f32)> = Vec::new();
        for (i, a) in targets.actors.iter().enumerate().filter(|(_, a)| !a.hidden) {
            let far = closer::looks((a.p - camera.eye).len());
            if far < FAR && camera.sees(a.p + Y * 0.9, 1.2) {
                let (mid, ball) = shades::around(&cast.rods(a));
                wanted.push((far, Who::Actor(i), a.p + Y * 1.1, mid, ball + 0.06));
            }
        }
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
        wanted.truncate(MOST);
        if targets.arms {
            let (mid, ball) = cast.arms_ball(g, targets.figure, camera);
            wanted.push((0., Who::Player, camera.eye, mid, ball));
        } else if targets.body {
            let (mid, ball) = shades::around(&targets.figure.rods());
            wanted.push((0., Who::Player, g.b.p + Y * 1.1, mid, ball + 0.06));
        }
        self.known.retain(|who, _| wanted.iter().any(|w| w.1 == *who));
        let mut small = 0;
        for (far, who, place, mid, ball) in wanted {
            let light = lamps::at(g, place);
            let all = strongest(g, &light, mid);
            let Some(first) = all.first() else { continue };
            let known = self.known.entry(who).or_insert(Known { lamp: first.1, share: 0., clock: g.clock });
            if fresh {
                (known.lamp, known.share, known.clock) = (first.1, 1., g.clock);
            } else {
                known.follow(&all, g.clock);
            }
            let share = known.share * ((FAR - far) / 3.).clamp(0., 1.);
            let Some(n) = light.lamps.iter().position(|i| *i == known.lamp).filter(|n| *n < lamps::LAMPS && share > 0.) else { continue };
            let at = if who == Who::Player { [0, 0, BODIES] } else {
                small += 1;
                [BODIES + (small - 1) % 3 * SMALL, (small - 1) / 3 * SMALL, SMALL]
            };
            let (rows, range, blur, near) = look(&lamps::drawn()[known.lamp], mid, ball, at);
            self.tiles.push(Tile { who, lamp: n as f32 + 1., share, rows, range, at, blur, near });
        }
        let glare = lamps::glare();
        let flash = glare.reach > 0. && !lamps::calm() && !scene.legacy;
        if self.tiles.is_empty() && !flash {
            return;
        }
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, 0);
        glActiveTexture(33984);
        glBindFramebuffer(FBO, gpu.fb);
        glDepthRange(0., 1.);
        glEnable(2929);
        glDisable(3042);
        glEnable(0x0c11);
        glScissor(0, 0, WIDE, if flash { HIGH } else { BODIES });
        glClear(256);
        glDisable(0x0c11);
        // Whoever is nearer to the lamp than the picture begins still stands in the light.
        glEnable(0x864f);
        glMatrixMode(5888);
        glLoadIdentity();
        for t in &self.tiles {
            glViewport(t.at[0], t.at[1], t.at[2], t.at[2]);
            for program in [cast.lamp_program(), gpu.program] {
                glUseProgram(program);
                glUniform4fv(glGetUniformLocation(program, b"own\0".as_ptr()), 3, t.rows.as_ptr());
                glUniform4fv(glGetUniformLocation(program, b"ownRange\0".as_ptr()), 1, &t.range);
            }
            match t.who {
                Who::Actor(i) => cast.draw_for_lamp(&targets.actors[i], camera.eye),
                Who::Player if targets.arms => {
                    cast.draw_arms_for_lamp(g, targets.figure, camera.eye);
                    glUseProgram(gpu.program);
                    in_the_hands(scene, g, targets.figure, stream);
                }
                Who::Player => cast.draw_player_for_lamp(targets.figure, camera.eye),
            }
        }
        glDisable(0x864f);
        if flash {
            meter::mark("shadows of a flash");
            // An arc ends on somebody's chest. Seen from there, that chest hides half of the world,
            // so take a place in the arc a little before it.
            let long = glare.line.len();
            let from = if long > 0.1 { glare.p + glare.line * (1.1 / long).min(0.4) } else { glare.p };
            let reach = glare.reach + (from - glare.p).len();
            flashshade::draw(&mut gpu.still, g, scene, &targets, (from, reach), gpu.program, BODIES, stream);
            // A fireball is wide and an arc is thin, and so is the edge of what stands before it.
            lamps::glare_shades(from, reach, 1., if glare.line != O { 0.0035 } else { 0.0025 + 0.0006 * glare.reach });
        }
        glUseProgram(0);
        glBindFramebuffer(FBO, 0);
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, MAP);
        glActiveTexture(33984);
    }

    /// What is drawn next with this program belongs to somebody, or to nobody.
    pub unsafe fn wear(&self, program: u32, who: Option<Who>) {
        glUseProgram(program);
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        // The arms in front of the camera are not where the body has its arms, so a flash
        // must not ask what that body hides from it.
        glUniform1f(find(b"glareOpen\0"), (self.arms && who == Some(Who::Player)) as u8 as f32);
        let Some(t) = self.tiles.iter().find(|t| Some(t.who) == who) else {
            glUniform1f(find(b"ownLamp\0"), 0.);
            return;
        };
        glUniform1f(find(b"ownLamp\0"), t.lamp);
        glUniform4fv(find(b"own\0"), 3, t.rows.as_ptr());
        glUniform4fv(find(b"ownRange\0"), 1, &t.range);
        let size = t.at[2] as f32;
        let tile = [t.at[0] as f32 / WIDE as f32, t.at[1] as f32 / HIGH as f32, size / WIDE as f32, size / HIGH as f32];
        glUniform4fv(find(b"ownTile\0"), 1, &tile);
        glUniform4fv(find(b"ownBlur\0"), 1, &t.blur);
        glUniform2f(find(b"ownNear\0"), t.near[0], t.near[1]);
        glUniform1f(find(b"ownShare\0"), t.share);
    }
}
/// Who can be in the picture.
pub(super) struct Bodies<'a> {
    pub actors: &'a [stage::Actor],
    pub figure: &'a mut actor::hero::Figure,
    /// The arms in front of the camera are drawn, or the body from outside.
    pub arms: bool,
    pub body: bool,
    /// A hologram stops no light.
    pub gone: bool,
}
/// Tell a program where the texture is. It has to be the current one.
pub(super) unsafe fn plug(program: u32) {
    glUniform1i(glGetUniformLocation(program, b"ownMap\0".as_ptr()), UNIT as i32);
}
/// The blade and the launcher, as they are in the player's hands.
unsafe fn in_the_hands(scene: &Scene, g: &Game, figure: &actor::hero::Figure, stream: &mut geometry::Stream) {
    if g.grasped().is_none() && g.wields() {
        glPushMatrix();
        glMultMatrixf(figure.blade.as_ptr());
        for (part, back) in scene.razor.iter().zip(figure.folded()) {
            glTranslatef(0., -back, 0.);
            part.draw();
            glTranslatef(0., back, 0.);
        }
        glPopMatrix();
    }
    glPushMatrix();
    glMultMatrixf(figure.launcher.as_ptr());
    scene.vector.draw(g, Y * -1., stream, scene.legacy, true);
    glPopMatrix();
}
impl Gpu {
    unsafe fn load() -> Self {
        let program = compile(
            concat!(
                "#version 120\n",
                include_str!("ownshade.glsl"),
                "void main(){gl_Position=ownSpace((gl_ModelViewMatrix*gl_Vertex).xyz);}"
            ),
            "#version 120\nvoid main(){}",
        );
        let mut fb = 0;
        glGenFramebuffers(1, &mut fb);
        glBindFramebuffer(FBO, fb);
        glDrawBuffer(0);
        glReadBuffer(0);
        glBindTexture(3553, MAP);
        // Compared by the hardware, which also blends four neighbouring answers.
        for (key, value) in [(10240, 9729), (10241, 9729), (10242, 33071), (10243, 33071), (0x884c, 0x884e), (0x884d, 0x0203)] {
            glTexParameteri(3553, key, value);
        }
        glTexImage2D(3553, 0, 0x81a6, WIDE, HIGH, 0, 6402, 5126, std::ptr::null());
        glFramebufferTexture2D(FBO, 0x8d00, 3553, MAP, 0);
        assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "framebuffer for people's own shadows");
        glBindFramebuffer(FBO, 0);
        Self { fb, program, still: None }
    }
}
impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe { glDeleteFramebuffers(1, &self.fb) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_lamp_sees_the_whole_body() {
        let lamp = level::Lamp { p: V(1., 4., 2.), ..level().lamps[0] };
        for mid in [V(3., 1., -1.), V(1., 1., 2.), V(1.2, 2.6, 2.1)] {
            let (rows, range, ..) = look(&lamp, mid, 1., [0, 0, 512]);
            for n in 0..60 {
                let a = n as f32;
                let q = mid + V(a.sin() * (a * 0.7).cos(), (a * 0.7).sin(), a.cos() * (a * 0.7).cos()) * 0.99;
                let on = |r: [f32; 4]| r[0] * q.0 + r[1] * q.1 + r[2] * q.2 + r[3];
                let ahead = on(rows[2]);
                assert!((on(rows[0]) / ahead).abs() <= 1.001 && (on(rows[1]) / ahead).abs() <= 1.001, "{mid:?} {q:?}");
                let deep = (ahead - range[0]) * range[1];
                assert!((-0.01..=1.01).contains(&deep), "{deep}");
            }
        }
    }
    #[test]
    fn a_shadow_never_jumps_from_one_lamp_to_another() {
        let mut k = Known { lamp: 3, share: 1., clock: 0. };
        // Nearly the same: stay with the old one.
        k.follow(&[(1, 7, 1.1), (0, 3, 1.)], 0.1);
        assert!(k.lamp == 3 && k.share == 1.);
        let mut last = 1f32;
        for n in 1..100 {
            let before = k.lamp;
            k.follow(&[(1, 7, 2.), (0, 3, 1.)], 0.1 + n as f32 / 60.);
            assert!((k.share - last).abs() < 0.1);
            assert!(before == k.lamp || k.share == 0., "changed over in plain sight");
            last = k.share;
        }
        assert!(k.lamp == 7 && k.share == 1.);
    }
}
