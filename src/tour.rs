//! `--tour`: photographs the whole mission for visual checks.
//!
//! Writes one raw 1280x720 RGBA frame per viewpoint, named tour-<name>.rgba, to
//! the current directory. tools/tour.py turns them into a contact sheet. A name
//! after the flag (`--tour lobby`) limits the run to matching viewpoints. Any other place
//! can be photographed without compiling: `at=0,1.6,19,0,2,-30` has the eyes at the first
//! three numbers and looks at the last three. `open=` instead of `at=` takes all panes out of
//! their frames first: whoever cannot tell the two pictures apart cannot see the glass. With
//! `,calm` behind the numbers the option LIGHTNING / SOFT is on.
use super::*;
use crate::motion::{Act, Look};
#[path = "footage.rs"]
mod footage;

/// A place to stand and a point to look at. The mission runs for a few seconds
/// first, so that people are on their way and doors have settled.
#[derive(Clone, Copy)]
struct Stop {
    name: &'static str,
    eye: V,
    look_at: V,
    /// Something to change before the picture is taken.
    setup: fn(&mut Game),
}

/// Is this one of the pictures that were asked for? `hands` means every name with that
/// in it, `hands-rest.` with a dot at the end only that one.
pub(super) fn fits(name: &str, wanted: &str) -> bool {
    match wanted.strip_suffix('.') {
        Some(whole) => name == whole,
        None => name.contains(wanted),
    }
}

/// Two guards on the forecourt. One noticed something, the other is in the light.
fn patrol_light(g: &mut Game) {
    let mut watch = (0..g.guards.len()).filter(|&i| g.guards[i].role == Role::Guard).collect::<Vec<_>>();
    watch.truncate(2);
    for (i, at) in watch.into_iter().zip([V(0., 0., -31.), V(0.9, 0., -27.5)]) {
        let b = &mut g.guards[i];
        b.b.p = at;
        b.face = Z;
        b.mind = Mind::Suspicious;
        b.since = 0.;
        b.focus = at + Z * 9. + Y;
        b.attention = 9.;
    }
}
/// Something to throw in the player's hand.
fn holding(g: &mut Game, kind: toss::Junk) {
    g.bits.iter().position(|b| b.kind == kind).map(|i| g.grasp(i));
}
/// Two rats in the middle of the station, one of them running.
fn rats_out(g: &mut Game) {
    for (i, r) in g.rats.iter_mut().take(2).enumerate() {
        r.at = 3.2 + 0.35 * i as f32;
        r.goal = r.at;
        r.wait = 99.;
        r.p = V(-32.2, UNDER, -16.4 - 0.35 * i as f32);
        r.turn = 0.6 + 2.4 * i as f32;
    }
}
/// The moment lightning strikes towards a compass direction.
fn strike(g: &mut Game, towards: V) {
    let far = |k: &i32| storm::Strike::number(*k).side().dot(towards);
    let k = (0..40).max_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
    // The tour lets half a second pass before it takes the picture.
    g.clock = storm::Strike::number(k).at + 0.012 - 0.5;
}
/// The Retriever on the trail, or going for the player.
fn retriever(g: &mut Game, at: V, face: V, mind: Mind) {
    let Some(h) = g.guards.iter_mut().find(|b| b.role == Role::Hunter) else { return };
    h.dormant = false;
    h.b.p = at;
    h.face = face;
    h.mind = mind;
    h.known = at + face * 9.;
    h.lost = 0.;
    // Something to follow, out of reach of its nose at first.
    g.trail.clear();
    for n in 0..12 {
        g.trail.push(hunter::Crumb { p: at + face * (n as f32 * 1.1), n: 1000 + n, gap: false });
    }
}
/// Guards close enough to see what shadows they throw.
fn shadow_play(g: &mut Game) {
    let watch = (0..g.guards.len()).filter(|&i| g.guards[i].role == Role::Guard).collect::<Vec<_>>();
    for (i, (at, face)) in watch.into_iter().zip([(V(-8.6, 0.3, -60.3), X), (V(-13.2, 0.3, -52.5), X), (V(-14.6, 0.3, -50.), Z)]) {
        let b = &mut g.guards[i];
        b.b.p = at;
        b.face = face;
        b.wait = 9.;
    }
}
/// Put guards at places, looking somewhere, and let them wait there.
fn on_marks(g: &mut Game, marks: &[(V, V)]) {
    let watch = (0..g.guards.len()).filter(|&i| g.guards[i].role == Role::Guard).collect::<Vec<_>>();
    for (i, &(at, face)) in watch.into_iter().zip(marks) {
        let b = &mut g.guards[i];
        b.b.p = at;
        b.face = face;
        b.wait = 9.;
    }
}
/// A crowd below the lamps of the lobby.
fn full_lobby(g: &mut Game) {
    let mut n = 0;
    for b in g.guards.iter_mut().filter(|b| matches!(b.look, crate::motion::Look::Civilian(_) | crate::motion::Look::Executive(_))).take(9) {
        let a = n as f32 * 2.4;
        b.b.p = V(-2.5 + a.cos() * (0.8 + 0.33 * n as f32), 0.33, -40.5 + a.sin() * (0.7 + 0.25 * n as f32));
        b.face = V(-a.cos(), 0., -a.sin());
        b.wait = 9.;
        n += 1;
    }
}
/// Voss on his evening walk in the garden.
fn voss_out(g: &mut Game) {
    let Some(b) = g.guards.iter_mut().find(|b| b.boss) else { return };
    b.b.p = V(-3.6, 20.03, -38.8);
    b.face = V(1., 0., 0.4).unit();
    b.wait = 9.;
}
/// The Protector standing free, or torn in the middle of a jump.
fn protector(g: &mut Game, at: V, face: V, fight: bool) {
    let Some(p) = g.guards.iter_mut().find(|b| b.role == Role::Protector) else { return };
    p.b.p = at;
    p.face = face;
    if fight {
        // The tour runs for half a second after this.
        p.mind = Mind::Combat;
        p.sees = true;
        p.lost = 0.;
        p.phase = 0.01;
    } else {
        p.freed = true;
        p.stun = 0.;
        p.mind = Mind::Cower;
    }
}
/// A row of people who stand still and look one way, to judge skin, hair and cloth.
/// `mid` is the middle of the row, `gap` the space between two of them.
fn lined_up(g: &mut Game, looks: &[Look], mid: V, face: V, gap: f32) {
    let side = V(face.2, 0., -face.0);
    let folk = (0..g.guards.len()).filter(|&i| stage::is_person(&g.guards[i])).collect::<Vec<_>>();
    for (n, (i, &look)) in folk.into_iter().zip(looks).enumerate() {
        let b = &mut g.guards[i];
        b.look = look;
        b.b.p = mid + side * ((n as f32 - (looks.len() as f32 - 1.) * 0.5) * gap);
        b.face = face;
        b.wait = 9.;
        b.mind = Mind::Routine;
        b.motion = crate::motion::Motion { time: 2.3 + n as f32, blend: 1., ..Default::default() };
    }
}
/// Two faces in the beam of a guard's flashlight, in a dark corridor.
fn by_torch(g: &mut Game) {
    lined_up(g, &[Look::Civilian(1), Look::Voss], V(-0.9, 0.3, -60.), X * -1., 0.5);
    g.guards.iter_mut().filter(|b| matches!(b.look, Look::Civilian(1) | Look::Voss)).for_each(|b| b.role = Role::Civilian);
    g.generator = false;
    let Some(b) = g.guards.iter_mut().find(|b| b.role == Role::Guard) else { return };
    b.b.p = V(-4.4, 0.3, -60.9);
    b.face = X;
    b.gloom = true;
    b.wait = 9.;
}
/// Two guards on the way upstairs, to look at their feet.
fn climbers(g: &mut Game) {
    let watch = (0..g.guards.len()).filter(|&i| g.guards[i].role == Role::Guard).collect::<Vec<_>>();
    for (i, z) in watch.into_iter().zip([-65.1, -66.7]) {
        let b = &mut g.guards[i];
        b.b.p = V(-16.4, 0.3, z);
        b.b.p.1 = level().nav.ground(V(-16.4, if z < -66. { 2.2 } else { 1.2 }, z)).unwrap_or(0.3);
        b.face = Z * -1.;
        b.mind = Mind::Suspicious;
        b.known = V(-16.2, 2.8, -69.);
        b.wait = 0.;
        b.alert = 0.6;
    }
}
/// A guard on his ordinary round in a dark corridor, light on.
fn night_round(g: &mut Game) {
    g.generator = false;
    let Some(b) = g.guards.iter_mut().find(|b| b.role == Role::Guard) else { return };
    b.b.p = V(-6., 0.3, -60.);
    b.face = X;
    b.wait = 9.;
    b.gloom = true;
}
/// Power is out on the office floor, and a guard looks for the reason.
fn dark_office(g: &mut Game) {
    g.power[Circuit::Offices as usize] = false;
    let Some(b) = g.guards.iter_mut().find(|b| b.role == Role::Guard) else { return };
    b.b.p = V(-7.5, 5., -45.);
    b.face = V(-0.75, 0., 0.66);
    b.mind = Mind::Suspicious;
    b.since = 0.;
    b.focus = V(-14., 6., -39.);
    b.attention = 9.;
}

/// All cameras near a place work for the player.
fn our_eyes(g: &mut Game, near: V) {
    for c in g.cams.iter_mut().filter(|c| (c.p - near).len() < 24.) {
        c.off = 99.;
        c.mine = 21.4;
    }
}
/// The lobby at night with everything a hijacked camera can report.
fn scanned_lobby(g: &mut Game) {
    our_eyes(g, V(0., 2., -46.));
    let watch = (0..g.guards.len()).filter(|&i| matches!(g.guards[i].role, Role::Guard | Role::Technician)).collect::<Vec<_>>();
    let places = [(-3.5, -41.5, Mind::Routine), (2.6, -40., Mind::Combat), (-0.6, -38.2, Mind::Suspicious), (5.2, -42., Mind::Routine), (-6., -39., Mind::Routine)];
    for (n, (i, (x, z, mind))) in watch.into_iter().zip(places).enumerate() {
        let b = &mut g.guards[i];
        b.b.p = V(x, 0.3, z);
        b.face = V((n as f32 * 1.9).sin(), 0., (n as f32 * 1.9).cos());
        b.mind = mind;
        b.since = 0.;
        b.lost = 0.;
        b.known = V(x, 0.3, z) + b.face * 4.;
        b.focus = b.known + Y;
        b.attention = 9.;
        b.wait = 9.;
        b.sleep = n == 3;
        if n == 4 {
            b.hp = 0;
        }
    }
}
/// Right behind the front wall of the lobby: somebody on patrol, somebody on the floor.
fn walled_in(g: &mut Game) {
    scanned_lobby(g);
    let near = (0..g.guards.len()).filter(|&i| (g.guards[i].b.p - V(-3.5, 0.3, -41.5)).len() < 1. || (g.guards[i].b.p - V(5.2, 0.3, -42.)).len() < 1.).collect::<Vec<_>>();
    for (i, x) in near.into_iter().zip([-10.4, -8.7]) {
        g.guards[i].b.p = V(x, 0.3, -36.4);
    }
}
/// Voss himself and a guard who is after the player, behind the same wall.
fn scanned_enemies(g: &mut Game) {
    scanned_lobby(g);
    let guard = (1..g.guards.len()).find(|&i| g.guards[i].mind == Mind::Combat);
    for (i, x) in [(Some(0), -10.4), (guard, -8.9)] {
        if let Some(b) = i.and_then(|i| g.guards.get_mut(i)) {
            b.b.p = V(x, 0.3, -36.4);
            b.face = V(0.5, 0., 0.86);
            b.stun = 9.;
        }
    }
}
/// A drone and a turret behind a wall.
fn scanned_machines(g: &mut Game) {
    our_eyes(g, V(0., 2., -46.));
    for (role, at) in [(Role::Drone, V(-10.4, 1.5, -36.4)), (Role::Turret, V(-8.9, 0.3, -36.4))] {
        if let Some(b) = g.guards.iter_mut().find(|b| b.role == role) {
            b.b.p = at;
            b.home = at;
            b.face = V(0.5, 0., 0.86);
            b.stun = 9.;
        }
    }
}
/// Looking through the camera above the lobby doors.
fn lobby_feed(g: &mut Game) {
    scanned_lobby(g);
    g.remote = (0..g.cams.len()).find(|&i| (g.cams[i].p - V(0., 2.75, -44.3)).len() < 1.);
}

/// The camera at a place, for the pictures of what glows.
fn cam_at(g: &Game, p: V) -> usize {
    (0..g.cams.len()).find(|&i| (g.cams[i].p - p).len() < 0.5).unwrap_or(0)
}
/// Above the desk of the lobby, in the approach, and above the front doors.
const CAM_LOBBY: V = V(0., 2.75, -44.3);
const CAM_DECK: V = V(-5., 5., 8.);

