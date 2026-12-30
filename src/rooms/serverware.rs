//! How the furniture of the archive is built: server cabinets with everything that hangs out of
//! them, the drawers of the index, the cooling, the network room and the core.
//!
//! gear.rs says where each piece stands and which parts of it are solid. The fronts of servers
//! are pictures (prints.rs), but the cabinets around them are hollow: rails, doors of perforated
//! steel, gaps where something was taken out, and at the back the cables.
use super::parts::*;
use super::*;
use level::plans::gear::{Unit, reading, Gear, CABINET, TILL, UNITS};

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
            Gear::Row(n, theme) => row(k, n as i32, theme),
            Gear::Index(n) => index(k, n as i32),
            Gear::Workbench => workbench(k),
            Gear::Ladder => ladder(k),
            Gear::Pit => pit(k),
            Gear::Cooler => cooler(k),
            Gear::Chiller(w) => chiller(k, w),
            Gear::Patchwall => patchwall(k),
            Gear::Netdesk => netdesk(k),
            Gear::Core => core(k),
            Gear::Lectern => lectern(k),
            _ => {}
        }
        if let Some((foot, yaw)) = reading(unit.what) {
            k.b.fine = true;
            desk_lamp(k, foot, yaw, if unit.what == Gear::Workbench { 0xffbe7a } else { 0xffc88a });
        }
        k.b.fine = false;
    }
}

/// Height of one unit, the measure of everything that is screwed into a cabinet.
const U: f32 = 0.04445;
/// Width of whatever is screwed in.
const WIDE: f32 = 0.482;
/// The lowest and the highest unit.
const FOOT: f32 = 0.115;
const UNITS_HIGH: i32 = 42;
/// Black paint of cabinets, worn grey at the edges.
const CASE: Paint = plain(0x1b1f22, 0.52);
const SIDE: Paint = plain(0x2c3236, 0.5);

/// Number 5 has been in a fire. Its prints are dyed, its frame is black.
fn case(theme: u8) -> Paint {
    if theme == 5 { plain(0x0e0d0c, 0.95) } else { CASE }
}
fn soot(theme: u8) -> u32 {
    if theme == 5 { 0x2c2520 } else { 0xffffff }
}

/// What may be in a cabinet and how many units it takes, most frequent first.
fn stock(theme: u8) -> &'static [(Print, i32)] {
    match theme {
        // Memories: glass cassettes, and what reads them.
        0 => &[(LIBRARY, 5), (MEMORIES_A, 3), (MEMORIES_B, 3), (LIBRARY, 5), (DECODER, 2), (MEMORIES_B, 3), (BLANK, 1), (SWITCH, 1)],
        1 => &[(SERVER_A, 1), (SERVER_B, 1), (SERVER_C, 1), (SERVER_HOT, 2), (SERVER_A, 1), (SERVER_B, 1), (BLANK, 1), (STORE_12, 2), (SERVER_C, 1), (DRAWER, 1)],
        2 => &[(STORE_24_BIG, 4), (STORE_24, 2), (STORE_12, 2), (STORE_24_BIG, 4), (SERVER_HOT, 2), (BLANK_PLAIN, 1), (UPS, 2), (SERVER_B, 1)],
        3 => &[(SWITCH, 1), (PATCH, 1), (BRUSH, 1), (SWITCH_LIGHT, 1), (PATCH, 1), (SWITCH, 1), (BLANK, 1), (SERVER_A, 1)],
        _ => &[(BLANK_PLAIN, 1), (SERVER_A, 1), (UPS, 2), (BLANK, 1), (FANS, 3), (DECODER, 2), (SERVER_HOT, 2), (SOCKETS, 1)],
    }
}

/// Cabinets side by side. `theme` 0 is for memories, 1 for servers, 2 for storage, 3 for
/// switches, 4 for what is being taken apart, 5 for what has burned.
fn row(k: &mut Bench, n: i32, theme: u8) {
    let w = n as f32 * CABINET + 0.16;
    let side = if theme == 5 { plain(0x15120f, 0.95) } else { SIDE };
    for s in [-1.0f32, 1.] {
        k.board(V(s * (w * 0.5 - 0.04), 1.06, 0.), V(0.08, 2.08, 1.08), 0.006, side);
        if theme == 5 {
            continue;
        }
        // The end of a row: its letter, a grille, and paper somebody stuck there.
        let out = s * (w * 0.5 + 0.0012);
        let along = |u: f32, h: f32| (Z * (-s * u), Y * h);
        let letter = (k.dice(1) * 4.) as usize;
        k.stick(AISLES.cell(letter, 4, 1), V(out, 1.78, 0.22), along(0.26, 0.26), 0xd0d0c8, 1.);
        k.stick(GRILLE, V(out, 0.42, 0.), along(0.60, 0.34), 0xffffff, 1.);
        k.b.fine = true;
        if k.dice(2 + s as i32) < 0.6 {
            k.stick(MEMO.cell((k.dice(5) * 4.) as usize, 2, 2), V(out, 1.45, -0.10 + 0.1 * k.dice(4)), along(0.10, 0.10), 0xe0dccc, 1.);
        }
        if k.dice(7 + s as i32) < 0.5 {
            k.stick(SIGN_VOLT, V(out, 1.30, 0.30), along(0.10, 0.10), 0xffffff, 1.);
        }
        k.b.fine = false;
    }
    for i in 0..n {
        cabinet(k, (i as f32 - (n - 1) as f32 * 0.5) * CABINET, i, theme);
    }
    if theme != 5 {
        trough(k, w);
    }
}

