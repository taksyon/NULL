//! Glitch in low quality: the picture falls apart into the same data as in FULL.
//!
//! LOW has no lens.frag, so for a long time it only cut the finished picture into slices
//! (`nightmare::slices`). That was another, poorer effect: no world of lines and letters, nobody
//! who looks back. But the jump lasts less than half a second, and for that time even a slow
//! card can afford one pass over the picture. So while a jump is on, the finished picture and
//! its distances are copied, and the part of lens.frag that belongs to Glitch runs over them
//! (`NM_LOW` there). Nothing else of the lens comes along: no glow, no film, no dirt on the glass.
//!
//! What stays behind after a jump (aftershock.glsl) is not part of this.
use super::*;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
extern "C" {
    fn glActiveTexture(unit: u32);
    fn glDepthRange(min: f64, max: f64);
}

/// The copy of the picture and of its distances.
const PICTURE: u32 = slots::LOWRIFT.name;
const DEPTH: u32 = PICTURE + 1;
const UNIT: u32 = slots::LOWRIFT.unit;
static PROGRAM: AtomicU32 = AtomicU32::new(0);

/// lens.frag with nothing in it but Glitch.
pub(super) fn text() -> String {
    include_str!("lens.frag").replacen("#version 120\n", "#version 120\n#define NM_LOW\n", 1)
}
pub(super) unsafe fn load() {
    PROGRAM.store(shader(&text()), Relaxed);
}
/// Is there a jump to show? Not behind a menu, where time stands still.
pub(super) fn on(g: &Game) -> bool {
    g.rift.active() && !g.frozen() && PROGRAM.load(Relaxed) != 0
}
/// Before the world is drawn: while a jump is on, distances are kept as FULL keeps them. The
/// world gets the far part of the range and the hands the near one (`hands`), instead of
/// forgetting the world when the hands begin. The data needs to know how far a wall is.
pub(super) unsafe fn world(g: &Game) {
    if on(g) {
        glDepthRange(0.12, 1.);
    }
}
/// Before the hands are drawn. Says whether it took care of the distances.
pub(super) unsafe fn hands(g: &Game) -> bool {
    if on(g) {
        glDepthRange(0., 0.1);
    }
    on(g)
}
/// Run over the picture in the current target, which is `size` large. Returns whether it did.
pub(super) unsafe fn draw(g: &Game, size: (i32, i32), camera: &hall::Camera, slope: f32, flashes: bool) -> bool {
    if !on(g) {
        nightmare::forget();
        return false;
    }
    glDepthRange(0., 1.);
    let program = PROGRAM.load(Relaxed);
    for (unit, name, kind) in [(UNIT, PICTURE, 0x8051), (UNIT + 1, DEPTH, 0x81A6)] {
        glActiveTexture(33984 + unit);
        glBindTexture(3553, name);
        glCopyTexImage2D(3553, 0, kind, 0, 0, size.0, size.1, 0);
        // The picture is read between its dots when a piece of it slides, distances never.
        let soft = if name == PICTURE { 9729 } else { 9728 };
        for (key, value) in [(10240, soft), (10241, soft), (10242, 33071), (10243, 33071)] {
            glTexParameteri(3553, key, value);
        }
    }
    glActiveTexture(33984);
    glUseProgram(program);
    surface::sampler(program, "frame", UNIT as i32);
    surface::sampler(program, "depthMap", UNIT as i32 + 1);
    let three = |name: &[u8], v: V| glUniform3f(glGetUniformLocation(program, name.as_ptr()), v.0, v.1, v.2);
    three(b"lens\0", V(size.0 as f32, size.1 as f32, 0.));
    three(b"view\0", V(slope, 0., 0.));
    three(b"eyeAt\0", camera.eye);
    three(b"eyeRight\0", camera.right);
    three(b"eyeUp\0", camera.up());
    three(b"eyeAhead\0", camera.forward);
    nightmare::tell(program, g, size, camera, flashes);
    glDisable(2929);
    glDisable(3042);
    glDepthMask(0);
    glMatrixMode(5888);
    glPushMatrix();
    glLoadIdentity();
    glMatrixMode(5889);
    glPushMatrix();
    glLoadIdentity();
    glBegin(7);
    quad(V(-1., -1., 0.), X * 2., Y * 2.);
    glEnd();
    glPopMatrix();
    glMatrixMode(5888);
    glPopMatrix();
    glDepthMask(1);
    glUseProgram(0);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn low_quality_runs_the_glitch_of_the_lens_and_nothing_else_of_it() {
        let text = lit(&text());
        assert!(text.starts_with("#version 120\n#define NM_LOW\n"));
        let ours = text.split("#ifdef NM_LOW\n// Low quality has no lens.").nth(1).expect("its own main").split("#else").next().unwrap();
        assert!(ours.contains("nightmareBend") && ours.contains("nightmareInk"), "Glitch bends and prints");
        for other in ["develop(", "gravityBend", "texture2D(glow", "smudge("] {
            assert!(!ours.contains(other), "{other} belongs to the lens of FULL");
        }
        // Glitch reads the scene only through lensFrame, which knows that LOW hands over colours.
        assert!(!include_str!("nightmare.glsl").contains("texture2D(frame"));
    }
    #[test]
    fn a_jump_in_low_quality_is_shown_while_it_lasts_and_not_behind_a_menu() {
        PROGRAM.store(1, Relaxed);
        let mut g = Game::new();
        assert!(!on(&g), "no jump, no pass over the picture");
        g.rift.age = 0.1;
        g.menu = true;
        assert!(!on(&g), "time stands still behind the menu");
        g.menu = false;
        assert!(on(&g), "a tenth of a second into the jump");
        g.rift.age = 9.;
        assert!(!on(&g), "long over");
        g.rift.age = 0.1;
        PROGRAM.store(0, Relaxed);
        assert!(!on(&g), "without the program the slices do it");
    }
}
