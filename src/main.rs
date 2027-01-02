//! NULL. A first-person immersive sim with its own engine and no dependencies.
//!
//! How the code is organised
//! -------------------------
//! All mission state lives in one plain struct, [`Game`]. The files below add
//! behaviour to it, one topic each. None of them knows about the window or GPU.
//!
//! | File           | What it does                                               |
//! |----------------|------------------------------------------------------------|
//! | `math.rs`      | vectors, boxes, rays, line of sight                        |
//! | `store.rs`     | the `data!` macro and the save format                      |
//! | `physics.rs`   | moving bodies, stairs, crates, climbing                    |
//! | `level.rs`     | the district: architecture, lights, items, characters      |
//! | `nav.rs`       | where characters can walk, and how to get there            |
//! | `game.rs`      | one simulation step: input, player movement, order of play |
//! | `world.rs`     | power, doors, lifts, glass, fire, water, cameras, USE key  |
//! | `ai.rs`        | what characters see, hear, decide and do                   |
//! | `abilities.rs` | Overclock, Ghostwire, Impulse, Blackout, upgrades          |
//! | `glitch.rs`    | where a Glitch may end, and the jump itself                |
//! | `combat.rs`    | blade, launcher, enemy fire, parries, takedowns            |
//! | `cuts.rs`      | which cut comes next, what it met, how the head goes along |
//! | `mission.rs`   | objectives, documents, endings                             |
//! | `cheats.rs`    | test functions: god mode, noclip and the like              |
//! | `glimmer.rs`   | what Ghostwire could take from here, and how it glows      |
//! | `settings.rs`  | options and files in the user's config folder              |
//! | `gait.rs`, `motion.rs` | animation state derived from movement              |
//! | `poise.rs`     | what the player's arms, hips and weapons are up to         |
//! | `veil.rs`      | how much of the player is a hologram during Blackout       |
//! | `cipher.rs`    | when the mist at the target of a Glitch surges             |
//! | `lefthand.rs`  | what the left hand does with a shot, a power, or nothing   |
//! | `righthand.rs` | what is to be seen in the right hand: blade, bottle or can |
//! | `audio.rs`     | mixer. Turns `Cue` events into sound                       |
//! | `render.rs`    | window, input events, drawing. Reads `Game`, never edits rules |
//!
//! The flow of one frame: `render::run` collects input, calls `Game::advance`,
//! which runs as many fixed 1/120 s `tick`s as needed, and then draws the result.
// No black console window behind the game on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]
use std::{collections::HashMap, time::Instant};

// `data!` must be defined before the modules that use it.
#[macro_use]
mod store;
#[cfg(windows)]
mod windows;
mod storm;
use store::Store;
mod math;
use math::*;
mod physics;
// Pipes, ladders and chains to climb.
mod pipes;
// Ropes to ride down.
mod lines;
// Which rung each hand and foot is on, and where a ledge is gripped.
mod holds;
// Attacks from above.
mod glide;
mod plunge;
mod pounce;
// Assassinations from close behind: the rules, the notes of every movement, the blood.
mod assassin;
mod score;
mod arteries;
// What a drop assassination looks like.
mod finisher;
// The roll at the end of a high fall with bare hands.
mod tackle;
// Bodies without strength, and throwing them.
mod ragdoll;
mod heave;
// How tall and how wide somebody is for a round, by posture.
mod stature;
// How the head moves by itself during a swing, a shot, a climb.
mod headwork;
mod cuts;
// What a blow does to the body that takes it.
mod drill;
mod reel;
// Where the picture is taken from.
mod boom;
use boom::Boom;
mod rift;
use rift::Rift;
use physics::*;
// Feet that step when somebody turns on the spot.
mod skid;
mod soles;
mod tread;
mod footwork;
mod motion;
use motion::*;
mod gait;
use gait::Gait;
mod poise;
mod protector;
use poise::Poise;
// Shots, powers and idle moments of the left hand.
mod lefthand;
use lefthand::Deed;
// The blade, a bottle or a can in the right hand, and how one makes room for the other.
mod righthand;
use righthand::RightHand;
mod keys;
mod level;
#[cfg(test)]
mod alphabet;
mod latch;
// The grand piano in the penthouse, for whoever wants to play.
mod piano;
mod departure;
mod spyglass;
mod pianist;
mod moth;
mod cabinet;
mod airways;
mod backrooms;
mod vending;
mod radio;
mod loads;
use level::*;
mod nav;
mod outskirts;

