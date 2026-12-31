//! Chooses which lamps shine on what.
//!
//! The level has far more lamps than a shader can add up per pixel. Before
//! something is drawn, the few lamps that matter there are picked and handed over
//! as uniforms (see `lampLight` in lighting.glsl). Scenery is drawn in chunks and
//! keeps its candidates for good. Whether they shine is asked every frame, so
//! cutting a breaker darkens the room at once.
use super::*;
use std::{cell::{Cell, RefCell}, collections::HashMap, sync::OnceLock};

extern "C" {
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glUniform3fv(loc: i32, count: i32, data: *const [f32; 3]);
    fn glUniform1fv(loc: i32, count: i32, data: *const f32);
    fn glUniform1f(loc: i32, x: f32);
    fn glUniform2fv(loc: i32, count: i32, data: *const [f32; 2]);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
}

/// Most lamps on one surface. Must match LAMPS in lighting.glsl.
pub(super) const LAMPS: usize = 10;

/// Convert a display colour such as 0xff8800 to linear light.
pub(super) fn linear(c: u32) -> V {
    let f = |shift: u32| (((c >> shift) & 255) as f32 / 255.).powf(2.2);
    V(f(16), f(8), f(0))
}

/// Brightness of a lamp of power 1, about a metre and a half from it.
pub(super) const BRIGHT: f32 = 17.;
/// Light gets weaker with the square of the distance. `CORE` stands for the size of the
/// lamp, without which it would be endlessly bright right next to it, and `FAR` is what
/// makes a floor three metres below a lamp exactly as bright as it has always been. Both
/// numbers are also in lighting.glsl.
const CORE: f32 = 0.6;
pub(super) const FAR: f32 = 2.49;
/// How much of its brightness arrives at a point, eased to zero at its reach.
pub(super) fn falloff(l: &level::Lamp, p: V) -> f32 {
    let d = l.p - p;
    let d2 = d.dot(d);
    let fade = (1. - d2 * d2 / l.reach.powi(4)).clamp(0., 1.);
    fade * fade * FAR / (CORE + d2) * sends(l.form, d.1 / d.len().max(1e-3))
}
/// Share of its light that a lamp sends into a direction. `down` is 1 straight below it, 0 at
/// its own height and -1 straight above. The same formula is in lighting.glsl.
///
/// A trough with a reflector is brightest right below and has no hard edge. That gives a room
/// a pool of light under each of them and dark between them. White enamel inside of a hood
/// sends down what would have gone up. Paper lanterns, signs and lamps of cloth also reach
/// the ceiling, a little.
fn sends(form: Form, down: f32) -> f32 {
    let from = |a: f32, b: f32| {
        let t = ((down - a) / (b - a)).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    match form {
        Form::Bulb => 1.,
        Form::Glow => 0.35 + 0.65 * from(-0.6, 0.2),
        Form::Hood => 1.2 * from(-0.03, 0.20),
        Form::Shade => from(0.10, 0.52),
        Form::Tube => 1.35 * from(0.08, 0.98),
    }
}
/// The lamps of the level the way light leaves them. To the rules a street lamp shines to all
/// sides. In the picture there is a shade of sheet metal over it, and the wall above stays dark.
pub(super) fn drawn() -> &'static [level::Lamp] {
    static ALL: OnceLock<Vec<level::Lamp>> = OnceLock::new();
    ALL.get_or_init(|| {
        let l = level();
        l.lamps.iter().map(|k| level::Lamp { form: if fixtures::hooded(l, k) { Form::Hood } else { k.form }, ..*k }).collect()
    })
}
/// Light of a lamp at full strength. No two of one kind are quite alike: tubes from different
/// years hang side by side, one a little pinker and one greener, and in some the glow has
/// gone dull. That is for the eye only, the rules know nothing about it (world.rs).
pub(super) fn light(l: &level::Lamp) -> V {
    let c = linear(l.color) * (l.power * BRIGHT);
    if l.flicker < 0. || matches!(l.form, Form::Glow) || fixtures::unseen(l) {
        return c;
    }
    let dice = |k: f32| chance((l.p.0 * 31. + l.p.1 * 17. + l.p.2 * 53. + k * 977.) as i32 as u32);
    // From green to pink, and from cold to warm.
    let (tint, warm) = (dice(1.) - 0.5, dice(2.) - 0.5);
    let old = l.form == Form::Tube && dice(3.) < 0.22;
    let (tint, warm, power) = if old { (tint * 0.20, 0.34 + 0.2 * warm, 0.66) } else { (tint * 0.10, warm * 0.22, 0.94 + 0.20 * dice(4.)) };
    V(c.0 * (1. + 0.5 * tint + 0.45 * warm), c.1 * (1. - 0.5 * tint), c.2 * (1. + 0.5 * tint - 0.8 * warm)) * power
}
/// Half the length of a tube lamp, along the longer side of the room. Round
/// lamps return nothing.
pub(super) fn tube(l: &level::Lamp) -> Option<V> {
    let along = if l.max.0 - l.min.0 > l.max.2 - l.min.2 { X } else { Z };
    // The length is also in lighting.glsl.
    (l.form == Form::Tube).then(|| along * 0.7)
}

