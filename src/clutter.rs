//! What people leave lying around: bins, boxes, tools, coffee, paperwork.
//!
//! This file knows what exists and where it stands. The big things are solid, so
//! they also work as cover. The small ones are only there to be looked at. The
//! models are drawn by litter.rs.
//!
//! Every entry in the lists below is `(item, x, z, direction)`. Heights are found
//! by letting the thing drop onto whatever is below it, and furniture slides back
//! until it touches the wall behind it. So the lists stay short, and nothing
//! floats when a desk moves. The tests at the bottom check that nothing overlaps.
//!
//! Three kinds of things are added without a list: goods on every shelf, plants
//! in every planter, and real chairs, desks and beds in place of the plain boxes
//! that level.rs uses for them.
use super::*;

/// Which way something faces, in degrees around the vertical axis.
const S: f32 = 0.;
const E: f32 = 90.;
const N: f32 = 180.;
const W: f32 = -90.;

/// How something is put into the world.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rest {
    /// Dropped onto the floor, a desk or the pile below.
    Loose,
    /// Also slides back against the wall behind it.
    Backed,
    /// Hangs on the wall behind it, this far above the floor.
    Hung(f32),
    /// Spread out on the floor. Furniture stands on top of it.
    Flat,
}

macro_rules! items {
    ($($name:ident $file:literal [$x:literal $y:literal $z:literal] $rest:expr, $solid:literal;)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum Piece { $($name),* }
        impl Piece {
            pub const ALL: &'static [Piece] = &[$(Piece::$name),*];
            /// Name inside packed/clutter.ncl or one of the packed/extra-*.ncl.
            pub fn name(self) -> &'static str {
                match self { $(Piece::$name => $file),* }
            }
            /// Width, height and depth in metres when it faces south.
            pub fn size(self) -> V {
                match self { $(Piece::$name => V($x, $y, $z)),* }
            }
            pub fn rest(self) -> Rest {
                match self { $(Piece::$name => $rest),* }
            }
            /// Does it stop people, bullets and eyes?
            pub fn solid(self) -> bool {
                match self { $(Piece::$name => $solid),* }
            }
        }
    };
}
items! {
    Can "can" [0.65 0.91 0.55] Rest::Loose, true;
    Bag "bag" [0.53 0.58 0.47] Rest::Loose, false;
    Carton "box" [0.39 0.35 0.52] Rest::Loose, false;
    Tyre "tyre" [0.61 0.61 0.17] Rest::Loose, false;
    Aircon "aircon" [0.80 0.93 0.38] Rest::Hung(2.7), false;
    Barrier "barrier" [1.55 0.83 0.64] Rest::Loose, true;
    Utility "utility" [0.53 1.13 0.44] Rest::Backed, true;
    Cabinet "cabinet" [0.93 1.13 0.44] Rest::Backed, true;
    Crate "crate" [0.51 0.26 0.41] Rest::Loose, false;
    Chest "chest" [1.25 0.47 0.53] Rest::Loose, true;
    Shelves "shelves" [1.11 2.15 0.51] Rest::Backed, true;
    Rack "rack" [0.92 1.91 0.61] Rest::Backed, true;
    Toolcart "toolcart" [1.28 0.97 0.76] Rest::Loose, true;
    Handtruck "handtruck" [0.60 1.41 0.70] Rest::Loose, false;
    Propane "propane" [0.34 0.56 0.34] Rest::Loose, false;
    Cement "cement" [0.47 0.19 0.71] Rest::Loose, false;
    Tub "tub" [0.46 0.42 0.64] Rest::Loose, false;
    Toolbox "toolbox" [0.41 0.31 0.28] Rest::Loose, false;
    Jerrycan "jerrycan" [0.37 0.51 0.18] Rest::Loose, false;
    Spray "spray" [0.20 0.22 0.08] Rest::Loose, false;
    Powerbox "powerbox" [0.47 0.51 0.40] Rest::Hung(1.5), false;
    Laptop "laptop" [0.66 0.55 0.49] Rest::Loose, false;
    Clipboard "clipboard" [0.23 0.05 0.34] Rest::Loose, false;
    Binder "binder" [0.18 0.03 0.21] Rest::Loose, false;
    Notebook "notebook" [0.37 0.02 0.21] Rest::Loose, false;
    Papers "papers" [0.52 0.02 0.65] Rest::Loose, false;
    Lamp "lamp" [0.21 0.90 0.62] Rest::Loose, false;
    Thermos "thermos" [0.15 0.31 0.11] Rest::Loose, false;
    Kettle "kettle" [0.33 0.31 0.25] Rest::Loose, false;
    Clock "clock" [0.33 0.33 0.04] Rest::Hung(2.4), false;
    Screen "screen" [1.10 1.80 0.92] Rest::Loose, true;
    Drawers "drawers" [1.15 1.88 0.49] Rest::Backed, true;
    Coffee "coffee" [2.17 1.72 1.08] Rest::Loose, true;
    Wetfloor "wetfloor" [0.30 0.64 0.36] Rest::Loose, false;
    Extinguisher "extinguisher" [0.28 0.67 0.37] Rest::Backed, false;
    Firealarm "firealarm" [0.11 0.15 0.03] Rest::Hung(1.5), false;
    Microscope "microscope" [0.22 0.47 0.50] Rest::Loose, false;
    Medkit "medkit" [0.53 0.10 0.36] Rest::Loose, false;
    Wheelchair "wheelchair" [0.83 1.11 1.10] Rest::Loose, false;
    Meter "meter" [0.22 0.28 0.21] Rest::Loose, false;
    Circuit "circuit" [0.41 0.08 0.40] Rest::Loose, false;
    Sofa "sofa" [1.81 0.71 0.82] Rest::Backed, true;
    Armchair "armchair" [0.83 1.03 0.99] Rest::Loose, true;
    Table "table" [0.61 0.40 1.21] Rest::Loose, true;
    Ottoman "ottoman" [0.89 0.63 0.63] Rest::Loose, true;
    Bust "bust" [0.28 0.52 0.31] Rest::Loose, false;
    Vase "vase" [0.21 0.41 0.21] Rest::Loose, false;
    Urn "urn" [0.22 0.54 0.22] Rest::Loose, false;
    Portrait "portrait" [0.60 0.85 0.02] Rest::Hung(1.75), false;
    Landscape "landscape" [0.76 0.51 0.04] Rest::Hung(1.75), false;
    Picture "picture" [0.39 0.51 0.03] Rest::Hung(1.75), false;
    Chair "chair" [0.57 1.02 0.69] Rest::Loose, false;
    Stool "stool" [0.33 0.82 0.33] Rest::Loose, false;
    Barstool "barstool" [0.47 1.02 0.48] Rest::Loose, false;
    Dining "dining" [0.44 0.97 0.59] Rest::Loose, false;
    Lounge "lounge" [1.01 1.18 1.20] Rest::Loose, true;
    Barber "barber" [0.77 1.50 1.34] Rest::Loose, true;
    Monobloc "monobloc" [0.65 0.89 0.64] Rest::Loose, false;
    Bedframe "bedframe" [0.90 1.21 2.00] Rest::Loose, false;
    Bureau "desk" [1.90 0.76 0.91] Rest::Loose, false;
    Crt "crt" [0.41 0.42 0.36] Rest::Loose, false;
    Television "television" [0.61 0.47 0.47] Rest::Loose, false;
    Camera "camera" [0.22 0.31 0.60] Rest::Hung(3.2), false;
    Cart "cart" [1.29 1.11 0.89] Rest::Loose, true;
    Drill "drill" [0.28 1.06 0.52] Rest::Loose, false;
    Hydrant "hydrant" [0.28 0.81 0.32] Rest::Loose, false;
    TreeA "tree_a" [1.21 2.19 1.15] Rest::Loose, false;
    TreeB "tree_b" [1.42 1.68 1.35] Rest::Loose, false;
    FernA "fern_a" [1.00 0.44 0.90] Rest::Loose, false;
    FernB "fern_b" [0.88 0.36 0.78] Rest::Loose, false;
    Broadleaf "broadleaf" [0.67 0.47 0.59] Rest::Loose, false;
    Anthurium "anthurium" [0.84 0.52 0.63] Rest::Loose, false;
    Potplant "potplant" [0.70 0.85 0.67] Rest::Loose, false;
    Statue "statue" [1.47 1.74 1.56] Rest::Loose, true;
    Tallclock "tallclock" [0.63 2.19 0.43] Rest::Backed, true;
    Mirror "mirror" [0.78 1.19 0.04] Rest::Hung(1.78), false;
    Chess "chess" [0.55 0.11 0.55] Rest::Loose, false;
    Horse "horse" [0.21 0.42 0.33] Rest::Loose, false;
    Shark "shark" [0.35 0.43 0.76] Rest::Loose, false;
    Commode "commode" [1.20 1.21 0.58] Rest::Backed, true;
    Candles "candles" [0.10 0.35 0.10] Rest::Loose, false;
    Photo "photo" [0.10 0.25 0.20] Rest::Loose, false;
    Pillows "pillows" [0.94 0.45 0.45] Rest::Loose, false;
    Sidetable "sidetable" [0.55 0.55 0.45] Rest::Loose, false;
    Suitcase "suitcase" [0.69 0.57 0.24] Rest::Loose, false;
    SuitcaseB "suitcase_b" [0.69 0.57 0.24] Rest::Loose, false;
    Bookshelf "bookshelf" [1.37 2.06 0.58] Rest::Backed, true;
    Gasmask "gasmask" [0.21 1.13 0.31] Rest::Loose, false;
    Boots "boots" [0.29 0.37 0.27] Rest::Loose, false;
    Alarm "alarm" [0.13 0.17 0.06] Rest::Loose, false;
    Cat "cat" [0.15 0.28 0.25] Rest::Loose, false;
    Duck "duck" [0.21 0.29 0.30] Rest::Loose, false;
    Mousetrap "mousetrap" [0.05 0.02 0.10] Rest::Loose, false;
    Rat "rat" [0.07 0.07 0.33] Rest::Loose, false;
    Grandbed "bed" [2.27 1.12 2.57] Rest::Loose, false;
    Blanket "blanket" [1.07 0.48 1.81] Rest::Loose, false;
    Curtain "curtain" [0.91 3.63 0.23] Rest::Hung(1.84), false;
    RugRed "rug_red" [3.30 0.05 2.20] Rest::Flat, false;
    RugLong "rug_long" [1.00 0.01 4.40] Rest::Flat, false;
    RugGrey "rug_grey" [3.80 0.03 2.80] Rest::Flat, false;
    Doormat "mat" [3.00 0.01 1.90] Rest::Flat, false;
    // Outdoors, and in poorer homes.
    Car "car" [1.79 1.41 4.38] Rest::Loose, true;
    Payphone "payphone" [0.40 0.74 0.30] Rest::Hung(1.45), false;
    Stove "stove" [0.59 0.86 0.59] Rest::Loose, true;
    Picnic "picnic" [1.93 0.64 2.60] Rest::Loose, true;
    Daybed "daybed" [1.97 1.13 0.85] Rest::Backed, true;
    Floodlight "floodlight" [0.77 1.73 0.76] Rest::Loose, false;
    Cooker "cooker" [0.50 0.86 0.65] Rest::Backed, true;
    Microwave "microwave" [0.59 0.29 0.41] Rest::Loose, false;
    Toolchest "toolchest" [0.69 0.65 0.41] Rest::Loose, true;
    Compressor "compressor" [0.51 1.00 1.42] Rest::Loose, true;
    Boombox "boombox" [0.72 0.47 0.19] Rest::Loose, false;
    Register "register" [0.48 0.50 0.50] Rest::Loose, false;
    Teaset "teaset" [0.83 0.15 0.43] Rest::Loose, false;
    Food "food" [0.52 0.24 0.11] Rest::Loose, false;
    Books "encyclopedia" [0.55 0.24 0.16] Rest::Loose, false;
    Photocamera "photocamera" [0.15 0.08 0.09] Rest::Loose, false;
    Cassette "cassette" [0.13 0.24 0.05] Rest::Loose, false;
    Megaphone "megaphone" [0.37 0.30 0.23] Rest::Loose, false;
    Searchlight "searchlight" [0.17 0.18 0.25] Rest::Loose, false;
    Manhole "manhole" [0.69 0.07 0.69] Rest::Flat, false;
    Ladder "ladder" [0.96 1.33 0.50] Rest::Loose, false;
    Dartboard "dartboard" [0.45 0.45 0.04] Rest::Hung(1.73), false;
    Folding "folding" [1.42 1.76 0.41] Rest::Loose, true;
    Island "p_island" [1.99 1.30 0.06] Rest::Hung(1.95), false;
    Socrates "p_socrates" [2.10 1.48 0.06] Rest::Hung(1.95), false;
    Fortune "p_fortune" [1.46 1.24 0.06] Rest::Hung(1.9), false;
    Wheat "p_wheat" [1.52 1.23 0.06] Rest::Hung(1.9), false;
    Moon "p_moon" [0.98 0.82 0.05] Rest::Hung(1.85), false;
    Quill "p_quill" [0.78 0.58 0.04] Rest::Hung(1.75), false;
    Strandgade "p_strandgade" [0.94 0.78 0.05] Rest::Hung(1.75), false;
    Rembrandt "p_rembrandt" [0.85 0.98 0.05] Rest::Hung(1.8), false;
    Toledo "p_toledo" [1.30 1.42 0.06] Rest::Hung(1.9), false;
    Vanitas "p_vanitas" [0.73 1.01 0.05] Rest::Hung(1.8), false;
    Pareja "p_pareja" [0.88 0.99 0.05] Rest::Hung(1.8), false;
    SellMemory "sell_memory" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    ForgetMore "forget_more" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    Remembers "voss_remembers" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    Missing "missing" [0.62 0.93 0.01] Rest::Hung(1.6), false;
    Curfew "curfew" [0.62 0.93 0.01] Rest::Hung(1.7), false;
    LiveTwice "live_twice" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    Recall "recall" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    Employee "employee" [0.62 0.93 0.01] Rest::Hung(1.7), false;
    Danger "danger" [0.62 0.93 0.01] Rest::Hung(1.7), false;
    Consent "consent" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    WeKeep "we_keep" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    LostCat "lost_cat" [0.62 0.93 0.01] Rest::Hung(1.55), false;
    TagRemember "g_remember" [2.70 1.80 0.01] Rest::Hung(1.7), false;
    TagNull "g_null" [2.70 1.80 0.01] Rest::Hung(1.6), false;
    TagWho "g_who" [2.70 1.80 0.01] Rest::Hung(1.6), false;
    TagEye "g_eye" [2.70 1.80 0.01] Rest::Hung(1.7), false;
    TagKept "g_kept" [2.70 1.80 0.01] Rest::Hung(1.6), false;
    TagUp "g_look_up" [2.70 1.80 0.01] Rest::Hung(1.6), false;
    // More furniture, each part from a file of its own (tools/extras.py).
    // extra-ground.ncl: lobby, security office, cafe and offices.
    Taskchair "taskchair" [0.61 1.03 0.64] Rest::Loose, false;
    Execchair "execchair" [0.66 1.15 0.74] Rest::Loose, false;
    ClerkChair "clerk_chair" [0.55 0.91 0.53] Rest::Loose, false;
    PlainChair "plain_chair" [0.65 0.96 0.65] Rest::Loose, false;
    GuestChair "guest_chair" [0.59 0.91 0.67] Rest::Loose, false;
    CafeChair "cafe_chair" [0.54 0.84 0.66] Rest::Loose, false;
    CafeStool "cafe_stool" [0.45 0.61 0.45] Rest::Loose, false;
    ClubSofa "club_sofa" [1.73 0.89 0.83] Rest::Loose, false;
    LoungeLamp "lounge_lamp" [0.47 1.47 0.23] Rest::Loose, false;
    StoneLamp "stone_lamp" [0.29 0.41 0.18] Rest::Loose, false;
    BankerLamp "banker_lamp" [0.26 0.34 0.24] Rest::Loose, false;
    ArmLamp "arm_lamp" [0.19 0.49 0.57] Rest::Loose, false;
    SlimBin "slim_bin" [0.56 0.76 0.28] Rest::Loose, false;
    DeskBin "desk_bin" [0.30 0.31 0.21] Rest::Loose, false;
    RollingFile "rolling_file" [0.40 0.45 0.50] Rest::Loose, false;
    Shredder "shredder" [0.31 0.42 0.24] Rest::Loose, false;
    // Everything on wheels (tools/shape_ground.py): a trolley with paper and one with dishes, the
    // stretcher from the laboratories, a stand with an empty bag, and a sack of dirty clothes.
    ServiceCart "service_cart" [0.52 0.88 1.02] Rest::Loose, false;
    ServiceCartB "service_cart_b" [0.53 0.95 1.00] Rest::Loose, false;
    Gurney "gurney" [0.75 1.05 2.07] Rest::Loose, false;
    DripStand "drip_stand" [0.50 1.86 0.52] Rest::Loose, false;
    Laundry "laundry" [0.75 1.10 1.01] Rest::Loose, true;
    StepLadder "step_ladder" [0.45 1.43 0.83] Rest::Loose, false;
    CoatHooks "coat_hooks" [0.57 0.12 0.07] Rest::Hung(1.7), false;
    LaptopBag "laptop_bag" [0.43 0.33 0.12] Rest::Loose, false;
    Pens "pens" [0.30 0.16 0.08] Rest::Loose, false;
    Stapler "stapler" [0.21 0.10 0.05] Rest::Loose, false;
    OfficeTree "office_tree" [0.59 1.34 0.63] Rest::Loose, false;
    Cactus "cactus" [0.17 0.27 0.18] Rest::Loose, false;
    // Our own drawings (tools/shape_ground.py). The first four are whole desks full of work.
    DeskA "desk_a" [1.60 0.54 0.71] Rest::Loose, false;
    DeskB "desk_b" [1.84 0.54 0.77] Rest::Loose, false;
    DeskC "desk_c" [1.62 0.54 0.81] Rest::Loose, false;
    DeskD "desk_d" [1.45 0.53 0.75] Rest::Loose, false;
    PinnedA "pinned_a" [1.50 0.33 0.03] Rest::Hung(1.2), false;
    PinnedB "pinned_b" [1.45 0.37 0.03] Rest::Hung(1.2), false;
    PinnedC "pinned_c" [1.04 0.33 0.04] Rest::Hung(1.2), false;
    WhiteBoard "white_board" [2.25 1.07 0.09] Rest::Hung(1.55), false;
    CorkBoard "cork_board" [1.28 0.90 0.02] Rest::Hung(1.55), false;
    FloorDirectory "floor_directory" [0.66 1.42 0.04] Rest::Hung(1.5), false;
    MenuBoard "menu_board" [2.04 0.80 0.09] Rest::Hung(2.25), false;
    ExitBox "exit_box" [0.38 0.50 0.07] Rest::Hung(3.05), false;
    FirePlan "fire_plan" [0.44 0.32 0.01] Rest::Hung(1.55), false;
    PaperBroken "paper_broken" [0.30 0.21 0.03] Rest::Hung(1.4), false;
    VaultWall "vault_wall" [1.48 2.29 0.26] Rest::Hung(1.32), false;
    LockerRow "locker_row" [1.54 1.93 0.68] Rest::Backed, true;
    CameraWall "camera_wall" [2.50 1.71 0.15] Rest::Hung(1.78), false;
    XrayScreen "xray_screen" [0.44 0.39 0.24] Rest::Loose, false;
    Magazines "magazines" [0.86 0.03 0.46] Rest::Loose, false;
    Forms "forms" [0.76 0.23 0.34] Rest::Loose, false;
    SteelLogo "steel_logo" [1.55 0.30 0.02] Rest::Hung(0.62), false;
    SignClients "sign_clients" [0.61 0.19 0.01] Rest::Hung(1.9), false;
    SignDonors "sign_donors" [0.61 0.19 0.01] Rest::Hung(1.9), false;
    SignStaff "sign_staff" [0.35 0.11 0.01] Rest::Hung(1.6), false;
    SignArmoury "sign_armoury" [0.37 0.19 0.01] Rest::Hung(1.9), false;
    SignVaults "sign_vaults" [0.61 0.19 0.01] Rest::Hung(2.62), false;
    SignXray "sign_xray" [0.15 0.15 0.01] Rest::Hung(1.), false;
    DeskE "desk_e" [1.63 0.43 0.72] Rest::Loose, false;
    DeskF "desk_f" [1.41 0.50 0.84] Rest::Loose, false;
    MeetingSet "meeting_set" [0.98 0.10 1.22] Rest::Loose, false;
    Reams "reams" [0.47 0.21 0.32] Rest::Loose, false;
    // Two metres of binders and boxes on five boards, for the shelves of the archive.
    FilesA "files_a" [1.98 2.02 0.34] Rest::Loose, false;
    FilesB "files_b" [1.95 2.02 0.34] Rest::Loose, false;
    FilesC "files_c" [1.98 2.02 0.34] Rest::Loose, false;
    Shred "shred" [1.71 0.83 0.91] Rest::Loose, false;
    CardA "card_a" [0.27 0.18 0.01] Rest::Hung(1.66), false;
    CardB "card_b" [0.27 0.18 0.01] Rest::Hung(1.66), false;
    CardC "card_c" [0.27 0.18 0.01] Rest::Hung(1.66), false;
    CoatDark "coat_dark" [0.51 1.03 0.18] Rest::Hung(1.14), false;
    CoatTan "coat_tan" [0.51 1.03 0.18] Rest::Hung(1.14), false;
    // The light box over the gates, a banner, and the machines one reports to.
    LaneSign "lane_sign" [5.28 0.48 0.20] Rest::Hung(2.5), false;
    RollUp "roll_up" [0.88 2.10 0.34] Rest::Loose, true;
    Kiosk "kiosk" [0.46 1.26 0.40] Rest::Loose, true;
    KioskDead "kiosk_dead" [0.46 1.26 0.40] Rest::Loose, true;
    MarkWait "mark_wait" [0.46 0.004 0.46] Rest::Flat, false;
    MarkScuffs "mark_scuffs" [1.50 0.004 0.76] Rest::Flat, false;
    MarkTape "mark_tape" [1.00 0.004 0.77] Rest::Flat, false;
    MarkRings "mark_rings" [0.80 0.004 0.78] Rest::Flat, false;
    MarkMend "mark_mend" [0.46 0.004 0.44] Rest::Flat, false;
    MarkCrackA "mark_crack_a" [1.50 0.004 0.35] Rest::Flat, false;
    MarkGone "mark_gone" [0.86 0.66 0.004] Rest::Hung(1.6), false;
    OldLobby "old_lobby" [0.77 0.42 0.03] Rest::Hung(1.6), false;
    OldStreet "old_street" [0.77 0.42 0.03] Rest::Hung(1.6), false;
    MarkCrackB "mark_crack_b" [0.95 0.004 0.77] Rest::Flat, false;
    VendorSlake "vendor_slake" [1.06 1.86 0.84] Rest::Loose, false;
    VendorMnemo "vendor_mnemo" [1.06 1.86 0.84] Rest::Loose, false;
    VendorSlakeLit "vendor_slake_lit" [0.90 1.37 0.49] Rest::Hung(0.), false;
    VendorMnemoLit "vendor_mnemo_lit" [0.90 1.37 0.49] Rest::Hung(0.), false;
    // Leaves of doors (tools/shape_doors.py). rooms/doorways.rs moves them, no list has them.
    DoorPlant "door_plant" [1.59 2.48 0.11] Rest::Hung(0.), false;
    DoorPlantB "door_plant_b" [1.59 2.48 0.11] Rest::Hung(0.), false;
    DoorOffice "door_office" [1.59 2.46 0.07] Rest::Hung(0.), false;
    DoorOfficeB "door_office_b" [1.59 2.46 0.07] Rest::Hung(0.), false;
    DoorFront "door_front" [0.97 2.87 0.06] Rest::Hung(0.), false;
    DoorFrontB "door_front_b" [0.95 2.87 0.04] Rest::Hung(0.), false;
    DoorFrontC "door_front_c" [0.95 2.87 0.04] Rest::Hung(0.), false;
    DoorLift "door_lift" [0.81 2.46 0.03] Rest::Hung(0.), false;
    DoorLiftB "door_lift_b" [0.80 2.46 0.03] Rest::Hung(0.), false;
    // The way through the house (tools/shape_ground.py): plates beside doors, light boxes on
    // brackets, the board of the donors, and the number of a storey as high as a man.
    Plate01 "plate_01" [0.17 0.24 0.01] Rest::Hung(1.52), false;
    Plate02 "plate_02" [0.17 0.24 0.01] Rest::Hung(1.52), false;
    Plate03 "plate_03" [0.17 0.24 0.01] Rest::Hung(1.52), false;
    Plate04 "plate_04" [0.17 0.24 0.01] Rest::Hung(1.52), false;
    Plate05 "plate_05" [0.17 0.24 0.01] Rest::Hung(1.52), false;
    Plate11 "plate_11" [0.17 0.24 0.01] Rest::Hung(1.52), false;
    Plate12 "plate_12" [0.17 0.24 0.01] Rest::Hung(1.52), false;
    Plate13 "plate_13" [0.17 0.24 0.01] Rest::Hung(1.52), false;
    Plate14 "plate_14" [0.17 0.24 0.01] Rest::Hung(1.52), false;
    Plate15 "plate_15" [0.17 0.24 0.01] Rest::Hung(1.52), false;
    Plate16 "plate_16" [0.17 0.24 0.01] Rest::Hung(1.52), false;
    FlagStair "flag_stair" [0.09 0.33 0.60] Rest::Hung(2.5), false;
    FlagLift "flag_lift" [0.09 0.33 0.60] Rest::Hung(2.5), false;
    FlagLockers "flag_lockers" [0.09 0.33 0.60] Rest::Hung(2.5), false;
    FlagStore "flag_store" [0.09 0.33 0.60] Rest::Hung(2.5), false;
    FlagPrint "flag_print" [0.09 0.33 0.60] Rest::Hung(2.5), false;
    FlagRecords "flag_records" [0.09 0.33 0.60] Rest::Hung(2.5), false;
    FlagMeeting "flag_meeting" [0.09 0.33 0.60] Rest::Hung(2.5), false;
    OverSecurity "over_security" [0.91 0.49 0.08] Rest::Hung(2.9), false;
    CrossSign "cross_sign" [1.73 1.75 0.10] Rest::Hung(2.68), false;
    QueueBoard "queue_board" [1.08 0.53 0.09] Rest::Hung(2.4), false;
    Storey0 "storey_0" [1.03 1.90 0.004] Rest::Hung(1.6), false;
    Storey1 "storey_1" [0.65 1.90 0.004] Rest::Hung(1.6), false;
    // Four boards of clothes for the guards, for the shelves in their locker room.
    LinenA "linen_a" [1.17 1.75 0.64] Rest::Loose, false;
    LinenB "linen_b" [1.14 1.81 0.64] Rest::Loose, false;
    LinenC "linen_c" [1.15 1.75 0.64] Rest::Loose, false;
    // What people bring to the core, and a tree nobody waters.
    Shrine "shrine" [2.05 0.39 1.63] Rest::Loose, false;
    ShrineLit "shrine_lit" [1.36 0.09 0.56] Rest::Loose, false;
    DeadTree "dead_tree" [1.16 2.34 0.92] Rest::Loose, false;
    // The north wall of the hall (tools/shape_hall.py): machines, and the names of donors.
    NamesA "names_a" [1.57 1.57 0.04] Rest::Hung(1.6), false;
    NamesB "names_b" [1.57 1.57 0.04] Rest::Hung(1.6), false;
    NamesC "names_c" [1.57 1.57 0.04] Rest::Hung(1.6), false;
    NamesFallen "names_fallen" [0.68 0.01 0.29] Rest::Loose, false;
    NamesSlogan "names_slogan" [3.47 0.21 0.04] Rest::Hung(2.6), false;
    NamesLight "names_light" [1.91 0.10 0.34] Rest::Hung(2.95), false;
    TellerA "teller_a" [0.88 2.18 0.35] Rest::Hung(0.), false;
    TellerB "teller_b" [0.88 2.18 0.35] Rest::Hung(0.), false;
    TellerC "teller_c" [0.88 2.18 0.35] Rest::Hung(0.), false;
    TellerALit "teller_a_lit" [0.68 0.77 0.29] Rest::Hung(0.), false;
    TellerCLit "teller_c_lit" [0.68 0.77 0.29] Rest::Hung(0.), false;
    Receipts "receipts" [1.93 0.05 1.02] Rest::Loose, false;
    // extra-labs.ncl: laboratories, cells, archive and servers.
    Labstool "labstool" [0.61 0.81 0.62] Rest::Loose, false;
    Rollstool "rollstool" [0.38 0.36 0.38] Rest::Loose, false;
    Highstool "highstool" [0.61 1.08 0.62] Rest::Loose, false;
    Steelcart "steelcart" [0.72 0.78 0.37] Rest::Loose, true;
    Tubcart "tubcart" [0.88 0.82 0.42] Rest::Loose, true;
    Flatcart "flatcart" [0.49 0.88 1.06] Rest::Loose, true;
    Pedalbin "pedalbin" [0.56 0.76 0.28] Rest::Loose, false;
    Openbin "openbin" [0.39 0.52 0.29] Rest::Loose, false;
    Foldchair "foldchair" [0.48 0.77 0.58] Rest::Loose, false;
    Plainchair "plainchair" [0.52 0.75 0.45] Rest::Loose, false;
    Stepladder "stepladder" [0.42 1.23 0.69] Rest::Loose, true;
    Burner "burner" [0.14 0.17 0.14] Rest::Loose, false;
    Gallon "gallon" [0.17 0.27 0.13] Rest::Loose, false;
    Canister "canister" [0.22 0.30 0.10] Rest::Loose, false;
    Bluedrum "bluedrum" [0.49 0.88 0.48] Rest::Loose, true;
    Eye "eye" [0.17 0.29 0.55] Rest::Hung(2.75), false;
    Radio "radio" [0.57 0.43 0.41] Rest::Loose, false;
    Bigfan "bigfan" [0.59 0.60 0.47] Rest::Loose, false;
    Cordage "cordage" [2.08 0.76 0.21] Rest::Loose, false;
    Soap "soap" [0.10 0.15 0.10] Rest::Loose, false;

    // extra-top.ncl: garden, boardroom, bar and penthouse.
    Clubsofa "clubsofa" [2.35 0.98 0.97] Rest::Loose, true;
    Greenclub "greenclub" [0.83 0.92 0.92] Rest::Loose, true;
    Wingchair "wingchair" [0.69 1.05 0.91] Rest::Loose, true;
    Boardchair "boardchair" [0.83 1.13 0.82] Rest::Loose, false;
    Tuftchair "tuftchair" [0.61 1.06 0.67] Rest::Loose, false;
    Swivelchair "swivelchair" [0.73 0.92 0.75] Rest::Loose, false;
    Barseat "barseat" [0.52 0.98 0.56] Rest::Loose, false;
    Arclamp "arclamp" [0.49 1.93 1.43] Rest::Loose, false;
    Reedlamp "reedlamp" [0.31 1.50 0.30] Rest::Loose, false;
    Decolamp "decolamp" [0.32 0.61 0.32] Rest::Loose, false;
    Bankerlamp "bankerlamp" [0.26 0.34 0.24] Rest::Loose, false;
    Greenlamp "greenlamp" [0.19 0.51 0.37] Rest::Loose, false;
    Armlamp "armlamp" [0.16 0.71 0.50] Rest::Hung(1.7), false;
    Lowtable "lowtable" [1.39 0.47 0.77] Rest::Loose, true;
    Nesttables "nesttables" [0.53 0.55 0.75] Rest::Loose, false;
    Nightstand "nightstand" [0.60 0.61 0.43] Rest::Loose, false;
    Tuftbed "tuftbed" [1.71 1.44 2.37] Rest::Loose, false;
    Sideboard "sideboard" [1.57 0.94 0.50] Rest::Backed, true;
    Drinkscabinet "drinkscabinet" [1.02 0.90 0.53] Rest::Backed, true;
    Chinacabinet "chinacabinet" [2.02 2.24 0.67] Rest::Backed, true;
    Chandelier "chandelier" [0.72 1.04 0.74] Rest::Loose, false;
    RugNight "rug_night" [3.61 0.03 2.72] Rest::Flat, false;
    RugGold "rug_gold" [3.06 0.02 2.16] Rest::Flat, false;
    RugAsh "rug_ash" [3.67 0.01 2.93] Rest::Flat, false;
    RugBlood "rug_blood" [3.03 0.03 1.52] Rest::Flat, false;
    Umbrella "umbrella" [0.91 0.61 0.04] Rest::Hung(1.75), false;
    Elephant "elephant" [0.91 0.61 0.02] Rest::Hung(1.75), false;
    Whitehorse "whitehorse" [0.45 0.55 0.03] Rest::Hung(1.75), false;
    Rails "rails" [0.56 0.46 0.03] Rest::Hung(1.75), false;
    Pier "pier" [0.38 0.33 0.03] Rest::Hung(1.75), false;
    Gardenhose "gardenhose" [0.47 0.56 0.25] Rest::Hung(1.3), false;
    Wateringcan "wateringcan" [0.19 0.20 0.45] Rest::Loose, false;
    Spade "spade" [0.17 1.10 0.05] Rest::Loose, false;
    Claypot "claypot" [0.26 0.22 0.26] Rest::Loose, false;
    Compost "compost" [0.54 0.43 0.47] Rest::Loose, false;
    Woodtub "woodtub" [0.61 0.35 0.62] Rest::Loose, false;
    Copperpan "copperpan" [0.19 0.05 0.45] Rest::Loose, false;
    Copperpot "copperpot" [0.37 0.11 0.30] Rest::Loose, false;
    Goblets "goblets" [0.45 0.27 0.30] Rest::Loose, false;
    Wines "wines" [0.67 0.32 0.08] Rest::Loose, false;
    Cutboard "cutboard" [0.45 0.04 0.25] Rest::Loose, false;
    Bartrolley "bartrolley" [0.52 0.89 0.31] Rest::Loose, false;
    Blackvases "blackvases" [0.31 0.25 0.12] Rest::Loose, false;
    Mossrock "mossrock" [1.19 0.56 1.46] Rest::Loose, false;
    Mossstone "mossstone" [0.81 0.30 0.51] Rest::Loose, false;

    // extra-under.ncl: station, maintenance, generators and sump.
    DrumRed "drum_red" [0.56 0.88 0.56] Rest::Loose, true;
    DrumBlue "drum_blue" [0.49 0.88 0.48] Rest::Loose, true;
    Vice "vice" [0.20 0.29 0.40] Rest::Loose, false;
    DrillPress "drill_press" [0.35 0.90 0.60] Rest::Loose, false;
    Welder "welder" [0.84 1.56 0.65] Rest::Loose, true;
    HoseReel "hose_reel" [0.47 0.55 0.25] Rest::Hung(1.2), false;
    OilCan "oil_can" [0.27 0.24 0.10] Rest::Loose, false;
    OilTin "oil_tin" [0.11 0.21 0.15] Rest::Loose, false;
    RadioSet "radio_set" [0.57 0.43 0.41] Rest::Loose, false;
    Waders "waders" [0.29 0.37 0.27] Rest::Loose, false;
    StoreCart "store_cart" [1.60 1.38 1.10] Rest::Loose, true;
    Washtub "washtub" [0.61 0.35 0.61] Rest::Loose, false;
    StormLamp "storm_lamp" [0.12 0.29 0.10] Rest::Loose, false;
    Ukulele "ukulele" [0.18 0.53 0.05] Rest::Loose, false;
    Football "football" [0.22 0.22 0.22] Rest::Loose, false;
    PartsCrate "parts_crate" [0.82 0.26 0.98] Rest::Loose, true;
    OldCrate "old_crate" [0.82 0.35 0.41] Rest::Loose, true;
    Shutter "shutter" [1.08 2.40 0.30] Rest::Hung(1.2), false;
    SteelBench "steel_bench" [2.45 0.87 0.67] Rest::Loose, true;
    WoodBench "wood_bench" [1.16 0.89 0.50] Rest::Loose, true;
    Pot "pot" [0.26 0.18 0.18] Rest::Loose, false;
    Pan "pan" [0.19 0.05 0.45] Rest::Loose, false;
    PipeWrench "pipe_wrench" [0.08 0.40 0.03] Rest::Hung(1.7), false;
    Hammer "hammer" [0.10 0.30 0.02] Rest::Hung(1.7), false;
    Hacksaw "hacksaw" [0.50 0.11 0.03] Rest::Hung(1.7), false;
    BoltCutters "bolt_cutters" [0.15 0.80 0.04] Rest::Hung(1.7), false;
    Crowbar "crowbar" [0.13 0.56 0.04] Rest::Hung(1.7), false;
    Handsaw "handsaw" [0.63 0.16 0.03] Rest::Hung(1.7), false;
    Spanner "spanner" [0.07 0.25 0.03] Rest::Hung(1.7), false;
    Sledgehammer "sledgehammer" [0.21 1.01 0.09] Rest::Hung(1.7), false;
    Lifebuoy "lifebuoy" [0.78 0.84 0.15] Rest::Hung(1.6), false;
    Mattress "mattress" [0.90 0.20 1.90] Rest::Loose, false;
    SmallGas "small_gas" [0.41 0.64 0.40] Rest::Loose, false;
    TrayCrate "tray_crate" [0.48 0.26 0.26] Rest::Loose, false;
    RustCan "rust_can" [0.12 0.15 0.12] Rest::Loose, false;
    NameBoard "name_board" [2.70 0.46 0.02] Rest::Hung(1.95), false;
    NameLit "name_lit" [2.70 0.46 0.01] Rest::Hung(2.9), false;
    NameDrowned "name_drowned" [2.70 0.46 0.02] Rest::Hung(1.95), false;
    LineStrip "line_strip" [1.50 0.19 0.01] Rest::Hung(2.1), false;
    LineMap "line_map" [1.30 1.00 0.01] Rest::Hung(1.6), false;
    WayOut "way_out" [1.24 0.40 0.02] Rest::Hung(2.3), false;
    Blind "blind" [1.42 0.22 0.04] Rest::Hung(2.1), false;
    StaffOnly "staff_only" [0.50 0.26 0.01] Rest::Hung(1.9), false;
    LiveRail "live_rail" [0.42 0.42 0.01] Rest::Hung(1.5), false;
    TypePlate "type_plate" [0.34 0.16 0.01] Rest::Hung(1.2), false;
    Tickets "tickets" [0.88 0.17 0.01] Rest::Hung(1.9), false;
    NewsBoard "news_board" [2.20 0.28 0.02] Rest::Hung(2.4), false;
    CarNumber "car_number" [0.42 0.11 0.02] Rest::Hung(1.0), false;
    DoNotStart "do_not_start" [0.26 0.07 0.01] Rest::Hung(1.4), false;
    HighVolts "high_volts" [0.50 0.09 0.01] Rest::Hung(1.6), false;
    LayersA "layers_a" [0.90 1.27 0.06] Rest::Hung(1.6), false;
    LayersB "layers_b" [0.90 1.27 0.04] Rest::Hung(1.6), false;
    LayersC "layers_c" [0.90 1.27 0.07] Rest::Hung(1.6), false;
    Hoarding "hoarding" [3.00 1.03 0.04] Rest::Hung(1.7), false;
    ChildHouse "child_house" [0.30 0.23 0.04] Rest::Hung(1.2), false;
    ChildTrain "child_train" [0.30 0.23 0.03] Rest::Hung(1.2), false;
    ChildFace "child_face" [0.30 0.23 0.04] Rest::Hung(1.2), false;
    WaterNote "water_note" [0.30 0.23 0.03] Rest::Hung(1.4), false;
    SoupMenu "soup_menu" [0.42 0.53 0.01] Rest::Hung(0.7), false;
    Orfeo "orfeo" [2.50 0.86 0.02] Rest::Hung(0.5), false;
    TagVex "tag_vex" [0.95 0.57 0.02] Rest::Hung(1.5), false;
    TagNoah "tag_noah" [1.10 0.58 0.02] Rest::Hung(1.5), false;
    TagLuz "tag_luz" [0.75 0.60 0.02] Rest::Hung(1.5), false;
    TagZek "tag_zek" [1.05 0.71 0.02] Rest::Hung(1.5), false;
    TagMoth "tag_moth" [0.45 0.54 0.02] Rest::Hung(1.5), false;
    Chalk "chalk" [1.90 0.01 1.90] Rest::Flat, false;
    RustRun "rust_run" [0.80 1.60 0.01] Rest::Hung(1.6), false;
    LimeRun "lime_run" [0.80 1.60 0.01] Rest::Hung(1.6), false;
    Soot "soot" [2.00 2.00 0.01] Rest::Hung(1.8), false;
    DampWall "damp_wall" [2.40 2.40 0.01] Rest::Hung(1.8), false;
    DampFloor "damp_floor" [3.20 0.01 3.20] Rest::Flat, false;
    OilStain "oil_stain" [1.70 0.01 1.70] Rest::Flat, false;
    ToHall "to_hall" [2.60 0.33 0.02] Rest::Hung(2.3), false;
    ToTrain "to_train" [1.62 0.33 0.02] Rest::Hung(1.9), false;
    KeepClear "keep_clear" [1.20 0.40 0.02] Rest::Hung(0.6), false;
    Hatching "hatching" [1.86 0.01 0.35] Rest::Flat, false;
    TagSteam "tag_steam" [0.42 0.08 0.01] Rest::Hung(1.7), false;
    TagSea "tag_sea" [0.42 0.08 0.01] Rest::Hung(1.7), false;
    TagDrain "tag_drain" [0.42 0.08 0.01] Rest::Hung(1.7), false;
    ChangingRoom "changing_room" [0.64 0.12 0.01] Rest::Hung(1.9), false;
    NoticeBoard "notice_board" [0.96 0.64 0.03] Rest::Hung(1.5), false;
    Beware "beware" [0.42 0.56 0.01] Rest::Hung(1.6), false;
    TimeCards "time_cards" [0.57 0.60 0.05] Rest::Hung(1.4), false;
    WheelMarks "wheel_marks" [2.60 0.01 2.60] Rest::Flat, false;
    BootMarks "boot_marks" [0.55 0.01 1.51] Rest::Flat, false;
    ClawWall "claw_wall" [0.90 0.90 0.02] Rest::Hung(0.7), false;
    ClawFloor "claw_floor" [1.30 0.01 1.30] Rest::Flat, false;
    GoodsOnly "goods_only" [0.60 0.45 0.01] Rest::Hung(1.8), false;
    DogNames "dog_names" [0.36 0.16 0.01] Rest::Hung(1.5), false;
    WashHands "wash_hands" [0.48 0.18 0.01] Rest::Hung(1.8), false;

    // extra-street.ncl: streets, shops and homes.
    // The first ones are drawn by garage.rs, which knows wet paint and glass.
    Saloon "saloon" [1.92 1.31 4.41] Rest::Loose, false;
    Sedan "sedan" [1.92 1.34 4.87] Rest::Loose, false;
    Minivan "minivan" [2.83 1.76 4.90] Rest::Loose, false;
    Mailcar "mailcar" [1.80 1.64 3.43] Rest::Loose, false;
    Tricycle "tricycle" [1.82 1.84 3.21] Rest::Loose, false;
    Scooter "scooter" [0.65 1.07 1.68] Rest::Loose, false;
    Moped "moped" [0.66 1.08 1.72] Rest::Loose, false;
    Bicycle "bicycle" [0.58 1.03 1.82] Rest::Loose, false;
    PalletTruck "pallet_truck" [0.56 1.14 1.54] Rest::Loose, false;
    // Whole arrangements from tools/goods.py: what a shop sells, cooks with or puts outside.
    Bowls "bowls" [0.87 0.25 0.25] Rest::Loose, false;
    Sauces "sauces" [0.36 0.25 0.17] Rest::Loose, false;
    Meal "meal" [0.50 0.10 0.27] Rest::Loose, false;
    Ladles "ladles" [1.27 0.52 0.15] Rest::Hung(1.68), false;
    Pantry "pantry" [1.63 0.94 0.26] Rest::Hung(1.86), false;
    Range "range" [1.59 1.30 0.63] Rest::Backed, true;
    Gasbottles "gasbottles" [0.86 1.69 0.38] Rest::Backed, true;
    Dustbin "dustbin" [1.31 1.17 1.09] Rest::Loose, false;
    Brooms "brooms" [1.03 1.44 0.45] Rest::Backed, false;
    Menuboard "menuboard" [0.92 1.51 0.76] Rest::Loose, true;
    Plants "plants" [1.51 0.67 0.63] Rest::Loose, true;
    Umbrellas "umbrellas" [0.30 0.94 0.29] Rest::Loose, false;
    Cardboard "cardboard" [1.10 0.80 0.31] Rest::Backed, false;
    Greens "greens" [1.07 0.51 0.65] Rest::Loose, true;
    Fruit "fruit" [2.28 0.33 0.83] Rest::Loose, false;
    Empties "empties" [1.02 0.75 0.84] Rest::Loose, true;
    Radios "radios" [2.40 0.40 0.86] Rest::Loose, false;
    Handtools "handtools" [2.25 0.62 0.88] Rest::Loose, false;
    Tealeaves "tealeaves" [2.33 0.34 0.81] Rest::Loose, false;
    Oldbooks "oldbooks" [2.33 0.30 0.75] Rest::Loose, false;
    Partsrack "partsrack" [1.03 2.31 0.60] Rest::Backed, true;
    Workbench "workbench" [1.70 1.76 0.82] Rest::Backed, true;
    Notices "notices" [1.38 0.96 0.07] Rest::Hung(1.55), false;
    Oldnotices "oldnotices" [0.68 0.83 0.06] Rest::Hung(1.5), false;
    Slats "slats" [1.32 0.93 0.04] Rest::Hung(1.82), false;
    Letterboxes "letterboxes" [1.16 0.74 0.28] Rest::Hung(1.25), false;
    Meters "meters" [0.92 1.42 0.13] Rest::Hung(1.65), false;
    Bells "bells" [0.20 0.53 0.02] Rest::Hung(1.5), false;

}
use Piece::*;

