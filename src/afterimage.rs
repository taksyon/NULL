//! The player's own body where the player is not. As it arrives: how somebody stands who
//! comes out of a Glitch on a floor, under a low ceiling, in midair or on a pipe
//! (cryptogram.rs takes its picture). And as it stays behind where a Glitch began: three
//! copies in cyan, acid green and hot pink that come apart, by afterimage.vert and .frag.
use super::*;

/// How the body arrives.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in super::super::super) enum Arrival {
    /// On a floor, knees giving way.
    Landing,
    /// Where only a crouched body fits.
    Crouched,
    /// In midair.
    Falling,
    /// Holding on to a pipe or ladder.
    Hanging,
}

/// The program and its inputs.
pub(in super::super::super) struct Shade {
    id: u32,
    bones: i32,
    pub(in super::super::super) beat: i32,
    pub(in super::super::super) light: i32,
    copy: i32,
    feet: i32,
    side: i32,
    eye: i32,
}

impl Shade {
    pub(in super::super::super) unsafe fn load(common: &str) -> Self {
        let mix = |s: &str| s.replacen("// SHARED_MARKER", common, 1);
        let p = Program::build(&mix(include_str!("afterimage.vert")), &mix(include_str!("afterimage.frag")));
        let find = |name: &[u8]| glGetUniformLocation(p.id, name.as_ptr());
        Self {
            id: p.id,
            bones: p.bones,
            eye: p.eye,
            beat: find(b"beat\0"),
            light: find(b"light\0"),
            copy: find(b"copy\0"),
            feet: find(b"feet\0"),
            side: find(b"side\0"),
        }
    }
    pub(in super::super::super) unsafe fn bind(&self) {
        glUseProgram(self.id);
    }
}

impl Hero {
    /// The matrices of a body that arrives at `p`, looking towards `yaw`.
    fn arrive(&self, g: &Game, how: Arrival, p: V, yaw: f32) -> [[f32; 4]; HERO_SLOTS * 3] {
        let pose = match how {
            Arrival::Landing => self.clip(Play::Idle).at(0.).mix(&self.clip(Play::Land).at(0.), 0.35),
            Arrival::Crouched => self.clip(Play::Lurk).at(0.),
            Arrival::Falling => self.clip(Play::Drop).at(0.),
            Arrival::Hanging => self.scale(g),
        };
        let body = &self.body.body;
        let bones = body.bones(&self.clips.parents, &pose);
        let turn = Quat::yaw(yaw);
        let world = Frame { turn, at: p };
        let mut out = [[0.; 4]; HERO_SLOTS * 3];
        for (slot, bone) in bones.iter().enumerate() {
            put(&mut out, slot, world.then(bone.then(body.bind[slot].inverse())), 1.);
        }
        // The blade waits in its sheath, as in Hero::razor.
        let [x, y, z] = armor::SHEATH.1;
        let sheath = Frame { turn: Quat::from_axes([x, y, z]), at: armor::SHEATH.0 };
        let chest = bones[Bone::CHEST].then(body.bind[Bone::CHEST].inverse());
        put(&mut out, WEAPON, world.then(chest.then(sheath)), 1.);
        // The coat hasn't settled yet: its tails are still up, most of all in the air.
        let lift = match how {
            Arrival::Landing => 0.05,
            Arrival::Crouched => 0.08,
            Arrival::Falling => 0.3,
            Arrival::Hanging => 0.04,
        };
        let hips = bones[0].then(body.bind[0].inverse());
        for (c, chain) in self.chains.iter().enumerate() {
            let mut at = world.then(Frame { turn: Quat::NONE, at: hips.at + hips.turn.rotate(chain[0]) }).at;
            let out_way = turn.rotate(V(chain[0].0, 0., chain[0].2).unit());
            for l in 0..LINKS {
                let was = turn.rotate(chain[l + 1] - chain[l]);
                let long = was.len();
                let now = (was.unit() + out_way * (lift * (1. - 0.25 * l as f32))).unit();
                let link = Frame { turn: Quat::arc(was.unit(), now).then(turn), at };
                put(&mut out, SLOTS + c * LINKS + l, link.then(Frame { turn: Quat::NONE, at: chain[l] * -1. }), 1.);
                at = at + now * long;
            }
        }
        out
    }
}

impl Cast {
    /// Draw the player as they arrive at `p`, looking along `way`: the same skin, cloth and
    /// light as everybody else. The caller has chosen the target and the lamps.
    pub(in super::super::super) unsafe fn arrival(&self, g: &Game, how: Arrival, p: V, way: V, eye: V) {
        let Some(hero) = &self.hero else { return };
        let palette = hero.arrive(g, how, p, way.0.atan2(way.2));
        self.submit(&hero.body, &palette, DYE, eye, false, [0.; 3], [0.; 4]);
    }
    /// Draw the afterimage, once per colour. The caller has set `beat`, `light` and the
    /// blending. The body looks along `way`. `size` is how coarse the pieces are, `apart` how far the colours
    /// are from each other.
    pub(in super::super::super) unsafe fn afterimage(&self, shade: &Shade, how: Arrival, p: V, way: V, g: &Game, eye: V, size: f32, apart: f32) {
        let Some(hero) = &self.hero else { return };
        let palette = hero.arrive(g, how, p, way.0.atan2(way.2));
        shade.bind();
        glUniform4fv(shade.bones, palette.len() as i32, palette.as_ptr());
        let side = g.right();
        glUniform3f(shade.side, side.0, side.1, side.2);
        glUniform3f(shade.feet, p.0, p.1, p.2);
        glUniform3f(shade.eye, eye.0, eye.1, eye.2);
        glBindVertexArray(hero.body.vao);
        for colour in 0..3 {
            glUniform3f(shade.copy, colour as f32, size, apart);
            glDrawElements(4, hero.body.count, 0x1405, std::ptr::null());
        }
        glBindVertexArray(0);
    }
}