/// About the radius of whatever shines: a trough with its reflector, a shade, a sign, a bulb.
/// The edges of shadows get as soft as that. The same numbers are in shades.glsl.
pub(super) fn breadth(l: &level::Lamp) -> f32 {
    match l.form {
        Form::Tube => 0.16,
        Form::Shade | Form::Hood => 0.20,
        Form::Glow => 0.45,
        Form::Bulb => 0.12,
    }
}

/// Distance from a point to the closest point of a box.
pub(super) fn gap(p: V, low: V, high: V) -> f32 {
    let d = |p: f32, a: f32, b: f32| (a - p).max(p - b).max(0.);
    V(d(p.0, low.0, high.0), d(p.1, low.1, high.1), d(p.2, low.2, high.2)).len()
}

/// The lamps that can reach any part of a box, most important first.
pub(super) fn candidates(low: V, high: V) -> Vec<usize> {
    let mid = (low + high) * 0.5;
    let mut found: Vec<(f32, usize)> = level()
        .lamps
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            // The room of the lamp has to overlap the box...
            l.min.0 < high.0 && l.max.0 > low.0
                && l.min.1 < high.1 && l.max.1 > low.1
                && l.min.2 < high.2 && l.max.2 > low.2
                // ...and its light has to get there.
                && gap(l.p, low, high) < l.reach
        })
        .map(|(i, l)| {
            let d = gap(l.p, low, high) * 0.7 + (l.p - mid).len() * 0.3;
            (l.power / (1. + 0.32 * d * d), i)
        })
        .collect();
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.truncate(LAMPS);
    found.into_iter().map(|(_, i)| i).collect()
}

/// What a place looks like to a shader.
#[derive(Clone, Default)]
pub(super) struct Light {
    pub lamps: Vec<usize>,
    /// How much of each lamp is in view. Empty for baked scenery, which knows
    /// this for every spot.
    pub seen: Vec<f32>,
    /// Indirect light, linear.
    pub glow: V,
    /// 0 open sky, 1 indoors.
    pub shelter: f32,
    /// Middle and radius of what is lit, to find out whose shadow falls on it.
    pub mid: V,
    pub wide: f32,
    /// The box around it, if that is known: a tighter fit than the ball.
    pub block: Option<(V, V)>,
}
impl Light {
    /// How far a point is from what is lit.
    pub(super) fn gap(&self, p: V) -> f32 {
        match self.block {
            Some((low, high)) => gap(p, low, high),
            None => ((p - self.mid).len() - self.wide).max(0.),
        }
    }
}

