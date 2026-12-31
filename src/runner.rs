//! A measurement: how often and how fast guards catch somebody who runs through the tower, with teams and without.
//!
//! The comparison is clean because both sides get the very same runs: the same seeds, the same
//! places in the same order, found on the map alone, so that no guard can change the way. One
//! runner who cannot die sprints from place to place for a minute. Once with the guards as
//! they are, once with `team.off`, which is every guard for himself as before the teams.
//! `GAMES=120 LONG=60 dev/test -v a_runner_with_and_without_teams` prints the table.
use super::*;

/// What became of one run.
#[derive(Default, Clone, Copy)]
pub struct Run {
    /// Seconds until the first guard was sure.
    pub first: Option<f32>,
    /// Seconds from the first suspicion (somebody half sure) to that moment.
    pub quick: f32,
    pub spotted: i32,
    pub alarms: i32,
    /// Health lost in all, and in the twenty seconds after being recognised.
    pub lost: f32,
    pub fight: f32,
    /// Seconds with at least one guard fighting.
    pub fights: f32,
    /// Metres run.
    pub far: f32,
}

/// One run of so many seconds. `alone` switches the teams off.
pub fn run(seed: u32, seconds: f32, alone: bool) -> Run {
    let nav = &level().nav;
    let luck = |n: u32| chance(seed.wrapping_mul(7919).wrapping_add(n.wrapping_mul(104_729)));
    let mut g = Game::new();
    g.menu = false;
    g.team.off = alone;
    let home = |p: &V| (-20. ..20.).contains(&p.0) && (-71. ..-34.).contains(&p.2) && (0. ..27.).contains(&p.1);
    let places: Vec<V> = nav.nodes.iter().copied().filter(|p| home(p) && nav.connected(*p, V(0., 0.3, -42.))).collect();
    let some = |n: u32| places[(luck(n) * places.len() as f32) as usize % places.len()];
    // The whole tour is laid out before the first step, from the map alone.
    let mut tour = vec![some(1)];
    for n in 0..40 {
        let from = tour[tour.len() - 1];
        let goal = (0..40).map(|k| some(n * 97 + k + 2)).find(|p| (8. ..30.).contains(&(*p - from).len())).unwrap_or(places[0]);
        tour.push(goal);
    }
    g.b = body(tour[0] + Y * 0.02);
    let (mut way, mut leg, mut still) = (Vec::<V>::new(), 0usize, 0f32);
    let mut out = Run::default();
    let mut wary = None;
    let dt = 1. / 120.;
    for step in 0..(seconds * 120.) as u32 {
        let (here, now) = (g.b.p, step as f32 * dt);
        if still > 1.5 || way.is_empty() {
            still = 0.;
            leg = (leg + 1) % tour.len();
            way = nav.path(here, tour[leg]).unwrap_or_default();
            way.reverse();
        }
        while way.last().is_some_and(|p| (*p - here).flat().len() < 0.35) {
            way.pop();
        }
        let mut held = [0u8; 512];
        if let Some(p) = way.last() {
            let d = *p - here;
            (g.yaw, g.pitch) = (d.0.atan2(-d.2), 0.);
            (held[26], held[225]) = (1, 1);
        }
        g.hp = 100.;
        g.tick(dt, &held);
        let hurt = 100. - g.hp;
        out.lost += hurt;
        out.far += (g.b.p - here).flat().len();
        g.sounds.clear();
        g.reading = None;
        still = if (g.b.p - here).flat().len() < 0.003 { still + dt } else { 0. };
        if wary.is_none() && g.guards.iter().any(|b| b.up() && b.hostile() && b.alert > 0.5) {
            wary = Some(now);
        }
        if g.tally.spotted > 0 && out.first.is_none() {
            out.first = Some(now);
            out.quick = now - wary.unwrap_or(now);
        }
        if out.first.is_some_and(|t| now - t < 20.) {
            out.fight += hurt;
        }
        out.fights += g.guards.iter().any(|b| b.up() && b.mind == Mind::Combat) as u8 as f32 * dt;
    }
    (out.spotted, out.alarms) = (g.tally.spotted, g.tally.alarms);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_is_the_same_run() {
        let (a, b) = (run(3, 10., false), run(3, 10., false));
        assert_eq!((a.far, a.lost, a.first), (b.far, b.lost, b.first));
        // One of them may hang on a corner for a while. All of them may not.
        let far: Vec<f32> = (0..4).map(|seed| run(seed, 10., false).far).collect();
        assert!(far.iter().sum::<f32>() > 80., "the runners hardly moved: {far:?} m");
    }

    #[test]
    #[ignore = "a measurement, prints a table"]
    fn a_runner_with_and_without_teams() {
        let number = |name: &str, usual: usize| std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(usual);
        let (games, long) = (number("GAMES", 60), number("LONG", 60) as f32);
        let next = std::sync::atomic::AtomicUsize::new(0);
        let done = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..12 {
                s.spawn(|| loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= games {
                        break;
                    }
                    let pair = (run(i as u32, long, false), run(i as u32, long, true));
                    done.lock().unwrap().push(pair);
                });
            }
        });
        let all = done.into_inner().unwrap();
        let n = all.len().max(1) as f32;
        println!("{games} runs of {long} s, each once with teams and once without");
        println!("{:10} {:>10} {:>9} {:>9} {:>8} {:>7} {:>9} {:>11} {:>9} {:>7}", "", "recognised", "after", "from wary", "guards", "alarms", "hp lost", "hp in 20 s", "fighting", "metres");
        for (name, side) in [("teams", 0), ("alone", 1)] {
            let of: Vec<Run> = all.iter().map(|p| if side == 0 { p.0 } else { p.1 }).collect();
            let mean = |f: &dyn Fn(&Run) -> f32| of.iter().map(f).sum::<f32>() / n;
            let caught: Vec<&Run> = of.iter().filter(|r| r.first.is_some()).collect();
            let among = |f: &dyn Fn(&Run) -> f32| caught.iter().map(|r| f(r)).sum::<f32>() / caught.len().max(1) as f32;
            let mut times: Vec<f32> = caught.iter().filter_map(|r| r.first).collect();
            times.sort_by(f32::total_cmp);
            println!(
                "{name:10} {:>8.0} % {:>7.1} s {:>7.2} s {:>8.1} {:>7.1} {:>9.0} {:>11.0} {:>7.1} s {:>7.0}   (median {:.1} s)",
                caught.len() as f32 / n * 100.,
                among(&|r| r.first.unwrap_or(0.)),
                among(&|r| r.quick),
                mean(&|r| r.spotted as f32),
                mean(&|r| r.alarms as f32),
                mean(&|r| r.lost),
                among(&|r| r.fight),
                mean(&|r| r.fights),
                mean(&|r| r.far),
                times.get(times.len() / 2).copied().unwrap_or(0.),
            );
        }
        let both = all.iter().filter(|p| p.0.first.is_some() && p.1.first.is_some()).count();
        let only_teams = all.iter().filter(|p| p.0.first.is_some() && p.1.first.is_none()).count();
        let only_alone = all.iter().filter(|p| p.0.first.is_none() && p.1.first.is_some()).count();
        let same = all.iter().filter(|p| p.0.first == p.1.first).count();
        let sooner = all.iter().filter(|p| matches!((p.0.first, p.1.first), (Some(a), Some(b)) if a < b)).count();
        let later = all.iter().filter(|p| matches!((p.0.first, p.1.first), (Some(a), Some(b)) if a > b)).count();
        let worse = all.iter().filter(|p| p.0.lost > p.1.lost + 5.).count();
        let better = all.iter().filter(|p| p.0.lost + 5. < p.1.lost).count();
        println!("pairs: recognised in both {both}, only with teams {only_teams}, only without {only_alone}; first moment the same in {same}, sooner with teams {sooner}, later {later}");
        println!("pairs: more than 5 hp more lost with teams {worse}, with guards alone {better}");
    }
}