/// One cabinet: a frame, what is screwed in at the front, the cables behind it.
fn cabinet(k: &mut Bench, u: f32, i: i32, theme: u8) {
    let luck = k.dice(i * 17 + 3);
    let paint = case(theme);
    let post = |x: f32, z: f32| (V(u + x * 0.300, 1.06, z * 0.522), V(0.040, 2.08, 0.036), paint.1, paint.2);
    k.blocks(prints::SMOOTH, &[
        post(-1., 1.),
        post(1., 1.),
        post(-1., -1.),
        post(1., -1.),
        (V(u, 2.07, 0.), V(0.60, 0.06, 1.07), paint.1, paint.2),
        (V(u, 0.055, 0.), V(0.60, 0.11, 1.07), paint.1, paint.2),
        (V(u - 0.262, 1.06, 0.424), V(0.030, 1.90, 0.012), 0x4a5054, 2.5),
        (V(u + 0.262, 1.06, 0.424), V(0.030, 1.90, 0.012), 0x4a5054, 2.5),
    ]);
    // Everything in the middle is one dark block. It is what keeps the light out, too.
    k.hulk(V(u, 1.05, 0.01), V(0.50, 1.90, 0.80), plain(0x090a0b, 0.9));
    let f = 0.4325;
    k.b.fine = true;
    for s in [-1., 1.] {
        for j in 0..6 {
            k.stick(RAIL, V(u + s * 0.254, FOOT + U * (3.5 + 7. * j as f32), f - 0.0015), (X * 0.0226, Y * (U * 7.)), soot(theme), 1.);
        }
    }
    k.b.fine = false;
    let list = stock(theme);
    let mut at = 0;
    let mut j = 0;
    let mut pulled = false;
    while at < UNITS_HIGH {
        let d = k.dice(i * 131 + j * 7 + theme as i32 * 50);
        let (mut print, mut tall) = list[((d * d) * list.len() as f32) as usize % list.len()];
        let gap = k.dice(i * 77 + j * 3 + 900);
        // Here and there a unit is missing. Low down everybody puts the batteries.
        if at == 0 && !matches!(theme, 0 | 3 | 5) {
            (print, tall) = (UPS, 2);
        } else if gap < [0.03, 0.05, 0.05, 0.10, 0.22, 0.30][theme as usize % 6] {
            at += 1 + (gap * 60.) as i32 % 2;
            j += 1;
            continue;
        }
        tall = tall.min(UNITS_HIGH - at);
        if tall < 2 && matches!(print.shape() as i32, 0..=9) {
            (print, tall) = (BLANK, 1);
        }
        let mid = FOOT + U * (at as f32 + tall as f32 * 0.5);
        let size = (WIDE, U * tall as f32 - 0.001);
        let open = theme != 0 && theme != 5 && !pulled && tall <= 2 && (9..30).contains(&at) && k.dice(i * 19 + j + 400) > 0.93;
        if open {
            pulled = true;
            drawer(k, V(u, mid, f), size, print);
        } else {
            // Nothing sits quite as deep as its neighbour.
            let deep = 0.004 * k.dice(i * 23 + j + 300);
            // Heat has pulled the fronts out of line.
            let deep = if theme == 5 { deep * 7. } else { deep };
            k.stick(print, V(u, mid, f + deep), (X * size.0, Y * size.1), soot(theme), 1.);
        }
        at += tall;
        j += 1;
    }
    front_door(k, u, theme, luck);
    if theme == 3 || (theme == 4 && luck > 0.4) || theme == 5 {
        cords(k, u, i, f, theme == 5);
    }
    if theme != 5 {
        behind(k, u, i, theme);
    }
}
/// A server on its rails, half pulled out, with its lid off.
fn drawer(k: &mut Bench, at: V, (w, h): (f32, f32), print: Print) {
    let out = 0.20 + 0.14 * k.dice((at.1 * 90.) as i32);
    let mid = at + Z * out;
    k.print(print, mid, (w, h));
    let steel = metal(0x7d8488, 0.5);
    for s in [-1., 1.] {
        k.block(mid + V(s * 0.214, 0., -out * 0.5 - 0.002), V(0.004, h - 0.006, out + 0.1), steel);
        k.block(mid + V(s * 0.224, 0., -out * 0.5 - 0.01), V(0.008, 0.022, out + 0.1), BRUSHED);
    }
    k.block(mid + V(0., -h * 0.5 + 0.004, -out * 0.5 - 0.002), V(0.428, 0.003, out + 0.1), steel);
    k.block(mid + V(0., 0., -0.006), V(0.43, h - 0.004, 0.006), steel);
    k.b.fine = true;
    // Fans in a row, then memory and coolers on a green board.
    let floor = mid.1 - h * 0.5 + 0.006;
    let mut parts = vec![(V(mid.0, floor, mid.2 - out * 0.5 - 0.03), V(0.40, 0.002, out), 0x1d3a2a, 0.5)];
    for j in 0..6 {
        parts.push((V(mid.0 - 0.17 + 0.068 * j as f32, floor + 0.018, mid.2 - 0.035), V(0.058, 0.034, 0.03), 0x1a1c1e, 0.6));
    }
    for j in 0..8 {
        let x = mid.0 - 0.18 + 0.012 * j as f32 + if j > 3 { 0.24 } else { 0. };
        parts.push((V(x, floor + 0.014, mid.2 - 0.12), V(0.004, 0.026, 0.11), if j % 3 == 0 { 0x2a5a3c } else { 0x24282a }, 0.5));
    }
    for j in 0..2 {
        parts.push((V(mid.0 - 0.055 + 0.11 * j as f32, floor + 0.015, mid.2 - 0.12), V(0.07, 0.028, 0.08), 0x7d8488, 2.5));
    }
    k.blocks(prints::SMOOTH, &parts);
    k.b.fine = false;
}
/// Perforated steel in front of servers, glass in front of memories. Some are ajar, some are
/// gone.
fn front_door(k: &mut Bench, u: f32, theme: u8, luck: f32) {
    let (w, h, foot) = (0.596, 1.93, 0.105);
    if luck < 0.24 && theme != 0 || theme == 4 && luck < 0.7 || theme == 0 && luck < 0.12 {
        // Only the hinges are left.
        for y in [0.35, 1.8] {
            k.block(V(u - 0.29, y, 0.545), V(0.016, 0.07, 0.016), ZINC);
        }
        return;
    }
    let ajar = if luck > 0.86 { 9. + 40. * (luck - 0.86) } else if theme == 5 { 14. } else { 0. };
    let paint = case(theme);
    let mut d = k.part(V(u - w * 0.5, foot, 0.541), ajar, if theme == 5 { -1.6 } else { 0. });
    let frame = |x: f32, y: f32, a: f32, b: f32| (V(x, y, 0.), V(a, b, 0.018), paint.1, paint.2);
    let rim = if theme == 0 { 0.045 } else { 0.03 };
    d.blocks(prints::SMOOTH, &[
        frame(rim * 0.5, h * 0.5, rim, h),
        frame(w - rim * 0.5, h * 0.5, rim, h),
        frame(w * 0.5, rim * 0.5, w - rim * 2., rim),
        frame(w * 0.5, h - rim * 0.5, w - rim * 2., rim),
    ]);
    if theme == 0 {
        d.pane(V(rim, rim, 0.002), (w - rim * 2., h - rim * 2.));
        d.block(V(w * 0.5, 0.95, 0.003), V(w - rim * 2., 0.022, 0.012), CASE);
    } else {
        d.mesh(V(rim, rim, 0.), (w - rim * 2., h - rim * 2.), if theme == 5 { plain(0x0f0d0c, 0.95) } else { plain(0x23282b, 0.8) });
    }
    if theme == 5 {
        return;
    }
    // A handle that swings out, with a lock.
    d.b.fine = true;
    d.board(V(w - 0.017, 0.98, 0.014), V(0.022, 0.17, 0.014), 0.003, plain(0x111314, 0.4));
    d.block(V(w - 0.017, 0.995, 0.024), V(0.012, 0.115, 0.012), BRUSHED);
    d.led(V(w - 0.017, 0.912, 0.0222), 0.005, if luck > 0.5 { 0x3adf6a } else { 0xffa02a });
    d.b.fine = false;
}
/// Cords from one switch to the next, in front of everything. From nine metres away they are
/// thinner than a point of the picture, and there are thousands of pieces: `tiny` leaves them out
/// there. That is only right for something that carries nothing. The arm of a lamp is just as
/// thin, and without it the shade would float.
fn cords(k: &mut Bench, u: f32, i: i32, f: f32, burnt: bool) {
    k.b.tiny = true;
    let tints = [0x24507e, 0x7a6a1e, 0x1c1e20, 0x6d7270, 0x7a2a20, 0x1c1e20, 0x24507e, 0x2a5c40];
    for j in 0..16 {
        let (a, b, c) = (k.dice(i * 60 + j), k.dice(i * 60 + j + 40), k.dice(i * 60 + j + 80));
        let (x0, x1) = (u - 0.20 + 0.40 * a, u - 0.20 + 0.40 * b);
        let (h0, h1) = (0.5 + 1.35 * c, 0.5 + 1.35 * (c + 0.12 + 0.25 * a).fract());
        let side = if a + b > 1. { 0.262 } else { -0.262 };
        let out = f + 0.03 + 0.045 * b;
        k.hose(&[V(x0, h0, f + 0.004), V(x0, h0 - 0.012, out), V(u + side * 0.96, h0 - 0.05, out), V(u + side, (h0 + h1) * 0.5 - 0.06, out - 0.01), V(u + side * 0.96, h1 - 0.05, out), V(x1, h1 - 0.012, out), V(x1, h1, f + 0.004)], 0.0030, if burnt { plain(0x0f0d0c, 0.95) } else { plain(tints[j as usize % 8], 0.6) });
    }
    k.b.tiny = false;
}
/// The back of a cabinet. Nobody was ever meant to see it.
fn behind(k: &mut Bench, u: f32, i: i32, theme: u8) {
    let mut r = k.part(V(u, 0., 0.), 180., 0.);
    let f = 0.402;
    let mut at = 0;
    let mut j = 0;
    let mut ports: Vec<f32> = Vec::new();
    while at < UNITS_HIGH - 1 {
        let d = r.dice(i * 37 + j * 5 + 2000);
        let (print, tall) = if d < 0.46 { (REAR_A, 1) } else if d < 0.82 { (REAR_B, 2) } else { (BLANK_PLAIN, 1) };
        if d < 0.95 {
            let mid = FOOT + U * (at as f32 + tall as f32 * 0.5);
            r.print(print, V(0., mid, f + 0.012 * d), (WIDE, U * tall as f32 - 0.001));
            if d < 0.82 {
                ports.push(mid);
            }
        }
        at += tall;
        j += 1;
    }
    // Two strips of sockets, and bundles tied to the frame.
    r.b.fine = true;
    for s in [-1., 1.] {
        for half in 0..2 {
            r.print(STRIP, V(s * 0.258, 0.58 + 0.93 * half as f32, 0.470), (0.052, 0.92));
        }
    }
    let tints = [0x17191b, 0x17191b, 0x24507e, 0x17191b, 0x6d7270, 0x7a6a1e, 0x17191b, 0x7a2a20, 0x24507e];
    r.b.tiny = true;
    for (n, h) in ports.iter().enumerate().filter(|(n, _)| r.dice(i * 41 + *n as i32) < 0.62).map(|(n, h)| (n, *h)).collect::<Vec<_>>() {
        let a = r.dice(i * 43 + n as i32 + 700);
        let b = r.dice(i * 47 + n as i32 + 800);
        let side = if a < 0.5 { -1. } else { 1. };
        let x = -0.20 + 0.40 * b;
        let lane = side * (0.205 + 0.045 * r.dice(n as i32 + 90));
        let out = 0.475 + 0.045 * a;
        let up = r.dice(i * 53 + n as i32) < 0.6;
        let end = if up { 2.08 } else { (h - 0.35 - 0.5 * b).max(0.13) };
        let thick = [0.0045, 0.0032, 0.0060, 0.0038][n % 4];
        r.hose(&[V(x, h, f + 0.01), V(x, h - 0.02, out - 0.01), V(x + (lane - x) * 0.6, h - 0.07 - 0.05 * b, out + 0.012), V(lane, h + if up { 0.10 } else { -0.16 }, out), V(lane + 0.01 * side, (h + end) * 0.5, out - 0.012), V(lane, end, 0.46)], thick, plain(tints[(n * 5 + i as usize) % 9], 0.7));
    }
    r.b.tiny = false;
    // A thick bundle that goes up into the trough.
    let x = -0.21 + 0.10 * r.dice(i + 60);
    r.hose(&[V(x, 0.30, 0.44), V(x + 0.01, 0.9, 0.47), V(x - 0.01, 1.5, 0.465), V(x + 0.02, 2.10, 0.47), V(x + 0.03, 2.28, 0.40)], 0.016, plain(0x15171a, 0.8));
    for h in [0.55, 0.95, 1.35, 1.75] {
        r.cuff(V(x, h, 0.468), V(x + 0.001, h + 0.012, 0.468), 0.0185, plain(0x7d807a, 0.8));
    }
    r.b.fine = false;
    // Half of the doors at the back were taken off for good.
    if r.dice(i * 3 + 33 + theme as i32) < 0.35 {
        r.mesh(V(-0.298, 0.105, 0.541), (0.596, 1.93), plain(0x23282b, 0.8));
        r.board(V(0.27, 1.0, 0.552), V(0.02, 0.15, 0.012), 0.003, BRUSHED);
    }
}
/// The trough on top of a row. The cables of all cabinets run in it, below loose lids.
fn trough(k: &mut Bench, w: f32) {
    let rail = metal(0x4a5256, 0.7);
    for s in [-1., 1.] {
        k.block(V(0., 2.125, s * 0.53), V(w, 0.045, 0.02), rail);
        k.block(V(0., 2.355, s * 0.53), V(w, 0.045, 0.02), rail);
        let n = (w / 0.32) as i32;
        let posts: Vec<(V, V, u32, f32)> = (0..=n).map(|i| (V(-w * 0.5 + 0.02 + (w - 0.04) * i as f32 / n as f32, 2.24, s * 0.53), V(0.022, 0.20, 0.014), rail.1, rail.2)).collect();
        k.blocks(prints::SMOOTH, &posts);
    }
    k.block(V(0., 2.106, 0.), V(w, 0.008, 1.04), CASE);
    for (j, (z, r, tint)) in [(-0.44, 0.030, 0x15171a), (-0.33, 0.040, 0x1a1c1f), (0.45, 0.026, 0x24405c), (0.38, 0.036, 0x15171a), (0.46, 0.020, 0x5c5220)].into_iter().enumerate() {
        let wave = |t: f32| V(-w * 0.5 + w * t, 2.12 + r + 0.10 * (j % 3) as f32 * 0.6, z + 0.02 * (t * 9. + j as f32 * 2.).sin());
        let pts: Vec<V> = (0..=6).map(|i| wave(i as f32 / 6.)).collect();
        k.hose(&pts, r, plain(tint, 0.8));
    }
    // The lids: three do not fit any more.
    let n = (w / 0.68).round() as i32;
    let each = w / n as f32;
    for i in 0..n {
        let u = -w * 0.5 + each * (i as f32 + 0.5);
        let mut lid = k.part(V(u, 2.386, 0.), 0., 0.);
        let bent = if lid.dice(i + 5) > 0.8 { 0.006 } else { 0. };
        lid.hulk(V(0., bent, 0.), V(each - 0.006, 0.012, 1.09), metal(0x565e62, 0.75));
    }
}

