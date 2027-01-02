//! Checks on the finished output. Nobody listens during a build, so these stand
//! in for ears: is each sound there, is it in range, and does anything click?
use super::dsp::{BLOCK, RATE};
use super::*;
use crate::cuts::Stroke;
use crate::{O, X, Y, Z};
use std::time::Instant;

/// Every surface.
const FLOORS: [Floor; 6] = [
    Floor::Stone,
    Floor::Metal,
    Floor::Duct,
    Floor::Carpet,
    Floor::Water,
    Floor::Glass,
];
/// Every kind of line.
const BARKS: [super::Bark; 26] = {
    use super::Bark::*;
    [
        Curious,
        Investigate,
        Spotted,
        Lost,
        Search,
        AllClear,
        BodyFound,
        Missing,
        PowerOut,
        Pain,
        Scream,
        Report,
        Left, Right, Stairs, Exit, Push, Hold, Go, Shifts, Alone, Room, Call, Here, Silent, Wake,
    ]
};

/// Every cue the game can send, with positions two metres to the right.
fn every_cue() -> Vec<Cue> {
    let p = X * 2.;
    let mut all = vec![
        Cue::Glitch,
        Cue::Power,
        Cue::Switch,
        Cue::Vector,
        Cue::Razor,
        Cue::Cut(Stroke::Down),
        Cue::Cut(Stroke::Back),
        Cue::Cut(Stroke::Over),
        Cue::Cut(Stroke::Up),
        Cue::Cut(Stroke::Thrust),
        Cue::Notch,
        Cue::Fist,
        Cue::Struck(false),
        Cue::Struck(true),
        Cue::Contact,
        Cue::Clang,
        Cue::Seize,
        Cue::Slam(X * 2., 0.8),
        Cue::Rift,
        Cue::Well(false),
        Cue::Well(true),
        Cue::Tackle,
        Cue::Lens,
        Cue::Optic(true),
        Cue::Optic(false),
        Cue::Zoom(4),
        Cue::Plunge,
        Cue::Draw,
        Cue::Dive,
        Cue::Slice,
        Cue::Rend,
        Cue::Muffle(false),
        Cue::Muffle(true),
        Cue::Slit,
        Cue::Wrench,
        Cue::Kick,
        Cue::Knees(p),
        Cue::Gear(p),
        Cue::Canopy(p),
        Cue::Boost,
        Cue::Rung,
        Cue::Haul,
        Cue::Heave,
        Cue::Flick,
        Cue::Arc(true),
        Cue::Arc(false),
        Cue::Slide,
        Cue::Skid(Floor::Stone),
        Cue::Skid(Floor::Water),
        Cue::Foothold(Floor::Metal),
        Cue::Foothold(Floor::Carpet),
        Cue::Wet(1.),
        Cue::Mantle,
        Cue::Parry,
        Cue::Hurt,
        Cue::Pickup,
        Cue::Objective,
        Cue::Denied,
        Cue::Guard(p),
        Cue::Lure(p),
        Cue::Hail(p, 0.8),
        Cue::Shard(p, 0.1),
        Cue::Shard(p, 0.9),
        Cue::Mesh(p, 0.5),
        Cue::Crunch(None, 0.6),
        Cue::Crunch(Some(p), 0.6),
        Cue::Blast(p),
        Cue::Spark(p),
        Cue::Splash(p),
        Cue::Spatter(p, 1.),
        Cue::Squeak(p),
        Cue::Patter(p),
        Cue::Howl(p),
        Cue::Glue(p),
        Cue::Unglue(p),
        Cue::Reel,
        Cue::Cast,
        Cue::Taut,
        Cue::Unhook(p),
        Cue::Brake,
        Cue::Chip(p, 0, false),
        Cue::Dial(p),
        Cue::Chip(p, 24, true),
        Cue::Chip(p, -17, true),
        Cue::Clatter(p, Stuff::Stone, 0.2),
        Cue::Clatter(p, Stuff::Metal, 1.),
        Cue::Scrape(p, Stuff::Metal),
        Cue::Scrape(p, Stuff::Soft),
        Cue::Latch,
        Cue::Snarl(p),
        Cue::Sniff(p),
        Cue::Body(p),
        Cue::Alarm(p),
    ];
    all.extend([Make::Toughened, Make::Plain, Make::Wired].map(|m| Cue::Glass(p, m, 0.)));
    for on in [true, false] {
        all.extend([
            Cue::Overclock(on),
            Cue::Blackout(on),
            Cue::Door(p, on),
            Cue::Lift(p, on),
            Cue::Breaker(p, on),
        ]);
    }
    for floor in FLOORS {
        all.extend([
            Cue::Step(floor, 0.6),
            Cue::Land(floor, 0.6),
            Cue::GuardStep(p, floor),
        ]);
    }
    all.extend([0., 0.5, 1.].map(|s| Cue::Crash(p, s)));
    all.extend([Load::Cargo, Load::Scrap, Load::Chandelier].map(|l| Cue::Wreck(p, l)));
    all.extend([Cue::Snap(p), Cue::Creak(p)]);
    all.extend(BARKS.map(|b| Cue::Bark(p, b)));
    all.extend(Stuff::ALL.iter().map(|s| Cue::Bite(p, *s)));
    all
}

/// A quiet spot: indoors without power, so there is almost no ambience.
fn still() -> Ambience {
    Ambience {
        indoors: 0.,
        underground: 1.,
        ..Default::default()
    }
}

/// Average power: the usual measure of how loud a stretch of sound is.
fn energy(samples: &[f32]) -> f32 {
    samples.iter().map(|x| x * x).sum::<f32>() / samples.len() as f32
}

/// Largest jump between neighbouring samples in one ear. A click is a jump far
/// bigger than any around it.
fn jump(samples: &[f32]) -> f32 {
    samples
        .windows(3)
        .map(|w| (w[2] - w[0]).abs())
        .fold(0., f32::max)
}

/// Mix this many seconds at full effects volume.
fn seconds(mixer: &mut Mixer, time: f32, music: f32, scene: &Ambience) -> Vec<f32> {
    let mut out = vec![0.; (time * RATE) as usize * 2];
    mixer.mix(&mut out, 1., music, scene);
    out
}

