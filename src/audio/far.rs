//! The rest of the city: what happens many streets away.
//!
//! Every now and then a siren passes somewhere behind the towers, a train crosses a
//! bridge, a dog has heard something. All of these are recordings that have been made
//! distant already (`far` in tools/pack_sounds.py). This file decides when one is due
//! and moves it, because what makes a sound far away is not only that it is quiet:
//!
//! * It passes from one side to the other, and stays there when the head turns.
//! * The wind carries it over in pieces. It swells, goes dull and nearly gets lost.
//! * The towers on the other side of the street answer half a second later.
//! * A roof takes all but a murmur of it, and a cellar takes everything.
use super::bank::{bank, Clip};
use super::dsp::{cutoff, smoothstep, Dice, Glide, OnePole, BLOCK, RATE};
use super::voice::{hear, Placement};
use super::{Ambience, Listener};
use std::f32::consts::PI;

/// How many of [`SOUNDS`] are sirens. They come first in the list.
const SIRENS: usize = 6;
/// Everything there is, with its loudness. The sirens are about as loud as the one this
/// game had before: some 8 dB below the rain, which a steady tone still gets through.
const SOUNDS: [(&str, f32); 10] = [
    ("siren_far_0", 0.27),
    ("siren_far_1", 0.27),
    ("siren_far_2", 0.27),
    ("siren_far_3", 0.3),
    ("siren_far_4", 0.34),
    ("siren_far_5", 0.27),
    ("far_train", 0.24),
    ("far_horn", 0.24),
    ("far_dog", 0.4),
    ("far_jet", 0.32),
];
/// Seconds from the start of one sound to the start of the next, at least and at most.
const PAUSE: (f32, f32) = (60., 150.);
/// How often a siren is joined by a second one.
const COMPANY: f32 = 0.35;
/// Seconds until the towers answer.
const ANSWER: f32 = 0.43;
/// What a roof and walls leave: a share of the loudness, and little above this pitch.
/// At its loudest it comes close to the hum of the room itself, and no further.
const INDOORS: (f32, f32) = (0.3, 460.);

/// One way a sound arrives: directly, or thrown back by the towers.
#[derive(Clone, Copy, Default)]
struct Path {
    level: [Glide; 2],
    /// Two filters in a row for each ear: air and corners swallow a lot of treble.
    dull: [[OnePole; 2]; 2],
}

/// A sound on its way past.
struct Passing {
    clip: Clip,
    /// Playhead in samples of the recording.
    position: f32,
    /// Speed of playback, a little different every time.
    speed: f32,
    gain: f32,
    /// Direction it comes from at the start, and how far round it gets, in radians.
    begin: f32,
    sweep: f32,
    /// How well the wind carries it, 0..1, where that is heading, and for how long.
    carried: f32,
    heading: f32,
    wait: f32,
    direct: Path,
    answer: Path,
}

/// All of it, with the time until the next one.
pub struct Far {
    dice: Dice,
    wait: f32,
    /// Seconds until a second siren joins the first.
    joins: Option<f32>,
    /// The last few that played. None of them comes again yet.
    heard: [usize; 3],
    passing: [Option<Passing>; 2],
}

impl Default for Far {
    fn default() -> Self {
        Self {
            dice: Dice::new(0xc17f_a12d),
            wait: 24.,
            joins: None,
            heard: [usize::MAX; 3],
            passing: [None, None],
        }
    }
}

impl Far {
    /// Another evening in the same city, see `Mixer::shuffle`.
    pub fn shuffle(&mut self, dice: Dice) {
        self.dice = dice;
        self.wait = self.dice.range(18., 50.);
    }
    /// Something that has not been heard lately. `siren` asks for a siren.
    fn choose(&mut self, siren: bool) -> usize {
        let (first, count) = if siren { (0, SIRENS) } else { (SIRENS, SOUNDS.len() - SIRENS) };
        let start = self.dice.pick(count);
        (0..count)
            .map(|i| first + (start + i) % count)
            .find(|n| !self.heard.contains(n))
            .unwrap_or(first + start)
    }

