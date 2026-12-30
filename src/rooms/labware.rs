//! How the furniture of the laboratories is built: cupboards and sinks, the fume hood, the chair
//! with its lamp and its wires, the scanner and its console.
//!
//! gear.rs says where each piece stands and which parts of it are solid. Everything here keeps to
//! those boxes, or stays above everybody's head.
use super::parts::*;
use super::*;
use level::plans::gear::{Unit, Gear, LOW, MODULE, TOP, UNITS};

pub fn build(b: &mut Builder) {
    for unit in UNITS {
        piece(b, unit);
    }
}
/// One of them, if it is described in this file.
pub fn piece(b: &mut Builder, unit: &Unit) {
    {
        let k = &mut bench(b, unit);
        match unit.what {
            Gear::Counter { plan, shelf } => {
                cupboards(k, plan, 0.62, TOP);
                trunking(k, plan, -0.31, TOP + 0.26);
                tiles(k, plan.len() as f32 * MODULE, if shelf { 1.46 } else { 1.30 });
                glasses(k, plan);
                if shelf {
                    shelves(k, plan.len() as f32 * MODULE);
                }
            }
            Gear::Low { plan } => cupboards(k, plan, 0.5, LOW),
            Gear::Island { plan } => {
                island(k, plan);
                still(k, V(1.3, TOP, 0.45));
            }
            Gear::Hood => hood(k),
            Gear::Fridge => fridge(k),
            Gear::Couch(state) => couch(k, state),
            Gear::Tower(kind) => tower(k, kind),
            Gear::Ring => ring(k),
            Gear::Console => console(k),
            Gear::Shield => shield(k),
            Gear::Curtain(wide) => curtain(k, wide),
            Gear::Stretcher => stretcher(k),
            Gear::Ramp(n) => ramp(k, n as i32),
            Gear::Washstand => washstand(k),
            Gear::Bottles => bottles(k),
            _ => {} // serverware.rs, custody.rs
        }
        k.b.fine = false;
    }
}

/// Fronts of cupboards have seen forty years of trolleys. A few were replaced since.
fn front(k: &Bench, i: i32) -> Paint {
    let tint = [0x7f8583, 0x7b817f, 0x838783, 0x7f8583, 0x6f7a7c][(k.dice(900 + i) * 5.) as usize % 5];
    plain(tint, 0.62)
}
/// A flat bar to pull at, upright or level.
fn pull(k: &mut Bench, mid: V, long: f32, upright: bool) {
    let way = if upright { Y } else { X };
    let across = V(1., 1., 0.) - way;
    k.b.fine = true;
    k.board(mid + Z * 0.026, way * long + across * 0.011 + Z * 0.009, 0.003, BRUSHED);
    let foot = |s: f32| (mid + way * (s * (long * 0.5 - 0.02)) + Z * 0.012, across * 0.009 + way * 0.009 + Z * 0.024, 0x7d8488, 2.5);
    k.blocks(prints::SMOOTH, &[foot(-1.), foot(1.)]);
    k.b.fine = false;
}

