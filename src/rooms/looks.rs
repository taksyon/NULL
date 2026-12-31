//! What the rooms of the tower and below it look like, one file per storey.
//!
//! * `draws`: fittings.rs asks about every solid box before it draws it in the common way. The
//!   answer `true` means that the file has drawn this one itself.
//! * `build`: everything else that only has to be seen, such as cables, trims and signs.
//!
//! The tools are in carpenter.rs, and the table in look_offices.rs is a small example. Boards
//! cast their shadow by themselves. Where the boxes stand is in the file with the same name in
//! plans.rs.
use super::*;
use fittings::Builder;

#[path = "doorways.rs"]
pub(super) mod doorways;
mod release;
/// The grand piano. Its keys move, so hall.rs asks for them in every picture.
pub(super) mod grand;
pub(super) mod tube;
pub(super) mod dial;
#[path = "look_lobby.rs"]
mod lobby;
#[path = "look_offices.rs"]
mod offices;
#[path = "office_kit.rs"]
mod office_kit;
#[path = "look_labs.rs"]
mod labs;
#[path = "look_archive.rs"]
mod archive;
#[path = "look_garden.rs"]
mod garden;
#[path = "look_penthouse.rs"]
mod penthouse;
#[path = "look_roof.rs"]
mod roof;
#[path = "look_vault.rs"]
mod vault;
#[path = "look_under.rs"]
pub(super) mod under;
#[path = "joinery.rs"]
mod joinery;
#[path = "parts.rs"]
mod parts;
#[path = "labware.rs"]
mod labware;
#[path = "serverware.rs"]
mod serverware;
#[path = "custody.rs"]
mod custody;
#[path = "passages.rs"]
mod passages;
#[path = "stores.rs"]
mod stores;
#[path = "tree.rs"]
mod tree;
#[path = "airy.rs"]
mod airy;
#[path = "overhead.rs"]
mod overhead;
#[path = "stemware.rs"]
mod stemware;
pub(super) use stemware::{Glasses, VESSEL};

/// Draw one solid box of the level, if one of the files has its own idea of it.
pub(super) fn draws(b: &mut Builder, l: &Level, s: &Block) -> bool {
    lobby::draws(b, l, s)
        || offices::draws(b, l, s)
        || labs::draws(b, l, s)
        || archive::draws(b, l, s)
        || garden::draws(b, l, s)
        || penthouse::draws(b, l, s)
        || roof::draws(b, l, s)
        || vault::draws(b, l, s)
        || under::draws(b, l, s)
}

/// The copiers of the back rooms (outfit.rs).
pub(super) fn copier(b: &mut Builder, foot: V, turn: f32) {
    office_kit::copier(&mut carpenter::Bench::new(b, foot, turn));
}

/// The handrails of the back stairs, one storey of them (fittings.rs).
pub(super) use lobby::handrails;

/// Are the vending machines models? Without the packed files outfit.rs builds simpler ones.
pub(super) fn vendors() -> bool {
    !std::env::args().any(|s| s == "--procedural") && assets::complete() && assets::has("extra-ground.ncl")
}

/// Are there plates, light boxes and boards that say where one is? Without the packed files
/// fittings.rs writes the names of the rooms on the walls instead, in letters of light.
pub(super) fn signs() -> bool {
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| vendors() && assets::lists("extra-ground.ncl", "flag_lift"))
}

/// The end of a rolling shelf that faces the door, `deep` metres wide.
pub(super) fn shelf_end(b: &mut Builder, foot: V, turn: f32, deep: f32) {
    office_kit::shelf_end(&mut carpenter::Bench::new(b, foot, turn), deep);
}

/// Lamps whose housing one of the files builds itself. fittings.rs leaves them alone.
pub(super) fn houses(lamp: &level::Lamp) -> bool {
    garden::houses(lamp) || penthouse::houses(lamp) || roof::houses(lamp) || vault::houses(lamp) || under::seat(lamp).is_some()
}

/// Open flames that belong to a room. They move, so hall.rs asks for them in every picture.
pub(super) fn fires(g: &Game, camera: &hall::Camera, batch: &mut geometry::Batch) {
    penthouse::fires(g, camera, batch);
}

/// The door of the vault. It moves, so hall.rs draws it, but only the side that shows. And the
/// lines of light on the front of the tower.
pub(super) use vault::{gate, ledge, Side};

/// Everything without a box of its own.
pub(super) fn build(b: &mut Builder, l: &Level) {
    doorways::build(b, l);
    release::build(b, l);
    lobby::build(b, l);
    offices::build(b, l);
    labs::build(b, l);
    archive::build(b, l);
    garden::build(b, l);
    penthouse::build(b, l);
    roof::build(b, l);
    vault::build(b, l);
    under::build(b, l);
}

/// Tell the light what a thing is that it can shine through. `false`: it is as good as a box.
pub(super) fn airy(b: &mut Builder, thing: &clutter::Thing) -> bool {
    airy::shade(b, thing)
}

/// Server cabinets that belong to no storey in particular.
pub(super) fn servers(b: &mut Builder, l: &Level, low: V, high: V) {
    stores::servers(b, l, low, high);
}

/// The Memory Tree in the atrium, and the short one upstairs.
pub(super) fn trunk(b: &mut Builder, low: V, high: V) {
    tree::trunk(b, low, high);
}
/// Everything around the edges and below the platforms of the Memory Tree.
pub(super) fn branches(b: &mut Builder) {
    tree::branches(b);
}

/// Where a book lies that is laid on top of a row of the director's library, see
/// `on_the_row` in look_penthouse.rs.
pub fn book_on_the_row(at: V, wide: f32, thick: f32, long: f32) -> Option<V> {
    penthouse::on_the_row(at, wide, thick, long)
}