/// The ear is strict about blows: heard a little before they are seen, they seem to belong
/// to somebody else. So the swish is loudest while the edge crosses the picture, a hit
/// begins right then, and a shot caught on the blade rings at once.
#[test]
fn blows_are_heard_when_they_are_seen() {
    // Milliseconds until a recording is a third as loud as it gets, and until its loudest.
    let when = |cue: Cue, variant: usize| {
        let shot = cues::shots(cue)[0].unwrap();
        let clip = bank::bank().variants(shot.family)[variant];
        let place = voice::Placement { at: None, gain: 1., reach: 1., send: 0., muffle: 0. };
        let mut voice = voice::Voice::new(shot.family, clip, 1., shot.late, place, &Listener::default());
        // Blocks of five milliseconds.
        let size = (RATE / 200.) as usize;
        let loud: Vec<f32> = (0..60)
            .map(|_| {
                let (mut out, mut echo) = (vec![[0f32; 2]; size], vec![[0f32; 2]; size]);
                voice.mix(&mut out, &mut echo, &Listener::default(), 1.);
                (out.iter().map(|x| x[0] * x[0]).sum::<f32>() / size as f32).sqrt()
            })
            .collect();
        let most = loud.iter().fold(0f32, |a, b| a.max(*b));
        let at = |share: f32| loud.iter().position(|x| *x >= most * share).unwrap() as f32 * 5.;
        (at(0.35), at(1.))
    };
    let cross = crate::cuts::CROSS * 1000.;
    let [tough, plain, wired] = [Make::Toughened, Make::Plain, Make::Wired].map(|m| Cue::Glass(V(0., 1.6, -2.), m, crate::cuts::CROSS));
    let blows = [(Cue::Razor, 5), (Cue::Cut(Stroke::Over), 5), (Cue::Cut(Stroke::Down), 5), (Cue::Cut(Stroke::Thrust), 5), (Cue::Notch, 2), (Cue::Struck(false), 4), (Cue::Struck(true), 4), (Cue::Clang, 4), (Cue::Slice, 3), (tough, 4), (plain, 4), (wired, 3)];
    for (cue, count) in blows {
        for variant in 0..count {
            let (start, peak) = when(cue, variant);
            let right = match cue {
                Cue::Cut(_) => (cross - 20.0..cross + 8.).contains(&peak),
                // At the end of a fall the edge is there after a tenth of a second.
                Cue::Razor => (60.0..100.).contains(&peak),
                Cue::Struck(_) | Cue::Glass(..) => (cross - 8.0..cross + 16.).contains(&start),
                _ => start < 15.,
            };
            assert!(right, "{cue:?} {variant}: from {start} ms, loudest at {peak} ms");
        }
    }
}

/// A misspelt name in the cue table would only show up when that cue is played.
#[test]
fn every_cue_names_its_recordings() {
    for shot in every_cue().into_iter().flat_map(cues::shots).flatten() {
        let clips = bank::bank().variants(shot.family);
        assert!(
            shot.variant.is_none_or(|i| i < clips.len()),
            "{}",
            shot.family
        );
        for clip in clips {
            // Starting or ending away from zero is heard as a click. 32768 is full.
            let ends = [clip.data[0], clip.data[clip.data.len() - 1]];
            assert!(
                ends.iter().all(|x| x.unsigned_abs() < 650),
                "{}",
                shot.family
            );
        }
    }
    // These repeat so often that a single recording would sound like a machine.
    for family in [
        "glitch", "vector", "razor", "contact", "guard", "spark", "rift", "well_push", "well_pull",
        "tough", "hail", "pane", "shard", "shard_big", "wired", "mesh", "crunch",
        "tackle", "plunge", "draw", "boost", "rung", "step_duct", "step_duct_soft", "groan",
        "clang", "seize", "slam", "haul", "heave", "flick", "arc_on", "arc_off",
        "muffle", "slit", "wrench", "kick", "knees", "gear", "canopy",
    ] {
        assert!(bank::bank().variants(family).len() > 1, "{family}");
    }
}

/// A missing recording, a late start or a voice that never stops all fail here.
#[test]
fn every_cue_is_heard_promptly_and_ends() {
    for cue in every_cue() {
        let mut mixer = Mixer::default();
        let scene = still();
        seconds(&mut mixer, 0.2, 0., &scene);
        let quiet = energy(&seconds(&mut mixer, 0.2, 0., &scene));
        mixer.play(cue, &Listener::default(), 0.);
        // A tenth of a second is the longest a player should wait for feedback.
        let start = seconds(&mut mixer, 0.1, 0., &scene);
        assert!(
            energy(&start) > quiet * 2. + 1e-6,
            "{cue:?} is late or silent"
        );
        let rest = seconds(&mut mixer, 5., 0., &scene);
        assert!(!mixer.active(), "{cue:?} never ended");
        assert!(start
            .iter()
            .chain(&rest)
            .all(|x| x.is_finite() && x.abs() <= 1.));
    }
}

/// `Cue::at` must agree with the position each cue was built with.
#[test]
fn positions_match_cues() {
    for cue in every_cue() {
        assert!(cue.at().is_none_or(|p| p == X * 2.));
    }
    assert_eq!(Cue::Step(Floor::Metal, 1.).at(), None);
    assert_eq!(Cue::Bark(Z, super::Bark::Lost).at(), Some(Z));
}

/// Left and right swap when the player turns round, and walls remove energy.
#[test]
fn stereo_follows_the_head_and_walls_muffle() {
    let play = |yaw: f32, at: V, muffle: f32| {
        let mut mixer = Mixer::default();
        let mut scene = still();
        scene.yaw = yaw;
        seconds(&mut mixer, 0.1, 0., &scene);
        mixer.play(Cue::Guard(at), &Listener { ear: O, yaw }, muffle);
        let out = seconds(&mut mixer, 0.5, 0., &scene);
        let ear = |i: usize| energy(&out.iter().skip(i).step_by(2).copied().collect::<Vec<_>>());
        (ear(0), ear(1))
    };
    let (left, right) = play(0., X * 5., 0.);
    assert!(right > left * 2.);
    let (left, right) = play(std::f32::consts::PI, X * 5., 0.);
    assert!(left > right * 2.);
    let clear = play(0., X * 5., 0.);
    let behind_wall = play(0., X * 5., 1.);
    assert!(behind_wall.1 < clear.1 * 0.2);
    let far = play(0., X * 40., 0.);
    assert!(far.1 < clear.1 * 0.3);
}

