//! The way out: every locked door opens from the inside, whoever closed it, and a lift
//! without power lets itself down to the next storey.
//!
//! Locks keep people out, never in. So each locked door has an inner side with an
//! emergency release beside its frame: a red handle under a green sign that glows
//! without electricity. It works without card, code or current, for the player and for
//! everybody else who can walk. The only prisoners are those who sit and do not try.
//! The search at the end of this file walks the whole district and proves that no
//! room is a trap.
use super::*;

/// Seconds for a door that nobody closes any more.
pub const FOR_GOOD: f32 = 1e6;
/// How long a dead lift hangs before its brake opens, and how fast it sinks then.
const BRAKE: f32 = 3.;
const SINK: f32 = 0.7;

/// From how far a crate can be shoved, and how fast it goes then.
pub const ARM: f32 = 1.25;
const SHOVE: f32 = 3.2;

/// The inner sides: x and z of a door, the height of its floor, and the way in.
const INNER: &[(f32, f32, f32, V)] = &[
    // The gate of the vault and the garden door face the same bridge. The gate opens from the
    // bridge, the door from the garden.
    (0., -20.8, 20., V(0., 0., -1.)),
    (0., -34., 20., V(0., 0., -1.)),
    // Below the tower: the generator hall.
    (-18., -42., -6., X),
    (-15., -56., -6., Z),
    // Rooms along the north corridors. The one in the laboratories is not on any plan.
    (-8., -62., 0.3, V(0., 0., -1.)),
    (-8., -62., 5., V(0., 0., -1.)),
    (-8., -62., 10., V(0., 0., -1.)),
    (-8., -62., 15., V(0., 0., -1.)),
    (-8., -62., 20., V(0., 0., -1.)),
    // Security in the lobby, the room of the archivists' accounts above it.
    (-12., -46., 0.3, V(0., 0., -1.)),
    (-9., -52., 5., V(-1., 0., 0.)),
    // Laboratories: the theatre, the corridor of the cells, three cells, the clean lab.
    (-7., -46., 10., Z),
    (7., -46., 10., Z),
    (-9., -52., 10., V(-1., 0., 0.)),
    (-12., -56., 10., V(-1., 0., 0.)),
    (-12., -52., 10., V(-1., 0., 0.)),
    (-12., -48., 10., V(-1., 0., 0.)),
    (9., -48., 10., X),
    (9., -52., 15., X),
    // To the stairs, from the garden and from the roof.
    (-15., -62., 20., Z),
    (-15., -62., 25., Z),
    // The penthouse, and the small room behind its bookcase.
    (0., -42., 25., V(0., 0., -1.)),
    (11., -56., 25., V(-1., 0., 0.)),
    (8., -58.1, 25., V(0., 0., -1.)),
];

/// Give every locked door its inner side. The sealed flat of Lethe House finds its own.
pub fn fit(l: &mut Level) {
    let homes = l.doors.iter().filter(|d| d.lock == Lock::Sealed && homes::inside(d.shut.p)).map(|d| d.block).collect::<Vec<_>>();
    for d in &mut l.doors {
        let foot = d.shut.p - Y * d.shut.h.1;
        d.inner = match d.lock {
            Lock::Free => O,
            // Whoever is in the shaft wants out of it.
            Lock::Shaft => Z * -1.,
            _ if homes.contains(&d.block) => X * -1.,
            _ => INNER.iter().find(|s| (V(s.0, s.2, s.1) - foot).len() < 0.6).map_or(O, |s| s.3),
        };
    }
}

impl Door {
    /// Is this place on the inner side of the door, at about its height?
    pub fn inside(&self, p: V) -> bool {
        let to = p - self.shut.p;
        self.inner != O && to.dot(self.inner) > 0. && (to.1 + self.shut.h.1).abs() < self.shut.h.1 * 2. + 1.
    }
    /// Does it open for somebody who walks up from inside? Nobody walks in the shaft of the
    /// lift: they ride past its doors, and those must stay shut meanwhile. A subject stays
    /// where it is until it has been told that it is free.
    pub fn lets_out(&self, g: &Guard) -> bool {
        self.lock != Lock::Shaft && self.inside(g.b.p) && (g.role != Role::Subject || g.freed)
    }
}