/// The memory of the memories: who gave what, and in which row it ended up.
fn index(k: &mut Bench, cols: i32) {
    let (w, top, d) = (cols as f32 * TILL + 0.06, 1.06, 1.1);
    let wood = Paint(WOOD, 0x4a3828, 0.55);
    k.block(V(0., 0.05, 0.), V(w - 0.1, 0.1, d - 0.12), DARK);
    k.board(V(0., 0.54, 0.), V(w - 0.02, 0.88, d - 0.05), 0.003, plain(0x3c4543, 0.55));
    k.board(V(0., top - 0.02, 0.), V(w, 0.04, d), 0.006, wood);
    k.board(V(0., 0.108, 0.), V(w, 0.016, d - 0.02), 0.003, ZINC);
    let rows = 5;
    let (cw, ch) = (TILL, 0.86 / rows as f32);
    for side in [0., 180.] {
        let mut s = k.part(O, side, 0.);
        let f = d * 0.5 - 0.024;
        for c in 0..cols {
            for r in 0..rows {
                let n = c * rows + r + side as i32;
                let luck = s.dice(n + 50);
                let mid = V(-w * 0.5 + 0.03 + cw * (c as f32 + 0.5), 0.125 + ch * (r as f32 + 0.5), f);
                let print = [INDEX_A, INDEX_B, INDEX_C, INDEX_A, INDEX_B][(luck * 5.) as usize % 5];
                let out = if luck > 0.95 { 0.10 + 0.22 * s.dice(n) } else if luck > 0.80 { 0.012 } else { 0. };
                if out > 0. {
                    // Pulled out, with cassettes standing in it.
                    s.block(mid + Z * (out * 0.5), V(cw - 0.012, ch - 0.014, out), plain(0x3c4543, 0.55));
                    if out > 0.05 {
                        let tray = V(mid.0, mid.1 + ch * 0.5 - 0.006, mid.2 + out * 0.5);
                        s.block(tray, V(cw - 0.03, 0.002, out - 0.02), BLACK);
                        s.b.fine = true;
                        for q in 0..((out - 0.03) / 0.017) as i32 {
                            let z = mid.2 + 0.015 + 0.017 * q as f32;
                            let tint = [0x8f8c80, 0x2a3034, 0x6d6a5c, 0x3a5a68][(s.dice(n * 3 + q) * 4.) as usize % 4];
                            let up = 0.012 * s.dice(q + n * 7);
                            s.block(V(mid.0, mid.1 + ch * 0.5 - 0.02 + up, z), V(cw - 0.045, 0.05, 0.011), plain(tint, 0.5));
                        }
                        s.b.fine = false;
                    }
                }
                s.print(print, mid + Z * (out + 0.0008), (cw - 0.006, ch - 0.006));
            }
        }
    }
    if cols > 9 {
        on_the_index(k, Y * top);
    }
}
/// A terminal, cards in trays, cassettes that were not put back.
fn on_the_index(k: &mut Bench, t: V) {
    k.b.fine = true;
    screen(k, t + V(0.45, 0., 0.05), 14., (0.44, 0.275), SCREEN_RACKS, 0.9);
    keyboard(k, t + V(0.40, 0., 0.33), 8.);
    for (i, (x, z, a)) in [(-1.35, 0.22, 6.), (-1.02, 0.18, -4.), (1.30, -0.15, 12.)].into_iter().enumerate() {
        let mut q = k.part(t + V(x, 0., z), a, 0.);
        q.board(V(0., 0.004, 0.), V(0.24, 0.008, 0.33), 0.003, plain(0x4a4f50, 0.6));
        for (u, v, w, d) in [(-0.118, 0., 0.006, 0.33), (0.118, 0., 0.006, 0.33), (0., -0.162, 0.24, 0.006)] {
            q.block(V(u, 0.03, v), V(w, 0.055, d), plain(0x4a4f50, 0.6));
        }
        for j in 0..9 {
            q.block(V(0.004 * (j % 3) as f32, 0.012 + 0.0042 * j as f32, 0.006), V(0.21, 0.004, 0.297), plain([0x8c8a7e, 0x86847a, 0x918f86][(i + j) % 3], 1.2));
        }
        q.stick([HEADS, ROTA, CHART][i], V(0.004, 0.052, 0.006), (X * 0.21, Z * -0.294), 0xd8d4c6, 1.2);
    }
    for (i, (x, z)) in [(0.02, 0.32), (0.06, 0.30), (0.85, 0.36), (-0.62, 0.30), (-0.60, 0.33), (1.05, 0.10)].into_iter().enumerate() {
        cassette(k, t + V(x, 0.013 * (i % 2) as f32, z), 40. * i as f32, i);
    }
    k.b.fine = false;
}
/// A memory in its case: glass with threads in it, and a label written by hand.
fn cassette(k: &mut Bench, foot: V, turn: f32, i: usize) {
    let mut c = k.part(foot, turn, 0.);
    c.board(V(0., 0.0065, 0.), V(0.115, 0.012, 0.072), 0.002, plain(0x23282b, 0.35));
    c.stick(TAPES.cell(i, 2, 4), V(0., 0.0129, 0.), (X * 0.10, Z * -0.030), 0xffffff, 1.);
}
/// A flat screen on a foot, like the ones in the laboratories.
fn screen(k: &mut Bench, foot: V, yaw: f32, (w, h): (f32, f32), picture: Print, bright: f32) {
    let mut m = k.part(foot, yaw, 0.);
    m.board(V(0., 0.006, 0.), V(0.22, 0.012, 0.17), 0.005, BLACK);
    m.board(V(0., 0.07, -0.03), V(0.05, 0.13, 0.03), 0.006, BLACK);
    let mut s = m.part(V(0., 0.075 + h * 0.5, 0.), 0., 6.);
    s.board(O, V(w + 0.034, h + 0.040, 0.032), 0.007, BLACK);
    s.board(V(0., 0., -0.026), V(w * 0.6, h * 0.6, 0.03), 0.01, BLACK);
    s.glass(picture, V(0., 0.003, 0.0166), (w, h), bright);
    s.led(V(w * 0.5 - 0.01, -h * 0.5 - 0.009, 0.0162), 0.003, 0x4adf7a);
}
fn keyboard(k: &mut Bench, foot: V, yaw: f32) {
    let mut q = k.part(foot, yaw, 0.);
    q.board(V(0., 0.011, 0.), V(0.44, 0.022, 0.15), 0.006, BLACK);
    let keys: Vec<(V, V, u32, f32)> = (0..56)
        .map(|i| {
            let (x, z) = ((i % 14) as f32, (i / 14) as f32);
            (V(-0.198 + 0.0305 * x, 0.026, -0.05 + 0.031 * z), V(0.026, 0.009, 0.026), if i % 13 == 0 { 0x51565a } else { 0x2d3134 }, 0.7)
        })
        .collect();
    q.blocks(prints::SMOOTH, &keys);
}
/// An old lamp with two arms, springs and a dent in its shade. gear.rs knows where they stand,
/// plan_archive.rs hangs the light into them.
fn desk_lamp(k: &mut Bench, foot: V, yaw: f32, glow: u32) {
    let mut l = k.part(foot, yaw, 0.);
    let paint = plain(0x4a2f22, 0.5);
    l.lathe(O, &[(0.085, 0.), (0.088, 0.01), (0.080, 0.022), (0.022, 0.030), (0.016, 0.06)], paint, 22);
    let (a, b, c) = (V(0., 0.05, 0.), V(0., 0.34, -0.13), V(0., 0.50, 0.14));
    for s in [-0.012, 0.012] {
        l.pin(a + X * s, b + X * s, 0.0035, BRUSHED);
        l.pin(b + X * s, c + X * s, 0.0035, BRUSHED);
        l.pin(a.mix(b, 0.12) + X * s, a.mix(b, 0.5) + V(s, 0.02, 0.012), 0.0055, ZINC);
    }
    for p in [a, b, c] {
        l.drum(p - X * 0.02, p + X * 0.02, (0.012, 0.012), IRON, 12);
    }
    l.hose(&[a + V(0.02, 0.0, -0.01), a.mix(b, 0.5) + V(0.03, 0., -0.03), b + V(0.02, 0.02, -0.02), b.mix(c, 0.5) + V(0.02, -0.03, 0.), c], 0.003, RUBBER);
    let mut s = l.part(c + V(0., -0.02, 0.03), 0., -28.);
    s.lathe(O, &[(0.088, -0.075), (0.086, -0.068), (0.070, -0.030), (0.040, 0.015), (0.026, 0.035), (0.024, 0.065), (0., 0.068)], paint, 24);
    s.lathe(O, &[(0.083, -0.073), (0.067, -0.030), (0.036, 0.012), (0., 0.013)], plain(0xa8a294, 0.4), 24);
    s.lathe(Y * -0.045, &[(0., -0.022), (0.018, -0.016), (0.026, 0.004), (0.016, 0.034), (0.012, 0.05)], Paint(GLOW, glow, 1.), 14);
}