/// A line already being spoken follows the head, not just its first moment.
#[test]
fn a_moving_listener_moves_the_sound() {
    let mut mixer = Mixer::default();
    let mut scene = still();
    mixer.play(
        Cue::Bark(X * 4., super::Bark::Search),
        &Listener::default(),
        0.,
    );
    seconds(&mut mixer, 0.4, 0., &scene);
    // Turn around while the guard is still talking.
    scene.yaw = std::f32::consts::PI;
    seconds(&mut mixer, 0.2, 0., &scene);
    let out = seconds(&mut mixer, 0.4, 0., &scene);
    let ear = |i: usize| energy(&out.iter().skip(i).step_by(2).copied().collect::<Vec<_>>());
    assert!(ear(0) > ear(1) * 1.5);
}

/// Every setting jumps at once and the waveform must stay smooth.
#[test]
fn sudden_changes_do_not_click() {
    // Glitch can move the player from a rooftop to a basement between frames.
    let hum = |gain| vec![(X * 2., Hum::Fan, gain, 0.), (Z * 3., Hum::Neon, gain, 0.4)];
    let calm = Ambience {
        height: 40.,
        power: 1.,
        hums: hum(0.),
        ..Default::default()
    };
    let changes: Vec<Ambience> = vec![
        Ambience {
            indoors: 1.,
            room: 1.,
            ..calm.clone()
        },
        Ambience {
            underground: 1.,
            room: 0.8,
            height: -6.,
            ..calm.clone()
        },
        Ambience {
            cloaked: true,
            ..calm.clone()
        },
        Ambience {
            slow: true,
            ..calm.clone()
        },
        Ambience {
            paused: true,
            ..calm.clone()
        },
        Ambience {
            hums: hum(1.),
            yaw: 3.,
            ..calm.clone()
        },
        Ambience {
            tension: 1.,
            indoors: 1.,
            power: 0.,
            ..calm.clone()
        },
        Ambience { arc: Some((1., Z * -5., 0.)), ..calm.clone() },
        Ambience { rush: 1., ..calm.clone() },
    ];
    for (i, next) in changes.iter().enumerate() {
        let mut mixer = Mixer::default();
        // Compare the instant of change with both steady states around it.
        let before = jump(&seconds(&mut mixer, 1., 1., &calm));
        let during = jump(&seconds(&mut mixer, 0.05, 1., next));
        seconds(&mut mixer, 1., 1., next);
        let after = jump(&seconds(&mut mixer, 1., 1., next));
        assert!(
            during <= before.max(after) * 1.35 + 0.004,
            "change {i}: {during} against {before} and {after}"
        );
    }
    // The volume sliders as well.
    let mut mixer = Mixer::default();
    let steady = jump(&seconds(&mut mixer, 1., 0., &calm));
    let mut out = vec![0.; 4000];
    mixer.mix(&mut out, 0., 0., &calm);
    assert!(jump(&out) <= steady * 1.35 + 0.004);
}

/// Far too many sounds together must neither overflow nor go beyond full scale.
#[test]
fn a_crowd_of_sounds_stays_in_range() {
    let mut mixer = Mixer::default();
    let scene = Ambience {
        tension: 1.,
        ..Default::default()
    };
    for _ in 0..4 {
        for cue in every_cue() {
            mixer.play(cue, &Listener::default(), 0.);
        }
        assert!(mixer.voice_count() <= 48);
        let out = seconds(&mut mixer, 0.3, 1., &scene);
        assert!(out.iter().all(|x| x.is_finite() && x.abs() <= 1.));
    }
}

/// A few seconds of rain played round and round have a rhythm that nobody can unhear.
#[test]
fn the_rain_has_no_rhythm() {
    let street = Ambience { height: 2., power: 1., ..Default::default() };
    let out = seconds(&mut Mixer::default(), 60., 0., &street);
    for ear in 0..2 {
        // How much treble there is, fifty times a second, less the slow swell of the wind.
        let treble = |c: &[f32]| -> f32 {
            let steps = c.chunks_exact(2).zip(c.chunks_exact(2).skip(1)).map(|(a, b)| b[ear] - a[ear]);
            steps.map(|d| d * d).sum::<f32>().sqrt()
        };
        let all: Vec<f32> = out.chunks_exact(2 * 882).skip(50).map(treble).collect();
        let lone: Vec<f32> = all.windows(51).map(|w| w[25] - w.iter().sum::<f32>() / 51.).collect();
        let alike = |lag: usize| -> f32 {
            let sum: f32 = lone.iter().zip(&lone[lag..]).map(|(a, b)| a * b).sum();
            sum / lone[lag..].iter().map(|x| x * x).sum::<f32>()
        };
        // It used to be the same to 95 percent every six to seven seconds.
        let (most, lag) = (100..1000).map(|l| (alike(l), l)).fold((0., 0), |a, b| if b.0 > a.0 { b } else { a });
        assert!(most < 0.4, "ear {ear}: {most} after {} s", lag as f32 / 50.);
    }
}

/// Between leaving and arriving nothing is heard, and arriving ends that at once.
/// Without an arrival the world comes back by itself.
#[test]
fn a_glitch_tears_a_hole_into_the_sound() {
    let scene = still();
    for arrives in [true, false] {
        let mut mixer = Mixer::default();
        mixer.play(Cue::Alarm(X * 2.), &Listener::default(), 0.);
        seconds(&mut mixer, 0.3, 0., &scene);
        mixer.play(Cue::Glitch, &Listener::default(), 0.);
        let tearing = energy(&seconds(&mut mixer, 0.14, 0., &scene));
        seconds(&mut mixer, 0.02, 0., &scene);
        let hole = energy(&seconds(&mut mixer, 0.02, 0., &scene));
        if arrives {
            mixer.play(Cue::Rift, &Listener::default(), 0.);
        } else {
            seconds(&mut mixer, 0.05, 0., &scene);
        }
        let back = energy(&seconds(&mut mixer, 0.05, 0., &scene));
        assert!(hole < tearing * 0.01, "{hole} {tearing}");
        assert!(back > hole * 50., "{back} {hole}");
    }
}