thread_local!(static BURNING: RefCell<(usize, u32, Vec<V>)> = const { RefCell::new((0, 0, Vec::new())) });
/// Brightness of one lamp in linear light, black when it is off. For the game that is on
/// the screen, `flash` has worked it out for all lamps of this picture.
pub(super) fn shine(g: &Game, i: usize) -> V {
    BURNING.with_borrow(|(who, clock, all)| {
        let same = *who == g as *const Game as usize && *clock == g.clock.to_bits();
        all.get(i).filter(|_| same).copied().unwrap_or_else(|| burn(g, i))
    })
}
fn burn(g: &Game, i: usize) -> V {
    if !g.lit(i) {
        return O;
    }
    // Powers are slow, and this runs thousands of times per frame.
    static FULL: OnceLock<Vec<V>> = OnceLock::new();
    let full = FULL.get_or_init(|| level().lamps.iter().map(light).collect());
    full[i] * now(&level().lamps[i], g.clock, calm())
}
/// Brightness of a lamp at this moment, 0..1. With the option SOFT a broken tube swells and
/// fades slowly instead of stuttering (also in hall.frag).
fn now(l: &level::Lamp, clock: f32, calm: bool) -> f32 {
    if calm && l.flicker > 0. { 0.60 + 0.32 * (clock * 0.8 + l.flicker * 4.).sin() } else { l.stutter(clock) }
}

/// What is left when every lamp is off. Never quite black: eyes adapt, and the
/// player has to see something. Also in lighting.glsl.
const DIM: V = V(0.011, 0.014, 0.022);
/// Next to a burning lamp eyes do not adapt, and shadows are as dark as they are. People
/// keep a little more of it than walls do (lighting.glsl), or they would drown in them.
fn dim(on: f32) -> V {
    DIM * (1. - 0.35 * on / (on + 0.02))
}

/// Light bouncing off the walls around `at`, estimated from the lamps nearby.
/// Only used while there is no baked light.
pub(super) fn glow(g: &Game, at: V, lamps: &[usize]) -> V {
    let mut sum = O;
    for &i in lamps {
        let l = &level().lamps[i];
        let d = (l.p - at).len();
        let near = (1. - d / (l.reach * 1.4)).max(0.);
        sum = sum + shine(g, i) * (near * 0.026);
    }
    V(sum.0.min(0.55), sum.1.min(0.55), sum.2.min(0.55)) + DIM
}

/// What the baked scenery says about one spot. Walls never move, so this can be
/// kept for things that do not move either. Which lamps burn is asked later.
pub(super) struct Spot {
    lamps: Vec<usize>,
    /// How much of each lamp is in view, and how strongly it shines here.
    seen: Vec<f32>,
    strength: Vec<f32>,
    /// Light from the walls around with all lamps on, and light from the sky.
    bounced: V,
    sky: f32,
    shelter: f32,
    mid: V,
    wide: f32,
}
impl Spot {
    /// Measure around `p`. Shadows are tested at `points`: the more points, the
    /// softer the edge of a shadow that falls across. Returns nothing while there
    /// is no baked light.
    pub(super) fn measure(p: V, reach: V, points: &[V]) -> Option<Self> {
        let air = bake::air()?;
        let lamps = candidates(p - reach, p + reach);
        // Points inside other things see nothing. Do not count them.
        let mut free: Vec<V> = points.iter().copied().filter(|q| !air.tracer.buried(*q)).collect();
        if free.is_empty() {
            free = points.to_vec();
        }
        let seen = lamps
            .iter()
            .map(|&i| {
                let at = level().lamps[i].p;
                free.iter().filter(|q| air.tracer.clear(**q, at)).count() as f32 / free.len() as f32
            })
            .collect();
        let strength = lamps
            .iter()
            .map(|&i| falloff(&drawn()[i], p) * drawn()[i].power)
            .collect();
        let open = if air.tracer.buried(p) { free[0] } else { p };
        let (bounced, sky) = air.probes.at(&air.tracer, open);
        let shelter = 1. - level().zones.iter().find(|z| z.holds(p)).map_or(1., |z| z.open);
        Some(Self { lamps, seen, strength, bounced, sky, shelter, mid: p, wide: reach.len() })
    }
    /// How much of its light is on at this moment, from 0 to 1.
    pub(super) fn alive(&self, g: &Game) -> f32 {
        self.burning(g).1
    }
    /// How bright the burning lamps make it here, and which share of all of them that is.
    fn burning(&self, g: &Game) -> (f32, f32) {
        let (mut on, mut all) = (0., 1e-4);
        // The signals of a car are not in it to begin with.
        let steady = |(&i, _): &(&usize, &f32)| level().lamps[i].flicker != level::SIGNAL;
        for (&i, strength) in self.lamps.iter().zip(&self.strength).filter(steady) {
            all += strength;
            on += strength * g.lit(i) as u8 as f32;
        }
        (on, if self.lamps.is_empty() { 1. } else { on / all })
    }
    /// The light there at this moment.
    pub(super) fn now(&self, g: &Game) -> Light {
        // Bounced light was baked with all lamps on. Dim it by the share still lit.
        let (on, alive) = self.burning(g);
        Light {
            glow: self.bounced * alive + dim(on) + V(0.065, 0.085, 0.125) * self.sky,
            shelter: self.shelter,
            mid: self.mid,
            wide: self.wide,
            seen: self.seen.clone(),
            lamps: self.lamps.clone(),
            block: None,
        }
    }
}