fn stops() -> Vec<Stop> {
    let stop = |name, eye, look_at| Stop { name, eye, look_at, setup: |_| {} };
    vec![
        // Things to climb (pipes.rs), one picture per place.
        stop("line-lethe", V(47.4, 21.7, -23.4), V(41., 21.6, -21.6)),
        stop("line-roof", V(6.6, 26.7, -37.6), V(9.4, 27.2, -31.)),
        stop("pipe-roof", V(-22.6, 23.5, -30.), V(-18., 24.6, -33.5)),
        stop("pipe-arm", V(17.5, 27.6, -35.0), V(21.5, 25.6, -36.1)),
        stop("pipe-scaffold-top", V(24.5, 24.6, -42.), V(20.6, 22.6, -40.)),
        stop("pipe-stack", V(-3.90, 1.6, 3.60), V(-6.50, 2.60, 2.70)),
        stop("pipe-express", V(14.10, 1.62, -1.40), V(15.00, 2.60, -4.00)),
        stop("pipe-west", V(-23.20, 1.6, 7.70), V(-20.60, 2.60, 8.60)),
        stop("pipe-tall", V(-16.10, 9.62, -14.90), V(-13.50, 10.60, -14.00)),
        stop("pipe-cargo", V(16.10, 1.62, 12.25), V(13.50, 2.20, 11.35)),
        stop("pipe-glass", V(-20.60, 1.62, -34.40), V(-18.00, 2.60, -33.50)),
        stop("pipe-east", V(20.75, 1.62, -65.10), V(18.15, 2.60, -66.00)),
        stop("pipe-scaffold", V(23.20, 1.62, -39.10), V(20.60, 2.60, -40.00)),
        stop("pipe-crane", V(18.90, 1.62, -37.00), V(21.50, 2.60, -36.10)),
        stop("pipe-gate", V(-27.40, 1.62, -50.50), V(-30.00, 1.93, -51.40)),
        stop("pipe-lethe", V(40.65, 4.82, -23.40), V(43.25, 5.80, -22.50)),
        stop("pipe-well", V(52.70, 1.62, -20.60), V(51.80, 2.60, -18.00)),
        stop("pipe-tank", V(60.50, 21.62, -34.60), V(61.40, 22.60, -37.20)),
        stop("pipe-stairs", V(-26.9, -2.4, 5.2), V(-25.5, -3.6, 0.5)),
        stop("pipe-carriage", V(-23.10, -5.58, -4.40), V(-22.20, -5.17, -7.00)),
        stop("pipe-girder", V(-29.40, -4.38, -15.90), V(-26.80, -4.34, -15.00)),
        stop("pipe-catwalk", V(-13.10, -4.38, -49.50), V(-15.70, -3.85, -50.40)),
        stop("pipe-switch", V(2.50, -4.38, -41.30), V(1.60, -4.34, -38.70)),
        stop("pipe-store", V(9.2, 1.92, -67.2), V(11.9, 1.9, -65.6)),
        stop("spawn", V(0., 1.6, 19.), V(0., 4., 0.)),
        // Cameras that could be hacked (glow.rs): aimed at, seen at the side, far away, too
        // little Flux, ours, dead, behind a wall. Then other things.
        stop("camglow-near", V(2.4, 1.92, -40.4), V(-0.6, 2.4, -44.3)),
        stop("camglow-aimed", V(2.4, 1.92, -40.4), CAM_LOBBY),
        stop("camglow-close", V(0.8, 2.3, -42.9), V(0.1, 2.8, -44.2)),
        stop("camglow-aside", V(2.4, 1.92, -40.4), V(-6.6, 1.8, -44.3)),
        stop("camglow-behind", V(1.2, 1.92, -46.6), V(-0.2, 2.6, -44.)),
        stop("camglow-far", V(-6., 1.92, -34.8), V(4., 2.2, -44.3)),
        stop("camglow-street", V(2., 1.62, 19.), V(-3., 4.6, 8.)),
        stop("camglow-front", V(-1., 1.62, -25.2), V(-3., 4.2, -33.6)),
        Stop { setup: |g| g.energy = 0., ..stop("camglow-poor", V(2.4, 1.92, -40.4), CAM_LOBBY) },
        Stop { setup: |g| our_eyes(g, CAM_LOBBY), ..stop("camglow-ours", V(2.4, 1.92, -40.4), CAM_LOBBY) },
        Stop { setup: |g| { let i = cam_at(g, CAM_LOBBY); g.cams[i].dead = true; }, ..stop("camglow-dead", V(2.4, 1.92, -40.4), CAM_LOBBY) },
        stop("camglow-aimed-low", V(2.4, 1.92, -40.4), CAM_LOBBY),
        stop("camglow-street-low", V(2., 1.62, 19.), CAM_DECK),
        Stop { setup: |g| our_eyes(g, CAM_LOBBY), ..stop("camglow-ours-low", V(2.4, 1.92, -40.4), V(-0.6, 2.4, -44.3)) },
        stop("camglow-door", V(-11.2, 1.92, -43.2), V(-12., 1.5, -46.)),
        stop("camglow-breaker", V(4., 11.62, -64.6), V(5.7, 11.3, -66.)),
        Stop { setup: |g| { scanned_machines(g); g.cams.iter_mut().for_each(|c| c.mine = 0.); }, ..stop("camglow-machines", V(-9.4, 1.6, -31.6), V(-9.6, 1.1, -36.)) },
        stop("player-camglow", V(2.4, 1.92, -40.4), CAM_LOBBY),
        // Test functions: the page in the menu, the way there, and the label.
        Stop { setup: |g| { g.menu = true; g.toggle_god(); g.change_pace(-1); }, ..stop("player-cheat-page", V(0., 1.6, 19.), V(0., 4., 0.)) },
        Stop { setup: |g| g.menu = true, ..stop("player-cheat-menu", V(0., 1.6, 19.), V(0., 4., 0.)) },
        Stop { setup: |g| { g.no_radio(); g.toggle_god(); g.toggle_fly(); g.toggle_unseen(); }, ..stop("player-cheat-label", V(3., 14., -20.), V(0., 9., -40.)) },
        // The same with weapons and HUD, exactly as the player sees it.
        stop("player-view", V(0., 1.6, 19.), V(0., 4., 0.)),
        // The card with the keys, a few seconds after the start.
        Stop { setup: |g| g.clock = 6., ..stop("player-keys", V(0., 1.6, 19.), V(0., 4., 0.)) },
        stop("player-lobby", V(3., 1.92, -37.), V(-4., 1.6, -50.)),
        // The airways, from below and from inside.
        stop("duct-lobby", V(1., 1.92, -36.), V(-6., 3.6, -42.5)),
        stop("duct-riser-lobby", V(-13.5, 1.92, -39.8), V(-17.2, 2.4, -44.)),
        stop("duct-riser-offices", V(-14.6, 6.62, -40.2), V(-17.2, 7.2, -44.)),
        stop("duct-riser-inside", V(-16.65, 1.92, -43.74), V(-17.6, 3.3, -43.74)),
        stop("duct-riser-garden", V(-14.0, 21.62, -40.4), V(-17.2, 22.2, -44.)),
        stop("duct-riser-deep", V(-14.4, -4.38, -41.), V(-17., -3., -44.)),
        stop("duct-riser-foot", V(-16.2, -4.38, -40.6), V(-17.05, -4., -43.6)),
        stop("duct-atrium", V(4.8, 1.92, -47.), V(-3.7, 5., -57.)),
        stop("duct-atrium-gallery", V(-1., 6.62, -60.6), V(-3.7, 7.2, -57.9)),
        stop("duct-tunnel-inside", V(-8.6, 4.33, -41.9), V(-1., 3.9, -41.9)),
        stop("duct-tunnel-lab", V(0.9, 14.03, -41.2), V(8., 13.4, -41.2)),
        stop("duct-grate-down", V(2., 4.33, -41.9), V(3.3, 1.5, -41.2)),
        stop("duct-tunnel-below", V(-1.2, 1.92, -38.6), V(-4.6, 3.5, -41.9)),
        stop("duct-hatch", V(-4.0, 9.03, -60.4), V(-3.6, 8.8, -57.)),
        stop("duct-balcony", V(-7.2, 11.62, -49.), V(-3.7, 12., -57.4)),
        stop("duct-lobby-low", V(-1.2, 1.92, -38.6), V(-4.6, 3.5, -41.9)),
        stop("duct-offices", V(3., 6.62, -36.2), V(-3., 8.4, -40.6)),
        stop("duct-lab", V(-2., 11.62, -36.4), V(4., 13.4, -41.5)),
        stop("duct-archive", V(4., 16.62, -36.), V(-3., 18.4, -40.)),
        stop("duct-top", V(-9., 4.33, -44.9), V(-3., 1.8, -39.)),
        stop("duct-cabinet", V(14., 1.92, -41.), V(17., 2., -44.6)),
        // What hijacked cameras show, with the HUD.
        Stop { setup: |g| our_eyes(g, V(0., 3., -40.)), ..stop("player-xray-street", V(-11., 1.6, -28.), V(-2., 1.8, -46.)) },
        Stop { setup: scanned_lobby, ..stop("player-xray-many", V(-12.5, 1.6, -31.5), V(0., 1.4, -41.)) },
        Stop { setup: scanned_lobby, ..stop("player-xray-close", V(-7.4, 1.6, -31.8), V(-5.4, 0.9, -39.)) },
        Stop { setup: scanned_lobby, ..stop("player-xray-far", V(4., 1.6, 6.), V(0., 1.6, -40.)) },
        Stop { setup: scanned_lobby, ..stop("player-xray-plain", V(-9., 1.9, -36.), V(1., 1., -41.)) },
        Stop { setup: scanned_lobby, ..stop("player-xray-many-low", V(-12.5, 1.6, -31.5), V(0., 1.4, -41.)) },
        Stop { setup: |g| our_eyes(g, V(11., -1., -55.)), ..stop("player-xray-under", V(4., -4.4, -60.), V(-1., -5., -44.)) },
        Stop { setup: |g| our_eyes(g, V(-17., 9., -46.)), ..stop("player-xray-ceiling", V(-10., 1.9, -47.), V(-12., 6.5, -51.)) },
        Stop { setup: |g| our_eyes(g, V(0., 3., -44.)), ..stop("xray-camera", V(2.2, 1.7, -40.6), V(0., 2.6, -44.)) },
        Stop { setup: scanned_machines, ..stop("player-xray-machines", V(-9.4, 1.6, -31.6), V(-9.6, 1.1, -36.)) },
        Stop { setup: scanned_enemies, ..stop("player-xray-enemies", V(-9.4, 1.6, -31.6), V(-9.6, 1.1, -36.)) },
        Stop { setup: walled_in, ..stop("player-xray-wall", V(-9.4, 1.6, -31.6), V(-9.6, 0.9, -36.)) },
        Stop { setup: lobby_feed, ..stop("player-xray-feed-hop", V(-9., 1.9, -30.), V(-0.1, 1.9, -46.4)) },
        Stop { setup: |g| { lobby_feed(g); g.cams.iter_mut().for_each(|c| c.mine = c.mine.min(1.6)); }, ..stop("player-xray-feed-end", V(0., 1.9, -36.), V(0.6, 1.1, -30.)) },
        Stop { setup: lobby_feed, ..stop("player-xray-feed", V(-9., 1.9, -36.), V(1., 1.7, -36.5)) },
        Stop { setup: lobby_feed, ..stop("player-xray-feed-low", V(-9., 1.9, -36.), V(1., 1.7, -36.5)) },
        stop("forecourt", V(0., 1.6, -23.5), V(0., 7., -34.)),
        stop("facade", V(-12., 1.6, -24.6), V(4., 12., -36.)),
        stop("alley", V(-24., 1.6, 20.), V(-25., 1.4, -10.)),
        stop("alley-north", V(-24., 1.6, -36.), V(-24., 2., -70.)),
        // Flashlights: seen from the side, from the front, and searching a dark office.
        // The two corners nobody used.
        stop("camp-east", V(21.2, 1.7, -57.), V(27., 1., -69.)),
        stop("camp-near", V(23.2, 1.62, -64.), V(26.6, 1.1, -68.6)),
        stop("camp-north", V(20.6, 1.7, -70.4), V(28., 1., -62.)),
        stop("camp-west", V(-23.2, 1.7, -64.8), V(-27.4, 0.7, -69.)),
        stop("camp-under", V(-31.6, -4.4, -23.6), V(-34., -5.2, -26.8)),
        stop("camp-home", V(25.7, 1.6, -69.2), V(29.4, 0.6, -70.6)),
        stop("wall-ground", V(-3., 1.9, -60.), V(-12., 1.2, -60.6)),
        stop("wall-office", V(-3., 6.6, -60.), V(-12., 6., -60.6)),
        stop("wall-labs", V(-3., 11.6, -60.), V(-12., 11., -60.6)),
        stop("wall-archive", V(-3., 16.6, -60.), V(-12., 16., -60.6)),
        stop("wall-meeting", V(10.2, 6.6, -47.), V(17., 5.9, -56.)),
        stop("wall-lethe", V(50., 6.6, -32.), V(58., 5.9, -33.)),
        stop("wall-flat", V(55.8, 6.7, -8.), V(52., 5.8, -15.)),
        stop("wall-close", V(-7., 11.4, -60.4), V(-7.8, 11.0, -61.9)),
        stop("wall-cells", V(-12.6, 11.6, -48.), V(-17., 11., -56.)),
        Stop { setup: |g| pushed(g, 0.06), ..stop("wave-early", V(-23.6, 1.62, -30.6), V(-25.4, 1.2, -42.4)) },
        Stop { setup: |g| pushed(g, 0.16), ..stop("wave-mid", V(-23.6, 1.62, -30.6), V(-25.4, 1.2, -42.4)) },
        Stop { setup: |g| pushed(g, 0.16), ..stop("wave-side", V(-19.6, 1.62, -36.6), V(-25.4, 1.2, -36.)) },
        Stop { setup: |g| pulsed(g, 0.05), ..stop("emp-early", V(-23.6, 1.62, -30.6), V(-25.4, 1.2, -42.4)) },
        Stop { setup: |g| pulsed(g, 0.22), ..stop("emp-mid", V(-23.6, 1.62, -30.6), V(-25.4, 1.2, -42.4)) },
        Stop { setup: |g| burst(g, 0.06), ..stop("boom-early", V(-23.6, 1.62, -30.6), V(-25.4, 1.2, -42.4)) },
        Stop { setup: |g| burst(g, 0.2), ..stop("boom-mid", V(-23.6, 1.62, -30.6), V(-25.4, 1.2, -42.4)) },
        Stop { setup: |g| burst(g, 0.7), ..stop("boom-late", V(-23.6, 1.62, -30.6), V(-25.4, 1.2, -42.4)) },
        // The loads on cables: at rest, swinging, and in pieces.
        stop("load-cargo", V(0.6, 1.62, 11.4), V(-3.2, 4.0, 2.5)),
        stop("load-cargo-near", V(-1.0, 4.6, 5.0), V(-3.4, 4.2, 2.5)),
        stop("load-cargo-top", V(-1.6, 13.62, 0.2), V(-3.4, 12.2, 2.5)),
        Stop { setup: |g| swung(g, 0, V(2.6, 0., 0.9)), ..stop("load-cargo-swing", V(0.6, 1.62, 11.4), V(-3.2, 4.2, 2.5)) },
        Stop { setup: |g| dropped(g, 0), ..stop("load-cargo-wreck", V(-0.6, 1.62, 5.0), V(-3.5, 0.2, 2.4)) },
        stop("load-scrap", V(-4.0, -4.38, -38.9), V(-6.8, -2.6, -41.6)),
        stop("load-scrap-beam", V(-5.0, -1.9, -44.8), V(-6.6, -2.2, -41.4)),
        Stop { setup: |g| dropped(g, 1), ..stop("load-scrap-wreck", V(-4.2, -4.38, -39.4), V(-6.7, -5.6, -41.5)) },
        stop("load-lamp", V(-1.6, 21.62, -35.4), V(1.4, 22.3, -39.)),
        stop("load-lamp-beam", V(0., 24.0, -40.2), V(1.5, 23.0, -38.9)),
        stop("load-lamp-room", V(-9.0, 21.62, -35.2), V(3., 21.6, -41.)),
        Stop { setup: |g| dropped(g, 2), ..stop("load-lamp-wreck", V(-0.6, 21.62, -36.8), V(1.5, 20.1, -39.1)) },
        stop("load-vials", V(7.2, 11.62, -48.8), V(4., 12., -48.)),
        stop("load-vials-near", V(5.4, 13.0, -46.4), V(4., 12.0, -48.)),
        stop("load-vials-below", V(-2.6, 1.92, -45.2), V(3.4, 10., -48.6)),
        stop("load-vials-top", V(6.6, 16.62, -44.6), V(4., 12.6, -48.2)),
        Stop { setup: |g| dropped(g, 3), ..stop("load-vials-wreck", V(1.0, 1.92, -45.6), V(4.1, 0.4, -48.1)) },
        Stop { setup: |g| falling(g, 3), ..stop("load-vials-dust", V(0.0, 1.92, -44.9), V(4.1, 0.9, -48.1)) },
        Stop { setup: |g| ablaze(g, V(-15.4, 0.3, -40.5), 4.), ..stop("fire-lobby", V(-10.4, 1.92, -38.0), V(-15.2, 0.7, -40.4)) },
        Stop { setup: |g| ablaze(g, V(-7., 25., -47.), 5.5), ..stop("fire-pent", V(-2.4, 26.62, -46.0), V(-7.4, 25.6, -47.4)) },
        Stop { setup: |g| ablaze(g, V(55., 10., -34.), 8.), ..stop("fire-lethe", V(53.6, 11.62, -29.4), V(55., 10.6, -34.)) },
        Stop { setup: |g| ablaze(g, V(-7., 25., -47.), 14.), ..stop("rain-pent", V(-2.4, 26.62, -46.0), V(-7.4, 25.6, -47.4)) },
        Stop { setup: |g| ablaze(g, V(-14., 5., -40.), 11.), ..stop("rain-office", V(-8.0, 6.62, -37.4), V(-14., 5.4, -41.)) },
        Stop { setup: |g| ablaze(g, V(-7., 25., -47.), 60.), ..stop("burnt-pent", V(-2.4, 26.62, -46.0), V(-7.4, 25.6, -47.4)) },
        Stop { setup: |g| powdered(g, 1.0), ..stop("powder", V(-4.6, 6.62, -57.9), V(-1.3, 6., -61.4)) },
        stop("nozzles", V(-9.5, 6.62, -41.4), V(-12., 8.9, -39.2)),
        Stop { setup: |g| ablaze(g, V(-15.4, 0.3, -40.5), 60.), ..stop("burnt-lobby", V(-10.4, 1.92, -38.0), V(-15.2, 0.7, -40.4)) },
        stop("pipes", V(-13.4, -4.38, -57.4), V(-16., -3.4, -63.)),
        Stop { setup: |g| { holding(g, toss::Junk::Bottle); g.light_up(); g.third = true; g.msg.clear(); }, ..stop("toss-lit-third", V(-24., 1.62, -20.), V(-22., 1.4, -34.)) },
        Stop { setup: startled, ..stop("car-alley", V(-23.6, 1.62, -35.6), V(-28.4, 0.8, -42.4)) },
        Stop { setup: startled, ..stop("car-close", V(-25.4, 1.5, -46.4), V(-28.4, 0.7, -42.6)) },
        Stop { setup: startled, ..stop("car-market", V(22.8, 1.62, -55.2), V(28.4, 0.8, -61.6)) },
        stop("moon-edge", V(-20., 7., -36.), V(-26., 1., -43.)),
        stop("car-quiet", V(-25.6, 1.62, -38.2), V(-28.4, 0.7, -42.6)),
        Stop { setup: invited, ..stop("guest-card", V(-4.5, 0.75, -23.0), V(-4.65, 0.05, -24.2)) },
        Stop { setup: invited, ..stop("guest-door", V(-2.2, 1.62, -29.), V(-2.6, 1.4, -32.6)) },
        Stop { setup: invited, ..stop("guest-desk", V(0.6, 1.92, -41.2), V(0., 1.4, -44.7)) },
        Stop { setup: invited, ..stop("guest-doctor", V(14.4, 11.62, -52.8), V(12.2, 11.3, -51.)) },
        Stop { setup: invited, ..stop("guest-astray", V(-13., 1.92, -52.4), V(-15.4, 1.5, -52.)) },
        stop("new-radio", V(27.2, 1.55, 16.2), V(28.8, 0.95, 16.2)),
        stop("new-tea", V(27.2, 1.55, 4.0), V(28.8, 0.95, 4.0)),
        stop("new-curio", V(25., 1.55, -2.0), V(23.4, 0.95, -2.0)),
        stop("new-books", V(25., 1.55, -13.9), V(23.4, 0.95, -13.9)),
        stop("new-guards", V(-14.6, 1.9, -50.6), V(-15.6, 1.4, -47.)),
        stop("new-bar", V(14.2, 21.6, -52.2), V(16.2, 20.9, -51.2)),
        stop("new-null", V(-8.8, 11.7, -64.), V(-7., 10.8, -69.)),
        stop("new-family", V(55.8, 6.7, -11.4), V(52.4, 5.5, -14.4)),
        stop("new-roof", V(57.2, 21.7, -9.2), V(54., 20.4, -12.4)),
        stop("new-scaffold", V(25., 1.6, -41.), V(20.4, 0.9, -46.8)),
        stop("new-generator", V(8., -4.4, -45.5), V(10.8, -5.4, -42.4)),
        stop("new-panic", V(-7.2, 26.8, -60.2), V(-9.6, 25.9, -63.)),
        stop("camp-roof", V(21., 4.2, -63.), V(27., 1.6, -69.)),
        stop("camp-fire", V(27.2, 1.5, -65.6), V(25.4, 0.9, -67.2)),
        Stop { setup: patrol_light, ..stop("torch-side", V(-6.5, 1.6, -29.), V(1., 1.2, -30.)) },
        Stop { setup: patrol_light, ..stop("torch-front", V(0.5, 1.3, -23.5), V(0., 1.4, -31.)) },
        Stop { setup: night_round, ..stop("torch-round", V(-9.5, 1.7, -61.4), V(0., 1.0, -59.6)) },
        Stop { setup: dark_office, ..stop("torch-office", V(-3., 6.6, -43.), V(-12., 6., -41.)) },
        // People from close by, in the light of different places.
        Stop { setup: |g| lined_up(g, &[Look::Voss, Look::Civilian(1), Look::Executive(0)], V(0., 0.3, -39.), Z, 0.42), ..stop("people-face-lobby", V(0., 1.92, -37.9), V(0., 1.86, -39.)) },
        Stop { setup: |g| lined_up(g, &[Look::Executive(1), Look::Scientist(0), Look::Worker(0)], V(12.6, 20., -52.), V(-1., 0., 0.4).unit(), 0.42), ..stop("people-face-bar", V(11.58, 21.62, -51.6), V(12.6, 21.56, -52.)) },
        Stop { setup: |g| lined_up(g, &[Look::Civilian(0), Look::Civilian(2), Look::Subject(0)], V(26., 0., 6.), Z, 0.42), ..stop("people-face-street", V(26., 1.62, 7.1), V(26., 1.56, 6.)) },
        Stop { setup: |g| lined_up(g, &[Look::Scientist(1), Look::Civilian(4), Look::Voss], V(26., 0., 6.), Z * -1., 0.42), ..stop("people-face-behind", V(26., 1.62, 7.1), V(26., 1.56, 6.)) },
        Stop { setup: by_torch, ..stop("people-face-torch", V(-1.75, 1.92, -59.2), V(-0.9, 1.78, -60.)) },
        // Nobody may glow where there is no light: hiding depends on it.
        Stop { setup: |g| { lined_up(g, &[Look::Civilian(1), Look::Executive(0), Look::Warden], V(-7.5, 5., -45.), Z, 0.7); g.power[Circuit::Offices as usize] = false; }, ..stop("people-dark-office", V(-7.3, 6.62, -42.6), V(-7.5, 6.3, -45.)) },
        // Eyes closed: in the middle of a blink, and on the floor for good.
        Stop { setup: |g| { lined_up(g, &[Look::Civilian(1)], V(5.2, 0.3, -38.4), X * -1., 0.); let (i, b) = g.guards.iter_mut().enumerate().find(|(_, b)| b.look == Look::Civilian(1) && b.b.p.0 > 5.1).unwrap(); b.motion.time = actor::a_blink(6 + (i + 1) * 7); }, ..stop("people-near-blink", V(4.6, 1.84, -38.26), V(5.2, 1.79, -38.4)) },
        Stop { setup: |g| { lined_up(g, &[Look::Scientist(0)], V(-0.9, 0.3, -60.), X, 0.); let b = g.guards.iter_mut().find(|b| b.look == Look::Scientist(0) && b.b.p.2 == -60.).unwrap(); b.motion.act = Act::Fall; b.motion.time = 4.; b.motion.blend = 1.; }, ..stop("people-near-fallen", V(-1.9, 1.35, -59.3), V(-2.5, 0.4, -60.)) },
        // So close that eyes, pores and single strands count.
        Stop { setup: |g| lined_up(g, &[Look::Voss], V(5.2, 0.3, -38.4), X * -1., 0.), ..stop("people-near-voss", V(4.6, 1.95, -38.26), V(5.2, 1.9, -38.4)) },
        Stop { setup: |g| lined_up(g, &[Look::Civilian(1)], V(5.2, 0.3, -38.4), X * -1., 0.), ..stop("people-near-woman", V(4.6, 1.84, -38.26), V(5.2, 1.79, -38.4)) },
        Stop { setup: |g| lined_up(g, &[Look::Civilian(0)], V(26., 0., 6.), Z, 0.), ..stop("people-near-street", V(26.12, 1.62, 6.62), V(26., 1.6, 6.)) },
        Stop { setup: |g| lined_up(g, &[Look::Executive(1)], V(12.6, 20., -52.), V(-1., 0., 0.4).unit(), 0.), ..stop("people-near-bar", V(12.05, 21.58, -51.7), V(12.6, 21.56, -52.)) },
        Stop { setup: |g| lined_up(g, &[Look::Scientist(1)], V(26., 0., 6.), Z * -1., 0.), ..stop("people-near-hair", V(26.12, 1.62, 6.72), V(26., 1.55, 6.)) },
        Stop { setup: |g| lined_up(g, &[Look::Guard], V(5.2, 0.3, -38.4), X * -1., 0.), ..stop("people-near-guard", V(4.2, 1.9, -38.1), V(5.2, 1.75, -38.4)) },
        Stop { setup: |g| lined_up(g, &[Look::Civilian(0), Look::Voss, Look::Scientist(1), Look::Worker(0), Look::Executive(1), Look::Civilian(2)], V(0., 0.3, -40.4), Z, 0.72), ..stop("people-group-lobby", V(0.3, 1.9, -36.9), V(0., 1.22, -40.4)) },
        Stop { setup: |g| lined_up(g, &[Look::Guard, Look::Enforcer, Look::Marksman, Look::Warden, Look::Hunter, Look::Protector], V(0., 0.3, -40.4), Z, 0.8), ..stop("people-group-guards", V(0.3, 1.9, -36.9), V(0., 1.22, -40.4)) },
        Stop { setup: |g| lined_up(g, &[Look::Guard, Look::Warden, Look::Enforcer], V(0., 0.3, -39.), Z, 0.6), ..stop("people-face-guards", V(0., 1.95, -37.6), V(0., 1.75, -39.)) },
        Stop { setup: |g| lined_up(g, &[Look::Civilian(0), Look::Civilian(1), Look::Civilian(2), Look::Guard, Look::Civilian(3)], V(26., 0., 5.), Z, 0.72), ..stop("people-group-street", V(26.2, 1.6, 8.2), V(26., 1.0, 5.)) },
        Stop { setup: |g| lined_up(g, &[Look::Voss, Look::Civilian(1), Look::Executive(0)], V(0., 0.3, -39.), Z, 0.42), ..stop("people-face-low", V(0., 1.92, -37.9), V(0., 1.86, -39.)) },
        stop("fan", V(-1.2, 1.6, 10.2), V(-3., 1.2, 7.)),
        stop("stack", V(0., 5.6, 11.4), V(-10., 6.2, 3.)),
        stop("stack-side", V(-24., 1.6, 6.), V(-18., 5., -3.)),
        stop("gate-west", V(-22.5, 1.6, -47.), V(-30., 1.9, -50.)),
        stop("gate-south", V(1., 1.6, 16.), V(2., 2.4, 24.)),
        stop("bridge-top", V(-25., 14.72, -46.), V(-46., 8., -30.)),
        stop("rim-west", V(-29.4, 1.6, -8.), V(-52., -14., -34.)),
        stop("rim-east", V(30.4, 1.6, 2.), V(50., 2., -30.)),
        stop("rim-south", V(-12., 1.6, 23.), V(2., 5., 45.)),
        stop("rim-north", V(27., 1.6, -71.), V(20., -8., -92.)),
        stop("street-up", V(-24., 1.6, -30.), V(-50., 22., -10.)),
        // Surfaces from close up: pores, chipped edges, puddles, rooms behind far windows.
        stop("surf-parapet", V(-17.2, 26.6, -50.), V(-18.6, 25.6, -47.)),
        stop("surf-panel", V(-5.4, 6.4, -42.), V(-7.0, 5.9, -43.2)),
        stop("surf-plaster", V(-7., 11.4, -61.2), V(-7.6, 11.2, -61.95)),
        stop("surf-puddle", V(8., 21.6, -30.), V(0., 20.2, -33.)),
        stop("surf-windows", V(-29.6, 5.6, -20.), V(-50., 12., -22.)),
        stop("roof-west", V(-17.2, 26.6, -52.), V(-50., 10., -40.)),
        stop("roof-east", V(17.2, 26.6, -52.), V(50., 12., -30.)),
        stop("market", V(26., 1.6, 20.), V(26., 1.6, -10.)),
        stop("scaffold", V(26., 1.6, -30.), V(18., 9., -44.)),
        stop("stairhead", V(-26.5, 1.7, 14.), V(-26.5, -2., 0.)),
        stop("lethe-market", V(27., 1.6, -14.), V(44., 9., -26.)),
        stop("lethe-bridge", V(31.8, 1.6, -25.), V(48., 2.4, -25.)),
        stop("lethe-rent", V(48.2, 1.7, -33.2), V(45.2, 1.1, -29.)),
        stop("lethe-stove", V(48., 1.7, -18.9), V(44.6, 1., -20.6)),
        stop("lethe-repo", V(52.2, 11.7, -34.4), V(56., 10.8, -41.)),
        stop("lethe-cleaner", V(48.2, 6.7, -27.4), V(45., 5.9, -22.6)),
        stop("sit-market", V(23.6, 1.6, -3.4), V(21.6, 0.7, -5.2)),
        stop("sit-cafe", V(13.4, 1.8, -51.4), V(12.6, 0.8, -49.)),
        stop("sit-desk", V(12.4, 6.6, -42.4), V(9.4, 5.9, -43.6)),
        // Bottles and cans: on a stall, on the bar, in the alley, close up, and in the hand.
        stop("toss-stall", V(26.9, 1.75, 5.2), V(28.6, 1., 4.2)),
        stop("neon-stalls", V(26., 1.65, 12.6), V(25.6, 2.2, -4.)),
        stop("neon-tea", V(26.2, 1.65, 6.6), V(28.2, 2.4, 3.6)),
        stop("neon-front", V(-3., 1.65, -24.6), V(1., 5.2, -34.)),
        stop("neon-kairos", V(3., 1.65, 23.), V(16., 8.6, 9.)),
        stop("neon-market-gate", V(24.6, 1.65, -23.2), V(31., 3.4, -25.2)),
        stop("neon-rent", V(57.6, 6.62, -20.5), V(48.8, 5.6, -21.7)),
        stop("neon-noodles", V(53.4, 1.65, -21.), V(48.8, 2.7, -18.6)),
        stop("mirror-voss", V(-4.6, 26.6, -60.6), V(-4.9, 26.6, -58.5)),
        stop("mirror-close", V(-4.9, 26.625, -59.6), V(-4.9, 26.65, -58.5)),
        stop("mirror-wash", V(4.2, 1.925, -66.5), V(5.9, 1.75, -65.9)),
        stop("mirror-room", V(-2.6, 1.925, -63.4), V(5.9, 1.6, -66.2)),
        stop("mirror-broken", V(61.0, 1.64, -23.4), V(61.3, 1.55, -22.1)),
        stop("mirror-elias", V(46.6, 16.6, -17.6), V(44.4, 16.7, -17.2)),
        stop("mirror-empty", V(54.8, 11.6, -38.6), V(57.1, 11.7, -37.6)),
        stop("steam-spawn", V(0., 1.6, 17.), V(1.5, 1.7, 6.)),
        stop("steam-market", V(26., 1.6, 7.), V(26., 1.5, -10.)),
        stop("steam-alley", V(-24., 1.6, -22.), V(-23., 1.7, -36.)),
        stop("steam-valve", V(-25.2, -4.5, -30.9), V(-27.7, -4.9, -32.3)),
        Stop { setup: |g| g.steam[0] = steam::BLOW + steam::REFILL - 2.5, ..stop("steam-burst", V(-26., -4.4, -38.6), V(-26., -4.7, -32.)) },
        Stop { setup: |g| g.steam[1] = steam::BLOW + steam::REFILL - 2.5, ..stop("steam-hall", V(-12.6, -4.4, -40.), V(-16., -4.8, -47.6)) },
        stop("stall-radio", V(27., 1.7, 14.6), V(28.7, 0.95, 16.2)),
        stop("stall-curio", V(25.2, 1.7, -3.2), V(23.5, 0.95, -1.8)),
        stop("stall-books", V(25.2, 1.7, -12.6), V(23.5, 0.95, -14.1)),
        stop("stall-under", V(-34.4, -4.3, -18.1), V(-34., -4.95, -20.)),
        stop("toss-bar", V(14.6, 21.5, -51.6), V(16., 21.1, -52.8)),
        stop("toss-alley", V(-27.4, 1.3, -15.6), V(-28.5, 0., -14.2)),
        stop("sit-desk-side", V(16.4, 6.4, -36.6), V(14.4, 5.8, -38.)),
        stop("sit-board", V(-13.6, 21.7, -46.8), V(-13.6, 20.7, -50.)),
        stop("sit-bar", V(12.8, 21.6, -52.), V(15., 20.8, -54.)),
        stop("sit-chair", V(47.6, 1.6, -31.9), V(45.3, 0.8, -30.3)),
        stop("sit-noodles", V(51.6, 1.6, -19.), V(49.2, 0.9, -17.7)),
        stop("sit-den", V(60.4, 11.6, -20.4), V(62.8, 10.7, -18.3)),
        stop("lethe-gate", V(42., 1.6, -24.4), V(54., 3.2, -25.)),
        stop("lethe-well", V(51.5, 1.6, -19.), V(56., 9., -30.)),
        stop("lethe-shaft", V(54., 1.6, -23.), V(54.2, 20., -24.5)),
        stop("lethe-gallery", V(49.6, 6.6, -17.2), V(56., 5.4, -30.)),
        stop("lethe-down", V(49.8, 16.6, -27.), V(55., 0., -23.)),
        stop("lethe-noodles", V(46.9, 1.7, -21.3), V(46.8, 1.2, -17.)),
        stop("lethe-laundry", V(59.6, 1.7, -24.), V(63.4, 0.8, -28.6)),
        stop("lethe-mara", V(59.8, 6.7, -29.), V(63., 5.9, -32.8)),
        stop("lethe-family", V(55.6, 6.7, -15.8), V(55.4, 5.9, -7.)),
        stop("lethe-painter", V(48.2, 11.7, -28.6), V(45., 10.9, -33.)),
        stop("lethe-den", V(59.8, 11.7, -17.2), V(63.2, 10.8, -21.4)),
        stop("lethe-home", V(48.2, 16.7, -17.8), V(44.9, 15.8, -22.4)),
        stop("lethe-chess", V(48.1, 16.6, -20.4), V(46.2, 15.7, -17.2)),
        stop("lethe-pigeons", V(59.8, 16.7, -23.6), V(63.2, 15.8, -28.4)),
        stop("lethe-roof", V(58.4, 22.2, -7.6), V(47., 22.4, -30.)),
        stop("lethe-sign", V(24., 6., -20.), V(44., 22., -25.)),
        stop("lethe-jib", V(43.6, 27.7, -36.1), V(20., 24.5, -37.)),
        stop("lethe-crane", V(22.4, 27.7, -36.1), V(48., 25., -34.)),
        stop("lethe-under", V(28., 18., -34.), V(33., 26., -36.1)),
        stop("lethe-hoist", V(22., 1.6, -33.5), V(27., 14., -38.)),
        stop("relief-brick", V(-25.6, -4.4, 8.), V(-25., -4.9, 4.)),
        stop("relief-tiles", V(-20.2, -4.4, -12.), V(-19.2, -4.9, -16.)),
        stop("relief-floor", V(-27., -4.6, -14.), V(-24., -6., -17.)),
        stop("station", V(-34., -4.4, -1.5), V(-27., -4.8, -26.)),
        stop("platform", V(-28., -4.4, -27.), V(-22., -5., -8.)),
        stop("maintenance", V(-26., -4.4, -31.), V(-26., -4.6, -44.)),
        stop("generators", V(-16., -4.4, -37.5), V(2., -5., -50.)),
        stop("sump", V(2., -4.4, -52.), V(9., -6.2, -40.)),
        stop("lobby", V(0., 1.9, -35.2), V(0., 1.9, -50.)),
        stop("lobby-west", V(8., 1.9, -36.), V(-14., 1.4, -45.)),
        stop("atrium", V(0., 1.9, -57.), V(0., 14., -51.)),
        stop("security", V(-10., 1.9, -47.), V(-17., 1.3, -54.)),
        stop("cafe", V(9.7, 1.9, -54.6), V(15., 1.2, -51.)),
        Stop { setup: |g| strike(g, Z * -1.), ..stop("storm-street", V(4., 1.7, 14.), V(0., 9., -20.)) },
        Stop { setup: |g| strike(g, V(0.1, 0., -1.)), ..stop("storm-sky", V(4., 1.7, 14.), V(2., 24., -20.)) },
        Stop { setup: |g| strike(g, V(-0.6, 0., 0.8)), ..stop("storm-ledge", V(-23., 13., -28.), V(-60., 24., 30.)) },
        Stop { setup: |g| strike(g, X), ..stop("storm-labs", V(12., 11.8, -40.), V(28., 11.2, -46.)) },
        Stop {
            setup: |g| {
                retriever(g, V(-3.6, 10., -60.), X, Mind::Suspicious);
                for b in g.guards.iter_mut() {
                    b.marked = 60.;
                }
                g.foam.push((V(-0.8, 10., -59.7), 40.));
                g.pings.push((V(-0.9, 10.05, -58.4), 21.));
                g.round = GLUE;
                g.picked = 9.;
            },
            ..stop("player-rounds", V(2.6, 11.62, -59.6), V(-2.6, 10.6, -59.9))
        },
        stop("kennel", V(-10.3, 11.6, -54.1), V(-10.9, 11.3, -57.4)),
        Stop {
            setup: |g| retriever(g, V(-3., 10., -60.), X, Mind::Investigate),
            ..stop("hunter-trail", V(1.2, 11.2, -59.0), V(-1.0, 10.8, -60.))
        },
        Stop {
            setup: |g| retriever(g, V(-3., 10., -60.), X, Mind::Combat),
            ..stop("hunter-charge", V(3.2, 11.3, -59.2), V(0., 11., -60.))
        },
        Stop { setup: shadow_play, ..stop("shadow-hall", V(-12.5, 2.2, -60.9), V(-7., 0.6, -59.9)) },
        Stop { setup: shadow_play, ..stop("shadow-room", V(-10., 1.9, -47.), V(-15., 0.9, -53.)) },
        Stop { setup: |g| on_marks(g, &[(V(-8.6, 0.3, -60.2), X)]), ..stop("shadow-walk-0", V(-9.6, 1.7, -58.5), V(-6., 0.7, -61.2)) },
        Stop { setup: |g| on_marks(g, &[(V(-7.4, 0.3, -60.2), X)]), ..stop("shadow-walk-1", V(-9.6, 1.7, -58.5), V(-6., 0.7, -61.2)) },
        Stop { setup: |g| on_marks(g, &[(V(-6.2, 0.3, -60.2), X)]), ..stop("shadow-walk-2", V(-9.6, 1.7, -58.5), V(-6., 0.7, -61.2)) },
        Stop { setup: |g| on_marks(g, &[(V(-5.0, 0.3, -60.2), X)]), ..stop("shadow-walk-3", V(-9.6, 1.7, -58.5), V(-6., 0.7, -61.2)) },
        Stop { setup: |g| on_marks(g, &[(V(-3.8, 0.3, -60.2), X)]), ..stop("shadow-walk-4", V(-9.6, 1.7, -58.5), V(-6., 0.7, -61.2)) },
        Stop { setup: |g| on_marks(g, &[(V(-13.5, 0.3, -52.6), Z)]), ..stop("shadow-coming", V(-12.9, 1.3, -47.4), V(-13.5, 0.8, -53.)) },
        Stop { setup: |g| on_marks(g, &[(V(-9., 0.3, -61.2), X), (V(-3.2, 0.3, -61.3), X)]), ..stop("shadow-wall", V(-9.2, 1.7, -58.7), V(-6., 1., -61.9)) },
        stop("shadow-self", V(0., 1.92, -60.5), V(0.1, 1.2, -61.9)),
        stop("shadow-self-side", V(-4.6, 1.92, -58.6), V(-2.6, 0.3, -58.9)),
        stop("shadow-self-floor", V(-13.4, 1.92, -45.6), V(-13., 0.3, -47.6)),
        Stop { setup: |g| g.third = true, ..stop("shadow-third", V(-8., 1.92, -60.8), V(-4., 1.3, -61.)) },
        Stop { setup: full_lobby, ..stop("shadow-crowd", V(2.6, 2.3, -36.2), V(-2.6, 0.5, -40.8)) },
        Stop { setup: voss_out, ..stop("shadow-voss", V(-1.2, 21.7, -35.3), V(-3.4, 20.6, -39.2)) },
        Stop { setup: voss_out, ..stop("shadow-voss-low", V(-1.2, 21.7, -35.3), V(-3.4, 20.6, -39.2)) },
        Stop { setup: shadow_play, ..stop("shadow-hall-low", V(-12.5, 2.2, -60.9), V(-7., 0.6, -59.9)) },
        stop("corridor", V(-16.5, 1.9, -60.), V(14., 1.7, -60.)),
        stop("stairs", V(-15., 1.9, -62.8), V(-15., 4., -70.)),
        Stop { setup: |g| protector(g, V(-2., 25., -48.), V(0.35, 0., 1.).unit(), false), ..stop("protector-front", V(-1.55, 26.6, -46.9), V(-2., 26.35, -48.)) },
        Stop { setup: |g| protector(g, V(-2., 25., -48.), V(0.35, 0., -1.).unit(), false), ..stop("protector-back", V(-1.3, 26.6, -46.7), V(-2., 26.25, -48.)) },
        Stop { setup: |g| protector(g, V(-2., 25., -48.), V(0.35, 0., 1.).unit(), true), ..stop("protector-jump", V(-1.1, 26.4, -45.3), V(-2., 26.0, -48.)) },
        Stop { setup: climbers, ..stop("stairs-feet", V(-15.25, 2.7, -67.0), V(-16.6, 1.5, -65.6)) },
        Stop { setup: climbers, ..stop("stairs-feet-low", V(-15.25, 1.1, -64.3), V(-16.6, 1.4, -66.0)) },
        stop("stairs-up", V(-13.6, 9.4, -69.), V(-15.4, 8.6, -62.)),
        stop("stairs-half", V(-12.8, 4.3, -67.4), V(-15.4, 3.7, -69.8)),
        stop("stairs-number", V(-14.4, 6.6, -63.2), V(-17.8, 6.9, -63.)),
        stop("offices", V(-17., 6.6, -35.), V(-4., 5.6, -45.)),
        stop("records", V(-10., 6.6, -47.), V(-17., 5.8, -55.)),
        stop("meeting", V(9.8, 6.6, -47.), V(15., 5.6, -55.)),
        stop("gallery", V(-7.5, 6.6, -47.), V(3., 6., -56.)),
        stop("labs", V(-16., 11.6, -35.), V(0., 10.8, -42.)),
        stop("cells", V(-10.5, 11.6, -47.), V(-12., 11.2, -56.)),
        stop("consent", V(10., 11.6, -47.), V(16., 10.8, -56.)),
        stop("project-null", V(-5., 11.6, -62.8), V(-9.5, 10.8, -69.)),
        stop("archive", V(0., 16.6, -35.2), V(-12., 16., -44.)),
        stop("network", V(-10., 16.6, -47.), V(-17., 15.8, -54.)),
        stop("core", V(10.5, 16.6, -56.5), V(15.6, 16.6, -52.)),
        stop("garden", V(-3., 21.6, -35.), V(-14., 21., -43.)),
        stop("garden-east", V(3., 21.6, -45.), V(14., 21., -37.)),
        stop("boardroom", V(-10., 21.6, -47.), V(-15., 20.8, -55.)),
        stop("bar", V(10., 21.6, -57.), V(16., 21., -49.)),
        stop("bridge", V(0., 21.6, -22.5), V(0., 21.4, -34.)),
        stop("vault", V(0., 21.6, -13.), V(0., 22., -21.)),
        stop("penthouse", V(-9.5, 26.6, -43.), V(4., 25.4, -56.)),
        stop("piano", V(-5.2, 26.7, -43.2), V(-7.4, 25.8, -44.4)),
        stop("piano-inside", V(-7.0, 26.55, -45.35), V(-7.75, 25.9, -44.3)),
        stop("glass-floor", V(0., 26.8, -57.), V(0., 20., -51.)),
        stop("study", V(4., 26.6, -58.9), V(-1., 25.6, -63.)),
        stop("bedroom", V(-3.8, 26.6, -58.8), V(-9., 25.4, -63.5)),
        // The small rooms along the back corridor, and a desk from close by.
        Stop { setup: rats_out, ..stop("rats", V(-33.6, -5.35, -15.1), V(-32.2, -5.98, -16.5)) },
        stop("rats-duck", V(8.6, -5.4, -43.2), V(8.8, -6.2, -40.6)),
        stop("home-west", V(-6.6, 26.6, -43.), V(-10., 25.4, -50.)),
        stop("home-east", V(5.4, 26.6, -47.8), V(9.6, 25.3, -43.6)),
        stop("home-gallery", V(0.4, 26.6, -51.), V(1.6, 26.6, -58.)),
        stop("home-bed", V(-6., 26.7, -59.3), V(-9.2, 25.4, -63.2)),
        stop("home-bed-east", V(-9.6, 26.6, -61.), V(-3.6, 25.6, -58.8)),
        stop("home-study", V(3.8, 26.6, -59.), V(-1.6, 25.5, -63.2)),
        stop("home-guest", V(-8., 21.6, -63.4), V(-10.8, 20.3, -68.4)),
        stop("home-board", V(-10., 21.6, -50.), V(-14.4, 21.2, -57.6)),
        stop("home-bar", V(13.4, 21.6, -53.), V(12., 20.8, -57.8)),
        stop("home-squat", V(-33., -4.4, -8.6), V(-36.8, -5.6, -3.)),
        stop("home-mat", V(0., 2., -38.4), V(0., 0.4, -34.6)),
        stop("desk", V(-10.6, 6.5, -44.4), V(-9., 5.7, -42.8)),
        stop("camera", V(0.9, 2.1, -42.9), V(-0.1, 2.85, -44.2)),
        stop("tags", V(-6., 1.6, 21.), V(-9., 1.8, 17.)),
        // The pump works: every way through, every room, the gallery, and from above.
        // The middle: underpass, footbridge and switch house, see midway.rs.
        stop("mid-gate", V(1.6, 1.62, 2.4), V(-0.8, 2., -11.)),
        stop("mid-near", V(1., 1.62, -5.6), V(-0.8, 1.9, -14.)),
        stop("mid-under", V(0.2, 1.62, -11.8), V(-1., 1.6, -21.)),
        stop("mid-under-back", V(-1.6, 1.62, -20.4), V(-0.4, 1.7, -10.)),
        stop("mid-north", V(2.6, 1.62, -26.), V(-1.2, 2.2, -20.)),
        stop("mid-bridge", V(-5.9, 5.62, -7.7), V(6., 5.1, -7.6)),
        stop("mid-bridge-east", V(6.4, 5.62, -7.6), V(-6., 5., -7.7)),
        stop("mid-bridge-south", V(3.4, 5.62, -7.4), V(-0.6, 3.6, 12.)),
        stop("mid-switch", V(-5.6, 1.62, -2.2), V(-3., 2.2, -7.)),
        stop("mid-booth", V(5., 1.62, -8.8), V(2.8, 1.8, -11.4)),
        stop("mid-deck", V(0.6, 1.62, 13.4), V(-0.4, 3.7, 9.)),
        stop("mid-right", V(1.5, 1.62, 20.6), V(14., 2.6, 16.6)),
        stop("mid-far", V(0., 1.62, 11.6), V(-0.6, 2.6, -8.)),
        stop("west-front", V(2.4, 1.62, 13.), V(-7.5, 3.6, 4.)),
        stop("west-front-north", V(2., 1.62, -1.5), V(-8., 3.4, -8.)),
        stop("west-start", V(0.5, 1.62, 21.), V(-9., 4.2, 11.)),
        stop("west-canteen-door", V(-4.6, 1.62, 12.8), V(-12., 1.2, 12.6)),
        stop("west-canteen", V(-14.9, 1.62, 12.), V(-8., 1., 16.)),
        stop("west-canteen-back", V(-7.4, 1.62, 11.8), V(-15., 1.3, 15.6)),
        stop("west-wash", V(-15.8, 1.62, 12.6), V(-20., 1.3, 15.6)),
        stop("west-hall", V(-7.6, 1.62, 5.4), V(-17., 2.6, 5.)),
        stop("west-hall-back", V(-20., 1.62, 5.), V(-10., 3., 3.6)),
        stop("west-hall-gantry", V(-14.6, 5.62, 9.4), V(-15., 2., -1.)),
        stop("west-hall-pipe", V(-14.6, 7.5, 7.9), V(-11., 1., 3.)),
        stop("west-control", V(-13., 5.62, 0.6), V(-9.6, 4.9, 2.6)),
        stop("west-control-out", V(-10.4, 5.62, 0.6), V(-12.6, 4.6, 6.)),
        stop("west-lane", V(-5., 1.62, -2.2), V(-20., 1.8, -2.8)),
        stop("west-lane-back", V(-21.6, 1.62, -2.6), V(-8., 2.6, -2.4)),
        stop("west-lane-up", V(-14., 1.62, -1.8), V(-11.5, 8., -3.2)),
        stop("west-dock", V(-14.3, 1.62, -9.4), V(-20., 1.2, -14.)),
        stop("west-dock-gate", V(-24.6, 1.62, -15.4), V(-18., 1.6, -10.)),
        stop("west-cut", V(-5., 1.62, -9.6), V(-16., 1.5, -10.)),
        stop("west-alley", V(-23.6, 1.62, 15.4), V(-20.6, 3., 2.)),
        stop("west-alley-north", V(-23.6, 1.62, 1.), V(-20.6, 3.4, -12.)),
        stop("west-gallery", V(-7.2, 5.62, 9.6), V(-7.4, 5.2, 0.)),
        stop("west-gallery-south", V(-7.2, 5.62, -9.), V(-7.4, 5.2, 4.)),
        stop("west-gallery-dark", V(-7.3, 5.62, -9.6), V(-7.2, 5.2, -17.)),
        stop("west-hallway", V(-7.4, 5.62, -10.8), V(-18., 5.2, -10.9)),
        stop("west-gallery-alley", V(-19.8, 5.62, -10.8), V(-19.8, 5., 0.)),
        stop("west-keeper", V(-8.8, 5.62, -4.8), V(-12.8, 4.6, -6.)),
        stop("west-empty", V(-10.6, 5.62, -12.3), V(-12.8, 4.5, -13.6)),
        stop("west-terrace", V(-7.6, 5.62, 16.), V(-16., 5., 10.4)),
        stop("west-terrace-stairs", V(-13., 1.62, 20.4), V(-17., 3.6, 17.)),
        stop("west-north-stairs", V(-17., 1.62, -20.6), V(-9., 3.4, -17.)),
        stop("west-above", V(-4.6, 13.62, 1.2), V(-16., 6., 9.)),
        stop("west-above-lane", V(-7.2, 13.62, -0.9), V(-13., 7., -7.)),
        stop("west-top", V(-6.2, 21.62, -11.4), V(-14., 9., 4.)),
        stop("west-roof-pumps", V(-9., 9.62, 9.5), V(-15., 8.6, 0.)),
        stop("west-street-gate", V(-3.9, 1.62, 8.4), V(-8., 1.9, 4.6)),
        stop("west-pump", V(-14.6, 1.62, 4.6), V(-18.2, 1., 2.2)),
        stop("west-kitchen", V(-12.7, 1.62, 13.2), V(-14.2, 1.3, 16.4)),
        stop("west-lockers", V(-16., 1.62, 13.4), V(-19.5, 1.2, 16.2)),
        stop("west-mirrors", V(-17.2, 1.62, 12.9), V(-18.6, 1.5, 10.)),
        stop("west-hall-gate", V(-23.4, 1.62, 8.4), V(-19., 1.8, 4.5)),
        stop("west-dock-in", V(-21.4, 1.62, -12.), V(-14., 1.5, -10.5)),
        stop("west-south", V(-9., 1.62, 22.), V(-13.5, 2.6, 17.)),
        stop("west-hallway-back", V(-19.4, 5.62, -10.9), V(-9., 5.2, -10.7)),
        stop("west-lane-washing", V(-17., 1.62, -2.2), V(-12., 5., -2.6)),
        stop("west-towers", V(-3., 1.62, 8.), V(-9.5, 13., -4.)),
        stop("west-tank", V(-7.2, 13.62, 2.4), V(-14.5, 12.6, -7.)),
        // Where the title screen looks from, see title.rs.
        stop("west-title", V(-11.2, 21.1, -11.5), V(-6.6, 21.8, -24.)),
        stop("west-fans", V(-9.4, 9.62, -4.8), V(-9.8, 13., -11.)),
        stop("west-stairwell", V(-13.6, 1.62, -20.4), V(-10., 3., -16.8)),
        stop("west-hall-stairs", V(-9.4, 1.62, 6.), V(-13., 2.6, 9.6)),
        stop("west-leak", V(-15.4, 1.62, 2.6), V(-18., 1.9, -0.6)),
        stop("west-valves", V(-12.6, 1.62, -1.9), V(-10.2, 1.6, -3.8)),
        // The same rooms after somebody has cut the power of the street.
        Stop { setup: |g| g.power[Circuit::Street as usize] = false, ..stop("west-dark-canteen", V(-14.9, 1.62, 12.), V(-8., 1., 16.)) },
        Stop { setup: |g| g.power[Circuit::Street as usize] = false, ..stop("west-dark-control", V(-13., 5.62, 0.6), V(-9.6, 4.9, 2.6)) },
        // The valve beside the gate has just been opened.
        Stop { setup: |g| g.steam[10] = steam::BLOW + steam::REFILL - 2.5, ..stop("west-burst", V(-14.6, 1.62, 5.), V(-8., 1.6, 7.6)) },
        stop("west-hatch", V(-14.6, 9.62, 9.2), V(-14.6, 6., 6.4)),
        stop("posters-east", V(23.4, 1.6, -50.), V(18., 1.6, -58.)),
        stop("posters-west", V(-23., 1.6, -57.), V(-18., 1.7, -62.)),
        stop("beds", V(-15.6, 11.6, -47.6), V(-17., 10.4, -50.)),
        stop("squat", V(-34.4, -4.4, -4.4), V(-36.6, -5.4, -9.4)),
        stop("back-machines", V(-5., 1.9, -62.8), V(-10., 1.1, -69.)),
        stop("back-lockers", V(4.8, 1.9, -62.9), V(0., 1.1, -69.)),
        stop("back-stores", V(7., 1.9, -62.8), V(11.5, 1., -68.)),
        stop("back-printing", V(-5., 6.6, -62.8), V(-10., 5.6, -69.)),
        stop("back-chairs", V(12.6, 11.6, -62.8), V(8., 10.4, -69.)),
        stop("back-spares", V(4.8, 16.6, -62.8), V(-0.5, 15.8, -69.)),
        stop("back-guests", V(-11., 21.6, -62.8), V(-7., 20.8, -69.)),
        stop("back-staff", V(4.8, 21.6, -62.8), V(-0.5, 20.6, -69.)),
        stop("back-panic", V(6., 26.6, -58.8), V(9., 25.6, -63.)),
        stop("back-chemicals", V(4.4, 11.6, -63.), V(-1.5, 10.8, -67.)),
        stop("back-paper", V(-3.4, 6.6, -63.), V(1.5, 5.8, -66.6)),
        stop("back-workshop", V(7., 6.6, -62.9), V(11., 5.9, -67.)),
        stop("back-coolant", V(-11., 16.6, -62.9), V(-7.5, 15.9, -66.)),
        stop("back-vault", V(1.02, 16.6, -62.7), V(1., 16.05, -68.)),
        stop("back-seedlings", V(6.9, 21.6, -62.9), V(10.6, 20.9, -67.)),
        stop("back-servers", V(7., 16.6, -62.9), V(10.6, 15.9, -66.)),
        stop("back-vending", V(-1.15, 1.75, -67.1), V(-3.4, 1.25, -67.95)),
        stop("vend-cafe", V(13.2, 1.75, -54.9), V(14.5, 1.2, -57.4)),
        stop("vend-office", V(-14.9, 6.6, -36.9), V(-17.4, 6.1, -36.)),
        stop("vend-street", V(9.2, 1.62, 4.7), V(9.8, 1.2, 7.3)),
        stop("vend-station", V(-34.8, -4.4, -24.2), V(-37.3, -4.9, -26.4)),
        stop("back-vials", V(0.55, 16.5, -65.2), V(-0.9, 16.1, -66.2)),
        stop("back-locker", V(1.2, 1.8, -66.7), V(0.6, 1.2, -64.9)),
        stop("back-copier", V(-8.2, 6.5, -64.7), V(-8.5, 5.9, -66.3)),
        stop("back-kitchen", V(-1.2, 21.6, -67.2), V(-3.5, 21., -68.8)),
        stop("back-pump", V(-6.4, 1.8, -65.8), V(-8., 0.9, -67.2)),
        stop("back-guncase", V(6.9, 26.6, -59.4), V(5.4, 26., -60.3)),
        stop("back-files", V(-0.45, 6.6, -64.2), V(0.1, 6., -66.)),
        stop("back-lift", V(13., -4.4, -53.), V(15., -5., -61.)),
        stop("roof", V(-16., 26.6, -35.), V(8., 26., -55.)),
        stop("roof-edge", V(-17., 26.6, -34.8), V(-2., 12., 5.)),
        Stop {
            name: "player-menu",
            eye: V(0., 1.6, 19.),
            look_at: V(0., 4., 0.),
            setup: |g| g.menu = true,
        },
        Stop { setup: |g| g.menu = true, ..stop("player-menu-options", V(0., 1.6, 19.), V(0., 4., 0.)) },
        Stop { setup: |g| g.menu = true, ..stop("player-menu-controls", V(0., 1.6, 19.), V(0., 4., 0.)) },
        Stop {
            name: "player-shop",
            eye: V(0., 1.6, 19.),
            look_at: V(0., 4., 0.),
            setup: |g| g.shop = true,
        },
        // Waiting for a thumb button, and the note after F7.
        Stop { setup: |g| g.menu = true, ..stop("player-menu-asking", V(0., 1.6, 19.), V(0., 4., 0.)) },
        Stop { setup: |g| g.say("FIELD OF VIEW   /   110"), ..stop("player-note", V(0., 1.6, 19.), V(0., 4., 0.)) },
        // The power icons with their thumb buttons, one of them being held.
        stop("player-thumbs", V(0., 1.6, 19.), V(0., 4., 0.)),
        // Narrow and wide, and the hands small and large.
        stop("player-fov-75", V(0., 1.6, 19.), V(0., 4., 0.)),
        stop("player-fov-120", V(0., 1.6, 19.), V(0., 4., 0.)),
        stop("player-hands-70", V(0., 1.6, 19.), V(0., 4., 0.)),
        stop("player-hands-130", V(0., 1.6, 19.), V(0., 4., 0.)),
        Stop {
            name: "player-third",
            eye: V(2.6, 1.92, -39.),
            look_at: V(-4., 1.6, -51.),
            setup: |g| g.third = true,
        },
        // One of every kind of pickup, and a few where they really are.
        Stop {
            name: "items",
            eye: V(0., 1.05, -40.55),
            look_at: V(0., 0.3, -41.6),
            setup: |g| {
                g.loot = Item::ALL
                    .iter()
                    .enumerate()
                    .map(|(i, &item)| {
                        let p = V((i % 5) as f32 * 0.36 - 0.72, 0.3, -41.75 + (i / 5) as f32 * 0.42);
                        Loot { p, item, id: 0 }
                    })
                    .collect();
            },
        },
        Stop { name: "items-dossier", eye: V(13.1, 11.55, -52.), look_at: V(13.5, 10.9, -53.), setup: |_| {} },
        Stop { name: "items-files", eye: V(1.2, 26.5, -61.), look_at: V(1., 25.7, -62.), setup: |_| {} },
        Stop { name: "items-bench", eye: V(-6.6, 11.6, -68.2), look_at: V(-6., 10.9, -69.2), setup: |_| {} },
        Stop { name: "items-stall", eye: V(27.2, 1.75, 14.4), look_at: V(28.6, 1., 15.), setup: |_| {} },
        Stop { name: "items-plan", eye: V(14.6, 9.0, -56.6), look_at: V(16.2, 8.02, -57.4), setup: |_| {} },
        // The people of the street.
        Stop { name: "crowd-market", eye: V(26.2, 1.6, 21.5), look_at: V(26., 1.5, 4.), setup: |_| {} },
        Stop { name: "crowd-stall", eye: V(26.6, 1.6, -9.5), look_at: V(23., 1.5, -14.6), setup: |_| {} },
        Stop { name: "crowd-near", eye: V(25.6, 1.6, 11.6), look_at: V(27.6, 1.5, 14.8), setup: |_| {} },
        Stop { name: "crowd-watch", eye: V(-1.2, 1.5, -26.6), look_at: V(-6., 1.2, -22.6), setup: |_| {} },
        Stop { name: "crowd-back", eye: V(-9.6, 1.9, -21.6), look_at: V(-3., 1.9, -28.), setup: |_| {} },
        Stop { name: "crowd-high", eye: V(17., 9., -26.), look_at: V(27., 0., -12.), setup: |_| {} },
        Stop { name: "crowd-station", eye: V(-30., -4.4, -24.), look_at: V(-34., -5., -15.), setup: |_| {} },
        // The other shoulder, from close by.
        Stop {
            name: "player-third-near",
            eye: V(2.6, 1.92, -39.),
            look_at: V(-4., 1.6, -51.),
            setup: |g| {
                g.third = true;
                g.boom.left = true;
                g.boom.length = 1.5;
                for _ in 0..90 {
                    g.swing(1. / 120.);
                }
            },
        },
        // The same picture at half size, stretched, in both qualities.
        Stop { name: "player-small", eye: V(2.6, 1.92, -39.), look_at: V(-4., 1.6, -51.), setup: |_| {} },
        Stop { name: "player-small-low", eye: V(2.6, 1.92, -39.), look_at: V(-4., 1.6, -51.), setup: |_| {} },
        // Standing across two treads, seen from behind.
        Stop {
            name: "player-stairs",
            eye: V(-13.6, 5.0, -66.4),
            look_at: V(-14.3, 3.2, -69.5),
            setup: |g| g.third = true,
        },
        // Glitch previews: a climb, midair, and the picture halfway there.
        Stop {
            name: "player-climb",
            eye: V(0., 1.6, 19.),
            look_at: V(0., 3.7, 12.),
            setup: |g| g.aim = true,
        },
        Stop {
            name: "player-air",
            eye: V(0., 5.6, 11.),
            look_at: V(-6., 6.2, 4.),
            setup: |g| g.aim = true,
        },
        // The marker itself, twice each: as it is most of the time (-a), and while the signal
        // breaks through (-b).
        Stop {
            name: "marker-street-a",
            eye: V(0., 1.6, 19.),
            look_at: V(1.5, 0., 12.5),
            setup: |g| { calm(g, 0); },
        },
        Stop {
            name: "marker-street-b",
            eye: V(0., 1.6, 19.),
            look_at: V(1.5, 0., 12.5),
            setup: |g| { broken(g, 3); },
        },
        Stop {
            name: "marker-close-a",
            eye: V(0., 1.6, 19.),
            look_at: V(0.4, 0., 16.6),
            setup: |g| { calm(g, 4); },
        },
        Stop {
            name: "marker-close-b",
            eye: V(0., 1.6, 19.),
            look_at: V(0.4, 0., 16.6),
            setup: |g| { broken(g, 3); },
        },
        Stop {
            name: "marker-far-a",
            eye: V(0., 1.6, 19.),
            look_at: V(0., 0.2, 2.),
            setup: |g| { calm(g, 2); g.owned[Upgrade::Range as usize] = true; },
        },
        Stop {
            name: "marker-far-b",
            eye: V(0., 1.6, 19.),
            look_at: V(0., 0.2, 2.),
            setup: |g| { broken(g, 5); g.owned[Upgrade::Range as usize] = true; },
        },
        Stop {
            name: "marker-ledge-a",
            eye: V(0., 1.6, 19.),
            look_at: V(0., 3.7, 12.),
            setup: |g| { calm(g, 4); },
        },
        Stop {
            name: "marker-ledge-b",
            eye: V(0., 1.6, 19.),
            look_at: V(0., 3.7, 12.),
            setup: |g| { broken(g, 7); },
        },
        Stop {
            name: "marker-air-a",
            eye: V(0., 5.6, 11.),
            look_at: V(-6., 6.2, 4.),
            setup: |g| { calm(g, 2); },
        },
        Stop {
            name: "marker-air-b",
            eye: V(0., 5.6, 11.),
            look_at: V(-6., 6.2, 4.),
            setup: |g| { broken(g, 2); },
        },
        Stop {
            name: "marker-poor-a",
            eye: V(0., 1.6, 19.),
            look_at: V(1.5, 0., 12.5),
            setup: |g| { g.aim = true; g.energy = 0.; },
        },
        Stop {
            name: "marker-lobby-a",
            eye: V(3., 1.92, -37.),
            look_at: V(-0.6, 0.4, -43.),
            setup: |g| { calm(g, 4); },
        },
        Stop {
            name: "marker-lobby-b",
            eye: V(3., 1.92, -37.),
            look_at: V(-0.6, 0.4, -43.),
            setup: |g| { broken(g, 1); },
        },
        Stop {
            name: "marker-crouch-a",
            eye: V(0., 1.6, 19.),
            look_at: V(0., 3.7, 12.),
            setup: |g| { calm(g, 1); lid(g); },
        },
        Stop {
            name: "marker-crouch-b",
            eye: V(0., 1.6, 19.),
            look_at: V(0., 3.7, 12.),
            setup: |g| { broken(g, 6); lid(g); },
        },
        Stop {
            name: "marker-third",
            eye: V(0., 1.6, 19.),
            look_at: V(1.5, 0., 12.5),
            setup: |g| { g.aim = true; g.third = true; },
        },
        Stop {
            name: "marker-close-calm",
            eye: V(0., 1.6, 19.),
            look_at: V(0.4, 0., 16.6),
            setup: |g| { g.aim = true; },
        },
        Stop {
            name: "marker-close-low",
            eye: V(0., 1.6, 19.),
            look_at: V(0.4, 0., 16.6),
            setup: |g| { g.aim = true; },
        },
        Stop {
            name: "marker-ledge-low",
            eye: V(0., 1.6, 19.),
            look_at: V(0., 3.7, 12.),
            setup: |g| { g.aim = true; },
        },
        Stop {
            name: "marker-poor-close",
            eye: V(0., 1.6, 19.),
            look_at: V(0.4, 0., 16.6),
            setup: |g| { g.aim = true; g.energy = 0.; },
        },
        Stop {
            name: "marker-poor-ledge",
            eye: V(0., 1.6, 19.),
            look_at: V(0., 3.7, 12.),
            setup: |g| { g.aim = true; g.energy = 0.; },
        },
        Stop {
            name: "marker-bright",
            eye: V(-16., 11.6, -35.),
            look_at: V(-10.5, 10.2, -37.),
            setup: |g| calm(g, 0),
        },
        // The same for eyes that no flash may hurt, and for slow graphics cards.
        Stop { setup: |g| g.aim = true, ..stop("marker-street-calm", V(0., 1.6, 19.), V(1.2, 0., 13.)) },
        Stop { setup: |g| g.aim = true, ..stop("marker-street-low", V(0., 1.6, 19.), V(1.2, 0., 13.)) },
        Stop { setup: |g| broken(g, 1), ..stop("marker-burst-low", V(0., 1.6, 19.), V(1., 0., 14.6)) },
        // Single interrupts (cipher.rs), each with other filaments.
        Stop { setup: |g| broken(g, 1), ..stop("marker-burst-1", V(0., 1.6, 19.), V(1., 0., 14.6)) },
        Stop { setup: |g| broken(g, 2), ..stop("marker-burst-2", V(0., 1.6, 19.), V(1., 0., 14.6)) },
        Stop { setup: |g| broken(g, 3), ..stop("marker-burst-3", V(0., 1.6, 19.), V(1., 0., 14.6)) },
        Stop { setup: |g| broken(g, 4), ..stop("marker-burst-4", V(0., 1.6, 19.), V(1., 0., 14.6)) },
        Stop { setup: |g| broken(g, 5), ..stop("marker-burst-5", V(0., 1.6, 19.), V(1., 0., 14.6)) },
        Stop { setup: |g| broken(g, 6), ..stop("marker-burst-6", V(0., 1.6, 19.), V(1., 0., 14.6)) },
        Stop { setup: |g| broken(g, 7), ..stop("marker-burst-7", V(0., 1.6, 19.), V(1., 0., 14.6)) },
        Stop { setup: |g| broken(g, 8), ..stop("marker-burst-8", V(0., 1.6, 19.), V(1., 0., 14.6)) },
        // The first pictures of a jump: the marker flies apart. And too little Flux in midair and
        // on a pipe.
        Stop { setup: |g| flung(g), ..stop("marker-flung", V(0., 1.6, 19.), V(1.2, 0., 13.)) },
        Stop { setup: |g| { g.aim = true; g.energy = 0.; }, ..stop("marker-poor-air", V(0., 5.6, 11.), V(-6., 6.2, 4.)) },
        Stop { setup: |g| { g.aim = true; g.energy = 0.; }, ..stop("marker-poor-pipe", V(-23.20, 1.6, 7.70), V(-20.60, 2.60, 8.60)) },
        // In midair with a long way down: part of the mist trickles away below the feet.
        Stop { setup: |g| calm(g, 3), ..stop("marker-deep", V(-9., 13.6, 1.), V(-2., 12.9, 5.)) },
        // Straight ahead and as far as possible, the most common aim of all: the crosshair is
        // in the middle of a small mist.
        Stop { setup: |g| calm(g, 1), ..stop("marker-level-a", V(-0.7, 1.6, -11.6), V(-0.7, 1.08, -21.6)) },
        Stop { setup: |g| broken(g, 2), ..stop("marker-level-b", V(-0.7, 1.6, -11.6), V(-0.7, 1.08, -21.6)) },
        // Behind a desk, on a railing, and on a pipe seen from the side.
        Stop { setup: |g| calm(g, 2), ..stop("marker-desk", V(-5.5, 11.6, -63.), V(-8.84, 10.97, -67.95)) },
        Stop { setup: |g| { g.guards.clear(); calm(g, 2); }, ..stop("marker-desk-b", V(0., 1.9, -36.), V(0., 1.9, -44.)) },
        Stop { setup: |g| { g.guards.clear(); calm(g, 1); }, ..stop("marker-plant", V(-3., 6.6, -36.5), V(-4.21, 5.37, -46.4)) },
        Stop { setup: |g| calm(g, 0), ..stop("marker-rail", V(0., 5.6, -7.6), V(0., 3.88, -5.14)) },
        Stop { setup: |g| calm(g, 1), ..stop("marker-pipe-far", V(-23., 1.6, -30.4), V(-18.87, 2.60, -33.03)) },
        // A pipe to hold on to: no falling, no line down.
        Stop { setup: |g| calm(g, 0), ..stop("marker-pipe-a", V(-23.20, 1.6, 7.70), V(-20.60, 2.60, 8.60)) },
        Stop { setup: |g| broken(g, 4), ..stop("marker-pipe-b", V(-3.90, 1.6, 3.60), V(-6.50, 2.60, 2.70)) },
        Stop { setup: |g| broken(g, 5), ..stop("marker-bright-b", V(-16., 11.6, -35.), V(-10.5, 10.2, -37.)) },
        // With something in the hands it has to come together as well.
        Stop { setup: |g| { g.aim = true; g.carry = Some(0); }, ..stop("marker-carry", V(0., 1.6, 19.), V(0.4, 0., 16.6)) },
        // Somebody standing behind it must stay visible.
        Stop {
            name: "marker-guard",
            eye: V(0., 1.6, 19.),
            look_at: V(0.9, 0., 14.3),
            setup: |g| {
                patrol_light(g);
                if let Some(b) = g.guards.iter_mut().find(|b| b.role == Role::Guard) {
                    b.b.p = V(1.3, 0., 12.3);
                }
                g.aim = true;
            },
        },
        // The first moments of aiming, when it comes together.
        Stop {
            name: "marker-gather",
            eye: V(0., 1.6, 19.),
            look_at: V(0.4, 0., 16.6),
            // Half a second passes before the picture. This leaves the arm a third up.
            setup: |g| { g.aim = true; g.poise.aim = -1115.; },
        },
        // The same place without it, to see what it costs with --stare=200.
        Stop { setup: |_| {}, ..stop("marker-none", V(0., 1.6, 19.), V(0.4, 0., 16.6)) },
        // Somebody right below: the prompt for an attack from above.
        Stop {
            name: "player-prey",
            eye: V(-6., 4.33, -44.9),
            look_at: V(-5.2, 1.4, -43.2),
            setup: |g| {
                let Some(b) = g.guards.iter_mut().find(|b| b.role == Role::Guard) else { return };
                b.b.p = V(-5.2, 0.3, -43.2);
                b.face = X;
                b.wait = 9.;
            },
        },
        // On top of the ducts, above the patrols.
        stop("perch-lobby", V(-6., 4.33, -44.9), V(4., 1.8, -40.)),
        stop("perch-corridor", V(-11., 4.33, -61.35), V(8., 2., -60.)),
        stop("perch-offices", V(9., 9.03, -40.), V(-6., 6., -42.)),
        stop("perch-archive", V(-9., 19.03, -36.), V(4., 16., -46.)),
        stop("perch-penthouse", V(5.2, 29.03, -57.), V(-4., 25.5, -46.)),
        Stop {
            name: "player-warp",
            eye: V(3., 1.92, -37.),
            look_at: V(-4., 1.6, -50.),
            setup: |g| {
                g.rift.open(3, g.b.p, rift::Deed::default());
                (g.rift.tear, g.rift.join, g.rift.world) = (0, 0, 0);
                g.rift.age = 0.075;
            },
        },
        Stop {
            name: "lobby-dark",
            eye: V(0., 1.9, -35.2),
            look_at: V(0., 1.9, -50.),
            setup: |g| g.power[Circuit::Lobby as usize] = false,
        },
        // Screens.
        Stop {
            name: "player-screen-menu",
            eye: V(-24., 2.4, 22.),
            look_at: V(-4., 6., -20.),
            setup: |g| g.menu = true,
        },
        Stop {
            name: "player-screen-shop",
            eye: V(-24., 2.4, 22.),
            look_at: V(-4., 6., -20.),
            setup: |g| {
                g.shop = true;
                (g.credits, g.shards) = (350, 2);
                g.owned[3] = true;
            },
        },
        Stop {
            name: "player-screen-goals",
            eye: V(-24., 2.4, 22.),
            look_at: V(-4., 6., -20.),
            setup: |g| {
                g.no_radio();
                g.journal = true;
                g.evidence[0] = true;
            },
        },
        Stop {
            name: "player-screen-note",
            eye: V(-24., 2.4, 22.),
            look_at: V(-4., 6., -20.),
            setup: |g| g.reading = Some(NOTE_NULL),
        },
        Stop {
            name: "player-screen-end",
            eye: V(-24., 2.4, 22.),
            look_at: V(-4., 6., -20.),
            setup: |g| {
                g.won = true;
                g.fate = Fate::Severed;
            },
        },
        // A mission in which something happened, and the same without a good end.
        Stop {
            name: "player-screen-end-full",
            eye: V(-24., 2.4, 22.),
            look_at: V(-4., 6., -20.),
            setup: |g| {
                (g.won, g.fate, g.exposed, g.forgiven) = (true, Fate::Severed, true, true);
                g.tally = Tally { time: 1274., subdued: 7, found: 1, casts: [22, 3, 9, 4, 2, 31], entry: level().zones.iter().position(|z| z.name == "GENERATOR HALL"), ..Tally::default() };
                g.notes.push(NOTE_NULL);
                // Seven asleep and nobody dead: two steps of mercy paid, one sleeper got up again.
                g.mercy = mercy::Mercy { tied: 4, woke: 1, paid: 2, ..Default::default() };
            },
        },
        Stop {
            name: "player-screen-lost",
            eye: V(-24., 2.4, 22.),
            look_at: V(-4., 6., -20.),
            setup: |g| g.tally = Tally { time: 412., spotted: 3, alarms: 1, kills: 4, casts: [3, 0, 0, 1, 0, 2], ..Tally::default() },
        },
        // Two people talking, seen by somebody who should not be there.
        Stop {
            name: "player-talk",
            eye: V(-16.2, 21.6, -53.4),
            look_at: V(-13.6, 21.2, -48.),
            setup: |g| {
                g.lull = 0.;
                g.no_radio();
                g.speech.clear();
            },
        },
        // The last thought of a sleeping guard, and what it points to.
        Stop {
            name: "player-memory",
            eye: V(-12.4, 1.92, -52.6),
            look_at: V(-15.4, 1.2, -52.),
            setup: |g| {
                g.b.p = V(-13.4, 0.3, -52.);
                g.no_radio();
                g.speech.clear();
                let near = |g: &Game, i: usize| (g.guards[i].b.p - V(-15.4, 0.3, -52.)).len();
                let who = (1..g.guards.len()).min_by(|&a, &b| near(g, a).total_cmp(&near(g, b)));
                g.subdue(who.unwrap());
            },
        },
        Stop {
            name: "archive-dark",
            eye: V(0., 16.6, -35.2),
            look_at: V(-12., 16., -44.),
            setup: |g| g.generator = false,
        },
        Stop {
            name: "fire",
            eye: V(-8., 1.6, -26.),
            look_at: V(-12., 0.8, -30.),
            setup: |g| g.ignite(6),
        },
    ]
}