/// How far a rug lifts what stands on it.
pub const PILE: f32 = 0.013;

impl Piece {
    /// Has wheels and stands outdoors: garage.rs draws it.
    pub fn rides(self) -> bool {
        matches!(self, Saloon | Sedan | Minivan | Mailcar | Tricycle | Scooter | Moped | Bicycle)
    }
    /// Sprayed onto the wall or worn into the floor, so that what is behind it shows through.
    pub fn paint(self) -> bool {
        matches!(self, TagRemember | TagNull | TagWho | TagEye | TagKept | TagUp)
            || matches!(self, Orfeo | TagVex | TagNoah | TagLuz | TagZek | TagMoth | Chalk | RustRun | LimeRun | Soot | DampWall | DampFloor | OilStain)
            || matches!(self, ToHall | ToTrain | KeepClear | Hatching | WheelMarks | BootMarks | ClawWall | ClawFloor)
            || matches!(self, MarkWait | MarkScuffs | MarkTape | MarkRings | MarkMend | MarkCrackA | MarkCrackB | MarkGone | Storey0 | Storey1)
    }
    /// Not drawn at all while its model is missing. A grey box of the same size would hide what
    /// another file builds instead (outfit.rs, fittings.rs, rooms/look_lobby.rs), or it would
    /// fill a place that is mostly air.
    pub fn no_box(self) -> bool {
        matches!(self, VendorSlake | VendorMnemo | VendorSlakeLit | VendorMnemoLit | TellerA | TellerB | TellerC | TellerALit | TellerCLit)
            || matches!(self, FlagStair | FlagLift | FlagLockers | FlagStore | FlagPrint | FlagRecords | FlagMeeting | OverSecurity | QueueBoard)
            || matches!(self, CrossSign | Shrine | ShrineLit | DeadTree | LinenA | LinenB | LinenC | Receipts | DripStand)
            || matches!(self, NamesA | NamesB | NamesC | NamesFallen | NamesSlogan | NamesLight)
    }
}