impl Game {
    /// Does the emergency release open this door for the player?
    pub fn unlatched(&self, door: &Door) -> bool {
        // While the cab moves, the shaft keeps its doors shut.
        let calm = door.lock != Lock::Shaft || self.lifts.first().is_none_or(|l| {
            !self.live(l.circuit) || (self.w[l.block].top() - l.stops[l.goal]).abs() < 0.02
        });
        calm && door.inside(self.b.p)
    }
    /// Would it be locked without that? Then the prompt says what the handle is.
    pub fn behind_lock(&self, i: usize) -> bool {
        let d = &self.doors[i];
        !matches!(d.lock, Lock::Free | Lock::Shaft) && !(d.lock == Lock::Staff && self.card) && self.unlatched(d)
    }
    /// Does this crate stand in an open door? Then it comes before the door for the USE key, or
    /// nobody would get past both.
    pub fn jams(&self, i: usize) -> bool {
        let me = bounds(self.boxes[i].p, BOX + V(0.5, 0., 0.5));
        self.doors.iter().any(|d| d.open > 0.5 && me.overlaps(d.shut))
    }
    /// Crates are the one thing that can still stand in a door. One slides a metre at a time.
    pub fn shove(&mut self, i: usize) {
        let way = (self.boxes[i].p - self.b.p).flat().unit();
        // Along the wall or across it, never into the corner of a door frame.
        let way = if way.0.abs() > way.2.abs() { X * way.0.signum() } else { Z * way.2.signum() };
        let b = &mut self.boxes[i];
        b.v = way * SHOVE + Y * 0.8;
        b.ground = false;
        let at = b.p;
        self.sounds.push(Cue::Crash(at, 0.18));
        self.noise.push((at, 6.));
    }
    /// Without power the brake of a lift lets it down to the next storey, slowly. There its
    /// door opens by itself, as always when a cab waits behind it.
    pub fn settle_cab(&mut self, i: usize, dt: f32) {
        let lift = &self.lifts[i];
        if lift.auto || self.outage[lift.circuit as usize] < BRAKE {
            return;
        }
        let top = self.w[lift.block].top();
        let Some(k) = lift.stops.iter().rposition(|s| *s < top + 0.001) else { return };
        let gap = lift.stops[k] - top;
        if gap.abs() < 0.001 {
            return;
        }
        let at = self.w[lift.block].p;
        self.lifts[i].goal = k;
        let dy = gap.max(-SINK * dt);
        if dy == gap {
            self.sounds.push(Cue::Lift(at, false));
        }
        self.carry_cab(i, dy);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Use;
    use std::collections::HashMap;

    /// Side of the squares in which the search looks for places to stand.
    const STEP: f32 = 0.25;
    /// A ledge that a jump and two hands reach.
    const REACHES: f32 = 2.;
    /// Falls up to here do no harm.
    const DROP: f32 = 9.;

    /// Every place where a crouching player fits, and where one gets to from there with hands and feet.
    struct Ground {
        at: Vec<V>,
        /// Backwards: from where a place can be reached.
        from: Vec<Vec<u32>>,
        /// The door whose frame a place is in.
        frame: Vec<Option<usize>>,
    }

    /// Grilles come off with USE, panes in walls break under the blade, and railings are vaulted.
    fn opens(b: &Block) -> bool {
        match b.kind {
            Kind::Vent => true,
            Kind::Glass => b.h.1 > 0.2,
            Kind::Rail => b.h.1 < 0.75,
            _ => false,
        }
    }
    fn survey(g: &Game, shift: f32, allowed: &dyn Fn(&Door, V) -> bool) -> Ground {
        let doors: Vec<usize> = g.doors.iter().map(|d| d.block).collect();
        let cabs: Vec<usize> = g.lifts.iter().map(|l| l.block).collect();
        let solid: Vec<Block> = g.w.iter().enumerate()
            .filter(|(i, b)| !doors.contains(i) && !cabs.contains(i) && !opens(b)).map(|(_, b)| *b).collect();
        const SQ: f32 = 2.;
        let key = |x: f32| (x / SQ).floor() as i32;
        let mut near: HashMap<(i32, i32), Vec<Block>> = HashMap::new();
        for b in &solid {
            for i in key(b.p.0 - b.h.0 - 0.4)..=key(b.p.0 + b.h.0 + 0.4) {
                for j in key(b.p.2 - b.h.2 - 0.4)..=key(b.p.2 + b.h.2 + 0.4) {
                    near.entry((i, j)).or_default().push(*b);
                }
            }
        }
        let around = |x: f32, z: f32| near.get(&(key(x), key(z))).map_or(&[][..], |v| v);
        let fits = |p: V, tall: f32| {
            // Three centimetres slimmer than the player: between two squares one always finds the spot.
            let me = bounds(p + Y * 0.02, V(LOW.0 - 0.03, tall * 0.5 - 0.02, LOW.2 - 0.03));
            !around(p.0, p.2).iter().any(|b| b.overlaps(me))
        };
        let (mut at, mut index) = (vec![], HashMap::<(i32, i32), Vec<u32>>::new());
        let (x, z) = ((-62., 72.), (-75., 42.));
        for i in 0..((x.1 - x.0) / STEP) as i32 {
            for j in 0..((z.1 - z.0) / STEP) as i32 {
                let (px, pz) = (x.0 + (i as f32 + shift) * STEP, z.0 + (j as f32 + shift) * STEP);
                let mut tops: Vec<f32> = around(px, pz).iter()
                    .filter(|b| (px - b.p.0).abs() < b.h.0 + 0.3 && (pz - b.p.2).abs() < b.h.2 + 0.3)
                    .map(|b| b.top()).collect();
                tops.sort_by(f32::total_cmp);
                tops.dedup_by(|a, b| (*a - *b).abs() < 0.02);
                for y in tops {
                    if fits(V(px, y, pz), LOW.1 * 2.) {
                        index.entry((i, j)).or_default().push(at.len() as u32);
                        at.push(V(px, y, pz));
                    }
                }
            }
        }
        let frame: Vec<Option<usize>> = at.iter().map(|p| {
            let me = bounds(*p + Y * 0.02, LOW);
            g.doors.iter().position(|d| d.shut.overlaps(me))
        }).collect();
        let mut from = vec![vec![]; at.len()];
        for (&(i, j), here) in &index {
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let Some(there) = index.get(&(i + di, j + dj)) else { continue };
                for &a in here {
                    for &b in there {
                        let (p, q) = (at[a as usize], at[b as usize]);
                        let up = q.1 - p.1;
                        if up > REACHES || up < -DROP { continue; }
                        // Up on the spot, then across; or across, then down.
                        let tall = LOW.1 * 2. + up.abs();
                        if !(if up > 0. { fits(p, tall) } else { fits(V(q.0, q.1, q.2), tall) }) { continue; }
                        if let Some(d) = frame[b as usize].filter(|d| frame[a as usize] != Some(*d)) {
                            if !allowed(&g.doors[d], p) { continue; }
                        }
                        from[b as usize].push(a);
                    }
                }
            }
        }
        Ground { at, from, frame }
    }

