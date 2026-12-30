//! Below the street: station, maintenance, generator hall, sump and kennel: what it looks like.
//!
//! One file per place: look_hall.rs has the machines, look_sump.rs the basin, look_station.rs the
//! platform, look_carriage.rs the train, look_camp.rs those who live there, look_works.rs the
//! corridor behind it, look_service.rs the changing room, the goods lift and the kennels. The
//! tools are in ironwork.rs, and where everything stands is in plan_under.rs and plan_works.rs.
use super::*;

#[path = "ironwork.rs"]
pub(in crate::render) mod ironwork;
#[path = "look_hall.rs"]
mod hall;
#[path = "look_sump.rs"]
mod sump;
#[path = "look_station.rs"]
mod station;
#[path = "look_carriage.rs"]
mod carriage;
#[path = "look_camp.rs"]
mod camp;
#[path = "look_works.rs"]
mod works;
#[path = "look_service.rs"]
mod service;
#[path = "look_plant.rs"]
pub mod plant;

/// The floor of the generator hall.
const HALL: [f32; 4] = [-18., 12., -56., -36.];

/// Lamps whose housing is built here and not in fixtures.rs: where their glass is. The light
/// itself begins a little in front of it, and the haze around it has to know the difference.
pub fn seat(lamp: &level::Lamp) -> Option<V> {
    use level::plans::under::{DESK_LAMP, SIGNAL_LAMP, TUNNEL_LAMP, WORK_LAMP};
    [
        (DESK_LAMP, DESK_LAMP),
        (SIGNAL_LAMP, V(-19.6, -4.78, 3.1)),
        (TUNNEL_LAMP, V(-19.5, TUNNEL_LAMP.1, TUNNEL_LAMP.2)),
        (WORK_LAMP, WORK_LAMP),
    ]
    .into_iter()
    .find_map(|(p, glass)| ((p - lamp.p).len() < 0.01).then_some(glass))
}

pub fn draws(_b: &mut Builder, _l: &Level, s: &Block) -> bool {
    if s.top() > -0.05 && s.p.1 > -0.05 {
        return false;
    }
    let inside = |r: [f32; 4]| s.p.0 > r[0] && s.p.0 < r[1] && s.p.2 > r[2] && s.p.2 < r[3];
    // Gratings and plates that lie in the floor.
    let cover = s.kind == Kind::Grid && (s.top() - level::UNDER).abs() < 0.01 && (inside(HALL) || level::plans::under::works::CHANNEL.into_iter().any(inside));
    cover || level::plans::under::own(s)
}

pub fn build(b: &mut Builder, _l: &Level) {
    hall::build(b);
    sump::build(b);
    station::build(b);
    carriage::build(b);
    camp::build(b);
    works::build(b);
    service::build(b);
}