/// The files with more furniture. Each belongs to one part of the world, so that several
/// people can add to them at the same time.
pub const EXTRAS: [&str; 5] = ["ground", "labs", "top", "under", "street"];
impl Piece {
    /// Lamps that stand or hang around: between which two heights their shade glows, and in
    /// what colour. It does so while the ceiling lamps around it have power.
    pub fn shine(self) -> Option<(f32, f32, V)> {
        let warm = V(1., 0.62, 0.30);
        Some(match self {
            // Lampshades of cloth and green glass.
            LoungeLamp => (1.18, 1.46, V(1.5, 0.78, 0.36)),
            StoneLamp => (0.16, 0.4, V(1.3, 0.72, 0.34)),
            BankerLamp => (0.24, 0.32, V(0.5, 1.1, 0.6)),
            Arclamp => (1.50, 1.82, warm * 0.9),
            Reedlamp => (1.07, 1.49, warm * 0.8),
            Decolamp => (0.36, 0.61, warm * 0.8),
            Armlamp => (0.47, 0.72, warm * 0.4),
            Bankerlamp => (0.20, 0.34, V(0.10, 0.42, 0.16) * 0.55),
            // Its bulbs. What is not white hardly takes any of that light.
            Chandelier => (0.25, 0.46, warm * 4.5),
            // Below the street: a storm lamp, and two signs with a light behind them.
            StormLamp => (0.075, 0.185, V(3.4, 1.7, 0.6)),
            NameLit => (-1., 1., V(0.8, 0.72, 0.46)),
            Blind => (-1., 1., V(0.62, 0.5, 0.3)),
            // Screens show their own picture. What lies in front of them is lower.
            DeskA | DeskB | DeskC | DeskE => (0.16, 0.6, V(0.9, 1., 1.)),
            XrayScreen => (0.1, 0.4, V(0.75, 0.8, 0.8)),
            CameraWall => (-1., 1., V(0.8, 0.95, 0.95)),
            MenuBoard => (-1., 1., V(1.5, 1.1, 0.7)),
            LaneSign => (-1., 1., V(1.2, 1., 0.78)),
            Kiosk => (1.0, 1.3, V(0.9, 1., 1.)),
            ExitBox => (-0.1, 0.1, V(0.8, 1.1, 0.8)),
            FlagStair | FlagLift | FlagLockers | FlagStore | FlagPrint | FlagRecords | FlagMeeting | OverSecurity | CrossSign => (-1., 1., V(1.05, 0.9, 0.72)),
            QueueBoard => (-1., 1., V(1.5, 1.1, 0.9)),
            ShrineLit => (-1., 1., V(2.6, 1.9, 1.1)),
            TellerALit | TellerCLit => (-1., 3., V(1.1, 0.95, 0.8)),
            VendorSlakeLit => (-1., 3., V(1.5, 1.2, 0.86)),
            VendorMnemoLit => (-1., 3., V(1.1, 1.25, 1.2)),
            _ => return None,
        })
    }
    /// Many small things in one model. The box around them is mostly air, so others may stand
    /// in it: a lamp between the papers, for example.
    pub fn set(self) -> bool {
        matches!(self, DeskA | DeskB | DeskC | DeskD | DeskE | DeskF | MeetingSet | Magazines | Forms | FilesA | FilesB | FilesC | LinenA | LinenB | LinenC | Shrine)
    }
}
impl Piece {
    /// Stands on thin legs. A shadow as wide as the box around it would look like a hole.
    pub fn airy(self) -> bool {
        matches!(self, Floodlight | Ladder)
    }
    /// Hangs in a gilded frame, with a small lamp above it.
    pub fn framed(self) -> bool {
        matches!(
            self,
            Island | Socrates | Fortune | Wheat | Moon | Quill | Strandgade | Rembrandt | Toledo | Vanitas | Pareja
        )
    }
}