    impl Ground {
        fn nearest(&self, p: V) -> usize {
            (0..self.at.len()).min_by(|a, b| (self.at[*a] - p).len().total_cmp(&(self.at[*b] - p).len())).unwrap()
        }
        /// From where can this place be reached?
        fn arrives(&self, goal: usize) -> Vec<bool> {
            let mut seen = vec![false; self.at.len()];
            seen[goal] = true;
            let mut todo = vec![goal];
            while let Some(n) = todo.pop() {
                for &m in &self.from[n] {
                    if !seen[m as usize] {
                        seen[m as usize] = true;
                        todo.push(m as usize);
                    }
                }
            }
            seen
        }
        /// Places without a way out, as rooms: how many, low and high corner, an example.
        fn rooms(&self, seen: &[bool]) -> Vec<(usize, V, V, Vec<usize>, Vec<V>)> {
            let mut to = vec![vec![]; self.at.len()];
            for (b, list) in self.from.iter().enumerate() {
                for &a in list { to[a as usize].push(b as u32); }
            }
            let mut done = seen.to_vec();
            let mut out = vec![];
            for i in 0..done.len() {
                if done[i] { continue; }
                done[i] = true;
                let (mut todo, mut all, mut n, mut lo, mut hi, mut doors) = (vec![i], vec![], 0, self.at[i], self.at[i], vec![]);
                while let Some(k) = todo.pop() {
                    n += 1;
                    all.push(self.at[k]);
                    let p = self.at[k];
                    lo = V(lo.0.min(p.0), lo.1.min(p.1), lo.2.min(p.2));
                    hi = V(hi.0.max(p.0), hi.1.max(p.1), hi.2.max(p.2));
                    for &m in self.from[k].iter().chain(&to[k]) {
                        if self.frame[m as usize].is_some_and(|d| !doors.contains(&d)) { doors.push(self.frame[m as usize].unwrap()); }
                        if !done[m as usize] { done[m as usize] = true; todo.push(m as usize); }
                    }
                }
                out.push((n, lo, hi, doors, all));
            }
            out.sort_by_key(|r| std::cmp::Reverse(r.0));
            out
        }
    }