/// A table with an opened machine on it, under the only warm lamp of the storey.
fn workbench(k: &mut Bench) {
    let (w, d, top) = (2.4, 0.8, 0.9);
    let steel = plain(0x39413f, 0.55);
    for s in [-1., 1.] {
        for z in [-1., 1.] {
            k.board(V(s * (w * 0.5 - 0.05), (top - 0.045) * 0.5, z * (d * 0.5 - 0.05)), V(0.05, top - 0.045, 0.05), 0.004, steel);
        }
        k.board(V(s * (w * 0.5 - 0.05), 0.22, 0.), V(0.04, 0.04, d - 0.14), 0.003, steel);
    }
    k.board(V(0., 0.22, -d * 0.5 + 0.05), V(w - 0.14, 0.04, 0.04), 0.003, steel);
    k.board(V(0., 0.25, -0.02), V(w - 0.12, 0.02, d - 0.16), 0.003, plain(0x4b4f4d, 0.8));
    k.board(V(0., top - 0.0225, 0.), V(w, 0.045, d), 0.006, Paint(WOOD, 0x59462f, 0.8));
    // Drawers under one end.
    k.board(V(-0.78, 0.68, 0.02), V(0.52, 0.34, d - 0.12), 0.003, steel);
    for i in 0..3 {
        k.print(INDEX_B, V(-0.78, 0.795 - 0.112 * i as f32, d * 0.5 - 0.0392), (0.50, 0.106));
    }
    let t = Y * top;
    k.b.fine = true;
    // The mat, and the patient on it.
    k.board(t + V(0.12, 0.002, 0.06), V(0.95, 0.004, 0.58), 0.0015, plain(0x274447, 0.8));
    opened(k, t + V(0.05, 0.004, 0.03), 7.);
    screen(k, t + V(-0.72, 0., -0.12), 24., (0.40, 0.25), SCREEN_LOG, 0.8);
    keyboard(k, t + V(-0.60, 0., 0.19), 12.);
    // A soldering iron in its spiral, a reel of tin, small boxes full of screws.
    let s = t + V(0.88, 0., 0.10);
    k.board(s + Y * 0.012, V(0.13, 0.024, 0.09), 0.006, IRON);
    let coil: Vec<V> = (0..=60).map(|i| {
        let (a, q) = (i as f32 * 0.72, i as f32 / 60.);
        s + V(a.cos() * 0.017, 0.045 + 0.075 * q + a.sin() * 0.012, 0.03 - 0.10 * q + a.sin() * 0.010)
    }).collect();
    k.hose(&coil, 0.0016, BRUSHED);
    k.drum(s + V(0., 0.055, 0.02), s + V(0., 0.155, -0.11), (0.010, 0.014), plain(0x7a5a1c, 0.6), 12);
    k.hose(&[s + V(0., 0.155, -0.11), s + V(0.02, 0.17, -0.16), s + V(0.06, 0.04, -0.20), s + V(0.16, 0.004, -0.18), s + V(0.26, -0.10, -0.22)], 0.0035, RUBBER);
    k.drum(t + V(1.05, 0., 0.24), t + V(1.05, 0.045, 0.24), (0.032, 0.032), BRUSHED, 18);
    for i in 0..6 {
        let c = t + V(-0.32 + 0.075 * (i % 3) as f32, 0.018, -0.30 + 0.06 * (i / 3) as f32);
        k.board(c, V(0.07, 0.036, 0.055), 0.003, plain([0x24405c, 0x6b2f22, 0x5c5220][i % 3], 0.6));
    }
    // Screwdrivers and pliers, where they were dropped.
    for (i, (x, z, a)) in [(0.70, 0.27, 30.), (0.52, 0.31, -12.), (0.60, 0.22, 70.), (-0.22, 0.30, 15.), (-0.30, 0.24, -40.)].into_iter().enumerate() {
        let mut q = k.part(t + V(x, 0.011, z), a, 0.);
        q.drum(V(-0.09, 0., 0.), V(0.0, 0., 0.), (0.010, 0.009), plain([0x7a2a20, 0x7a6a1e, 0x24282a][i % 3], 0.5), 8);
        q.pin(V(0., -0.004, 0.), V(0.10, -0.007, 0.), 0.003, CHROME);
    }
    cassette(k, t + V(0.40, 0., 0.32), 24., 3);
    // A second machine waits below, next to a box of dead drives.
    k.board(V(0.25, 0.315, 0.02), V(0.44, 0.09, 0.60), 0.003, ZINC);
    k.print(SERVER_HOT, V(0.25, 0.315, 0.3208), (0.44, 0.085));
    k.board(V(0.86, 0.36, 0.05), V(0.36, 0.20, 0.46), 0.004, plain(0x6a5a42, 1.3));
    for i in 0..7 {
        k.block(V(0.74 + 0.04 * i as f32, 0.455, 0.05 + 0.02 * (i % 3) as f32), V(0.026, 0.05, 0.12), metal(0x6d7579, 0.5));
    }
    k.b.fine = false;
}
/// A server without its lid, seen from above.
fn opened(k: &mut Bench, foot: V, yaw: f32) {
    let mut m = k.part(foot, yaw, 0.);
    let (w, d, h) = (0.44, 0.50, 0.085);
    let steel = metal(0x7d8488, 0.5);
    m.board(V(0., 0.003, 0.), V(w, 0.006, d), 0.001, steel);
    for s in [-1., 1.] {
        m.block(V(s * (w * 0.5 - 0.002), h * 0.5, 0.), V(0.004, h, d), steel);
    }
    m.block(V(0., h * 0.5, -d * 0.5 + 0.002), V(w, h, 0.004), steel);
    m.print(SERVER_HOT, V(0., h * 0.5, d * 0.5 + 0.001), (w + 0.03, h));
    m.board(V(0., h * 0.5, d * 0.5 - 0.006), V(w, h, 0.012), 0.001, plain(0x1b1f22, 0.6));
    m.board(V(-0.03, 0.008, -0.05), V(0.36, 0.003, 0.36), 0.001, plain(0x173526, 0.45));
    let mut parts: Vec<(V, V, u32, f32)> = Vec::new();
    for j in 0..5 {
        parts.push((V(-0.17 + 0.085 * j as f32, 0.045, 0.165), V(0.074, 0.074, 0.036), 0x17191b, 0.5));
    }
    for j in 0..12 {
        let x = -0.185 + 0.0105 * j as f32 + if j > 5 { 0.185 } else { 0. };
        parts.push((V(x, 0.026, -0.02), V(0.004, 0.032, 0.14), if j % 4 == 1 { 0x2a5a3c } else { 0x1d2022 }, 0.5));
    }
    for j in 0..2 {
        // Fins of the two coolers.
        for q in 0..9 {
            parts.push((V(-0.075 + 0.17 * j as f32 - 0.036 + 0.009 * q as f32, 0.036, -0.02), V(0.0025, 0.046, 0.085), 0x868d91, 2.4));
        }
    }
    parts.push((V(0.17, 0.030, -0.14), V(0.07, 0.045, 0.19), 0x6d7579, 2.5));
    parts.push((V(-0.10, 0.018, -0.17), V(0.06, 0.018, 0.10), 0x24507e, 0.5));
    m.blocks(prints::SMOOTH, &parts);
    for j in 0..6 {
        let x = 0.15 - 0.012 * j as f32;
        let tint = [0x7a2a20, 0x17191b, 0x7a6a1e, 0x17191b, 0x7d807a, 0x24507e][j];
        m.hose(&[V(x, 0.03, -0.05), V(x - 0.02, 0.085 + 0.01 * (j % 3) as f32, 0.03), V(x - 0.10, 0.075, 0.09), V(-0.14 + 0.05 * j as f32, 0.04, 0.13)], 0.0024, plain(tint, 0.6));
    }
    // One of its drives lies beside it, the lid leans behind.
    m.board(V(0.30, 0.012, 0.13), V(0.10, 0.022, 0.146), 0.002, metal(0x5d656a, 0.5));
    let mut lid = m.part(V(0.02, 0.0, -0.32), 0., 18.);
    lid.block(V(0., 0.24, 0.), V(w, 0.47, 0.003), metal(0x686f73, 0.75));
}

