//! Setting off, stopping and turning round on the spot, as people really did it in front of a camera.
//!
//! Between standing and walking no two steps are alike, and a leg that is only moved from one
//! place to another looks like a skater's. So steps.nac holds recordings of it, and this file
//! knows from a table what the feet do in them: when each one leaves the floor, and where it lands.
//!
//! The rules stay in charge. They say where somebody is and which way they look, and the
//! recording is played just as far as that: by the metres covered when somebody sets off, by the
//! angle turned when they turn round. src/tread.rs still holds every foot where it stands, so
//! whoever is interrupted by a noise, a shot or a colleague goes on from the feet they have.
//!
//! * Turns are recorded over 90 and 180 degrees to either side, for men and for women. Every turn
//!   of more than fifty degrees by somebody who is calm takes the closer one and stretches it.
//!   Smaller turns, and all turns of people who are in a hurry, remain the steps of tread.rs.
//! * Whoever comes to a planned stop puts one foot where they will stand, and the recording is of
//!   the other one that follows and of the body that comes to rest. A sudden stop is left to tread.rs.
//! * Whoever sets off from a posture at rest begins with the right foot, as the recorded people do.
//!
//! src/gaits.rs makes the picture. Without steps.nac all of this is left out.
use super::*;
use std::f32::consts::{PI, TAU};

