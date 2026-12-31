//! The first minute as somebody plays it who has never played: straight up the street, or stopping to read the first warning.
//!
//! Nobody is told to look away here. The player of honest.rs holds real keys, and these tests
//! measure what the street gives a newcomer before it shoots: a line that names the two ways, a
//! camera that says it has noticed something and then waits, and a guard who can be seen from
//! where everybody starts. The numbers are in the names and in what `-v` prints.
use super::honest::Play;
use super::*;

const W: i32 = 26;
const S: i32 = 22;

/// The armed man nearest to the start of the street.
fn first_guard(g: &Game) -> usize {
    let near = |b: &Guard| (b.b.p - g.b.p).len();
    (0..g.guards.len()).filter(|&i| g.guards[i].hostile() && !g.guards[i].civilian() && g.guards[i].b.p.1.abs() < 1. && g.guards[i].b.p.0.abs() < 6.).min_by(|&a, &b| near(&g.guards[a]).total_cmp(&near(&g.guards[b]))).unwrap()
}

#[test]
fn the_first_street_guard_can_be_seen_from_the_start_before_he_can_see_the_player() {
    let mut a = Play::new();
    a.hold(&[], 0.1);
    let g = &a.r.g;
    let i = first_guard(g);
    let scene = g.scene();
    let b = &g.guards[i];
    println!("{i} at {:.1?}, {:.1} m away, notices at {}", b.b.p, (b.b.p - g.b.p).len(), g.notice(i, &scene));
    assert!(visible(&scene, g.eye(), b.head()) && visible(&scene, g.eye(), b.b.p + Y * 0.9), "hidden at {:?}", b.b.p);
    assert_eq!(g.notice(i, &scene), 0., "he sees the start of the street");
    // And all the way up the middle of the street until he begins to notice.
    for step in 0..66 {
        let mut g = a.r.g.clone();
        g.b.p.2 -= step as f32 * 0.25;
        let scene = g.scene();
        if g.notice(i, &scene) > 0. {
            println!("he begins to notice at {:.1} m", (g.guards[i].b.p - g.b.p).len());
            return;
        }
        assert!(visible(&scene, g.eye(), g.guards[i].head()), "hidden from {:?}", g.b.p);
    }
    panic!("he never notices anybody");
}

#[test]
fn who_walks_straight_on_from_the_start_has_five_seconds_of_warnings_before_the_first_shot() {
    let mut a = Play::new();
    let (mut line, mut warned, mut hint, mut shot) = (None, None, None, None);
    for _ in 0..60 * 20 {
        a.hold(&[W], 1. / 60.);
        let g = &a.r.g;
        let t = g.clock;
        if line.is_none() && g.tips.line().is_some_and(|l| l.starts_with("STAY LOW")) {
            line = Some(t);
        }
        if warned.is_none() && g.tips.lens != 0 {
            warned = Some(t);
        }
        if hint.is_none() && g.guards.iter().any(|b| b.hostile() && b.alert > 0.) {
            hint = Some(t);
        }
        if g.hp < 100. {
            shot = Some(t);
            break;
        }
    }
    println!("the two ways {line:?}, the camera chirps {warned:?}, a guard begins to look {hint:?}, the first shot hits {shot:?}");
    let (line, warned, shot) = (line.expect("no opening line"), warned.expect("no camera"), shot.expect("nobody shot"));
    assert!(line < 0.5 && warned < 1., "late: {line} {warned}");
    assert!(shot - line > 5., "only {} s", shot - line);
    // The camera did not ring before the guards did their own work.
    assert!(hint.is_some_and(|h| shot - h > 1.), "{hint:?}");
}

#[test]
fn who_stops_at_the_cameras_warning_and_steps_back_is_not_hunted() {
    let mut a = Play::new();
    // One second up the street: the chirp. Six seconds to read, two to walk back.
    a.hold(&[W], 1.);
    assert!(a.r.g.tips.lens > 0, "no camera noticed him: {}", a.state());
    a.hold(&[], 6.);
    assert!(a.r.g.msg.starts_with("A CAMERA HAS NOTICED YOU") || a.r.g.tips.lens_told, "{}", a.state());
    let seen = a.r.g.cams.iter().map(|c| c.see).fold(0., f32::max);
    a.hold(&[S], 2.);
    a.hold(&[], 15.);
    let g = &a.r.g;
    println!("the camera was {:.0} % sure when he turned back. {}", seen * 100., a.state());
    assert_eq!((g.tally.spotted, g.tally.alarms, g.heat), (0, 0, 0), "{} {:?}", a.state(), a.log);
    assert!(g.hp == 100. && g.alarm <= 0. && a.log.is_empty(), "{} {:?}", a.state(), a.log);
    assert!(seen < 0.75, "too close: {seen}");
}