mod abilities;
use abilities::*;
mod ai;
mod teamwork;
mod vigil;
mod mercy;
mod tips;
mod button;
mod assets;
mod audio;
use audio::{Bark, Cue, Floor};
mod chatter;
// Test functions: god mode, noclip and the like.
mod cheats;
use cheats::Cheats;
mod vermin;
use chatter::{Chat, Hint};
mod clutter;
mod combat;
// Where the cracks run when glass breaks, and where the pieces go.
mod cracks;
// Ordinary people, and hiding among them.
mod crowd;
mod game;
// Pictures between two steps, for fast displays.
mod between;
use between::Between;
// The kinds of glass, for the picture and for the splinters.
#[allow(dead_code)]
mod glazing;
mod glitch;
mod grapple;
mod stray;
mod optic;
mod trigger;
// Feet on narrow things.
mod footing;
// Eyes below low ceilings.
mod headroom;
// What glows because Ghostwire could take it.
mod glimmer;
mod hunter;
// People on chairs.
mod seats;
use glitch::Reach;
mod listen;
mod mission;
use mission::*;
mod render;
mod rounds;
// The electric arc of the launcher.
mod arc;
use arc::Arc;
// What Blackout looks like.
mod veil;
use veil::Veil;
// The mist at the target of a Glitch.
mod cipher;
use cipher::Cipher;
// What hijacked cameras see for the player.
mod scan;
mod settings;
mod shards;
// What broken glass can land on, and who goes through it.
mod ledges;
mod wade;
mod shock;
// Steam from grates and valves.
mod steam;
mod errands;
mod hearth;
mod leftovers;
mod blaze;
mod sprinkle;
// Blood on floors and walls.
mod stains;
mod motor;
mod guest;
// Bottles and cans.
mod toss;
mod torch;
mod world;

