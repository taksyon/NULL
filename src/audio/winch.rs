//! The winch of the grapple on the left wrist, for as long as its line runs.
//!
//! Two recordings follow what the line really does. Wire rattles off a spool as fast as
//! the claw flies, and a small electric motor winds it in again. Its pitch is the speed
//! of the line, so it can be heard gathering way. Under load it growls and turns a little
//! slower than it would like to, and with nothing on the line it whines. Hanging still, it
//! only hums against the weight.
use super::beds::Looper;
use super::dsp::{cutoff, Dice, Glide, OnePole, RATE};
use super::Ambience;

/// Loudness in the left ear and in the right one: the launcher is on the left.
const HAND: [f32; 2] = [0.46, 0.30];

/// What the winch does at the moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Winding {
    /// Metres of line in a second, in or out.
    pub speed: f32,
    /// How hard it pulls, 0..1.
    pub load: f32,
    /// The motor is on. In flight the claw pulls the line out by itself.
    pub motor: bool,
}

pub struct Winch {
    dice: Dice,
    motor: Looper,
    /// The same motor an octave higher: its gears.
    gears: Looper,
    spool: Looper,
    /// Loudness of the motor, of its gears and of the spool.
    level: [Glide; 3],
    /// Playback speed of the motor and of the spool.
    pace: [Glide; 2],
    dull: OnePole,
    /// A motor under load is never quite even.
    labour: Glide,
    heading: f32,
    wait: f32,
}

impl Default for Winch {
    fn default() -> Self {
        Self {
            dice: Dice::new(0x3b1c_90af),
            motor: Looper::new("loop_winch", 0.),
            gears: Looper::new("loop_winch", 0.37),
            spool: Looper::new("loop_spool", 0.2),
            level: Default::default(),
            pace: [Glide::at(0.5), Glide::at(1.)],
            dull: OnePole::default(),
            labour: Glide::at(1.),
            heading: 1.,
            wait: 0.,
        }
    }
}