/// Steps in a duct boom, softly when creeping, and never without an answer.
#[test]
fn ducts_sound_like_ducts() {
    let family = |loud| cues::shots(Cue::Step(Floor::Duct, loud))[0].map(|s| s.family);
    assert_eq!(family(0.53), Some("step_duct"));
    assert_eq!(family(0.14), Some("step_duct_soft"));
}

/// The arc buzzes for as long as it burns, more to the left, and louder the stronger
/// it is. It buzzes at the pace of alternating current.
#[test]
fn the_arc_is_heard_while_it_burns() {
    let mut mixer = Mixer::default();
    let quiet = energy(&seconds(&mut mixer, 1., 0., &still()));
    let arc = |on| Ambience { arc: Some((on, Z * -6., 0.)), ..still() };
    let weak = energy(&seconds(&mut mixer, 1., 0., &arc(0.3)));
    let out = seconds(&mut mixer, 1., 0., &arc(1.));
    let strong = energy(&out);
    assert!(weak > quiet * 2. && strong > weak * 3., "{quiet} {weak} {strong}");
    let ear = |i: usize| energy(&out.iter().skip(i).step_by(2).copied().collect::<Vec<_>>());
    assert!(ear(0) > ear(1) * 1.2);
    // Fast changes in loudness, compared with those half a strike apart.
    let loud: Vec<f32> = out.chunks(2 * 44).map(energy).map(f32::sqrt).collect();
    let mean = loud.iter().sum::<f32>() / loud.len() as f32;
    let alike = |gap: usize| {
        loud.iter().zip(&loud[gap..]).map(|(a, b)| (a - mean) * (b - mean)).sum::<f32>()
    };
    assert!(alike(10) > alike(5) + 0.05 * alike(0), "{} {} {}", alike(0), alike(5), alike(10));
    seconds(&mut mixer, 0.2, 0., &still());
    let after = energy(&seconds(&mut mixer, 1., 0., &still()));
    assert!(after < quiet * 3., "{after} {quiet}");
}

/// Wind comes with speed and leaves with it.
#[test]
fn falling_roars_and_landing_ends_it() {
    let mut mixer = Mixer::default();
    let quiet = energy(&seconds(&mut mixer, 1., 0., &still()));
    let fall = |rush| Ambience { rush, ..still() };
    let slow = energy(&seconds(&mut mixer, 1., 0., &fall(0.3)));
    let fast = energy(&seconds(&mut mixer, 1., 0., &fall(1.)));
    assert!(slow > quiet * 1.5 && fast > slow * 6., "{quiet} {slow} {fast}");
    seconds(&mut mixer, 0.3, 0., &still());
    assert!(energy(&seconds(&mut mixer, 1., 0., &still())) < quiet * 3.);
}

/// Danger must be louder than calm, or the score isn't doing its job.
#[test]
fn tension_adds_energy() {
    let level = |tension: f32| {
        let mut mixer = Mixer::default();
        let scene = Ambience { tension, ..still() };
        seconds(&mut mixer, 5., 1., &scene);
        energy(&seconds(&mut mixer, 10., 1., &scene))
    };
    let (calm, search, combat) = (level(0.), level(0.5), level(1.));
    assert!(calm > 1e-6);
    assert!(search > calm * 1.2, "{calm} {search}");
    assert!(combat > search * 1.5, "{search} {combat}");
}

/// And it must not grow quieter on the way there: between two pieces there was once a hole, in
/// which a suspicious guard made the music softer than no guard at all.
#[test]
fn the_music_never_sinks_while_danger_grows() {
    let mut loudest = 0f32;
    for step in 0..=20 {
        let tension = step as f32 / 20.;
        let mut mixer = Mixer::default();
        // Into the part of the calm piece that has its bass.
        seconds(&mut mixer, 55., 1., &still());
        let scene = Ambience { tension, ..still() };
        seconds(&mut mixer, 4., 1., &scene);
        let now = energy(&seconds(&mut mixer, 10., 1., &scene));
        assert!(now > loudest * 0.7, "at {tension}: {now} after {loudest}");
        loudest = loudest.max(now);
    }
}

/// Milliseconds this thread has really been working. A clock on the wall also counts the time
/// in which other programs had their turn, and on a busy machine that is most of it.
fn worked() -> f32 {
    thread_local!(static BEGIN: Instant = Instant::now());
    let told = std::fs::read_to_string("/proc/thread-self/schedstat").ok();
    let nanos = told.and_then(|t| t.split(' ').next()?.parse::<u64>().ok());
    BEGIN.with(|b| nanos.map_or(b.elapsed().as_secs_f64() * 1000., |n| n as f64 / 1e6)) as f32
}

