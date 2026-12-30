//! Full-quality scene targets. The small reflection pass still renders into
//! the window before the linear main pass, so its existing format is unchanged.
use super::*;
extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glDeleteFramebuffers(n: i32, ids: *const u32);
    fn glGenTextures(n: i32, ids: *mut u32);
    fn glDeleteTextures(n: i32, ids: *const u32);
    fn glBlitFramebuffer(
        x0: i32, y0: i32, x1: i32, y1: i32, tx0: i32, ty0: i32, tx1: i32, ty1: i32, what: u32, filter: u32,
    );
    fn glDrawBuffer(buf: u32);
    fn glReadBuffer(buf: u32);
    fn glDepthRange(min: f64, max: f64);
    fn glColorMask(r: u8, g: u8, b: u8, a: u8);
    fn glTexImage2D(
        k: u32,
        l: i32,
        f: i32,
        w: i32,
        h: i32,
        b: i32,
        format: u32,
        ty: u32,
        data: *const u8,
    );
    fn glActiveTexture(unit: u32);
}
const FBO: u32 = 0x8d40;
const DEPTH: u32 = 0x8d00;
const COLOR: u32 = 0x8ce0;
const MAP: i32 = 2048;
#[derive(Default)]
pub(super) struct Passes {
    /// For shadows, for the picture as it is drawn, and for the picture in the size of the
    /// screen if that is larger (`large`).
    fb: [u32; 3],
    /// Shadows, then light and distances of the picture, then both of the larger one.
    tex: [u32; 5],
    size: (i32, i32),
    /// The size that steady.rs makes of the picture. The same as `size` if everything is
    /// drawn as fine as the screen can show it.
    pub(super) large: (i32, i32),
    made: (i32, i32),
    /// The shadows of all that never moves, kept from picture to picture, and the place
    /// and props they were drawn for.
    still: (u32, u32),
    drawn_for: Option<(V, Vec<bool>)>,
    /// Glow and edge smoothing.
    post: Option<post::Post>,
    /// Light in the air around lamps.
    murk: Option<murk::Murk>,
    /// Middle of the area covered by the sun's shadow map.
    pub(super) focus: V,
}