/// The light at a single point, for people, crates and the player's hands.
pub(super) fn at(g: &Game, p: V) -> Light {
    let reach = V(0.4, 0.9, 0.4);
    // Three rays per lamp, from knee to head, so that shadows of tables and
    // corners pass over people gradually.
    if bake::air().is_some() {
        // Most people and things stand still most of the time. Remember their spots.
        type Known = HashMap<[u32; 3], Option<Spot>>;
        thread_local!(static KNOWN: RefCell<Known> = RefCell::default());
        let known = KNOWN.with_borrow_mut(|known| {
            if known.len() > 900 {
                known.clear();
            }
            known
                .entry([p.0, p.1, p.2].map(f32::to_bits))
                .or_insert_with(|| Spot::measure(p, reach, &[p - Y * 0.5, p + Y * 0.1, p + Y * 0.6]))
                .as_ref()
                .map(|spot| spot.now(g))
        });
        if let Some(light) = known {
            return light;
        }
    }
    let lamps = candidates(p - reach, p + reach);
    let shelter = 1. - g.zone_at(p).map_or(1., |z| z.open);
    Light { glow: glow(g, p, &lamps), shelter, lamps, mid: p, wide: reach.len(), ..Light::default() }
}

/// How brightly a puff of steam at `p` shines, lit from all sides. `light` belongs to
/// the place it is in, and may be shared by all puffs there.
pub(super) fn scatter(g: &Game, light: &Light, p: V) -> V {
    let mut sum = light.glow * 0.55;
    for (n, &i) in light.lamps.iter().enumerate() {
        let seen = light.seen.get(n).copied().unwrap_or(1.);
        sum = sum + shine(g, i) * (falloff(&drawn()[i], p) * seen * 0.10);
    }
    sum
}

thread_local!(static GLARE: std::cell::Cell<shock::Glare> = const { std::cell::Cell::new(shock::Glare::NONE) });
// Flashes are switched off in the options.
thread_local!(static CALM: Cell<bool> = const { Cell::new(false) });
pub(super) fn calm() -> bool {
    CALM.get()
}
// Counts the pictures, from 1.
thread_local!(static PICTURE: Cell<u32> = const { Cell::new(0) });
// Where the camera is.
thread_local!(static EYE: std::cell::Cell<V> = const { std::cell::Cell::new(O) });
thread_local!(static MARKED: std::cell::RefCell<(flames::Marks, usize)> = const { std::cell::RefCell::new(([[[0.; 4]; flames::MARKS]; 3], 0)) });
/// Find out what flashes at this moment, and what is burnt or wet around here. Once per
/// picture, before anything is drawn.
pub(super) fn flash(g: &Game, eye: V, calm: bool) {
    CALM.set(calm);
    PICTURE.set(PICTURE.get().wrapping_add(1).max(1));
    BURNING.with_borrow_mut(|(who, clock, all)| {
        (*who, *clock) = (g as *const Game as usize, g.clock.to_bits());
        all.clear();
        all.extend((0..level().lamps.len()).map(|i| burn(g, i)));
    });
    SOLID.set([0.; 2]);
    MARKED.set(flames::marks(g, eye));
    EYE.set(eye);
    let mut glare = g.glare(eye, calm).unwrap_or(shock::Glare::NONE);
    if glare.line != O {
        // An arc flickers together with its light.
        glare.color = glare.color * arclight::flicker(g.clock, calm);
    }
    GLARE.set(glare);
}

