//! Weighs the sounds that decide a fight against rain, machines and a shot: steps of a guard, calls of
//! a team, cuts, the launcher, a radio. Nobody can listen while this is built, so the numbers hold it.
//!
//! Every sound goes through the real mixer in a silent place, as far away as it usually is. Its
//! loudness is that of its loudest tenth of a second, in decibels below full scale: that is
//! what the ear takes for "how loud was that". The beds (rain on the street, a room full of
//! fans) are measured the same way over a longer time.
use super::dsp::RATE;
use super::*;
use crate::cuts::Stroke;
use crate::V;

const X: V = V(1., 0., 0.);

fn silent() -> Ambience {
    Ambience { indoors: 0., underground: 1., ..Default::default() }
}
fn street() -> Ambience {
    Ambience { height: 2., power: 1., ..Default::default() }
}
/// Inside, with the air of the building, a fan three metres away and servers at six.
fn plant() -> Ambience {
    Ambience { indoors: 1., power: 1., height: 12., room: 0.4, hums: vec![(X * -3., Hum::Fan, 1., 0.), (X * -6., Hum::Servers, 1., 0.)], ..Default::default() }
}
fn db(power: f32) -> f32 {
    10. * power.max(1e-12).log10()
}
/// The loudest tenth of a second of either ear, and the highest sample.
fn loudest(sound: &[f32]) -> (f32, f32) {
    let window = RATE as usize / 10 * 2;
    let power = sound.chunks(window / 2).collect::<Vec<_>>().windows(2).map(|w| w.iter().flat_map(|c| c.iter()).map(|x| x * x).sum::<f32>() / (window / 2) as f32).fold(0., f32::max);
    (db(power), sound.iter().fold(0f32, |a, b| a.max(b.abs())))
}
/// A cue by itself: its loudest tenth of a second and its peak.
fn weigh(cue: Cue) -> (f32, f32) {
    let mut mixer = Mixer::default();
    let mut out = vec![0.; 2 * RATE as usize * 2];
    // The mixer needs a moment until its volume is up.
    mixer.mix(&mut out, 1., 0., &silent());
    mixer.play(cue, &Listener::default(), 0.);
    let mut out = vec![0.; 3 * RATE as usize * 2];
    mixer.mix(&mut out, 1., 0., &silent());
    loudest(&out)
}
/// A bed: how loud a tenth of a second of it usually is.
fn bed(scene: &Ambience) -> f32 {
    let mut out = vec![0.; 30 * RATE as usize * 2];
    Mixer::default().mix(&mut out, 1., 0., scene);
    let half = &out[out.len() / 2..];
    db(half.iter().map(|x| x * x).sum::<f32>() / (half.len() / 2) as f32)
}
/// The calls of a team (teamwork.rs): three voices each, 42 recordings.
const TEAM: [Bark; 14] = [Bark::Left, Bark::Right, Bark::Stairs, Bark::Exit, Bark::Push, Bark::Hold, Bark::Go, Bark::Shifts, Bark::Alone, Bark::Room, Bark::Call, Bark::Here, Bark::Silent, Bark::Wake];
const STROKES: [Stroke; 7] = [Stroke::Down, Stroke::Back, Stroke::Over, Stroke::Up, Stroke::Thrust, Stroke::Sweep, Stroke::Cross];

/// Each call in its three voices: the quietest and the loudest of them. One mixer plays them in
/// a row, because it takes another recording each time.
fn call(line: Bark, far: f32) -> (f32, f32) {
    let mut mixer = Mixer::default();
    let mut range = (0f32, -99f32);
    for _ in 0..7 {
        mixer.play(Cue::Bark(X * far, line), &Listener::default(), 0.);
        let mut out = vec![0.; 4 * RATE as usize * 2];
        mixer.mix(&mut out, 1., 0., &silent());
        let loud = loudest(&out).0;
        range = (range.0.min(loud), range.1.max(loud));
    }
    range
}

