//! Words and numbers about cameras: the small count beside the status bars while
//! hijacked cameras watch for the player, distances of people behind walls, and the
//! screen of Voss Neural's surveillance system when looking through a camera.
//! feed.glsl does the picture itself.
use super::*;
use crate::scan::Mood;

extern "C" {
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
}

const FAINT: u32 = 0x9fc4cc;

/// Hand this frame's numbers to feed.glsl. `post` is the program of lens.frag, in use.
pub(in super::super) unsafe fn tell(post: u32, g: &Game, calm: bool, aspect: f32) {
    // Static while it connects, and again when the hijack runs out.
    let left = g.remote.and_then(|i| g.cams.get(i)).map_or(99., |c| c.mine);
    let bad = (1. - g.tuned / 0.45).max((1. - left / 4.) * 0.55).clamp(0., 1.);
    let numbers = [g.remote.is_some() as u8 as f32, g.clock % 97., bad * if calm { 0.35 } else { 1. }, aspect];
    glUniform4fv(glGetUniformLocation(post, b"feed\0".as_ptr()), 1, &numbers);
}

/// Where something lands on the bowed picture (see feedBend in feed.glsl).
fn bow(lens: &Lens, set: &Settings, (x, y): (f32, f32)) -> (f32, f32) {
    if !set.quality {
        return (x, y);
    }
    let (u, v) = (x / lens.width - 0.5, y / 720. - 0.5);
    let (mut a, mut b) = (u, v);
    for _ in 0..4 {
        let k = 1.11 / (1. + 0.22 * (a * a + b * b));
        (a, b) = (u * k, v * k);
    }
    ((a + 0.5) * lens.width, (b + 0.5) * 720.)
}

/// "2 EYES / 5 IN SIGHT" above the status bars.
pub(super) unsafe fn count(g: &Game) {
    let (eyes, seen, left) = g.eyes();
    if eyes == 0 {
        return;
    }
    shade(0., 572., 300., 34., 0.75, 0.);
    let low = left < 5. && (g.clock * 2.).fract() < 0.5;
    let c = if low { GOLD } else { ICE };
    // An eye.
    color(c, 1.);
    for v in [-1., 1.] {
        stroke((34., 590.), (40., 590. + 5. * v), 1.8);
        stroke((40., 590. + 5. * v), (47., 590. + 5. * v), 1.8);
        stroke((47., 590. + 5. * v), (53., 590.), 1.8);
    }
    diamond(43.5, 590., 3., c, 1.);
    let words = format!("{eyes} EYE{}  /  {seen} IN SIGHT", if eyes > 1 { "S" } else { "" });
    text(62., 585., &words, 1.5, c);
    if left < 1000. {
        text(62. + measure(&words, 1.5) + 14., 585., &format!("{} S", left.ceil()), 1.5, if low { GOLD } else { DIM });
    }
}

/// How far away the people behind walls are. Only near the middle of the picture it
/// also says who they are.
pub(super) unsafe fn distances(g: &Game, lens: &Lens) {
    let mut near: Vec<_> = (0..g.sights.len().min(g.guards.len()))
        .filter(|&i| g.sights[i].behind > 0.5 && g.sights[i].glow() > 0.4)
        .map(|i| (i, (g.sights[i].p - lens.eye).len()))
        .filter(|(_, far)| *far < 45.)
        .collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    // One person may also have a name: whoever is closest to the crosshair.
    let aside = |i: usize| {
        let (x, y, ahead) = lens.at(g.sights[i].p + Y * 0.9);
        if ahead { (x - lens.width / 2.).hypot((y - 360.) * 0.6) } else { 9999. }
    };
    let named = near.iter().filter(|(_, far)| *far < 30.).map(|(i, _)| (*i, aside(*i))).filter(|n| n.1 < 60.);
    let named = named.min_by(|a, b| a.1.total_cmp(&b.1)).map(|n| n.0);
    near.sort_by_key(|(i, _)| Some(*i) != named);
    let mut taken: Vec<(f32, f32, f32)> = Vec::new();
    for (i, far) in near.into_iter().take(9) {
        let (s, b) = (&g.sights[i], &g.guards[i]);
        let (x, y, ahead) = lens.at(s.p - Y * 0.12);
        let on = ahead && (30. ..lens.width - 30.).contains(&x) && (110. ..560.).contains(&y);
        // One number is better than two on top of each other.
        if !on || taken.iter().any(|(a, b, wide)| (a - x).abs() < *wide && (b - y).abs() < 26.) {
            continue;
        }
        taken.push((x, y, if named == Some(i) { 90. } else { 40. }));
        let c = s.mood.color();
        centered(x, y + 3., &format!("{} M", far.round()), 1.4, c);
        if named == Some(i) {
            let state = if s.by.is_some() { s.mood.name() } else { "LAST SEEN" };
            centered(x, y + 17., &format!("{}  /  {state}", job(b)), 1.3, 0xc9d6e4);
        }
    }
}

