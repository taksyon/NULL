//! The big ventilation system of the tower: ways above and between the storeys.
//!
//! level.rs hangs a net of ducts, girders and trays under every ceiling, all with
//! their top at the same height (`DECK`). This file adds what makes a road of it:
//!
//! * `RISERS`: upright shafts with a ledge every metre and a half, left and right in
//!   turn. Climb from ledge to ledge, or Glitch. Every storey has a doorway at the
//!   floor and a hatch at the height of the ducts.
//! * `TUNNELS`: ducts to crawl through on the inside, right across the big halls. The
//!   letters of `plan` say what each section looks like, see `TUNNELS`.
//! * `CABINETS`: switch cabinets to step on, so that nobody needs Flux to get up.
//!
//! `build` turns the tables into solids for the simulation. sheetmetal.rs draws
//! the same pieces, so what you see is what you touch. All solids are of the kind
//! `Fitting`: metal underfoot, and never floor for a patrol.
use super::*;
use crate::level::{Form, Lamp, Level, DECK, FLOOR, UNDER};

/// An upright shaft, outer measures. The ledges lie at its west and east end.
pub struct Riser {
    pub x: (f32, f32),
    pub z: (f32, f32),
    /// Heights of the storeys it serves, lowest first.
    pub from: usize,
    pub to: usize,
    /// It begins in the undercity, on top of the machine that blows into it.
    pub deep: bool,
    /// Which way the hatches at duct height look: -1 north, 1 south.
    pub hatch: f32,
    /// Which way the doorways at floor height look.
    pub door: f32,
    /// Only a frame with some panels left, open to the hall it hangs in.
    pub cage: bool,
}
pub const RISERS: &[Riser] = &[
    // South-west corner of the halls, from the generators up to the garden. It passes
    // through the floors, and its hatches open onto the duct along the inner wall.
    Riser { x: (-17.85, -16.25), z: (-44.28, -43.2), from: 0, to: 4, deep: true, hatch: -1., door: 1., cage: false },
    // In the north-west of the atrium. Its hatches lead over the gallery to the duct
    // along the corridor.
    Riser { x: (-4.55, -2.95), z: (-57.95, -56.87), from: 0, to: 4, deep: false, hatch: -1., door: -1., cage: true },
];

/// A duct to crawl through, along X, in the middle between two crossing lines.
pub struct Tunnel {
    pub storey: usize,
    pub x: (f32, f32),
    pub z: f32,
    /// One letter for each section, from west to east:
    /// `=` closed, `w` side panels missing, `g` a grate to look down through,
    /// `o` bottom panel missing: a way down (a ledge remains to get past it).
    pub plan: &'static str,
}
pub const TUNNELS: &[Tunnel] = &[
    // Lobby, behind the scanner gates and over the post of the Enforcer.
    Tunnel { storey: 0, x: (-8.8, -0.2), z: -41.9, plan: "=gwo=g=" },
    Tunnel { storey: 0, x: (0.2, 8.8), z: -41.9, plan: "=gog=w=" },
    // Offices, over the way between the desks.
    Tunnel { storey: 1, x: (-8.64, -0.36), z: -40.2, plan: "=ow=gw=" },
    Tunnel { storey: 1, x: (0.36, 8.64), z: -40.2, plan: "=wg=go=" },
    // Extraction theatre, along the row of beds.
    Tunnel { storey: 2, x: (-8.4, -0.6), z: -41.2, plan: "=gwo=g" },
    Tunnel { storey: 2, x: (0.6, 8.4), z: -41.2, plan: "=og=wg" },
    // Archive, over the server aisles.
    Tunnel { storey: 3, x: (-8.64, -0.36), z: -39.7, plan: "=go=wg=" },
    Tunnel { storey: 3, x: (0.36, 8.64), z: -39.7, plan: "=gw=og=" },
];
/// Outer half width of a tunnel, and its height inside.
pub const HALF: f32 = 0.66;
pub const ROOM: f32 = 1.12;
const SHEET: f32 = 0.04;
/// Thick enough that nobody walks upright below the next ledge and falls off their own.
const LEDGE: f32 = 0.14;
/// A deep shaft stands on the ventilation machine in the undercity: height of its foot
/// above the floor there. One jump leads in, whatever the run-up.
const FOOT: f32 = 1.32;

