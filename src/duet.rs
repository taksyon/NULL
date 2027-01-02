//! Both hands at once: films of what happens when one hand is still busy and the other one
//! begins. Part of portrait.rs.
//!
//! Every shot starts just before the first key is pressed, so a film shows the whole
//! story: `dev/film both-cut-shot 0.0167 32`. What follows later is written down with `then`:
//! so many seconds after the start, and what happens.
use super::*;

const CUT: fn(&mut Scenery) = |s| s.g.key(9);
const SHOT: fn(&mut Scenery) = |s| s.g.fire();

/// Stand still in a fight, with the blade ready.
fn ready(s: &mut Scenery) {
    s.g.menace = 8.;
    s.hold(&[], 0.6);
}
/// Run for a while, so that both arms swing.
fn run(s: &mut Scenery, keys: &[usize], seconds: f32) {
    s.g.b.p = RUN_UP;
    s.hold(keys, seconds);
}

/// Sprint, then CROUCH for as long as somebody would hold it, then `after`.
pub(super) fn slide(s: &mut Scenery, after: &[usize]) {
    run(s, &[W, SHIFT], 1.0);
    s.down = vec![W, SHIFT, CTRL];
    s.then = if after.contains(&SHIFT) { vec![(0.3, |s| s.down = vec![W, SHIFT])] } else { vec![(0.3, |s| s.down = vec![W, CTRL])] };
}

/// Sprint, jump, CROUCH in the air: the film begins a tenth of a second before the boots
/// come down and go straight into a slide. Then `after`.
pub(super) fn land_slide(s: &mut Scenery, after: &[usize]) {
    run(s, &[W, SHIFT], 1.0);
    s.hold(&[W, SHIFT, SPACE], 0.1);
    s.hold(&[W, SHIFT, CTRL], 0.48);
    s.down = vec![W, SHIFT, CTRL];
    s.then = if after.contains(&SHIFT) { vec![(0.45, |s| s.down = vec![W, SHIFT])] } else { vec![(0.45, |s| s.down = vec![W, CTRL])] };
}