    /// The rooms of the district from which there is no way back to the street, with nothing but
    /// hands and feet: no card, no power, no launcher. The search knows squares of a quarter
    /// metre, so it looks twice, the second time half a square further.
    fn traps(g: &Game, allowed: &dyn Fn(&Door, V) -> bool) -> Vec<String> {
        let looks = [0.5, 0.].map(|shift| survey(g, shift, allowed));
        let free: Vec<Vec<bool>> = looks.iter().map(|s| s.arrives(s.nearest(V(0., 0., 19.)))).collect();
        let saved: std::collections::HashSet<(i32, i32, i32)> = looks.iter().zip(&free)
            .flat_map(|(s, f)| (0..s.at.len()).filter(|&i| f[i] && s.frame[i].is_none()).map(|i| s.at[i]))
            .map(|p| ((p.0 * 4.).floor() as i32, (p.1 * 4.).round() as i32, (p.2 * 4.).floor() as i32)).collect();
        let solid: Vec<Block> = g.w.iter().filter(|b| !opens(b) && !matches!(b.kind, Kind::Door | Kind::Vault)).copied().collect();
        let shut: Vec<Block> = solid.iter().copied().chain(g.doors.iter().map(|d| d.shut)).collect();
        let mut out = vec![];
        for (n, lo, hi, doors, all) in looks[0].rooms(&free[0]) {
            let mid = (lo + hi) * 0.5;
            // Roofs and ledges under the open sky are no rooms, nor is the scenery around the district.
            let Some(z) = g.zone_at(mid + Y * 0.5).filter(|z| z.open < 0.5) else { continue };
            let known = |p: V| (-1..=1).any(|i| (-1..=1).any(|k| (-3..=0).any(|j| saved.contains(&((p.0 * 4.).floor() as i32 + i, (p.1 * 4.).round() as i32 + j, (p.2 * 4.).floor() as i32 + k)))));
            if all.iter().any(|p| known(*p)) { continue; }
            // A leap from a ledge: free on the way out, and down there a place that leads on.
            let leaps = |p: &V| {
                let around: Vec<Block> = shut.iter().filter(|b| (b.p - *p).abs().0 < b.h.0 + 4. && (b.p - *p).abs().2 < b.h.2 + 4.).copied().collect();
                (0..16).any(|a| {
                    let way = V((a as f32 * 0.3927).cos(), 0., (a as f32 * 0.3927).sin());
                    let there = *p + way * 3.2;
                    let below = around.iter().filter(|b| b.top() < p.1 + 0.3 && b.holds(V(there.0, b.p.1, there.2))).map(|b| b.top()).fold(f32::MIN, f32::max);
                    (0.5..DROP).contains(&(p.1 - below)) && known(V(there.0, below, there.2))
                        && (0..9).all(|k| !around.iter().any(|b| b.overlaps(bounds(*p + way * (k as f32 * 0.4) + Y * 0.3, LOW))))
                })
            };
            if all.iter().step_by(1 + all.len() / 100).any(leaps) { continue; }
            // Could somebody Glitch in, through a gap however narrow? Hollow spaces behind the walls
            // see nothing of the places where one walks.
            let outside: Vec<V> = saved.iter().map(|q| V(q.0 as f32 * 0.25, q.1 as f32 * 0.25, q.2 as f32 * 0.25)).filter(|q| (*q - mid).len() < 17.).collect();
            let solid: Vec<Block> = solid.iter().filter(|b| (b.p - mid).abs().0 < b.h.0 + 17. && (b.p - mid).abs().2 < b.h.2 + 17.).copied().collect();
            let gap = all.iter().step_by(1 + all.len() / 15).any(|p| outside.iter().step_by(1 + outside.len() / 500).any(|q| {
                [0.1, 0.9].iter().any(|h| {
                    let (from, to) = (*q + Y * 0.9, *p + Y * *h);
                    wall(&solid, from, (to - from).unit()) > (to - from).len()
                })
            }));
            if !gap { continue; }
            out.push(format!("{}: {n} places, x {:.1} {:.1}  y {:.1} {:.1}  z {:.1} {:.1}  doors {doors:?}", z.name, lo.0, hi.0, lo.1, hi.1, lo.2, hi.2));
        }
        out
    }