/// A row of cupboards after its plan (see [`Gear::Counter`]), with the worktop on them.
fn cupboards(k: &mut Bench, plan: &str, deep: f32, top: f32) {
    let w = plan.len() as f32 * MODULE;
    let f = deep * 0.5;
    let (low, high) = (0.1, top - 0.036);
    let tall = high - low;
    k.block(V(0., 0.05, -0.03), V(w, 0.1, deep - 0.11), DARK);
    let inside = plain(0x4b4f4d, 0.9);
    for (i, c) in plan.chars().enumerate() {
        let x = -w * 0.5 + (i as f32 + 0.5) * MODULE;
        let n = i as i32;
        let luck = k.dice(n + 40);
        let paint = front(k, n);
        let hollow = matches!(c, 'o' | 'k' | 'x' | 'D' | 's');
        if hollow {
            // Two sides, a back and a bottom.
            for s in [-1., 1.] {
                k.board(V(x + s * (MODULE * 0.5 - 0.009), low + tall * 0.5, -0.012), V(0.018, tall, deep - 0.05), 0.001, inside);
            }
            k.block(V(x, low + tall * 0.5, -f + 0.012), V(MODULE, tall, 0.01), inside);
            if c != 'k' {
                k.block(V(x, low + 0.009, -0.012), V(MODULE, 0.018, deep - 0.05), inside);
            }
        } else {
            k.board(V(x, low + tall * 0.5, -0.012), V(MODULE, tall, deep - 0.05), 0.001, inside);
        }
        let door = |k: &mut Bench, at: V, hinge: f32, open: f32| {
            // Hung on the side `hinge` points to.
            let edge = at + X * (hinge * (MODULE * 0.5 - 0.002));
            let mut d = k.part(edge, hinge * open, 0.);
            let mid = V(-hinge * (MODULE * 0.5 - 0.002), 0., 0.);
            d.board(mid, V(MODULE - 0.005, tall - 0.005, 0.019), 0.0025, paint);
            pull(&mut d, mid + V(-hinge * 0.235, tall * 0.5 - 0.15, 0.0095), 0.16, true);
        };
        match c {
            'd' => door(k, V(x, low + tall * 0.5, f - 0.0095), if luck < 0.5 { -1. } else { 1. }, 0.),
            'D' => {
                door(k, V(x, low + tall * 0.5, f - 0.0095), 1., 14. + 24. * luck);
                things_inside(k, x, (low + 0.018, tall), f, n);
            }
            't' => {
                let mut h = high - 0.0025;
                for (j, share) in [0.20, 0.33, 0.47].into_iter().enumerate() {
                    let each = tall * share;
                    // One of them did not close quite.
                    let out = if k.dice(n * 5 + j as i32) > 0.86 { 0.05 } else { 0. };
                    let mid = V(x, h - each * 0.5, f - 0.0095 + out);
                    k.board(mid, V(MODULE - 0.005, each - 0.005, 0.019), 0.0025, paint);
                    if out > 0. {
                        k.block(mid - V(0., 0.01, 0.05), V(MODULE - 0.05, each - 0.05, 0.08), inside);
                    }
                    pull(k, mid + V(0.09, each * 0.5 - 0.045, 0.0095), 0.2, false);
                    k.b.fine = true;
                    k.print(DRAWERS.cell(n as usize * 3 + j, 4, 4), mid + V(-0.18, each * 0.5 - 0.045, 0.0102), (0.09, 0.045));
                    k.b.fine = false;
                    h -= each;
                }
            }
            's' => {
                door(k, V(x, low + tall * 0.5 - 0.04, f - 0.0095), -1., 0.);
                sink(k, V(x, top, 0.015), f);
            }
            'x' | 'o' => {
                k.block(V(x, low + tall * 0.52, -0.02), V(MODULE - 0.04, 0.018, deep - 0.08), inside);
                things_inside(k, x, (low + 0.018, tall * 0.5), f, n);
                things_inside(k, x, (low + tall * 0.52 + 0.009, tall * 0.42), f, n + 3);
                if c == 'x' {
                    // The hinges are still there.
                    for h in [0.12, tall - 0.12] {
                        k.block(V(x - MODULE * 0.5 + 0.03, low + h, f - 0.03), V(0.02, 0.05, 0.04), ZINC);
                    }
                }
            }
            _ => {}
        }
    }
    // The worktop, in one piece between two sinks.
    let mut from = 0;
    let letters: Vec<char> = plan.chars().collect();
    for i in 0..=letters.len() {
        if i == letters.len() || letters[i] == 's' {
            if i > from {
                let (a, b) = (-w * 0.5 + from as f32 * MODULE, -w * 0.5 + i as f32 * MODULE);
                let lap = |end: bool| if end { 0.012 } else { 0. };
                let (a, b) = (a - lap(from == 0), b + lap(i == letters.len()));
                k.board(V((a + b) * 0.5, top - 0.018, 0.006), V(b - a, 0.036, deep + 0.012), 0.004, RESIN);
            }
            from = i + 1;
        }
    }
    k.board(V(0., top + 0.04, -f + 0.008), V(w, 0.08, 0.016), 0.003, RESIN);
}
/// White tiles where it splashes. The ones by the sink are the newest.
fn tiles(k: &mut Bench, w: f32, to: f32) {
    let (a, b) = (k.at(-w * 0.5, TOP + 0.08, -0.31), k.at(w * 0.5, to, -0.302));
    k.b.slab(least(a, b), most(a, b), Paint(TILES, 0x8b918c, 0.55));
}
/// Glass that is in use, and glass that dries on pegs above the sink.
fn glasses(k: &mut Bench, plan: &str) {
    let w = plan.len() as f32 * MODULE;
    k.b.fine = true;
    for (i, c) in plan.chars().enumerate() {
        let x = -w * 0.5 + (i as f32 + 0.5) * MODULE;
        let luck = k.dice(i as i32 + 330);
        if c == 's' {
            k.board(V(x + 0.02, 1.27, -0.292), V(0.46, 0.34, 0.012), 0.004, plain(0x8d918d, 0.5));
            for j in 0..12 {
                let (u, h) = (x - 0.16 + 0.12 * (j % 4) as f32, 1.39 - 0.11 * (j / 4) as f32);
                k.pin(V(u, h, -0.286), V(u, h + 0.03, -0.225), 0.004, plain(0x8d918d, 0.5));
                if k.dice(j + 900) < 0.55 {
                    // Upside down, still wet.
                    let mut g = k.part(V(u, h + 0.10, -0.20), 0., 160.);
                    g.blown(O, &[(0.030, 0.), (0.036, 0.005), (0.034, 0.018), (0.012, 0.072), (0.012, 0.10)], 12);
                }
            }
        } else if c != 'k' && luck < 0.62 {
            let tints = [0x3a2a12, 0x1e3a3e, 0x5a2a1a, 0x4a4a42];
            for j in 0..2 + (luck * 6.) as usize {
                let (d, e) = (k.dice(i as i32 * 9 + j as i32), k.dice(i as i32 * 13 + j as i32 + 50));
                let at = V(x - 0.22 + 0.44 * d, TOP, -0.17 + 0.16 * e);
                k.flask(at, (d * 40.) as usize, 0.15 + 0.5 * e, tints[(e * 40.) as usize % 4]);
            }
        }
    }
    k.b.fine = false;
}
/// Two stands, a boiling flask, a cooler and a flask that catches what drips: about 1 m wide.
fn still(k: &mut Bench, foot: V) {
    let mut s = k.part(foot, 0., 0.);
    s.b.fine = true;
    for (x, tall) in [(-0.30, 0.46), (0.16, 0.40)] {
        s.board(V(x, 0.008, -0.06), V(0.13, 0.016, 0.20), 0.004, IRON);
        s.pin(V(x, 0.01, -0.12), V(x, tall, -0.12), 0.005, BRUSHED);
        s.block(V(x, tall * 0.62, -0.12), V(0.022, 0.03, 0.022), ZINC);
        s.pin(V(x, tall * 0.62, -0.115), V(x, tall * 0.62, 0.), 0.004, BRUSHED);
    }
    // The burner below the round flask, on a tripod.
    s.lathe(V(-0.30, 0.016, 0.), &[(0.035, 0.), (0.030, 0.01), (0.008, 0.018), (0.008, 0.10), (0.010, 0.105)], metal(0x8f7c4e, 0.4), 12);
    s.hoop(V(-0.30, 0.15, 0.), (X, Z), 0.05, 0.003, IRON);
    s.blown(V(-0.30, 0.15, 0.), &[(0.012, 0.0), (0.040, 0.012), (0.056, 0.050), (0.040, 0.090), (0.014, 0.108), (0.013, 0.20), (0.015, 0.205)], 16);
    s.lathe(V(-0.30, 0.152, 0.), &[(0.010, 0.), (0.037, 0.012), (0.051, 0.045), (0.0, 0.046)], plain(0x4a1f14, 0.10), 14);
    // Vapour goes over the bend and down through the cooler.
    s.hose(&[V(-0.30, 0.35, 0.), V(-0.295, 0.375, 0.), V(-0.26, 0.375, 0.), V(-0.22, 0.355, 0.)], 0.008, plain(0x6d797b, 0.10));
    let mut c = s.part(V(0.0, 0.245, 0.), 0., 0.);
    let (a, z) = (V(-0.21, 0.105, 0.), V(0.17, -0.055, 0.));
    c.hose(&[a, a.mix(z, 0.5), z], 0.005, plain(0x7d8a8c, 0.10));
    c.drum(a.mix(z, 0.12), a.mix(z, 0.88), (0.017, 0.017), plain(0x4d5c60, 0.09), 12);
    for t in [0.12, 0.88] {
        c.drum(a.mix(z, t - 0.02), a.mix(z, t + 0.02), (0.019, 0.019), plain(0x7a3a1c, 0.7), 12);
    }
    // Water in below, water out above.
    c.hose(&[a.mix(z, 0.82) - Y * 0.015, a.mix(z, 0.82) - V(-0.02, 0.09, -0.03), V(0.30, -0.235, 0.04), V(0.42, -0.236, -0.05)], 0.0045, plain(0x7a4a34, 0.7));
    c.hose(&[a.mix(z, 0.18) + Y * 0.015, a.mix(z, 0.18) + V(-0.02, 0.07, -0.04), V(-0.36, 0.02, -0.12), V(-0.44, -0.236, -0.10)], 0.0045, plain(0x7a4a34, 0.7));
    s.flask(V(0.20, 0., 0.), 0, 0.3, 0x5a3a10);
    s.flask(V(0.36, 0., 0.05), 1, 0.4, 0x3a2a12);
    s.flask(V(-0.42, 0., 0.06), 2, 0.6, 0x1e3a3e);
    s.b.fine = false;
}
/// What people keep behind the door of a cupboard.
fn things_inside(k: &mut Bench, x: f32, (h, tall): (f32, f32), f: f32, seed: i32) {
    k.b.fine = true;
    for i in 0..3 {
        let u = x - 0.18 + 0.18 * i as f32;
        let luck = k.dice(seed * 11 + i);
        if luck < 0.45 {
            k.bottle(V(u, h, f - 0.16 - 0.06 * luck), (luck * 40.) as usize);
        } else if luck < 0.85 {
            let size = V(0.15, (0.09 + 0.12 * k.dice(seed + i)).min(tall - 0.05), 0.2);
            let tint = [0x7a6a52, 0x70787a, 0x8b8a80][(luck * 30.) as usize % 3];
            k.block(V(u, h + size.1 * 0.5, f - 0.2), size, plain(tint, 1.2));
            k.print(GLOVES, V(u, h + size.1 * 0.5, f - 0.0995), (0.1, 0.05));
        }
    }
    k.b.fine = false;
}
/// A steel basin in the worktop, with a tap that is worked with the elbow.
fn sink(k: &mut Bench, c: V, f: f32) {
    let (w, d) = (0.21, 0.17);
    let (left, back) = (MODULE * 0.5, f);
    // The worktop around the hole.
    for s in [-1., 1.] {
        k.board(c + V(s * (left + w) * 0.5, -0.018, -0.009), V(left - w, 0.036, f * 2. + 0.012), 0.003, RESIN);
    }
    k.board(c + V(0., -0.018, (back + d) * 0.5 - 0.006), V(w * 2., 0.036, back - d - 0.006), 0.003, RESIN);
    k.board(c + V(0., -0.018, -(back + d) * 0.5 - 0.012), V(w * 2., 0.036, back - d + 0.006), 0.003, RESIN);
    let bowl = |s: f32, t: f32| {
        let a = -s * TAU;
        let press = |x: f32| x.signum() * x.abs().powf(0.45);
        let (r, h) = if t < 0.12 {
            (1.10 - t * 0.8, 0.003 - t * 0.02)
        } else if t < 0.62 {
            (1.0 - (t - 0.12) * 0.10, -0.006 - (t - 0.12) * 0.32)
        } else {
            let q = (t - 0.62) / 0.38;
            (0.95 * (1. - q).max(0.10), -0.166 - 0.012 * q)
        };
        c + V(press(a.cos()) * w * r, h, press(a.sin()) * d * r)
    };
    k.loft(metal(0x8b9295, 0.36), (28, 14), (7, 7), 0., &bowl);
    k.b.fine = true;
    k.stick(DRAIN, c + V(0., -0.1765, 0.), (X * 0.075, Z * -0.075), 0xffffff, 1.);
    let t = c + V(0., 0., -d - 0.045);
    k.lathe(t, &[(0.026, 0.), (0.026, 0.008), (0.017, 0.014), (0.017, 0.05), (0.012, 0.056)], CHROME, 14);
    k.hose(&[t + Y * 0.05, t + Y * 0.24, t + V(0., 0.31, 0.05), t + V(0., 0.30, 0.13), t + V(0., 0.25, 0.155), t + V(0., 0.225, 0.156)], 0.0095, CHROME);
    k.drum(t + V(0., 0.205, 0.156), t + V(0., 0.228, 0.156), (0.012, 0.013), CHROME, 10);
    for s in [-1., 1.] {
        k.pin(t + V(0., 0.03, 0.), t + V(s * 0.05, 0.035, 0.), 0.008, CHROME);
        k.board(t + V(s * 0.095, 0.045, 0.02), V(0.018, 0.004, 0.10), 0.0015, CHROME);
        k.block(t + V(s * 0.055, 0.046, 0.), V(0.014, 0.006, 0.014), plain(if s > 0. { 0x7a2a22 } else { 0x2a4a7a }, 0.6));
    }
    // The trap below it, for whoever opens the door.
    k.hose(&[c - Y * 0.18, c - Y * 0.32, c - V(0., 0.42, 0.05), c - V(0., 0.36, 0.12), c - V(0., 0.38, 0.27)], 0.02, plain(0x7d7f79, 0.8));
    k.b.fine = false;
}
/// A channel along the wall with sockets and gas, and what is plugged into it.
fn trunking(k: &mut Bench, plan: &str, wall: f32, h: f32) {
    let w = plan.len() as f32 * MODULE;
    let at = |u: f32| V(u, h, wall + 0.046);
    k.board(V(0., h, wall + 0.022), V(w, 0.12, 0.044), 0.003, plain(0x8a8d88, 0.6));
    k.b.fine = true;
    let n = (w / 0.62) as i32;
    for i in 0..n {
        let u = -w * 0.5 + (i as f32 + 0.5) * w / n as f32;
        let luck = k.dice(i + 200);
        if luck < 0.62 {
            k.print(OUTLET, at(u) + Z * 0.0005, (0.15, 0.075));
            if luck < 0.34 {
                // Something is plugged in, and its cable goes over the worktop.
                let p = at(u + if luck < 0.17 { -0.036 } else { 0.036 });
                k.block(p + Z * 0.012, V(0.034, 0.034, 0.026), BLACK);
                let end = V(u + 0.28 * (k.dice(i + 220) - 0.5), TOP + 0.006, wall + 0.20 + 0.1 * luck);
                k.hose(&[p + Z * 0.024, p + V(0.01, -0.05, 0.055), p + V(0.03, -0.17, 0.07), p.mix(end, 0.75) - Y * 0.055, end], 0.0036, RUBBER);
            }
        } else {
            gas_tap(k, V(u, TOP, wall + 0.09), i);
        }
        if i % 3 == 1 {
            // Joints of the cover.
            k.block(at(u + 0.2) + Z * 0.0004, V(0.003, 0.12, 0.002), DARK);
        }
    }
    k.b.fine = false;
}
/// Gas comes out of the worktop. The colour of the lever says which.
fn gas_tap(k: &mut Bench, foot: V, i: i32) {
    let tint = [0x9a7a1c, 0x27507e, 0x7e2a22][i.rem_euclid(3) as usize];
    k.lathe(foot, &[(0.024, 0.), (0.024, 0.006), (0.011, 0.012), (0.011, 0.10), (0.015, 0.105), (0.015, 0.125), (0.005, 0.135)], metal(0x8f7c4e, 0.35), 12);
    k.drum(foot + V(0., 0.115, 0.), foot + V(0., 0.108, 0.055), (0.007, 0.0045), metal(0x8f7c4e, 0.35), 8);
    let turn = 40. * (k.dice(i + 31) - 0.3);
    let mut l = k.part(foot + Y * 0.138, turn, 0.);
    l.board(V(0., 0.004, 0.012), V(0.013, 0.007, 0.052), 0.002, plain(tint, 0.5));
}
/// Two shelves on the wall, a lamp below them, and what has gathered there over the years.
fn shelves(k: &mut Bench, w: f32) {
    let wall = -0.31;
    let deep = 0.28;
    let n = (w / 1.2).ceil() as i32;
    for i in 0..=n {
        let u = (-w * 0.5 + 0.03) + (w - 0.06) * i as f32 / n as f32;
        k.board(V(u, 1.80, wall + 0.012), V(0.03, 0.72, 0.024), 0.002, IRON);
        for h in [1.475, 1.835] {
            k.block(V(u, h, wall + deep * 0.5), V(0.008, 0.05, deep - 0.02), IRON);
        }
    }
    for (j, h) in [1.51, 1.87].into_iter().enumerate() {
        k.board(V(0., h, wall + deep * 0.5), V(w, 0.022, deep), 0.003, plain(0x767b78, 0.7));
        k.board(V(0., h + 0.024, wall + deep - 0.004), V(w, 0.026, 0.006), 0.002, ZINC);
        crowd_of(k, w, h + 0.011, wall + deep * 0.5, j as i32);
    }
    // The lamp: a thin housing with a tube in it.
    let long = (w - 0.6).min(1.4);
    let start = -w * 0.5 + 0.3;
    for i in 0..((w - 0.3) / (long + 0.4)).floor().max(1.) as i32 {
        let u = start + long * 0.5 + i as f32 * (long + 0.4);
        k.board(V(u, 1.478, wall + 0.17), V(long, 0.03, 0.075), 0.004, plain(0x85898a, 0.5));
        let works = lit(k, i);
        k.drum(V(u - long * 0.5 + 0.04, 1.458, wall + 0.17), V(u + long * 0.5 - 0.04, 1.458, wall + 0.17), (0.0085, 0.0085), if works { Paint(GLOW, 0xdfeee4, 1.) } else { plain(0x6d7272, 0.4) }, 8);
    }
}
/// Which of the tubes below a shelf still works. plan_labs.rs hangs a lamp there.
fn lit(k: &Bench, i: i32) -> bool {
    let p = k.at(0., 0., 0.);
    level::plans::gear::shelf_lamp(p, i)
}
/// Bottles and boxes in loose groups, never in one even row.
fn crowd_of(k: &mut Bench, w: f32, h: f32, v: f32, seed: i32) {
    k.b.fine = true;
    let mut u = -w * 0.5 + 0.08;
    let mut i = seed * 100;
    while u < w * 0.5 - 0.1 {
        let luck = k.dice(i + 500);
        let depth = v + 0.09 * (k.dice(i + 700) - 0.45);
        if luck < 0.50 {
            k.bottle(V(u, h, depth), i as usize + (luck * 90.) as usize);
            u += 0.105 + 0.03 * k.dice(i + 800);
            // Often there is another one behind it.
            if luck < 0.18 {
                k.bottle(V(u - 0.07, h, v - 0.085), i as usize + 3);
            }
        } else if luck < 0.72 {
            let size = V(0.12 + 0.14 * k.dice(i + 850), 0.10 + 0.12 * k.dice(i + 860), 0.19);
            let tint = [0x7b6a50, 0x8a8d8a, 0x55636a, 0x8b8671][(luck * 100.) as usize % 4];
            let mut q = k.part(V(u + size.0 * 0.5, h, depth), 8. * (luck - 0.6) * 5., 0.);
            q.board(V(0., size.1 * 0.5, 0.), size, 0.002, plain(tint, 1.3));
            let label = if luck < 0.62 { GLOVES } else { TAPES.cell(i as usize, 2, 4) };
            let wide = (size.0 * 0.72).min(0.14);
            q.print(label, V(0., size.1 * 0.55, 0.0955), (wide, (wide / label.shape()).min(size.1 * 0.8)));
            u += size.0 + 0.03;
        } else if luck < 0.82 {
            k.vials(V(u + 0.09, h, depth), (8, 4), 6., false);
            u += 0.21;
        } else {
            u += 0.10 + 0.25 * (luck - 0.8);
        }
        i += 1;
    }
    k.b.fine = false;
}

/// A bench for four, with gas, water, light and too little space.
fn island(k: &mut Bench, plan: &str) {
    let w = plan.len() as f32 * MODULE;
    for (side, turn) in [(0, 0.), (1, 180.)] {
        let plan: String = if side == 0 { plan.into() } else { "dtkkDtdd".chars().take(plan.len()).collect() };
        let mut half = k.part(V(0., 0., if side == 0 { 0.375 } else { -0.375 }), turn, 0.);
        cupboards(&mut half, &plan, 0.75, TOP);
    }
    // The spine: posts, sockets on both sides, two shelves.
    let (a, z) = (-w * 0.5 + 0.9, w * 0.5 - 0.3);
    let long = z - a;
    let mid = (a + z) * 0.5;
    for i in 0..4 {
        let u = a + 0.03 + (long - 0.06) * i as f32 / 3.;
        k.board(V(u, TOP + 0.40, 0.), V(0.034, 0.80, 0.034), 0.003, BRUSHED);
        for h in [1.33, 1.67] {
            k.block(V(u, h - 0.02, 0.), V(0.012, 0.03, 0.27), IRON);
        }
    }
    k.board(V(mid, TOP + 0.11, 0.), V(long, 0.12, 0.09), 0.004, plain(0x858883, 0.6));
    for (j, h) in [1.33, 1.67].into_iter().enumerate() {
        k.board(V(mid, h, 0.), V(long, 0.014, 0.30), 0.003, plain(0x5f6a6b, 0.25));
        for s in [-1., 1.] {
            k.pin(V(a, h + 0.045, s * 0.148), V(z, h + 0.045, s * 0.148), 0.004, BRUSHED);
        }
        let mut row = k.part(V(mid, 0., 0.), 0., 0.);
        crowd_of(&mut row, long, h + 0.007, 0.0, 7 + j as i32);
    }
    k.b.fine = true;
    for i in 0..6 {
        for s in [0., 180.] {
            let mut face = k.part(V(a + 0.35 + (long - 0.7) * i as f32 / 5., TOP + 0.11, 0.), s, 0.);
            if (i + (s > 0.) as i32) % 3 == 1 {
                gas_tap(&mut face, V(0., -0.11, 0.11), i);
            } else {
                face.print(OUTLET, V(0., 0., 0.0455), (0.15, 0.075));
            }
        }
    }
    k.b.fine = false;
}