/// Viewpoints inside the tower and the undercity, for the benchmark.
pub(super) fn rooms() -> Vec<(V, V)> {
    stops()
        .into_iter()
        .filter(|s| (s.eye.2 < -34. || s.eye.1 < 0.) && !s.name.contains("dark"))
        .map(|s| (s.eye, s.look_at))
        .collect()
}

/// Impulse and an explosion in the west alley, so long before the picture. The tour
/// lets half a second pass, so both begin in the future.
/// One of the loads of loads.rs away from the vertical, one that has come down a while
/// ago, and one that is arriving right now.
fn swung(g: &mut Game, n: usize, off: V) {
    g.slings[n].off = off;
    g.loads(1. / 120.);
}
fn dropped(g: &mut Game, n: usize) {
    for who in g.guards.iter_mut().filter(|w| (w.b.p - loads::RIGS[n].hook).flat().len() < 4.) {
        who.b.p.0 += 6.;
    }
    g.let_go(n, loads::RIGS[n].magnet.is_none());
    for _ in 0..240 {
        g.loads(1. / 120.);
    }
    (g.waves, g.fx) = Default::default();
}
fn falling(g: &mut Game, n: usize) {
    dropped(g, n);
    let at = g.slings[n].wreck + Y * 0.4;
    g.waves.push(shock::Wave { p: at, d: O, kind: shock::Blow::Thud, age: 0. });
}
fn pushed(g: &mut Game, ago: f32) {
    let from = V(-23.6, 1.5, -31.);
    let d = (V(-25.4, 1.2, -42.4) - from).unit();
    g.waves.push(shock::Wave { p: from, d, kind: shock::Blow::Push, age: ago - 0.5 });
}
/// The moments of one Impulse, seconds after the cast.
const MOMENTS: [f32; 8] = [0.04, 0.075, 0.12, 0.17, 0.23, 0.32, 0.45, 0.65];
/// One guard far off in the dark, to judge how much of him shines: afar-street-05 to -40 in the
/// dark street, the same in the lobby and the labs (34 metres is all there is). He stands there quietly without his flashlight.
/// afar-wary has noticed something, afar-torch looks to the side with his flashlight on,
/// afar-ranks is everybody in uniform next to each other.
fn afar() -> Vec<Stop> {
    const PLACES: [(V, V); 3] = [(V(-1.2, 0., -21.6), V(0.15, 0., 1.)), (V(-16.5, 0.3, -42.2), V(1., 0., 0.15)), (V(-16.5, 10., -60.), V(1., 0., 0.15))];
    fn alone<const PLACE: usize, const HOW: usize>(g: &mut Game) {
        let looks: &[Look] = if HOW == 3 { &[Look::Guard, Look::Enforcer, Look::Marksman, Look::Warden, Look::Hunter, Look::Protector] } else { &[Look::Guard] };
        let (at, to) = PLACES[PLACE];
        g.cheats.unseen = true;
        g.guards.iter_mut().filter(|b| b.b.p.1 < at.1 + 4.5).for_each(|b| b.b.p = V(0., -60., 0.));
        let face = to.unit();
        lined_up(g, looks, at, if HOW == 2 { V(face.2, 0., -face.0) } else { face }, 0.75);
        for b in g.guards.iter_mut().filter(|b| b.b.p.1 > -50. && (b.b.p - at).len() < 3.) {
            // Without a flashlight of his own nobody switches it on.
            (b.role, b.torch, b.gloom, b.home, b.wait) = (if HOW == 2 { Role::Guard } else { Role::Marksman }, 0., HOW == 2, b.b.p, 99.);
            (b.path, b.goal, b.stun, b.leg) = (Vec::new(), b.b.p, 0., 0);
            if HOW == 1 {
                (b.mind, b.since, b.focus, b.attention) = (Mind::Suspicious, 0., at + face * 9. + Y, 9.);
            }
        }
    }
    let stop = |name, place: usize, far: f32, setup| {
        let (at, to) = PLACES[place];
        let to = V(to.0.round(), 0., to.2.round());
        Stop { name, eye: at + to * far + Y * 1.66, look_at: at + Y * 1.66, setup }
    };
    macro_rules! row {
        ($name:literal, $place:literal, $how:literal) => {
            vec![
                stop(concat!($name, "-05"), $place, 5., alone::<$place, $how> as fn(&mut Game)),
                stop(concat!($name, "-10"), $place, 10., alone::<$place, $how>),
                stop(concat!($name, "-15"), $place, 15., alone::<$place, $how>),
                stop(concat!($name, "-25"), $place, 25., alone::<$place, $how>),
                stop(concat!($name, "-40"), $place, if $place == 0 { 39. } else { 34. }, alone::<$place, $how>),
            ]
        };
    }
    [row!("afar-street", 0, 0), row!("afar-lobby", 1, 0), row!("afar-lab", 2, 0), row!("afar-wary", 0, 1), row!("afar-torch", 0, 2), row!("afar-ranks", 0, 3)].concat()
}
/// Two guards who search the lobby together, for a film: `dev/film guards-search 0.4 16`. One
/// walks, the other watches his back, and now and then a light goes along the beams (vigil.rs).
fn searching() -> Vec<Stop> {
    fn two(g: &mut Game) {
        g.cheats.unseen = true;
        lined_up(g, &[Look::Guard, Look::Guard], V(-6.5, 0.3, -41.), Z, 3.);
        for b in g.guards.iter_mut().filter(|b| b.motion.blend == 1. && (b.b.p - V(-6.5, 0.3, -41.)).len() < 2.) {
            (b.role, b.mind, b.known, b.checked, b.since, b.lost, b.wait) = (Role::Guard, Mind::Search, V(-7., 0.3, -41.), 1, 3., 60., 0.);
            (b.path, b.stun, b.seated) = (Vec::new(), 0., 0.);
        }
    }
    vec![
        Stop { name: "guards-search", eye: V(-13., 2.2, -41.8), look_at: V(-2., 2.4, -41.), setup: two },
        Stop { name: "guards-search-above", eye: V(-9., 2.4, -36.), look_at: V(-6., 2.2, -43.), setup: two },
    ]
}
/// Photographs Impulse as the player sees it: in the street among guards, in a room,
/// and the pull. The tour lets half a second pass, so the cast is still to come.
/// Everybody in uniform from four sides, whole and close up: people-turn-guard-0 to -3 and
/// people-head-guard-0 to -3, the same for enforcer, marksman, warden, hunter and protector.
fn turning() -> Vec<Stop> {
    const LOOKS: [Look; 6] = [Look::Guard, Look::Enforcer, Look::Marksman, Look::Warden, Look::Hunter, Look::Protector];
    fn set<const WHO: usize, const WAY: usize>(g: &mut Game) {
        // From the front, from their left, from behind, from their right.
        lined_up(g, &[LOOKS[WHO]], V(5.2, 0.3, -38.4), [V(-1., 0., 0.), V(0., 0., -1.), V(1., 0., 0.), V(0., 0., 1.)][WAY], 0.);
    }
    macro_rules! around {
        ($($who:literal $name:literal),*) => {
            vec![$(around!(@ $who $name 0 "-0"), around!(@ $who $name 1 "-1"), around!(@ $who $name 2 "-2"), around!(@ $who $name 3 "-3")),*].into_iter().flatten().collect()
        };
        (@ $who:literal $name:literal $way:literal $end:literal) => {
            [
                Stop { name: concat!("people-turn-", $name, $end), eye: V(3.45, 1.62, -37.8), look_at: V(5.2, 1.15, -38.4), setup: set::<$who, $way> },
                Stop { name: concat!("people-head-", $name, $end), eye: V(4.42, 1.94, -38.12), look_at: V(5.2, 1.84, -38.4), setup: set::<$who, $way> },
            ]
        };
    }
    // The flashlight on the shoulder, switched on.
    fn lit<const WAY: usize>(g: &mut Game) {
        lined_up(g, &[Look::Guard, Look::Enforcer, Look::Warden], V(5.2, 0.3, -38.4), [V(-1., 0., 0.4).unit(), V(0., 0., -1.), V(1., 0., 0.)][WAY], 0.95);
        for b in g.guards.iter_mut().filter(|b| b.motion.blend == 1. && (b.b.p - V(5.2, 0.3, -38.4)).len() < 1.) {
            (b.role, b.torch, b.gloom) = (Role::Guard, 1., true);
        }
    }
    // The one on a technician's chest, and a worker without any.
    fn at_work(g: &mut Game) {
        lined_up(g, &[Look::Technician, Look::Technician, Look::Worker(1)], V(5.2, 0.3, -38.4), V(-1., 0., 0.5).unit(), 0.8);
        for b in g.guards.iter_mut().filter(|b| b.look == Look::Technician && (b.b.p - V(5.2, 0.3, -38.4)).len() < 1.) {
            (b.role, b.torch, b.gloom) = (Role::Technician, 1., true);
        }
    }
    let lamp = |name, setup| Stop { name, eye: V(2.65, 1.62, -37.4), look_at: V(5.2, 1.2, -38.4), setup };
    let mut all: Vec<Stop> = around!(0 "guard", 1 "enforcer", 2 "marksman", 3 "warden", 4 "hunter", 5 "protector");
    all.extend([lamp("people-torch-0", lit::<0>), lamp("people-torch-1", lit::<1>), lamp("people-torch-2", lit::<2>), Stop { eye: V(3.95, 1.62, -37.9), look_at: V(5.2, 1.35, -38.5), ..lamp("people-torch-3", at_work) }]);
    all
}
fn impulses() -> Vec<Stop> {
    // Which moment a stop shows is part of its name, and `setup` cannot remember
    // anything. So there is one small function for each.
    fn cast<const N: usize, const PULL: bool>(g: &mut Game) {
        g.waves.push(shock::Wave { p: O, d: Z, kind: if PULL { shock::Blow::Pull } else { shock::Blow::Push }, age: MOMENTS[N] - 0.5 });
        g.poise.cast = MOMENTS[N] - 0.5;
    }
    fn street<const N: usize, const PULL: bool>(g: &mut Game) {
        patrol_light(g);
        cast::<N, PULL>(g);
    }
    macro_rules! strip {
        ($what:ident, $pull:literal, $name:literal, $eye:expr, $to:expr, $($n:literal)*) => {
            vec![$(Stop { name: concat!($name, $n), eye: $eye, look_at: $to, setup: $what::<$n, $pull> }),*]
        };
    }
    let mut all = strip!(street, false, "gravity-", V(-0.9, 1.63, -22.4), V(0.3, 1.35, -31.), 0 1 2 3 4 5 6 7);
    all.extend(strip!(cast, false, "gravity-room-", V(2.6, 1.92, -39.), V(-4., 1.6, -51.), 0 1 2 3 4 5 6 7));
    all.extend(strip!(street, true, "gravity-pull-", V(-0.9, 1.63, -22.4), V(0.3, 1.35, -31.), 0 1 2 3 4 5 6 7));
    all.extend(strip!(street, false, "gravity-down-", V(-0.9, 1.63, -22.4), V(-0.7, 0., -23.3), 1 2 3 4));
    all.push(Stop { name: "gravity-3-low", eye: V(-0.9, 1.63, -22.4), look_at: V(0.3, 1.35, -31.), setup: street::<3, false> });
    all.push(Stop { name: "gravity-3-calm", eye: V(-0.9, 1.63, -22.4), look_at: V(0.3, 1.35, -31.), setup: street::<3, false> });
    all
}
/// Something near `at` has been burning for a while. Only fire and water move.
fn ablaze(g: &mut Game, at: V, seconds: f32) {
    let near = |f: &blaze::Fuel| (f.p - at).len();
    let solid = |f: &blaze::Fuel| matches!(f.nature, blaze::Nature::Burns(s) if s > 9.);
    let all = blaze::fuels().iter().enumerate().filter(|(_, f)| solid(f));
    let k = all.min_by(|a, b| near(a.1).total_cmp(&near(b.1))).unwrap().0;
    g.catch(k);
    let beat = g.beat;
    for _ in 0..(seconds * 120.) as usize {
        g.beat += 1;
        g.clock += 1. / 120.;
        g.blaze(1. / 120.);
        g.sprinkle(1. / 120.);
        for (p, v, t, _) in &mut g.fx {
            *p = *p + *v * (1. / 120.);
            *t -= 1. / 120.;
        }
        g.fx.retain(|f| f.2 > 0.);
    }
    g.beat = beat;
}
/// An extinguisher went off this long ago.
fn powdered(g: &mut Game, ago: f32) {
    let n = blaze::extinguishers().iter().position(|&i| (level::level().things[i].p - V(-1.3, 6., -61.5)).len() < 1.5).unwrap();
    g.powder_burst(n);
    g.mist[0].1 -= ago;
}
fn burst(g: &mut Game, ago: f32) {
    g.waves.push(shock::Wave { p: V(-24.6, 0.45, -38.5), d: O, kind: shock::Blow::Fire, age: ago - 0.5 });
}
fn pulsed(g: &mut Game, ago: f32) {
    g.waves.push(shock::Wave { p: V(-24.6, 1.1, -36.5), d: O, kind: shock::Blow::Pulse, age: ago - 0.5 });
}