/// Where a thing came from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fit {
    /// From one of the lists.
    Free,
    /// Stored on a shelf of the last thing that is not.
    Stowed,
    /// Drawn in place of one of the level's boxes.
    Instead,
    /// Growing in a planter.
    Planted,
}

/// One thing in its place.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub item: Piece,
    /// Middle of the underside, or of the back for things on walls.
    pub p: V,
    /// Turn around the vertical axis in radians. 0 faces south.
    pub turn: f32,
    pub fit: Fit,
}
impl Thing {
    /// The box around it, whichever way it is turned.
    pub fn bounds(&self) -> Block {
        let (s, c) = self.turn.sin_cos();
        let size = self.item.size();
        let h = V(
            (c * size.0).abs() + (s * size.2).abs(),
            size.1,
            (s * size.0).abs() + (c * size.2).abs(),
        ) * 0.5;
        let middle = match self.item.rest() {
            // The origin is on the wall, so the body lies in front of it.
            Rest::Hung(_) => V(s, 0., c) * (size.2 * 0.5),
            _ => Y * h.1,
        };
        Block { p: self.p + middle, h, kind: Kind::Prop }
    }
}

/// Can this carry something, or have something leaning on it?
fn firm(b: &Block) -> bool {
    !matches!(b.kind, Kind::Body | Kind::Glass | Kind::Rail | Kind::Door | Kind::Vent | Kind::Lift)
}