/// Air is drawn in below the glass and goes up through the roof.
fn hood(k: &mut Bench) {
    let case = plain(0x858a87, 0.55);
    let inside = plain(0x90958f, 0.5);
    // Three doors below, a dished top of resin.
    for i in 0..3 {
        let x = (i as f32 - 1.) * 0.592;
        k.board(V(x, 0.46, 0.392), V(0.586, 0.70, 0.02), 0.003, front(k, i));
        pull(k, V(x + if i == 1 { -0.23 } else { 0.23 }, 0.68, 0.402), 0.16, true);
    }
    k.board(V(0., 0.47, -0.02), V(1.79, 0.74, 0.79), 0.002, plain(0x53585a, 0.8));
    k.block(V(0., 0.05, -0.03), V(1.76, 0.1, 0.72), DARK);
    k.board(V(0., 0.882, 0.), V(1.8, 0.036, 0.84), 0.005, RESIN);
    k.board(V(0., 0.905, 0.405), V(1.8, 0.012, 0.03), 0.003, RESIN);
    // Walls, and behind them the slots through which the air leaves.
    for s in [-1., 1.] {
        k.board(V(s * 0.85, 1.675, 0.05), V(0.1, 1.55, 0.70), 0.006, case);
        k.b.fine = true;
        for (j, h) in [1.08, 1.17, 1.26].into_iter().enumerate() {
            let tint = [0x27507e, 0x9a7a1c, 0x7e2a22][j];
            k.drum(V(s * 0.80, h, 0.16), V(s * 0.775, h, 0.16), (0.012, 0.010), metal(0x8f7c4e, 0.4), 10);
            k.board(V(s * 0.768, h, 0.16), V(0.008, 0.012, 0.04), 0.002, plain(tint, 0.5));
        }
        k.b.fine = false;
    }
    k.board(V(0., 1.675, -0.36), V(1.7, 1.55, 0.03), 0.002, DARK);
    for (h, tall) in [(1.17, 0.46), (1.62, 0.40), (2.02, 0.36)] {
        k.board(V(0., h, -0.325), V(1.6, tall, 0.012), 0.002, inside);
    }
    k.board(V(0., 2.43, 0.), V(1.8, 0.04, 0.80), 0.004, case);
    // The head with its lamp, the gauge and the switches.
    k.board(V(0., 2.22, 0.375), V(1.6, 0.42, 0.05), 0.004, case);
    k.print(HOOD, V(-0.38, 2.14, 0.4006), (0.60, 0.10));
    k.print(GAUGE_VACUUM, V(0.32, 2.16, 0.4006), (0.13, 0.13));
    k.print(GRILLE, V(0.60, 2.26, 0.4006), (0.26, 0.146));
    k.print(SIGN_BIO, V(-0.70, 2.32, 0.4008), (0.11, 0.11));
    k.board(V(0., 2.02, 0.30), V(1.5, 0.04, 0.09), 0.005, case);
    k.drum(V(-0.66, 1.995, 0.30), V(0.66, 1.995, 0.30), (0.012, 0.012), Paint(GLOW, 0xd8f0dc, 1.), 8);
    // The sash: glass in a frame, half way down. Its bar is worn by gloves.
    let (low, high) = (1.36, 2.02);
    for s in [-1., 1.] {
        k.board(V(s * 0.785, (low + high) * 0.5, 0.345), V(0.03, high - low, 0.028), 0.003, BRUSHED);
        k.board(V(s * 0.793, 1.45, 0.372), V(0.016, 1.1, 0.02), 0.002, ZINC);
    }
    k.board(V(0., low + 0.02, 0.35), V(1.6, 0.045, 0.034), 0.006, BRUSHED);
    k.board(V(0., low + 0.02, 0.378), V(1.1, 0.014, 0.03), 0.005, BRUSHED);
    k.pane(V(-0.77, low + 0.04, 0.345), (1.54, high - low - 0.04));
    k.print(SIGN_VOLT, V(0.62, 1.86, 0.3485), (0.075, 0.075));
    // Up through the ceiling.
    k.drum(V(0.2, 2.45, -0.1), V(0.2, 2.60, -0.1), (0.24, 0.14), ZINC, 20);
    k.drum(V(0.2, 2.58, -0.1), V(0.2, 4.6, -0.1), (0.135, 0.135), metal(0x6f777b, 0.6), 20);
    for h in [3.2, 4.2] {
        k.drum(V(0.2, h, -0.1), V(0.2, h + 0.03, -0.1), (0.15, 0.15), ZINC, 20);
    }
    // Somebody left an experiment running.
    k.b.fine = true;
    let hot = V(-0.32, 0.9, 0.02);
    k.board(hot + Y * 0.045, V(0.19, 0.07, 0.25), 0.008, plain(0x7f8482, 0.5));
    k.board(hot + V(0., 0.086, -0.02), V(0.17, 0.012, 0.17), 0.003, plain(0x8f918c, 0.3));
    k.led(hot + V(0.05, 0.05, 0.126), 0.006, 0xff6a1a);
    k.drum(hot + V(-0.04, 0.045, 0.12), hot + V(-0.04, 0.045, 0.142), (0.016, 0.014), BLACK, 12);
    k.lathe(hot + V(0., 0.093, -0.02), &[(0.052, 0.), (0.062, 0.012), (0.060, 0.04), (0.030, 0.085), (0.017, 0.105), (0.017, 0.14), (0.021, 0.143)], plain(0x2f1d10, 0.09), 16);
    k.hose(&[hot + V(0., 0.23, -0.02), hot + V(0., 0.32, -0.03), hot + V(0.12, 0.34, -0.10), hot + V(0.32, 0.20, -0.18), hot + V(0.42, 0.08, -0.12)], 0.006, plain(0x8a8f86, 0.2));
    k.blown(V(0.12, 0.9, -0.10), &[(0.068, 0.), (0.072, 0.01), (0.072, 0.17), (0.076, 0.19)], 20);
    k.lathe(V(0.12, 0.902, -0.10), &[(0.066, 0.), (0.069, 0.01), (0.069, 0.075), (0., 0.076)], plain(0x3a2208, 0.10), 18);
    k.flask(V(-0.10, 0.9, -0.14), 2, 0.5, 0x5a2a1a);
    for (u, v, n) in [(0.36, 0.05, 2), (0.47, -0.06, 0), (0.58, 0.08, 7), (-0.66, -0.12, 4), (-0.60, 0.05, 9)] {
        k.bottle(V(u, 0.9, v), n);
    }
    k.vials(V(0.30, 0.9, 0.24), (8, 3), 12., false);
    k.b.fine = false;
}

/// A cold cupboard with a glass door. The light in it never goes out.
fn fridge(k: &mut Bench) {
    let case = plain(0x8b8f8d, 0.5);
    let (w, d) = (0.76, 0.74);
    let (low, high) = (0.34, 1.78);
    for s in [-1., 1.] {
        k.board(V(s * (w * 0.5 - 0.025), 0.98, -0.03), V(0.05, 1.9, d - 0.06), 0.006, case);
    }
    k.board(V(0., 0.18, -0.03), V(w - 0.1, 0.30, d - 0.08), 0.003, case);
    k.board(V(0., 1.88, -0.02), V(w - 0.1, 0.18, d - 0.06), 0.003, case);
    k.block(V(0., 0.015, -0.03), V(w - 0.08, 0.03, d - 0.12), DARK);
    k.print(GRILLE, V(0., 0.18, d * 0.5 - 0.0695), (0.52, 0.24));
    k.print(FRIDGE, V(0., 1.88, d * 0.5 - 0.0495), (0.58, 0.109));
    // The back wall glows a little, the two strips beside the door glow a lot.
    let back = -d * 0.5 + 0.05;
    let shine = Paint(GLOW, 0x2c3a40, 1.);
    k.block(V(0., (low + high) * 0.5, back), V(w - 0.1, high - low, 0.01), shine);
    for s in [-1., 1.] {
        k.block(V(s * (w * 0.5 - 0.058), (low + high) * 0.5, d * 0.5 - 0.10), V(0.010, high - low - 0.08, 0.018), Paint(GLOW, 0xc4dcf0, 1.));
    }
    k.b.fine = true;
    for i in 0..5 {
        let h = low + 0.01 + i as f32 * 0.285;
        let bars: Vec<(V, V, u32, f32)> = (0..7)
            .map(|j| (V(0., h, back + 0.03 + j as f32 * 0.075), V(w - 0.1, 0.005, 0.005), 0x8f979b, 2.4))
            .chain([-0.31, 0., 0.31].map(|u| (V(u, h - 0.004, back + 0.26), V(0.005, 0.005, 0.5), 0x8f979b, 2.4)))
            .collect();
        k.blocks(prints::SMOOTH, &bars);
        for j in 0..3 {
            let luck = k.dice(i * 7 + j + 60);
            let at = V(-0.21 + 0.21 * j as f32, h + 0.004, 0.06 - 0.12 * luck);
            if luck < 0.62 {
                k.vials(at + Z * 0.08, (8, 4), 5. * (luck - 0.3), true);
                if luck < 0.4 {
                    k.vials(at - Z * 0.10, (8, 3), 0., true);
                }
            } else if luck < 0.86 {
                k.bottle(at, (luck * 77.) as usize);
                k.bottle(at + V(0.085, 0., -0.05), (luck * 77.) as usize + 4);
            }
        }
    }
    k.b.fine = false;
    // The door.
    let f = d * 0.5 - 0.022;
    let frame = plain(0x3b4144, 0.5);
    for s in [-1., 1.] {
        k.board(V(s * (w * 0.5 - 0.03), (low + high) * 0.5, f), V(0.055, high - low, 0.04), 0.005, frame);
        k.board(V(0., (low + high) * 0.5 + s * ((high - low) * 0.5 - 0.0275), f), V(w - 0.06, 0.055, 0.04), 0.005, frame);
    }
    k.pane(V(-w * 0.5 + 0.055, low + 0.05, f + 0.008), (w - 0.11, high - low - 0.1));
    k.bar(V(w * 0.5 - 0.03, 0.86, f + 0.018), V(w * 0.5 - 0.03, 1.32, f + 0.018), Z * 0.045, 0.009, BRUSHED);
    k.print(SIGN_COLD, V(-0.22, 1.60, f + 0.0095), (0.09, 0.09));
    k.print(MEMO.cell(1, 2, 2), V(0.20, 0.98, f + 0.0095), (0.10, 0.10));
}