/// The budget is 10 ms of work per second of sound in ordinary play. The worst
/// case, with everything at its limit, may take 25 ms, or 2.5% of one core.
#[test]
fn mixing_is_far_faster_than_playback() {
    let mut mixer = Mixer::default();
    // Calm, on the street, beside one fan.
    let quiet = Ambience {
        height: 5.,
        power: 1.,
        hums: vec![(X * 3., Hum::Fan, 1., 0.)],
        ..Default::default()
    };
    // Every layer and every kind of machine at once.
    let kinds = [
        Hum::Fan,
        Hum::Transformer,
        Hum::Servers,
        Hum::Neon,
        Hum::Water,
        Hum::Alarm,
    ];
    let scene = Ambience {
        indoors: 0.5,
        underground: 0.3,
        height: 30.,
        room: 0.7,
        tension: 1.,
        cloaked: true,
        slow: true,
        arc: Some((1., X * 5., 0.4)),
        rush: 1.,
        power: 1.,
        hums: kinds.map(|k| (X * 3., k, 1., 0.3)).to_vec(),
        ..Default::default()
    };
    seconds(&mut mixer, 1., 1., &scene);

    // Best of several runs, since other programs can only make it look slower.
    // On a busy machine it takes more of them to find a quiet moment. The limits
    // stay the same: too slow a mixer never gets below them.
    let mut time = |fight: bool| {
        let (mut best, limit) = (f32::MAX, if fight { 25. } else { 10. });
        for n in 0..150 {
            if n >= 5 {
                if best < limit {
                    break;
                }
                // Let the other tests finish first.
                std::thread::sleep(std::time::Duration::from_millis(80));
            }
            for i in 0..if fight { 12 } else { 2 } {
                // Blasts are the longest effects, so repeats pile up to the
                // voice limit. That is far busier than any real fight.
                let cue = if fight {
                    Cue::Blast(X * i as f32)
                } else {
                    Cue::Step(Floor::Stone, 1.)
                };
                mixer.play(cue, &Listener::default(), 0.2);
            }
            let start = worked();
            seconds(&mut mixer, 1., 1., if fight { &scene } else { &quiet });
            best = best.min(worked() - start);
        }
        best
    };
    let (ordinary, extreme) = (time(false), time(true));
    println!("one second of sound takes {ordinary:.2} ms, at the very worst {extreme:.2} ms");
    // Unoptimised builds are many times slower and aren't what ships.
    if !cfg!(debug_assertions) {
        assert!(ordinary < 10., "{ordinary} ms per second of audio");
        assert!(extreme < 25., "{extreme} ms per second of audio");
    }
}

/// Hearing the same take twice in a row gives the trick away.
#[test]
fn repeated_sounds_change_variant() {
    // Two takes in a row should never match sample for sample.
    let mut mixer = Mixer::default();
    let scene = still();
    let mut last = Vec::new();
    for _ in 0..6 {
        mixer.play(Cue::Step(Floor::Stone, 1.), &Listener::default(), 0.);
        let take = seconds(&mut mixer, 0.6, 0., &scene);
        assert_ne!(take, last);
        last = take;
    }
}

/// Write a one-minute tour of the audio for listening. Run with
/// `NULL_DEMO=demo.wav cargo test --release demo_tour -- --ignored`.
#[test]
#[ignore]
fn demo_tour() {
    use super::Bark;
    let path = std::env::var("NULL_DEMO").expect("set NULL_DEMO to the output file");
    let mut mixer = Mixer::default();
    let mut scene = Ambience {
        power: 1.,
        ..Default::default()
    };
    // (second, cue) for one-shots.
    let guard = V(6., 0., -8.);
    let mut script: Vec<(f32, Cue)> = vec![
        (12.5, Cue::Door(V(1., 1., -2.), true)),
        (14.5, Cue::Door(V(0., 1., 2.), false)),
        (17., Cue::Bark(guard, Bark::Report)),
        (21., Cue::Lure(V(-6., 0., -4.))),
        (22., Cue::Bark(guard, Bark::Curious)),
        (25., Cue::Bark(guard, Bark::Investigate)),
        (28., Cue::Breaker(V(-3., 1., 0.), false)),
        (29.5, Cue::Bark(guard, Bark::PowerOut)),
        (33., Cue::Bark(V(-9., 0., -3.), Bark::Search)),
        (36., Cue::Bark(V(3., 0., -4.), Bark::Spotted)),
        (37., Cue::Guard(V(3., 1., -4.))),
        (38.2, Cue::Vector),
        (38.4, Cue::Glass(V(4., 1., -5.), Make::Toughened, 0.)),
        (39.5, Cue::Guard(V(-5., 1., -6.))),
        (40.2, Cue::Hurt),
        (41., Cue::Overclock(true)),
        (42., Cue::Razor),
        (42.1, Cue::Contact),
        (42.4, Cue::Body(V(1., 0., -1.))),
        (43., Cue::Bark(V(-5., 0., -6.), Bark::BodyFound)),
        (45., Cue::Overclock(false)),
        (46., Cue::Blast(V(-8., 0., -10.))),
        (46.6, Cue::Bark(V(8., 0., 4.), Bark::Scream)),
        (48., Cue::Glitch),
        (50., Cue::Blackout(true)),
        (54., Cue::Blackout(false)),
        (55., Cue::Bark(V(-12., -6., -3.), Bark::Lost)),
        (58., Cue::Objective),
    ];
    for i in 0..44 {
        let floor = if (12.6..48.).contains(&(i as f32 * 1.1)) {
            Floor::Carpet
        } else {
            Floor::Stone
        };
        script.push((i as f32 * 0.55 + 1., Cue::Step(floor, 0.35)));
        script.push((
            i as f32 * 0.6 + 15.,
            Cue::GuardStep(guard + X * (i as f32 * -0.2), Floor::Metal),
        ));
    }
    script.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut script = script.into_iter().peekable();
    let mut out = Vec::new();
    let total = 62.;
    while (out.len() / 2) as f32 / RATE < total {
        let t = (out.len() / 2) as f32 / RATE;
        let inside = (12.8..48.).contains(&t);
        scene.indoors = inside as u8 as f32;
        scene.room = if inside { 0.55 } else { 0. };
        scene.height = if t >= 48. { 45. } else { 2. };
        scene.power = if t < 28. { 1. } else { 0. };
        scene.tension = match t {
            t if t < 22. => 0.,
            t if t < 28. => 0.25,
            t if t < 36. => 0.5,
            t if t < 50. => 1.,
            t if t < 56. => 0.5,
            _ => 0.,
        };
        scene.slow = (41.0..45.).contains(&t);
        scene.cloaked = (50.0..54.).contains(&t);
        scene.hums = if inside && scene.power > 0. {
            vec![
                (V(-2., 2., 0.), Hum::Servers, 0.5, 0.),
                (V(5., 2., -5.), Hum::Transformer, 0.5, 0.3),
            ]
        } else if t < 12.8 {
            vec![
                (V(3., 2., -3.), Hum::Neon, 0.5, 0.),
                (V(-5., 2., -6.), Hum::Fan, 0.7, 0.),
            ]
        } else {
            Vec::new()
        };
        while let Some((_, cue)) = script.next_if(|(at, _)| *at <= t) {
            mixer.play(cue, &Listener::default(), 0.);
        }
        let mut block = [0.; BLOCK * 2];
        mixer.mix(&mut block, 0.8, 0.8, &scene);
        out.extend(block);
    }
    write_wav(&path, &out);
}