/// Two stringers, seven steps, hooks above and wheels below.
fn ladder(k: &mut Bench) {
    let steel = plain(0x6b5a2a, 0.55);
    // The rail runs along the whole row.
    k.drum(V(-1.96, 2.12, -0.19), V(1.96, 2.12, -0.19), (0.016, 0.016), BRUSHED, 12);
    for u in [-1.9, -0.95, 0., 0.95, 1.9] {
        k.board(V(u, 2.12, -0.225), V(0.03, 0.05, 0.07), 0.004, ZINC);
    }
    let (low, high) = (V(0., 0.06, 0.20), V(0., 2.30, -0.17));
    for s in [-1., 1.] {
        let x = X * (s * 0.21);
        let mut p = k.part((low + high) * 0.5 + x, 0., (low.2 - high.2).atan2(high.1 - low.1).to_degrees());
        p.board(O, V(0.028, (high - low).len(), 0.062), 0.004, steel);
        k.drum(low + x + V(-0.016 * s - 0.012, 0., 0.0), low + x + V(-0.016 * s + 0.012, 0., 0.0), (0.045, 0.045), RUBBER, 16);
        k.hose(&[V(s * 0.21, 2.20, -0.155), V(s * 0.21, 2.18, -0.19), V(s * 0.21, 2.145, -0.215), V(s * 0.21, 2.10, -0.205)], 0.007, BRUSHED);
    }
    for i in 0..8 {
        let p = low.mix(high, 0.09 + 0.115 * i as f32);
        k.board(p, V(0.40, 0.022, 0.085), 0.004, metal(0x6d7579, 0.6));
        k.block(p + V(0., 0.012, 0.), V(0.36, 0.003, 0.07), RUBBER);
    }
}

/// A frame around the hole, and the tile that belongs there. The hole itself is a picture that
/// only looks deep (prints.rs), because the floor is solid.
fn pit(k: &mut Bench) {
    let c = k.at(0., 0., 0.);
    // Tiles lie on a grid of 60 cm.
    let corner = V(((c.0 - 0.3) / 0.6).round() * 0.6, c.1, ((c.2 - 0.3) / 0.6).round() * 0.6);
    prints::pit(k.b, corner);
    let warn = plain(0x7a641c, 0.6);
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        k.drum(V(x * 0.345, 0., z * 0.345), V(x * 0.345, 0.98, z * 0.345), (0.014, 0.014), warn, 12);
        k.drum(V(x * 0.345, 0., z * 0.345), V(x * 0.345, 0.012, z * 0.345), (0.04, 0.036), RUBBER, 12);
    }
    for h in [0.50, 0.97] {
        for (a, b) in [((-1., -1.), (1., -1.)), ((1., -1.), (1., 1.)), ((1., 1.), (-1., 1.)), ((-1., 1.), (-1., -1.))] {
            k.drum(V(a.0 * 0.345, h, a.1 * 0.345), V(b.0 * 0.345, h, b.1 * 0.345), (0.012, 0.012), warn, 10);
        }
    }
    for (n, a) in [(0, 0.), (1, 180.)] {
        let mut s = k.part(O, a, 0.);
        s.board(V(0., 0.74, 0.352), V(0.44, 0.20, 0.006), 0.002, plain(0x7a641c, 0.5));
        s.print(SIGN_VOLT, V(-0.12 + 0.02 * n as f32, 0.74, 0.3556), (0.16, 0.16));
    }
    // A hand lamp hangs on the rail and shines into it.
    let l = V(0.10, 0.42, -0.30);
    k.hose(&[l + V(0., 0.10, -0.045), l + V(0., 0.115, -0.03), l + V(0., 0.09, 0.)], 0.004, IRON);
    k.drum(l - Y * 0.02, l + Y * 0.09, (0.019, 0.017), RUBBER, 12);
    k.drum(l - Y * 0.17, l - Y * 0.02, (0.016, 0.016), Paint(GLOW, 0xffe2b8, 1.), 12);
    for i in 0..5 {
        let a = i as f32 * TAU / 5.;
        let p = V(a.cos() * 0.026, 0., a.sin() * 0.026);
        k.pin(l + p - Y * 0.17, l + p - Y * 0.01, 0.0018, IRON);
    }
    k.hose(&[l + Y * 0.09, l + V(0.03, 0.16, 0.02), l + V(0.10, 0.02, 0.06), V(0.30, 0.012, -0.10), V(0.52, 0.012, 0.10), V(0.95, 0.012, 0.35)], 0.004, plain(0x8a4a1c, 0.7));
    // Cables come out of it and lie on the floor.
    for i in 0..5 {
        let x = -0.16 + 0.08 * i as f32;
        let tint = [0x15171a, 0x24405c, 0x15171a, 0x6b5e20, 0x15171a][i];
        k.hose(&[V(x, -0.04, 0.10), V(x + 0.02, 0.05, 0.24), V(x * 1.4, 0.03, 0.36), V(x * 2.2 + 0.2, 0.011, 0.72 + 0.05 * i as f32), V(0.55 + 0.05 * i as f32, 0.011, 1.0 + 0.1 * (i % 2) as f32), V(1.05, 0.03 + 0.03 * i as f32, 1.0)], 0.009 + 0.002 * (i % 2) as f32, plain(tint, 0.7));
    }
}

/// It takes the warm air from the room and blows it, cold, below the floor.
fn cooler(k: &mut Bench) {
    let (w, h, d) = (1.7, 1.98, 0.9);
    let case = plain(0x7d827e, 0.55);
    k.block(V(0., 0.05, -0.02), V(w - 0.06, 0.1, d - 0.08), DARK);
    k.board(V(0., 0.1 + (h - 0.1) * 0.5, -0.01), V(w, h - 0.1, d - 0.02), 0.012, case);
    for s in [-1., 1.] {
        let u = s * w * 0.25;
        k.board(V(u, 1.04, d * 0.5 - 0.012), V(w * 0.5 - 0.012, h - 0.18, 0.022), 0.006, case);
        k.print(COOLER, V(u, 1.40, d * 0.5 - 0.0004), (0.80, 0.80));
        k.print(GRILLE, V(u, 0.58, d * 0.5 - 0.0004), (0.76, 0.4275));
        k.bar(V(-s * 0.05, 0.86, d * 0.5), V(-s * 0.05, 1.02, d * 0.5), Z * 0.035, 0.007, BRUSHED);
        // The sides take in air, too.
        for h in [0.62, 1.12, 1.62] {
            k.stick(GRILLE, V(s * (w * 0.5 + 0.0012), h, 0.), (Z * (-s * 0.72), Y * 0.405), 0xffffff, 1.);
        }
    }
    k.print(SIGN_COLD, V(0.62, 1.86, d * 0.5 + 0.0002), (0.11, 0.11));
    // Lagged pipes to the ceiling, a valve on each, drops underneath.
    for (i, u) in [-0.52, -0.30].into_iter().enumerate() {
        let lag = plain(0x23272a, 1.0);
        k.hose(&[V(u, h - 0.02, -0.18), V(u, h + 0.35, -0.18), V(u + 0.02, 3.2, -0.20), V(u, 4.6, -0.20)], 0.048, lag);
        for q in [h + 0.02, h + 0.62, 3.4] {
            k.drum(V(u, q, -0.18), V(u, q + 0.02, -0.18), (0.053, 0.053), plain(0x7d807a, 0.7), 14);
        }
        let v = V(u, h + 0.30, -0.18);
        k.drum(v - Y * 0.05, v + Y * 0.05, (0.056, 0.056), metal(0x8f7c4e, 0.5), 14);
        k.pin(v, v + V(0., 0., 0.12), 0.009, BRUSHED);
        k.hoop(v + V(0., 0., 0.12), (X, Y), 0.055, 0.007, plain([0x24507e, 0x7a2a20][i], 0.5));
        k.drum(v + V(0.05, 0.10, 0.), v + V(0.09, 0.10, 0.03), (0.035, 0.035), metal(0x8f7c4e, 0.4), 16);
        k.print(GAUGE_BAR, v + V(0.072, 0.115, 0.052), (0.07, 0.07));
    }
    k.board(V(0.36, h + 0.30, -0.10), V(0.62, 0.62, 0.50), 0.01, metal(0x5d656a, 0.7));
    k.board(V(0.36, 3.6, -0.10), V(0.56, 2.0, 0.44), 0.006, metal(0x5d656a, 0.7));
    k.b.fine = true;
    k.hose(&[V(0.70, 0.20, d * 0.5 - 0.02), V(0.74, 0.10, d * 0.5 + 0.06), V(0.70, 0.02, d * 0.5 + 0.14), V(0.50, 0.012, d * 0.5 + 0.22), V(0.42, 0.012, d * 0.5 + 0.20)], 0.009, plain(0x7d8a86, 0.3));
    k.b.fine = false;
}

