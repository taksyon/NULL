//! What stands where in the rooms of the tower and below it, one file per storey.
//!
//! level.rs builds the walls and puts plain boxes where large furniture stands. The files in
//! here make real places out of that, in two steps:
//!
//! * `change`: solid things and lamps. Move boxes, take some away, add others. This happens
//!   before anybody works out where people can walk.
//! * `furnish`: photographed things from clutter.rs, standing or lying on whatever is there.
//!
//! What the boxes look like is in the file with the same name in looks.rs.
use super::*;

#[path = "plan_lobby.rs"]
mod lobby;
#[path = "plan_offices.rs"]
mod offices;
#[path = "plan_labs.rs"]
mod labs;
#[path = "plan_archive.rs"]
mod archive;
#[path = "plan_garden.rs"]
pub mod garden;
#[path = "plan_penthouse.rs"]
pub mod penthouse;
#[path = "plan_under.rs"]
pub mod under;
#[path = "plan_upper.rs"]
pub mod upper;
#[path = "gear.rs"]
pub mod gear;
#[path = "soffits.rs"]
pub mod soffits;
#[path = "snapped.rs"]
pub mod snapped;

/// Solid things and lamps.
pub fn change(l: &mut Level) {
    lobby::change(l);
    offices::change(l);
    labs::change(l);
    archive::change(l);
    garden::change(l);
    penthouse::change(l);
    under::change(l);
    upper::change(l);
}

/// Things people have left behind.
pub fn furnish(l: &mut Level) {
    lobby::furnish(l);
    offices::furnish(l);
    labs::furnish(l);
    archive::furnish(l);
    garden::furnish(l);
    penthouse::furnish(l);
    under::furnish(l);
    upper::furnish(l);
}