/// The moves of the third round one after the other, each at the times the game
/// uses. `NULL_DEMO=moves.wav cargo test --release demo_moves -- --ignored`.
#[test]
#[ignore]
fn demo_moves() {
    let path = std::env::var("NULL_DEMO").expect("set NULL_DEMO to the output file");
    let mut mixer = Mixer::default();
    let scene = Ambience { power: 1., indoors: 1., room: 0.4, ..Default::default() };
    let mut script = Vec::new();
    for i in 0..6 {
        let t = 1. + i as f32;
        script.extend([(t, Cue::Glitch), (t + 0.18, Cue::Rift)]);
    }
    for (i, pull) in [false, true, false, true].into_iter().enumerate() {
        script.push((7.5 + 2. * i as f32, Cue::Well(pull)));
    }
    // A drop assassination, twice. The later times are those of finisher.rs.
    for t in [16., 19.] {
        script.extend([
            (t - 0.5, Cue::Dive),
            (t, Cue::Slice),
            (t + 0.25, Cue::Slam(X, 0.4)),
            (t + 0.25, Cue::Land(Floor::Stone, 0.5)),
            (t + 0.35, Cue::Spatter(X, 1.)),
            (t + 0.4, Cue::Rend),
        ]);
    }
    script.extend([22., 23., 24.].map(|t| (t, Cue::Boost)));
    script.extend((0..10).map(|i| (25. + 0.35 * i as f32, Cue::Rung)));
    script.extend((0..14).map(|i| (29. + 0.5 * i as f32, Cue::Step(Floor::Duct, 0.53))));
    script.extend((0..14).map(|i| (36.5 + 0.7 * i as f32, Cue::Step(Floor::Duct, 0.14))));
    script.extend([46.5, 47.5].map(|t| (t, Cue::Lens)));
    let mut script = script.into_iter().peekable();
    let mut out = Vec::new();
    while (out.len() / 2) as f32 / RATE < 49. {
        let t = (out.len() / 2) as f32 / RATE;
        while let Some((_, cue)) = script.next_if(|(at, _)| *at <= t) {
            mixer.play(cue, &Listener::default(), 0.);
        }
        let mut block = [0.; BLOCK * 2];
        mixer.mix(&mut block, 0.8, 0., &scene);
        out.extend(block);
    }
    write_wav(&path, &out);
}

/// A drop kill as the game plays it, mixed with everything that is heard around it. All of
/// it leads up to one instant: before the blow only air, after it nothing that comes near.
/// `NULL_DEMO=drop.wav dev/test -v slice` also writes it into a file.
#[test]
fn nothing_in_a_drop_kill_comes_near_the_slice() {
    let mut out = Vec::new();
    for up in [4.5, 9.] {
        let mut g = crate::finisher::tests::above(up);
        g.guards.truncate(1);
        g.attack(true);
        let mut mixer = Mixer::default();
        let (mut blow, mut heard) = (0., Vec::new());
        // The volume is up before it begins.
        seconds(&mut mixer, 1., 0., &still());
        for step in 0..300 {
            let t = step as f32 / 120.;
            g.tick(1. / 120., &[0; 512]);
            for cue in std::mem::take(&mut g.sounds) {
                if cue == Cue::Slice {
                    blow = t;
                }
                mixer.play(cue, &Listener { ear: g.eye(), yaw: g.yaw }, 0.);
            }
            let scene = Ambience { rush: g.ambience(false).rush, ear: g.eye(), yaw: g.yaw, ..still() };
            heard.extend(seconds(&mut mixer, 1. / 120., 0., &scene));
        }
        // How loud it is around some moment, in decibels.
        let loud = |t: f32, long: f32| {
            let at = |t: f32| ((t * RATE) as usize * 2).min(heard.len());
            10. * energy(&heard[at(t)..at(t + long)]).log10()
        };
        assert!(blow > 0.2, "there was no blow");
        let slice = loud(blow, 0.12);
        let air = loud(blow - 0.10, 0.09);
        let after = (2..12).map(|k| loud(blow + k as f32 * 0.1, 0.12)).fold(-99., f32::max);
        println!("from {up} m: blow at {blow:.2} s, slice {slice:.1} dB, the air before it {air:.1}, loudest later {after:.1}");
        println!("every 0.05 s: {}", (0..40).map(|k| format!("{:.0} ", loud(k as f32 * 0.05, 0.05))).collect::<String>());
        assert!(slice > air + 6. && slice > after + 4., "{up} m: {slice} dB, air {air}, later {after}");
        assert!(air > slice - 14., "{up} m: nobody hears the fall");
        out.extend(heard);
    }
    if let Ok(path) = std::env::var("NULL_DEMO") {
        write_wav(&path, &out);
    }
}

/// The six assassinations and an ordinary cut as the game plays them, mixed with everything
/// that is heard around them.
/// `NULL_DEMO=slay.wav dev/test -v loudest_of_an` also writes them into a file, two seconds each.
#[test]
fn the_blade_is_the_loudest_of_an_assassination() {
    use crate::assassin::tests::{behind, taken, ALL};
    let mut out = Vec::new();
    for way in ALL.into_iter().map(Some).chain([None]) {
        let mut g = way.map_or_else(|| behind(1.6), taken);
        // The litter of the street, which has no floor here.
        g.bits.clear();
        if way.is_none() {
            g.guards[0].alert = 1.;
            g.attack(true);
        }
        let mut mixer = Mixer::default();
        let (mut heard, mut said) = (Vec::new(), Vec::new());
        seconds(&mut mixer, 1., 0., &still());
        for step in 0..240 {
            g.tick(1. / 120., &[0; 512]);
            for cue in std::mem::take(&mut g.sounds) {
                said.push(format!("{:.2} {cue:?}", step as f32 / 120.).split('(').next().unwrap().to_string());
                mixer.play(cue, &Listener { ear: g.eye(), yaw: g.yaw }, 0.);
            }
            let scene = Ambience { ear: g.eye(), yaw: g.yaw, ..still() };
            heard.extend(seconds(&mut mixer, 1. / 120., 0., &scene));
        }
        let loud = |t: f32, long: f32| {
            let at = |t: f32| ((t * RATE) as usize * 2).min(heard.len());
            10. * energy(&heard[at(t)..at(t + long)]).log10()
        };
        println!("{way:?}: all {:.1} dB   {}", loud(0., 1.5), said.join(", "));
        println!("   every 0.05 s: {}", (0..40).map(|k| format!("{:.0} ", loud(k as f32 * 0.05, 0.05))).collect::<String>());
        if let Some(way) = way {
            // The loudest tenth of a second belongs to the blade: from when it goes in until it
            // is out. Neither the boot nor the fall comes near.
            let b = taken(way).assassin.now.unwrap().beats();
            let most = |from: f32, to: f32| (0..60).map(|k| k as f32 * 0.025).filter(|t| (from..to).contains(t)).map(|t| loud(t, 0.10)).fold(-99., f32::max);
            let (hands, blade, fall) = (most(0., b.into - 0.10), most(b.into - 0.02, b.out + 0.05), most(b.out + 0.15, 1.5));
            println!("   hands {hands:.1} dB, blade {blade:.1}, fall {fall:.1}");
            assert!(blade > hands + 1.5 && blade > fall + 1.5, "{way:?}: hands {hands}, blade {blade}, fall {fall}");
        }
        out.extend(heard);
    }
    if let Ok(path) = std::env::var("NULL_DEMO") {
        write_wav(&path, &out);
    }
}