/// Aiming a Glitch, in the middle of the `n`th interrupt when the picture is taken.
fn broken(g: &mut Game, n: usize) {
    g.aim = true;
    // Half a second passes before the picture.
    g.cipher.seek(n + 2, 0.5);
}

/// A Glitch has just begun and has not carried the eye anywhere yet.
fn flung(g: &mut Game) {
    g.rift.open(3, V(1.2, 0., 13.), rift::Deed::default());
    (g.rift.tear, g.rift.join, g.rift.world) = (0, 0, 0);
    // Half a second passes before the picture.
    g.rift.age = -0.47;
}

/// The same between two interrupts.
fn calm(g: &mut Game, n: usize) {
    g.aim = true;
    g.cipher.lull(n, 0.5);
}

/// An invisible lid over the ledge that marker-crouch-* aims at.
fn lid(g: &mut Game) {
    stand(g, V(0., 1.6, 19.), V(0., 3.7, 12.));
    if let Some(r) = g.reach() {
        g.w.push(Block::new(r.p + Y * 1.45, V(2., 0.1, 2.)));
    }
}

/// Somebody bumped into both cars.
fn startled(g: &mut Game) {
    for i in 0..motor::CARS.len() {
        g.startle(motor::spot(i), 1.);
    }
    // Half a second passes before the picture. By then the lights should be on.
    g.honk(0.3);
}