/// Something to step on below the ducts: storey, x, z.
pub const CABINETS: &[(usize, f32, f32)] = &[(0, 17.1, -43.9), (1, 17.1, -43.9), (2, 17.1, -43.9), (3, 17.1, -43.9), (4, 17.1, -43.9)];
/// Pieces of duct that join the shafts to the net: storey, x from and to, z from and to.
const JOINTS: &[(usize, f32, f32, f32, f32)] = &[
    (3, -17.8, -15.4, -45.54, -44.28),
    (4, -17.8, -15.4, -45.54, -44.28),
    (4, 15.9, 17.8, -45.54, -44.32),
    (0, -4.55, -2.95, -60.75, -57.95),
    (1, -4.55, -2.95, -60.75, -57.95),
    (2, -4.55, -2.95, -60.75, -57.95),
    (3, -4.55, -2.95, -60.75, -57.95),
    (4, -4.55, -2.95, -60.75, -57.95),
];

/// What a piece is, for the eye.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    /// Side, top or bottom of a duct.
    Sheet,
    /// Something to stand on inside a shaft. The lip is at +X or -X.
    Ledge(f32),
    /// A bar of a grate.
    Bar,
    /// Corner post of a cage.
    Post,
}
pub struct Piece {
    pub low: V,
    pub high: V,
    pub part: Part,
}

impl Riser {
    /// Heights of the ledges from the bottom up, and the side each is on (-1 west).
    pub fn ledges(&self) -> Vec<(f32, f32)> {
        let mut out = Vec::new();
        let mut side = if self.deep { -1. } else { 1. };
        let mut add = |y: f32| {
            out.push((y, side));
            side = -side;
        };
        if self.deep {
            add(UNDER + FOOT);
            add(UNDER + DECK);
            add(-1.34);
        }
        for i in self.from..=self.to {
            let y = FLOOR[i];
            // The hatch of a high storey lies a hand above the duct, or the
            // last step up to the next floor would be too high to reach.
            let hatch = if i == 0 || i == self.to { DECK } else { DECK + 0.13 };
            // A cage that stands on the ground needs no lowest ledge.
            add(y);
            add(y + hatch * 0.5);
            add(y + hatch);
        }
        out
    }
    /// Lowest and highest point.
    pub fn span(&self) -> (f32, f32) {
        let low = if self.deep { UNDER + FOOT - LEDGE } else { FLOOR[self.from] };
        (low, FLOOR[self.to] + if self.to == 0 { 4.3 } else { 4.6 })
    }
    /// The opening it needs in a floor.
    pub fn hole(&self) -> [f32; 4] {
        [self.x.0, self.x.1, self.z.0, self.z.1]
    }
    /// Openings of the wall that looks north (-1) or south (1): height from and to.
    pub fn openings(&self, side: f32) -> Vec<(f32, f32)> {
        let mut out = Vec::new();
        // The deep end: north to the catwalk, south to the floor of the generator hall.
        if self.deep && side == self.hatch {
            out.push((UNDER + DECK, UNDER + DECK + 1.3));
        }
        if self.deep && side == self.door {
            out.push((UNDER + FOOT, UNDER + FOOT + 1.4));
        }
        for &y in &FLOOR[self.from..=self.to] {
            if side == self.door {
                // Into a cage one vaults over the rail of the gallery: that needs more height.
                out.push((y, y + if self.cage { 2.6 } else { 2.05 }));
            }
            if side == self.hatch {
                out.push((y + DECK, y + DECK + 1.25));
            }
        }
        out
    }
    fn pieces(&self, out: &mut Vec<Piece>) {
        let ((x0, x1), (z0, z1), (low, high)) = (self.x, self.z, self.span());
        let mut add = |part, low, high| out.push(Piece { part, low, high });
        let mid = (x0 + x1) * 0.5;
        for (y, side) in self.ledges() {
            if y == low {
                continue;
            }
            let (a, b) = if side < 0. { (x0 + SHEET, mid) } else { (mid, x1 - SHEET) };
            add(Part::Ledge(-side), V(a, y - LEDGE, z0 + SHEET), V(b, y, z1 - SHEET));
        }
        // North and south.
        for (side, a, b) in [(-1., z0, z0 + SHEET), (1., z1 - SHEET, z1)] {
            let mut y = low;
            for (from, to) in self.openings(side).into_iter().chain([(high, high)]) {
                // The south of a cage has lost every other panel.
                if self.cage && side != self.hatch {
                    continue;
                }
                if from - y > 0.01 {
                    add(Part::Sheet, V(x0, y, a), V(x1, from, b));
                }
                y = to;
            }
            if self.cage && side != self.hatch {
                for i in self.from..self.to {
                    add(Part::Sheet, V(x0, FLOOR[i] + 2.2, a), V(x1, FLOOR[i] + 3.4, b));
                }
            }
        }
        // West and east: always closed, so nobody falls out while climbing.
        for (a, b) in [(x0, x0 + SHEET), (x1 - SHEET, x1)] {
            add(Part::Sheet, V(a, low, z0 + SHEET), V(b, high, z1 - SHEET));
        }
        if self.cage {
            for x in [x0 - 0.03, x1 - 0.03] {
                for z in [z0 - 0.02, z1 - 0.04] {
                    add(Part::Post, V(x, low, z), V(x + 0.06, high, z + 0.06));
                }
            }
        }
    }
}