/// One cue every two seconds in a silent place, to weigh sounds against each other,
/// and then four minutes on a street at night.
/// `NULL_DEMO=weigh.wav cargo test --release demo_weigh -- --ignored`.
#[test]
#[ignore]
fn demo_weigh() {
    let path = std::env::var("NULL_DEMO").expect("set NULL_DEMO to the output file");
    let mut mixer;
    let mut out = Vec::new();
    let mut table = String::new();
    for (n, cue) in [
        Cue::Razor, Cue::Razor, Cue::Razor, Cue::Contact, Cue::Contact, Cue::Vector, Cue::Vector, Cue::Vector, Cue::Clang, Cue::Seize,
        Cue::Haul, Cue::Haul, Cue::Heave, Cue::Heave, Cue::Flick, Cue::Flick, Cue::Arc(true), Cue::Arc(false),
        Cue::Mantle, Cue::Parry, Cue::Step(Floor::Stone, 0.6), Cue::Body(X * 4.), Cue::Crash(X * 4., 0.4), Cue::Slam(X * 4., 0.4), Cue::Slam(X * 4., 1.),
        Cue::Guard(X * 6.), Cue::Objective, Cue::Land(Floor::Stone, 0.6),
        Cue::Cast, Cue::Cast, Cue::Bite(X * 3., Stuff::Metal), Cue::Bite(X * 3., Stuff::Stone), Cue::Bite(X * 3., Stuff::Wood), Cue::Bite(X * 3., Stuff::Soft),
        Cue::Bite(X * 15., Stuff::Stone), Cue::Taut, Cue::Unhook(X * 3.), Cue::Latch, Cue::Reel, Cue::Optic(true), Cue::Optic(false), Cue::Zoom(3), Cue::Zoom(7), Cue::Lens,
    ]
    .into_iter()
    .enumerate()
    {
        table += &format!("{:.3} {cue:?}\n", (out.len() / 2) as f32 / RATE);
        // A new mixer each time, before any train comes by. It needs a moment until its
        // volume is up, and a few rounds until it picks another variant.
        mixer = Mixer::default();
        for _ in 0..n % 4 {
            mixer.play(cue, &Listener::default(), 0.);
        }
        seconds(&mut mixer, 2., 0., &still());
        mixer.play(cue, &Listener::default(), 0.);
        out.extend(seconds(&mut mixer, 2., 0., &still()));
    }
    for (name, scene) in [
        ("arc 1.0", Ambience { arc: Some((1., Z * -5., 0.)), ..still() }),
        ("arc 0.5", Ambience { arc: Some((0.5, Z * -5., 0.)), ..still() }),
        ("rush 0.3", Ambience { rush: 0.3, ..still() }),
        ("rush 0.7", Ambience { rush: 0.7, ..still() }),
        ("rush 1.0", Ambience { rush: 1., ..still() }),
        ("sprint wind", Ambience { rush: 0.2, ..still() }),
        ("skid wet", Ambience { skid: Some((Floor::Water, 1.)), ..still() }),
        ("skid stone", Ambience { skid: Some((Floor::Stone, 1.)), ..still() }),
        ("skid metal", Ambience { skid: Some((Floor::Metal, 1.)), ..still() }),
        ("skid carpet", Ambience { skid: Some((Floor::Carpet, 1.)), ..still() }),
    ] {
        table += &format!("{:.3} {name}\n", (out.len() / 2) as f32 / RATE);
        out.extend(seconds(&mut Mixer::default(), 2., 0., &scene));
    }
    table += &format!("{:.3} street\n", (out.len() / 2) as f32 / RATE);
    let street = Ambience { height: 2., power: 1., ..Default::default() };
    out.extend(seconds(&mut Mixer::default(), 240., 0., &street));
    write_wav(&path, &out);
    std::fs::write(path + ".txt", table).unwrap();
}

/// Everything that passes far away, one after the other: first with the rain and the
/// traffic of the street, then the same by itself, then the street alone, then heard
/// from a room. `NULL_DEMO=far.wav cargo test --release demo_far -- --ignored`.
#[test]
#[ignore]
fn demo_far() {
    let path = std::env::var("NULL_DEMO").expect("set NULL_DEMO to the output file");
    let street = Ambience { height: 2., power: 1., ..Default::default() };
    let room = Ambience { indoors: 1., room: 0.3, ..Default::default() };
    let (mut out, mut table) = (Vec::new(), String::new());
    for n in 0..10 {
        for (name, scene, alone, far) in [
            ("street", &street, false, true),
            ("alone", &street, true, true),
            ("nothing", &street, false, false),
            ("room", &room, true, true),
            ("house", &room, false, false),
        ] {
            table += &format!("{:.3} {n} {name}\n", (out.len() / 2) as f32 / RATE);
            let mut mixer = Mixer::default();
            seconds(&mut mixer, 1., 0., scene);
            let mut passing = super::far::Far::default();
            passing.start(n, 0.);
            // Shorter than the wait for the first one of the mixer's own.
            for _ in 0..(22. * RATE) as usize / BLOCK {
                let mut block = [[0f32; 2]; BLOCK];
                let mut rest = [[0f32; 2]; BLOCK];
                if far {
                    passing.mix(&mut block, &mut rest, scene, 1.);
                }
                let mut bed = [0f32; BLOCK * 2];
                if !alone {
                    mixer.mix(&mut bed, 1., 0., scene);
                }
                out.extend(block.iter().flatten().zip(bed).map(|(a, b)| a + b));
            }
        }
    }
    write_wav(&path, &out);
    std::fs::write(path + ".txt", table).unwrap();
}