/// Somebody with an appointment, a few seconds into the visit.
fn invited(g: &mut Game) {
    g.pass = guest::Pass::Valid;
    g.patience = guest::PATIENCE;
    g.no_radio();
}
/// Two dozen places nobody chose: random spots a visitor could walk to, looking
/// some way that isn't straight at a wall. `--tour roam=SEED` takes them, to find the
/// corners that the list above flatters.
fn roam(seed: u32) -> Vec<Stop> {
    let l = level();
    let mut list = Vec::new();
    for i in 0..2000 {
        let luck = |k: u32| chance(seed * 7919 + i * 31 + k);
        let p = l.nav.nodes[(luck(0) * l.nav.nodes.len() as f32) as usize % l.nav.nodes.len()];
        let angle = luck(1) * std::f32::consts::TAU;
        let ahead = V(angle.sin(), luck(2) * 0.36 - 0.16, angle.cos()).unit();
        let eye = p + Y * 1.63;
        let free = l.w.iter().map(|b| b.ray(eye, ahead)).fold(60., f32::min);
        if free < 3.5 || !l.nav.connected(p, V(0., 0., 19.)) {
            continue;
        }
        let name: &'static str = format!("roam-{:02}", list.len()).leak();
        println!("{name}  {eye:.1?} to {ahead:.2?}");
        list.push(Stop { name, eye, look_at: eye + ahead * 4., setup: |_| {} });
        if list.len() == 24 {
            break;
        }
    }
    list
}