/// Where a thing touches the ground: in the middle and near its corners.
fn feet(item: Piece, turn: f32) -> [V; 5] {
    let (s, c) = turn.sin_cos();
    let half = item.size() * 0.33;
    [(0., 0.), (1., 1.), (-1., 1.), (1., -1.), (-1., -1.)]
        .map(|(i, k)| V(c * half.0 * i + s * half.2 * k, 0., c * half.2 * k - s * half.0 * i))
}

/// Put a list of things onto the storey whose floor is at height `y`.
pub fn put(l: &mut Level, y: f32, list: &[(Piece, f32, f32, f32)]) {
    // Rugs first, then furniture, then what stands on it.
    let mut list = list.to_vec();
    list.sort_by_key(|t| if t.0.rest() == Rest::Flat { 0 } else { 2 - t.0.solid() as u8 });
    for (item, x, z, degrees) in list {
        let above = match item.rest() {
            Rest::Hung(h) => h,
            _ => 0.,
        };
        place(l, item, V(x, y + above, z), degrees, 1.6);
    }
}

/// Marks on the floor, which take no room: (which one, x, z, turned by how many degrees). The top
/// of the drawing points north.
pub fn mark(l: &mut Level, y: f32, list: &[(Piece, f32, f32, f32)]) {
    l.things.extend(list.iter().map(|&(item, x, z, deg)| Thing { item, p: V(x, y, z), turn: deg.to_radians(), fit: Fit::Stowed }));
}

/// Hang things on the wall behind them, at a height of one's own choice: (thing, x, z, height
/// of its middle above the floor, direction).
pub fn hang(l: &mut Level, y: f32, list: &[(Piece, f32, f32, f32, f32)]) {
    for &(item, x, z, above, degrees) in list {
        place(l, item, V(x, y + above, z), degrees, 1.6);
    }
}

/// Put one thing onto a board of a shelf. Unlike in the lists above, what lies on
/// the next board, a metre higher, does not count.
pub fn shelve(l: &mut Level, item: Piece, at: V, degrees: f32) {
    place(l, item, at, degrees, 1.);
}