/// Breaking glass where it stands, through the ears of whoever breaks it: each kind with
/// everything that falls afterwards, and then a walk over it. The table next to the file
/// says what was played when. `NULL_DEMO=glass.wav cargo test --release demo_glass -- --ignored`.
#[test]
#[ignore]
fn demo_glass() {
    let path = std::env::var("NULL_DEMO").expect("set NULL_DEMO to the output file");
    let (mut out, mut table) = (Vec::new(), String::new());
    for (name, feet, pane, way) in [
        ("toughened, lobby", V(13., 0.3, -31.6), V(13., 2., -34.), Z * -4.5),
        ("toughened, from inside", V(13., 0.3, -36.4), V(13., 2., -34.), Z * 4.5),
        ("toughened, 12 m away", V(13., 0., -22.), V(13., 2., -34.), Z * -9.),
        ("plain, shop window", V(10.2, 0., 5.2), V(10.2, 1.4, 2.88), Z * -4.5),
        ("plain, 12 m away", V(4., 0., 13.), V(10.2, 1.4, 2.88), Z * -9.),
        ("wired, pump works", V(-11.4, 4.1, -2.2), V(-11.4, 5.6, -4.15), Z * -9.),
    ] {
        let mut g = crate::Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.clear();
        g.b.p = feet;
        let to = pane - g.eye();
        (g.yaw, g.pitch) = (to.0.atan2(-to.2), 0.);
        let mut mixer = Mixer::default();
        let mut keys = [0u8; 512];
        for step in 0..120 * 9 {
            if step == 180 {
                let far = |i: &usize| (g.w[*i].p - pane).len();
                let glass = (0..g.w.len()).filter(|&i| g.w[i].kind == crate::Kind::Glass);
                let i = glass.min_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
                table += &format!("{:.3} {name}\n", (out.len() / 2) as f32 / RATE);
                g.shatter(i, crate::shards::Blow::new(pane, way, 0.3));
            }
            if step == 780 {
                // Everything lies still. W, along the foot of the window.
                let fall = g.falls()[0].1.clone();
                g.b.p = fall.foot + Y * 0.1 - X * 1.2;
                (g.yaw, keys[26]) = (1.5708, 1);
            }
            g.tick(1. / 120., &keys);
            let scene = g.ambience(false);
            let ears = Listener { ear: g.eye(), yaw: g.yaw };
            for cue in std::mem::take(&mut g.sounds) {
                // Somebody on the radio would talk right through it.
                if matches!(cue, Cue::Say(..)) {
                    continue;
                }
                table += &format!("{:.3} {cue:?}\n", (out.len() / 2) as f32 / RATE);
                mixer.play(cue, &ears, cue.at().map_or(0., |p| g.muffle(g.eye(), p)));
            }
            out.extend(seconds(&mut mixer, 1. / 120., 0., &scene));
        }
    }
    write_wav(&path, &out);
    std::fs::write(path + ".txt", table).unwrap();
}

/// Save what the mixer made.
pub(super) fn write_wav(path: &str, out: &[f32]) {
    // A minimal WAV header, then 16-bit stereo.
    let bytes: Vec<u8> = out
        .iter()
        .flat_map(|x| ((x * 32767.) as i16).to_le_bytes())
        .collect();
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + bytes.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    wav.extend(44100u32.to_le_bytes());
    wav.extend(176400u32.to_le_bytes());
    wav.extend(b"\x04\0\x10\0data");
    wav.extend((bytes.len() as u32).to_le_bytes());
    wav.extend(bytes);
    std::fs::write(path, wav).unwrap();
}

/// The music alone, for ears and for measuring. Every piece is held until it has begun again at
/// least once, so that all four joins are in the file: calm until 170 s (its join at 151.6 s),
/// noticed until 195 s (180 s), searching until 245 s (240 s), combat until 305 s (300 s), and
/// calm once more. `NULL_DEMO=score.wav cargo test --release demo_score -- --ignored`.
#[test]
#[ignore]
fn demo_score() {
    let path = std::env::var("NULL_DEMO").expect("set NULL_DEMO to the output file");
    let mut mixer = Mixer::default();
    let mut out = Vec::new();
    for (tension, time) in [(0., 170.), (0.25, 25.), (0.5, 50.), (1., 60.), (0., 20.)] {
        let scene = Ambience { tension, ..Default::default() };
        let mut part = vec![0.; (time * RATE) as usize * 2];
        mixer.mix(&mut part, 0., 1., &scene);
        out.extend(part);
    }
    write_wav(&path, &out);
}

/// The music at every twentieth of tension, 30 s each, to measure whether it grows louder all the
/// way from calm to combat. `NULL_DEMO=walk.wav cargo test --release demo_walk -- --ignored`.
#[test]
#[ignore]
fn demo_walk() {
    let path = std::env::var("NULL_DEMO").expect("set NULL_DEMO to the output file");
    let mut out = Vec::new();
    for step in 0..=20 {
        // Each from the same place in the pieces, so that only the tension differs.
        let mut mixer = Mixer::default();
        let scene = Ambience { tension: step as f32 / 20., ..Default::default() };
        seconds(&mut mixer, 60., 1., &Ambience { tension: 0., ..Default::default() });
        let mut part = vec![0.; 30 * RATE as usize * 2];
        mixer.mix(&mut part, 0., 1., &scene);
        out.extend(part);
    }
    write_wav(&path, &out);
}