    /// Let one of the sounds pass. `yaw` is where the player looks right now.
    pub fn start(&mut self, n: usize, yaw: f32) {
        let Some(slot) = self.passing.iter().position(|p| p.is_none()) else { return };
        // The second of two comes from the other side of the city.
        let other = self.passing.iter().flatten().next().map(|p| (p.begin + PI, -p.sweep.signum()));
        self.heard = [n, self.heard[0], self.heard[1]];
        let (name, gain) = SOUNDS[n];
        let clip = bank().clip(name);
        // It starts well to one side and crosses over to the other, in front of the player
        // or behind. The right hand points to `yaw`, so 0 and PI are the two sides.
        let side = if self.dice.pick(2) == 0 { 1. } else { -1. };
        let right = if self.dice.pick(2) == 0 { 0. } else { PI };
        let (begin, side) = other.unwrap_or((yaw + right, side));
        let begin = begin + side * self.dice.range(0.1, 0.5);
        // A dog stays where it is.
        let sweep = if name == "far_dog" { 0. } else { side * self.dice.range(1.7, 2.6) };
        self.passing[slot] = Some(Passing {
            clip,
            position: 0.,
            speed: self.dice.range(0.93, 1.05),
            gain: gain * self.dice.range(0.75, 1.1) * if other.is_some() { 0.7 } else { 1. },
            begin,
            sweep,
            carried: 0.5,
            heading: 0.7,
            wait: 1.5,
            direct: Path::default(),
            answer: Path::default(),
        });
    }

    /// Is anything passing? For the tests.
    #[cfg(test)]
    pub fn busy(&self) -> usize {
        self.passing.iter().flatten().count()
    }

    /// Count the time and let the next one pass when it is due.
    fn schedule(&mut self, scene: &Ambience, dt: f32) {
        self.joins = self.joins.map(|t| t - dt);
        if self.joins.is_some_and(|t| t <= 0.) {
            self.joins = None;
            let n = self.choose(true);
            self.start(n, scene.yaw);
        }
        self.wait -= dt;
        if self.wait > 0. {
            return;
        }
        self.wait = self.dice.range(PAUSE.0, PAUSE.1);
        // Nobody would hear it down there.
        if scene.underground > 0.9 {
            return;
        }
        let siren = self.dice.range(0., 1.) < 0.6;
        let n = self.choose(siren);
        self.start(n, scene.yaw);
        if siren && self.dice.range(0., 1.) < COMPANY {
            self.joins = Some(self.dice.range(3., 9.));
        }
    }

    /// Add what is passing to `out`, and its share of the room to `echo`.
    pub fn mix(&mut self, out: &mut [[f32; 2]], echo: &mut [[f32; 2]], scene: &Ambience, pace: f32) {
        debug_assert!(out.len() <= BLOCK);
        // Time stands still in the menu. What is passing already goes on quietly.
        if !scene.paused {
            self.schedule(scene, out.len() as f32 / RATE);
        }
        for slot in &mut self.passing {
            if slot.as_mut().is_some_and(|p| !p.mix(out, echo, scene, pace, &mut self.dice)) {
                *slot = None;
            }
        }
    }
}