data! {
    /// A character's job. Decides senses, weapons and temperament (see `ai.rs`).
    #[derive(Hash)]
    enum Role {
        Voss, Guard, Enforcer, Marksman, Technician, Warden, Drone, Turret,
        Scientist, Civilian, Subject, Hunter, Protector,
    }
}
data! {
    /// What a character is currently busy with. `ai.rs` moves between these.
    enum Mind {
        /// Following the daily route.
        Routine,
        /// Noticed something. Stands still and looks.
        Suspicious,
        /// Walking over to check a place.
        Investigate,
        /// Knows where the player is and acts on it.
        Combat,
        /// Lost the player. Checks likely hiding places.
        Search,
        /// Walking to a broken device to fix it.
        Errand,
        /// Unarmed and running away.
        Flee,
        /// Hiding.
        Cower,
    }
}
data! {
    /// Everyone who is not the player, including drones and turrets.
    struct Guard {
        role: Role,
        look: Look,
        /// Which entry of `Level::cast` this is, to look up the patrol route.
        spawn: usize,
        gait: Gait,
        motion: Motion,
        b: Body,
        home: V,
        /// Direction the character is looking, horizontal.
        face: V,
        /// Point of interest while suspicious or alert.
        focus: V,
        /// Seconds of interest left in `focus`.
        attention: f32,
        hp: i32,
        /// Detection meter. The player is recognised at 1.
        alert: f32,
        /// Director Voss, the target.
        boss: bool,
        sleep: bool,
        /// Seconds until the next attack is possible.
        fire: f32,
        /// Charge-up before a shot or blow lands. Gives the player time to react.
        aim: f32,
        mind: Mind,
        /// Seconds spent in the current state of mind.
        since: f32,
        /// Sees the player right now.
        sees: bool,
        /// Seconds since the player was last seen.
        lost: f32,
        /// Last known position of the player.
        known: V,
        /// Watched the player vanish with Glitch, so high places are suspect.
        blinked: bool,
        /// Position in the patrol route and time left standing there.
        leg: usize,
        wait: f32,
        /// Waypoints still ahead, nearest last.
        path: Vec<V>,
        goal: V,
        /// Seconds until the path may be recomputed.
        repath: f32,
        /// Seconds without getting anywhere.
        stuck: f32,
        /// Places already checked during a search.
        checked: usize,
        /// Breaker this character is on the way to fix.
        task: Option<Circuit>,
        /// Dazed: parried, shocked or jammed.
        stun: f32,
        /// Fighting for the player after a Ghostwire hack.
        turned: f32,
        /// Boots stuck in foam. Below zero: just got free, and safe for a moment.
        glued: f32,
        /// Outlined through walls for the player.
        marked: f32,
        /// Already discovered as a body, or reported missing.
        found: bool,
        missed: bool,
        /// The player has seen what went through this person's mind.
        recalled: bool,
        /// Seconds until this character may speak again.
        hush: f32,
        /// Seconds until an ongoing fight is reported by radio.
        report: f32,
        /// Rescued test subject.
        freed: bool,
        /// Plugged in and asleep, which only the Retriever ever is. See hunter.rs.
        dormant: bool,
        /// Newest crumb of the player's trail it has smelled, and whether it is on
        /// the trail right now.
        scent: u32,
        keen: bool,
        /// Only the Protector has these, see protector.rs: seconds until he can jump
        /// again, seconds into a jump, and seconds his field is still down.
        coil: f32,
        phase: f32,
        bare: f32,
        /// Seconds of electric current in this body. It takes only so much (arc.rs).
        volts: f32,
        /// Flashlight: how brightly it shines, how far it points up (radians),
        /// and whether the owner finds this place too dark without it.
        torch: f32,
        /// How far they have settled on their chair, 0..1. See seats.rs.
        seated: f32,
        tilt: f32,
        gloom: bool,
        /// Left the desk because of the fire bell, not out of fear (sprinkle.rs).
        drill: bool,
        /// During a search: the beam or balcony the flashlight goes along right now, and the
        /// seconds spent on the back of a colleague who is on his way (vigil.rs).
        aloft: Option<Block>,
        cover: f32,
        /// The part in a plan with others (teamwork.rs).
        duty: teamwork::Duty,
    }
}
impl Guard {
    /// Conscious and alive.
    pub fn up(&self) -> bool {
        self.hp > 0 && !self.sleep
    }
    pub fn size(&self) -> V {
        if self.role == Role::Drone {
            DRONE
        } else {
            HUMAN
        }
    }
    /// Where the eyes (or lens) are.
    pub fn head(&self) -> V {
        self.b.p + Y * if self.role == Role::Drone { 0.16 } else { 1.45 }
    }
    /// Runs on electricity, so EMP and hacking work on it.
    pub fn machine(&self) -> bool {
        matches!(self.role, Role::Drone | Role::Turret)
    }
    /// Would fight the player.
    pub fn hostile(&self) -> bool {
        !self.dormant && !matches!(
            self.role,
            Role::Voss | Role::Scientist | Role::Civilian | Role::Subject
        )
    }
    pub fn civilian(&self) -> bool {
        matches!(self.role, Role::Scientist | Role::Civilian | Role::Subject)
    }
}

data! {
    /// Noise maker shot by the launcher.
    // Cargo indices are stable for the mission. A stuck lure follows the crate.
    struct Lure {
        point: V,
        normal: V,
        anchor: Option<(usize, V)>,
        remaining: u8,
        timer: f32,
    }
}
/// Seconds between two pulses of a lure.
const PULSE_INTERVAL: f32 = 0.72;