/// Put a thing at a point, or onto the highest thing there that is less than
/// `reach` above it.
fn place(l: &mut Level, item: Piece, at: V, degrees: f32, reach: f32) {
    let turn = degrees.to_radians();
    let size = item.size();
    let mut p = at;
    // Slide back to the wall.
    if matches!(item.rest(), Rest::Backed | Rest::Hung(_)) {
        let back = V(turn.sin(), 0., turn.cos()) * -1.;
        let from = at + if item.rest() == Rest::Backed { Y * (size.1 * 0.8) } else { O };
        let gap = l.w.iter().filter(|b| firm(b)).map(|b| b.ray(from, back)).fold(999., f32::min);
        if gap < 1.6 {
            let depth = if item.rest() == Rest::Backed { size.2 * 0.5 + 0.015 } else { 0.004 };
            p = p + back * (gap - depth);
        }
    }
    // Drop onto whatever is highest there: floor, desk, or something in the pile.
    if item.rest() == Rest::Flat {
        // Under the tables, not on them.
        let floors = l.w.iter().filter(|b| firm(b) && b.top() < at.1 + 0.05 && (p - b.p).0.abs() <= b.h.0 && (p - b.p).2.abs() <= b.h.2);
        p.1 = floors.map(|b| b.top()).fold(-99., f32::max);
        assert!(p.1 > at.1 - 0.1, "{item:?} has no floor at {at:?}");
    } else if !matches!(item.rest(), Rest::Hung(_)) {
        let feet = feet(item, turn);
        let under = |b: &Block| {
            let on = |q: V| {
                let d = p + q - b.p;
                d.0.abs() <= b.h.0 && d.2.abs() <= b.h.2
            };
            b.top() < at.1 + reach && feet.into_iter().any(on)
        };
        let blocks = l.w.iter().filter(|b| firm(b) && under(b)).map(|b| b.top());
        let things = l.things.iter().map(|t| (t, t.bounds())).filter(|(t, b)| under(b) && !t.item.set()).map(|(t, b)| {
            // Curled corners count for the picture, not for the furniture.
            if t.item.rest() == Rest::Flat { t.p.1 + PILE } else { b.top() }
        });
        p.1 = blocks.chain(things).fold(-99., f32::max);
        // These lists never change while playing, so the tests would notice.
        assert!(p.1 > at.1 - 0.9, "{item:?} fell from {at:?} to {}", p.1);
    }
    let thing = Thing { item, p, turn, fit: Fit::Free };
    if item.solid() {
        let mut b = thing.bounds();
        // A little slimmer than it looks, so that nobody catches on a handle.
        b.h = V(b.h.0 * 0.94, b.h.1, b.h.2 * 0.94);
        l.w.push(b);
    }
    l.things.push(thing);
    stock(l, thing);
}

/// Fill the boards of a shelf with goods. Always the same ones, picked by where
/// the shelf stands.
fn stock(l: &mut Level, shelf: Thing) {
    // Height of each board, and the room above it.
    let boards: &[(f32, f32)] = match shelf.item {
        Shelves => &[(0.135, 0.46), (0.645, 0.46), (1.155, 0.45), (1.655, 0.45)],
        Rack => &[(0.435, 0.44), (0.925, 0.44), (1.415, 0.44)],
        Drawers => &[(1.135, 0.29), (1.455, 0.28)],
        Toolcart => &[(0.205, 0.5)],
        Cart => &[(0.625, 0.36)],
        _ => return,
    };
    let goods: &[Piece] = match shelf.item {
        Drawers => &[Binder, Notebook, Medkit, Spray, Clipboard, Circuit, Binder],
        _ => &[Carton, Crate, Toolbox, Jerrycan, Medkit, Thermos, Meter, Binder, Carton, Spray, Kettle, Circuit],
    };
    let size = shelf.item.size();
    let mut seed = (shelf.p.0 * 31. + shelf.p.2 * 57. + shelf.p.1 * 11.).abs() as u32 * 97;
    let mut roll = || {
        seed += 1;
        chance(seed)
    };
    let (s, c) = shelf.turn.sin_cos();
    for &(height, room) in boards {
        let mut x = size.0 * -0.5 + 0.07 + 0.2 * roll();
        for _ in 0..7 {
            let item = goods[(roll() * goods.len() as f32) as usize % goods.len()];
            // Long things go in sideways.
            let across = item.size().2 > size.2 - 0.02 || (item.size().0 < size.2 - 0.02 && roll() < 0.3);
            let (wide, deep) = if across { (item.size().2, item.size().0) } else { (item.size().0, item.size().2) };
            if item.size().1 > room || deep > size.2 || x + wide > size.0 * 0.5 - 0.06 {
                continue;
            }
            let z = (size.2 - deep) * 0.4 * (roll() - 0.5);
            let at = x + wide * 0.5;
            let p = shelf.p + V(c * at + s * z, height, c * z - s * at);
            let turn = shelf.turn + if across { 1.571 } else { 0. } + 0.12 * (roll() - 0.5);
            l.things.push(Thing { item, p, turn, fit: Fit::Stowed });
            x += wide + 0.02 + 0.3 * roll() * roll();
        }
    }
}

/// Real furniture in place of the plain boxes of the level.
fn upholster(l: &mut Level) {
    let mut found = Vec::new();
    for b in &l.w {
        let size = b.h * 2.;
        let item = match b.kind {
            Kind::Seat if size.0.max(size.2) > 1.9 => continue, // garden benches
            Kind::Seat if size.0.max(size.2) > 1.7 && size.1 > 0.6 => if (0. ..7.).contains(&b.p.1) && b.p.0.abs() < 18. && b.p.2 < -34. { ClubSofa } else { Sofa },
            Kind::Seat if size.0.max(size.2) > 1. => continue,
            // The cafe on the ground floor: stools at the counter, leather at the tables.
            Kind::Seat if (0. ..2.).contains(&b.p.1) && (9. ..18.).contains(&b.p.0) && b.p.2 < -46. => if size.1 > 0.6 { CafeStool } else { CafeChair },
            // Whoever watches the cameras.
            Kind::Seat if (0. ..2.).contains(&b.p.1) && (-18. ..-9.).contains(&b.p.0) && (-58. ..-46.).contains(&b.p.2) => match b.p.2 {
                z if z < -56. => Taskchair,
                z if z < -53.5 => PlainChair,
                _ => ClerkChair,
            },
            Kind::Seat if size.1 > 0.6 && b.p.1 > 19. => Barseat,
            Kind::Seat if size.1 > 0.6 => Barstool,
            // The boardroom, the table of the gardeners and the one Voss dines at.
            Kind::Seat if b.p.1 > 19. => if b.p.1 > 24. { Tuftchair } else if b.p.0 < -9. { Boardchair } else { Dining },
            // The offices: leather around the long table, nets at the desks.
            Kind::Seat if (4. ..6.).contains(&b.p.1) => match (b.p.0 * 3.).abs() as i32 % 4 {
                _ if b.p.0 > 10. && b.p.2 < -46. => Execchair,
                0 => PlainChair,
                1 => ClerkChair,
                _ => Taskchair,
            },
            Kind::Seat => Chair,
            Kind::Desk if b.p.1 > 4. && b.p.1 < 6. && (size - V(2., 0.75, 0.9)).len() < 0.05 => Bureau,
            Kind::Bed if size.0 > 2. => Grandbed,
            Kind::Bed if b.p.1 > 24. => Tuftbed,
            Kind::Bed if (size.2 - 2.).abs() < 0.01 && size.1 < 0.46 => Bedframe,
            _ => continue,
        };
        // Seats look at the closest table. Desks look at the closest seat.
        let other = if b.kind == Kind::Desk { Kind::Seat } else { Kind::Desk };
        let to = l
            .w
            .iter()
            .filter(|o| o.kind == other && (o.p.1 - b.p.1).abs() < 1.)
            .map(|o| {
                let d = b.p - o.p;
                (o.p + V(d.0.clamp(-o.h.0, o.h.0), 0., d.2.clamp(-o.h.2, o.h.2)) - b.p).flat()
            })
            .min_by(|a, b| a.len().total_cmp(&b.len()))
            .filter(|d| d.len() < 2.4);
        let turn = match (item, to) {
            (Bedframe | Grandbed | Tuftbed, _) => 0.,
            // The sofas in the lobby and the penthouse look at the middle of the room.
            (Sofa, _) if size.0 < size.2 => -b.p.0.signum() * 1.5708,
            (ClubSofa, _) => if b.p.2 < -42. { 0. } else { 3.1416 },
            (Sofa, _) => 0.,
            (_, Some(d)) if d.0.abs() > d.2.abs() => d.0.signum() * 1.5708,
            (_, Some(d)) => if d.2 > 0. { 0. } else { 3.1416 },
            _ => 0.,
        };
        // Nobody pushes their chair back in quite the same way.
        let loose = matches!(
            item,
            Chair | Dining | Barstool | Taskchair | Execchair | ClerkChair | PlainChair | CafeChair | CafeStool | Boardchair | Tuftchair | Barseat
        ) as u8 as f32;
        let n = (b.p.0 * 13. + b.p.2 * 29.).abs() as u32;
        let turn = turn + loose * 0.7 * (chance(n) - 0.5);
        found.push(Thing { item, p: b.p - Y * b.h.1, turn, fit: Fit::Instead });
    }
    // Whoever sleeps in one of the narrow beds has been given a blanket.
    for b in l.w.iter().filter(|b| b.kind == Kind::Bed && (b.h.2 - 1.).abs() < 0.01 && b.h.0 < 0.6) {
        found.push(Thing { item: Blanket, p: b.p - Y * b.h.1, turn: 0., fit: Fit::Instead });
    }
    l.things.extend(found);
}

/// Trees and undergrowth for every planter.
fn garden_beds(l: &mut Level) {
    // One of the beds of the garden holds water.
    let dry = |b: &Block| (b.p - level::plans::garden::BASIN).len() > 1.;
    let beds: Vec<Block> = l.w.iter().copied().filter(|b| b.kind == Kind::Planter && dry(b)).collect();
    for b in beds {
        let mut seed = (b.p.0 * 71. + b.p.2 * 23. + b.p.1 * 3.).abs() as u32 * 131;
        let mut roll = || {
            seed += 1;
            chance(seed)
        };
        let soil = b.top() - 0.08;
        let along = if b.h.0 > b.h.2 { X } else { Z };
        let side = V(1., 0., 1.) - along;
        let (long, wide) = (b.h.dot(along) * 2., b.h.dot(side) * 2.);
        // The two tubs in the hall have a tree of their own (rooms/plan_lobby.rs).
        if long < 1. {
            continue;
        }
        let mut plant = |item, u: f32, v: f32, turn| {
            let p = V(b.p.0, soil, b.p.2) + along * u + side * v;
            l.things.push(Thing { item, p, turn, fit: Fit::Planted });
        };
        // Trees only where the ceiling is high and the bed is wide.
        if wide > 1.4 {
            for i in 0..3 {
                let u = (i as f32 - 1.) * long * 0.31 + 0.3 * (roll() - 0.5);
                plant(if roll() < 0.6 { TreeA } else { TreeB }, u, 0.3 * (roll() - 0.5), roll() * 6.28);
            }
        }
        let count = (long * wide * 1.35).round().max(2.) as i32;
        for i in 0..count {
            let item = [FernA, FernB, Broadleaf, Anthurium, FernB, Anthurium][(roll() * 5.99) as usize];
            // Spread along the bed, in two loose rows.
            let u = ((i as f32 + 0.5 + 0.5 * (roll() - 0.5)) / count as f32 - 0.5) * (long - 0.5);
            let row = if i % 2 == 0 { 1. } else { -1. };
            plant(item, u, row * (wide * 0.5 - 0.34).max(0.) * (0.5 + 0.5 * roll()), roll() * 6.28);
        }
    }
}