/// All windows without their glass.
fn empty_frames(g: &mut Game) {
    g.w.iter_mut().filter(|b| b.kind == Kind::Glass).for_each(|b| *b = Block::GONE);
}

/// A viewpoint from the command line, see the top of this file.
fn given(wanted: &str) -> Option<Stop> {
    let open = wanted.strip_prefix("open=");
    let n: Vec<f32> = open.or(wanted.strip_prefix("at="))?.split(',').filter_map(|x| x.parse().ok()).collect();
    let &[x, y, z, a, b, c] = &n[..] else {
        println!("{wanted}: six numbers, please: the place of the eyes, then what to look at");
        return None;
    };
    let name = format!("{}-{x}-{y}-{z}{}", if open.is_some() { "open" } else { "at" }, if wanted.ends_with(",calm") { "-calm" } else { "" }).leak();
    let setup = if open.is_some() { empty_frames } else { |_: &mut Game| {} };
    Some(Stop { name, eye: V(x, y, z), look_at: V(a, b, c), setup })
}

/// Point the player's head at something.
pub(super) fn stand(g: &mut Game, eye: V, look_at: V) {
    let view = (look_at - eye).unit();
    g.yaw = view.0.atan2(-view.2);
    g.pitch = view.1.asin();
    // On the ducts there's only room to crouch.
    let feet = eye - Y * 1.62;
    g.crouch = g.w.iter().any(|b| b.overlaps(bounds(feet, HUMAN)));
    g.low = g.crouch as u8 as f32;
    g.b.p = eye - Y * (1.62 - 0.62 * g.low);
    g.b.v = O;
}