impl Winch {
    pub fn mix(&mut self, out: &mut [[f32; 2]], echo: &mut [[f32; 2]], scene: &Ambience, pace: f32) {
        let frames = out.len();
        let now = scene.winch.unwrap_or_default();
        let (fast, load) = (now.speed.abs(), now.load.clamp(0., 1.));
        let on = if now.motor { 1. } else { 0. };
        // It starts within a few hundredths, and stops as fast as a brake can.
        let slide = if scene.winch.is_some() { 0.035 } else { 0.03 };
        let turns = (fast / 19.).min(1.6);
        let levels = [
            on * (0.12 + 0.52 * load + 0.40 * turns.min(1.)),
            on * (0.05 + 0.20 * turns.min(1.)) * (1. - 0.45 * load),
            0.62 * (fast / 45.).min(1.).powf(0.6),
        ];
        for (glide, aim) in self.level.iter_mut().zip(levels) {
            glide.aim(aim, slide, frames);
        }
        if self.level.iter().all(|l| l.silent()) {
            // The next one starts from standstill.
            self.pace = [Glide::at(0.5), Glide::at(1.)];
            return;
        }
        self.wait -= frames as f32 / RATE;
        if self.wait <= 0. {
            self.wait = self.dice.range(0.03, 0.09);
            let rough = 0.16 * load;
            self.heading = self.dice.range(1. - rough, 1. + 0.4 * rough);
        }
        self.labour.aim(self.heading, 0.02, frames);
        if scene.winch.is_some() {
            self.pace[0].aim((0.52 + 0.95 * turns - 0.10 * load) * pace, 0.05, frames);
            self.pace[1].aim((0.75 + fast / 38.) * pace, 0.03, frames);
        } else {
            // Without current it runs down.
            self.pace[0].aim(0.4 * pace, 0.09, frames);
        }
        let tone = cutoff(1500. + 5200. * turns.min(1.) + 900. * load);
        for (frame, echo) in out.iter_mut().zip(echo.iter_mut()) {
            let [motor, gears, spool] = [self.level[0].next(), self.level[1].next(), self.level[2].next()];
            let (turn, run) = (self.pace[0].next(), self.pace[1].next());
            let labour = self.labour.next();
            let hum = self.dull.low(self.motor.next(turn) * motor * labour, tone);
            let sample = hum + self.gears.next(turn * 2.03) * gears * 0.55 + self.spool.next(run) * spool;
            for i in 0..2 {
                frame[i] += sample * HAND[i];
                echo[i] += sample * HAND[i] * 0.22;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::dsp::BLOCK;
    use super::*;

    /// What one ear hears of the winch in so many seconds.
    fn run(w: &mut Winch, seconds: f32, now: Option<Winding>) -> Vec<f32> {
        let scene = Ambience { winch: now, ..Default::default() };
        let mut all = Vec::new();
        for _ in 0..(seconds * RATE) as usize / BLOCK {
            let (mut out, mut echo) = ([[0.; 2]; BLOCK], [[0.; 2]; BLOCK]);
            w.mix(&mut out, &mut echo, &scene, 1.);
            all.extend(out.map(|f| f[0]));
        }
        all
    }
    fn loud(x: &[f32]) -> f32 {
        (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).sqrt()
    }
    /// How often a second the wave goes through zero: a rough measure of pitch.
    fn pitch(x: &[f32]) -> f32 {
        x.windows(2).filter(|w| (w[0] < 0.) != (w[1] < 0.)).count() as f32 * RATE / x.len() as f32
    }

    #[test]
    fn the_motor_is_as_fast_as_the_line_and_stops_with_it() {
        let mut w = Winch::default();
        assert!(loud(&run(&mut w, 0.2, None)) == 0.);
        let pull = |speed, load| Some(Winding { speed, load, motor: true });
        run(&mut w, 0.3, pull(2., 1.));
        let slow = run(&mut w, 1., pull(2., 1.));
        run(&mut w, 0.3, pull(18., 1.));
        let fast = run(&mut w, 1., pull(18., 1.));
        run(&mut w, 0.3, pull(18., 0.1));
        let light = run(&mut w, 1., pull(18., 0.1));
        run(&mut w, 0.3, Some(Winding { speed: 0., load: 0.4, motor: true }));
        let still = run(&mut w, 1., Some(Winding { speed: 0., load: 0.4, motor: true }));
        println!("slow {:.3} {:.0}  fast {:.3} {:.0}  light {:.3} {:.0}  still {:.3}", loud(&slow), pitch(&slow), loud(&fast), pitch(&fast), loud(&light), pitch(&light), loud(&still));
        assert!(pitch(&fast) > 1.5 * pitch(&slow), "the speed cannot be heard");
        assert!(loud(&fast) > loud(&slow) && loud(&fast) > loud(&light) && loud(&still) < 0.5 * loud(&fast));
        // No step in the wave when it stops, and nothing left soon after.
        let end = run(&mut w, 0.5, None);
        assert!(loud(&end[end.len() / 2..]) < 1e-3, "it runs on");
    }

    /// One pull with everything around it, from the launch to the claw coming home.
    /// `NULL_DEMO=pull.wav dev/test -v heard_from_launch` writes it into a file, with a table.
    #[test]
    fn a_pull_is_heard_from_launch_to_latch() {
        heard(crate::grapple::tests::before_a_house(), "NULL_DEMO");
    }
    /// The same for a shot into the sky: the drum brakes, the line sings as the claw falls,
    /// it clatters down, scrapes, bites, and pulls. `NULL_STRAY=miss.wav` writes it.
    #[test]
    fn a_miss_is_heard_all_the_way_down() {
        let mut g = crate::grapple::tests::yard(&[]);
        crate::grapple::tests::look(&mut g, crate::V(0., 212., -20.));
        let table = heard(g, "NULL_STRAY");
        let mut from = 0;
        for word in ["Cast", "Brake", "Clatter", "Scrape", "Bite", "Taut", "Latch"] {
            from += table[from..].find(word).unwrap_or_else(|| panic!("no {word} in its place:\n{table}"));
        }
    }
    /// Play it with everything around it, and tell what was heard when.
    fn heard(mut g: crate::Game, file: &str) -> String {
        use crate::audio::{Listener, Mixer};
        let mut mixer = Mixer::default();
        let mut all: Vec<f32> = Vec::new();
        let mut table = String::new();
        let mut silent = 0;
        for step in 0..(5.2 * 120.) as i32 {
            if step == 60 {
                g.attack(false);
            }
            g.tick(1. / 120., &[0; 512]);
            let mut scene = g.ambience(false);
            // Without the street, or nobody could tell what belongs to it.
            (scene.underground, scene.indoors, scene.hums) = (1., 0., Vec::new());
            let listener = Listener { ear: scene.ear, yaw: scene.yaw };
            for cue in std::mem::take(&mut g.sounds) {
                table += &format!("{:.2} {cue:?}\n", step as f32 / 120.);
                mixer.play(cue, &listener, 0.);
            }
            let mut out = vec![0.; 735];
            out.resize(if step % 2 == 0 { 736 } else { 734 }, 0.);
            mixer.mix(&mut out, 1., 0., &scene);
            if matches!(g.grapple.phase, crate::grapple::Phase::Pull | crate::grapple::Phase::Fall) && loud(&out) < 0.004 {
                silent += 1;
            }
            all.extend(out);
            if step % 6 == 5 {
                let n = all.len();
                table += &format!("{:.2} {:?} {:.0} dB  speed {:.1} load {:.2}\n", step as f32 / 120., g.grapple.phase, 20. * loud(&all[n - 4410..]).max(1e-6).log10(), g.grapple.speed, g.grapple.load);
            }
        }
        println!("{table}");
        if let Ok(path) = std::env::var(file) {
            super::super::tests::write_wav(&path, &all);
        }
        assert!(all.iter().all(|x| x.abs() < 1.));
        assert!(silent < 4, "the line runs and nothing is heard:\n{table}");
        table
    }
}