/// Is this box of the level drawn as a real piece of furniture?
pub fn replaced(l: &Level, b: &Block) -> bool {
    matches!(b.kind, Kind::Seat | Kind::Desk | Kind::Bed)
        && l.things.iter().any(|t| t.fit == Fit::Instead && t.item != Blanket && (t.p + Y * b.h.1 - b.p).len() < 0.01)
}

/// Fill the whole level. Called once the walls and the furniture stand.
pub fn furnish(l: &mut Level) {
    streets(l);
    for y in &FLOOR[..5] {
        corridor(l, *y);
    }
    lobby(l);
    garden(l);
    penthouse(l);
    level::plans::furnish(l);
    level::homes::furnish(l);
    level::westside::furnish(l);
    level::eastside::furnish(l);
    walls(l);
    upholster(l);
    garden_beds(l);
}

fn streets(l: &mut Level) {
    level::midway::furnish(l);
    // The west alley: rubbish along the wall, and air conditioners overhead.
    put(l, 0., &[
        (Bag, -29.3, -12.1, 20.), (Bag, -28.7, -11.6, 95.), (Bag, -29.35, -11.4, 160.),
        (Can, -29.3, -14.2, E), (Carton, -28.6, -12.6, 25.), (Tyre, -29.5, -10.2, 96.),
        (Can, -29.3, -24.4, 70.), (Bag, -29.2, -25.3, 10.), (Carton, -28.5, -24.9, -20.),
        (Utility, -29.4, -35., E), (Utility, -29.4, -35.7, E), (Cabinet, -29.4, -48., E),
        (Bag, -19.0, -45.2, 40.), (Bag, -19.4, -44.6, 120.), (Can, -18.9, -46.4, W),
        (Can, -18.9, -64.2, W), (Bag, -19.1, -65.1, 75.), (Carton, -19.6, -64.4, 12.),
        (Carton, -19.6, -64.4, 30.), (Tyre, -18.8, -57.6, 84.), (Tyre, -19.0, -57.6, 95.),
        (Barrier, -25.6, -54.2, 12.), (Barrier, -22.6, -54.6, -8.),
        (Cement, -27.0, -61.6, 90.), (Cement, -27.0, -61.0, 84.), (Cement, -27.0, -61.3, 95.),
        (Handtruck, -26.7, -59.4, -60.), (Jerrycan, -27.2, -20.6, 20.), (Toolbox, -27.4, -15.5, -70.),
        (Barrier, -20.4, -33.6, 90.), (Can, -29.2, 3., E), (Bag, -29.2, 3.9, 30.), (Bag, -28.9, 5.2, 200.),
        (Crate, -29.3, 14.5, 80.), (Crate, -29.3, 14.5, 97.), (Carton, -29.2, 15.4, 8.),
        (Tyre, -22.9, 17.2, 88.),
    ]);
    put(l, 0., &[(Hydrant, -21.0, -26.4, 200.), (Hydrant, -21.1, 14.6, 90.), (Monobloc, -28.6, 16.6, 60.)]);
    for (y, z) in [(3.4, -47.2), (3.4, -57.2), (3.2, -64.6), (7.8, -60.4), (8.6, -45.2)] {
        place(l, Aircon, V(-18.8, y, z), W, 1.6);
    }
    // Between the stacks, where the night begins.
    put(l, 0., &[
        (Barrier, -8.4, 19.6, 24.), (Barrier, 9.6, 20.2, -16.), (Tyre, 13.6, 18.0, 5.),
    ]);
    // The night market: stock behind the stalls.
    put(l, 0., &[
        (Carton, 22.4, -15.0, 6.), (Carton, 22.4, -15.0, 21.), (Crate, 22.4, -15.7, 4.), (Crate, 22.4, -15.7, 13.), (Propane, 22.6, -12.9, 0.),
        (Crate, 22.4, -3.2, 85.), (Crate, 22.4, -3.2, 93.), (Crate, 22.4, -3.2, 78.), (Bag, 22.4, -1.0, 30.),
        (Carton, 22.4, 8.8, -3.), (Carton, 22.4, 9.7, 12.), (Propane, 22.6, 12.1, 0.), (Propane, 22.6, 12.5, 50.),
        (Carton, 29.9, -9.2, 90.), (Carton, 29.9, -8.6, 80.), (Carton, 29.9, -8.9, 97.), (Crate, 29.9, -6.7, 0.), (Crate, 29.9, -6.7, 9.),
        (Propane, 29.7, 2.8, 0.), (Crate, 29.9, 3.7, 90.), (Crate, 29.9, 3.7, 82.), (Handtruck, 30.0, 6.4, W),
        (Crate, 29.9, 14.5, 5.), (Monobloc, 26.9, 6.6, 200.), (Monobloc, 21.6, -5.0, 70.), (Monobloc, 21.7, 13.2, 110.),
        (Hydrant, 20.4, -20.6, 40.), (Bag, 29.9, 16.9, 60.), (Can, 30.1, 18.6, W), (Bag, 30.2, 19.4, 10.),
        (Can, 30.1, -12.4, W), (Bag, 30.2, -11.6, 25.), (Chest, 30.2, -0.6, 90.), (Toolbox, 30.2, -0.8, 100.),
        (Menuboard, 20.62, 17.0, 78.),
    ]);
    // What the stalls sell: radios, tools, tea, curios, boots and books.
    put(l, 0., &[
        (Radios, 28.32, 16.28, W), (Handtools, 23.88, 10.0, E), (Tealeaves, 28.32, 4.0, W), (Oldbooks, 23.88, -14.0, E),
        (Bust, 23.4, -3.05, 90.), (Vase, 23.95, -2.75, 0.), (Horse, 23.2, -2.45, 70.), (Photocamera, 23.95, -2.1, 75.), (Photocamera, 23.9, -1.85, 110.), (Shark, 23.7, -1.4, 5.), (Duck, 23.25, -1.4, 60.),
        (Candles, 23.95, -0.85, 0.),
        (Boots, 28.25, -8.95, -80.), (Boots, 28.95, -9.0, -100.), (Suitcase, 28.75, -7.35, 88.), (Medkit, 28.25, -7.3, 92.),
    ]);
    // Fruit, on boards in front of a shop that has closed.
    put(l, 0., &[(Fruit, 20.56, 0.34, E)]);
    // The forecourt is swept every morning. Only the barriers stay.
    put(l, 0., &[
        // Pictures of the missing, among the lights in front of the watch.
        (Photo, -5.9, -24.75, 186.), (Photo, -5.35, -24.9, 172.), (Photo, -4.75, -24.7, 190.), (Photo, -4.3, -24.5, 165.),
        (Anthurium, -6.7, -24.5, 40.), (Vase, -3.8, -24.8, 0.), (Candles, -5.05, -24.5, 0.),
        (Barrier, -17.4, -24.6, 5.), (Barrier, 17.2, -24.4, -6.), (Barrier, 19.4, -30.6, 88.),
        // Lights for the scaffolding, which nobody has switched on for months.
        (Floodlight, 21.6, -37.2, 215.), (Floodlight, 21.4, -46.6, -40.), (Toolchest, 19.3, -47.4, 80.), (Ladder, 19.4, -36.9, 95.),
        (Manhole, 27.4, -35.6, 30.), (Manhole, -4.2, -29.4, 0.), (Payphone, 19.0, -34.9, E),
        (Wetfloor, 3.4, -32.2, 20.),
    ]);
    // What stands on the roofs of the stacks is in westside.rs and eastside.rs.
}

/// The back corridor looks the same on every storey, down to the fire alarm. Only on the ground
/// floor other things need the wall (rooms/plan_lobby.rs).
fn corridor(l: &mut Level, y: f32) {
    let (x, alarm) = if y == FLOOR[0] { (-5.68, -5.54) } else { (-5.4, -4.9) };
    put(l, y, &[
        (Extinguisher, x, -61.5, S), (Firealarm, alarm, -61.5, S), (Extinguisher, 13.1, -61.5, S), (Firealarm, 13.6, -61.5, S),
        (Extinguisher, -12.5, -63.4, W),
    ]);
}

/// Posters, notices and paint. All drawn by tools/draw_posters.py.
fn walls(l: &mut Level) {
    // The street: advertising by day, answers by night.
    put(l, 0., &[
        // West and east side of the tower, between the pilasters.
        (Curfew, -18.9, -36.2, W), (TagRemember, -18.9, -46.9, W), (LostCat, -18.9, -55.85, W), (Missing, -18.9, -56.6, W),
        (ForgetMore, -18.9, -57.4, W), (TagNull, -18.9, -66., W),
        (SellMemory, 18.9, -36.2, E), (Curfew, 18.9, -37.85, E), (TagUp, 18.9, -46.9, E), (LiveTwice, 18.9, -55.85, E),
        (LiveTwice, 18.9, -56.6, E), (TagWho, 18.9, -58.8, E), (Remembers, 18.9, -60.8, E), (LostCat, 18.9, -68.5, E),
        // The cooling stacks: one to a bay.
        (TagNull, -8.35, 17.6, S), (LostCat, -5.9, 15.6, E),
    ]);
    // Below the tower. The others are in rooms/plan_under.rs and rooms/plan_works.rs.
    put(l, -6., &[
        (TagUp, -9.5, -36.6, N), (Danger, -17.4, -45.6, E),
        (Danger, 11.4, -46.6, W), (Danger, 2.86, -36.6, N),
    ]);
    // One notice for every storey, opposite the back stairs.
    for (y, notices) in FLOOR.iter().zip([[Recall, Danger], [Employee, ForgetMore], [Consent, Recall], [WeKeep, Danger], [Remembers, Recall]]) {
        put(l, *y, &[(notices[1], -10.6, -61.5, S), (notices[0], 10.2, -58.5, N)]);
        if *y > FLOOR[0] {
            put(l, *y, &[(notices[0], -2.6, -61.5, S)]);
        }
        // What the law demands (blaze.rs, sprinkle.rs), in the back corridor of all of them.
        let x = if *y == FLOOR[0] { -1.0 } else { -1.3 };
        put(l, *y, &[(Firealarm, x - 0.1, -61.5, S), (Extinguisher, x, -61.5, S)]);
    }
    // And on the way in, where there is wall to spare.
    for (y, x) in [(FLOOR[0], 15.0), (FLOOR[1], 10.6), (FLOOR[3], 14.6)] {
        put(l, y, &[(Firealarm, x, -45.6, S), (Extinguisher, x + 0.45, -45.6, S)]);
    }
    // The half landings of the back stairs, from the basement up. Nobody cleans
    // here, and nobody takes anything down.
    let mut from = UNDER;
    for (n, to) in FLOOR.into_iter().enumerate() {
        let half = (from + to) * 0.5;
        let list: &[_] = [
            &[(TagWho, -14.4, -69.3, S), (Bag, -12.9, -69.3, 30.), (Tyre, -16.6, -69.3, 8.)][..],
            &[(Recall, -13.4, -69.3, S), (Tub, -12.6, -69.4, 0.), (Wetfloor, -13.2, -69.2, 25.)],
            &[(TagUp, -14.6, -69.3, S), (Carton, -16.7, -69.4, 12.), (Carton, -16.7, -69.4, -8.)],
            &[(Employee, -16.6, -69.3, S), (Extinguisher, -13., -69.4, S)],
            &[(TagKept, -14.4, -69.3, S), (Chest, -16.6, -69.3, S), (Medkit, -16.6, -69.3, 14.)],
            &[(Remembers, -13.4, -69.3, S), (ForgetMore, -16.6, -69.3, S), (Bag, -17.2, -69.2, 70.)],
        ][n];
        put(l, half, list);
        from = to;
    }
    put(l, FLOOR[0], &[
        (WeKeep, -16.6, -45.6, S), (Remembers, 16.2, -45.6, S), (Curfew, -11.2, -57.5, S), (Recall, 5.4, -68.2, W),
        (Employee, 17.4, -58.8, W), (Danger, -4.6, -65.2, W),
    ]);
    put(l, FLOOR[1], &[
        (Employee, -14.7, -45.6, S), (WeKeep, 14.0, -45.6, S), (Recall, -9.6, -48.9, W), (ForgetMore, 15.6, -57.5, S),
        (SellMemory, -4.6, -66.6, W), (LiveTwice, -11.4, -65.2, E),
    ]);
    put(l, FLOOR[2], &[
        (Consent, -9.3, -45.6, S), (Consent, -9.6, -49.2, W), (TagWho, -14.6, -50.6, N),
        (Consent, 17.4, -48., W), (Recall, 6.6, -65.6, E),
    ]);
    put(l, FLOOR[3], &[(Danger, -12.4, -45.6, S), (Danger, 12.4, -45.6, S), (Recall, -9.6, -47.8, W), (Employee, -3.4, -66.4, E)]);
    put(l, FLOOR[4], &[(Employee, 5.4, -63.6, W), (Remembers, 13.4, -68., W)]);
}