/// Compressor, two long drums, a motor. The cold of the whole storey comes from here.
fn chiller(k: &mut Bench, w: f32) {
    let steel = plain(0x3e4a49, 0.6);
    let long = w - 0.9;
    // A frame of beams on concrete.
    k.board(V(0., 0.09, 0.), V(w, 0.18, 1.6), 0.01, Paint(CONCRETE, 0x5a5a56, 1.));
    for s in [-1., 1.] {
        for x in [-w * 0.5 + 0.08, 0., w * 0.5 - 0.08] {
            k.board(V(x, 1.28, s * 0.72), V(0.10, 2.2, 0.10), 0.006, steel);
        }
        k.board(V(0., 2.34, s * 0.72), V(w, 0.12, 0.10), 0.006, steel);
    }
    for x in [-w * 0.5 + 0.08, 0., w * 0.5 - 0.08] {
        k.board(V(x, 2.34, 0.), V(0.10, 0.12, 1.4), 0.006, steel);
    }
    k.board(V(0., 2.385, 0.), V(w, 0.03, 1.6), 0.004, Paint(TREAD, 0x4a525c, 0.9));
    // The drums, with ribs, end plates and bolts.
    for (h, z, r, tint) in [(0.62, 0.05, 0.36, 0x4d5c5c), (1.50, -0.12, 0.42, 0x5a5f58)] {
        k.drum(V(-long * 0.5 + 0.1, h, z), V(long * 0.5 - 0.1, h, z), (r, r), plain(tint, 0.6), 28);
        for s in [-1., 1.] {
            let e = s * (long * 0.5 - 0.1);
            k.drum(V(e - 0.03, h, z), V(e + 0.03, h, z), (r + 0.05, r + 0.05), ZINC, 28);
            let bolts: Vec<(V, V, u32, f32)> = (0..12)
                .map(|i| {
                    let a = i as f32 * TAU / 12.;
                    (V(e + s * 0.036, h + a.sin() * (r + 0.022), z + a.cos() * (r + 0.022)), V(0.016, 0.022, 0.022), 0x868d91, 2.4)
                })
                .collect();
            k.blocks(prints::SMOOTH, &bolts);
        }
        for i in 0..3 {
            let x = -long * 0.3 + long * 0.3 * i as f32;
            k.drum(V(x - 0.02, h, z), V(x + 0.02, h, z), (r + 0.012, r + 0.012), IRON, 28);
        }
    }
    // Motor and pump at one end, the switchboard at the other.
    let m = V(w * 0.5 - 0.46, 0.55, 0.30);
    k.drum(m - X * 0.26, m + X * 0.26, (0.20, 0.20), plain(0x27405a, 0.6), 24);
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        k.block(m + V(0., a.sin() * 0.205, a.cos() * 0.205), V(0.42, 0.012 + 0.02 * a.sin().abs(), 0.012 + 0.02 * a.cos().abs()), plain(0x27405a, 0.6));
    }
    k.board(m + V(0.02, 0.25, 0.), V(0.18, 0.12, 0.14), 0.008, plain(0x27405a, 0.6));
    k.board(V(-w * 0.5 + 0.42, 1.32, 0.50), V(0.62, 1.10, 0.34), 0.008, plain(0x7d827e, 0.55));
    k.print(ANALYSER, V(-w * 0.5 + 0.42, 1.58, 0.6712), (0.48, 0.274));
    k.print(SIGN_VOLT, V(-w * 0.5 + 0.28, 1.05, 0.6712), (0.13, 0.13));
    k.print(GRILLE, V(-w * 0.5 + 0.52, 1.02, 0.6712), (0.26, 0.146));
    // Pipes: down from the ceiling, through a valve, into the drums.
    for (i, x) in [-0.25 * long, 0.02 * long, 0.27 * long].into_iter().enumerate() {
        let lag = [plain(0x23272a, 1.), plain(0x6d6f68, 1.), metal(0x7a5a3c, 0.5)][i];
        let r = [0.075, 0.06, 0.04][i];
        k.hose(&[V(x, 4.6, 0.10), V(x, 3.0, 0.10), V(x + 0.05, 2.3, 0.30), V(x + 0.05, 1.7, 0.42), V(x, 1.15, 0.40), V(x, 0.86, 0.30), V(x, 0.66, 0.12)], r, lag);
        let v = V(x + 0.05, 1.95, 0.385);
        k.drum(v - Y * 0.07, v + Y * 0.07, (r + 0.03, r + 0.03), metal(0x8f7c4e, 0.5), 18);
        k.pin(v, v + Z * 0.17, 0.012, BRUSHED);
        k.hoop(v + Z * 0.17, (X, Y), 0.09, 0.010, plain([0x24507e, 0x7a2a20, 0x7a641c][i], 0.5));
        k.pin(v + V(-0.09, 0., 0.17), v + V(0.09, 0., 0.17), 0.006, IRON);
        k.pin(v + V(0., -0.09, 0.17), v + V(0., 0.09, 0.17), 0.006, IRON);
        k.drum(V(x + 0.20, 1.55, 0.36), V(x + 0.20, 1.55, 0.44), (0.055, 0.055), metal(0x8f7c4e, 0.4), 20);
        k.print([GAUGE_BAR, GAUGE_KELVIN, GAUGE_VACUUM][i], V(x + 0.20, 1.55, 0.4412), (0.105, 0.105));
        k.pin(V(x + 0.20, 1.55, 0.38), V(x + 0.05, 1.55, 0.40), 0.009, metal(0x8f7c4e, 0.4));
    }
    k.b.fine = true;
    for i in 0..5 {
        let x = -w * 0.5 + 0.2 + 0.1 * i as f32;
        k.hose(&[V(x, 0.78, 0.52), V(x + 0.05, 0.40, 0.60), V(x + 0.5 + 0.1 * i as f32, 0.22, 0.62), V(w * 0.2, 0.21, 0.56 + 0.02 * i as f32), m + V(0., 0.30, 0.05)], 0.010, RUBBER);
    }
    k.b.fine = false;
}