/// A cushion of the chair, from one point of its side view to the next: (v, h).
fn pad(k: &mut Bench, (v0, h0): (f32, f32), (v1, h1): (f32, f32), u: f32, wide: f32, thick: f32, paint: Paint) {
    let (dv, dh) = (v1 - v0, h1 - h0);
    let mut p = k.part(V(u, (h0 + h1) * 0.5, (v0 + v1) * 0.5), 0., dh.atan2(dv).to_degrees());
    p.pillow(V(0., thick * 0.5, 0.), V(wide, thick, (dv * dv + dh * dh).sqrt() - 0.004), paint);
}
/// Somebody sits here for forty minutes and gets up as somebody else.
fn couch(k: &mut Bench, state: u8) {
    // The fifth is the oldest. It is the only one that was ever cleaned with care.
    let hide = hide([0x5a2f26, 0x32403c, 0x552b24, 0x3a3d40, 0x8f8672][state as usize % 5], [0.46, 0.56, 0.50, 0.6, 0.42][state as usize % 5]);
    let shell = plain(0x8c897c, 0.55);
    let (foot, knee, hip, back, head) = ((0.98, 0.40), (0.42, 0.53), (-0.13, 0.47), (-0.68, 0.86), (-0.95, 1.05));
    let between = |a: (f32, f32), b: (f32, f32), t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    // Foot plate, bellows, pedals and the cable to the floor.
    k.board(V(0., 0.03, 0.05), V(0.56, 0.05, 0.98), 0.02, plain(0x3b4042, 0.7));
    k.lathe(V(0., 0.05, 0.02), &[(0.17, 0.), (0.17, 0.03), (0.135, 0.045), (0.155, 0.07), (0.135, 0.095), (0.155, 0.12), (0.135, 0.145), (0.155, 0.17), (0.135, 0.195), (0.155, 0.22), (0.14, 0.245), (0.14, 0.30)], RUBBER, 20);
    k.board(V(0., 0.385, 0.03), V(0.40, 0.09, 0.62), 0.02, IRON);
    for s in [-1., 1.] {
        let mut p = k.part(V(s * 0.07, 0.075, 0.60), 0., 12.);
        p.board(O, V(0.10, 0.018, 0.13), 0.006, RUBBER);
        k.pin(V(s * 0.07, 0.06, 0.45), V(s * 0.07, 0.065, 0.56), 0.012, ZINC);
    }
    // The moulded tray under the cushions follows them from the feet to the head.
    let line = [foot, between(foot, knee, 0.5), knee, between(knee, hip, 0.5), hip, between(hip, back, 0.5), back, head].map(|(v, h)| V(0., h, v));
    let tray = |s: f32, t: f32| {
        let p = through(&line, s * 7.);
        let x = t * 2. - 1.;
        let wide = 0.30 + 0.035 * (s * 9. - 3.).sin().abs() - 0.10 * (s * 1.25 - 0.25).max(0.).powi(3);
        // Its edges are turned up around the cushions.
        V(-x * wide, p.1 - 0.035 + 0.055 * x.abs().powf(5.), p.2)
    };
    k.loft(shell, (28, 12), (4, 6), 0.016, &tray);
    // Cushions with a seam between them.
    pad(k, foot, between(foot, knee, 0.48), -0.125, 0.235, 0.075, hide);
    pad(k, foot, between(foot, knee, 0.48), 0.125, 0.235, 0.075, hide);
    pad(k, between(foot, knee, 0.5), knee, -0.125, 0.235, 0.085, hide);
    pad(k, between(foot, knee, 0.5), knee, 0.125, 0.235, 0.085, hide);
    pad(k, knee, between(knee, hip, 0.5), 0., 0.52, 0.11, hide);
    pad(k, between(knee, hip, 0.5), hip, 0., 0.53, 0.115, hide);
    for i in 0..3 {
        pad(k, between(back, hip, i as f32 / 3.), between(back, hip, (i + 1) as f32 / 3.), 0., 0.50 - 0.03 * (2 - i) as f32, 0.095 + 0.01 * i as f32, hide);
    }
    // Two pads hold the head from the sides, a third one carries it.
    pad(k, head, back, 0., 0.24, 0.07, hide);
    for s in [-1., 1.] {
        let mut p = k.part(V(s * 0.125, 1.03, -0.80), s * 6., -35.);
        p.pillow(V(0., 0.06, 0.), V(0.055, 0.11, 0.20), hide);
        p.board(V(s * 0.034, 0.055, 0.), V(0.008, 0.10, 0.17), 0.003, shell);
        // Rails along the frame, and the arms.
        k.hose(&[V(s * 0.335, 0.36, 0.92), V(s * 0.345, 0.47, 0.42), V(s * 0.345, 0.44, -0.10), V(s * 0.32, 0.78, -0.64), V(s * 0.20, 0.98, -0.94)], 0.011, CHROME);
        k.hose(&[V(s * 0.345, 0.46, 0.10), V(s * 0.40, 0.52, 0.09), V(s * 0.415, 0.64, 0.06)], 0.014, ZINC);
        k.hose(&[V(s * 0.345, 0.50, -0.22), V(s * 0.40, 0.56, -0.22), V(s * 0.415, 0.66, -0.20)], 0.014, ZINC);
        k.board(V(s * 0.415, 0.665, -0.06), V(0.085, 0.02, 0.50), 0.006, shell);
        k.pillow(V(s * 0.415, 0.70, -0.06), V(0.10, 0.055, 0.50), hide);
    }
    head_frame(k, state);
    // Leather around the wrists, the ankles and the chest. Undone ones hang down.
    let belt = 0x3a2a1c;
    let done = |i: u8| state != 1 && state != 4 && (state + i) % 3 != 2;
    k.b.fine = true;
    for (i, s) in [-1.0f32, 1.].into_iter().enumerate() {
        let x = s * 0.415;
        if done(i as u8) {
            k.strap(V(x - 0.058, 0.665, 0.09), V(x, 0.748, 0.09), V(x + 0.058, 0.665, 0.09), Z, 0.045, belt);
        } else {
            k.loft(plain(belt, 1.4), (10, 1), (5, 1), 0.003, &|p, q| V(x + s * (0.052 + 0.02 * (p * 4.).sin()), 0.70 - 0.30 * p, 0.09 + 0.045 * (q - 0.5) + 0.02 * p));
        }
        let x = s * 0.125;
        if done(i as u8 + 1) {
            k.strap(V(x - 0.13, 0.455, 0.76), V(x, 0.575, 0.76), V(x + 0.13, 0.455, 0.76), Z, 0.045, belt);
        } else {
            k.loft(plain(belt, 1.4), (10, 1), (5, 1), 0.003, &|p, q| V(s * (0.345 + 0.03 * p), 0.45 - 0.30 * p, 0.80 + 0.045 * (q - 0.5) - 0.03 * p));
        }
    }
    if done(0) {
        k.strap(V(-0.285, 0.70, -0.42), V(0., 0.845, -0.345), V(0.285, 0.70, -0.42), V(0., -0.57, 0.82), 0.06, belt);
    }
    // Its number, and the remote on a coiled cable.
    k.print(SIGN_VOLT, V(0., 0.385, 0.3405), (0.06, 0.06));
    k.board(V(0.47, 0.60, 0.12), V(0.022, 0.13, 0.05), 0.006, BLACK);
    k.stick(KEYPAD, V(0.4815, 0.60, 0.12), (Z * -0.04, Y * 0.058), 0xffffff, 1.);
    k.hose(&[V(0.47, 0.535, 0.12), V(0.48, 0.40, 0.14), V(0.42, 0.26, 0.16), V(0.24, 0.30, 0.10)], 0.006, RUBBER);
    k.b.fine = false;
    if state == 4 {
        return;
    }
    lamp_above(k, state);
    if state == 3 {
        sheet_over(k);
    } else {
        drip_stand(k, V(0.64, 0., -0.52), state);
        k.b.fine = true;
        k.stick(DRAIN, V(-0.05, 0.004, 1.32), (X * 0.22, Z * -0.22), 0xb8b4ac, 1.);
        // Its cable, taped to the floor.
        k.hose(&[V(0.2, 0.05, -0.42), V(0.24, 0.012, -0.56), V(0.10, 0.008, -0.9), V(-0.5, 0.008, -1.05), V(-0.95, 0.02, -1.08)], 0.007, RUBBER);
        k.b.fine = false;
    }
}
/// A ring around the head, held by four screws, and the wires that listen.
fn head_frame(k: &mut Bench, state: u8) {
    let mut f = k.part(V(0., 1.145, -0.79), 0., -52.);
    let r = 0.145;
    f.hoop(O, (X, Z), r, 0.0085, BRUSHED);
    f.hoop(Y * 0.045, (X, Z), r * 0.97, 0.005, ZINC);
    for i in 0..4 {
        let a = (45. + 90. * i as f32).to_radians();
        let (x, z) = (a.cos(), a.sin());
        f.pin(V(x * 0.095, 0.02, z * 0.095), V(x * 0.185, 0.02, z * 0.185), 0.004, CHROME);
        f.drum(V(x * 0.172, 0.02, z * 0.172), V(x * 0.196, 0.02, z * 0.196), (0.012, 0.012), plain(0x25282a, 0.6), 12);
        f.board(V(x * r, 0.022, z * r), V(0.02, 0.05, 0.02), 0.004, ZINC);
    }
    for s in [-1., 1.] {
        f.hose(&[V(s * r, 0., 0.), V(s * 0.19, -0.05, 0.03), V(s * 0.18, -0.16, 0.05)], 0.008, ZINC);
    }
    // Sixteen electrodes, sixteen wires, one plug.
    f.b.fine = true;
    let tints = [0x7e2a26, 0x27507e, 0x8f8c84, 0x2f6b52, 0x9a7a1c, 0x1a1c1e];
    let plug = V(-0.02, 0.02, -0.30);
    for i in 0..9 {
        let a = (200. + 17.5 * i as f32).to_radians();
        let p = V(a.cos() * r, 0.012, a.sin() * r);
        f.drum(p, p + Y * 0.02, (0.008, 0.006), plain(0x8f8c84, 0.5), 8);
        let q = p + V(p.0 * 0.35, 0.07 + 0.02 * (i % 3) as f32, p.2 * 0.5);
        f.hose(&[p + Y * 0.02, q, plug + V(0.004 * i as f32 - 0.016, 0.03, 0.05), plug], 0.0022, plain(tints[i % 6], 0.7));
    }
    f.drum(plug, plug - Z * 0.07, (0.02, 0.016), BLACK, 12);
    f.b.fine = false;
    // The thick cable goes to the tower beside the chair.
    let out = k.part(V(0., 1.145, -0.79), 0., -52.).at(plug.0, plug.1, plug.2 - 0.07) - k.at(0., 0., 0.);
    let local = V(out.dot(k.way(1., 0., 0.)), out.1, out.dot(k.way(0., 0., 1.)));
    if state < 3 {
        k.hose(&[local, local + V(-0.10, -0.10, -0.06), V(-0.55, 0.62, -1.12), V(-0.86, 0.72, -1.02), V(-1.02, 1.02, -0.83), V(-1.10, 1.06, -0.815)], 0.012, RUBBER);
    }
}
/// The lamp on its arm. It hangs from the ceiling or from a duct, whatever is above.
fn lamp_above(k: &mut Bench, state: u8) {
    let (mount, top) = [(V(0.75, 0., -0.35), 4.6), (V(0.80, 0., -0.1), 4.6), (V(0.7, 0., -0.45), 4.6), (V(0.8, 0., 0.1), 4.6)][state as usize % 4];
    let on = level::plans::gear::theatre_lamp(state);
    let paint = plain(0x8d908a, 0.45);
    let elbow = [V(0.42, 2.62, -1.02), V(0.46, 2.66, 0.55), V(0.30, 2.60, -1.05), V(0.95, 2.70, 1.05)][state as usize % 4];
    let dish = [V(0.02, 2.02, -0.42), V(-0.25, 2.12, 0.30), V(0.05, 1.98, -0.36), V(0.45, 2.15, 1.35)][state as usize % 4];
    let (yaw, tilt) = [(20., 14.), (70., 22.), (-15., 10.), (40., 48.)][state as usize % 4];
    let joint = V(mount.0, 2.78, mount.2);
    k.lathe(V(mount.0, top - 0.10, mount.2), &[(0.04, 0.), (0.12, 0.03), (0.13, 0.10)], paint, 20);
    k.drum(V(mount.0, top - 0.08, mount.2), joint - Y * 0.06, (0.032, 0.032), paint, 14);
    k.drum(joint - Y * 0.10, joint + Y * 0.06, (0.048, 0.048), IRON, 16);
    k.drum(joint, elbow + Y * 0.10, (0.026, 0.024), paint, 12);
    k.drum(elbow - Y * 0.05, elbow + Y * 0.14, (0.036, 0.036), IRON, 14);
    // A yoke holds the dish.
    let hang = dish + V(0., 0.30, 0.);
    k.drum(elbow, hang, (0.02, 0.018), paint, 12);
    k.hose(&[hang, hang - V(0., 0.04, 0.), dish + V(0., 0.17, 0.)], 0.016, IRON);
    k.b.fine = true;
    k.hose(&[joint - V(0.03, 0.02, 0.), joint.mix(elbow, 0.5) - Y * 0.10, elbow + V(0.03, 0., 0.02), elbow.mix(hang, 0.5) - Y * 0.04, dish + V(0.04, 0.14, 0.)], 0.006, RUBBER);
    k.b.fine = false;
    let mut d = k.part(dish, yaw, tilt);
    d.lathe(O, &[(0.285, -0.012), (0.30, 0.), (0.305, 0.03), (0.28, 0.075), (0.20, 0.115), (0.09, 0.14), (0.05, 0.17), (0.0, 0.172)], paint, 28);
    // The underside: glass over seven round lamps, a grip in the middle.
    d.lathe(Y * -0.012, &[(0.285, 0.), (0.275, 0.012), (0.0, 0.013)], plain(0x2a2d2f, 0.25), 28);
    for i in 0..7 {
        let a = i as f32 * TAU / 6.;
        let c = if i == 6 { O } else { V(a.cos() * 0.175, 0., a.sin() * 0.175) };
        if i == 6 {
            d.lathe(c - Y * 0.13, &[(0.012, 0.), (0.018, 0.01), (0.016, 0.06), (0.022, 0.10), (0.03, 0.12)], plain(0x9a9c96, 0.5), 14);
            continue;
        }
        // One of them is always dead.
        let works = on && i != 4;
        d.lathe(c - Y * 0.016, &[(0.0, 0.), (0.058, 0.002), (0.066, 0.006)], if works { Paint(GLOW, 0xfff0da, 1.) } else { plain(0x5c5f60, 0.2) }, 16);
        d.lathe(c - Y * 0.017, &[(0.066, 0.), (0.074, 0.), (0.076, 0.008)], BRUSHED, 16);
    }
}
/// The chair nobody uses any more is covered with a sheet of plastic.
fn sheet_over(k: &mut Bench) {
    let cloth = |s: f32, t: f32| {
        let (v, x) = (1.10 - 2.20 * s, t * 2. - 1.);
        // The height of the chair below it.
        let ridge = |v: f32| if v > -0.1 { 0.62 + 0.03 * (v * 5.).sin() } else { 0.62 + (-0.1 - v) * 0.78 };
        let wide = 0.52 + 0.05 * (s * 11.).sin();
        let fall = ((x.abs() - 0.62) / 0.38).max(0.);
        let ends = ((v.abs() - 0.94) / 0.16).clamp(0., 1.);
        let wave = 0.028 * (s * 37. + x * 4.).sin() * fall + 0.012 * (s * 23. + t * 17.).sin();
        let h = ridge(v.clamp(-0.96, 0.96)) + 0.10 * (x.abs() * 2.2).sin() * 0.6 + wave;
        let h = h * (1. - 0.80 * fall.powf(1.2)) - 0.42 * ends * (1. - fall);
        V(-x.signum() * wide * (1. - (1. - x.abs()).powf(1.6)) + wave * 0.8, h.max(0.05), v + wave * 0.5)
    };
    k.loft(plain(0x74797a, 0.35), (32, 24), (4, 4), 0.004, &cloth);
    k.b.fine = true;
    for v in [-0.55, 0.45] {
        let h = if v < 0. { 1.02 } else { 0.66 };
        k.hose(&[V(-0.55, 0.10, v), V(-0.50, h * 0.8, v), V(0., h + 0.10, v + 0.02), V(0.50, h * 0.8, v), V(0.55, 0.10, v)], 0.006, plain(0x8a7a4c, 1.));
    }
    k.b.fine = false;
}
/// A pole on five wheels with two bags.
fn drip_stand(k: &mut Bench, foot: V, i: u8) {
    let mut s = k.part(foot, i as f32 * 40., 0.);
    for j in 0..5 {
        let a = j as f32 * TAU / 5.;
        let p = V(a.cos() * 0.25, 0.07, a.sin() * 0.25);
        s.pin(V(0., 0.10, 0.), p, 0.011, BRUSHED);
        s.castor(p - Y * 0.07, 0.024, j as f32 * 70.);
    }
    s.drum(V(0., 0.08, 0.), V(0., 0.16, 0.), (0.024, 0.02), BLACK, 12);
    s.pin(V(0., 0.1, 0.), V(0., 1.15, 0.), 0.0125, BRUSHED);
    s.pin(V(0., 1.1, 0.), V(0., 2.02, 0.), 0.008, CHROME);
    s.drum(V(0., 1.10, 0.), V(0., 1.16, 0.), (0.019, 0.019), BLACK, 12);
    s.hose(&[V(-0.13, 2.05, 0.), V(-0.11, 2.02, 0.), V(0., 2.02, 0.), V(0.11, 2.02, 0.), V(0.13, 2.05, 0.)], 0.004, CHROME);
    s.b.fine = true;
    s.drip(V(-0.115, 2.02, 0.), 0x7e8478);
    if i != 1 {
        s.drip(V(0.115, 2.02, 0.), 0x5a3420);
    }
    // The pump that counts the drops.
    s.board(V(0., 1.32, 0.045), V(0.13, 0.17, 0.075), 0.01, plain(0x7f8481, 0.5));
    s.print(PUMP, V(0., 1.32, 0.0832), (0.12, 0.153));
    s.hose(&[V(-0.115, 1.69, 0.), V(-0.10, 1.55, 0.02), V(-0.05, 1.44, 0.06), V(-0.03, 1.40, 0.06)], 0.0025, plain(0x8f9992, 0.2));
    s.hose(&[V(0.03, 1.24, 0.06), V(0.06, 0.95, 0.10), V(-0.02, 0.80, 0.22), V(-0.10, 0.86, 0.30)], 0.0025, plain(0x8f9992, 0.2));
    s.b.fine = false;
}