fn lobby(l: &mut Level) {
    put(l, FLOOR[0], &[
        (Doormat, 0., -35.3, 0.),
        // Lobby, security office and cafe are in rooms/plan_lobby.rs.
        // Corridor.
        (Handtruck, 12.15, -58.75, 190.), (Carton, 11.3, -58.5, 0.), (Carton, 11.3, -58.5, 20.),
        // Machine room.
        (Toolcart, -10.4, -69.3, S), (Toolbox, -10.7, -69.4, 10.), (Meter, -10.1, -69.3, -20.), (Jerrycan, -9.1, -69.5, 4.),
        (Rack, -4.6, -63.7, W), (Cement, -11.4, -63.0, 3.), (Cement, -11.4, -63.0, -6.), (Tub, -11.5, -64.2, 0.),
        (Powerbox, -11.4, -68.3, E),
        // Lockers.
        (Shelves, 1.1, -69.5, S), (Tub, -3.4, -64.2, 0.), (Carton, 5.5, -63.2, 5.), (Carton, 5.5, -63.8, -4.),
        (Carton, 5.5, -63.5, 9.), (Clock, 3.6, -62.5, N), (Thermos, 0.1, -66.4, 0.),
        // Stores.
        (Shelves, 6.6, -64.0, E), (Shelves, 6.6, -65.3, E), (Rack, 10.9, -69.4, S), (Chest, 13.4, -66.6, 90.),
        (Chest, 13.4, -66.6, 86.), (Carton, 13.5, -63.0, 0.), (Carton, 13.5, -63.6, 6.), (Carton, 13.5, -63.3, -5.),
        (Cement, 13.4, -68.1, 90.), (Cement, 13.4, -68.1, 97.),
    ]);
}

fn garden(l: &mut Level) {
    put(l, FLOOR[4], &[
        // Garden, boardroom and bar are in rooms/plan_garden.rs.
        // Rooms for guests who are not expected to leave.
        (Drawers, -8.1, -69.5, S), (Armchair, -11.2, -64.6, 110.), (Picture, -11.5, -66.4, E), (Armchair, -4.9, -64.2, -120.),
        (Table, -4.9, -65.8, 4.), (Notebook, -4.9, -65.6, 70.), (Thermos, -4.8, -66.1, 0.),
        (Suitcase, -10.9, -66.4, 84.), (Boots, -9.7, -66.6, 200.), (RugLong, -8.0, -66.0, 0.),
        // The staff room.
        (Sofa, 1.0, -69.3, S), (Table, 1.0, -67.8, 86.), (Thermos, 0.7, -67.8, 0.), (Papers, 1.2, -67.8, 80.),
        (Armchair, -1.3, -67.6, 80.), (Clock, 5.0, -69.5, S), (Cabinet, -3.4, -65.6, E), (Kettle, -3.5, -65.25, 80.), (Microwave, -3.5, -65.85, E),
        (Drawers, 3.6, -69.5, S), (Ottoman, 2.9, -67.4, 30.), (Dartboard, 5.7, -64.6, W),
        // Housekeeping.
        (Shelves, 6.6, -64.2, E), (Shelves, 6.6, -65.5, E), (Tub, 6.5, -67.4, 0.), (Tub, 6.5, -68.2, 5.), (Wetfloor, 7.2, -69.3, 80.),
        (Wetfloor, 7.6, -69.4, 60.), (Crate, 13.5, -65.0, 90.), (Crate, 13.5, -65.0, 84.), (Handtruck, 13.4, -66.6, W),
        (Carton, 13.5, -63.4, 0.), (Carton, 9.4, -69.5, 88.), (Carton, 9.4, -69.5, 96.),
    ]);
}

fn penthouse(l: &mut Level) {
    // Velvet at every tall window, drawn back.
    for (x, z, way) in [
        (-9.75, -42.15, N), (-2.25, -42.15, N), (2.25, -42.15, N), (9.75, -42.15, N),
        (-10.85, -53.8, E), (-10.85, -45.75, E), (-10.85, -62.5, E), (-10.85, -59.4, E),
        (10.85, -53.8, W), (10.85, -48.2, W),
    ] {
        // They hang from rods (fittings.rs), not from the wall behind them.
        l.things.push(Thing { item: Curtain, p: V(x, FLOOR[5] + 1.84, z), turn: f32::to_radians(way), fit: Fit::Free });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything about the lists that can be wrong, in words. Collected first,
    /// because one mistake at a time is a slow way to furnish a tower.
    #[test]
    fn everything_has_a_place() {
        let l = level();
        let mut wrong = Vec::new();
        let boxes: Vec<Block> = l.things.iter().map(Thing::bounds).collect();
        // Slightly smaller, because things lean on walls and on each other.
        let slim = |b: &Block| Block { p: b.p + Y * 0.012, h: V(b.h.0 * 0.86, (b.h.1 - 0.014).max(0.002), b.h.2 * 0.86), ..*b };
        for (n, (t, b)) in l.things.iter().zip(&boxes).enumerate() {
            let s = slim(b);
            // Shelves, planters and chairs hold what is theirs. Vehicles have solids of a
            // finer shape, in motor.rs.
            if t.fit != Fit::Free || t.item.rides() {
                continue;
            }
            // A desk full of small things has room between them.
            let airy = t.item.set();
            let mut say = |what: String| wrong.push(format!("{:?} at {:.2} {:.2} {:.2}: {what}", t.item, t.p.0, t.p.1, t.p.2));
            // Rugs lie under the furniture. Only walls may not stand on them.
            let flat = t.item.rest() == Rest::Flat;
            // Whoever writes has the knees below the desk, and the chair comes along.
            let drawn_up = |w: &Block| w.kind == Kind::Desk && l.seats.iter().any(|c| (c.p - t.p).flat().len() < 0.1);
            for w in l.built().iter().filter(|w| w.overlaps(s) && !(flat && w.h.1 < 1.3) && !drawn_up(w)) {
                // Its own collision box does not count. That of a dustbin is smaller than the
                // heap around it, and stands in eastside.rs.
                if w.kind != Kind::Prop || (w.p - b.p).len() > 0.01 && t.item != Dustbin {
                    let (a, z) = (w.p - w.h, w.p + w.h);
                    if !boxes.iter().any(|o| (o.p - w.p).len() < 0.01) {
                        say(format!("inside {:?} {:.1}..{:.1} {:.1}..{:.1} {:.1}..{:.1}", w.kind, a.0, z.0, a.1, z.1, a.2, z.2));
                    }
                }
            }
            let loose = |o: &usize| !airy && l.things[*o].fit == Fit::Free && l.things[*o].item.rest() != Rest::Flat && !l.things[*o].item.set();
            for (o, other) in boxes.iter().enumerate().take(n).filter(|(o, _)| !flat && loose(o)) {
                if slim(other).overlaps(s) {
                    say(format!("inside {:?} at {:.2} {:.2}", l.things[o].item, other.p.0, other.p.2));
                }
            }
            if t.item == Curtain {
                // Hangs from a rod.
            } else if matches!(t.item.rest(), Rest::Hung(_)) {
                // Something firm right behind all four corners.
                let back = V(t.turn.sin(), 0., t.turn.cos()) * -0.05;
                let side = V(t.turn.cos(), 0., -t.turn.sin()) * (t.item.size().0 * 0.45);
                for q in [side, side * -1.] {
                    if !l.w.iter().any(|w| firm(w) && w.holds(t.p + back + q)) {
                        say("hangs on nothing".into());
                    }
                }
            } else {
                // Something may stick out over an edge, but not tip over.
                let held = |q: &V| {
                    let q = t.p + *q - Y * (0.005 + PILE);
                    l.w.iter().any(|w| firm(w) && w.holds(q)) || boxes[..n].iter().any(|b| b.holds(q))
                };
                let feet = feet(t.item, t.turn);
                if feet.iter().filter(|q| held(q)).count() < 3 {
                    say("would tip over".into());
                }
            }
            for d in l.doors.iter().filter(|_| !flat) {
                let n = if d.shut.h.0 > d.shut.h.2 { Z } else { X };
                let way = Block { h: d.shut.h + n * 0.8, ..d.shut };
                if way.overlaps(s) {
                    say(format!("blocks the door at {:.1} {:.1}", d.shut.p.0, d.shut.p.2));
                }
            }
            for i in l.loot.iter().filter(|_| !airy).filter(|i| Block::new(i.p + Y * 0.12, V(0.1, 0.1, 0.1)).overlaps(s)) {
                say(format!("hides {:?}", i.item));
            }
            for d in l.devices.iter().filter(|_| !airy).filter(|d| Block::new(d.p, V(0.35, 0.3, 0.35)).overlaps(s)) {
                say(format!("covers the panel at {:.1} {:.1}", d.p.0, d.p.2));
            }
            let mut posts = l.cast.iter().flat_map(|s| &s.route);
            // Unless they are waiting to sit on it.
            let taken = l.seats.iter().any(|c| (c.p - t.p).flat().len() < 0.1);
            if !taken && t.item.size().1 > 0.3 && posts.any(|p| Block::new(p.p + Y * 0.9, V(0.4, 0.8, 0.4)).overlaps(s)) {
                say("stands where somebody waits".into());
            }
            for c in l.boxes.iter().filter(|c| Block::new(**c + Y * 0.4, V(0.4, 0.4, 0.4)).overlaps(s)) {
                say(format!("inside the crate at {:.1} {:.1}", c.0, c.2));
            }
        }
        assert!(wrong.is_empty(), "{} things are misplaced:\n{}", wrong.len(), wrong.join("\n"));
        assert!(l.things.len() > 300);
    }
}