unsafe fn attach(texture: u32, w: i32, h: i32, depth: bool) {
    glBindTexture(3553, texture);
    let filter = if depth { 9728 } else { 9729 };
    for key in [10240, 10241] {
        glTexParameteri(3553, key, filter);
    }
    for key in [10242, 10243] {
        glTexParameteri(3553, key, 33071);
    }
    glTexImage2D(
        3553,
        0,
        if depth { 0x81a6 } else { 0x881a },
        w,
        h,
        0,
        if depth { 6402 } else { 6408 },
        5126,
        std::ptr::null(),
    );
    glFramebufferTexture2D(FBO, if depth { DEPTH } else { COLOR }, 3553, texture, 0);
}
impl Passes {
    /// Does steady.rs make a larger picture out of this one?
    fn grows(&self) -> bool {
        self.large.0 > self.size.0
    }
    /// Everything from the averaging on: its target, its light and its distances.
    fn front(&self) -> (u32, u32, u32, (i32, i32)) {
        if self.grows() { (self.fb[2], self.tex[3], self.tex[4], self.large) } else { (self.fb[1], self.tex[1], self.tex[2], self.size) }
    }
    unsafe fn resize(&mut self, w: i32, h: i32) {
        if self.size == (w, h) && (!self.grows() || self.made == self.large) {
            return;
        }
        if self.fb[0] == 0 {
            glGenFramebuffers(3, self.fb.as_mut_ptr());
            glGenTextures(5, self.tex.as_mut_ptr());
            glBindFramebuffer(FBO, self.fb[0]);
            glDrawBuffer(0);
            glReadBuffer(0);
            attach(self.tex[0], MAP, MAP, true);
            // Linear comparison sampling filters four visibility values in
            // hardware. Leave the scene depth target nearest for reconstruction.
            glTexParameteri(3553, 0x884c, 0x884e); // COMPARE_REF_TO_TEXTURE
            glTexParameteri(3553, 0x884d, 0x0203); // LEQUAL
            for key in [10240, 10241] {
                glTexParameteri(3553, key, 9729);
            }
            assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "shadow framebuffer");
            glGenFramebuffers(1, &mut self.still.0);
            glGenTextures(1, &mut self.still.1);
            glBindFramebuffer(FBO, self.still.0);
            glDrawBuffer(0);
            glReadBuffer(0);
            attach(self.still.1, MAP, MAP, true);
            assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "kept shadow framebuffer");
        }
        glBindFramebuffer(FBO, self.fb[1]);
        attach(self.tex[1], w, h, false);
        attach(self.tex[2], w, h, true);
        assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "HDR framebuffer");
        self.size = (w, h);
        if self.grows() && self.made != self.large {
            self.made = self.large;
            glBindFramebuffer(FBO, self.fb[2]);
            attach(self.tex[3], self.large.0, self.large.1, false);
            attach(self.tex[4], self.large.0, self.large.1, true);
            assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "large framebuffer");
        }
    }
    pub(super) unsafe fn start(
        &mut self,
        scene: &Scene,
        g: &Game,
        actors: &[stage::Actor],
        figure: &actor::hero::Figure,
        camera: &hall::Camera,
        w: i32,
        h: i32,
        skip: bool,
    ) {
        self.resize(w, h);
        if skip {
            glBindFramebuffer(FBO, 0);
            glBindTexture(3553, self.tex[0]);
            return;
        }
        glBindTexture(3553, 0);
        glViewport(0, 0, MAP, MAP);
        glEnable(2929);
        glDisable(3042);
        for program in [Some(scene.shadow), scene.cast.as_ref().map(|c| c.shadow_program())]
            .into_iter()
            .flatten()
        {
            aim(program, self.focus);
        }
        glUseProgram(scene.shadow);
        glUniform3f(
            glGetUniformLocation(scene.shadow, b"weather\0".as_ptr()),
            g.clock,
            0.,
            0.,
        );
        glMatrixMode(5888);
        glLoadIdentity();
        // Buildings do not move. Draw them only when the map has moved on, and otherwise
        // begin with a copy.
        if self.drawn_for.as_ref().is_none_or(|(focus, props)| *focus != self.focus || *props != g.props) {
            self.drawn_for = Some((self.focus, g.props.clone()));
            glBindFramebuffer(FBO, self.still.0);
            glClear(256);
            scene.hall.casters(self.focus);
            glTexCoord3f(0., 0., 0.);
            if let Some(props) = &scene.props {
                props.casters(g);
            }
        }
        meter::mark("sun copy");
        const READ: u32 = 0x8ca8;
        glBindFramebuffer(READ, self.still.0);
        glBindFramebuffer(0x8ca9, self.fb[0]);
        glBlitFramebuffer(0, 0, MAP, MAP, 0, 0, MAP, MAP, 256, 9728);
        glBindFramebuffer(FBO, self.fb[0]);
        // Below the street nobody sees whose shadow falls on it.
        if camera.buried() {
            glBindFramebuffer(FBO, 0);
            glBindTexture(3553, self.tex[0]);
            return;
        }
        meter::mark("sun movers");
        cargo(scene, g, None);
        for b in &g.guards {
            if scene.cast.is_some() && stage::is_person(b) {
                continue;
            }
            human(
                scene,
                b.b.p,
                b.face,
                if b.boss { GOLD } else { RED },
                b.sleep || b.hp <= 0,
                b.gait,
            );
        }
        let own = scene.cast.as_ref().is_some_and(|c| c.has_player());
        if !own {
            human(scene, g.b.p, g.dir().flat(), ICE, false, g.gait);
        }
        if let Some(cast) = &scene.cast {
            // A hologram stops no light. The change happens while the body comes apart.
            if g.veil.gone() < 0.5 {
                cast.draw_player(figure, O, true);
            }
            meter::mark("sun people");
            for a in actors.iter().filter(|a| !a.slung() || g.veil.gone() < 0.5) {
                // Nobody casts a shadow of the night sky under a roof.
                if g.zone_at(a.p + Y).is_some_and(|z| z.open < 0.3) {
                    continue;
                }
                // The map covers 68 m around the focus, seen along the light.
                let at = a.p.flat() - V(a.p.1 * 0.45, 0., a.p.1 * 0.38) * (1. / 0.92) - self.focus;
                if at.0.abs() < 36. && at.2.abs() < 36. && shadow_in_view(camera, a.p) {
                    cast.draw(a.look, &a.motion, a.p, a.facing, O, true);
                }
            }
        }
        glBindFramebuffer(FBO, 0);
        glBindTexture(3553, self.tex[0]);
    }
    pub(super) unsafe fn world(&self) {
        glBindFramebuffer(FBO, self.fb[1]);
        glClearColor(0.043, 0.052, 0.084, 1.);
        glColorMask(1, 1, 1, 1);
        glClear(16640);
        // The fourth channel says who moves (steady.rs). Only people write to it.
        glColorMask(1, 1, 1, 0);
        // Reserve a depth interval for first-person hands. The AO pass
        // ignores this interval, while world depth survives weapon drawing.
        glDepthRange(0.12, 1.);
        if self.grows() {
            steady::sharpen(self.size.0 as f32 / self.large.0 as f32);
        }
    }
    pub(super) unsafe fn hands(&self) {
        glDepthRange(0., 0.1);
    }
    /// Low quality in a smaller size: draw straight into the scene's target. The
    /// shaders then write finished colours, so nothing but `stretch` follows.
    pub(super) unsafe fn small(&mut self, w: i32, h: i32) {
        self.resize(w, h);
        glBindFramebuffer(FBO, self.fb[1]);
    }
    /// Back to where low quality draws, after a detour to another target.
    pub(super) unsafe fn plain(&self, small: bool) {
        glBindFramebuffer(FBO, if small { self.fb[1] } else { 0 });
    }
    /// The end of a frame begun with `small`.
    pub(super) unsafe fn stretch(&mut self, window: (i32, i32), clock: f32) {
        self.post.get_or_insert_with(|| post::Post::load()).present(self.tex[1], self.size, window, clock, false, false);
        glBindTexture(3553, 1);
    }
    /// How bright the picture was, as lens.frag knows it. For the tour's report.
    pub(super) unsafe fn brightness(&self) -> f32 {
        self.post.as_ref().map_or(0., |p| p.brightness())
    }
    /// Gloom in corners and haze in the light, then the average with the pictures before.
    /// The result takes the place of the scene and can be drawn on.
    pub(super) unsafe fn settle(&mut self, g: &Game, steady: &mut steady::Steady, beams: &beams::Beams, camera: hall::Camera, shelter: f32) {
        let post = self.post.get_or_insert_with(|| post::Post::load());
        meter::mark("corners");
        post.corners(self.tex[2], self.size.0, self.size.1, camera.tall);
        meter::mark("haze");
        self.murk.get_or_insert_with(|| murk::Murk::load()).draw(g, &camera, self.size);
        meter::mark("averaging");
        if self.grows() {
            steady::sharpen(1.);
        }
        let (target, light, depth, large) = self.front();
        steady.settle((self.tex[1], self.tex[2], self.size), (light, depth, large), camera, beams, shelter);
        // Where the shaders of the world expect the grain of concrete and the shadows.
        glActiveTexture(33985);
        glBindTexture(3553, 2);
        glActiveTexture(33984);
        glBindTexture(3553, self.tex[0]);
        glBindFramebuffer(FBO, target);
        glDepthRange(0.12, 1.);
        glColorMask(1, 1, 1, 0);
    }
    /// `clock` paces the slow adjustment to bright and dark; `still` skips the
    /// wait, for a single picture.
    pub(super) unsafe fn resolve(&mut self, program: u32, clock: f32, still: bool) {
        let (_, light, depth, large) = self.front();
        glDepthRange(0., 1.);
        glColorMask(1, 1, 1, 1);
        let post = self.post.get_or_insert_with(|| post::Post::load());
        post.adapt(light, clock, still);
        meter::mark("glow");
        post.glow(light, large.0, large.1);
        glBindTexture(3553, light);
        glActiveTexture(33985);
        glBindTexture(3553, depth);
        glActiveTexture(33984);
        glUseProgram(program);
        surface::sampler(program, "depthMap", 1);
        post::Post::sampler(program);
    }
    /// Keep the light of this picture for the reflections of the next one.
    pub(super) unsafe fn keep(&self, echo: &mut echo::Echo, camera: hall::Camera) {
        let (_, light, depth, large) = self.front();
        echo.keep(light, depth, large, camera);
    }
    pub(super) unsafe fn finish(&self, window: (i32, i32), clock: f32) {
        if let Some(post) = &self.post {
            post.present(post::PICTURE, self.front().3, window, clock, true, self.grows());
        }
        glActiveTexture(33985);
        glBindTexture(3553, 2);
        glActiveTexture(33984);
        glBindTexture(3553, 1);
    }
}
impl Drop for Passes {
    fn drop(&mut self) {
        if self.fb[0] != 0 {
            unsafe {
                glDeleteFramebuffers(3, self.fb.as_ptr());
                glDeleteTextures(5, self.tex.as_ptr());
                glDeleteFramebuffers(1, &self.still.0);
                glDeleteTextures(1, &self.still.1);
            }
        }
    }
}
/// Could the moon's shadow of somebody at `p` be in the picture? It falls on what is close
/// behind them, or from a roof down to the street.
fn shadow_in_view(camera: &hall::Camera, p: V) -> bool {
    let down = V(-0.45 / 0.92, -1., -0.38 / 0.92);
    let steps = (p.1.max(0.) / 2.).ceil() as i32;
    (0..=steps).any(|i| camera.sees(p + Y * 0.6 + down * (i as f32 * 2.), 2.6))
}
/// Draw the crates. With `light`, each is lit by the lamps of its own place.
pub(super) unsafe fn cargo(scene: &Scene, g: &Game, light: Option<&lamps::Slots>) {
    for b in &g.boxes {
        if let Some(slots) = light {
            slots.set(g, &lamps::at(g, b.p + Y * 0.6));
        }
        glPushMatrix();
        glTranslatef(b.p.0, b.p.1 + BOX.1, b.p.2);
        scene.cargo.draw();
        glPopMatrix();
    }
}
/// Point the shadow projection of a program at a place.
unsafe fn aim(program: u32, focus: V) {
    glUseProgram(program);
    let slot = glGetUniformLocation(program, b"sunFocus\0".as_ptr());
    glUniform3f(slot, focus.0, 0., focus.2);
}
/// Where to centre the shadow map for a camera. The square is shifted against
/// the light with height, just like the projection in shadow.glsl, and moves on in
/// steps of 64 whole texels (2 m), so that the shadows of buildings can be kept.
pub(super) fn focus(eye: V, forward: V) -> V {
    let ahead = eye + forward.flat() * 14.;
    let step = 68. / MAP as f32 * 64.;
    let snap = |x: f32| (x / step).round() * step;
    V(
        snap(ahead.0 - eye.1 * 0.45 / 0.92),
        0.,
        snap(ahead.2 - eye.1 * 0.38 / 0.92),
    )
}
pub(super) unsafe fn configure(program: u32, on: bool, skip: bool, focus: V) {
    aim(program, focus);
    glUniform3f(
        glGetUniformLocation(program, b"quality\0".as_ptr()),
        if on { 1. } else { 0. },
        1. / MAP as f32,
        skip as u8 as f32,
    );
}