impl Tunnel {
    pub fn floor(&self) -> f32 {
        FLOOR[self.storey] + DECK
    }
    pub fn section(&self) -> f32 {
        (self.x.1 - self.x.0) / self.plan.len() as f32
    }
    fn pieces(&self, out: &mut Vec<Piece>) {
        let (y, long) = (self.floor(), self.section());
        let (z0, z1) = (self.z - HALF, self.z + HALF);
        let mut add = |part, low, high| out.push(Piece { part, low, high });
        for (i, what) in self.plan.chars().enumerate() {
            let (a, b) = (self.x.0 + long * i as f32, self.x.0 + long * (i + 1) as f32);
            add(Part::Sheet, V(a, y + ROOM, z0), V(b, y + ROOM + SHEET, z1));
            for (p, q) in [(z0, z0 + SHEET), (z1 - SHEET, z1)] {
                if what == 'w' {
                    // The lower edge is still there: enough to hide behind.
                    add(Part::Sheet, V(a, y, p), V(b, y + 0.24, q));
                } else {
                    add(Part::Sheet, V(a, y, p), V(b, y + ROOM, q));
                }
            }
            match what {
                'o' => {
                    add(Part::Sheet, V(a, y - SHEET, z0), V(b, y, z0 + 0.36));
                }
                'g' => {
                    let n = (long / 0.16).round() as i32;
                    for k in 0..n {
                        let x = a + long * (k as f32 + 0.5) / n as f32;
                        add(Part::Bar, V(x - 0.014, y - 0.035, z0), V(x + 0.014, y, z1));
                    }
                }
                _ => add(Part::Sheet, V(a, y - SHEET, z0), V(b, y, z1)),
            }
        }
    }
}

/// Every solid piece of the system.
pub fn pieces() -> Vec<Piece> {
    let mut out = Vec::new();
    RISERS.iter().for_each(|r| r.pieces(&mut out));
    TUNNELS.iter().for_each(|t| t.pieces(&mut out));
    out
}

