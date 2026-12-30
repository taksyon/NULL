//! The scenes behind the title screen: NULL somewhere in the district, filmed by a
//! slowly moving camera, with the real mission going on around them.
//!
//! This is a second, separate mission that nobody plays. It is thrown away as soon
//! as the first menu closes.
use super::*;

struct Take {
    /// Where NULL stands, looking in this direction (degrees, 0 is north).
    feet: V,
    yaw: f32,
    crouch: bool,
    /// Path of the camera, and of the point it looks at.
    eye: (V, V),
    look: (V, V),
    /// Vertical field of view in degrees.
    fov: f32,
}
const TAKES: [Take; 4] = [
    Take {
        feet: V(24.6, 0., 12.5),
        yaw: 180.,
        crouch: false,
        eye: (V(23.4, 1.2, 16.3), V(23.6, 1.3, 15.9)),
        look: (V(24.2, 1.35, 9.), V(24.2, 1.4, 9.)),
        fov: 40.,
    },
    Take {
        feet: V(-8.4, 20., -15.4),
        yaw: 25.,
        crouch: false,
        eye: (V(-11.2, 21.1, -11.5), V(-11., 21.3, -11.8)),
        look: (V(-6.6, 21.8, -24.), V(-6.6, 22.2, -24.)),
        fov: 42.,
    },
    Take {
        feet: V(-29.5, -6., -8.),
        yaw: -70.,
        crouch: false,
        eye: (V(-26.4, -5., -5.6), V(-26.6, -4.8, -5.8)),
        look: (V(-34., -4.6, -11.), V(-34., -4.6, -11.)),
        fov: 44.,
    },
    Take {
        feet: V(14.2, 16., -9.5),
        yaw: -10.,
        crouch: true,
        eye: (V(14., 17., -5.), V(13.8, 17.2, -5.4)),
        look: (V(10., 15., -24.), V(10., 15.4, -24.)),
        fov: 42.,
    },
];
/// Seconds per scene, and for fading in and out.
const LENGTH: f32 = 15.;
const FADE: f32 = 1.1;

pub(super) struct Title {
    pub g: Game,
    take: usize,
    time: f32,
    /// Real time not yet simulated.
    rest: f64,
}
impl Title {
    pub fn new(take: usize) -> Self {
        let mut t = Self { g: Game::new(), take, time: 0., rest: 0. };
        t.g.menu = false;
        t.g.no_radio();
        t.cut();
        t
    }
    /// Go to the next scene, with everybody already busy.
    fn cut(&mut self) {
        let take = &TAKES[self.take];
        self.g.b = body(take.feet);
        self.g.b.ground = true;
        self.g.yaw = take.yaw.to_radians();
        self.g.pitch = 0.;
        self.time = 0.;
        self.run(120);
    }
    fn run(&mut self, steps: usize) {
        let mut keys = [0; 512];
        keys[224] = TAKES[self.take].crouch as u8;
        for _ in 0..steps {
            // A ghost on a film set.
            self.g.cloak = 9.;
            self.g.hp = 100.;
            self.g.tick(1. / 120., &keys);
        }
        self.g.sounds.clear();
        self.g.speech.clear();
    }
    pub fn advance(&mut self, seconds: f64) {
        self.rest += seconds.min(0.1);
        let steps = (self.rest * 120.) as usize;
        self.rest -= steps as f64 / 120.;
        self.run(steps);
        self.time += steps as f32 / 120.;
        if self.time > LENGTH {
            self.take = (self.take + 1) % TAKES.len();
            self.cut();
        }
    }
    /// The mission as the renderer should see it: visible, and with its menu open.
    pub fn frame(&self) -> Game {
        let mut g = self.g.clone();
        g.cloak = 0.;
        g.veil = Veil::default();
        g.menu = true;
        g
    }
    /// Position, yaw and pitch of the camera, then its field of view.
    pub fn lens(&self) -> ((V, f32, f32), f32) {
        let take = &TAKES[self.take];
        let t = self.time / LENGTH;
        let glide = |(a, b): (V, V)| a + (b - a) * t;
        let eye = glide(take.eye);
        let view = (glide(take.look) - eye).unit();
        ((eye, view.0.atan2(-view.2), view.1.asin()), take.fov)
    }
    /// How much of the picture is covered: 1 at the cut from one scene to the next.
    pub fn dark(&self) -> f32 {
        1. - (self.time.min(LENGTH - self.time) / FADE).clamp(0., 1.)
    }
}

/// Every scene halfway through, for `--tour title`.
pub(super) unsafe fn capture(win: Ptr, id: u32, model: u32, post: u32, scene: &Scene, wanted: &[String]) {
    let (mut w, mut h) = (0, 0);
    SDL_GL_GetDrawableSize(win, &mut w, &mut h);
    let keep = |name: &str| {
        glFinish();
        println!("{name}");
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        glReadPixels(0, 0, w, h, 6408, 5121, pixels.as_mut_ptr() as Ptr);
        std::fs::write(format!("tour-{name}.rgba"), pixels).unwrap();
        SDL_GL_SwapWindow(win);
    };
    // The picture before the title.
    if wanted.iter().any(|w| "loading".contains(w.trim_end_matches('.'))) {
        loading::paint(w, h, 0.4, "THE LIGHT OF EVERY LAMP");
        keep("loading");
    }
    for n in 0..TAKES.len() {
        let name = format!("title-{n}");
        if !wanted.is_empty() && !wanted.iter().any(|w| name.contains(w.as_str())) {
            continue;
        }
        let mut t = Title::new(n);
        t.time = LENGTH * 0.5;
        let (lens, fov) = t.lens();
        let mut targets = Targets { lens: Some(lens), ..Targets::default() };
        let mut view = View::default();
        view.settings.fov = fov;
        if let Some(cast) = &scene.cast {
            for _ in 0..60 {
                t.run(2);
                cast.pose_player(&t.g, &mut targets.figure);
            }
        }
        draw(&mut targets, &t.frame(), &view, w, h, id, post, model, scene);
        keep(&name);
    }
}