/// Instruments on a trolley: a strong frame, and in it whatever the evening needs.
fn tower(k: &mut Bench, kind: u8) {
    let (w, d) = (0.60, 0.62);
    k.castors(w, d, 0.05);
    k.board(V(0., 0.135, 0.), V(w, 0.03, d), 0.006, IRON);
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        k.board(V(x * (w * 0.5 - 0.014), 0.76, z * (d * 0.5 - 0.02)), V(0.028, 1.24, 0.028), 0.004, ZINC);
    }
    k.bar(V(-w * 0.5, 0.94, d * 0.5 - 0.06), V(-w * 0.5, 0.94, -d * 0.5 + 0.06), X * -0.05, 0.010, BRUSHED);
    k.bar(V(w * 0.5, 0.94, d * 0.5 - 0.06), V(w * 0.5, 0.94, -d * 0.5 + 0.06), X * 0.05, 0.010, BRUSHED);
    // From below: the picture of the front and how tall it is.
    let stack: &[(Print, f32)] = match kind % 3 {
        0 => &[(UPS, 0.09), (ANALYSER, 0.30), (DECODER, 0.09), (SCOPE, 0.27)],
        1 => &[(SUPPLY, 0.24), (SCOPE, 0.27), (MEMORIES_A, 0.135), (DECODER, 0.09)],
        _ => &[(DECODER, 0.09), (DECODER, 0.09), (ANALYSER, 0.30), (SUPPLY, 0.24)],
    };
    let mut h = 0.16;
    for (i, &(face, tall)) in stack.iter().enumerate() {
        let wide = (tall * face.shape()).min(0.52);
        let deep = 0.42 + 0.10 * k.dice(i as i32 + 5);
        let tint = [0x7d817c, 0x54595c, 0x8b8a7e, 0x3c4144][(kind as usize + i) % 4];
        let f = d * 0.5 - 0.055;
        k.board(V(0., h + 0.014 + tall * 0.5, f - deep * 0.5), V(wide + 0.02, tall + 0.012, deep), 0.006, plain(tint, 0.55));
        k.print(face, V(0., h + 0.014 + tall * 0.5, f + 0.0008), (wide, tall));
        for s in [-1., 1.] {
            k.block(V(s * wide * 0.4, h + 0.004, f - 0.05), V(0.03, 0.012, 0.03), RUBBER);
        }
        // The side the chairs do not see, and the cables that hang out of it.
        k.b.fine = true;
        let back = f - deep - 0.0008;
        let rear = if tall > 0.2 { REAR_LAB } else { REAR_A.part(0.03, 0., 0.5, 1.) };
        k.stick(rear, V(0., h + 0.014 + tall * 0.5, back), (X * -(wide - 0.01), Y * (tall - 0.008)), 0xffffff, 1.);
        for j in 0..3 {
            let u = -0.18 + 0.15 * j as f32 + 0.03 * k.dice(i as i32 * 9 + j);
            let v = f - deep;
            k.hose(&[V(u, h + tall * 0.6, v), V(u + 0.02, h + tall * 0.55, v - 0.06), V(u + 0.05, h - 0.02, -d * 0.5 + 0.01), V(0.1 + 0.02 * j as f32, 0.17, -d * 0.5 + 0.03)], 0.004 + 0.0015 * j as f32, RUBBER);
        }
        k.b.fine = false;
        h += tall + 0.026;
        if i == 1 || i == 3 {
            k.board(V(0., h, 0.), V(w - 0.01, 0.014, d - 0.03), 0.003, ZINC);
            h += 0.008;
        }
    }
    k.board(V(0., 1.385, 0.), V(w + 0.02, 0.022, d), 0.006, ZINC);
    // A screen on top, a little turned, and its keys in front of it.
    let picture = [SCREEN_WAVES, SCREEN_CUT, SCREEN_SLICES][kind as usize % 3];
    monitor(k, V(-0.05, 1.396, -0.06), 12. - 11. * kind as f32, (0.42, 0.2625), picture, 1.);
    k.b.fine = true;
    k.board(V(0.02, 1.408, 0.20), V(0.40, 0.018, 0.13), 0.005, plain(0x30353a, 0.6));
    k.stick(MONITOR_KEYS, V(0.02, 1.4178, 0.20), (X * 0.38, Z * -0.076), 0xffffff, 1.);
    // Sockets along one of the posts, and what is plugged into them.
    k.stick(STRIP, V(w * 0.5 - 0.02, 0.72, -d * 0.5 - 0.004), (X * -0.055, Y * 0.92), 0xffffff, 1.);
    k.board(V(w * 0.5 - 0.02, 0.72, -d * 0.5 + 0.018), V(0.056, 0.93, 0.042), 0.003, DARK);
    k.hose(&[V(0.27, 0.32, -0.34), V(0.20, 0.10, -0.42), V(0.02, 0.02, -0.55), V(-0.30, 0.012, -0.62), V(-0.52, 0.012, -0.95), V(-0.40, 0.012, -1.6)], 0.006, RUBBER);
    // One wire has nowhere to go.
    k.hose(&[V(0.21, 1.41, 0.24), V(0.27, 1.40, 0.30), V(0.30, 1.22, 0.335), V(0.27, 0.95, 0.335), V(0.29, 0.86, 0.335)], 0.0035, RUBBER);
    k.b.fine = false;
    pendant(k, kind);
}
/// A flat screen on a foot: where the foot stands, which way it looks, and its size.
pub(super) fn monitor(k: &mut Bench, foot: V, yaw: f32, (w, h): (f32, f32), picture: Print, bright: f32) {
    let mut m = k.part(foot, yaw, 0.);
    m.board(V(0., 0.006, 0.), V(0.22, 0.012, 0.17), 0.005, BLACK);
    m.board(V(0., 0.07, -0.03), V(0.05, 0.13, 0.03), 0.006, BLACK);
    let mut s = m.part(V(0., 0.075 + h * 0.5, 0.), 0., 6.);
    s.board(O, V(w + 0.034, h + 0.040, 0.032), 0.007, BLACK);
    s.board(V(0., 0., -0.026), V(w * 0.6, h * 0.6, 0.03), 0.01, BLACK);
    s.stick(SCREEN_BACK, V(0., 0., -0.0418), (X * -(w * 0.58), Y * (h * 0.58)), 0xffffff, 1.);
    s.glass(picture, V(0., 0.003, 0.0166), (w, h), bright);
    s.led(V(w * 0.5 - 0.01, -h * 0.5 - 0.009, 0.0162), 0.003, 0x4adf7a);
}

