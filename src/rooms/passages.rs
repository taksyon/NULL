//! What stands and hangs in the corridors of the laboratories and the archive: handrails and the
//! seats of those who wait, laundry, notices, switches, and pipes that lead from one room to
//! the next.
//!
//! gear.rs says where each piece stands and what of it is solid, parts.rs has the small parts.
use super::parts::*;
use super::*;
use level::plans::gear::{Gear, Unit, UNITS};

pub fn build(b: &mut Builder) {
    for unit in UNITS {
        piece(b, unit);
    }
}
/// One of them, if it is described in this file.
pub fn piece(b: &mut Builder, unit: &Unit) {
    let k = &mut bench(b, unit);
    match unit.what {
        Gear::Handrail(w) => handrail(k, w),
        Gear::Corner(side) => corner(k, side as f32),
        Gear::Waiting(n) => waiting(k, n as i32),
        Gear::Linen => linen(k),
        Gear::Noticeboard => noticeboard(k),
        Gear::Dispenser => dispenser(k),
        Gear::Switches(n) => switches(k, n as i32),
        Gear::Plate(i) => plate(k, i as usize),
        Gear::Conduits(w) => conduits(k, w),
        Gear::Coolant(w) => coolant(k, w),
        Gear::Coldline => coldline(k),
        Gear::Downpipe => downpipe(k),
        Gear::Paper(i) => paper(k, i as usize),
        Gear::Wayfinder(i) => wayfinder(k, i as usize),
        Gear::Pile => pile(k),
        Gear::Fusebox(open) => fusebox(k, open),
        Gear::Cage => cage(k),
        _ => {}
    }
    k.b.fine = false;
}