/// What the tower's own system calls somebody.
fn job(b: &Guard) -> &'static str {
    match b.role {
        Role::Voss => "DIRECTOR VOSS",
        Role::Guard => "SECURITY",
        Role::Enforcer => "ENFORCER",
        Role::Marksman => "MARKSMAN",
        Role::Technician => "TECHNICIAN",
        Role::Warden => "WARDEN",
        Role::Drone => "DRONE",
        Role::Turret => "TURRET",
        Role::Scientist => "RESEARCH",
        Role::Civilian => "VISITOR",
        Role::Subject => "PROPERTY",
        Role::Hunter => "RETRIEVER",
        Role::Protector => "PROTECTOR",
    }
}

/// Corners of a box around something that moves.
unsafe fn corners(x0: f32, y0: f32, x1: f32, y1: f32, c: u32, a: f32) {
    let long = ((x1 - x0).min(y1 - y0) * 0.28).clamp(4., 16.);
    for (x, y, sx, sy) in [(x0, y0, 1., 1.), (x1, y0, -1., 1.), (x0, y1, 1., -1.), (x1, y1, -1., -1.)] {
        rect(x.min(x + sx * long), y - 0.8, long, 1.6, c, a);
        rect(x - 0.8, y.min(y + sy * long), 1.6, long, c, a);
    }
}
/// A box around somebody, and what the system knows about them.
#[allow(clippy::too_many_arguments)]
unsafe fn framed(lens: &Lens, set: &Settings, feet: V, tall: f32, wide: f32, c: u32, moving: bool, words: [&str; 2], far: f32, taken: &mut Vec<(f32, f32)>) {
    let (x, top, ahead) = lens.at(feet + Y * tall);
    let (low_x, low, below) = lens.at(feet);
    if !ahead || !below {
        return;
    }
    let half = wide * 360. / (lens.slope * far.max(0.6));
    let (x0, y0) = bow(lens, set, (x.min(low_x) - half, top.min(low) - 3.));
    let (x1, y1) = bow(lens, set, (x.max(low_x) + half, top.max(low) + 3.));
    if x1 < 40. || x0 > lens.width - 40. || y1 < 60. || y0 > 600. {
        return;
    }
    corners(x0, y0, x1, y1, c, if moving { 0.95 } else { 0.55 });
    // Small boxes and crowds go without words.
    if y1 - y0 < 26. || taken.iter().any(|(a, b)| (a - x1).abs() < 120. && (b - y0).abs() < 25.) {
        return;
    }
    taken.push((x1, y0));
    text(x1 + 6., y0, words[0], 1.4, c);
    text(x1 + 6., y0 + 14., words[1], 1.25, FAINT);
}