/// Four open frames full of sockets, and a curtain of cords in front of them.
fn patchwall(k: &mut Bench) {
    let w = 3.2;
    for i in 0..4 {
        let u = -w * 0.5 + 0.4 + 0.8 * i as f32;
        for s in [-1., 1.] {
            k.board(V(u + s * 0.262, 1.12, -0.10), V(0.045, 2.20, 0.07), 0.003, IRON);
            k.block(V(u + s * 0.262, 0.03, 0.02), V(0.05, 0.06, 0.60), IRON);
        }
        k.board(V(u, 2.20, -0.10), V(0.57, 0.05, 0.07), 0.003, IRON);
        // The wide finger ducts between two frames.
        k.block(V(u + 0.40, 1.12, -0.09), V(0.20, 2.10, 0.02), CASE);
        let teeth: Vec<(V, V, u32, f32)> = (0..42).map(|j| (V(u + 0.40, 0.14 + 0.048 * j as f32, -0.03), V(0.20, 0.010, 0.10), CASE.1, CASE.2)).collect();
        k.blocks(prints::SMOOTH, &teeth);
        let mut at = 0;
        let mut j = 0;
        while at < 44 {
            let d = k.dice(i * 71 + j * 3 + 5);
            let (print, tall) = if d < 0.40 { (PATCH, 1) } else if d < 0.66 { (SWITCH, 1) } else if d < 0.80 { (SWITCH_LIGHT, 1) } else if d < 0.92 { (BRUSH, 1) } else { (BLANK_PLAIN, 2) };
            let mid = 0.13 + U * (at as f32 + tall as f32 * 0.5);
            k.print(print, V(u, mid, -0.052 + 0.003 * d), (WIDE, U * tall as f32 - 0.001));
            at += tall;
            j += 1;
        }
        k.block(V(u, 1.11, -0.17), V(0.46, 1.95, 0.20), BLACK);
        k.b.fine = true;
        let tints = [0x24507e, 0x24507e, 0x7a6a1e, 0x1c1e20, 0x7d807a, 0x7a2a20, 0x2a5c40, 0x24507e, 0x1c1e20];
        for j in 0..34 {
            let q = i * 100 + j;
            let (a, b, c, e) = (k.dice(q + 3000), k.dice(q + 3200), k.dice(q + 3400), k.dice(q + 3600));
            let (x0, h0) = (u - 0.21 + 0.42 * a, 0.35 + 1.70 * b);
            let far = if e > 0.75 { 0.8 * if i < 3 { 1. } else { -1. } } else { 0. };
            let (x1, h1) = (u + far - 0.21 + 0.42 * c, (0.30 + 1.75 * e).min(2.0));
            let lane = u + if a + far > 0.5 { 0.40 } else { -0.40 } + 0.05 * (c - 0.5);
            let out = 0.02 + 0.17 * c;
            let low = h0.min(h1) - 0.10 - 0.35 * a * b;
            let f = -0.045;
            k.hose(&[V(x0, h0, f), V(x0 + 0.01, h0 - 0.02, f + 0.06), V((x0 + lane) * 0.5, h0 - 0.08, out), V(lane, low.max(0.16), out * 0.8), V((x1 + lane) * 0.5, h1 - 0.10, out), V(x1, h1 - 0.02, f + 0.06), V(x1, h1, f)], 0.0032, plain(tints[j as usize % 9], 0.6));
        }
        // Bundles come down from the tray below the ceiling.
        for j in 0..4 {
            let x = u + 0.30 + 0.055 * j as f32;
            k.hose(&[V(x - 0.1, 3.06, -0.05 + 0.03 * j as f32), V(x - 0.02, 2.72, 0.0), V(x, 2.30, -0.02), V(x, 1.60 - 0.3 * j as f32, 0.02), V(x - 0.02, 0.9 - 0.2 * j as f32, 0.02)], 0.014 + 0.003 * (j % 2) as f32, plain([0x15171a, 0x24405c, 0x15171a, 0x5c5220][j], 0.8));
        }
        k.b.fine = false;
    }
    // The tray itself, a ladder lying on its side.
    let tray = metal(0x565e62, 0.7);
    for z in [-0.16, 0.20] {
        k.board(V(0., 3.02, z), V(w + 1.4, 0.07, 0.014), 0.002, tray);
    }
    let rungs: Vec<(V, V, u32, f32)> = (0..18).map(|i| (V(-w * 0.5 - 0.6 + 0.26 * i as f32, 3.0, 0.02), V(0.024, 0.014, 0.36), tray.1, tray.2)).collect();
    k.blocks(prints::SMOOTH, &rungs);
    for u in [-1.9, -0.6, 0.6, 1.9] {
        for z in [-0.16, 0.20] {
            k.pin(V(u, 3.0, z), V(u, 4.6, z), 0.006, ZINC);
        }
    }
    for i in 0..5 {
        let z = -0.10 + 0.06 * i as f32;
        k.hose(&[V(-2.2, 3.04, z), V(-0.9, 3.045 + 0.01 * i as f32, z + 0.02), V(0.6, 3.04, z - 0.01), V(2.2, 3.045, z)], 0.018 + 0.004 * (i % 2) as f32, plain([0x15171a, 0x1a1c1f, 0x24405c, 0x15171a, 0x5c5220][i], 0.8));
    }
}

/// Five metres of table for the one who has to stay awake.
fn netdesk(k: &mut Bench) {
    let (w, d, top) = (5.0, 1.2, 0.8);
    k.board(V(0., top - 0.02, 0.), V(w, 0.04, d), 0.005, plain(0x34393a, 0.5));
    k.board(V(0., 0.42, -d * 0.5 + 0.03), V(w - 0.1, 0.72, 0.02), 0.003, ZINC);
    for i in 0..4 {
        let u = -w * 0.5 + 0.06 + (w - 0.12) * i as f32 / 3.;
        k.board(V(u, (top - 0.04) * 0.5, 0.02), V(0.05, top - 0.04, d - 0.16), 0.004, IRON);
    }
    // A shelf at the back carries the second row of screens.
    k.board(V(0.2, top + 0.40, -0.44), V(3.4, 0.024, 0.26), 0.004, IRON);
    for u in [-1.45, 0.2, 1.85] {
        k.board(V(u, top + 0.20, -0.46), V(0.04, 0.40, 0.18), 0.003, IRON);
    }
    k.b.fine = true;
    let t = Y * top;
    let low = [(-1.75, 18., SCREEN_LOG, 0.9), (-1.05, 6., SCREEN_RACKS, 1.), (-0.35, -8., SCREEN_LIST, 0.9), (1.05, 10., SCREEN_LOG, 0.7), (1.75, -14., SCREEN_RACKS, 0.8)];
    for (u, a, p, bright) in low {
        screen(k, t + V(u, 0., -0.12), a, (0.54, 0.3375), p, bright);
    }
    for (i, u) in [-1.2f32, -0.55, 0.1, 0.75, 1.4].into_iter().enumerate() {
        if i == 3 {
            // This one died years ago.
            k.board(t + V(u, 0.58, -0.42), V(0.50, 0.31, 0.03), 0.006, BLACK);
            continue;
        }
        k.board(t + V(u, 0.58, -0.42), V(0.50, 0.31, 0.03), 0.006, BLACK);
        k.glass([SCREEN_DOOR, SCREEN_LOST, SCREEN_DOOR, SCREEN_LOST, SCREEN_FIELD][i], t + V(u, 0.58, -0.4042), (0.46, 0.25875), 0.7);
    }
    keyboard(k, t + V(-1.0, 0., 0.30), -4.);
    keyboard(k, t + V(1.2, 0., 0.32), 9.);
    for (i, (u, v, a)) in [(-0.45, 0.36, 8.), (-0.20, 0.42, -14.), (0.45, 0.30, 4.), (0.62, 0.38, 24.), (1.95, 0.32, -9.), (-2.1, 0.30, 12.)].into_iter().enumerate() {
        let mut q = k.part(t + V(u, 0.0015, v), a, 0.);
        let print = [ROTA, CHART, MEMO.cell(3, 2, 2), PLAN, HEADS, CHART][i];
        let wide = [0.24, 0.17, 0.10, 0.30, 0.19, 0.17][i];
        q.stick(print, Y * (0.0004 * i as f32), (X * wide, Z * (-wide / print.shape())), 0xd4d0c4, 1.2);
    }
    for i in 0..4 {
        cassette(k, t + V(0.12 + 0.09 * i as f32, 0.0125 * (i % 3) as f32, 0.10 + 0.03 * (i % 2) as f32), 30. * i as f32, i + 2);
    }
    // Below it the machines, warm and loud.
    for (i, u) in [-1.9f32, -1.62, 0.35, 0.62, 1.5].into_iter().enumerate() {
        k.board(V(u, 0.25, -0.12), V(0.19, 0.44, 0.46), 0.006, plain(0x24282b, 0.6));
        k.stick([SERVER_B, SERVER_A][i % 2].part(0.02, 0., 0.42, 1.), V(u, 0.30, 0.1108), (Y * 0.36, X * -0.15), 0xffffff, 1.);
        k.led(V(u - 0.05, 0.06, 0.111), 0.006, [0x57b8e8, 0x4adf7a][i % 2]);
    }
    for i in 0..22 {
        let u = -2.2 + 0.2 * i as f32;
        let end = [-1.9, -1.62, 0.35, 0.62, 1.5][(i * 3) as usize % 5] + 0.02 * (i % 4) as f32;
        k.hose(&[V(u, top - 0.05, -0.46), V(u + 0.06, 0.46 - 0.05 * (i % 5) as f32, -0.42), V((u + end) * 0.5, 0.06 + 0.04 * (i % 3) as f32, -0.36), V(end, 0.16 + 0.03 * (i % 4) as f32, -0.36)], 0.0042 + 0.0012 * (i % 3) as f32, plain([0x15171a, 0x15171a, 0x24405c, 0x6d7270][(i % 4) as usize], 0.8));
    }
    k.b.fine = false;
}