data! {
    /// Visible projectile fired by an enemy, or sent back by a parry.
    struct Bolt {
        p: V,
        v: V,
        /// Seconds before it fizzles out.
        life: f32,
        damage: f32,
        /// Hurts guards instead of the player.
        friendly: bool,
        /// Index of the shooter, so that it is not hit by its own shot.
        owner: usize,
    }
}
data! {
    /// Statistics for the closing screen and the optional objectives.
    #[derive(Default)]
    struct Tally {
        kills: i32,
        civilians: i32,
        subdued: i32,
        /// Times the player was positively identified.
        spotted: i32,
        /// Bodies that guards discovered.
        found: i32,
        rescued: i32,
        /// Times the alarm began to ring.
        alarms: i32,
        /// How often each power was used, in their usual order, and last the grapple.
        casts: [i32; 6],
        /// The first room of the tower that the player was in, as its place in `Level::zones`.
        entry: Option<usize>,
        /// A test function was on at some time, so this mission is no record (debrief.rs).
        tested: bool,
        /// Seconds of play.
        time: f32,
    }
}
data! {
    /// What became of Voss.
    #[derive(Default)]
    enum Fate { #[default] Active, Killed, Severed }
}
data! {
    /// Everything that changes during a mission.
    struct Game {
        // --- the world ---
        /// Every solid. Moving ones (doors, lifts) are updated in place, broken
        /// ones become `Block::GONE`, so indices never shift.
        w: Vec<Block>,
        boxes: Vec<Body>,
        doors: Vec<Door>,
        lifts: Vec<Lift>,
        cams: Vec<Cam>,
        loot: Vec<Loot>,
        /// Breaker position per circuit, and the generator that feeds them.
        power: Vec<bool>,
        generator: bool,
        /// Seconds each circuit has been dead, so someone notices eventually.
        outage: Vec<f32>,
        /// Lamps that were shot out.
        dark: Vec<bool>,
        /// Which of the `PROPS` still stand. Barrels explode.
        props: Vec<bool>,
        lures: Vec<Lure>,
        /// Bottles and cans, and the one in the player's hand (toss.rs).
        bits: Vec<toss::Bit>,
        held: Option<toss::Bit>,
        bolts: Vec<Bolt>,
        /// Everything that burns right now (blaze.rs).
        fires: Vec<blaze::Fire>,
        /// How hot each of `blaze::fuels` is: burning from 1, burnt out at 2.
        singe: Vec<f32>,
        /// Scorched ground: middle and radius.
        scars: Vec<(V, f32)>,
        /// Clouds of extinguisher powder and the seconds they last, single puffs of it
        /// (where, how fast, how old), and which extinguishers are empty.
        mist: Vec<(V, f32)>,
        powder: Vec<(V, V, f32)>,
        spent: Vec<bool>,
        /// The sprinklers, and how long and where the fire bell rings (sprinkle.rs).
        nozzles: Vec<sprinkle::Nozzle>,
        bell: f32,
        bell_at: V,
        /// Seconds each pool of water stays electrified.
        charged: Vec<f32>,
        /// Countdown of every steam valve, 0 when it is ready (steam.rs).
        steam: Vec<f32>,
        /// 0 for every fire that burns, else seconds until it is lit again (hearth.rs).
        embers: Vec<f32>,
        /// Alarm and battery of every parked car (motor.rs).
        motors: Vec<motor::Motor>,
        /// Vending machines, in the order of `vending::machines()`.
        automats: Vec<vending::Automat>,
        /// Radios, in the order of `radio::sets()`.
        radios: Vec<radio::Radio>,
        /// Heavy things on cables, in the order of `loads::RIGS`.
        slings: Vec<loads::Sling>,
        /// The appointment card, and how much odd behaviour is still forgiven (guest.rs).
        pass: guest::Pass,
        patience: f32,

        // --- characters ---
        /// `guards[0]` is always Director Voss.
        guards: Vec<Guard>,
        /// Seconds the building alarm keeps sounding.
        alarm: f32,
        /// Lasting security level, 0..3. Raised by alarms and bodies.
        heat: i32,
        /// How many ways may still be worked out in this step (`WAYS` in ai.rs).
        ways: i32,
        /// What the player broke and no guard has seen yet: where it was (vigil.rs).
        changes: Vec<vigil::Change>,
        /// Guards who fight or search together (teamwork.rs).
        team: teamwork::Team,
        /// Countdown to the next radio roll call.
        rollcall: f32,
        /// Where the player walked, oldest first, and whether water or rain washed
        /// the last stretch away.
        trail: Vec<hunter::Crumb>,
        washed: bool,

        // --- the player ---
        gait: Gait,
        motion: Motion,
        poise: Poise,
        b: Body,
        yaw: f32,
        pitch: f32,
        /// Third-person camera, and where it hangs.
        third: bool,
        boom: Boom,
        crouch: bool,
        /// The player pressed the key that crouches until it is pressed again, and
        /// whether they were already running during the last step.
        sneak: bool,
        ran: bool,
        /// 0 standing, 1 crouched. Eases the camera height.
        low: f32,
        /// Seconds of slide left.
        slide: f32,
        /// Seconds left in which the legs find their run again after a slide (skid.rs).
        regain: f32,
        /// The speed the soft start is holding back at this moment: what the legs would
        /// have on top without it. A slide that begins meanwhile gets it (skid.rs).
        owed: V,
        /// What a slide leaves hanging in the air: mist on the wet street, dust indoors.
        /// Only for the eye (skid.rs).
        wake: Vec<(V, V, f32, u32)>,
        /// How far the body is down in it, for the picture only (glide.rs).
        glide: glide::Glide,
        /// Feet that have just come up near an edge hold on to it (footing.rs).
        foothold: footing::Foothold,
        /// -1 left, 1 right.
        lean: f32,
        /// Metres by which the head gives way to what is above it (headroom.rs).
        duck: f32,
        /// Climb in progress: where it ends, and whether in a crouch.
        mantle: Option<(V, bool)>,
        /// The pipe or ladder in the player's hands (pipes.rs).
        climber: pipes::Climber,
        /// The ledge the hands are on (holds.rs). Only for the eye.
        ledge: holds::Ledge,
        jump_grace: f32,
        jump_buffer: f32,
        /// The jump key during the last step, and whether it was pressed for
        /// something else and must come up before it jumps.
        jumping: bool,
        stale: bool,
        /// Held since pushing off, and the second jump in midair already used.
        leapt: bool,
        stepped: bool,
        /// In the air from a jump at a sprint: it may land in a slide (skid.rs).
        dashed: bool,
        /// A CROUCH key was down in the last step, so that a new press in a slide is known.
        knelt: bool,
        /// Seconds since a slide was ended by that press in which a new one gets no push, or
        /// tapping the key would be a faster way to run (skid.rs).
        dug: f32,
        /// Distance walked since the last footstep sound.
        tread: f32,
        hp: f32,
        energy: f32,
        credits: i32,
        shards: i32,
        /// Blueprints found and not built yet.
        plans: i32,
        /// Staff card found.
        card: bool,
        /// Intel files from the approach.
        clues: usize,
        /// Proof against Voss: ledger, dossier, key.
        evidence: [bool; 3],
        owned: Vec<bool>,
        ammo: [i32; AMMO.len()],
        /// Seconds the list of rounds stays on screen after choosing one.
        picked: f32,
        /// Jumps the Protector has made.
        blinks: u32,
        /// The player does not want to hear from Wren. Set from the options.
        hushed: bool,
        /// How much of the head's own movement is shown, 0..1: HEAD MOVEMENT in the
        /// options, see headwork.rs.
        nodding: f32,
        /// Foam on the floor and listening posts: where, and seconds left.
        foam: Vec<(V, f32)>,
        pings: Vec<(V, f32)>,
        /// The line of the launcher and the claw on its end (grapple.rs).
        grapple: grapple::Grapple,
        /// The lens in the mask (optic.rs), and how far it is in front of the eye, 0..1.
        oculus: optic::Oculus,
        optic: f32,
        /// Between the key for FIRE and the shot (trigger.rs).
        trigger: trigger::Trigger,
        round: usize,
        slow: f32,
        cloak: f32,
        /// Seconds during which another Glitch is half price.
        chain: f32,
        /// The picture lagging behind the body after a Glitch: how far, and
        /// seconds left. Drawing only, the rules never look at it.
        warp: (V, f32),
        /// What the whole screen shows during a Glitch (rift.rs). Only for the eye.
        rift: Rift,
        /// The electric arc from the launcher (arc.rs).
        arc: Arc,
        /// Its sparks in the air and the places it has burnt. Only for the eye.
        glints: Vec<arc::Glint>,
        burns: Vec<arc::Burn>,
        /// How much of the player is a hologram (veil.rs). Only for the eye.
        veil: Veil,
        /// When the mist at the target of a Glitch surges (cipher.rs). For the eye, too.
        cipher: Cipher,
        /// Shock waves on their way (shock.rs). Also only for the eye.
        waves: Vec<shock::Wave>,
        /// Hologram left behind by Glitch: position and seconds left.
        decoy: Option<(V, f32)>,
        /// What hijacked cameras know about everybody, and whose turn it is to be
        /// looked for (scan.rs).
        sights: Vec<scan::Sight>,
        turn: usize,
        /// Seconds since the player began to look through this camera.
        tuned: f32,
        /// Where the player looked before that, to look there again afterwards.
        gaze: Option<(f32, f32)>,
        /// Things that glow because Ghostwire could take them (glimmer.rs). Only for the eye.
        glimmer: glimmer::Glimmer,
        /// Camera whose picture the player is watching.
        remote: Option<usize>,
        /// At the grand piano (piano.rs).
        piano: piano::Piano,
        /// At the spyglass in the penthouse (spyglass.rs).
        spyglass: spyglass::Spyglass,
        cabinet: cabinet::Cabinet,
        /// Holding the blade up, and seconds left to parry perfectly.
        block: bool,
        parry: f32,
        /// Sleeper hold in progress: victim and seconds left.
        grab: Option<(usize, f32)>,
        /// Leap from above in progress: target, and whether to kill. Then its age.
        pounce: Option<(usize, bool)>,
        leap: f32,
        /// Falling with the blade raised (plunge.rs).
        plunge: plunge::Plunge,
        /// Pulling somebody off an edge above: victim, whether to kill, seconds so far.
        haul: Option<(usize, bool, f32)>,
        /// Blood in the player's eyes and on the blade (stains.rs).
        smear: stains::Smear,
        /// The scene after landing on somebody (finisher.rs).
        finish: Option<finisher::Finish>,
        /// Assassinations from behind (assassin.rs).
        assassin: assassin::Assassin,
        /// Body over the shoulder.
        carry: Option<usize>,
        /// Seconds FIRE has been held to throw that body, and everybody whose body goes
        /// wherever it was thrown (heave.rs).
        windup: Option<f32>,
        limps: Vec<heave::Limp>,
        /// How well lit the player is, 0..1. Refreshed a few times a second.
        light: f32,
        /// Lost among calm people. Refreshed along with the light. See crowd.rs.
        mingled: bool,
        /// Seconds after an attack during which bystanders panic on sight.
        menace: f32,

        // --- time, screens and effects ---
        clock: f32,
        msg: String,
        timer: f32,
        cool: f32,
        hit: f32,
        flash: f32,
        slash: f32,
        menu: bool,
        shop: bool,
        won: bool,
        /// Seconds left of the way out, between USE on the pad and the page (departure.rs).
        leaving: f32,
        aim: bool,
        /// Highlighted line in the upgrade screen.
        cursor: usize,
        /// Document on screen.
        reading: Option<usize>,
        /// Documents collected so far.
        notes: Vec<usize>,
        /// Objectives overlay.
        journal: bool,
        /// Words spoken nearby: speaker position, line, seconds left.
        speech: Vec<(V, String, f32)>,
        /// Conversation within earshot, and seconds of quiet before the next.
        chat: Option<Chat>,
        /// Small life in the corners.
        rats: Vec<vermin::Rat>,
        lull: f32,
        /// Scenes of the script that were heard, by their number.
        told: Vec<usize>,
        /// Wren talking: scene, line, seconds left of it.
        on_air: Option<(usize, usize, f32)>,
        /// Things that somebody gave away.
        hints: Vec<Hint>,
        fx: Vec<(V, V, f32, u32)>,
        /// Blood on floors and walls, and in the air (stains.rs).
        stains: Vec<stains::Stain>,
        spurts: Vec<stains::Spurt>,
        /// Every pane that broke so far, and what follows from that (shards.rs).
        breaks: Vec<shards::Break>,
        heap: shards::Heap,
        /// Sounds for the mixer since the last frame.
        sounds: Vec<Cue>,
        /// Noises characters can hear on the next tick: place and radius.
        noise: Vec<(V, f32)>,

        // --- mission ---
        fate: Fate,
        /// The evidence went out. Voss has no friends left.
        exposed: bool,
        /// The debts of Lethe House are wiped. Its people look the other way.
        forgiven: bool,
        /// Voss has been found, by sight or by intel.
        located: bool,
        tally: Tally,
        /// Who sleeps for how long, and what sparing them has earned (mercy.rs).
        mercy: mercy::Mercy,
        /// Help by situation, and which of it has been shown (tips.rs).
        tips: tips::Tips,
        /// Test functions that are on (cheats.rs). All off in a normal game.
        cheats: Cheats,
        /// Regular update counter for work that need not happen every tick.
        beat: u32,
    }
}

/// Static scenery with imported models.
#[derive(Clone, Copy, PartialEq)]
enum Prop {
    Generator,
    Barrel,
}
impl Prop {
    const ALL: [Self; 2] = [Self::Generator, Self::Barrel];
    /// File name of the model.
    fn name(self) -> &'static str {
        match self {
            Self::Generator => "portable_generator",
            Self::Barrel => "barrel_03",
        }
    }
    /// Half size of its collision box.
    fn half(self) -> V {
        match self {
            Self::Generator => V(0.415, 0.289, 0.283),
            Self::Barrel => V(0.318, 0.466, 0.32),
        }
    }
}
// Static equipment shares placement between rendering, collision and sight rays.
const PROPS: [(Prop, V); 11] = [
    // Beside the canteen, not in front of its door.
    (Prop::Generator, V(-5.2, 0., 16.3)),
    (Prop::Barrel, V(-6., 0., 15.4)),
    (Prop::Barrel, V(-5.28, 0., 15.3)),
    (Prop::Barrel, V(4.85, 0., 10.4)),
    (Prop::Generator, V(8., 4., 12.)),
    // Fuel stored where someone will regret it.
    (Prop::Barrel, V(-11.9, 0., -29.4)),
    (Prop::Barrel, V(-11.1, 0., -30.1)),
    (Prop::Barrel, V(9.4, UNDER, -53.)),
    (Prop::Barrel, V(10.1, UNDER, -52.4)),
    (Prop::Barrel, V(-29.4, UNDER, -22.)),
    (Prop::Barrel, V(13.4, 25., -43.8)),
];
// Launcher rounds. The constants name the positions in `AMMO`.
const SEDATIVE: usize = 1;
const EMP: usize = 2;
const BLAST: usize = 3;
const LURE: usize = 4;
const SHOCK: usize = 5;
const TAG: usize = 6;
const GLUE: usize = 7;
const HOOK: usize = 8;
/// Not a round but a current. It has a battery, and is held instead of fired (arc.rs).
const ARC: usize = 9;
const AMMO: [&str; 10] = ["SPIKE", "SEDATIVE", "EMP", "BLAST", "LURE", "SHOCK", "TRACKER", "ADHESIVE", "GRAPPLE", "ARC"];
/// Colour of the foam that adhesive rounds leave behind.
const GLUE_COLOR: u32 = 0xe9dc9a;