    #[test]
    fn no_room_is_a_trap_for_somebody_with_empty_hands() {
        let g = Game::new();
        let found = traps(&g, &|d, p| d.lock == Lock::Free || d.inside(p));
        assert!(found.is_empty(), "no way out of\n{}", found.join("\n"));
        // The search is worth something: without the releases it finds the cells and the penthouse.
        let before = traps(&g, &|d, _| d.lock == Lock::Free).join("\n");
        for place in ["NEURAL LABS", "PENTHOUSE", "SERVICE LOBBY"] {
            assert!(before.contains(place), "{place} is not among\n{before}");
        }
    }

    const W: usize = 26;
    const F: usize = 9;

    /// The real place without its people, seen by somebody with ten fingers and no card.
    fn alone() -> Game {
        let mut g = Game::new();
        (g.menu, g.card) = (false, false);
        g.guards.truncate(1);
        g.cams.clear();
        g
    }
    fn hold(g: &mut Game, key: usize, seconds: f32) {
        let keys = keys::Keys::default();
        let mut down = [0; 512];
        if key > 0 {
            down[key] = 1;
            g.key(keys.heard(key as i32, g));
        }
        let held = keys.held(&down, 0);
        for _ in 0..(seconds * 120.) as usize {
            g.tick(1. / 120., &held);
        }
    }
    /// Stand on this side of a door, one metre from it, and look at it.
    fn before(g: &mut Game, i: usize, side: V) {
        let d = &g.doors[i];
        let foot = d.shut.p - Y * d.shut.h.1;
        g.b = body(foot + side * 1.2 + Y * 0.02);
        let to = d.shut.p - g.eye();
        (g.yaw, g.pitch) = ((side.0 * -1.).atan2(side.2), to.unit().1.asin().min(0.));
    }
    fn walked_out(g: &mut Game, i: usize) -> bool {
        let (p, out) = (g.doors[i].shut.p, g.doors[i].inner * -1.);
        hold(g, W, 1.4);
        (g.b.p - p).dot(out) > 0.4
    }

    #[test]
    fn from_inside_every_locked_door_opens_with_the_use_key() {
        let locked: Vec<usize> = (0..level().doors.len()).filter(|&i| !matches!(level().doors[i].lock, Lock::Free | Lock::Shaft)).collect();
        assert!(locked.len() > 20);
        // As built, then with everything dark, then from a save.
        for how in ["as built", "in the dark", "after loading"] {
            for &i in &locked {
                let mut g = alone();
                let inner = g.doors[i].inner;
                let at = g.doors[i].shut.p;
                assert!(inner != O, "the door at {at:?} has no inner side");
                g.generator = how != "in the dark";
                before(&mut g, i, inner * -1.);
                if how == "as built" {
                    g.interact();
                    assert_eq!(g.doors[i].hold, 0., "the door at {at:?} opened from outside");
                }
                if how == "after loading" {
                    g = Game::new();
                    (g.menu, g.card) = (false, false);
                    g.guards.iter_mut().for_each(|g| g.hp = 0);
                }
                before(&mut g, i, inner);
                hold(&mut g, 0, 0.2);
                if how == "after loading" {
                    g.sounds.clear();
                    g = store::decode(&store::encode(&g)).expect("the save is refused");
                }
                assert_eq!(g.target_use(), Some(Use::Door(i)), "nothing to use at {at:?}, {how}");
                assert_eq!(g.use_label(Use::Door(i)), "EMERGENCY RELEASE");
                hold(&mut g, F, 1.);
                assert!(walked_out(&mut g, i), "still inside of {at:?}, {how}: {:?} {}", g.b.p, g.msg);
            }
        }
    }

    #[test]
    fn whoever_locks_himself_into_a_released_cell_gets_out_again() {
        let mut g = alone();
        let cells: Vec<usize> = (0..g.doors.len()).filter(|&i| g.doors[i].lock == Lock::Cell).collect();
        let terminal = level().devices.iter().position(|d| d.kind == Gadget::Cells).unwrap();
        g.b = body(level().devices[terminal].p - Y * 1.3 - X);
        g.b.p.0 = -10.4;
        (g.yaw, g.pitch) = (90., -10.);
        g.yaw = 90_f32.to_radians();
        g.pitch = -0.2;
        hold(&mut g, 0, 0.1);
        assert_eq!(g.target_use(), Some(Use::Device(terminal)));
        hold(&mut g, F, 1.);
        // They stay open, however long one looks around.
        hold(&mut g, 0, 130.);
        for &i in &cells {
            assert!(g.doors[i].open == 1., "a cell has closed again");
            { let side = g.doors[i].inner; before(&mut g, i, side); }
            hold(&mut g, F, 1.);
            assert!(g.doors[i].open == 0., "the door does not close with USE");
            hold(&mut g, 0, 5.);
            hold(&mut g, F, 1.);
            assert!(walked_out(&mut g, i), "locked in: {:?} {}", g.b.p, g.msg);
        }
    }