/// The power is cut, and a guard shines his flashlight at a window of the lobby.
fn torch_on_glass(g: &mut Game) {
    g.generator = false;
    let Some(b) = g.guards.iter_mut().find(|b| b.role == Role::Guard) else { return };
    b.b.p = V(-6.6, 0.3, -38.4);
    b.face = V(0.24, 0., 0.97).unit();
    b.gloom = true;
    b.wait = 9.;
}
/// Glass of every kind, from close enough to see what makes it visible (panes.rs).
fn glass() -> Vec<Stop> {
    let stop = |name, eye, look_at| Stop { name, eye, look_at, setup: |_| {} };
    vec![
        // Without power, by the light of one flashlight.
        Stop { setup: torch_on_glass, ..stop("glass-torch", V(-3.4, 1.92, -37.4), V(-6.2, 1.7, -34.)) },
        Stop { setup: torch_on_glass, ..stop("glass-torch-outside", V(-4.2, 1.62, -29.6), V(-5.9, 1.8, -34.)) },
        Stop { setup: |g| g.generator = false, ..stop("glass-dark", V(6.4, 11.62, -52.5), V(9., 11.7, -54.5)) },
        // The tower from the ground to the roof. Every storey has its own print.
        stop("glass-lobby", V(-3.2, 1.62, -30.2), V(-5.4, 1.9, -34.)),
        stop("glass-lobby-inside", V(-3., 1.92, -36.6), V(-5.4, 1.7, -34.)),
        stop("glass-security", V(-5.6, 1.92, -49.4), V(-9., 2.1, -51.4)),
        stop("glass-meeting", V(6.2, 6.62, -52.), V(9., 6.6, -55.)),
        stop("glass-lab", V(6.4, 11.62, -52.5), V(9., 11.7, -54.5)),
        stop("glass-archive", V(7.2, 16.62, -48.6), V(9., 16.6, -47.8)),
        stop("glass-garden", V(14.6, 21.62, -40.6), V(18., 21.7, -42.)),
        stop("glass-boardroom", V(-6.6, 21.62, -52.6), V(-9., 21.4, -52.4)),
        stop("glass-penthouse", V(-14.2, 26.62, -48.2), V(-11., 27., -48.9)),
        stop("glass-floor-above", V(-3.4, 26.62, -46.5), V(-2.2, 24.94, -50.)),
        stop("glass-floor-below", V(-4., 21.62, -46.), V(-1., 24.94, -51.)),
        stop("glass-skylight", V(2.9, 31.7, -47.4), V(0., 29.9, -44.5)),
        // The old quarter.
        stop("glass-clinic", V(4.6, 1.62, -5.4), V(7.12, 1.65, -6.)),
        stop("glass-pawnbroker", V(10.4, 1.62, 5.2), V(10.2, 1.6, 2.88)),
        stop("glass-pawnbroker-inside", V(9.7, 1.62, 1.7), V(7.72, 1.6, 0.8)),
        stop("glass-canteen", V(-10.4, 1.62, 18.8), V(-11.1, 1.7, 16.85)),
        stop("glass-canteen-inside", V(-10.6, 1.62, 15.), V(-11.1, 1.7, 16.85)),
        stop("glass-control", V(-13.2, 5.62, 4.6), V(-11.2, 5.65, 2.9)),
        stop("glass-works", V(-18.6, 1.62, 1.), V(-20.45, 2.1, 1.4)),
        stop("glass-station", V(-19.2, -4.48, -13.4), V(-20.65, -4.65, -13.)),
        stop("glass-station-hall", V(-21.9, -4.48, -13.4), V(-23.75, -4.6, -13.2)),
        stop("glass-flat", V(47., 6.62, -23.1), V(48.7, 6.65, -23.45)),
        stop("glass-flat-cracked", V(61., 11.62, -17.9), V(59.3, 11.65, -17.45)),
        stop("glass-flat-street", V(45.6, 6.62, -24.6), V(44., 6.7, -25.)),
    ]
}
/// The people on the big screens of the city sit for their portraits (tools/screens.py).
/// WHO counts through a list. TIME is in tenths of a second and decides where they look, 0 has
/// their eyes shut and 1 is the moment before.
fn sitter<const WHO: usize, const TIME: u32>(g: &mut Game) {
    use Look::*;
    // The number of their body decides when they blink.
    let (look, body) = [(Voss, 0), (Civilian(1), 6), (Civilian(2), 7), (Executive(1), 2), (Civilian(0), 5), (Executive(0), 1), (Scientist(0), 3), (Scientist(1), 4), (Worker(0), 8), (Subject(0), 9)][WHO];
    let seat = V(5.2, 0.3, -38.4);
    lined_up(g, &[look], seat, X * -1., 0.);
    let i = g.guards.iter().position(|b| b.look == look && (b.b.p - seat).len() < 0.1).unwrap();
    g.guards[i].motion.time = match TIME {
        0 => actor::a_blink(body),
        1 => actor::a_blink(body) - 0.2,
        t => t as f32 * 0.1,
    };
}
fn portraits() -> Vec<Stop> {
    let stop = |name, high: f32, setup| Stop { name, eye: V(4.42, high - 0.04, -38.22), look_at: V(5.2, high, -38.4), setup };
    vec![
        stop("people-led-voss", 1.90, sitter::<0, 1>),
        stop("people-led-voss-shut", 1.90, sitter::<0, 0>),
        stop("people-led-voss-near", 1.92, sitter::<0, 100>),
        stop("people-led-woman", 1.78, sitter::<1, 1>),
        stop("people-led-woman-shut", 1.78, sitter::<1, 0>),
        stop("people-led-hood", 1.90, sitter::<2, 5>),
        stop("people-led-clerk", 1.86, sitter::<3, 40>),
        // The wall of faces.
        stop("people-led-face-a", 1.86, sitter::<4, 5>),
        stop("people-led-face-b", 1.86, sitter::<5, 40>),
        stop("people-led-face-c", 1.86, sitter::<6, 60>),
        stop("people-led-face-d", 1.80, sitter::<7, 5>),
        stop("people-led-face-e", 1.86, sitter::<8, 40>),
        stop("people-led-face-f", 1.80, sitter::<9, 60>),
    ]
}