/// Add everything to the level.
pub fn build(l: &mut Level) {
    for p in pieces() {
        l.solid(Kind::Fitting, p.low, p.high);
    }
    for &(i, x0, x1, z0, z1) in JOINTS {
        let y = FLOOR[i] + DECK;
        l.solid(Kind::Duct, V(x0, y - 0.3, z0), V(x1, y, z1));
    }
    // From the bottom hatch in the undercity over to the catwalk.
    l.solid(Kind::Duct, V(-17.8, UNDER + DECK - 0.22, -45.), V(-16.25, UNDER + DECK, -44.28));
    for &(i, x, z) in CABINETS {
        let y = FLOOR[i];
        l.solid(Kind::Machine, V(x - 0.5, y, z - 0.34), V(x + 0.5, y + 1.3, z + 0.34));
    }
    // A weak work light in every doorway. It shows the way in and leaves the ducts dark.
    for r in RISERS {
        let z = if r.door < 0. { r.z.0 } else { r.z.1 };
        let storeys = [Circuit::Lobby, Circuit::Offices, Circuit::Labs, Circuit::Archive, Circuit::Garden];
        let mut doors: Vec<(f32, f32, Circuit)> = (r.from..=r.to).map(|i| (FLOOR[i], 1.98, storeys[i])).collect();
        if r.deep {
            doors.push((UNDER, FOOT + 1.33, Circuit::Station));
        }
        for (floor, up, circuit) in doors {
            let p = V((r.x.0 + r.x.1) * 0.5, floor + up, z + r.door * 0.05);
            l.lamps.push(Lamp {
                p,
                color: 0xffa640,
                reach: 3.4,
                power: 0.5,
                circuit,
                min: V(p.0 - 2.5, floor - 0.3, p.2 - 2.5),
                max: V(p.0 + 2.5, p.1 + 0.62, p.2 + 2.5),
                form: Form::Glow,
                flicker: 0.,
            });
        }
    }
}
use crate::level::Circuit;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::level;
    fn lone() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.clear();
        g
    }
    fn free(p: V, size: V) -> bool {
        !level().w.iter().any(|b| b.overlaps(bounds(p + Y * 0.002, size)))
    }
    /// From the lowest ledge to the garden with nothing but jumping.
    #[test]
    fn risers_can_be_climbed_without_flux() {
        for r in RISERS {
            let (z, mid) = ((r.z.0 + r.z.1) * 0.5, (r.x.0 + r.x.1) * 0.5);
            let ledges = r.ledges();
            let mut g = lone();
            g.energy = 0.;
            g.b = body(V(mid + ledges[0].1 * 0.38, ledges[0].0, z));
            g.b.ground = true;
            for pair in ledges.windows(2) {
                let ((from, side), (to, _)) = (pair[0], pair[1]);
                assert!((1.0..1.9).contains(&(to - from)), "step of {} at {from}", to - from);
                g.yaw = -side * std::f32::consts::FRAC_PI_2;
                let mut keys = [0; 512];
                for t in 0..360 {
                    g.energy = 0.;
                    keys[26] = (g.b.p.1 < to - 0.01) as u8;
                    keys[44] = (keys[26] == 1 && t > 20) as u8;
                    g.tick(1. / 120., &keys);
                }
                assert!((g.b.p.1 - to).abs() < 0.02, "stuck at {:?} on the way to {to}", g.b.p);
            }
        }
    }
    /// Every ledge has room for a crouched body, and every hatch leads outside.
    #[test]
    fn risers_have_room_and_open_onto_the_ducts() {
        for r in RISERS {
            let (z, mid) = ((r.z.0 + r.z.1) * 0.5, (r.x.0 + r.x.1) * 0.5);
            for (y, side) in r.ledges() {
                assert!(free(V(mid + side * 0.4, y, z), LOW), "no room at {y}");
            }
            for i in r.from..=r.to {
                let y = FLOOR[i];
                // Out of the hatch, onto the net.
                let (_, side) = *r.ledges().iter().find(|l| (l.0 - y - DECK).abs() < 0.2).unwrap();
                for step in 0..12 {
                    let out = V(mid + side * 0.4, y + DECK + 0.14, z + r.hatch * step as f32 * 0.09);
                    assert!(free(out, LOW), "hatch of storey {i} is blocked at {out:?}");
                }
            }
        }
    }
    /// A crawl from one end of each tunnel to the other, without falling out.
    #[test]
    fn tunnels_can_be_crawled_from_end_to_end() {
        for t in TUNNELS {
            let mut g = lone();
            // Along the side where the floor is always there.
            g.b = body(V(t.x.0 - 0.1, t.floor() + 0.01, t.z - HALF + SHEET + 0.32));
            g.crouch = true;
            g.low = 1.;
            g.yaw = std::f32::consts::FRAC_PI_2;
            let mut keys = [0; 512];
            keys[26] = 1;
            keys[224] = 1;
            for _ in 0..120 * 12 {
                if g.b.p.0 < t.x.1 {
                    g.tick(1. / 120., &keys);
                }
            }
            assert!(g.b.p.0 >= t.x.1 - 0.01, "stuck at {:?}", g.b.p);
            assert!((g.b.p.1 - t.floor()).abs() < 0.02, "fell to {:?}", g.b.p);
        }
    }
    /// Where the bottom is missing, a body fits through, and lands on something flat
    /// well below.
    #[test]
    fn missing_panels_are_a_way_down() {
        for t in TUNNELS {
            for (i, _) in t.plan.chars().enumerate().filter(|(_, c)| *c == 'o') {
                let p = V(t.x.0 + t.section() * (i as f32 + 0.5), 0., t.z + HALF - SHEET - 0.4);
                for k in 0..10 {
                    let y = t.floor() + 0.02 - k as f32 * 0.12;
                    assert!(free(V(p.0, y, p.2), LOW), "blocked below {:?} at {y}", p);
                }
            }
        }
    }
    /// Really dropping out of an opening: down to the hall, alive and not wedged.
    #[test]
    fn a_body_falls_out_of_every_opening() {
        for t in TUNNELS {
            for (i, _) in t.plan.chars().enumerate().filter(|(_, c)| *c == 'o') {
                let mut g = lone();
                g.b = body(V(t.x.0 + t.section() * (i as f32 + 0.5), t.floor() + 0.01, t.z - HALF + SHEET + 0.32));
                (g.crouch, g.low) = (true, 1.);
                // Turned south, away from the ledge that is left.
                g.yaw = std::f32::consts::PI;
                let mut keys = [0; 512];
                for k in 0..240 {
                    keys[26] = (k < 60) as u8;
                    keys[224] = keys[26];
                    g.tick(1. / 120., &keys);
                }
                assert!(g.b.ground && g.b.p.1 < t.floor() - 1.2, "storey {}: hangs at {:?}", t.storey, g.b.p);
                assert!(g.hp > 0.);
            }
        }
    }
    /// From the gallery over its rail into the cage, on every storey above the lobby.
    #[test]
    fn the_cage_is_entered_over_the_rail() {
        let r = &RISERS[1];
        for i in 1..=4 {
            let y = FLOOR[i];
            let side = r.ledges().iter().find(|l| (l.0 - y).abs() < 0.01).unwrap().1;
            let mut g = lone();
            g.energy = 0.;
            g.b = body(V((r.x.0 + r.x.1) * 0.5 + side * 0.4, y, r.z.0 - 1.8));
            g.b.ground = true;
            g.yaw = std::f32::consts::PI;
            let mut keys = [0; 512];
            for t in 0..360 {
                keys[26] = (g.b.p.2 < r.z.0 + 0.4) as u8;
                keys[44] = (keys[26] == 1 && t % 40 > 5) as u8;
                g.tick(1. / 120., &keys);
            }
            assert!(g.b.p.2 > r.z.0 && (g.b.p.1 - y).abs() < 0.05, "storey {i}: ended at {:?}", g.b.p);
        }
    }
    /// From the floor of the generator hall into the shaft with one jump, wherever one
    /// jumps and from anywhere in front of the missing panel.
    #[test]
    fn the_deep_shaft_is_entered_from_the_floor() {
        let r = &RISERS[0];
        let mid = (r.x.0 + r.x.1) * 0.5;
        for (x, press) in [(mid - 0.4, 0), (mid - 0.1, 25), (mid, 60), (mid + 0.2, 40), (mid + 0.42, 90)] {
            let mut g = lone();
            g.b = body(V(x, UNDER, r.z.1 + 1.6));
            g.b.ground = true;
            let mut keys = [0; 512];
            for t in 0..360 {
                g.energy = 0.;
                let inside = g.b.p.2 < r.z.1 - 0.3 && g.b.p.1 > UNDER + FOOT - 0.1;
                keys[26] = !inside as u8;
                keys[44] = (!inside && t > press) as u8;
                g.tick(1. / 120., &keys);
            }
            assert!((g.b.p.1 - UNDER - FOOT).abs() < 0.03 && g.b.p.2 < r.z.1, "from x {x}: ended at {:?}", g.b.p);
        }
    }
    /// The whole system hangs above everybody's head, and no patrol walks on it.
    #[test]
    fn nobody_patrols_the_airways() {
        let l = level();
        for p in pieces() {
            let grown = Block { p: (p.low + p.high) * 0.5, h: (p.high - p.low) * 0.5 + V(0.1, 0., 0.1), kind: Kind::Body };
            let on = l.nav.nodes.iter().find(|n| (**n + Y * 0.01).1 >= grown.top() - 0.02 && grown.overlaps(bounds(**n - Y * 0.05, V(0.05, 0.1, 0.05))));
            assert!(on.is_none(), "a patrol could stand on {:?}", on);
        }
        for t in TUNNELS {
            assert!(DECK - 0.42 > 2.2);
            assert!(t.x.0 < t.x.1);
        }
    }
    /// Up from the floor with the help of a cabinet.
    #[test]
    fn cabinets_lead_up_to_the_ducts() {
        for &(i, x, z) in CABINETS {
            let mut g = lone();
            g.energy = 0.;
            g.b = body(V(x, FLOOR[i], z + 1.2));
            g.b.ground = true;
            g.yaw = 0.;
            let mut keys = [0; 512];
            for t in 0..600 {
                g.energy = 0.;
                keys[26] = (g.b.p.1 < FLOOR[i] + DECK - 0.01) as u8;
                keys[44] = (keys[26] == 1 && t % 40 > 5) as u8;
                g.tick(1. / 120., &keys);
            }
            assert!((g.b.p.1 - FLOOR[i] - DECK).abs() < 0.02, "storey {i}: ended at {:?}", g.b.p);
        }
    }
    /// In trouble anywhere in the halls: one Glitch from the floor to the height of the
    /// ducts, on every storey, with the reach everybody starts with.
    #[test]
    fn one_glitch_leads_up_from_every_hall() {
        for (i, &y) in FLOOR[..5].iter().enumerate() {
            for (from, lip) in [((-12.6, -39.2), (-12.6, -35.1)), ((3.4, -41.2), (3.4, -44.9)), ((12.4, -40.6), (12.4, -44.9)), ((-6.5, -59.6), (-6.5, -61.35))] {
                let mut g = lone();
                g.b = body(V(from.0, y, from.1));
                g.b.ground = true;
                let up = (0..60).any(|k| {
                    let to = V(lip.0, y + DECK - 0.3 + k as f32 * 0.02, lip.1) - g.eye();
                    let v = to.unit();
                    g.yaw = v.0.atan2(-v.2);
                    g.pitch = v.1.asin();
                    g.target().is_some_and(|p| (p.1 - y - DECK).abs() < 0.02)
                });
                assert!(up, "storey {i}, from {from:?} to {lip:?}");
            }
        }
    }
}
