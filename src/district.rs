use super::*;
const ALLOY: u32 = 0x8999aa;
pub(super) fn ring(batch: &mut Batch, p: V, u: V, v: V, r: f32, w: f32, c: u32, count: usize) {
    let normal = V(
        u.1 * v.2 - u.2 * v.1,
        u.2 * v.0 - u.0 * v.2,
        u.0 * v.1 - u.1 * v.0,
    );
    batch.normal(normal.0, normal.1, normal.2);
    batch.color(c, 1.);
    for i in 0..count {
        for (j, k) in [(i, r - w), (i, r), (i + 1, r), (i + 1, r - w)] {
            let a = std::f32::consts::TAU * j as f32 / count as f32;
            batch.vertex(p + (u * a.cos() + v * a.sin()) * k);
        }
    }
}
pub(super) fn vault(batch: &mut Batch) {
    let a = V(0., 22.71, -20.44);
    tube(batch, a, a + Z * 0.2, 2.66, 2.56, INK, 80);
    for (i, r) in [2.51, 2.44, 2.3, 2.04, 1.94, 1.78, 1.39].iter().enumerate() {
        ring(
            batch,
            a + Z * 0.207,
            X,
            Y,
            *r,
            if i % 2 == 0 { 0.035 } else { 0.107 },
            [GOLD, STEEL, ALLOY, GOLD, STEEL, PINK, ALLOY][i],
            112,
        );
    }
    for i in 0..48 {
        let t = std::f32::consts::TAU * i as f32 / 48.;
        let d = V(t.sin(), t.cos(), 0.);
        tube(
            batch,
            a + Z * 0.23 + d * 2.11,
            a + Z * 0.23 + d * 2.24,
            0.038,
            0.038,
            if i % 4 == 0 { GOLD } else { ALLOY },
            10,
        );
    }
    for s in [-1., 1.] {
        tube(
            batch,
            a + Z * 0.24 - Y * 0.81,
            a + Z * 0.24 + V(s * 0.76, 0.57, 0.),
            0.084,
            0.084,
            GOLD,
            16,
        );
        let p = a + X * s * 3.54;
        for i in 0..4 {
            let q = p + X * (i as f32 * 0.32 - 0.4);
            tube(batch, q - Y * 2.7, q + Y * 2.78, 0.132, 0.132, STEEL, 16);
            tube(
                batch,
                q - Y * 2.24,
                q + Y * 2.04,
                0.145,
                0.145,
                if i == 1 { PINK } else { INK },
                16,
            );
        }
    }
    ring(
        batch,
        V(0., 20.012, -17.63),
        X,
        Z * (-1.),
        2.07,
        0.035,
        GOLD,
        96,
    );
    ring(
        batch,
        V(0., 20.013, -17.63),
        X,
        Z * (-1.),
        2.19,
        0.092,
        INK,
        96,
    );
}
// Local coordinates keep finish, markings and fasteners attached during Impulse.
pub(super) fn cargo(batch: &mut Batch) {
    let enamel = 0x704235;
    let latch = 0x97623b;
    milled(batch, O, V(1.016, 1.024, 1.016), 0.052, enamel);
    milled(batch, Y * 0.456, V(1.072, 0.031, 1.072), 0.011, INK);
    milled(batch, Y * 0.498, V(1.08, 0.066, 1.08), 0.022, STEEL);
    milled(batch, Y * 0.53, V(0.87, 0.024, 0.85), 0.01, GRAPHITE);
    for j in -3..4 {
        milled(
            batch,
            Y * 0.54 + Z * (j as f32 * 0.106),
            V(0.735, 0.019, 0.056),
            0.008,
            STEEL,
        );
    }
    for s in [-1., 1.] {
        for k in [-1., 1.] {
            let corner = V(s * 0.476, 0., k * 0.476);
            milled(batch, corner, V(0.126, 1., 0.126), 0.025, GRAPHITE);
            for t in [-1., 1.] {
                milled(
                    batch,
                    corner + Y * (t * 0.48),
                    V(0.146, 0.136, 0.146),
                    0.024,
                    ARMOR,
                );
            }
        }
        for (axis, side) in [(Z * s, X), (X * s, Z)] {
            let face = axis * 0.508;
            milled(
                batch,
                face - Y * 0.046,
                side * 0.774 + Y * 0.665 + axis * s * 0.014,
                0.006,
                INK,
            );
            milled(
                batch,
                face - Y * 0.046,
                side * 0.723 + Y * 0.61 + axis * s * 0.031,
                0.013,
                enamel,
            );
            for j in [-2., -1., 0., 1., 2.] {
                milled(
                    batch,
                    face + side * (j * 0.136) - Y * 0.099 + axis * 0.02,
                    side * 0.066 + Y * 0.396 + axis * s * 0.032,
                    0.015,
                    STEEL,
                );
            }
            for k in [-1., 1.] {
                let anchor = face + side * (k * 0.292) + Y * 0.38;
                milled(
                    batch,
                    anchor + axis * 0.016,
                    side * 0.126 + Y * 0.185 + axis * s * 0.034,
                    0.012,
                    GRAPHITE,
                );
                milled(
                    batch,
                    anchor + axis * 0.03,
                    side * 0.083 + Y * 0.127 + axis * s * 0.02,
                    0.009,
                    latch,
                );
                for t in [-1., 1.] {
                    let q = face + side * (k * 0.472) + Y * (t * 0.32) + axis * 0.031;
                    socket(batch, q, axis, 0.023);
                }
            }
            let handle = face + Y * 0.352;
            milled(
                batch,
                handle,
                side * 0.35 + Y * 0.123 + axis * s * 0.028,
                0.012,
                INK,
            );
            tube(
                batch,
                handle - side * 0.13 + axis * 0.022,
                handle + side * 0.13 + axis * 0.022,
                0.016,
                0.016,
                EDGE,
                10,
            );
            milled(
                batch,
                face - Y * 0.434 + axis * 0.016,
                side * 0.32 + Y * 0.024 + axis * s * 0.014,
                0.006,
                GOLD,
            );
        }
    }
    // Serial stencil, tracking label and a tamper light on the access panel.
    milled(
        batch,
        V(0., 0.176, 0.526),
        V(0.666, 0.129, 0.015),
        0.006,
        GRAPHITE,
    );
    sign(batch, V(-0.30, 0.21, 0.535), "VNS  /  09", 0.009, 0xc2c7bd);
    for j in 0..15 {
        let q = V(0.127 + j as f32 * 0.009, 0.176, 0.535);
        cube(
            batch,
            q,
            V(if j % 3 == 0 { 0.007 } else { 0.003 }, 0.079, 0.002),
            0xadb6ad,
        );
    }
    cube(batch, V(0.298, 0.18, 0.535), V(0.016, 0.055, 0.003), GOLD);
}
pub(super) unsafe fn shadows(g: &Game, actors: &[stage::Actor]) {
    glUseProgram(0);
    glEnable(3042);
    glBlendFunc(770, 771);
    for (p, r) in g
        .guards
        .iter()
        // People listed in `actors` get their shadow below.
        .filter(|a| actors.is_empty() || !stage::is_person(a))
        .map(|a| (a.b.p, 0.58))
        .chain(g.boxes.iter().map(|b| (b.p, 0.97)))
        .chain([(g.b.p, 0.54)])
        .chain(actors.iter().map(|a| (a.p, a.footprint())))
        .chain(PROPS.map(|(kind, p)| (p, kind.half().0 * 1.95)))
    {
        let delta = below(&g.w, p + Y * 0.05, 1.2);
        if delta > 1.2 {
            continue;
        }
        let q = p + Y * (0.062 - delta);
        glBegin(6);
        // Under a roof the lamps draw real shadows, see shades.rs.
        let dark = if g.zone_at(p + Y).is_some_and(|z| z.open < 0.5) { 0.25 } else { 0.91 };
        color(0, dark * (1. - delta / 1.3));
        vertex(q);
        color(0, 0.);
        for i in 0..=32 {
            let t = i as f32 * std::f32::consts::TAU / 32.;
            vertex(q + V(t.sin(), 0., t.cos() * 0.84) * r)
        }
        glEnd();
    }
    glDisable(3042);
}