/// The whole screen of the surveillance system.
pub(super) unsafe fn screen(g: &Game, set: &Settings, lens: &Lens, i: usize) {
    let (width, eye) = (lens.width, g.cams[i].p);
    let x = width / 2.;
    let mut taken = Vec::new();
    // Everybody in the picture. `scout` renews the mark of all who are, every step.
    for (j, b) in g.guards.iter().enumerate() {
        let sight = g.sights.get(j);
        let down = !b.up() && sight.is_some_and(|s| s.by.is_some() && !s.hidden);
        if b.marked < 29.8 && !down {
            continue;
        }
        let mood = Mood::of(b);
        let pace = b.b.v.flat().len();
        let c = if mood == Mood::Calm { 0xd6eef2 } else { mood.color() };
        let far = (b.b.p + Y - eye).len();
        let (tall, wide) = if b.up() { (b.size().1 * 2. + 0.1, b.size().0 + 0.2) } else { (0.5, 0.9) };
        let state = if pace > 0.3 && b.up() { "MOTION" } else { mood.name() };
        let line = format!("{state}  {far:.0} M");
        framed(lens, set, b.b.p, tall, wide, c, pace > 0.3, [job(b), &line], far, &mut taken);
    }
    // The player's own body stands somewhere out there, and the system has no idea.
    let far = (g.b.p + Y - eye).len();
    if far < 40. && visible(&g.w, eye, g.b.p + Y * 1.2) {
        framed(lens, set, g.b.p, 1.85, 0.5, ICE, false, ["YOU", "NO MATCH ON FILE"], far, &mut taken);
    }

    // Other cameras to go on to.
    let mut reach = 0;
    for (k, c) in g.cams.iter().enumerate() {
        if k == i || c.dead || !g.live(c.circuit) || !visible(&g.w, eye, c.p) {
            continue;
        }
        reach += 1;
        let (cx, cy, ahead) = lens.at(c.p);
        let (cx, cy) = bow(lens, set, (cx, cy));
        if !ahead || !(60. ..width - 60.).contains(&cx) || !(90. ..590.).contains(&cy) {
            continue;
        }
        // The same angle as in `hop`.
        let aimed = (c.p - eye).unit().dot(g.dir()) > 0.95;
        let size = if aimed { 13. + (g.clock * 5.).sin() } else { 9. };
        corners(cx - size, cy - size, cx + size, cy + size, ICE, if aimed { 1. } else { 0.6 });
        let name = format!("CAM {:02}  {:.0} M", k + 1, (c.p - eye).len());
        centered(cx, cy - size - 14., &name, 1.25, ICE);
        if aimed {
            centered(cx, cy + size + 7., &set.keys.spell("[GHOSTWIRE]  /  HOP"), 1.4, WHITE);
        }
    }

    // The frame around the picture.
    corners(28., 28., width - 28., 600., FAINT, 0.7);
    rect(x - 9., 359.5, 18., 1., FAINT, 0.7);
    rect(x - 0.5, 351., 1., 18., FAINT, 0.7);
    let place = g.zone_at(eye).map_or("OUTSIDE", |z| z.name);
    text(46., 44., &format!("CAM {:02}", i + 1), 3., WHITE);
    text(46., 74., place, 1.7, 0xd6eef2);
    text(46., 94., &format!("{} CIRCUIT", g.cams[i].circuit.name()), 1.25, FAINT);

    let t = 23. * 3600. + 41. * 60. + g.tally.time;
    let part = |unit: f32, wrap: f32| ((t / unit) % wrap) as i32;
    let time = format!("2189-11-03  {:02}:{:02}:{:02}:{:02}", part(3600., 24.), part(60., 60.), part(1., 60.), (t.fract() * 25.) as i32);
    // Against a fixed left edge, so that running digits do not make it tremble.
    text(width - 250., 47., &time, 1.7, WHITE);
    let blink = !set.flashes || (g.clock * 0.8).fract() < 0.6;
    if blink {
        diamond(width - 243., 76., 5., RED, 1.);
    }
    text(width - 230., 71., "REC", 1.7, RED);
    text(width - 190., 72., "VOSS NEURAL / OVERWATCH", 1.3, FAINT);

    // Which way it looks, as a strip of compass marks.
    let heading = g.yaw.to_degrees().rem_euclid(360.);
    for k in -6..=6 {
        let mark = ((heading / 15.).round() as i32 + k) * 15;
        let at = x + (mark as f32 - heading) * 2.8;
        let main = mark.rem_euclid(90) == 0;
        let a = 0.8 * (1. - (at - x).abs() / 270.).max(0.);
        rect(at, 40., 1.2, if main { 10. } else { 5. }, FAINT, a);
        if main {
            let name = ["N", "E", "S", "W"][mark.rem_euclid(360) as usize / 90];
            centered(at, 54., name, 1.3, WHITE);
        }
    }

    let mine = g.cams[i].mine;
    let signal = if mine > 1000. { "ROOT ACCESS".to_owned() } else { format!("HIJACK  {:.0} S", mine.ceil()) };
    let c = if mine < 5. { GOLD } else { ICE };
    text(46., 128., &signal, 1.6, c);
    if mine < 1000. {
        rect(46., 118., 120., 2., FAINT, 0.3);
        rect(46., 118., 120. * (mine / 22.).min(1.), 2., c, 1.);
    }
    let others = match reach {
        0 => "NO OTHER CAMERA IN REACH".to_owned(),
        1 => "1 CAMERA IN REACH".to_owned(),
        n => format!("{n} CAMERAS IN REACH"),
    };
    text(width - 46. - measure(&others, 1.5), 556., &others, 1.5, if reach > 0 { ICE } else { FAINT });
    let leave = set.keys.spell("[USE]  /  LEAVE");
    text(width - 46. - measure(&leave, 1.5), 578., &leave, 1.5, WHITE);
}