    #[test]
    fn a_crate_in_the_doorway_keeps_nobody_in() {
        let mut g = alone();
        let i = g.doors.iter().position(|d| d.lock == Lock::Cell).unwrap();
        let (foot, inner) = (g.doors[i].shut.p - Y * g.doors[i].shut.h.1, g.doors[i].inner);
        g.boxes = vec![body(foot - inner * 0.75), body(foot - inner * 0.75 + Y * 1.12)];
        before(&mut g, i, inner);
        hold(&mut g, F, 1.);
        let mut out = false;
        for turn in 0..8 {
            // The upper one first, then the lower one.
            g.pitch = if turn < 3 { 0. } else { -0.5 };
            hold(&mut g, F, 0.5);
            out |= walked_out(&mut g, i);
        }
        assert!(out, "two crates are a lock: {:?}, {:?}", g.b.p, g.boxes.iter().map(|b| b.p).collect::<Vec<_>>());
    }

    #[test]
    fn a_lift_without_power_lets_its_passenger_out_on_the_next_storey() {
        for (from, to) in [(3, 2), (1, 2), (5, 1)] {
            let mut g = alone();
            let cab = g.lifts[0].block;
            let slab = g.w[cab];
            g.b = body(V(slab.p.0, slab.top(), slab.p.2));
            g.lifts[0].goal = from;
            hold(&mut g, 0, 9.);
            g.lifts[0].goal = to;
            // Somewhere between two storeys everything goes dark.
            while { let y = g.w[cab].top(); g.lifts[0].stops.iter().any(|s| (s - y).abs() < 1.) } {
                hold(&mut g, 0, 0.05);
            }
            g.generator = false;
            hold(&mut g, 0, 12.);
            let top = g.w[cab].top();
            assert!(g.lifts[0].stops.iter().any(|s| (s - top).abs() < 0.01), "it hangs at {top}");
            (g.yaw, g.pitch) = (std::f32::consts::PI, 0.);
            hold(&mut g, W, 1.6);
            assert!(g.b.p.2 > -65.8, "still in the cab: {:?}, {}", g.b.p, g.msg);
        }
    }

    #[test]
    fn nobody_is_locked_or_crushed_in_the_shaft() {
        let mut g = alone();
        // At the bottom, with the cab above.
        g.b = body(V(16., UNDER, -68.));
        g.yaw = std::f32::consts::PI;
        g.pitch = 0.;
        hold(&mut g, 0, 0.5);
        let i = g.doors.iter().position(|d| d.lock == Lock::Shaft && d.shut.p.1 < 0.).unwrap();
        // The cab comes down on whoever stands there: it has to leave him alive and able to go.
        g.lifts[0].goal = 0;
        hold(&mut g, 0, 6.);
        assert!(g.hp > 0., "crushed");
        g.yaw = std::f32::consts::PI;
        { let side = g.doors[i].inner; before(&mut g, i, side); }
        hold(&mut g, F, 1.2);
        assert!(walked_out(&mut g, i), "still in the shaft: {:?}, {}", g.b.p, g.msg);
    }

    #[test]
    fn freed_subjects_and_guards_open_from_inside_too() {
        let g = Game::new();
        for (role, freed, gets) in [(Role::Guard, false, true), (Role::Civilian, false, true), (Role::Subject, true, true), (Role::Subject, false, false)] {
            let mut g = alone();
            let i = g.doors.iter().position(|d| d.lock == Lock::Cell).unwrap();
            let who = g.guards.len();
            let mut one = Game::new().guards.remove(1);
            let d = &g.doors[i];
            let foot = d.shut.p - Y * d.shut.h.1;
            one.b = body(foot + d.inner * 1.);
            (one.role, one.freed) = (role, freed);
            one.path = vec![foot - d.inner * 2.];
            g.guards.push(one);
            g.b.p = V(0., 10., -40.);
            g.move_door(i, 0.1);
            assert_eq!(g.doors[i].open > 0., gets, "{role:?}, freed {freed}, number {who}");
        }
        assert!(g.guards.iter().any(|g| g.role == Role::Subject));
    }
}