/// The city around the platform, from places everybody passes (city.rs, traffic.rs).
fn outside() -> Vec<Stop> {
    let stop = |name, eye, look_at| Stop { name, eye, look_at, setup: |_| {} };
    vec![
        // Down the avenue, in the moment when the train crosses it.
        Stop { setup: |g| g.clock = 27.2, ..stop("city-avenue-east", V(29.3, 1.62, 12.5), V(60., 5., 13.6)) },
        stop("city-avenue-west", V(-29.4, 1.62, 14.), V(-100., 2., 14.)),
        stop("city-market", V(26., 1.62, 6.), V(46., 6., 14.)),
        stop("city-west", V(-26., 1.62, 8.), V(-46., 6., 4.)),
        stop("city-south", V(0., 1.62, 8.), V(3., 9., 40.)),
        stop("city-gate-north", V(24., 1.62, -60.), V(40., 8., -88.)),
        stop("city-gate-west", V(-24., 1.62, -40.), V(-46., 8., -50.)),
        // Over the railing.
        stop("city-below-west", V(-31.5, 2.6, 14.), V(-56., -16., 10.)),
        stop("city-below-east", V(32.5, 2.6, 16.), V(58., -16., 10.)),
        stop("city-roofs-west", V(-14., 17.4, 8.), V(-4., 14., -8.)),
        stop("city-roofs-east", V(14., 17.4, 8.), V(2., 14., -8.)),
        // For eyes that do not take flicker well.
        stop("city-market-calm", V(26., 1.62, 6.), V(46., 6., 14.)),
        Stop { setup: |g| strike(g, V(0.1, 0., -1.)), ..stop("city-storm-calm", V(4., 1.7, 14.), V(2., 24., -20.)) },
    ]
}

/// Market Row, the east half of the starting area (eastside.rs).
fn east() -> Vec<Stop> {
    let stop = |name, eye, look_at| Stop { name, eye, look_at, setup: |_| {} };
    vec![
        // The way everybody sees it first, and then coming closer.
        stop("east-start", V(0., 1.62, 19.), V(6., 2.6, 4.)),
        stop("east-street", V(1.6, 1.62, 11.), V(8., 3.4, 0.)),
        stop("east-street-south", V(5.8, 1.62, -9.4), V(7.1, 3., 4.)),
        stop("east-corner", V(3.4, 1.62, 18.6), V(9.5, 3.2, 13.)),
        // Fish Lane and the yard behind it.
        stop("east-lane", V(4.2, 1.62, 9.6), V(14., 2.2, 9.3)),
        stop("east-lane-back", V(21.4, 1.62, 9.2), V(9., 2.4, 9.6)),
        stop("east-yard", V(14.6, 1.62, 8.7), V(19., 3.2, 13.5)),
        // Through the kitchen.
        stop("east-diner", V(7.2, 1.62, 13.), V(13., 1.3, 14.6)),
        stop("east-diner-back", V(12.8, 1.62, 15.8), V(7.4, 1.2, 12.6)),
        stop("east-kitchen", V(13.9, 1.62, 15.6), V(19.5, 1.3, 14.4)),
        // The arcade and the pawnbroker.
        stop("east-arcade", V(6.6, 1.62, 4.6), V(17., 1.7, 4.8)),
        stop("east-arcade-back", V(20.6, 1.62, 4.4), V(9., 1.8, 5.2)),
        stop("east-pawn", V(12.9, 1.62, 2.2), V(8.6, 1.2, -0.2)),
        stop("east-pawn-back", V(8.6, 1.62, 1.8), V(15., 1.2, -0.4)),
        // Ladder Lane, the clinic and the back passage.
        stop("east-ladder", V(5.6, 1.62, -2.6), V(16., 3., -2.8)),
        stop("east-ladder-back", V(20.8, 1.62, -2.6), V(9., 2.6, -2.8)),
        stop("east-clinic", V(7.9, 1.62, -9.2), V(13.4, 1.2, -6.4)),
        stop("east-clinic-back", V(12.2, 1.62, -4.9), V(9.4, 1.1, -9.6)),
        stop("east-arms", V(10.6, 1.62, -7.9), V(10.3, 1.1, -10.3)),
        stop("east-passage", V(7.4, 1.62, -11.6), V(17., 1.6, -11.6)),
        stop("east-terrace-side", V(6.4, 1.62, -11.), V(7.2, 1.7, -18.)),
        stop("east-north", V(9., 1.62, -23.4), V(9., 3.6, -17.)),
        stop("east-market", V(22.6, 1.62, 18.4), V(20., 3., 4.)),
        stop("east-market-north", V(22.4, 1.62, -15.), V(19.6, 3.4, -2.)),
        // One floor up.
        stop("east-up", V(12.9, 5.62, 17.4), V(9., 5., 11.)),
        stop("east-gallery", V(7.4, 5.62, 7.4), V(7.3, 5.2, -6.)),
        stop("east-gallery-south", V(7.3, 5.62, -9.6), V(7.5, 5.2, 4.)),
        stop("east-gallery-north", V(7.3, 5.62, -8.6), V(6.9, 5.2, -17.)),
        stop("east-hall", V(8., 5.62, 4.), V(18., 5.2, 4.)),
        stop("east-hotel", V(8.9, 5.62, 1.9), V(14., 5., 0.4)),
        stop("east-hotel-back", V(14.9, 5.62, 1.6), V(10., 4.9, 0.3)),
        stop("east-cook", V(14.2, 5.62, 14.4), V(19.6, 5., 15.6)),
        stop("east-bed", V(15.3, 5.0, 14.6), V(16.5, 4.3, 15.2)),
        stop("east-cook-back", V(19.2, 5.62, 14.2), V(14., 5.2, 15.8)),
        stop("east-balcony", V(19.1, 5.62, 7.6), V(19.2, 5.2, -6.)),
        stop("east-laundry", V(18.6, 5.62, -11.5), V(14.4, 4.9, -15.)),
        // From the places above everybody's head.
        stop("east-deck", V(12.3, 2.9, 11.9), V(8.6, 1., 15.4)),
        stop("east-loft", V(14.6, 6.9, 16.), V(18.8, 5., 14.6)),
        stop("east-stair", V(5.4, 1.62, 17.9), V(12., 4.2, 17.6)),
        stop("east-washroom", V(14.3, 5.62, 1.9), V(14.7, 5., -1.2)),
        stop("east-colonnade", V(6.2, 1.62, 9.4), V(7.2, 1.9, -6.)),
        // The roofs.
        stop("east-pad", V(17., 17.62, -9.6), V(10., 16.6, -8.)),
        // The way out as whoever arrives sees it: from the pad to the car, and from the tower's roof to the pad's mast.
        stop("east-pad-car", V(9., 17.62, -9.6), V(11., 16.6, -6.)),
        stop("top-roof", V(-9., 31.62, -62.), V(11., 30., -42.)),
        stop("top-roof-way-out", V(5., 31.62, -42.6), V(10., 16., -9.)),
        stop("east-walkway", V(19.2, 9.62, -10.2), V(19., 8.6, 6.)),
        stop("east-tank-roof", V(17.4, 13.62, 2.4), V(9., 12., -1.)),
        stop("east-garden", V(8.2, 9.62, 3.9), V(17., 8.8, 6.2)),
        stop("east-garden-back", V(18.9, 9.62, 4.), V(9., 9., 6.6)),
        stop("east-roof", V(14., 13.62, 2.6), V(9., 7., 13.)),
        stop("east-top", V(8., 21.62, -11.2), V(14., 8., 8.)),
        stop("east-far", V(1., 21.62, -11.6), V(13., 9., 3.)),
        stop("east-above", V(13., 34., 13.), V(13.2, 4., 0.)),
        // The same picture three times, 0.7 s apart: what the wind does (breeze.rs).
        Stop { name: "east-wind-1", eye: V(17.6, 5.62, -11.6), look_at: V(14.2, 5.2, -14.), setup: |_| {} },
        Stop { name: "east-wind-2", eye: V(17.6, 5.62, -11.6), look_at: V(14.2, 5.2, -14.), setup: |g| g.clock += 0.7 },
        Stop { name: "east-wind-3", eye: V(17.6, 5.62, -11.6), look_at: V(14.2, 5.2, -14.), setup: |g| g.clock += 1.4 },
        // Every kind of lamp from close by (fixtures.rs), and the air around some of them (murk.rs).
        stop("light-louvre", V(-5.1, 7.5, -42.2), V(-4.5, 8.05, -43.)),
        stop("light-trough", V(5.3, 12.6, -37.9), V(4.5, 13., -37.)),
        stop("light-shade", V(3.6, 22.4, -42.1), V(4.5, 23.05, -43.)),
        stop("light-cage", V(-12.3, -2.4, -50.3), V(-13., -1.95, -51.)),
        stop("light-bulkhead", V(-5.3, 2.7, 11.7), V(-6.5, 3., 12.3)),
        stop("light-flood", V(-4.3, 5., -27.6), V(-5., 5.7, -28.4)),
        stop("light-post", V(-1.6, 21.6, -26.2), V(-2., 21.1, -27.)),
        stop("light-lantern", V(36.6, 1.8, -23.4), V(34.6, 2.7, -25.)),
        stop("light-crown", V(1.2, 23.6, -50.4), V(0., 24.2, -52.)),
        stop("light-cable", V(-24.6, 3.9, 15.2), V(-25.5, 4.3, 16.)),
        stop("light-rain", V(-24.6, 1.62, 2.), V(-24., 3.6, -14.)),
        stop("light-hall", V(0., 1.62, -22.), V(0., 2.4, -34.)),
        // An emergency light, and what is left of the lobby when nothing else has power.
        stop("light-spare", V(-6.55, 2.42, -61.25), V(-6.83, 2.70, -61.84)),
        Stop { setup: |g| g.power[Circuit::Lobby as usize] = false, ..stop("light-spare-dark", V(-8., 1.92, -57.5), V(-7.2, 2.1, -62.)) },
        // A broken tube with the option SOFT, 1.3 s apart.
        Stop { name: "light-broken-1-calm", eye: V(-32.6, -4.2, -12.8), look_at: V(-34.7, -3., -14.7), setup: |_| {} },
        Stop { name: "light-broken-2-calm", eye: V(-32.6, -4.2, -12.8), look_at: V(-34.7, -3., -14.7), setup: |g| g.clock += 1.3 },
        Stop { name: "light-broken-3-calm", eye: V(-32.6, -4.2, -12.8), look_at: V(-34.7, -3., -14.7), setup: |g| g.clock += 2.6 },
    ]
}

pub(super) unsafe fn capture(win: Ptr, id: u32, model: u32, post: u32, scene: &Scene) {
    let wanted: Vec<String> = std::env::args().skip_while(|a| a != "--tour").skip(1).collect();
    let mut targets = Targets { photo: true, ..Targets::default() };
    // One mission for all pictures, a few seconds old. The visitor is a ghost:
    // nothing sees them, so nobody reacts to the camera.
    let mut calm = Game::new();
    calm.menu = false;
    for _ in 0..600 {
        calm.cloak = 9.;
        calm.tick(1. / 120., &[0; 512]);
    }
    // Whole turns of single people are for checks. They only come when somebody asks for them.
    let round = || if wanted.is_empty() { Vec::new() } else { turning().into_iter().chain(afar()).chain(searching()).collect() };
    let all = || stops().into_iter().chain(impulses()).chain(east()).chain(glass()).chain(outside()).chain(portraits()).chain(round());
    let mut list: Vec<Stop> = all().filter(|s| wanted.is_empty() || wanted.iter().any(|w| fits(s.name, w))).collect();
    if let Some(seed) = wanted.iter().find_map(|w| w.strip_prefix("roam=")?.parse().ok()) {
        list = roam(seed);
    }
    list.extend(wanted.iter().filter_map(|w| given(w)));
    let mut curve = footage::Curve::default();
    for (stop, later, number) in footage::takes(list, all().collect(), &wanted) {
        let mut g = calm.clone();
        (stop.setup)(&mut g);
        for _ in 0..60 + later {
            stand(&mut g, stop.eye, stop.look_at);
            g.cloak = 9.;
            g.hp = 100.;
            if stop.name == "camglow-poor" {
                g.energy = 0.;
            }
            g.tick(1. / 120., &[0; 512]);
        }
        stand(&mut g, stop.eye, stop.look_at);
        (g.cloak, g.veil) = (0., Veil::default());
        if stop.name.starts_with("gravity") {
            let (p, d) = (g.eye(), g.dir());
            g.waves.iter_mut().for_each(|w| (w.p, w.d) = (p, d));
        }
        g.sounds.clear();
        if stop.name.starts_with("people") {
            // Back into the row, wherever they went in the meantime.
            (stop.setup)(&mut g);
        }
        targets.photo = !stop.name.starts_with("player");
        // The menu pages belong to the window rather than the mission.
        let mut view = View::default();
        view.ui.started = true;
        view.ui.page = match stop.name {
            "player-menu-options" => hud::Page::Options,
            "player-menu-controls" | "player-menu-asking" => hud::Page::Controls,
            "player-cheat-page" => hud::Page::Testing,
            _ => hud::Page::Main,
        };
        match stop.name {
            "player-thumbs" => {
                view.thumb.press(4, &view.settings.keys);
                view.thumb.pass(0.14, &view.settings.keys);
            }
            "player-menu-asking" => {
                // Down to the last column, and Enter on the hold of Ghostwire.
                let row = keys::ACTIONS.iter().position(|a| a.0 == "GHOSTWIRE, MOUSE").unwrap_or(0);
                let mut g = Game::new();
                (0..row).for_each(|_| { view.ui.key(81, &mut g, &mut view.settings); });
                view.ui.key(40, &mut g, &mut view.settings);
            }
            "player-screen-end-full" => view.debrief.sample(&g),
            "player-screen-lost" => g.hp = 0.,
            "player-fov-75" => (0..10).for_each(|_| view.settings.widen(-1)),
            "player-fov-120" => (0..10).for_each(|_| view.settings.widen(1)),
            "player-hands-70" => view.settings.hands = 70,
            "player-hands-130" => view.settings.hands = 130,
            _ => {}
        }
        if stop.name.starts_with("player-small") {
            view.settings.detail = settings::Detail::Fastest;
        }
        view.settings.flashes = !stop.name.ends_with("-calm");
        let post = if stop.name.ends_with("-low") { 0 } else { post };
        targets.sharp_eyes = true;
        // `--alive` draws the third of a second before as well. Then haze, reflections and
        // edges are as calm as in play, where a single picture still shows their pattern.
        targets.lively = post != 0 && std::env::args().any(|a| a == "--alive");
        let (mut w, mut h) = (0, 0);
        SDL_GL_GetDrawableSize(win, &mut w, &mut h);
        for _ in 0..if targets.lively { 20 } else { 0 } {
            (0..2).for_each(|_| g.tick(1. / 120., &[0; 512]));
            stand(&mut g, stop.eye, stop.look_at);
            g.sounds.clear();
            draw(&mut targets, &g, &view, w, h, id, post, model, scene);
        }
        draw(&mut targets, &g, &view, w, h, id, post, model, scene);
        glFinish();
        // Again for the clock: the first frame may include uploads. `--stare=60`
        // draws more frames and gives a number to rely on.
        let frames = std::env::args().find_map(|a| a.strip_prefix("--stare=")?.parse().ok()).unwrap_or(1);
        let start = Instant::now();
        let mut processor = 0.;
        meter::switch(std::env::args().any(|a| a == "--meter"));
        for _ in 0..frames {
            let begin = Instant::now();
            draw(&mut targets, &g, &view, w, h, id, post, model, scene);
            processor += begin.elapsed().as_secs_f32() * 1000.;
            glFinish();
            meter::collect();
        }
        meter::report(stop.name);
        println!(
            "{:14} {:6.2} ms   brightness {:.3}   processor {:.2} ms",
            stop.name,
            start.elapsed().as_secs_f32() * 1000. / frames as f32,
            targets.passes.brightness(),
            processor / frames as f32
        );
        assert_eq!(glGetError(), 0, "GL error at {}", stop.name);
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        glReadPixels(0, 0, w, h, 6408, 5121, pixels.as_mut_ptr() as Ptr);
        // Broken arithmetic in a shader leaves pure black holes. Nothing in the
        // night of this city is that dark for more than a few pixels.
        let holes = pixels.chunks_exact(4).filter(|p| p[..3] == [0, 0, 0]).count();
        if holes * 400 > pixels.len() / 4 {
            println!("{:14} {holes} BLACK PIXELS", stop.name);
        }
        if g.aim && footage::Curve::wanted() {
            let aimless = Game { aim: false, ..g };
            draw(&mut targets, &aimless, &view, w, h, id, post, model, scene);
            let mut without = pixels.clone();
            glReadPixels(0, 0, w, h, 6408, 5121, without.as_mut_ptr() as Ptr);
            curve.add(&format!("{}{number}", stop.name), footage::glow(&pixels, &without));
        }
        if number.is_empty() || !footage::Curve::alone() {
            std::fs::write(format!("tour-{}{number}.rgba", stop.name), pixels).unwrap();
        }
        SDL_GL_SwapWindow(win);
    }
    curve.tell();
    portrait::capture(win, id, model, post, scene, &wanted);
    title::capture(win, id, model, post, scene, &wanted);
}