/// Should the magnet ever fail, the cold in it has to get out of the building: a pipe as thick as
/// a leg, wrapped in foil and taped, up from the scanner and through the outer wall.
fn exhaust(k: &mut Bench) {
    let (u, r, h) = (0.30, 0.125, 3.62);
    let foil = metal(0x868c90, 0.50);
    let tape = metal(0x5d6468, 0.35);
    k.drum(V(u, 1.90, -0.12), V(u, 2.10, -0.12), (0.19, 0.165), ZINC, 22);
    k.b.fine = true;
    for i in 0..8 {
        let a = (i as f32 * 45.).to_radians();
        k.pin(V(u + a.cos() * 0.150, 2.09, -0.12 + a.sin() * 0.150), V(u + a.cos() * 0.150, 2.118, -0.12 + a.sin() * 0.150), 0.010, BRUSHED);
    }
    k.b.fine = false;
    k.hose(&[V(u, 2.08, -0.12), V(u, 2.6, -0.12), V(u, h - 0.42, -0.12), V(u, h - 0.12, -0.24), V(u, h, -0.54), V(u, h, -1.4), V(u, h, -2.8), V(u, h, -4.28)], r, foil);
    // Every length of foil ends below a turn of tape. None of them is quite straight.
    for i in 0..3 {
        let y = 2.42 + 0.36 * i as f32;
        k.cuff(V(u, y, -0.12), V(u + 0.002, y + 0.045, -0.119), r + 0.0025, tape);
    }
    for i in 0..7 {
        let z = -0.78 - 0.52 * i as f32;
        k.cuff(V(u, h, z), V(u + 0.002, h + 0.001, z - 0.045), r + 0.0025, tape);
    }
    // It hangs from the ceiling in three clamps.
    for z in [-1.0, -2.4, -3.8] {
        k.cuff(V(u, h, z), V(u, h, z - 0.03), r + 0.010, ZINC);
        k.pin(V(u, h + r, z - 0.015), V(u, 4.6, z - 0.015), 0.006, ZINC);
        k.block(V(u, h + r + 0.012, z - 0.015), V(0.05, 0.022, 0.034), ZINC);
    }
    // The hole in the wall was made for something square.
    k.board(V(u, h, -4.275), V(0.46, 0.46, 0.02), 0.004, plain(0x4d5355, 0.7));
    k.cuff(V(u, h, -4.262), V(u, h, -4.20), r + 0.022, RUBBER);
    k.b.fine = true;
    k.stick(SIGN_COLD, V(u, 2.86, -0.12 - r - 0.004), (X * -0.13, Y * 0.13), 0xffffff, 1.);
    k.b.fine = false;
}
/// Gas, air, suction and power come from the ceiling, in a box on a column. It hangs behind the
/// tower, out of everybody's way.
fn pendant(k: &mut Bench, kind: u8) {
    let paint = plain(0x858880, 0.5);
    let c = V(0.10, 0., -0.52);
    let yaw = [14., -10., 6.][kind as usize % 3];
    k.lathe(V(c.0, 4.46, c.2), &[(0.05, 0.), (0.14, 0.05), (0.15, 0.14)], paint, 18);
    k.pin(V(c.0, 2.72, c.2), V(c.0, 4.5, c.2), 0.045, paint);
    let mut p = k.part(c, yaw, 0.);
    p.board(V(0., 2.40, 0.), V(0.26, 0.66, 0.20), 0.016, paint);
    p.board(V(0., 2.055, 0.), V(0.30, 0.03, 0.24), 0.008, IRON);
    for s in [-1., 1.] {
        // Both long sides carry the same: sockets above, gases below them.
        let way = X * s;
        p.stick(OUTLET, V(0., 2.60, s * 0.1008), (way * 0.20, Y * 0.10), 0xffffff, 1.);
        p.stick(GASES, V(0., 2.42, s * 0.1008), (way * 0.235, Y * 0.0705), 0xffffff, 1.);
        p.stick(OUTLET, V(0., 2.27, s * 0.1008), (way * 0.20, Y * 0.10), 0xffffff, 1.);
    }
    p.b.fine = true;
    // Hoses in the colours of what is in them. They hang in loops and end at the tower.
    for (i, (u, tint)) in [(-0.075, 0x9a9482), (-0.01, 0x7a6a1e), (0.06, 0x27507e)].into_iter().enumerate() {
        let low = 1.52 + 0.13 * i as f32;
        p.cuff(V(u, 2.42, 0.10), V(u, 2.42, 0.145), 0.014, BRUSHED);
        p.hose(&[V(u, 2.42, 0.14), V(u, 2.36, 0.21), V(u - 0.01, 2.05, 0.215), V(u - 0.05, low, 0.18), V(u - 0.14, low - 0.02, 0.17), V(u - 0.19, low + 0.22, 0.20), V(u - 0.15, 1.36, 0.27)], 0.0065, plain(tint, 0.75));
    }
    p.hose(&[V(0.05, 2.27, 0.10), V(0.05, 2.22, 0.15), V(0.12, 1.75, 0.16), V(0.17, 1.25, 0.15), V(0.18, 1.02, 0.18)], 0.0045, RUBBER);
    p.b.fine = false;
}
/// What they are wheeled in on. The sheet has been pushed aside, nobody has changed it yet.
fn stretcher(k: &mut Bench) {
    // Pushed against the wall, never quite straight.
    let turn = 2.4 * (k.dice(7) - 0.5);
    let k = &mut k.part(O, turn, 0.);
    let tube = metal(0x8a9194, 0.40);
    let d = 0.60;
    for (i, (x, z)) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)].into_iter().enumerate() {
        let turn = k.dice(40 + i as i32) * 300.;
        k.castor(V(x * 0.72, 0., z * 0.24), 0.075, turn);
    }
    // Two frames, one above the other, and a jack between them.
    for (h, x, z) in [(0.19, 0.78, 0.25), (0.60, 0.94, 0.28)] {
        for s in [-1., 1.] {
            k.pin(V(-x, h, s * z), V(x, h, s * z), 0.016, tube);
            k.pin(V(s * x, h, -z), V(s * x, h, z), 0.016, tube);
        }
    }
    for s in [-1., 1.] {
        k.lathe(V(s * 0.45, 0.19, 0.), &[(0.05, 0.), (0.05, 0.05), (0.034, 0.06), (0.034, 0.22), (0.022, 0.23), (0.022, 0.41)], IRON, 14);
    }
    k.board(V(0., 0.21, 0.), V(1.36, 0.012, 0.44), 0.004, plain(0x33393b, 0.8));
    // The head end is raised a little.
    let hide_ = hide(0x23292b, 0.55);
    k.board(V(-0.28, 0.632, 0.), V(1.30, 0.018, d - 0.02), 0.004, IRON);
    k.pillow(V(-0.28, 0.685, 0.), V(1.32, 0.095, d), hide_);
    let mut head = k.part(V(0.375, 0.632, 0.), 90., 14.);
    head.board(V(0., 0., 0.295), V(d - 0.02, 0.018, 0.58), 0.004, IRON);
    head.pillow(V(0., 0.053, 0.295), V(d, 0.095, 0.60), hide_);
    // A pillow with the hollow of a head in it.
    head.loft(cloth(0x7f7d72), (12, 10), (6, 5), 0., &|s, t| {
        let (x, z) = (1. - 2. * s, 2. * t - 1.);
        let full = ((1. - x.abs().powf(3.5)) * (1. - z.abs().powf(3.))).max(0.).powf(0.55);
        let dent = 0.05 * (-(x * x * 5. + (z - 0.1) * (z - 0.1) * 5.)).exp();
        V(x * 0.23, 0.098 + 0.085 * full - dent + 0.005 * (x * 9. + z * 5.).sin() * full, 0.36 + z * 0.16)
    });
    // The sheet, pushed to the foot end and over the side. In cross-section it is a line that
    // runs along the top, around the edge and down; the folds stand on that line.
    let phase = k.dice(12) * 6.;
    k.loft(cloth(0x77766c), (44, 27), (44, 9), 0.004, &|s, t| {
        let round = 0.045;
        let flat = 0.50 + 0.05 * (s * 5. + phase).sin();
        let hang = 0.24 + 0.05 * (s * 4.1 + phase * 2.).sin() + 0.03 * (s * 11.).sin();
        let q = (1. - t) * (flat + round * PI * 0.5 + hang);
        let start = 0.27 - flat;
        let (z, h, a) = if q < flat {
            (start + q, 0.736, 0.)
        } else if q < flat + round * PI * 0.5 {
            let a = (q - flat) / round;
            (0.27 + round * a.sin(), 0.736 - round * (1. - a.cos()), a)
        } else {
            (0.27 + round, 0.736 - round - (q - flat - round * PI * 0.5), PI * 0.5)
        };
        // Long folds that begin where somebody pulled, and a heap at the foot end.
        let over = (a / (PI * 0.5)).min(1.);
        let x = 0.30 - 1.18 * s;
        let pulled = |k: f32, n: f32, m: f32| ((s * n + q * m + phase * k).sin() + 0.35 * (s * n * 2.3 - q * m * 1.7).sin()).max(-0.2);
        let lying = 0.010 * pulled(1., 17., 5.) + 0.007 * pulled(2., 9., -14.) + 0.055 * (s - 0.55).max(0.) * (1. + pulled(3., 21., 9.));
        let hanging = 0.013 + 0.016 * (s * 31. + phase + 1.2 * (s * 8.).sin()).sin() * (q - flat).max(0.) / 0.3;
        let out = (lying * (1. - over) + hanging * over).max(0.002);
        V(x - 0.06 * (q * 5. + phase).sin() * (1. - s), h + out * a.cos(), z + out * a.sin())
    });
    // Side rails, one of them down.
    for (s, up) in [(-1.0f32, true), (1., false)] {
        let (h, z) = if up { (0.90, s * 0.33) } else { (0.50, s * 0.345) };
        for dh in [0., -0.13] {
            k.pin(V(-0.58, h + dh, z), V(0.30, h + dh, z), 0.011, CHROME);
        }
        for i in 0..5 {
            let u = -0.58 + 0.22 * i as f32;
            k.pin(V(u, h, z), V(u, h - 0.24, z), 0.008, CHROME);
        }
    }
    k.b.fine = true;
    k.strap(V(-0.10, 0.62, 0.31), V(-0.10, 0.80, 0.), V(-0.10, 0.62, -0.31), X, 0.05, 0x23292c);
    k.loft(plain(0x23292c, 1.4), (10, 1), (5, 1), 0.003, &|p, q| V(0.16 + 0.05 * (q - 0.5), 0.62 - 0.40 * p, -0.318 - 0.012 * (p * 4.).sin()));
    k.block(V(0.16, 0.215, -0.322), V(0.055, 0.035, 0.008), BRUSHED);
    // A chart in a pocket at the foot end.
    k.stick(HEADS, V(-0.972, 0.46, 0.05), (Z * 0.20, Y * 0.28), 0xb8b4a8, 1.);
    k.board(V(-0.962, 0.46, 0.05), V(0.012, 0.31, 0.23), 0.003, plain(0x2a2f31, 0.6));
    k.b.fine = false;
    // The pole in its socket, without a bag.
    k.pin(V(0.86, 0.60, -0.26), V(0.86, 1.62, -0.26), 0.009, CHROME);
    k.hose(&[V(0.75, 1.65, -0.26), V(0.77, 1.62, -0.26), V(0.86, 1.62, -0.26), V(0.95, 1.62, -0.26), V(0.97, 1.65, -0.26)], 0.004, CHROME);
}
/// Black rubber with a yellow lid, so that the trolleys get over the cables. The cables come out
/// at both ends.
fn ramp(k: &mut Bench, n: i32) {
    let black = plain(0x1a1b1c, 0.95);
    for i in 0..n {
        let u = 0.905 * (i as f32 - (n - 1) as f32 * 0.5);
        let askew = 3.4 * (k.dice(i + 21) - 0.5);
        let mut m = k.part(V(u, 0., 0.012 * (k.dice(i + 31) - 0.5)), askew, 0.);
        let shape = [(-0.26, 0.004), (-0.10, 0.046), (0.10, 0.046), (0.26, 0.004)];
        for pair in shape.windows(2) {
            let ((a, p), (b, q)) = (pair[0], pair[1]);
            m.loft(black, (3, 1), (3, 1), 0., &|s, t| V(0.45 - 0.90 * s, p + (q - p) * t, a + (b - a) * t));
        }
        // Ribs, so that nobody slips, and the lid.
        let ribs: Vec<(V, V, u32, f32)> = (0..8).flat_map(|j| [-1., 1.].map(|s| (V(-0.39 + 0.111 * j as f32, 0.026, s * 0.18), V(0.030, 0.012, 0.11), 0x232425, 0.9))).collect();
        m.b.fine = true;
        m.blocks(prints::SMOOTH, &ribs);
        m.b.fine = false;
        m.board(V(0., 0.049, 0.), V(0.888, 0.012, 0.185), 0.003, plain(0x7c6420, 0.8));
        for s in [-1., 1.] {
            m.block(V(s * 0.449, 0.024, 0.), V(0.004, 0.044, 0.20), black);
        }
    }
    let end = 0.905 * n as f32 * 0.5;
    for (i, z) in [-0.055, -0.02, 0.02, 0.06].into_iter().enumerate() {
        let r = 0.010 + 0.003 * (i % 2) as f32;
        let f = i as f32;
        k.hose(&[V(end - 0.02, 0.018, z), V(end + 0.12, 0.014, z * 1.3), V(end + 0.34, 0.013, -0.10 + z * 2.), V(end + 0.52 + 0.05 * f, 0.013, -0.42 - 0.05 * f)], r, RUBBER);
        k.hose(&[V(-end + 0.02, 0.018, z), V(-end - 0.14, 0.014, z * 1.4), V(-end - 0.32, 0.013, -0.06 + z * 2.), V(-end - 0.50, 0.05, -0.34 - 0.06 * f), V(-end - 0.56, 0.16, -0.50 - 0.05 * f)], r, RUBBER);
    }
}