/// One step of one foot. Shares of the recording, then metres and radians.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub lift: f32,
    pub land: f32,
    /// Where it lands: to the left of the hips and ahead of them, and which way it points against
    /// them. When somebody sets off, against the place where they stood.
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}
const fn step([lift, land, x, z, yaw]: [f32; 5]) -> Step {
    Step { lift, land, x, z, yaw }
}
/// What tools/actor_steps.py found in one recording.
pub struct Take {
    pub name: &'static str,
    pub seconds: f32,
    /// The angle turned, in radians, or the metres covered.
    pub way: f32,
    /// How much of that is done, from the beginning to the end: the shoulders, or the hips on
    /// their way.
    done: [f32; 17],
    /// How far the hips have turned, in radians.
    hips: [f32; 17],
    left: [Step; 2],
    right: [Step; 2],
}
impl Take {
    /// Whether it is a turn. Setting off gets somebody ahead without turning the hips.
    pub fn turns(&self) -> bool {
        self.hips[8] != 0.
    }
}
/// Printed by `tools/pack_actors.py -- SOURCE steps`, in the order of the file: seven of a man
/// and then the same seven of a woman.
// <takes>
pub const TAKES: [Take; 14] = [
    Take {
        name: "m_left90",
        seconds: 1.833,
        way: 1.592,
        done: [0.000, 0.038, 0.133, 0.249, 0.355, 0.453, 0.558, 0.657, 0.736, 0.802, 0.861, 0.932, 0.985, 1.000, 1.000, 1.000, 1.000],
        hips: [0.000, 0.045, 0.163, 0.327, 0.478, 0.675, 0.862, 1.001, 1.128, 1.251, 1.378, 1.492, 1.547, 1.583, 1.601, 1.605, 1.596],
        left: [step([0.145, 0.291, 0.070, -0.080, 0.615]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
        right: [step([0.473, 0.709, -0.142, 0.041, -0.011]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
    Take {
        name: "m_right90",
        seconds: 1.800,
        way: -1.597,
        done: [0.000, 0.059, 0.180, 0.328, 0.442, 0.530, 0.605, 0.653, 0.677, 0.725, 0.786, 0.856, 0.925, 0.970, 0.989, 0.996, 1.000],
        hips: [0.000, -0.052, -0.201, -0.387, -0.575, -0.755, -0.899, -0.963, -1.026, -1.139, -1.262, -1.397, -1.495, -1.552, -1.585, -1.601, -1.600],
        left: [step([0.500, 0.685, 0.090, 0.001, -0.022]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
        right: [step([0.167, 0.352, -0.144, -0.036, -0.465]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
    Take {
        name: "m_left180",
        seconds: 2.133,
        way: 3.153,
        done: [0.000, 0.022, 0.121, 0.217, 0.304, 0.382, 0.460, 0.559, 0.669, 0.791, 0.895, 0.962, 1.000, 1.000, 1.000, 1.000, 1.000],
        hips: [0.000, 0.076, 0.352, 0.582, 0.834, 1.093, 1.373, 1.725, 2.098, 2.470, 2.786, 3.003, 3.165, 3.252, 3.214, 3.168, 3.145],
        left: [step([0.078, 0.250, 0.060, -0.159, 0.555]), step([0.641, 0.734, 0.051, 0.031, -0.039])],
        right: [step([0.312, 0.594, -0.121, 0.102, 0.428]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
    Take {
        name: "m_right180",
        seconds: 2.267,
        way: -3.083,
        done: [0.000, 0.051, 0.150, 0.280, 0.385, 0.454, 0.498, 0.550, 0.640, 0.750, 0.852, 0.932, 0.975, 0.988, 0.995, 1.000, 1.000],
        hips: [0.000, -0.060, -0.249, -0.520, -0.759, -0.949, -1.071, -1.324, -1.703, -2.106, -2.439, -2.726, -2.926, -3.025, -3.083, -3.115, -3.122],
        left: [step([0.426, 0.559, 0.126, -0.028, -0.291]), step([0.897, 0.985, 0.095, -0.016, -0.013])],
        right: [step([0.176, 0.294, -0.105, -0.033, -0.137]), step([0.662, 0.838, -0.146, 0.025, -0.093])],
    },
    Take {
        name: "m_start",
        seconds: 0.967,
        way: 0.607,
        done: [0.000, 0.010, 0.017, 0.025, 0.037, 0.057, 0.083, 0.122, 0.173, 0.238, 0.315, 0.406, 0.518, 0.646, 0.765, 0.881, 1.000],
        hips: [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000],
        left: [step([0.862, 1.000, 0.097, 0.575, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
        right: [step([0.172, 0.690, -0.042, 0.525, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
    Take {
        name: "m_stop_l",
        seconds: 0.867,
        way: 0.282,
        done: [0.000, 0.185, 0.308, 0.413, 0.521, 0.621, 0.707, 0.778, 0.834, 0.876, 0.913, 0.943, 0.964, 0.980, 0.991, 0.996, 1.000],
        hips: [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000],
        left: [step([0.038, 0.385, 0.148, 0.269, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
        right: [step([2.000, 2.000, 0.000, 0.000, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
    Take {
        name: "m_stop_r",
        seconds: 0.867,
        way: 0.282,
        done: [0.000, 0.185, 0.308, 0.413, 0.521, 0.621, 0.707, 0.778, 0.834, 0.876, 0.913, 0.943, 0.964, 0.980, 0.991, 0.996, 1.000],
        hips: [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000],
        left: [step([2.000, 2.000, 0.000, 0.000, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
        right: [step([0.038, 0.385, -0.148, 0.269, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
    Take {
        name: "f_left90",
        seconds: 1.833,
        way: 1.567,
        done: [0.000, 0.037, 0.131, 0.246, 0.359, 0.442, 0.499, 0.556, 0.606, 0.662, 0.737, 0.819, 0.899, 0.949, 0.977, 0.992, 1.000],
        hips: [0.000, 0.032, 0.105, 0.219, 0.363, 0.477, 0.582, 0.682, 0.777, 0.907, 1.074, 1.243, 1.380, 1.471, 1.517, 1.542, 1.558],
        left: [step([0.236, 0.436, 0.068, -0.061, 0.685]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
        right: [step([0.545, 0.764, -0.126, 0.001, 0.139]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
    Take {
        name: "f_right90",
        seconds: 1.900,
        way: -1.558,
        done: [0.000, 0.069, 0.178, 0.300, 0.402, 0.488, 0.567, 0.626, 0.688, 0.765, 0.836, 0.891, 0.940, 0.973, 0.995, 1.000, 1.000],
        hips: [0.000, -0.054, -0.161, -0.304, -0.440, -0.585, -0.700, -0.816, -0.954, -1.128, -1.275, -1.386, -1.466, -1.516, -1.549, -1.561, -1.564],
        left: [step([0.491, 0.754, 0.057, -0.004, -0.080]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
        right: [step([0.193, 0.351, -0.152, -0.046, -0.834]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
    Take {
        name: "f_left180",
        seconds: 1.800,
        way: 3.151,
        done: [0.000, 0.076, 0.177, 0.303, 0.460, 0.619, 0.738, 0.838, 0.919, 0.967, 0.982, 0.982, 0.982, 0.982, 0.990, 0.996, 1.000],
        hips: [0.000, 0.274, 0.585, 0.899, 1.245, 1.614, 1.962, 2.382, 2.698, 2.860, 2.926, 2.936, 2.999, 3.074, 3.115, 3.142, 3.152],
        left: [step([0.333, 0.463, -0.048, -0.089, -0.114]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
        right: [step([0.056, 0.241, -0.203, 0.117, 0.607]), step([0.685, 0.852, -0.125, -0.021, 0.040])],
    },
    Take {
        name: "f_right180",
        seconds: 1.733,
        way: -3.142,
        done: [0.000, 0.038, 0.101, 0.185, 0.308, 0.494, 0.672, 0.800, 0.888, 0.948, 0.971, 0.975, 0.987, 0.997, 1.000, 1.000, 1.000],
        hips: [0.000, -0.177, -0.428, -0.746, -1.166, -1.596, -1.945, -2.342, -2.663, -2.893, -2.987, -3.033, -3.100, -3.157, -3.183, -3.171, -3.142],
        left: [step([0.058, 0.288, 0.280, -0.027, -0.744]), step([0.615, 0.827, 0.050, -0.062, 0.035])],
        right: [step([0.327, 0.558, -0.096, -0.076, -0.283]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
    Take {
        name: "f_start",
        seconds: 0.933,
        way: 0.768,
        done: [0.000, 0.023, 0.050, 0.077, 0.106, 0.140, 0.180, 0.231, 0.295, 0.376, 0.475, 0.580, 0.689, 0.779, 0.850, 0.926, 1.000],
        hips: [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000],
        left: [step([0.643, 1.000, 0.079, 0.693, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
        right: [step([0.036, 0.500, -0.010, 0.618, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
    Take {
        name: "f_stop_l",
        seconds: 1.133,
        way: 0.348,
        done: [0.000, 0.252, 0.437, 0.579, 0.688, 0.775, 0.843, 0.888, 0.924, 0.954, 0.974, 0.990, 0.998, 1.000, 1.000, 1.000, 1.000],
        hips: [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000],
        left: [step([0.059, 0.441, 0.141, 0.288, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
        right: [step([2.000, 2.000, 0.000, 0.000, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
    Take {
        name: "f_stop_r",
        seconds: 1.133,
        way: 0.348,
        done: [0.000, 0.252, 0.437, 0.579, 0.688, 0.775, 0.843, 0.888, 0.924, 0.954, 0.974, 0.990, 0.998, 1.000, 1.000, 1.000, 1.000],
        hips: [0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000, 0.000],
        left: [step([2.000, 2.000, 0.000, 0.000, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
        right: [step([0.059, 0.441, -0.141, 0.288, 0.000]), step([2.000, 2.000, 0.000, 0.000, 0.000])],
    },
];
// </takes>
/// Where the recording of somebody who sets off is, among the seven of a person.
const START: usize = 4;
/// The two of somebody who stops, with the left or the right foot as the last one.
const STOP: usize = 5;
/// How many recordings there are of one person.
const EACH: usize = 7;

/// The value of a curve at a share of the recording.
fn along(curve: &[f32; 17], t: f32) -> f32 {
    let t = t.clamp(0., 1.) * 16.;
    let i = (t as usize).min(15);
    curve[i] + (curve[i + 1] - curve[i]) * (t - i as f32)
}
/// The moment at which so much is done.
fn when(curve: &[f32; 17], done: f32) -> f32 {
    let i = (1..16).find(|&i| curve[i] >= done).unwrap_or(16);
    let (a, b) = (curve[i - 1], curve[i]);
    (i as f32 - 1. + ((done - a) / (b - a).max(1e-4)).clamp(0., 1.)) / 16.
}

/// Turns of less than this are left to the steps of tread.rs, in radians.
pub const LEAST: f32 = 0.87;
/// So far a recorded turn may be stretched or shortened.
const STRETCH: [f32; 2] = [0.5, 1.5];
/// How fast a recording may be played, against the pace it was recorded at: while the body does
/// not move yet or no more, and at most.
const SPEEDS: [f32; 2] = [1.25, 2.4];

/// The fastest that somebody calm turns, in radians per second. The people who were recorded
/// reach 2.4.
const FASTEST: f32 = 2.8;

data! {
/// The recording somebody is in the middle of.
#[derive(Copy, Debug, Default)]
struct Playing {
    /// Its number in the table, counted from 1. 0 is none.
    take: u8,
    /// How far it has got, 0 to 1, and how much of the picture belongs to it.
    t: f32,
    share: f32,
    /// Where somebody looked when it began, in radians.
    from: f32,
    /// What there is to do, in radians or metres, and how much of it is done.
    whole: f32,
    done: f32,
    /// The one before, while it fades.
    old: u8,
    old_t: f32,
    old_share: f32,
}
}

/// Whether the recordings are there.
pub fn recorded() -> bool {
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| assets::has("steps.nac") && assets::has("gaits.nac"))
}

/// What a foot does at the moment.
#[derive(Clone, Copy, Debug)]
pub struct Due {
    /// Progress through the air, 0 to 1.
    pub swing: f32,
    /// Where it goes and which way it will point. `None`: into the posture everybody stands in.
    pub to: Option<(V, f32)>,
}

impl Playing {
    fn now(&self) -> Option<&'static Take> {
        // A save that was damaged may hold any number.
        TAKES.get((self.take as usize).wrapping_sub(1))
    }
    pub fn turns(&self) -> bool {
        self.now().is_some_and(Take::turns)
    }
    fn kind(&self) -> Option<usize> {
        self.now().map(|_| (self.take as usize - 1) % EACH)
    }
    pub fn starts(&self) -> bool {
        self.kind() == Some(START)
    }
    pub fn stops(&self) -> bool {
        self.kind().is_some_and(|k| k >= STOP)
    }
    pub fn plays(&self) -> bool {
        self.now().is_some()
    }
    /// How much of the picture belongs to recordings.
    pub fn amount(&self) -> f32 {
        smooth(self.share).max(smooth(self.old_share))
    }
    /// What gaits.rs draws: which recording, how far it has got, and how much of it.
    pub fn layers(&self) -> [(usize, f32, f32); 2] {
        [(self.old, self.old_t, self.old_share), (self.take, self.t, self.share)].map(|(take, t, share)| {
            if take == 0 || take as usize > TAKES.len() { (0, 0., 0.) } else { (take as usize - 1, t, smooth(share)) }
        })
    }
    /// Whether every step of it has been taken.
    pub fn settled(&self) -> bool {
        self.now().is_none_or(|n| n.left.iter().chain(&n.right).all(|s| s.land > 1.5 || self.t > s.land))
    }
    fn begin(&mut self, take: usize, facing: f32, whole: f32) {
        self.end();
        (self.take, self.t, self.share, self.from, self.whole, self.done) = (take as u8 + 1, 0., 0., facing, whole, 0.);
    }
    /// Leave it. The picture fades, whatever comes next.
    pub fn end(&mut self) {
        if self.take > 0 && self.share >= self.old_share {
            (self.old, self.old_t, self.old_share) = (self.take, self.t, self.share);
        }
        (self.take, self.share) = (0, 0.);
    }
    /// Somebody who stands wants to look `gap` radians farther to the left.
    pub fn turn(&mut self, facing: f32, gap: f32, woman: bool) {
        let far = gap.abs() > 2.3;
        self.begin(woman as usize * EACH + far as usize * 2 + (gap < 0.) as usize, facing, gap);
    }
    /// Somebody who stands sets off. `size` is the length of their steps against the recorded ones.
    pub fn start(&mut self, facing: f32, size: f32, woman: bool) {
        let take = woman as usize * EACH + START;
        self.begin(take, facing, TAKES[take].way * size);
    }
    /// Somebody who walks has put down a foot where it can stay, with `left` metres to go. The
    /// other foot only has to follow.
    pub fn stop(&mut self, facing: f32, left: f32, foot: usize, woman: bool) {
        self.begin(woman as usize * EACH + STOP + foot, facing, left.max(0.03));
    }
    /// How far somebody who stops still has to go, in metres.
    pub fn left(&self) -> f32 {
        (self.whole - self.done).max(0.)
    }
    /// One step of the simulation. `moved` is the angle or the way since the last one, `gap` the
    /// angle that is left.
    pub fn advance(&mut self, moved: f32, gap: f32, dt: f32) {
        self.old_share -= dt / 0.22;
        if self.old_share <= 0. {
            (self.old, self.old_t, self.old_share) = (0, 0., 0.);
        }
        let Some(now) = self.now() else { return };
        self.done += moved;
        if self.turns() {
            // They think better of it, or what they look at moves.
            let whole = self.done + gap;
            if !(STRETCH[0]..STRETCH[1]).contains(&(whole / now.way)) {
                return self.end();
            }
            self.whole += (whole - self.whole) * (dt * 8.).min(1.);
        }
        self.share = (self.share + dt / 0.16).min(1.);
        let goal = when(&now.done, self.done / self.whole);
        let [mut least, most] = SPEEDS.map(|s| s * dt / now.seconds);
        if self.turns() && gap.abs() < 0.25 {
            // Round already. In the studio they had all the time in the world to bring the last
            // foot along, but here the next thing is waiting.
            least *= 1.9;
        }
        if self.stops() {
            // The last step takes as long as there is way left.
            least *= 0.6;
        }
        self.t += (goal - self.t).clamp(least, most);
        if self.t >= 1. {
            self.t = 1.;
            self.end();
        }
    }
    /// Which way the hips point.
    pub fn hips(&self) -> f32 {
        // They hang on a spring that is a little late.
        self.now().map_or(0., |n| self.from + along(&n.hips, self.t + 0.09 / n.seconds) * self.whole / n.way)
    }
    /// What a foot does, unless it stands. `up` tells whether it is in the air already.
    pub fn due(&self, foot: usize, up: bool) -> Option<Due> {
        let now = self.now()?;
        let steps = [&now.left, &now.right][foot];
        let k = steps.iter().rposition(|s| self.t >= s.lift)?;
        let s = &steps[k];
        if self.t >= s.land && !up {
            return None;
        }
        let swing = ((self.t - s.lift) / (s.land - s.lift)).clamp(0.001, 1.);
        let size = self.whole / now.way;
        let to = if self.starts() {
            Some((V(s.x, 0., s.z * size - self.done), 0.))
        } else if self.stops() || k == 1 || steps[1].lift > 1.5 {
            None
        } else {
            let hips = self.from + along(&now.hips, s.land) * size;
            Some((turned(V(s.x, 0., s.z), hips), hips + s.yaw))
        };
        Some(Due { swing, to })
    }
    /// Whether somebody who sets off has come so far that the second step is due, which is a
    /// step like all others.
    pub fn off(&self) -> bool {
        self.starts() && self.now().is_some_and(|n| self.t >= n.left[0].lift)
    }
    /// Whether the first step has landed.
    pub fn settled_first(&self) -> bool {
        self.now().is_some_and(|n| self.t > n.right[0].land)
    }
    /// Setting off: how far that has got, 0 to 1, and how far ahead of the body the right foot is
    /// going to be then.
    pub fn setting_off(&self) -> Option<(f32, f32)> {
        let now = self.now().filter(|_| self.starts())?;
        let (step, end) = (&now.right[0], now.left[0].lift);
        Some(((self.t / end).min(1.), (step.z - along(&now.done, end) * now.way) * self.whole / now.way))
    }
    /// Where the recording ends.
    pub fn goal(&self) -> f32 {
        self.from + self.whole
    }
}

/// How fast somebody who has no reason to hurry turns, in radians per second: `gap` radians are
/// left, and `now` is how fast they turn already. Shoulders have weight, too. They need a moment
/// to come round, and they do not stop at once.
pub fn unhurried(gap: f32, now: f32, rate: f32) -> f32 {
    rate.min(FASTEST).min(now.abs() + 0.85).min(0.35 + gap.abs() * 3.4)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn turned(v: V, yaw: f32) -> V {
    let (s, c) = yaw.sin_cos();
    V(v.0 * c + v.2 * s, v.1, v.2 * c - v.0 * s)
}
/// The short way from one direction to another.
pub fn between(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    /// Somebody who stands and turns to `to` without haste: how long it takes them to look there,
    /// and how they stand two seconds later.
    fn round(manner: u8, to: f32) -> (f32, Motion, f32) {
        let mut m = Motion::default();
        m.tread.manner = manner;
        m.set(Act::Idle);
        let (mut yaw, mut took) = (0f32, 0.);
        for i in 0..(6. / DT) as usize {
            let gap = to - yaw;
            let rate = m.tread.unhurried(gap, 5., DT);
            yaw += gap.clamp(-rate * DT, rate * DT);
            m.advance(O, V(yaw.sin(), 0., yaw.cos()), DT);
            let feet = &m.tread.feet;
            assert!(feet[0].swing == 0. || feet[1].swing == 0., "both feet are in the air: {manner} to {to}");
            if (to - yaw).abs() > 0.05 {
                took = i as f32 * DT;
            }
        }
        (took, m, yaw)
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn whoever_is_calm_turns_round_with_one_foot_after_the_other_and_stands_there() {
        for manner in [1, 5, 8, 10, 14, 17] {
            for to in [1.0, 1.57, -1.57, 2.2, 3.1, -3.1] {
                let (took, m, yaw) = round(manner, to);
                assert!((yaw - to).abs() < 0.02, "{manner} to {to}: looks {yaw}");
                assert!((0.6..3.).contains(&took), "{manner} to {to}: takes {took} s");
                assert!(!m.tread.turning() && m.tread.play.take == 0, "{manner} to {to}: never done");
                for foot in &m.tread.feet {
                    assert!(foot.swing == 0. && between(foot.yaw, to).abs() < 0.9, "{manner} to {to}: a foot points {}", foot.yaw);
                }
            }
        }
    }

    #[test]
    fn whoever_has_a_reason_to_hurry_turns_as_fast_as_ever() {
        for mind in [Mind::Suspicious, Mind::Investigate, Mind::Search, Mind::Combat, Mind::Flee] {
            let mut g = Game::new();
            g.guards[0].mind = mind;
            g.guards[0].face = Z;
            let mut took = 0;
            while g.guards[0].face.dot(X) < 0.999 && took < 400 {
                g.turn(0, X, DT, 7.);
                took += 1;
            }
            assert!(took as f32 * DT < 1.58 / 7. + 2. * DT, "{mind:?} takes {} s", took as f32 * DT);
        }
    }

    #[test]
    fn what_the_table_says_about_the_feet_can_be_done_with_two_legs() {
        for take in &TAKES {
            assert!(take.done[0].abs() < 0.02 && (take.done[16] - 1.).abs() < 0.02, "{}", take.name);
            let steps = || take.left.iter().map(|s| (0, s)).chain(take.right.iter().map(|s| (1, s))).filter(|(_, s)| s.lift < 1.);
            for (f, s) in steps() {
                assert!(s.lift < s.land, "{} lands before it lifts", take.name);
                let both = steps().any(|(o, p)| o != f && s.lift < p.land - 0.01 && p.lift < s.land - 0.01);
                assert!(!both, "{}: both feet are in the air", take.name);
            }
        }
    }

    #[test]
    fn a_damaged_number_of_a_recording_is_harmless() {
        for take in [15, 99, 255] {
            let mut play = Playing { take, old: take, t: 0.5, share: 1., old_share: 1., whole: 0., ..Playing::default() };
            assert!(play.layers().iter().all(|l| l.0 < TAKES.len()));
            play.advance(0.1, 0.1, DT);
            assert!(play.due(0, false).is_none() && play.hips() == 0. && !play.off());
        }
    }

    /// `SECONDS=40 dev/test -v who_turns_and_who_sets_off` tells which people do something recorded
    /// in the real mission: who, when, where. Then `dev/play "unseen, at PLACE, wait T, stalk
    /// NUMBER 2.5 90, film .1 24, wait 2.4"` shows it.
    #[test]
    #[ignore = "a survey"]
    fn who_turns_and_who_sets_off() {
        let seconds: f32 = std::env::var("SECONDS").map_or(40., |s| s.parse().unwrap());
        let mut g = Game::new();
        g.menu = false;
        g.cheats.unseen = true;
        g.b.p = V(0., 0.3, -36.);
        let mut was = vec![0; g.guards.len()];
        let mut went = vec![0.; g.guards.len()];
        let mut ends = [[0; 2]; 2];
        for i in 0..(seconds / DT) as usize {
            g.tick(DT, &[0; 512]);
            for (n, b) in g.guards.iter().enumerate() {
                let play = &b.motion.tread.play;
                if play.take != was[n] {
                    if let Some(take) = play.now() {
                        println!("{:.2} s: {n} {:?} {} at {:.1} {:.1} {:.1}, whole {:.2}, {:?}", i as f32 * DT, b.look, take.name, b.b.p.0, b.b.p.1, b.b.p.2, play.whole, b.motion.act);
                    }
                    if was[n] > 0 {
                        let start = (was[n] as usize - 1) % EACH == START;
                        ends[start as usize][(play.old_t > if start { 0.6 } else { 0.7 }) as usize] += 1;
                    }
                }
                was[n] = play.take;
                let going = b.motion.tread.going;
                if going < 0.3 && went[n] >= 0.3 {
                    println!("{:.2} s: {n} {:?} stops at {:.1} {:.1} {:.1}", i as f32 * DT, b.look, b.b.p.0, b.b.p.1, b.b.p.2);
                }
                went[n] = going;
            }
        }
        println!("turns {} broken off, {} done. starts {} broken off, {} done", ends[0][0], ends[0][1], ends[1][0], ends[1][1]);
    }
}