pub(super) fn shots() -> Vec<Shot> {
    let shot = |name, play| Shot { name, camera: None, fov: 74., play };
    vec![
        // The ways of getting about, one step each: `dev/film both-walk 0.05 20`.
        shot("both-walk", |s| run(s, &[W], 0.8)),
        shot("both-sprint", |s| run(s, &[W, SHIFT], 0.8)),
        shot("both-sneak", |s| run(s, &[W, CTRL], 1.2)),
        // A slide out of a sprint, from the key on: `dev/film both-slide 0.0667 16`. The first ends
        // crouched, the second runs on, the third has HEAD MOVEMENT at nothing, and the last
        // cuts in the middle of it.
        shot("both-slide", |s| slide(s, &[W, CTRL])),
        shot("both-slide-run", |s| slide(s, &[W, SHIFT])),
        // The same out of the landing of a sprint jump: `dev/film both-land-slide 0.05 16`.
        shot("both-land-slide", |s| land_slide(s, &[W, SHIFT])),
        shot("both-slide-calm", |s| {
            s.g.nodding = 0.;
            slide(s, &[W, CTRL])
        }),
        shot("both-slide-cut", |s| {
            slide(s, &[W, CTRL]);
            s.then.push((0.35, CUT))
        }),
        // From standing into a sprint and back.
        shot("both-start", |s| {
            run(s, &[], 0.6);
            s.down = vec![W, SHIFT];
            s.then = vec![(0.8, |s| s.down.clear())]
        }),
        // One hand while the other is in the middle of something.
        shot("both-cut-shot", |s| {
            ready(s);
            s.then = vec![(0.02, CUT), (0.44, SHOT)]
        }),
        shot("both-shot-cut", |s| {
            ready(s);
            s.then = vec![(0.02, SHOT), (0.66, CUT)]
        }),
        shot("both-cut-power", |s| {
            ready(s);
            s.then = vec![(0.02, CUT), (0.16, |s| s.g.poise.casts(4, false))]
        }),
        shot("both-cut-impulse", |s| {
            ready(s);
            s.then = vec![(0.02, CUT), (0.16, |s| s.g.power(3))]
        }),
        shot("both-block-shot", |s| {
            ready(s);
            s.then = vec![(0.02, |s| s.g.guard_up(true)), (0.25, SHOT), (0.9, |s| s.g.guard_up(false))]
        }),
        shot("both-round-run", |s| {
            run(s, &[W], 0.8);
            s.then = vec![(0.02, |s| s.g.cycle(1))]
        }),
        shot("both-round-sprint", |s| {
            run(s, &[W, SHIFT], 0.8);
            s.then = vec![(0.02, |s| s.g.cycle(1))]
        }),
        shot("both-cut-sprint", |s| {
            run(s, &[W, SHIFT], 0.8);
            s.then = vec![(0.02, CUT), (0.44, CUT)]
        }),
        // Aiming a Glitch, letting go, and a cut on arrival.
        shot("both-glitch-cut", |s| {
            ready(s);
            s.then = vec![(0.02, |s| s.g.aim = true), (0.35, |s| {
                s.g.aim = false;
                s.g.poise.casts(0, false)
            }), (0.50, CUT)]
        }),
        shot("both-aim-cut", |s| {
            ready(s);
            s.g.aim = true;
            s.hold(&[], 0.4);
            s.then = vec![(0.02, CUT)]
        }),
        // The blade out, and then a ladder.
        shot("both-ladder", |s| {
            let r = &pipes::ROUTES[1];
            s.g.b.p = r.hang(r.foot.1 + 0.02) + r.out * 1.5;
            s.g.yaw = (-r.out.0).atan2(r.out.2);
            s.g.pitch = 0.1;
            ready(s);
            s.down = vec![W]
        }),
        // Letting go of it again.
        shot("both-ladder-off", |s| {
            hanging(s, 1, 2., 0., &[W], 0.6);
            s.down = vec![CTRL];
            s.then = vec![(0.15, |s| s.down.clear()), (0.55, CUT)]
        }),
        // Out of a sprint onto a crate, and a cut as soon as the feet stand.
        shot("both-ledge-cut", |s| {
            s.g.b.p = RUN_UP + Z * 1.5;
            let at = RUN_UP - Z * 3.2;
            s.g.w.push(Block::new(at + Y * 0.25, V(0.5, 0.5, 0.5)));
            s.g.boxes[0].p = at + Y * 1.3;
            s.hold(&[], 0.3);
            s.hold(&[W, SHIFT], 0.35);
            for _ in 0..200 {
                if s.g.mantle.is_some() {
                    break;
                }
                s.hold(&[W, SHIFT, SPACE], 1. / 120.);
            }
            s.down = vec![W];
            s.then = (0..12).map(|i| (0.3 + 0.1 * i as f32, (|s| if s.g.mantle.is_none() && s.g.poise.swing > 5. { CUT(s) }) as fn(&mut Scenery))).collect()
        }),
        // Quick changes that a player makes without thinking.
        shot("both-bottle", |s| {
            s.hold(&[], 0.4);
            s.then = vec![(0.02, |s| if let Some(i) = s.g.bits.iter().position(|b| b.kind == toss::Junk::Bottle) { s.g.grasp(i) }), (0.5, SHOT), (0.9, |s| s.g.attack(true))]
        }),
        // The same, but it is put down again instead of thrown.
        shot("both-bottle-down", |s| {
            s.hold(&[], 0.4);
            s.then = vec![(0.02, |s| if let Some(i) = s.g.bits.iter().position(|b| b.kind == toss::Junk::Bottle) { s.g.grasp(i) }), (0.5, |s| s.g.put_down()), (1., CUT)]
        }),
        shot("both-choke", |s| {
            s.guard(0.9);
            s.hold(&[], 0.3);
            s.then = vec![(0.02, |s| {
                s.g.choke();
            })]
        }),
        shot("both-shoulder", |s| {
            s.guard(0.9);
            s.g.subdue(1);
            s.hold(&[], 0.4);
            s.then = vec![(0.02, |s| s.g.carry = Some(1)), (0.9, |s| s.g.carry = None)]
        }),
    ]
}