/// The scanner. Its cover is one smooth body: a rounded square outside, a tube inside.
fn ring(k: &mut Bench) {
    let c = V(0., 1.05, 0.);
    let bore = 0.355;
    // A point of the cover: the angle, how far out from the tube (0) to the edge (1), how far
    // to the front.
    let point = |a: f32, out: f32, v: f32| {
        let (s, co) = a.sin_cos();
        let n = 3.4;
        let r = (co.abs() / 1.08).powf(n) + (s.abs() / 0.97).powf(n);
        let edge = r.powf(-1. / n);
        let r = bore + (edge - bore) * out;
        c + V(co * r, s * r, v)
    };
    let shell = plain(0x9b9b91, 0.42);
    // The side view of the cover, from the back of the tube around to its front.
    let line: Vec<V> = [
        (0.0, -0.30), (0.05, -0.37), (0.30, -0.42), (0.80, -0.45), (0.95, -0.43), (1.0, -0.36), (1.0, 0.0), (1.0, 0.36), (0.95, 0.435),
        (0.80, 0.46), (0.42, 0.455), (0.26, 0.40), (0.08, 0.28), (0.0, 0.20), (0.0, -0.05), (0.0, -0.30),
    ]
    .map(|(o, v)| V(o, v, 0.))
    .to_vec();
    let body = |s: f32, t: f32| {
        let q = through(&line, t * 15.);
        point(s * TAU, q.0.clamp(0., 1.), q.1)
    };
    k.loft(shell, (56, 45), (4, 3), 0., &body);
    k.board(V(0., 0.06, 0.), V(1.7, 0.12, 0.82), 0.02, plain(0x34393b, 0.7));
    // It throws a shadow like the box it is.
    for (low, high) in [((-1.0, 0.1), (-0.40, 1.95)), ((0.40, 0.1), (1.0, 1.95)), ((-0.40, 0.1), (0.40, 0.68)), ((-0.40, 1.42), (0.40, 1.95))] {
        let (a, b) = (k.at(low.0, low.1, -0.38), k.at(high.0, high.1, 0.38));
        k.b.solids_for_light.push(bake::Solid::new(least(a, b), most(a, b), shell));
    }
    // Joints between the parts of the cover, and the dark band around the tube with its light.
    let seam = |k: &mut Bench, a: f32, from: f32, to: f32| {
        let pts: Vec<V> = (0..=16)
            .map(|i| {
                let q = through(&line, from + (to - from) * i as f32 / 16.);
                let p = point(a, q.0.clamp(0., 1.), q.1);
                p + (p - V(c.0, c.1, p.2)).unit() * 0.0006 + Z * (0.0008 * q.1.signum())
            })
            .collect();
        k.hose(&pts, 0.0022, DARK);
    };
    for a in [38f32, 142., 218., 322.] {
        seam(k, a.to_radians(), 2., 11.);
    }
    let around = |out: f32, v: f32, from: f32, to: f32, n: usize| -> Vec<V> { (0..=n).map(|i| point((from + (to - from) * i as f32 / n as f32).to_radians(), out, v)).collect() };
    k.hose(&around(1.002, 0.17, 0., 360., 40), 0.0022, DARK);
    let band = |s: f32, t: f32| {
        let q = through(&line, 10.35 + t * 1.15);
        point(s * TAU, q.0.clamp(0., 1.), q.1 + 0.004)
    };
    k.loft(plain(0x0c0e10, 0.12), (56, 5), (7, 5), 0., &band);
    let q = through(&line, 11.0);
    let glow: Vec<V> = (0..=56).map(|i| point(i as f32 * TAU / 56., q.0, q.1 + 0.008)).collect();
    k.hose(&glow, 0.0035, Paint(GLOW, 0x9fd8e8, 1.));
    // Displays beside and above the opening.
    for s in [-1., 1.] {
        k.board(V(s * 0.74, 1.30, 0.462), V(0.17, 0.235, 0.02), 0.008, plain(0x24282b, 0.5));
        k.print(SCANNER, V(s * 0.74, 1.30, 0.4728), (0.155, 0.2214));
        k.print(SIGN_MAGNET, V(s * 0.80, 0.72, 0.4615), (0.10, 0.10));
    }
    k.board(V(0., 1.72, 0.463), V(0.33, 0.20, 0.018), 0.008, plain(0x141719, 0.35));
    k.glass(SCREEN_FIELD, V(0., 1.72, 0.4728), (0.30, 0.16875), 0.9);
    // On its right side a cover is off. The coils behind it are what costs so much.
    inside_of_the_ring(k);
    bed(k);
    exhaust(k);
    // Thick cables leave at the back and go up to the tray below the ceiling.
    for i in 0..5 {
        let u = -0.62 + 0.085 * i as f32;
        k.hose(&[V(u, 1.88, -0.36), V(u, 2.14, -0.40), V(u + 0.03, 2.35, -0.30 + 0.05 * i as f32), V(u, 2.62, -0.2 + 0.05 * i as f32)], 0.017 + 0.004 * (i % 2) as f32, if i == 3 { plain(0x7a6a1e, 0.8) } else { RUBBER });
    }
    k.b.fine = true;
    k.print(SIGN_VOLT, V(-0.62, 0.42, 0.4595), (0.09, 0.09));
    k.b.fine = false;
}
/// Copper, aluminium, and more cables than anybody can explain.
fn inside_of_the_ring(k: &mut Bench) {
    // Seen from the side: `u` points to the back of the ring, `v` out of it.
    let mut s = k.part(V(1.075, 1.05, 0.), 90., 0.);
    s.board(V(0., 0., 0.004), V(0.56, 0.86, 0.012), 0.002, plain(0x0d0e0f, 0.9));
    for (x, y, w, h) in [(0., 0.43, 0.58, 0.02), (0., -0.43, 0.58, 0.02), (-0.28, 0., 0.02, 0.88), (0.28, 0., 0.02, 0.88)] {
        s.board(V(x, y, 0.008), V(w, h, 0.02), 0.003, plain(0x8b8b82, 0.5));
    }
    let copper = metal(0x9a5a34, 0.34);
    for (j, y) in [0.22, -0.02].into_iter().enumerate() {
        // A coil: windings lying side by side.
        for i in 0..9 {
            let r = 0.045 + 0.0085 * i as f32;
            let pts: Vec<V> = (0..=20)
                .map(|q| {
                    let a = q as f32 * TAU / 20.;
                    let press = |x: f32| x.signum() * x.abs().powf(0.6);
                    V(-0.10 + press(a.cos()) * (r + 0.05), y + press(a.sin()) * r, 0.018 + 0.004 * (i % 2) as f32)
                })
                .collect();
            s.hose(&pts, 0.0042, copper);
        }
        s.board(V(-0.10, y, 0.018), V(0.11, 0.05, 0.02), 0.004, metal(0x6d7579, 0.4));
        s.block(V(-0.10, y + 0.115, 0.024), V(0.05, 0.014, 0.012), plain(0x9a7a1c, 0.8 + j as f32 * 0.1));
    }
    s.print(REAR_A, V(0.02, 0.385, 0.0112), (0.50, 0.047));
    s.print(SUPPLY, V(0.155, 0.20, 0.0112), (0.20, 0.1375));
    s.board(V(0.16, 0.02, 0.03), V(0.17, 0.14, 0.045), 0.005, metal(0x7d8488, 0.5));
    for i in 0..7 {
        s.block(V(0.16, -0.04 + 0.02 * i as f32, 0.056), V(0.16, 0.006, 0.012), ZINC);
    }
    s.b.fine = true;
    for i in 0..9 {
        let u = -0.22 + 0.05 * i as f32;
        let tint = [0x7e2a26, 0x1a1c1e, 0x27507e, 0x1a1c1e, 0x8f8c84, 0x9a7a1c][i % 6];
        s.hose(&[V(u, 0.36, 0.012), V(u + 0.02, 0.10 + 0.05 * (i % 3) as f32, 0.050), V(0.02 + 0.012 * i as f32, -0.20, 0.045 + 0.005 * (i % 2) as f32), V(-0.12 + 0.03 * i as f32, -0.41, 0.014)], 0.0042, plain(tint, 0.7));
    }
    s.led(V(0.22, 0.32, 0.013), 0.006, 0xff4a2a);
    s.led(V(0.20, 0.32, 0.013), 0.006, 0x3adf6a);
    s.b.fine = false;
    // The cover itself leans against the foot of the ring.
    let mut c = s.part(V(0.12, -1.035, 0.17), 8., 14.);
    c.board(V(0., 0.44, 0.), V(0.56, 0.88, 0.016), 0.006, plain(0x9b9b91, 0.42));
    c.print(SIGN_VOLT, V(0.16, 0.66, 0.0088), (0.09, 0.09));
}
/// The bed of the scanner, on a lift. It slides into the tube.
fn bed(k: &mut Bench) {
    let shell = plain(0x9b9b91, 0.42);
    k.board(V(0., 0.05, 1.30), V(0.62, 0.10, 1.36), 0.03, plain(0x34393b, 0.7));
    k.board(V(0., 0.40, 1.30), V(0.50, 0.62, 1.16), 0.045, shell);
    for h in [0.2, 0.3, 0.4, 0.5] {
        k.block(V(0., h, 1.885), V(0.44, 0.004, 0.002), DARK);
    }
    k.board(V(0., 0.75, 1.18), V(0.42, 0.10, 2.36), 0.02, plain(0x2b2f31, 0.5));
    // A hollow board of carbon fibre. Black, and always cold.
    let plate = |s: f32, t: f32| {
        let x = 1. - t * 2.;
        V(x * 0.245, 0.812 + 0.055 * x.abs().powf(2.4), -0.32 + 2.74 * s)
    };
    k.loft(plain(0x15181a, 0.28), (16, 10), (4, 5), 0.022, &plate);
    for (i, long) in [0.52, 0.60, 0.60, 0.62].into_iter().enumerate() {
        let from: f32 = [0.0, 0.53, 1.14, 1.75][i];
        k.pillow(V(0., 0.848, from + long * 0.5), V(0.40, 0.055, long), hide(0x2c3436, 0.75));
    }
    // Paper over the foot end, for the next one.
    let paper = |s: f32, t: f32| {
        let long = s * 1.05;
        let x = 1. - 2. * t;
        let wave = 0.006 * (s * 31. + x * 5.).sin() + 0.004 * (s * 67. - x * 9.).sin();
        let (h, v) = if long < 0.70 { (0.885 + wave, 1.72 + long) } else { (0.885 - (long - 0.70) * 0.98 + wave, 2.425 + 0.02 * ((long - 0.70) * 9.).sin()) };
        V(x * 0.205 + 0.008 * (s * 12.).sin(), h, v)
    };
    k.loft(plain(0x8d8f8a, 1.6), (34, 8), (6, 4), 0.002, &paper);
    k.b.fine = true;
    // The holder for the head, with its own small frame.
    k.board(V(0., 0.88, -0.12), V(0.28, 0.03, 0.26), 0.01, plain(0x8f8c84, 0.5));
    for s in [-1., 1.] {
        k.pillow(V(s * 0.11, 0.945, -0.12), V(0.05, 0.12, 0.20), hide(0x3a3d40, 0.8));
        k.pin(V(s * 0.15, 0.88, -0.05), V(s * 0.15, 1.10, -0.05), 0.006, BRUSHED);
        k.pin(V(s * 0.255, 0.80, 0.4), V(s * 0.255, 0.80, 2.2), 0.008, BRUSHED);
    }
    k.hose(&[V(-0.15, 1.10, -0.05), V(-0.13, 1.17, -0.05), V(0., 1.20, -0.05), V(0.13, 1.17, -0.05), V(0.15, 1.10, -0.05)], 0.006, BRUSHED);
    k.strap(V(-0.25, 0.82, 0.85), V(0., 0.905, 0.85), V(0.25, 0.82, 0.85), Z, 0.05, 0x23292c);
    // One belt hangs down to the floor.
    k.loft(plain(0x23292c, 1.4), (12, 1), (6, 1), 0.003, &|p, q| V(0.262 + 0.015 * (p * 5.).sin(), 0.82 - 0.62 * p, 1.42 + 0.05 * (q - 0.5) + 0.03 * p));
    k.block(V(0.27, 0.20, 1.45), V(0.008, 0.035, 0.055), BRUSHED);
    // Buttons on the side of the lift.
    k.print(KEYPAD, V(0.17, 0.60, 1.8805), (0.07, 0.102));
    k.led(V(-0.18, 0.64, 1.8805), 0.007, 0x4adf7a);
    k.b.fine = false;
}