impl Passing {
    /// Returns false once it is over.
    fn mix(&mut self, out: &mut [[f32; 2]], echo: &mut [[f32; 2]], scene: &Ambience, pace: f32, dice: &mut Dice) -> bool {
        let frames = out.len();
        let length = self.clip.data.len() as f32;
        let way = (self.position / length).min(1.);

        // The wind changes its mind every second or two.
        self.wait -= frames as f32 / RATE;
        if self.wait <= 0. {
            self.wait = dice.range(0.7, 2.6);
            self.heading = dice.range(0.12, 1.);
        }
        self.carried += (self.heading - self.carried) * (frames as f32 / RATE * 1.3).min(1.);

        let inside = scene.indoors.clamp(0., 1.);
        let below = 1. - scene.underground.clamp(0., 1.);
        // On a roof there is nothing in between any more.
        let high = smoothstep(4., 40., scene.height);
        let level = self.gain
            * below
            * (1. - inside * (1. - INDOORS.0))
            * (0.3 + 0.7 * self.carried)
            * (0.85 + 0.3 * high);
        let clear = 750. + 1900. * self.carried + 700. * high;
        // Pitch is heard in ratios, so the way from outside to inside goes in ratios.
        let bright = clear * (INDOORS.1 / clear).powf(inside.max(1. - below));

        let listener = Listener { ear: scene.ear, yaw: scene.yaw };
        // It is lowest once it has gone past, like everything that drives by.
        let speed = self.clip.speed * self.speed * (1.02 - 0.04 * smoothstep(0.3, 0.8, way)) * pace;
        let late = ANSWER * RATE * self.clip.speed;
        let bearing = self.begin + self.sweep * way;
        // The answer comes from across the street, duller and quieter.
        for (path, bearing, share, dull) in [
            (&mut self.direct, bearing, 1., 1.),
            (&mut self.answer, bearing + 0.8 * PI, 0.42, 0.55),
        ] {
            // Far enough away that the direction is all that counts.
            let place = Placement {
                at: Some(listener.ear + super::V(bearing.cos(), 0., bearing.sin()) * 30.),
                gain: 1.,
                reach: 1e5,
                send: 0.,
                muffle: 0.,
            };
            let heard = hear(&place, &listener);
            let brightest = heard.tone[0].max(heard.tone[1]);
            let mut tone = [0.; 2];
            for i in 0..2 {
                // Low notes bend around the head, so the far ear loses less than it would
                // of something bright and near.
                path.level[i].aim(level * share * heard.gain[i].powf(0.6), 0.25, frames);
                tone[i] = cutoff(bright * dull * heard.tone[i] / brightest);
            }
            let from = if share < 1. { self.position - late } else { self.position };
            for (n, (frame, echo)) in out.iter_mut().zip(echo.iter_mut()).enumerate() {
                let raw = self.clip.read(from + n as f32 * speed);
                for i in 0..2 {
                    let first = path.dull[i][0].low(raw, tone[i]);
                    let sample = path.dull[i][1].low(first, tone[i]) * path.level[i].next();
                    frame[i] += sample;
                    echo[i] += sample * 0.5;
                }
            }
        }
        self.position += frames as f32 * speed;
        self.position < length + late + 200.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Let a scene run for some seconds and say which sounds began, and how loud all
    /// of it was.
    fn run(far: &mut Far, scene: &Ambience, seconds: f32) -> (Vec<usize>, f32) {
        let (mut order, mut power) = (Vec::new(), 0f32);
        let blocks = (seconds * RATE / BLOCK as f32) as usize;
        for _ in 0..blocks {
            let (mut out, mut echo) = ([[0f32; 2]; BLOCK], [[0f32; 2]; BLOCK]);
            let before = far.busy();
            far.mix(&mut out, &mut echo, scene, 1.);
            if far.busy() > before {
                order.push(far.heard[0]);
            }
            power += out.iter().flatten().map(|x| x * x).sum::<f32>();
        }
        (order, (power / (blocks * BLOCK * 2) as f32).sqrt())
    }

    /// Rare, and never the same thing twice in a row.
    #[test]
    fn the_city_is_heard_now_and_then_and_does_not_repeat_itself() {
        let mut far = Far::default();
        let (order, _) = run(&mut far, &Ambience::default(), 1800.);
        assert!((12..40).contains(&order.len()), "{order:?}");
        for near in order.windows(3) {
            assert!(near[0] != near[1] && near[1] != near[2] && near[0] != near[2], "{order:?}");
        }
        let sirens = order.iter().filter(|&&n| n < SIRENS).count();
        assert!(sirens * 3 > order.len() && sirens < order.len(), "{order:?}");
    }

    /// Outside it is there, under a roof it is a murmur, in the cellar it is gone.
    #[test]
    fn a_roof_leaves_a_murmur_and_a_cellar_nothing() {
        let level = |scene: Ambience| {
            let mut far = Far::default();
            far.start(1, 0.);
            // The levels slide into place first.
            run(&mut far, &scene, 3.);
            run(&mut far, &scene, 10.).1
        };
        let street = level(Ambience::default());
        let room = level(Ambience { indoors: 1., ..Default::default() });
        let cellar = level(Ambience { underground: 1., indoors: 1., ..Default::default() });
        assert!(street > 0.002, "{street}");
        assert!(room < street * 0.16 && room > street * 0.04, "{room} {street}");
        assert!(cellar < 1e-6, "{cellar}");
    }
}