thread_local!(static SOLID: Cell<[f32; 2]> = const { Cell::new([0.; 2]) });
thread_local!(static FROM: Cell<[f32; 4]> = const { Cell::new([0.; 4]) });
/// The light of the flash in this picture.
pub(super) fn glare() -> shock::Glare {
    GLARE.get()
}
/// The flash of this picture throws shadows (flashshade.rs): how much of them there is, and how
/// soft their edge is, as a part of one of its pictures. `from` is where they start.
pub(super) fn glare_shades(from: V, reach: f32, share: f32, soft: f32) {
    FROM.set([from.0, from.1, from.2, reach]);
    SOLID.set([share, soft]);
}

/// The hands are drawn with a lens of their own, so an arc leaves them at another place
/// than the world thinks. From here on it does so at `p`.
pub(super) fn arc_from(p: V) {
    let mut glare = GLARE.get();
    if glare.line != O {
        glare.line = p - glare.p;
        GLARE.set(glare);
        // Programs that have heard about the old place have to be told again.
        PICTURE.set(PICTURE.get().wrapping_add(1).max(1));
    }
}

/// Locations of the lamp uniforms in one shader program. Looking them up by
/// name is slow, so it happens once.
pub(super) struct Slots {
    program: u32,
    at: i32,
    color: i32,
    low: i32,
    high: i32,
    room: i32,
    crowd: i32,
    busy: i32,
    out: i32,
    glare: [i32; 5],
    solid: [i32; 2],
    marks: [i32; 3],
    /// The picture this program was last told about flashes and marks for.
    told: Cell<u32>,
    /// The lamps it knows the places of, and whether that includes their rooms.
    known: RefCell<(Vec<usize>, bool)>,
    /// What it was told last about everything else, so that nothing is said twice.
    sent: RefCell<Option<Sent>>,
}
/// The light of one hand-over, as the program got it.
#[derive(PartialEq)]
struct Sent {
    count: i32,
    color: [[f32; 4]; LAMPS],
    crowd: [[f32; 4]; shades::CROWD],
    busy: [f32; LAMPS],
    out: bool,
    room: [f32; 4],
}
/// What never changes about a lamp, in the form the shader wants.
struct Fixed {
    at: [f32; 4],
    form: f32,
    low: [f32; 3],
    high: [f32; 3],
}
fn fixed() -> &'static [Fixed] {
    static ALL: OnceLock<Vec<Fixed>> = OnceLock::new();
    ALL.get_or_init(|| {
        let one = |l: &level::Lamp| Fixed {
            at: [l.p.0, l.p.1, l.p.2, l.reach],
            // The last number tells the shader about the shape of the lamp.
            form: match (l.form, tube(l)) {
                _ if l.flicker == level::SIGNAL => -1.,
                // A sign, a screen, a ring of light: wide, so that shadows have soft edges.
                (Form::Glow, _) => 0.3,
                (Form::Bulb, _) if l.reach > 15. || fixtures::unseen(l) => 0.2,
                (Form::Bulb, _) => 0.,
                (Form::Hood, _) => 0.7,
                (_, None) => 1.,
                (_, Some(along)) => if along.0 > 0. { 2. } else { 3. },
            },
            low: [l.min.0, l.min.1, l.min.2],
            high: [l.max.0, l.max.1, l.max.2],
        };
        drawn().iter().map(one).collect()
    })
}
impl Slots {
    pub(super) unsafe fn find(program: u32) -> Self {
        glUseProgram(program);
        shades::plug(program);
        ownshade::plug(program);
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        Self {
            program,
            at: find(b"lampAt\0"),
            color: find(b"lampColor\0"),
            low: find(b"lampLow\0"),
            high: find(b"lampHigh\0"),
            room: find(b"room\0"),
            crowd: find(b"crowd\0"),
            busy: find(b"lampBusy\0"),
            out: find(b"lampsOut\0"),
            marks: [find(b"markAt\0"), find(b"markBox\0"), find(b"markIs\0")],
            solid: [find(b"glareSolid\0"), find(b"glareFrom\0")],
            told: Cell::new(0),
            known: RefCell::default(),
            sent: RefCell::default(),
            glare: [find(b"glareAt\0"), find(b"glareColor\0"), find(b"glareLow\0"), find(b"glareHigh\0"), find(b"glareLine\0")],
        }
    }
    pub(super) fn program(&self) -> u32 {
        self.program
    }
    /// Make this program current and light everything drawn next.
    pub(super) unsafe fn set(&self, g: &Game, light: &Light) {
        self.hand_over(g, light, &light.lamps, true, &mut || ());
    }
    /// The same, but it tells as `set_baked` does.
    pub(super) unsafe fn set_after(&self, g: &Game, light: &Light, first: &mut dyn FnMut()) -> bool {
        self.hand_over(g, light, &light.lamps, true, first)
    }
    /// The same for a chunk of baked scenery with its own list of lamps. It does not need
    /// to know which rooms they are in.
    /// Says whether anything had to be sent: if not, the chunk can go to the card together
    /// with the one before. `first` runs before the first change, to draw what was waiting.
    pub(super) unsafe fn set_baked(&self, g: &Game, light: &Light, lamps: &[usize], first: &mut dyn FnMut()) -> bool {
        self.hand_over(g, light, lamps, false, first)
    }
    /// This runs hundreds of times per picture, so nothing is sent that the program knows.
    unsafe fn hand_over(&self, g: &Game, light: &Light, lamps: &[usize], rooms: bool, first: &mut dyn FnMut()) -> bool {
        glUseProgram(self.program);
        let lamps = &lamps[..lamps.len().min(LAMPS)];
        // The shader stops at the first entry without reach, so one more than there are.
        let count = (lamps.len() + 1).min(LAMPS) as i32;
        let mut known = self.known.borrow_mut();
        let mut news = false;
        if known.0 != lamps || (rooms && !known.1) {
            news = true;
            first();
            let mut at = [[0f32; 4]; LAMPS];
            let mut low = [[0f32; 3]; LAMPS];
            let mut high = [[0f32; 3]; LAMPS];
            for (n, &i) in lamps.iter().enumerate() {
                let l = &fixed()[i];
                (at[n], low[n], high[n]) = (l.at, l.low, l.high);
            }
            glUniform4fv(self.at, count, at.as_ptr());
            if rooms {
                glUniform3fv(self.low, count, low.as_ptr());
                glUniform3fv(self.high, count, high.as_ptr());
            }
            known.0.clear();
            known.0.extend_from_slice(lamps);
            known.1 = rooms;
        }
        // Lamps that are off keep their place, because the lightmap refers to
        // them by number.
        let mut color = [[0f32; 4]; LAMPS];
        let mut out = false;
        for (n, &i) in lamps.iter().enumerate() {
            let c = shine(g, i) * light.seen.get(n).copied().unwrap_or(1.);
            color[n] = [c.0, c.1, c.2, fixed()[i].form];
            // The signals of a car are not part of the bounced light, dark or not. The
            // shader counts a lamp as dark below the same brightness.
            out |= c.0 + c.1 + c.2 < 1e-4 && fixed()[i].form >= 0.;
        }
        let shining = |n: usize| color[n][..3] != [0.; 3];
        let (crowd, busy) = shades::near(EYE.get(), light, lamps, shining);
        // Flashes and marks are the same for everything in a picture.
        if self.told.replace(PICTURE.get()) != PICTURE.get() {
            if !news {
                first();
            }
            self.tell();
            news = true;
        }
        let glow = light.glow;
        let now = Sent { count, color, crowd, busy, out, room: [glow.0, glow.1, glow.2, light.shelter] };
        let mut sent = self.sent.borrow_mut();
        // Hundreds of chunks in a row have no lamp or the same ones, and nobody near them.
        if sent.as_ref() == Some(&now) {
            return news;
        }
        if !news {
            first();
        }
        let before = sent.as_ref();
        let differs = |same: fn(&Sent, &Sent) -> bool| before.is_none_or(|b| b.count != count || !same(b, &now));
        if differs(|a, b| a.color == b.color) {
            glUniform4fv(self.color, count, now.color.as_ptr());
        }
        if differs(|a, b| a.crowd == b.crowd) {
            // As with the lamps, the first empty place ends the list.
            let bodies = now.crowd.iter().position(|c| c[3] == 0.).map_or(shades::CROWD, |n| n + 1);
            glUniform4fv(self.crowd, bodies as i32, now.crowd.as_ptr());
        }
        if differs(|a, b| a.busy == b.busy) {
            glUniform1fv(self.busy, count, now.busy.as_ptr());
        }
        if differs(|a, b| a.out == b.out) {
            glUniform1f(self.out, out as u8 as f32);
        }
        if differs(|a, b| a.room == b.room) {
            glUniform4f(self.room, now.room[0], now.room[1], now.room[2], now.room[3]);
        }
        *sent = Some(now);
        true
    }
    unsafe fn tell(&self) {
        let f = GLARE.get();
        let row = |v: V| [v.0, v.1, v.2];
        glUniform4f(self.glare[0], f.p.0, f.p.1, f.p.2, f.reach);
        glUniform2fv(self.solid[0], 1, &SOLID.get());
        glUniform4fv(self.solid[1], 1, &FROM.get());
        // The rest does not matter while there is no such light, which is nearly always.
        if f.reach > 0. {
            for (slot, v) in self.glare[1..].iter().zip([f.color, f.low, f.high, f.line]) {
                glUniform3fv(*slot, 1, &row(v));
            }
        }
        MARKED.with_borrow(|(m, n)| {
            // One more than there are: the first empty one ends the list.
            let count = (n + 1).min(flames::MARKS) as i32;
            for (slot, values) in self.marks.iter().zip(m) {
                glUniform4fv(*slot, count, values.as_ptr());
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rooms_only_receive_their_own_lamps() {
        // The study is lit. The panic room next door has a different colour.
        let study = at(&Game::new(), V(1., 26., -61.));
        assert!(!study.lamps.is_empty());
        for i in study.lamps {
            let l = &level().lamps[i];
            assert!(l.min.0 <= 1.4 && l.max.0 >= 0.6, "lamp of another room");
        }
    }
    #[test]
    fn with_the_option_soft_no_lamp_changes_quickly() {
        let step = 1. / 30.;
        let jump = |calm: bool| {
            let mut most = 0f32;
            for l in &level().lamps {
                for i in 0..600 {
                    let t = i as f32 * step;
                    most = most.max((now(l, t + step, calm) - now(l, t, calm)).abs());
                }
            }
            most
        };
        assert!(jump(true) < 0.05, "a jump of {} from one moment to the next", jump(true));
        assert!(jump(false) > 0.3, "nothing in the whole town flickers");
    }
    #[test]
    fn cutting_power_leaves_almost_no_light() {
        let mut g = Game::new();
        let p = V(-14., 6., -40.);
        let lamps = candidates(p - X, p + X);
        let before = glow(&g, p, &lamps);
        g.power[Circuit::Offices as usize] = false;
        let after = glow(&g, p, &lamps);
        assert!(after.1 < before.1 * 0.3, "{after:?} {before:?}");
    }
}