/// Plates of copper below each other, each colder than the one above. In the lowest, behind
/// glass, everything anybody ever sold.
fn core(k: &mut Bench) {
    let (h, r) = (3.6, 1.2);
    let frame = plain(0x32383b, 0.55);
    // Four posts and a crown of steel, thick panes between them.
    k.board(V(0., 0.12, 0.), V(2.4, 0.24, 2.4), 0.02, plain(0x23282a, 0.6));
    k.board(V(0., h - 0.12, 0.), V(2.4, 0.24, 2.4), 0.02, frame);
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        k.board(V(x * (r - 0.07), h * 0.5, z * (r - 0.07)), V(0.14, h - 0.4, 0.14), 0.012, frame);
    }
    for a in [0., 90., 180., 270.] {
        let mut s = k.part(O, a, 0.);
        let (low, high) = (0.62, h - 0.24);
        s.board(V(0., 0.43, r - 0.04), V(2.12, 0.38, 0.06), 0.008, frame);
        for u in [-0.70, 0.70] {
            s.print(GRILLE, V(u, 0.43, r - 0.0095), (0.46, 0.259));
        }
        s.print(SIGN_MAGNET, V(-0.18, 0.44, r - 0.0092), (0.18, 0.18));
        s.print(SIGN_COLD, V(0.18, 0.44, r - 0.0092), (0.18, 0.18));
        for i in 0..2 {
            s.pane(V(-1.06 + 1.06 * i as f32, low, r - 0.03), (1.06, high - low));
        }
        s.board(V(0., (low + high) * 0.5, r - 0.03), V(0.05, high - low, 0.05), 0.006, frame);
        s.board(V(0., low + 0.02, r - 0.03), V(2.12, 0.05, 0.05), 0.006, frame);
        s.board(V(0., high - 0.02, r - 0.03), V(2.12, 0.05, 0.05), 0.006, frame);
        // Cold light in the corners of the crown.
        s.board(V(0., high - 0.02, r - 0.14), V(1.6, 0.05, 0.08), 0.008, frame);
        s.block(V(0., high - 0.048, r - 0.14), V(1.5, 0.008, 0.03), Paint(GLOW, 0xcfe8ee, 1.));
    }
    let gold = metal(0xa07a3c, 0.30);
    let copper = metal(0x9a5a34, 0.34);
    let c = |h: f32| V(0., h, 0.);
    // The plates and the rods between them.
    let plates = [(3.16, 0.80, ZINC), (2.72, 0.70, gold), (2.30, 0.60, copper), (1.92, 0.50, gold), (1.58, 0.40, copper)];
    for (i, &(y, r, paint)) in plates.iter().enumerate() {
        k.lathe(c(y), &[(0., -0.016), (r - 0.004, -0.016), (r, -0.012), (r, 0.012), (r - 0.004, 0.016), (0., 0.016)], paint, 48);
        let next = plates.get(i + 1).map_or((1.18, 0.30, copper), |p| *p);
        for j in 0..6 {
            let a = j as f32 * TAU / 6. + 0.2 * i as f32;
            let q = next.1 * 0.86;
            k.pin(V(a.cos() * q, next.0, a.sin() * q), V(a.cos() * q, y, a.sin() * q), 0.013, BRUSHED);
            k.b.fine = true;
            for s in [0.024, -0.024] {
                k.drum(V(a.cos() * q, y + s - 0.006, a.sin() * q), V(a.cos() * q, y + s + 0.006, a.sin() * q), (0.021, 0.021), BRUSHED, 6);
            }
            k.b.fine = false;
        }
        // Thin lines run from plate to plate in loops, so that they can shrink in the cold.
        k.b.fine = true;
        for j in 0..18 {
            let a = j as f32 * TAU / 18. + 0.1;
            let (ro, ri) = (r * 0.72, next.1 * 0.80);
            let p = |rad: f32, b: f32, h: f32| V(b.cos() * rad, h, b.sin() * rad);
            let gap = y - next.0;
            let line = if j % 3 == 0 { gold } else if j % 3 == 1 { copper } else { BRUSHED };
            k.hose(&[p(ro, a, y - 0.016), p(ro, a, y - gap * 0.30), p(ro + 0.05, a + 0.10, y - gap * 0.45), p(ro - 0.02, a + 0.18, y - gap * 0.58), p(ri, a + 0.08, y - gap * 0.75), p(ri, a + 0.06, next.0 + 0.016)], 0.0038, line);
        }
        // Boxes with electronics, sorted around the edge.
        for j in 0..7 {
            let a = j as f32 * TAU / 7. + i as f32;
            if k.dice(i as i32 * 9 + j) < 0.6 {
                let mut q = k.part(V(a.sin() * r * 0.78, y - 0.05, a.cos() * r * 0.78), a.to_degrees(), 0.);
                q.board(O, V(0.075, 0.06, 0.05), 0.004, if j % 2 == 0 { gold } else { ZINC });
                for s in [-0.02, 0.02] {
                    q.drum(V(s, 0., 0.025), V(s, 0., 0.045), (0.006, 0.006), gold, 6);
                }
            }
        }
        k.b.fine = false;
    }
    // The heart: a spiral around a flask that glimmers.
    let spiral = |rad: f32, from: f32, to: f32, turns: f32| -> Vec<V> { (0..=(turns * 14.) as i32).map(|i| {
        let t = i as f32 / (turns * 14.);
        let a = t * turns * TAU;
        V(a.cos() * rad, from + (to - from) * t, a.sin() * rad)
    }).collect() };
    k.hose(&spiral(0.235, 1.54, 1.22, 7.), 0.009, copper);
    k.hose(&spiral(0.30, 2.26, 1.98, 5.), 0.008, gold);
    k.lathe(c(1.18), &[(0., -0.02), (0.30, -0.02), (0.31, 0.), (0.30, 0.02), (0., 0.02)], copper, 40);
    k.lathe(c(0.70), &[(0., 0.), (0.10, 0.006), (0.17, 0.05), (0.19, 0.12), (0.19, 0.42), (0.21, 0.45)], gold, 32);
    k.lathe(c(1.21), &[(0.06, 0.), (0.13, 0.04), (0.15, 0.12), (0.13, 0.22), (0.07, 0.29), (0.05, 0.33)], Paint(PLASMA, 0x7fd0e6, 1.), 24);
    k.blown(c(1.19), &[(0.10, 0.), (0.19, 0.05), (0.20, 0.13), (0.18, 0.26), (0.10, 0.34)], 28);
    // Thick lines come in through the crown.
    for (i, a) in [0.6f32, 1.9, 3.4, 4.7].into_iter().enumerate() {
        let (x, z) = (a.cos() * 0.55, a.sin() * 0.55);
        k.drum(V(x, 3.16, z), V(x, h - 0.2, z), (0.07, 0.07), BRUSHED, 18);
        k.drum(V(x, h - 0.02, z), V(x, h + 0.10, z), (0.12, 0.12), ZINC, 20);
        k.hose(&[V(x, h + 0.05, z), V(x, h + 0.35, z), V(x * 1.5, h + 0.62, z * 1.5), V(x * 2.2, 4.62, z * 2.2)], 0.055, if i % 2 == 0 { plain(0x23272a, 0.9) } else { metal(0x868d91, 0.5) });
    }
    for i in 0..9 {
        let u = -0.8 + 0.2 * i as f32;
        k.hose(&[V(u, h - 0.02, -1.05), V(u, h + 0.25, -1.08), V(u * 0.9, 4.3, -1.0), V(u * 0.9, 4.62, -0.9)], 0.016 + 0.006 * (i % 2) as f32, plain([0x15171a, 0x24405c, 0x15171a][(i % 3) as usize], 0.8));
    }
}

/// Where the core is spoken to: a sloped board with keys, two small screens, a paper cup.
fn lectern(k: &mut Bench) {
    let (w, h, d) = (1.8, 1.05, 0.8);
    let case = plain(0x3a4144, 0.55);
    k.block(V(0., 0.05, 0.), V(w - 0.1, 0.1, d - 0.12), DARK);
    k.board(V(0., 0.50, -0.02), V(w, 0.80, d - 0.08), 0.01, case);
    for i in 0..3 {
        let u = -0.59 + 0.59 * i as f32;
        k.board(V(u, 0.49, d * 0.5 - 0.052), V(0.575, 0.72, 0.02), 0.004, case);
        k.print(GRILLE, V(u, 0.30, d * 0.5 - 0.0408), (0.40, 0.225));
        k.board(V(u, 0.78, d * 0.5 - 0.037), V(0.10, 0.022, 0.014), 0.004, BRUSHED);
    }
    k.board(V(0., 0.93, -0.20), V(w, 0.24, 0.40), 0.01, case);
    let mut p = k.part(V(0., 0.955, 0.17), 0., -16.);
    p.board(V(0., -0.02, 0.), V(w, 0.05, 0.42), 0.01, case);
    p.stick(CONSOLE, V(-0.36, 0.0055, 0.), (X * 0.80, Z * -0.35), 0xffffff, 1.);
    p.stick(KEYPAD, V(0.24, 0.0055, 0.03), (X * 0.16, Z * -0.233), 0xffffff, 1.);
    p.stick(GAUGE_KELVIN, V(0.50, 0.0055, -0.06), (X * 0.17, Z * -0.17), 0xffffff, 1.);
    p.stick(GAUGE_VACUUM, V(0.71, 0.0055, -0.06), (X * 0.17, Z * -0.17), 0xffffff, 1.);
    p.stick(MONITOR_KEYS, V(0.60, 0.0055, 0.12), (X * 0.34, Z * -0.068), 0xffffff, 1.);
    k.b.fine = true;
    screen(k, V(-0.64, h, -0.18), 16., (0.34, 0.2125), SCREEN_LOST, 0.9);
    screen(k, V(0.64, h, -0.18), -16., (0.34, 0.2125), SCREEN_FIELD, 0.9);
    for i in 0..5 {
        let u = -0.7 + 0.34 * i as f32;
        k.hose(&[V(u, 0.6, -d * 0.5 + 0.02), V(u + 0.02, 0.3, -d * 0.5 - 0.05), V(u + 0.05, 0.03, -d * 0.5 - 0.16), V(u * 0.7, 0.02, -d * 0.5 - 0.55), V(u * 0.6, 0.05, -1.50)], 0.012 + 0.004 * (i % 2) as f32, RUBBER);
    }
    k.b.fine = false;
}