// Animation types come from `motion.rs`, which knows nothing about saving, and
// sounds are gone by the time a save is loaded. Teach the save format both.
impl Store for Motion {
    fn put(&self, out: &mut Vec<u8>) {
        (self.act as u8).put(out);
        (self.last as u8).put(out);
        for v in [self.time, self.last_time, self.blend, self.travel, self.speed, self.cycle, self.heading, self.trail, self.rise, self.umbrella] {
            v.put(out);
        }
        ((self.supine + 1) as u8).put(out);
        // Steps are heard, and glass crunches, when a foot lands.
        self.tread.put(out);
    }
    fn get(data: &mut &[u8]) -> Option<Self> {
        let act = |i: u8| Act::ALL.get(i as usize).copied();
        let mut m = Motion {
            act: act(u8::get(data)?)?,
            last: act(u8::get(data)?)?,
            ..Motion::default()
        };
        for v in [
            &mut m.time,
            &mut m.last_time,
            &mut m.blend,
            &mut m.travel,
            &mut m.speed,
            &mut m.cycle,
            &mut m.heading,
            &mut m.trail,
            &mut m.rise,
            &mut m.umbrella,
        ] {
            *v = f32::get(data)?;
        }
        m.supine = u8::get(data)?.min(2) as i8 - 1;
        m.tread = tread::Tread::get(data)?;
        Some(m)
    }
    fn shape(out: &mut String) {
        out.push_str("Motion6");
        tread::Tread::shape(out);
    }
}
impl Store for Look {
    fn put(&self, out: &mut Vec<u8>) {
        use Look::*;
        let (kind, variant) = match *self {
            Voss => (0u8, 0),
            Executive(i) => (1, i),
            Scientist(i) => (2, i),
            Civilian(i) => (3, i),
            Worker(i) => (4, i),
            Subject(i) => (5, i),
            Guard => (6, 0),
            Enforcer => (7, 0),
            Marksman => (8, 0),
            Technician => (9, 0),
            Warden => (10, 0),
            Hunter => (11, 0),
            Protector => (12, 0),
        };
        out.extend([kind, variant]);
    }
    fn get(data: &mut &[u8]) -> Option<Self> {
        use Look::*;
        let (kind, i) = (u8::get(data)?, u8::get(data)?);
        Some(match kind {
            0 => Voss,
            1 => Executive(i),
            2 => Scientist(i),
            3 => Civilian(i),
            4 => Worker(i),
            5 => Subject(i),
            6 => Guard,
            7 => Enforcer,
            8 => Marksman,
            9 => Technician,
            10 => Warden,
            11 => Hunter,
            12 => Protector,
            _ => return None,
        })
    }
    fn shape(out: &mut String) {
        out.push_str("Look3");
    }
}
impl Store for Cue {
    fn put(&self, _: &mut Vec<u8>) {}
    fn get(_: &mut &[u8]) -> Option<Self> {
        None
    }
    fn shape(out: &mut String) {
        out.push_str("Cue");
    }
}

fn main() {
    #[cfg(windows)]
    windows::tell_about_crashes();
    render::run()
}

#[cfg(test)]
mod duel;
#[cfg(test)]
mod alleyway;
#[cfg(test)]
mod runner;
#[cfg(test)]
mod incidents;
#[cfg(test)]
mod moves;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod hideouts;