/// A long table with too many screens. The keys in the middle move the ring.
fn console(k: &mut Bench) {
    let top = 0.76;
    k.board(V(0., top - 0.016, 0.), V(2.4, 0.032, 0.82), 0.004, plain(0x2b2f32, 0.5));
    for s in [-1., 1.] {
        k.board(V(s * 1.14, (top - 0.032) * 0.5, -0.02), V(0.04, top - 0.032, 0.70), 0.004, ZINC);
    }
    k.board(V(0., 0.46, -0.36), V(2.24, 0.52, 0.018), 0.003, ZINC);
    // The sloped panel, then the screens behind it.
    let mut p = k.part(V(-0.10, top + 0.045, 0.14), 0., -14.);
    p.board(V(0., -0.008, 0.), V(0.72, 0.05, 0.32), 0.008, plain(0x3b4043, 0.55));
    p.stick(CONSOLE, V(0., 0.0175, 0.), (X * 0.67, Z * -0.293), 0xffffff, 1.);
    monitor(k, V(-0.72, top, -0.14), 20., (0.54, 0.3375), SCREEN_SLICES, 1.);
    monitor(k, V(-0.10, top, -0.22), 0., (0.54, 0.3375), SCREEN_CUT, 1.);
    monitor(k, V(0.55, top, -0.16), -18., (0.46, 0.2875), SCREEN_LIST, 0.8);
    // An older one with a deep back, for the heart.
    k.board(V(1.0, top + 0.15, -0.14), V(0.30, 0.27, 0.32), 0.014, plain(0x8a887b, 0.6));
    k.board(V(1.0, top + 0.16, 0.022), V(0.27, 0.20, 0.012), 0.006, BLACK);
    k.glass(SCREEN_HEART, V(1.0, top + 0.165, 0.0288), (0.24, 0.135), 0.9);
    k.print(MONITOR_KEYS, V(1.0, top + 0.045, 0.0212), (0.25, 0.05));
    k.b.fine = true;
    // Keyboard, a microphone on a neck, a hand-held button on its cable.
    k.board(V(-0.74, top + 0.011, 0.20), V(0.44, 0.022, 0.15), 0.006, BLACK);
    let keys: Vec<(V, V, u32, f32)> = (0..56)
        .map(|i| {
            let (x, z) = ((i % 14) as f32, (i / 14) as f32);
            (V(-0.94 + 0.0305 * x, top + 0.026, 0.148 + 0.031 * z), V(0.026, 0.009, 0.026), if i % 13 == 0 { 0x51565a } else { 0x2d3134 }, 0.7)
        })
        .collect();
    k.blocks(prints::SMOOTH, &keys);
    k.drum(V(0.40, top, 0.12), V(0.40, top + 0.03, 0.12), (0.05, 0.045), BLACK, 16);
    k.hose(&[V(0.40, top + 0.03, 0.12), V(0.40, top + 0.20, 0.13), V(0.37, top + 0.30, 0.20), V(0.35, top + 0.31, 0.25)], 0.0045, ZINC);
    k.drum(V(0.352, top + 0.312, 0.24), V(0.34, top + 0.305, 0.30), (0.012, 0.015), BLACK, 10);
    k.board(V(0.60, top + 0.018, 0.24), V(0.05, 0.035, 0.12), 0.012, plain(0x7a3a1c, 0.6));
    k.hose(&[V(0.60, top + 0.02, 0.18), V(0.62, top + 0.006, 0.08), V(0.72, top + 0.006, 0.02), V(0.75, top + 0.03, -0.12)], 0.004, RUBBER);
    for (i, (u, v, turn)) in [(0.14, 0.33, 4.), (0.80, 0.24, -12.), (-0.44, 0.34, 9.)].into_iter().enumerate() {
        let mut q = k.part(V(u, top + 0.0015 + 0.0008 * i as f32, v), turn, 0.);
        q.stick([MEMO.cell(0, 2, 2), ROTA, MEMO.cell(2, 2, 2)][i], O, [(X * 0.12, Z * -0.12), (X * 0.21, Z * -0.15), (X * 0.11, Z * -0.11)][i], 0xd8d4c8, 1.);
    }
    // Under the table: computers, and the cables of all of it.
    for (i, u) in [0.72, 0.94].into_iter().enumerate() {
        k.board(V(u, 0.24, -0.08), V(0.18, 0.42, 0.44), 0.006, plain(0x24282b, 0.6));
        k.stick(SERVER_B.part(0., 0., 0.42, 1.), V(u, 0.30, 0.1408), (Y * 0.38, X * -0.16), 0xffffff, 1.);
        k.led(V(u - 0.05 + 0.1 * i as f32, 0.07, 0.141), 0.006, 0x57b8e8);
    }
    for i in 0..9 {
        let u = -1.0 + 0.24 * i as f32;
        let end = 0.62 + 0.045 * (i % 5) as f32;
        k.hose(&[V(u, top - 0.04, -0.30), V(u + 0.05, 0.50 - 0.04 * (i % 4) as f32, -0.28), V((u + end) * 0.5, 0.10 + 0.05 * (i % 3) as f32, -0.24), V(end, 0.12 + 0.04 * (i % 3) as f32, -0.27)], 0.004 + 0.001 * (i % 3) as f32, RUBBER);
    }
    k.b.fine = false;
}
/// Steel below, glass with lead in it above. The panes are part of the level.
fn shield(k: &mut Bench) {
    let steel = metal(0x5d676b, 0.55);
    for i in 0..3 {
        k.board(V(-0.866 + 0.866 * i as f32, 0.53, 0.), V(0.862, 0.94, 0.09), 0.006, steel);
        k.b.fine = true;
        for s in [-1., 1.] {
            for h in [0.14, 0.92] {
                k.drum(V(-0.866 + 0.866 * i as f32 + s * 0.39, h, 0.045), V(-0.866 + 0.866 * i as f32 + s * 0.39, h, 0.050), (0.009, 0.008), ZINC, 8);
            }
        }
        k.b.fine = false;
    }
    k.block(V(0., 0.03, 0.), V(2.6, 0.06, 0.11), DARK);
    for s in [-1., 1.] {
        k.board(V(s * 1.26, 1.03, 0.), V(0.08, 2.06, 0.12), 0.006, steel);
    }
    k.board(V(0., 1.02, 0.), V(2.46, 0.05, 0.12), 0.006, steel);
    k.board(V(0., 2.01, 0.), V(2.46, 0.10, 0.12), 0.006, steel);
    k.print(SIGN_MAGNET, V(-0.95, 0.72, 0.0456), (0.20, 0.20));
    k.stick(SIGN_MAGNET, V(0.95, 0.72, -0.0456), (X * -0.20, Y * 0.20), 0xffffff, 1.);
    k.stick(NOTICE_WAKE, V(0.1, 0.62, -0.0456), (X * -0.24, Y * 0.336), 0xffffff, 1.);
}

/// Cloth in folds on small hooks. The rail goes on around the bed.
fn curtain(k: &mut Bench, wide: f32) {
    let top = 2.30;
    let rail = metal(0x8d9497, 0.45);
    let far = 1.9f32.max(wide * 0.5 + 0.35);
    k.board(V(0., top + 0.02, 0.), V(far * 2., 0.026, 0.022), 0.004, rail);
    for s in [-0.86, 0., 0.86] {
        let u = s * far;
        k.pin(V(u, top + 0.03, 0.), V(u, 4.6, 0.), 0.007, rail);
        k.drum(V(u, 4.57, 0.), V(u, 4.6, 0.), (0.035, 0.035), rail, 12);
    }
    // Between two hooks the cloth bulges once. Further down some folds swallow their
    // neighbours, and all of it drifts a little to one side.
    let folds = (wide * 8.).round().max(5.);
    let phase = k.dice(3) * 6.;
    let lean = 0.05 * (k.dice(5) - 0.5);
    let shape = |s: f32, t: f32| {
        let a = s * folds * TAU + phase + 1.3 * (s * 7.1 + phase).sin() + 0.8 * (s * 17.3).sin();
        let b = s * folds * 0.62 * TAU + phase * 1.7 + 1.6 * (s * 5.3 + phase * 2.).sin();
        let q = (t * 1.25).min(1.).powf(0.8);
        let top_fold = a.sin() + 0.28 * (a * 2. + 0.7).sin();
        let low_fold = b.sin() + 0.35 * (b * 2. + phase).sin() + 0.25 * (a * 1.1).sin();
        let deep = 0.018 + 0.022 * q + 0.014 * (s * 6.3 + phase).sin();
        let out = (top_fold * (1. - q) + low_fold * q) * deep + 0.045 * q * (s * 4.4 + phase + t).sin();
        let x = -wide * 0.5 + wide * s + 0.016 * a.cos() * (1. - q) + 0.026 * b.cos() * q + lean * t;
        let sag = 0.022 * (1. - (s * folds * PI).sin().abs()) * (1. - t).powi(6);
        let hem = 0.020 * (s * 9.7 + phase).sin() * t + 0.006 * b.sin() * t;
        V(-x, top - 0.012 - sag - (top - 0.19) * t + hem, out)
    };
    let tint = [0x5f6d68, 0x66716c, 0x5b6a6b][(k.dice(9) * 3.) as usize % 3];
    k.loft(cloth(tint), (folds as usize * 7, 9), (14, 3), 0.003, &shape);
    k.b.fine = true;
    for i in 0..folds as i32 {
        let u = -wide * 0.5 + wide * (i as f32 + 0.5) / folds;
        k.hoop(V(u, top - 0.004, 0.), (X, Y), 0.011, 0.0018, rail);
    }
    k.b.fine = false;
}

/// A basin on the wall, a dispenser for soap, one for towels, and a sign that nobody reads.
fn washstand(k: &mut Bench) {
    let wall = -0.24;
    let steel = metal(0x8b9295, 0.36);
    k.board(V(0., 1.22, wall + 0.006), V(0.86, 0.94, 0.012), 0.003, plain(0x858b87, 0.35));
    let bowl = |s: f32, t: f32| {
        let a = -s * TAU;
        let press = |x: f32| x.signum() * x.abs().powf(0.62);
        let (r, h) = if t < 0.25 { (1.12 - t * 0.2, 0.01 * (t * 12.6).sin()) } else if t < 0.7 { (1.07 - (t - 0.25) * 0.35, -(t - 0.25) * 0.36) } else { (0.91 * (1. - (t - 0.7) / 0.3).max(0.12), -0.162 - (t - 0.7) * 0.05) };
        V(press(a.cos()) * 0.26 * r, 0.88 + h, 0.02 + press(a.sin()) * 0.185 * r)
    };
    k.loft(steel, (32, 14), (8, 7), 0., &bowl);
    let under = |s: f32, t: f32| {
        let a = s * TAU;
        let press = |x: f32| x.signum() * x.abs().powf(0.62);
        let r = 1.12 - 0.55 * t.powf(2.2);
        V(press(a.cos()) * 0.26 * r, 0.878 - 0.24 * t, 0.02 + press(a.sin()) * 0.185 * r)
    };
    k.loft(steel, (32, 6), (8, 6), 0., &under);
    k.hose(&[V(0., 0.66, 0.02), V(0., 0.50, 0.02), V(0., 0.43, -0.04), V(0., 0.46, -0.12), V(0., 0.46, wall)], 0.019, CHROME);
    k.b.fine = true;
    k.stick(DRAIN, V(0., 0.7055, 0.02), (X * 0.06, Z * -0.06), 0xffffff, 1.);
    k.board(V(0., 1.06, wall + 0.03), V(0.20, 0.05, 0.05), 0.01, CHROME);
    k.hose(&[V(0., 1.06, wall + 0.05), V(0., 1.10, wall + 0.10), V(0., 1.12, wall + 0.18), V(0., 1.07, wall + 0.235)], 0.011, CHROME);
    for s in [-1., 1.] {
        k.board(V(s * 0.115, 1.075, wall + 0.09), V(0.02, 0.007, 0.13), 0.003, CHROME);
    }
    k.board(V(-0.30, 1.36, wall + 0.06), V(0.12, 0.24, 0.10), 0.012, plain(0x8f918b, 0.45));
    k.block(V(-0.30, 1.26, wall + 0.115), V(0.07, 0.03, 0.012), plain(0x3a4a5a, 0.5));
    k.board(V(0.27, 1.40, wall + 0.065), V(0.28, 0.32, 0.12), 0.01, metal(0x858c90, 0.5));
    k.loft(plain(0x90928b, 1.6), (6, 6), (6, 6), 0.002, &|s, t| V(0.35 - 0.17 * t, 1.245 - 0.10 * s, wall + 0.075 + 0.03 * s + 0.006 * (t * 9.).sin()));
    k.print(NOTICE_CONSENT, V(-0.02, 1.50, wall + 0.0135), (0.22, 0.308));
    k.b.fine = false;
}

/// Three steel bottles behind a chain, with their gauges and hoses.
fn bottles(k: &mut Bench) {
    for i in 0..3 {
        let u = -0.27 + 0.27 * i as f32;
        let (tint, collar) = [(0x30454f, 0x9aa19c), (0x4d5250, 0x7e2a22), (0x3e4a3c, 0x9a7a1c)][i];
        k.lathe(V(u, 0., 0.), &[(0.098, 0.), (0.112, 0.015), (0.112, 1.18), (0.106, 1.24)], metal(tint, 0.6), 20);
        k.lathe(V(u, 1.24, 0.), &[(0.106, 0.), (0.080, 0.065), (0.036, 0.10), (0.032, 0.14)], metal(collar, 0.6), 20);
        k.wrap(CYLINDER_TAG, V(u, 0.72, 0.), 0.1128, (0., 0.24), (-32. + 9. * i as f32, 32. + 9. * i as f32), 6);
        k.b.fine = true;
        k.drum(V(u, 1.38, 0.), V(u, 1.46, 0.), (0.02, 0.018), metal(0x8f7c4e, 0.4), 12);
        k.hoop(V(u, 1.475, 0.), (X, Z), 0.034, 0.006, plain(0x1f2224, 0.6));
        if i != 2 {
            k.drum(V(u, 1.42, 0.01), V(u, 1.42, 0.09), (0.014, 0.018), metal(0x8f7c4e, 0.4), 10);
            for (s, g) in [(-1., GAUGE_BAR), (1., GAUGE_VACUUM)] {
                let c = V(u + s * 0.042, 1.45, 0.085);
                k.drum(c - Z * 0.02, c + Z * 0.012, (0.031, 0.031), metal(0x8f7c4e, 0.35), 16);
                k.print(g, c + Z * 0.0128, (0.056, 0.056));
            }
            let p = V(u, 1.40, 0.09);
            k.hose(&[p, p + V(0., -0.09, 0.03), p + V(0.04, -0.62, 0.035), V(u + 0.05, 0.40, 0.13), V(0.36, 0.55, 0.05), V(0.41, 0.98, -0.10)], 0.0065, plain([0x27507e, 0x7e2a22][i], 0.6));
        }
        k.b.fine = false;
    }
    k.board(V(0., 0.98, -0.135), V(0.86, 0.05, 0.03), 0.004, ZINC);
    let chain: Vec<(V, V, u32, f32)> = (0..34)
        .map(|i| {
            let t = i as f32 / 33.;
            let sag = 0.05 * (t * 3. * PI).sin().abs();
            (V(-0.40 + 0.80 * t, 0.99 - sag, 0.121 - 0.02 * (t * 3. * PI).sin().abs() * 0.), if i % 2 == 0 { V(0.026, 0.004, 0.013) } else { V(0.026, 0.013, 0.004) }, 0x8a9195, 2.45)
        })
        .collect();
    k.blocks(prints::SMOOTH, &chain);
}
