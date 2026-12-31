//! A measurement: how often somebody who walks through the canteen and up the west alley is noticed.
//!
//! The same walk at a plain walking pace, upright, without any power, started at eight different
//! moments of the patrols. `dev/test -v the_way_through_the_canteen` prints one line per walk: was
//! the walker recognised, how alarmed the most alarmed guard became and where he stood, and how
//! sure the surest camera was.
use super::*;

/// From the first step of the game through the canteen, up the alley and along the tower.
pub const WAY: [V; 7] = [V(0., 0., 19.), V(-5., 0., 12.3), V(-15.4, 0., 12.5), V(-23., 0., 12.8), V(-23.4, 0., -22.), V(-24., 0., -36.), V(-24., 0., -66.)];

/// The three paces, and the key that is held for each besides FORWARD (none for the first).
pub const PACES: [(&str, usize); 3] = [("walking", 26), ("running", 225), ("crouched", 224)];

/// What became of one walk.
#[derive(Debug, Default)]
pub struct Walk {
    pub spotted: i32,
    pub alarms: i32,
    /// The highest alarm of any guard, who it was, where he stood and where the walker was.
    pub alert: f32,
    pub who: String,
    /// The surest camera.
    pub cam: f32,
    /// Seconds in which at least one guard who would fight had a free line to the walker within 25 m.
    pub exposed: f32,
    pub time: f32,
    pub done: bool,
    /// Where the walker was when somebody recognised him first.
    pub first: Option<V>,
}

/// Walk the way after waiting `delay` seconds at the start: with nothing else held, with SPRINT, or with CROUCH.
pub fn walk(delay: f32, pace: usize) -> Walk {
    let mut g = Game::new();
    g.menu = false;
    let mut out = Walk::default();
    let still = [0; 512];
    for _ in 0..(delay * 120.) as usize {
        g.tick(1. / 120., &still);
    }
    // Waiting at the start is not what is measured.
    (g.tally.spotted, g.tally.alarms) = (0, 0);
    let mut keys = [0; 512];
    keys[26] = 1;
    keys[PACES[pace].1] = 1;
    let mut next = 1;
    for step in 0..120 * 240 {
        let Some(goal) = WAY.get(next) else {
            out.done = true;
            break;
        };
        let to = *goal - g.b.p;
        g.yaw = to.0.atan2(-to.2);
        next += (to.flat().len() < 0.6) as usize;
        g.hp = 100.;
        g.tick(1. / 120., &keys);
        if g.tally.spotted > 0 && out.first.is_none() {
            out.first = Some(g.b.p);
        }
        out.time = step as f32 / 120.;
        if step % 12 == 0 {
            let mut open = false;
            for b in g.guards.iter().filter(|b| b.up() && b.hostile()) {
                if b.alert > out.alert {
                    out.alert = b.alert;
                    out.who = format!("{:?} at {:.0} {:.0} {:.0}, walker at {:.0} {:.0}", b.role, b.b.p.0, b.b.p.1, b.b.p.2, g.b.p.0, g.b.p.2);
                }
                open |= (b.b.p - g.b.p).len() < 25. && visible(&g.w, b.head(), g.b.p + Y * 1.2);
            }
            out.exposed += open as i32 as f32 * 0.1;
            out.cam = g.cams.iter().map(|c| c.see).fold(out.cam, f32::max);
        }
    }
    (out.spotted, out.alarms) = (g.tally.spotted, g.tally.alarms);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "a measurement, prints a table"]
    fn the_way_through_the_canteen_and_the_alley_measured() {
        for (pace, (name, _)) in PACES.iter().enumerate() {
            println!("{name}");
            let (mut early, mut late) = (0, 0);
            for k in 0..8 {
                let w = walk(k as f32 * 9., pace);
                // Up to the forecourt it is the approach. Beyond it the tower's own guards stand.
                let at = w.first.map_or("nowhere".into(), |p| format!("{:.0} {:.0}", p.0, p.2));
                early += w.first.is_some_and(|p| p.2 > -24.) as i32;
                late += w.first.is_some_and(|p| p.2 <= -24.) as i32;
                println!("  start {:>2} s: first recognised at {at:>8}, spotted {} alarms {} arrived {} in {:>3.0} s, in the open {:>4.1} s, camera {:.2}, most alarmed {:.2} ({})", k * 9, w.spotted, w.alarms, w.done, w.time, w.exposed, w.cam, w.alert, w.who);
            }
            println!("  recognised on the approach in {early} of 8, beside the tower in {late} of 8");
        }
    }
}