/// A plank of dark wood at the height of a hand. Half of those who come through here need it.
fn handrail(k: &mut Bench, w: f32) {
    let wood = Paint(WOOD, 0x4e3a29, 0.62);
    k.board(V(0., 0.92, 0.082), V(w, 0.135, 0.028), 0.010, wood);
    for s in [-1., 1.] {
        // Its ends turn back to the wall, so that no sleeve gets caught.
        k.board(V(s * (w * 0.5 - 0.012), 0.92, 0.038), V(0.024, 0.128, 0.076), 0.008, wood);
    }
    let n = (w / 0.95).ceil().max(1.) as i32;
    k.b.fine = true;
    for i in 0..=n {
        let u = -w * 0.5 + 0.12 + (w - 0.24) * i as f32 / n as f32;
        k.blocks(prints::SMOOTH, &[
            (V(u, 0.90, 0.036), V(0.034, 0.012, 0.068), 0x4a5054, 2.6),
            (V(u, 0.905, 0.003), V(0.050, 0.095, 0.006), 0x4a5054, 2.6),
        ]);
    }
    k.b.fine = false;
}
/// Steel around a corner that every trolley hits. `s`: on which side of the corner its front is.
fn corner(k: &mut Bench, s: f32) {
    let steel = metal(0x6d7478, 0.55);
    k.block(V(s * 0.0325, 0.80, 0.002), V(0.065, 1.40, 0.004), steel);
    k.block(V(-s * 0.002, 0.80, -0.0325), V(0.004, 1.40, 0.065), steel);
    k.b.fine = true;
    for h in [0.16, 0.58, 1.02, 1.44] {
        k.pin(V(s * 0.045, h, 0.003), V(s * 0.045, h, 0.0055), 0.006, ZINC);
        k.pin(V(-s * 0.003, h, -0.045), V(-s * 0.0055, h, -0.045), 0.006, ZINC);
    }
    k.b.fine = false;
}
/// Shells of plastic on a beam. One is missing, one has a crack that was sewn with wire.
fn waiting(k: &mut Bench, n: i32) {
    let each = 0.54;
    let w = each * n as f32;
    k.board(V(0., 0.36, -0.03), V(w - 0.08, 0.05, 0.07), 0.006, IRON);
    for s in [-1., 1.] {
        let u = s * (w * 0.5 - 0.34);
        k.board(V(u, 0.18, -0.03), V(0.05, 0.32, 0.05), 0.005, IRON);
        k.board(V(u, 0.016, -0.02), V(0.055, 0.032, 0.48), 0.008, IRON);
        for z in [-0.24, 0.20] {
            k.pin(V(u, 0., z), V(u, 0.012, z), 0.022, RUBBER);
        }
    }
    let line = [(0.235, 0.028), (0.220, 0.052), (0.10, 0.044), (-0.06, 0.030), (-0.155, 0.052), (-0.215, 0.150), (-0.250, 0.300), (-0.272, 0.415), (-0.282, 0.425)].map(|(v, h)| V(0., h, v));
    for i in 0..n {
        let u = (i as f32 - (n - 1) as f32 * 0.5) * each;
        k.block(V(u, 0.392, -0.03), V(0.16, 0.010, 0.18), ZINC);
        if i == 2 {
            for (x, z) in [(-0.05, -0.09), (0.05, -0.09), (-0.05, 0.03), (0.05, 0.03)] {
                k.pin(V(u + x, 0.395, z), V(u + x, 0.410, z), 0.007, BRUSHED);
            }
            continue;
        }
        let mut q = k.part(V(u, 0.395, 0.), 3. * (k.dice(i + 4) - 0.5), 0.);
        let tint = [0x2f474c, 0x324a4e, 0x2f474c, 0x59402e, 0x2d4549, 0x334b50][i as usize % 6];
        q.loft(plain(tint, 0.42), (18, 10), (6, 5), 0.007, &|s, t| {
            let p = through(&line, s * 8.);
            let x = t * 2. - 1.;
            // The rim is turned up at the sides and narrower at the top.
            let wide = 0.232 - 0.030 * (s - 0.55).max(0.) - 0.02 * (0.12 - s).max(0.) * 8.;
            let rim = 0.030 * x.abs().powf(5.);
            V(x * wide, p.1 + rim * (1. - s), p.2 + rim * s)
        });
        q.b.fine = true;
        // A slot to carry it by.
        q.block(V(0., 0.36, -0.2595), V(0.10, 0.022, 0.004), BLACK);
        q.b.fine = false;
    }
    k.b.fine = true;
    // Somebody left the papers and went.
    let mut p = k.part(V(-each * (n - 1) as f32 * 0.5 + 0.03, 0.4475, 0.03), 24., -3.);
    p.stick(DEED, O, (X * 0.21, Z * -0.294), 0xcfcbbe, 1.2);
    p.stick(NOTICE_CONSENT, V(0.025, -0.0008, 0.015), (X * 0.21, Z * -0.294), 0xb5b1a4, 1.2);
    let cup = V(w * 0.5 - 0.22, 0., 0.33);
    k.lathe(cup, &[(0.026, 0.), (0.037, 0.090), (0.039, 0.092), (0.035, 0.088), (0.024, 0.006), (0., 0.005)], plain(0x7d7768, 0.8), 14);
    k.b.fine = false;
}
/// A sack on a frame. What is in it goes to the furnace, not to the laundry.
fn linen(k: &mut Bench) {
    let (w, d, h) = (0.92, 0.56, 0.90);
    let tube = metal(0x7f868a, 0.42);
    k.castors(w, d, 0.055);
    for s in [-1., 1.] {
        k.pin(V(-w * 0.5, 0.15, s * d * 0.5), V(w * 0.5, 0.15, s * d * 0.5), 0.013, tube);
        k.pin(V(-w * 0.5, h, s * d * 0.5), V(w * 0.5, h, s * d * 0.5), 0.013, tube);
        k.pin(V(s * w * 0.5, 0.15, -d * 0.5), V(s * w * 0.5, 0.15, d * 0.5), 0.013, tube);
        k.pin(V(s * w * 0.5, h, -d * 0.5), V(s * w * 0.5, h, d * 0.5), 0.013, tube);
        for t in [-1., 1.] {
            k.pin(V(s * w * 0.5, 0.11, t * d * 0.5), V(s * w * 0.5, h, t * d * 0.5), 0.013, tube);
        }
    }
    k.bar(V(w * 0.5, h, -d * 0.5 + 0.05), V(w * 0.5, h, d * 0.5 - 0.05), V(0.09, 0.10, 0.), 0.011, tube);
    // The sack is laced to the upper frame and sags between the posts.
    let canvas = cloth(0x4d5149);
    let around = |s: f32| {
        let q = (s * 4.).rem_euclid(4.);
        let (side, t) = (q as i32, q.fract());
        let (x, z) = (w * 0.5 - 0.012, d * 0.5 - 0.012);
        match side {
            0 => V(x - 2. * x * t, 0., z),
            1 => V(-x, 0., z - 2. * z * t),
            2 => V(-x + 2. * x * t, 0., -z),
            _ => V(x, 0., -z + 2. * z * t),
        }
    };
    k.loft(canvas, (48, 10), (6, 5), 0.004, &|s, t| {
        let p = around(1. - s);
        let mid = 1. - (2. * ((s * 4.).fract()) - 1.).powi(2);
        let belly = 0.035 * (t * PI).sin() * mid - 0.05 * t * t;
        let out = V(p.0.signum() * (p.0.abs() / (w * 0.5)).powi(8), 0., p.2.signum() * (p.2.abs() / (d * 0.5)).powi(8));
        let fold = 0.007 * (s * 90. + t * 4.).sin() * (0.3 + t);
        V(p.0, h + 0.012 - 0.030 * mid * (1. - t).powi(4) - 0.70 * t, p.2) + out * (belly + fold)
    });
    k.block(V(0., 0.21, 0.), V(w - 0.12, 0.02, d - 0.12), Paint(prints::SMOOTH, 0x4d5149, 4.9));
    // Sheets, thrown in from above. One hangs over the rim.
    k.loft(cloth(0x77766a), (20, 14), (5, 7), 0.004, &|s, t| {
        let (x, z) = (1. - 2. * s, 2. * t - 1.);
        let hill = (1. - x.abs().powf(4.)) * (1. - z.abs().powf(4.));
        let rough = 0.05 * (x * 5. + z * 3.).sin() + 0.035 * (x * 11. - z * 7.).sin() + 0.018 * (x * 23. + z * 17.).sin();
        V(x * (w * 0.5 - 0.03), h - 0.10 + (0.11 + rough) * hill, z * (d * 0.5 - 0.03))
    });
    k.loft(cloth(0x6f6e63), (12, 14), (6, 7), 0.004, &|s, t| {
        let x = -0.30 + 0.36 * s + 0.02 * (t * 6.).sin();
        let z = 0.14 + 0.19 * (t * 2.2).min(1.) + 0.012 * (s * 19. + t * 5.).sin();
        let fall = ((t - 0.42) / 0.58).max(0.);
        V(x, h + 0.045 * (1. - (t * 2.4 - 1.).powi(2)).max(0.) + 0.018 - 0.40 * fall + 0.03 * (s * 5.).sin() * fall, z)
    });
    k.b.fine = true;
    k.print(DOORPLATES.cell(0, 4, 1), V(0.10, 0.60, d * 0.5 + 0.030), (0.22, 0.11));
    k.b.fine = false;
}
/// Cork in a frame of wood, with everything on it that nobody has read since spring.
fn noticeboard(k: &mut Bench) {
    let (w, tall, h) = (1.30, 0.86, 1.60);
    k.board(V(0., h, 0.011), V(w, tall, 0.018), 0.002, plain(0x4a3522, 1.6));
    let wood = Paint(WOOD, 0x5a432e, 0.6);
    for s in [-1., 1.] {
        k.board(V(s * w * 0.5, h, 0.016), V(0.034, tall + 0.034, 0.030), 0.005, wood);
        k.board(V(0., h + s * tall * 0.5, 0.016), V(w - 0.03, 0.034, 0.030), 0.005, wood);
    }
    k.b.fine = true;
    let papers: [(Print, f32, f32, f32, f32, u32); 9] = [
        (NOTICE_CONSENT, -0.46, 0.10, 0.225, -2., 0xc9c5b6),
        (ROTA, -0.13, 0.24, 0.30, 1.5, 0xc6c2b4),
        (ROTA, -0.10, 0.01, 0.30, -3.5, 0x9a9484),
        (NOTICE_WAKE, 0.24, 0.12, 0.225, 2.2, 0xc4bfae),
        (CHART, 0.47, 0.17, 0.185, -4., 0xbab6a8),
        (MEMO.cell(0, 2, 2), 0.46, -0.15, 0.12, 6., 0xc9b878),
        (MEMO.cell(2, 2, 2), -0.27, -0.27, 0.12, -7., 0xb8c0b0),
        (MEMO.cell(3, 2, 2), 0.12, -0.26, 0.12, 3., 0xc9b878),
        (HEADS, 0.29, -0.13, 0.17, 5., 0x8f8a7c),
    ];
    for (i, &(print, u, v, wide, turn, tint)) in papers.iter().enumerate() {
        let (s, c) = f32::to_radians(turn).sin_cos();
        let (right, up) = (V(c, s, 0.), V(-s, c, 0.));
        let long = wide / print.shape();
        let out = 0.0218 + 0.0012 * i as f32;
        k.stick(print, V(u, h + v, out), (right * wide, up * long), tint, 1.2);
        let pin = V(u, h + v, out) + up * (long * 0.44);
        k.drum(pin, pin + Z * 0.010, (0.0055, 0.0045), plain([0x8d2d25, 0x27507e, 0x9a7a1c][i % 3], 0.4), 8);
    }
    k.b.fine = false;
}
/// Soap for hands that have already touched everything.
fn dispenser(k: &mut Bench) {
    k.board(V(0., 1.18, 0.006), V(0.13, 0.34, 0.012), 0.003, ZINC);
    k.board(V(0., 1.22, 0.062), V(0.098, 0.20, 0.090), 0.012, plain(0x7f8583, 0.45));
    k.b.fine = true;
    k.board(V(0., 1.20, 0.1085), V(0.030, 0.12, 0.004), 0.001, plain(0x2a3f4a, 0.15));
    k.hose(&[V(-0.052, 1.325, 0.04), V(-0.052, 1.345, 0.12), V(0., 1.350, 0.175), V(0.052, 1.345, 0.12), V(0.052, 1.325, 0.04)], 0.004, CHROME);
    k.pin(V(0., 1.10, 0.075), V(0., 1.125, 0.075), 0.008, BLACK);
    k.board(V(0., 1.022, 0.062), V(0.11, 0.010, 0.10), 0.003, plain(0x7f8583, 0.5));
    k.print(BIN_TISSUE, V(0., 1.44, 0.0015), (0.16, 0.10));
    k.b.fine = false;
}
/// Switches beside a door. Their cable runs up the wall in a pipe, because the wall was there
/// first.
fn switches(k: &mut Bench, n: i32) {
    let h = 1.12;
    k.b.fine = true;
    for i in 0..n {
        let y = h - 0.090 * i as f32;
        k.board(V(0., y, 0.012), V(0.086, 0.086, 0.024), 0.004, plain(0x77786f, 0.6));
        k.print(LIGHTSWITCH, V(0., y, 0.0245), (0.078, 0.078));
    }
    k.b.fine = false;
    k.pin(V(0., h + 0.04, 0.011), V(0., 3.4, 0.011), 0.009, ZINC);
    k.b.fine = true;
    for y in [1.75, 2.45, 3.1] {
        k.block(V(0., y, 0.010), V(0.045, 0.014, 0.021), ZINC);
    }
    k.b.fine = false;
}
/// A sign of enamel. 0 linen, 1 please wait, 2 theatre, 3 distribution.
fn plate(k: &mut Bench, i: usize) {
    k.board(V(0., 1.72, 0.004), V(0.36, 0.18, 0.008), 0.003, plain(0x23282a, 0.4));
    k.print(DOORPLATES.cell(i, 4, 1), V(0., 1.72, 0.0085), (0.352, 0.176));
}
/// The board opposite the lift. It hangs a little away from the wall, so it has a shadow.
fn wayfinder(k: &mut Bench, i: usize) {
    let (w, h, y) = (1.30, 0.8125, 1.87);
    k.board(V(0., y, 0.036), V(w, h, 0.014), 0.004, plain(0x23282a, 0.4));
    k.print([WAY_LABS, WAY_ARCHIVE][i % 2], V(0., y, 0.0437), (w - 0.010, h - 0.00625));
    for (x, dy) in [(-0.5, -0.3), (0.5, -0.3), (-0.5, 0.3), (0.5, 0.3)] {
        k.pin(V(x, y + dy, 0.), V(x, y + dy, 0.030), 0.011, ZINC);
    }
}
/// Six machines that have been replaced. Whoever stacked them was in a hurry.
fn pile(k: &mut Bench) {
    let fronts = [SERVER_B, SWITCH, SERVER_A, UPS, SERVER_C, SERVER_B];
    let mut y = 0.215;
    for (i, front) in fronts.into_iter().enumerate() {
        let i = i as i32;
        let units = if i == 3 { 2. } else { 1. };
        let h = 0.0445 * units;
        let (x, z) = (0.022 * (k.dice(i) - 0.5), 0.10 * (k.dice(i + 20) - 0.5) - 0.02);
        let turn = 7. * (k.dice(i + 40) - 0.5) + if i % 2 == 1 { 180. } else { 0. };
        let mut p = k.part(V(x, y + h * 0.5, z), turn, 0.);
        let deep = [0.70, 0.44, 0.72, 0.62, 0.68, 0.70][i as usize];
        p.block(O, V(0.444, h - 0.003, deep), [metal(0x565d61, 0.62), plain(0x23272a, 0.6), metal(0x4c5358, 0.66)][i as usize % 3]);
        p.print(front, V(0., 0., deep * 0.5 + 0.001), (0.482, h - 0.002));
        p.block(V(0., 0., deep * 0.5 - 0.003), V(0.482, h - 0.004, 0.006), DARK);
        if i % 2 == 0 {
            // Its back, with a plug that was never pulled.
            p.stick(REAR_A, V(0., 0., -deep * 0.5 - 0.001), (X * -0.43, Y * (h - 0.006)), 0xffffff, 1.);
            p.hose(&[V(-0.12, 0., -deep * 0.5), V(-0.13, -0.02, -deep * 0.5 - 0.07), V(-0.20, -0.10 - 0.04 * i as f32 * 0.5, -deep * 0.5 - 0.06)], 0.004, RUBBER);
        }
        y += h + 0.002;
    }
    // One strap around all of them.
    for x in [-0.245, 0.245] {
        k.block(V(x, 0.215 + (y - 0.215) * 0.5, 0.06), V(0.003, y - 0.20, 0.036), plain(0x8a5a18, 0.85));
    }
    k.block(V(0., y + 0.003, 0.06), V(0.492, 0.003, 0.036), plain(0x8a5a18, 0.85));
    k.block(V(0.10, y + 0.010, 0.06), V(0.055, 0.016, 0.046), ZINC);
}
/// Thin pipes with cables in them, boxes where they meet, and one that was never put back.
fn conduits(k: &mut Bench, w: f32) {
    let h = 2.34;
    let n = 4;
    for i in 0..n {
        let (y, r) = (h + 0.062 * i as f32, [0.0125, 0.016, 0.010, 0.0125][i as usize]);
        let paint = if i == 2 { plain(0x4a3320, 0.6) } else { metal(0x71787c, 0.55) };
        k.pin(V(-w * 0.5, y, 0.030), V(w * 0.5, y, 0.030), r, paint);
        k.b.fine = true;
        for j in 1..(w / 2.4) as i32 + 1 {
            let u = -w * 0.5 + 2.4 * j as f32 - 0.3 * i as f32;
            if u < w * 0.5 {
                k.cuff(V(u - 0.03, y, 0.030), V(u + 0.03, y, 0.030), r + 0.003, ZINC);
            }
        }
        k.b.fine = false;
    }
    // Clamps on a rail.
    let m = (w / 1.1).ceil() as i32;
    for j in 0..=m {
        let u = -w * 0.5 + 0.15 + (w - 0.3) * j as f32 / m as f32;
        // Dull, because some of them are right below a lamp and would shine like one.
        k.block(V(u, h + 0.093, 0.009), V(0.034, 0.28, 0.018), metal(0x484e51, 0.95));
        k.b.fine = true;
        let caps: Vec<(V, V, u32, f32)> = (0..n).map(|i| (V(u, h + 0.062 * i as f32, 0.044), V(0.026, 0.030, 0.006), 0x565d61, 2.8)).collect();
        k.blocks(prints::SMOOTH, &caps);
        k.b.fine = false;
    }
    // Two boxes. The lid of the second hangs from one screw.
    for (j, x) in [-0.28, 0.31].into_iter().enumerate() {
        let u = w * x;
        let mut q = k.part(V(u, h - 0.17, 0.), 0., 0.);
        q.board(V(0., 0., 0.045), V(0.24, 0.20, 0.09), 0.006, plain(0x4a5254, 0.65));
        for i in 0..3 {
            q.pin(V(-0.07 + 0.07 * i as f32, 0.10, 0.03), V(-0.07 + 0.07 * i as f32, 0.175 + 0.062 * i as f32, 0.03), 0.010, metal(0x71787c, 0.55));
        }
        q.pin(V(0.04, -0.10, 0.03), V(0.04, -1.02, 0.03), 0.010, metal(0x71787c, 0.55));
        q.b.fine = true;
        q.board(V(0.04, -1.07, 0.028), V(0.09, 0.11, 0.056), 0.004, plain(0x77786f, 0.6));
        q.print(OUTLET.part(0., 0., 0.5, 1.), V(0.04, -1.07, 0.0565), (0.080, 0.080));
        if j == 0 {
            q.print(SIGN_VOLT, V(0., 0., 0.0905), (0.10, 0.10));
        } else {
            q.block(V(0., 0., 0.0895), V(0.20, 0.16, 0.003), BLACK);
            let (s, c) = 38f32.to_radians().sin_cos();
            q.stick(BLANK_PLAIN.part(0.2, 0., 0.2, 1.), V(-0.045, -0.095, 0.097), (V(c, -s, 0.) * 0.23, V(s, c, 0.) * 0.19), 0xffffff, 1.);
            for i in 0..4 {
                let f = i as f32;
                q.hose(&[V(-0.05 + 0.03 * f, 0.02, 0.085), V(-0.04 + 0.03 * f, 0.0, 0.13), V(-0.02 + 0.035 * f, -0.12, 0.13 + 0.01 * f), V(-0.01 + 0.03 * f, -0.23 - 0.03 * f, 0.11)], 0.003, plain([0x7a2a20, 0x24507e, 0x6d5a20, 0x1c1e20][i as usize], 0.6));
            }
        }
        q.b.fine = false;
    }
}
/// Two pipes across a corridor, from the machine that makes the cold to the room that needs it.
/// Frost has grown on the thin one, and what melts runs down the wall.
fn coolant(k: &mut Bench, w: f32) {
    let h = 2.40;
    let foam = plain(0x1c1e1f, 0.9);
    let pipe = metal(0x9aa3a8, 0.62);
    let (a, c) = (V(-0.13, h, 0.), V(0.12, h + 0.02, 0.));
    k.hose(&[a, a + Z * (w * 0.33), a + Z * (w * 0.66), a + Z * w], 0.085, foam);
    k.hose(&[c, c + Z * (w * 0.33), c + Z * (w * 0.66), c + Z * w], 0.046, pipe);
    // Foil over the joints of the foam, a band that says what it is.
    let n = (w / 0.62) as i32;
    for i in 0..n {
        let z = 0.30 + 0.62 * i as f32;
        k.cuff(a + Z * z, a + V(0.001, 0.001, z + 0.05), 0.0875, metal(0x7d8488, 0.35));
    }
    for z in [0.62, w - 0.95] {
        // Along the pipe, seen from both sides and from below.
        for (print, p, r, side) in [(1, a, 0.0885, X * -1.), (0, c, 0.0475, X)] {
            let tag = PIPE_TAGS.part(0., 0.25 * print as f32, 1., 0.25);
            for (way, up) in [(side, Y), (Y * -1., side)] {
                let right = V(up.1 * way.2 - up.2 * way.1, up.2 * way.0 - up.0 * way.2, up.0 * way.1 - up.1 * way.0);
                k.stick(tag, p + Z * (z + 0.16) + way * r, (right * 0.34, up * (r * 0.74)), 0xffffff, 1.);
            }
        }
    }
    for z in [0.012, w - 0.012] {
        for (p, r) in [(a, 0.135), (c, 0.095)] {
            k.drum(p + Z * (z - 0.010), p + Z * (z + 0.010), (r, r), ZINC, 18);
        }
    }
    // Hangers. The ceiling is far, so they are long.
    for z in [w * 0.27, w * 0.73] {
        k.block(V(0., h - 0.095, z), V(0.46, 0.022, 0.036), ZINC);
        for u in [-0.21, 0.21] {
            k.pin(V(u, h - 0.10, z), V(u, 4.6, z), 0.005, ZINC);
        }
    }
    // A valve with a red wheel, and the ice around it.
    let v = c + Z * (w * 0.46);
    k.drum(v - Z * 0.09, v - Z * 0.07, (0.075, 0.075), BRUSHED, 14);
    k.drum(v + Z * 0.07, v + Z * 0.09, (0.075, 0.075), BRUSHED, 14);
    k.drum(v - Z * 0.07, v + Z * 0.07, (0.058, 0.058), IRON, 12);
    k.pin(v, v + X * 0.20, 0.011, BRUSHED);
    k.hoop(v + X * 0.19, (Y, Z), 0.085, 0.008, plain(0x5d211c, 0.5));
    for i in 0..3 {
        let e = (i as f32 * 60.).to_radians();
        let d = Y * e.cos() + Z * e.sin();
        k.pin(v + X * 0.19 - d * 0.082, v + X * 0.19 + d * 0.082, 0.005, plain(0x5d211c, 0.5));
    }
    let ice = Paint(prints::SMOOTH, 0xa9b4b8, 1.6);
    k.loft(ice, (14, 12), (7, 6), 0., &|s, t| {
        let (x, e) = (s * 0.52 - 0.26, t * TAU);
        let fat = 0.050 + 0.016 * (1. - (x / 0.26).powi(2)).max(0.).sqrt() * (1. + 0.45 * (e * 3. + x * 31.).sin() + 0.35 * (x * 57. - e * 2.).sin());
        // More of it hangs below than sits on top.
        let low = 1. + 0.22 * (-e.sin()).max(0.);
        c + V(e.cos() * fat * low, e.sin() * fat * low, w * 0.70 - x)
    });
}
/// The cold on its last metres: out of the wall, below the duct, up beside the core and into its
/// crown. Two pipes that bend one after the other.
fn coldline(k: &mut Bench) {
    let foam = plain(0x1c1e1f, 0.9);
    let pipe = metal(0x9aa3a8, 0.62);
    let a = [V(-0.13, 2.40, 0.), V(-0.13, 2.40, 1.1), V(-0.13, 2.40, 2.3), V(-0.05, 2.40, 2.67), V(0.32, 2.40, 2.75), V(1.6, 2.40, 2.75), V(3.4, 2.40, 2.75), V(3.79, 2.48, 2.75), V(3.87, 2.85, 2.75), V(3.87, 3.55, 2.75), V(3.87, 3.95, 2.83), V(3.87, 4.05, 3.2), V(3.87, 4.05, 4.4), V(3.87, 4.05, 5.5), V(3.87, 3.97, 5.82), V(3.87, 3.6, 5.9)];
    let c = [V(0.12, 2.42, 0.), V(0.12, 2.42, 1.1), V(0.12, 2.42, 2.1), V(0.19, 2.42, 2.43), V(0.50, 2.42, 2.50), V(1.6, 2.42, 2.50), V(3.7, 2.42, 2.50), V(4.05, 2.49, 2.50), V(4.12, 2.80, 2.50), V(4.12, 3.55, 2.50), V(4.12, 3.95, 2.58), V(4.12, 4.03, 2.95), V(4.12, 4.03, 4.4), V(4.12, 4.03, 5.5), V(4.12, 3.95, 5.82), V(4.12, 3.6, 5.9)];
    k.hose(&a, 0.085, foam);
    k.hose(&c, 0.046, pipe);
    let tape = metal(0x7d8488, 0.35);
    for z in [0.45, 1.07, 1.69] {
        k.cuff(V(-0.13, 2.40, z), V(-0.13, 2.40, z + 0.05), 0.0875, tape);
    }
    for x in [0.75, 1.37, 1.99, 2.61, 3.23] {
        k.cuff(V(x, 2.40, 2.75), V(x + 0.05, 2.40, 2.75), 0.0875, tape);
    }
    for y in [2.95, 3.45] {
        k.cuff(V(3.87, y, 2.75), V(3.87, y + 0.05, 2.75), 0.0875, tape);
    }
    // Collars where they leave the wall and where they enter the crown.
    for (p, d, r) in [(a[0], Z, 0.135), (c[0], Z, 0.095), (a[15], Y, 0.140), (c[15], Y, 0.100)] {
        k.drum(p, p + d * 0.022, (r, r), ZINC, 18);
    }
    for (p, r) in [(a[15], 0.118), (c[15], 0.078)] {
        for i in 0..6 {
            let e = i as f32 * TAU / 6.;
            k.block(p + V(e.cos() * r, 0.028, e.sin() * r), V(0.016, 0.014, 0.016), ZINC);
        }
    }
    // Hangers: a rail below the pipes, two rods to the ceiling.
    for (mid, along) in [(V(0., 2.305, 1.3), X), (V(1.15, 2.305, 2.625), Z), (V(2.85, 2.305, 2.625), Z)] {
        let side = V(along.0.abs(), 0., along.2.abs());
        k.block(mid, side * 0.46 + V(0.036, 0.022, 0.036) - side * 0.036, ZINC);
        for s in [-0.21, 0.21] {
            k.pin(mid + side * s, V(mid.0 + side.0 * s, 4.6, mid.2 + side.2 * s), 0.005, ZINC);
        }
    }
    k.block(V(3.995, 3.945, 4.2), V(0.46, 0.022, 0.036), ZINC);
    for s in [-0.21, 0.21] {
        k.pin(V(3.995 + s, 3.945, 4.2), V(3.995 + s, 4.6, 4.2), 0.005, ZINC);
    }
    for (row, at, r) in [(1, V(2.3, 2.40, 2.75), 0.0885), (0, V(2.3, 2.42, 2.50), 0.0475)] {
        let tag = PIPE_TAGS.part(0., 0.25 * row as f32, 1., 0.25);
        k.stick(tag, at - Y * r, (X * 0.34, Z * (r * 0.74)), 0xffffff, 1.);
        k.stick(tag, at + Z * r, (X * 0.34, Y * (r * 0.74)), 0xffffff, 1.);
    }
    // The ice grows where the foam ends.
    for (p, q, r) in [(V(4.12, 2.95, 2.50), V(4.12, 3.40, 2.50), 0.060), (V(4.12, 3.62, 5.9), V(4.12, 3.80, 5.89), 0.075)] {
        frost(k, p, q, r);
    }
}
/// White lumps around a pipe that is colder than the air.
fn frost(k: &mut Bench, a: V, b: V, r: f32) {
    let along = (b - a).unit();
    let side = cross(along, if along.1.abs() < 0.9 { Y } else { X }).unit();
    let up = cross(along, side);
    k.loft(Paint(prints::SMOOTH, 0xa9b4b8, 1.6), (12, 12), (6, 6), 0., &|s, t| {
        let q = -t * TAU;
        let end = (1. - (2. * s - 1.).powi(4)).max(0.).sqrt().max(0.55);
        let lump = 1. + 0.20 * (q * 3. + s * 11.).sin() + 0.14 * (q * 5. - s * 19.).sin();
        a + (b - a) * s + (side * q.cos() + up * q.sin()) * (r * lump * end)
    });
}
/// The two pipes come out of the wall, turn down and go below the raised floor. The valves are
/// where a hand can reach them.
fn downpipe(k: &mut Bench) {
    let foam = plain(0x1c1e1f, 0.9);
    let pipe = metal(0x9aa3a8, 0.62);
    let zinc = ZINC;
    for (u, h, z, r, paint) in [(-0.13, 2.40, 0.33, 0.085, foam), (0.12, 2.42, 0.33, 0.046, pipe)] {
        k.hose(&[V(u, h, 0.), V(u, h, z * 0.55), V(u, h - 0.06, z * 0.92), V(u, h - 0.32, z), V(u, 1.4, z), V(u, 0.7, z), V(u, 0., z)], r, paint);
        k.drum(V(u, h, 0.), V(u, h, 0.022), (r + 0.05, r + 0.05), zinc, 18);
        k.lathe(V(u, 0., z), &[(r + 0.06, 0.), (r + 0.06, 0.012), (r + 0.012, 0.02), (r + 0.012, 0.05)], zinc, 18);
    }
    for y in [0.42, 1.02, 1.62] {
        k.cuff(V(-0.13, y, 0.33), V(-0.13, y + 0.05, 0.33), 0.0875, metal(0x7d8488, 0.35));
    }
    // Brackets that hold both to the wall.
    for y in [0.62, 1.86] {
        k.block(V(0., y, 0.225), V(0.40, 0.035, 0.006), zinc);
        for u in [-0.19, 0.19] {
            k.block(V(u, y, 0.112), V(0.006, 0.035, 0.225), zinc);
        }
    }
    for (u, y, r, tint) in [(-0.13, 1.30, 0.10, 0x24507e), (0.12, 1.12, 0.075, 0x5d211c)] {
        let v = V(u, y, 0.33);
        for s in [-1.0f32, 1.] {
            k.drum(v + Y * (s * 0.105 - 0.011), v + Y * (s * 0.105 + 0.011), (r + 0.012, r + 0.012), BRUSHED, 16);
        }
        k.drum(v - Y * 0.09, v + Y * 0.09, (r * 0.86, r * 0.86), IRON, 14);
        k.pin(v, v + Z * 0.165, 0.012, BRUSHED);
        k.hoop(v + Z * 0.16, (X, Y), 0.085, 0.008, plain(tint, 0.5));
        for i in 0..3 {
            let e = (i as f32 * 60. + 20.).to_radians();
            let d = X * e.cos() + Y * e.sin();
            k.pin(v + Z * 0.16 - d * 0.082, v + Z * 0.16 + d * 0.082, 0.005, plain(tint, 0.5));
        }
    }
    let g = V(0.12, 1.50, 0.33);
    k.pin(g, g + Z * 0.075, 0.008, metal(0x8f7c4e, 0.4));
    k.drum(g + Z * 0.075, g + Z * 0.105, (0.050, 0.050), metal(0x8f7c4e, 0.4), 18);
    k.print(GAUGE_KELVIN, g + Z * 0.1062, (0.094, 0.094));
    for (row, p, r) in [(1, V(-0.13, 1.80, 0.33), 0.0885), (0, V(0.12, 1.80, 0.33), 0.0475)] {
        // Read with one's head to the side, like all of them.
        k.stick(PIPE_TAGS.part(0., 0.25 * row as f32, 1., 0.25), p + Z * r, (Y * -0.34, X * (r * 0.74)), 0xffffff, 1.);
    }
    frost(k, V(0.12, 0.10, 0.33), V(0.12, 0.62, 0.33), 0.064);
}
/// Paper on a wall: 0 what the consent room does, 1 a plan of the cables, 2 who is on duty.
fn paper(k: &mut Bench, which: usize) {
    let list: &[(Print, f32, f32, f32, f32, u32)] = match which {
        0 => &[(NOTICE_TAPED, 0., 1.58, 0.42, -1.6, 0xb4b0a2)],
        1 => &[(PLAN, 0., 1.52, 0.70, 0.8, 0xa9a698), (CHART, 0.52, 1.60, 0.205, -2.4, 0xb4b0a2), (MEMO.cell(1, 2, 2), 0.50, 1.36, 0.09, 5., 0xc9b878)],
        _ => &[(ROTA, 0., 1.60, 0.34, 1.2, 0xb4b0a2), (HEADS, 0.34, 1.57, 0.205, -2., 0xa9a698), (NOTICE_WAKE, -0.36, 1.56, 0.225, 1.8, 0xb4b0a2)],
    };
    for &(print, u, h, wide, lean, tint) in list {
        let (sin, cos) = lean.to_radians().sin_cos();
        let tall = wide / print.shape();
        k.stick(print, V(u, h, 0.0022), (V(cos, sin, 0.) * wide, V(-sin, cos, 0.) * tall), tint, 1.);
        k.b.fine = true;
        for s in [-1., 1.] {
            // Tape at the upper corners, yellow by now.
            k.block(V(u + s * (wide * 0.5 - 0.004), h + tall * 0.5 - 0.004, 0.003), V(0.045, 0.018, 0.0006), plain(0x9a8c62, 0.5));
        }
        k.b.fine = false;
    }
}
/// Fuses. The door of one has not closed since somebody was in a hurry.
fn fusebox(k: &mut Bench, open: bool) {
    let (w, tall, d, h) = (0.56, 0.78, 0.19, 1.45);
    let paint = plain(0x4b5355, 0.62);
    for s in [-1., 1.] {
        k.board(V(s * (w * 0.5 - 0.006), h, d * 0.5), V(0.012, tall, d), 0.003, paint);
        k.board(V(0., h + s * (tall * 0.5 - 0.006), d * 0.5), V(w - 0.024, 0.012, d), 0.003, paint);
    }
    k.block(V(0., h, 0.03), V(w - 0.03, tall - 0.03, 0.04), DARK);
    k.print(BREAKERS, V(0., h, 0.0515), (0.52, 0.728));
    let mut door = k.part(V(-w * 0.5, h, d + 0.004), if open { -118. } else { 0. }, 0.);
    door.board(V(w * 0.5, 0., 0.006), V(w, tall, 0.012), 0.003, paint);
    if open {
        door.stick(ROTA, V(w * 0.5, 0.10, -0.0012), (X * -0.34, Y * 0.243), 0xb0ab9c, 1.2);
    } else {
        door.print(SIGN_VOLT, V(w * 0.5, 0.14, 0.0125), (0.15, 0.15));
        door.print(DOORPLATES.cell(3, 4, 1), V(w * 0.5, -0.06, 0.0125), (0.24, 0.12));
        door.b.fine = true;
        door.drum(V(w - 0.05, 0., 0.012), V(w - 0.05, 0., 0.022), (0.016, 0.014), BRUSHED, 12);
        door.b.fine = false;
    }
    // Pipes into its roof, as many as fitted.
    for i in 0..5 {
        let u = -0.20 + 0.10 * i as f32;
        k.pin(V(u, h + tall * 0.5, 0.06), V(u, 4.6, 0.06), [0.012, 0.016, 0.012, 0.010, 0.016][i], metal(0x71787c, 0.55));
        k.b.fine = true;
        k.cuff(V(u, h + tall * 0.5, 0.06), V(u, h + tall * 0.5 + 0.035, 0.06), 0.020, ZINC);
        k.b.fine = false;
    }
    for y in [2.35, 3.2, 4.1] {
        k.block(V(0., y, 0.034), V(0.50, 0.030, 0.018), metal(0x484e51, 0.95));
    }
}
/// A cage on wheels, full of drives. Each was somebody's childhood or a week by the sea.
fn cage(k: &mut Bench) {
    let (w, d, h) = (0.86, 0.60, 1.55);
    let tube = metal(0x6b7276, 0.5);
    k.castors(w, d, 0.06);
    k.board(V(0., 0.155, 0.), V(w, 0.03, d), 0.004, IRON);
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            k.pin(V(x * (w * 0.5 - 0.015), 0.14, z * (d * 0.5 - 0.015)), V(x * (w * 0.5 - 0.015), h, z * (d * 0.5 - 0.015)), 0.015, tube);
        }
        k.pin(V(x * (w * 0.5 - 0.015), h, -d * 0.5 + 0.015), V(x * (w * 0.5 - 0.015), h, d * 0.5 - 0.015), 0.015, tube);
        k.pin(V(-w * 0.5 + 0.015, h, x * (d * 0.5 - 0.015)), V(w * 0.5 - 0.015, h, x * (d * 0.5 - 0.015)), 0.015, tube);
        k.pin(V(-w * 0.5 + 0.015, 0.86, x * (d * 0.5 - 0.015)), V(w * 0.5 - 0.015, 0.86, x * (d * 0.5 - 0.015)), 0.009, tube);
        // Wire all around.
        let wire = plain(0x4a5054, 0.8);
        let mut side = k.part(O, if x > 0. { 0. } else { 180. }, 0.);
        side.mesh(V(-w * 0.5 + 0.03, 0.17, d * 0.5 - 0.015), (w - 0.06, h - 0.18), wire);
        let mut side = k.part(O, x * 90., 0.);
        side.mesh(V(-d * 0.5 + 0.03, 0.17, w * 0.5 - 0.015), (d - 0.06, h - 0.18), wire);
    }
    // A heap, thrown in one after the other: every drive comes to rest on what lies below it, so
    // the heights of the heap are kept in a net of squares while it grows.
    k.b.fine = true;
    const NET: f32 = 0.045;
    let mut heap = [[0.171f32; 12]; 18];
    let square = |u: f32, n: usize| ((u / NET + n as f32 * 0.5).max(0.) as usize).min(n - 1);
    for i in 0..86 {
        let (a, b, c, e) = (k.dice(i + 500), k.dice(i + 600), k.dice(i + 700), k.dice(i + 800));
        let size = if i % 3 == 0 { V(0.102, 0.026, 0.147) } else { V(0.070, 0.015, 0.100) };
        // More of them on the left, where whoever empties the baskets stands.
        let (u, v) = (-0.38 + 0.66 * (a * 0.55 + e * 0.45), -0.20 + 0.40 * (b * 0.6 + a * 0.4));
        let yaw = 360. * c;
        let (sin, cos) = yaw.to_radians().sin_cos();
        let spot = |x: f32, z: f32| (square(u + x * cos + z * sin, 18), square(v - x * sin + z * cos, 12));
        // What does it lie on, at both ends?
        let under = |heap: &[[f32; 12]; 18], end: f32| {
            let mut top = 0f32;
            for z in [0.15, 0.6, 1.] {
                for x in [-0.8, 0., 0.8] {
                    let (i, j) = spot(x * size.0 * 0.5, end * z * size.2 * 0.5);
                    top = top.max(heap[i][j]);
                }
            }
            top
        };
        let (back, front) = (under(&heap, -1.), under(&heap, 1.));
        let lean = ((front - back) / size.2).clamp(-0.7, 0.7);
        let mid = V(u, back.max(front) - lean.abs() * size.2 * 0.5 + size.1 * 0.5, v);
        for s in -4..=4 {
            for t in -3..=3 {
                let (x, z) = (t as f32 * 0.166 * size.0, s as f32 * 0.125 * size.2);
                let (i, j) = spot(x, z);
                heap[i][j] = heap[i][j].max(mid.1 + lean * z + size.1 * 0.5);
            }
        }
        let mut q = k.part(mid, yaw, lean.atan().to_degrees());
        q.block(O, size, [metal(0x9aa1a4, 0.55), metal(0x6a7175, 0.65), plain(0x34393c, 0.6)][i as usize % 3]);
        if i % 4 == 1 {
            q.stick(DRAWERS.cell(i as usize, 4, 4), Y * (size.1 * 0.5 + 0.0006), (Z * (size.2 * 0.7), X * (size.0 * 0.6)), 0xa8a496, 1.);
        }
    }
    k.stick(MEMO.cell(1, 2, 2), V(0.12, 1.18, d * 0.5 - 0.006), (V(0.9986, 0.052, 0.) * 0.15, V(-0.052, 0.9986, 0.) * 0.15), 0xc9b878, 1.2);
    k.b.fine = false;
}