/// The table. `dev/test -v the_mix_as_a_table` prints it.
#[test]
#[ignore = "a list to read, not a judgement"]
fn the_mix_as_a_table() {
    let (rain, machines) = (bed(&street()), bed(&plant()));
    println!("rain and traffic on the street {rain:.1} dB, a room with fan and servers {machines:.1} dB");
    let row = |name: String, cue: Cue| {
        let (loud, peak) = weigh(cue);
        println!("{name:34} {loud:6.1} dB  peak {peak:.2}  over rain {:+5.1}  over machines {:+5.1}", loud - rain, loud - machines);
    };
    for far in [3., 8., 15.] {
        row(format!("shot of a guard, {far} m"), Cue::Guard(X * far));
    }
    row("shot of the launcher".into(), Cue::Vector);
    row("a throw, a sleeve (Whoosh)".into(), Cue::Whoosh);
    for far in [8.5, 11.5] {
        row(format!("warning of a camera, {far} m"), Cue::Chirp(X * far));
    }
    row("blast, 8 m".into(), Cue::Blast(X * 8.));
    row("fist of the launcher".into(), Cue::Fist);
    for s in STROKES {
        row(format!("cut {s:?}"), Cue::Cut(s));
    }
    row("cut that meets flesh".into(), Cue::Struck(false));
    row("cut that meets steel".into(), Cue::Struck(true));
    row("own step on stone, walking".into(), Cue::Step(Floor::Stone, 0.6));
    for far in [2., 4., 6., 8.] {
        row(format!("guard step on stone, {far} m"), Cue::GuardStep(X * far, Floor::Stone));
    }
    for line in TEAM {
        for far in [5., 10.] {
            let (low, high) = call(line, far);
            println!("{:34} {low:6.1} to {high:.1} dB  over rain {:+5.1}  over machines {:+5.1}", format!("call {line:?}, {far} m"), low - rain, low - machines);
        }
    }
    for line in [Bark::Spotted, Bark::Report, Bark::Search] {
        let (low, high) = call(line, 5.);
        println!("{:34} {low:6.1} to {high:.1} dB", format!("older line {line:?}, 5 m"));
    }
    for far in [2., 5.] {
        let scene = Ambience { hums: vec![(X * far, Hum::Radio(0), 1., 0.)], ..silent() };
        println!("{:34} {:6.1} dB on average", format!("radio, {far} m"), bed(&scene));
    }
}

/// What decides a fight must come through, and a blade must not sound like a gun. Before this was
/// measured a guard's step four metres away was 1.4 dB below a room with a fan, now it is above.
#[test]
fn steps_and_calls_come_through_rain_and_machines_and_nothing_beats_a_shot() {
    let (rain, machines) = (bed(&street()), bed(&plant()));
    let shot = weigh(Cue::Guard(X * 3.)).0;
    let step = |far: f32| weigh(Cue::GuardStep(X * far, Floor::Stone)).0;
    assert!(step(4.) > machines, "a step 4 m away is {:.1} dB below the machines", machines - step(4.));
    assert!(step(8.) > rain + 3., "a step 8 m away is only {:.1} dB above the rain", step(8.) - rain);
    // But a guard is not louder than the player hears himself run.
    assert!(step(2.) < weigh(Cue::Step(Floor::Stone, 1.)).0 + 3., "a guard stamps");
    for line in TEAM {
        let (near, far) = (call(line, 5.), call(line, 10.));
        assert!(far.0 > machines + 1.5 && far.0 > rain + 8., "{line:?} is lost 10 m away: {:.1} dB", far.0);
        assert!(near.1 - near.0 < 2.5, "the voices of {line:?} are {:.1} dB apart", near.1 - near.0);
        assert!(near.1 < shot - 2., "{line:?} is as loud as a shot");
    }
    // The launcher is the player's gun: far above his own step, so that a round is felt, and not
    // above the rifle that answers it. (The table once listed the sleeve of a throw as its shot,
    // 12 dB too quiet. The shot was never that.)
    let (round, own) = (weigh(Cue::Vector).0, weigh(Cue::Step(Floor::Stone, 0.6)).0);
    assert!(round > own + 6. && round < shot + 0.5, "the launcher is {round:.1} dB, a step {own:.1}, a rifle {shot:.1}");
    // The first camera says that it has noticed something (tips.rs), from as far as it can see.
    for far in [8.5, 11.5] {
        let chirp = weigh(Cue::Chirp(X * far)).0;
        assert!(chirp > rain + 6., "the warning of a camera {far} m away is only {:.1} dB above the rain", chirp - rain);
    }
    let hand = STROKES.map(Cue::Cut).into_iter().chain([Cue::Struck(false), Cue::Struck(true), Cue::Fist]);
    for cue in hand {
        let (loud, peak) = weigh(cue);
        assert!(loud < shot - 1. && peak < 0.9, "{cue:?} is {loud:.1} dB, a shot {shot:.1}");
        assert!(loud > rain + 5., "{cue:?} is lost in the rain");
    }
}
