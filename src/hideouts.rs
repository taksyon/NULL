//! Where a sleeper can be put away: a measurement of every storey of the tower.
//!
//! Mercy asks for a sleeper to be carried eight metres from where he fell before he can be bound
//! (mercy.rs). That is only a fair rule where such a place exists: on the same storey, on foot,
//! and where neither a patrol nor somebody at a desk looks in the minutes that follow. This file
//! lets a quiet night run, writes down where everybody looks, and counts those places for every
//! guard post.
use super::*;

/// How far he has to be carried, as in mercy.rs.
const AWAY: f32 = 8.;
/// So far and no farther should anybody have to carry a sleeper, on foot.
const WALK: f32 = 30.;
/// How long the quiet night is watched: longer than the longest round in the tower.
const NIGHT: f32 = 360.;

/// How fast somebody walks with a man on his shoulder, in metres per second, roughly.
const PACE: f32 = 2.;

/// One place where a body can lie, how far it is on foot from the post, and at how many of a
/// hundred moments of the night the whole way there is walked without anybody looking.
#[derive(Clone, Copy)]
pub(super) struct Hideout {
    pub at: V,
    pub walk: f32,
    pub free: usize,
}

/// Would this pair of eyes find somebody lying at `p`? The rule by which bodies are found (ai.rs).
fn finds(scene: &[Block], head: V, face: V, p: V) -> bool {
    let to = p + Y * 0.3 - head;
    to.len() < 13. && (face.dot(to.flat().unit()) > 0.3 || to.len() < 2.5) && visible(scene, head, p + Y * 0.3)
}

/// Would it notice somebody who walks past at `p`, crouched? Roughly the rule of `Game::notice`.
fn sees(scene: &[Block], head: V, face: V, p: V) -> bool {
    let to = p + Y - head;
    to.len() < 11. && (face.dot(to.flat().unit()) > 0.25 || to.len() < 1.3) && visible(scene, head, p + Y)
}

/// Where everybody's eyes were during a quiet night, four times a second: head and direction.
pub(super) fn night() -> Vec<Vec<(V, V)>> {
    let mut g = Game::new();
    g.menu = false;
    // The player stays in the street and is no part of this.
    g.cheats.unseen = true;
    (0..(NIGHT * 4.) as usize).map(|_| {
        tests::run(&mut g, 0.25);
        g.guards.iter().filter(|b| b.up() && !b.dormant && b.b.p.2 < -33.).map(|b| (b.head(), b.face)).collect()
    }).collect()
}

/// The armed people who work on the storey at `floor`: number, and every place of their round
/// where they stop. Somebody is put to sleep where he is met, which is rarely where he began.
pub(super) fn posts(g: &Game, floor: f32) -> Vec<(usize, Vec<V>)> {
    let inside = |p: V| p.2 < -34. && p.2 > -70. && p.0.abs() < 18.;
    g.guards.iter().enumerate().filter(|(_, b)| !b.civilian() && !b.machine() && !b.boss && !b.dormant && (b.home.1 - floor).abs() < 1. && inside(b.home)).map(|(i, b)| {
        let route = &level().cast[b.spawn].route;
        (i, if route.len() < 2 { vec![b.home] } else { route.iter().map(|r| r.p).filter(|p| (p.1 - floor).abs() < 1.).collect() })
    }).collect()
}

/// The places on the storey of `post` where a sleeper from there can be bound and nobody finds
/// him during a quiet night, the nearest first, each at least four metres from the ones before.
pub(super) fn hideouts(eyes: &[Vec<(V, V)>], post: V) -> Vec<Hideout> {
    let (nav, scene) = (&level().nav, &level().w);
    let near = |head: &V, p: &V| (head.1 - p.1).abs() < 4.;
    let mut all: Vec<(Hideout, Vec<V>)> = nav.regions().map(|(p, _)| p)
        .filter(|p| (p.1 - post.1).abs() < 0.6 && p.2 < -34. && p.2 > -70. && p.0.abs() < 18. && (*p - post).flat().len() >= AWAY)
        .filter(|p| !eyes.iter().flatten().any(|(head, face)| near(head, p) && finds(scene, *head, *face, *p)))
        .filter_map(|p| {
            let mut way = nav.path_within(post, p, &[], WALK)?;
            way.insert(0, post);
            let walk = way.windows(2).map(|w| (w[1] - w[0]).len()).sum::<f32>();
            (walk <= WALK).then_some((Hideout { at: p, walk, free: 0 }, way))
        }).collect();
    all.sort_by(|a, b| a.0.walk.total_cmp(&b.0.walk));
    let mut apart: Vec<Hideout> = Vec::new();
    for (mut h, way) in all {
        if apart.iter().any(|a| (a.at - h.at).len() < 4.) {
            continue;
        }
        // A point of the way for every metre, and when the walker is there.
        let mut steps = Vec::new();
        let mut gone = 0.;
        for w in way.windows(2) {
            let n = (w[1] - w[0]).len().ceil().max(1.) as usize;
            for k in 0..n {
                steps.push((w[0] + (w[1] - w[0]) * (k as f32 / n as f32), gone + (w[1] - w[0]).len() * k as f32 / n as f32));
            }
            gone += (w[1] - w[0]).len();
        }
        // From the second metre on: the first is the hold itself, behind his back.
        h.free = (0..100).filter(|m| {
            let start = m * (eyes.len() - 120) / 100;
            steps.iter().skip(2).all(|(p, far)| {
                let now = &eyes[(start + (far / PACE * 4.) as usize).min(eyes.len() - 1)];
                !now.iter().any(|(head, face)| near(head, p) && (*head - post).flat().len() > 0.5 && sees(scene, *head, *face, *p))
            })
        }).count();
        apart.push(h);
    }
    apart
}

/// `dev/test -v where_a_sleeper_can_be_put_away` prints the table: for every stop of every
/// round, how many such places it has, how many of them have a way that is free at least a
/// quarter of the night, and the nearest two of those with the share of the night in brackets.
#[test]
#[ignore]
fn where_a_sleeper_can_be_put_away() {
    let (g, eyes) = (Game::new(), night());
    for floor in level::FLOOR {
        println!("storey at {floor} m");
        let mut best = 0;
        for (i, stops) in posts(&g, floor) {
            for post in stops {
                let h = hideouts(&eyes, post);
                let good: Vec<&Hideout> = h.iter().filter(|h| h.free >= 25).collect();
                let two: Vec<String> = good.iter().take(2).map(|h| format!("({:.1}, {:.1}) {:.0} m on foot [{} %]", h.at.0, h.at.2, h.walk, h.free)).collect();
                println!("  {i:3} {:?} at ({:.1}, {:.1}): {} places, {} with a free way  {}", g.guards[i].role, post.0, post.2, h.len(), good.len(), two.join("   "));
                best = best.max(good.len());
            }
        }
        println!("  at most {best} places with a free way from one stop");
    }
}
