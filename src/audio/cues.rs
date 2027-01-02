//! What each game event sounds like.
//!
//! A cue becomes one or two [`Shot`]s: a family of recordings plus how loud it
//! is and how far it carries. This is the file to edit when balancing the game.
//! Bank clips are already matched for loudness, so gains compare directly:
//! doubling a gain here doubles that sound relative to everything else.
use super::{Bark, Cue, Floor, Load, Make, Stuff};
use crate::cuts::Stroke;

/// Start one recording from a family of variants.
#[derive(Clone, Copy)]
pub struct Shot {
    /// Name in the bank without the variant number.
    pub family: &'static str,
    /// Loudness beside the source, where 1 plays the recording as stored.
    pub gain: f32,
    /// Metres at which it falls to half volume. Unused for the player's sounds.
    pub reach: f32,
    /// Share sent to the room's reverb.
    pub send: f32,
    /// Playback speed. Below 1 is lower and slower.
    pub pitch: f32,
    /// Random pitch spread, as a fraction. Repeated sounds need some, or the ear
    /// notices the copies. Voices and musical sounds get little or none.
    pub vary: f32,
    /// Play this exact variant rather than a random one.
    pub variant: Option<usize>,
    /// Seconds until it begins. Below 0 that much of the recording is skipped.
    pub late: f32,
}

/// A shot with the usual reverb and pitch spread.
const fn shot(family: &'static str, gain: f32, reach: f32) -> Shot {
    Shot {
        family,
        gain,
        reach,
        send: 0.5,
        pitch: 1.,
        vary: 0.04,
        variant: None,
        late: 0.,
    }
}

impl Shot {
    // Small setters, so a table row only mentions what is unusual about it.
    /// Change the share sent to the reverb.
    const fn send(mut self, send: f32) -> Self {
        self.send = send;
        self
    }
    /// Begin so many seconds later, or with a minus sign that far into the recording.
    const fn late(mut self, late: f32) -> Self {
        self.late = late;
        self
    }
    /// Change the playback speed.
    const fn pitch(mut self, pitch: f32) -> Self {
        self.pitch = pitch;
        self
    }
    /// Change the random pitch spread.
    const fn vary(mut self, vary: f32) -> Self {
        self.vary = vary;
        self
    }
}

/// Player steps quieter than this are taken with bent knees.
const CREEP: f32 = 0.2;

/// Thin sheet metal giving a little. The mixer adds it to some steps in a duct.
pub fn groan(loud: f32) -> Shot {
    shot("groan", 0.1 + 0.12 * loud.clamp(0., 1.), 1.).vary(0.12).send(0.7)
}

/// Footstep recordings for a surface.
fn step(floor: Floor) -> &'static str {
    match floor {
        Floor::Stone => "step_stone",
        Floor::Metal => "step_metal",
        Floor::Duct => "step_duct",
        Floor::Carpet => "step_carpet",
        Floor::Water => "step_water",
        Floor::Glass => "step_glass",
    }
}

/// Voice recordings for a line.
fn bark(line: Bark) -> &'static str {
    match line {
        Bark::Curious => "bark_curious",
        Bark::Investigate => "bark_investigate",
        Bark::Spotted => "bark_spotted",
        Bark::Lost => "bark_lost",
        Bark::Search => "bark_search",
        Bark::AllClear => "bark_allclear",
        Bark::BodyFound => "bark_bodyfound",
        Bark::Missing => "bark_missing",
        Bark::PowerOut => "bark_powerout",
        Bark::Pain => "bark_pain",
        Bark::Scream => "bark_scream",
        Bark::Report => "bark_report",
        Bark::Left => "bark_left",
        Bark::Right => "bark_right",
        Bark::Stairs => "bark_stairs",
        Bark::Exit => "bark_exit",
        Bark::Push => "bark_push",
        Bark::Hold => "bark_hold",
        Bark::Go => "bark_go",
        Bark::Shifts => "bark_shifts",
        Bark::Alone => "bark_alone",
        Bark::Room => "bark_room",
        Bark::Call => "bark_call",
        Bark::Here => "bark_here",
        Bark::Silent => "bark_silent",
        Bark::Wake => "bark_wake",
    }
}

/// The sounds for a cue. The second slot is an optional extra layer.
pub fn shots(cue: Cue) -> [Option<Shot>; 2] {
    let one = |s: Shot| [Some(s), None];
    let two = |a: Shot, b: Shot| [Some(a), Some(b)];
    match cue {
        // In the hand: nearly dry, so they read as close.
        // Leaving tears the sound apart without any echo, arriving brings the
        // room back. The mixer keeps the moment in between silent.
        Cue::Glitch => one(shot("glitch", 0.45, 1.).send(0.05).vary(0.03)),
        Cue::Rift => one(shot("rift", 0.42, 1.).send(0.6).vary(0.03)),
        Cue::Well(pull) => one(
            shot(if pull { "well_pull" } else { "well_push" }, 0.62, 1.)
                .send(0.45)
                .vary(0.02),
        ),
        Cue::Tackle => one(shot("tackle", 0.6, 1.).send(0.25)),
        Cue::Lens => one(shot("lens", 0.3, 1.).send(0.05).vary(0.03)),
        Cue::Plunge => one(shot("plunge", 1.0, 1.).send(0.25).vary(0.03)),
        Cue::Draw => one(shot("draw", 0.6, 1.).send(0.25).vary(0.03)),
        Cue::Dive => one(shot("dive", 0.42, 1.).send(0.1)),
        // The loudest thing the player's own hands can do. A shot at close range is about
        // as loud, only an explosion is louder. The room answers.
        Cue::Slice => one(shot("slice", 1.1, 1.).send(0.45).vary(0.03)),
        Cue::Rend => one(shot("rend", 0.75, 1.).send(0.25)),
        // The assassinations. A shout behind a glove is no louder than a word.
        Cue::Muffle(high) => one(shot("muffle", 0.62, 1.).pitch(if high { 1.3 } else { 1. }).send(0.12).vary(0.04)),
        Cue::Slit => one(shot("slit", 0.98, 1.).send(0.2).vary(0.04)),
        Cue::Wrench => one(shot("wrench", 0.6, 1.).send(0.15).vary(0.05)),
        Cue::Kick => one(shot("kick", 0.32, 1.).send(0.25).vary(0.05)),
        Cue::Knees(_) => one(shot("knees", 0.65, 6.).send(0.35).vary(0.05)),
        Cue::Gear(_) => one(shot("gear", 0.55, 7.).send(0.45).vary(0.06)),
        Cue::Canopy(_) => one(shot("canopy", 0.5, 6.).send(0.3).vary(0.06)),
        Cue::Boost => one(shot("boost", 0.42, 1.).send(0.25).vary(0.05)),
        Cue::Rung => one(shot("rung", 0.3, 1.).send(0.35).vary(0.06)),
        Cue::Haul => one(shot("haul", 0.4, 1.).send(0.25).vary(0.04)),
        Cue::Heave => one(shot("heave", 0.55, 1.).send(0.2).vary(0.04)),
        Cue::Flick => one(shot("flick", 0.36, 1.).send(0.06).vary(0.05)),
        // Only the moment it strikes or tears off. arcing.rs has the time in between.
        Cue::Arc(true) => one(shot("arc_on", 0.5, 1.).send(0.4).vary(0.05)),
        Cue::Arc(false) => one(shot("arc_off", 0.36, 1.).send(0.3).vary(0.06)),
        Cue::Power => one(shot("power", 0.26, 1.).send(0.3).vary(0.02)),
        Cue::Switch => one(shot("switch", 0.22, 1.).send(0.1).vary(0.02)),
        Cue::Vector => one(shot("vector", 0.77, 1.)),
        // Quiet and quick. The shot itself follows a few hundredths of a second later.
        Cue::Fist => two(shot("latch", 0.20, 1.).pitch(1.25).vary(0.05), shot("knees", 0.24, 1.).pitch(1.35).vary(0.06)),
        // The gains of razor and vector make up for recordings with sharper peaks,
        // which are stored a little quieter so that nothing gets squashed.
        // The cut at the end of a fall. It winds up for longer (raised.rs), so the swing waits.
        Cue::Razor => one(shot("razor", 0.62, 1.).send(0.2).vary(0.06).late(0.036)),
        // The edge is fastest, and meets whoever is there, `cuts::CROSS` = 50 ms after the
        // key. The recordings are loudest after 35 ms and hit after 52.
        //
        // Every direction has a recording of its own, so that a series has a melody: low and
        // heavy from above, high and short upwards, hardly any air for a thrust. Over it lies a
        // thread of steel, which makes it crisp.
        Cue::Cut(stroke) => {
            let (take, pitch, gain, steel) = match stroke {
                Stroke::Down => (0, 1.08, 0.60, 1.45),
                Stroke::Back => (1, 1.18, 0.56, 1.70),
                Stroke::Sweep => (2, 1.02, 0.60, 1.30),
                Stroke::Up => (3, 1.26, 0.56, 1.90),
                Stroke::Over => (4, 0.94, 0.66, 1.20),
                Stroke::Cross => (1, 1.10, 0.58, 1.58),
                Stroke::Thrust => (3, 1.32, 0.50, 2.05),
            };
            let mut air = shot("razor", gain, 1.).pitch(pitch).send(0.2).vary(0.03).late(0.016);
            let mut edge = shot("draw", 0.13, 1.).pitch(steel).send(0.35).vary(0.03).late(0.016);
            (air.variant, edge.variant) = (Some(take), Some(take % 3));
            two(air, edge)
        }
        // Below the cut itself something heavy gives way: that is felt more than heard.
        Cue::Struck(false) => two(shot("contact", 0.48, 1.).send(0.25), shot("thud", 0.30, 1.).pitch(0.72).send(0.1).late(0.034)),
        Cue::Struck(true) => two(shot("clang", 0.5, 1.).send(0.4), shot("thud", 0.24, 1.).pitch(0.85).send(0.1).late(0.034)),
        // Sent when the edge arrives. Stone does not ring as long as armour.
        Cue::Notch => two(shot("clang", 0.36, 1.).pitch(0.86).vary(0.07).send(0.4).late(-0.045), shot("thud", 0.26, 1.).pitch(0.9)),
        Cue::Contact => one(shot("contact", 0.48, 1.).send(0.25)),
        // A shot caught on the blade: at once, without the silence at the beginning.
        Cue::Clang => one(shot("clang", 0.5, 1.).send(0.4).late(-0.045)),
        Cue::Seize => one(shot("seize", 0.5, 1.).send(0.15)),
        Cue::Parry => one(shot("parry", 0.8, 1.)),
        Cue::Hurt => one(shot("hurt", 0.85, 1.).send(0.1)),
        Cue::Pickup => one(shot("pickup", 0.4, 1.).send(0.15).vary(0.)),
        Cue::Objective => one(shot("objective", 0.5, 1.).send(0.4).vary(0.)),
        Cue::Denied => one(shot("denied", 0.4, 1.).send(0.05).vary(0.)),
        Cue::Overclock(on) => {
            one(
                shot(if on { "overclock_on" } else { "overclock_off" }, 0.75, 1.)
                    .send(0.2)
                    .vary(0.),
            )
        }
        Cue::Blackout(on) => one(
            shot(if on { "blackout_on" } else { "blackout_off" }, 0.6, 1.)
                .send(0.2)
                .vary(0.),
        ),
        // The square root lifts quiet steps a little. Players rely on hearing
        // how much noise they make, even when creeping.
        Cue::Step(floor, loud) => {
            let loud = loud.clamp(0., 1.);
            // Creeping through a duct spreads the weight: a dull boom, no clang.
            // It is all bass, which the ear hears badly, so it gets a little more.
            let soft = floor == Floor::Duct && loud < CREEP;
            let family = if soft { "step_duct_soft" } else { step(floor) };
            let gain = 0.05 + 0.4 * loud * loud.sqrt();
            one(shot(family, if soft { gain * 1.5 } else { gain }, 1.).vary(0.07))
        }
        Cue::Land(floor, loud) => {
            let loud = loud.clamp(0., 1.);
            two(
                shot(step(floor), 0.15 + 0.4 * loud, 1.).pitch(0.84),
                shot("thud", 0.1 + 0.8 * loud, 1.),
            )
        }
        Cue::Slide => one(shot("slide", 0.5, 1.)),
        // Hip and thigh come down: the floor answers low, and the body is a dull weight on
        // it. Quieter than a landing, because nobody fell.
        Cue::Skid(floor) => two(
            shot(step(floor), if floor == Floor::Carpet { 0.16 } else { 0.24 }, 1.).pitch(0.8),
            shot("thud", 0.26, 1.).pitch(1.12),
        ),
        // One sole across the floor, short and higher than the slide was, then it stands.
        Cue::Foothold(floor) => two(
            shot("slide", if floor == Floor::Carpet { 0.1 } else { 0.2 }, 1.).pitch(1.7).late(-0.04),
            shot(step(floor), 0.13, 1.).pitch(0.92).late(0.05),
        ),
        Cue::Wet(loud) => one(shot("step_water", 0.035 + 0.1 * loud.clamp(0., 1.), 1.).pitch(1.22).vary(0.08)),
        Cue::Mantle => one(shot("mantle", 0.4, 1.).send(0.25)),
        // In the world. Reach follows how far each would carry in a quiet street.
        Cue::Guard(_) => one(shot("guard", 0.85, 16.).send(0.8)),
        Cue::Lure(_) => one(shot("lure", 0.55, 10.5)),
        // Loud enough to be heard four metres away beside a fan, and six metres away in the rain:
        // balance.rs weighs them. They were 2 dB quieter, and a guard came round a machine unheard.
        Cue::GuardStep(_, floor) => two(
            shot("boot", 0.50, 6.).vary(0.07),
            // A hint of the surface, so a guard on glass or in water stands out.
            shot(step(floor), 0.19, 6.).pitch(0.88),
        ),
        Cue::Crash(_, strength) => {
            let strength = strength.clamp(0., 1.);
            let mut s = shot("crash", 0.35 + 0.65 * strength, 6. + 8. * strength).send(0.7);
            s.variant = Some((strength * 2.99) as usize);
            one(s)
        }
        Cue::Slam(_, strength) => {
            let strength = strength.clamp(0., 1.);
            one(shot("slam", 0.4 + 0.45 * strength, 6. + 6. * strength).pitch(1.08 - 0.12 * strength).send(0.55).vary(0.05))
        }
        // The break itself. What reaches the floor afterwards is heard when it does.
        Cue::Glass(_, make, late) => {
            let (family, reach) = match make {
                Make::Toughened => ("tough", 14.),
                Make::Plain => ("pane", 12.),
                Make::Wired => ("wired", 10.),
            };
            one(shot(family, 0.95, reach).send(0.7).vary(0.05).late(late))
        }
        Cue::Hail(_, much) => one(shot("hail", 0.35 + much, 9. + 4. * much).send(0.5).vary(0.07)),
        Cue::Shard(_, much) if much > 0.45 => one(shot("shard_big", 0.3 + 0.5 * much, 8.).send(0.5).vary(0.08)),
        Cue::Shard(_, much) => one(shot("shard", 0.12 + 0.9 * much, 6.).send(0.4).vary(0.12)),
        Cue::Mesh(_, much) => one(shot("mesh", 0.35 + 1.3 * much, 8.).send(0.5).vary(0.09)),
        // Under a boot. Someone else's is a little farther away from the ear.
        Cue::Crunch(at, much) => one(shot("crunch", 0.04 + if at.is_some() { 0.45 } else { 0.55 } * much, 5.).send(0.3).vary(0.1)),
        Cue::Smash(_) => one(shot("bottle", 0.9, 11.).send(0.6).vary(0.05)),
        Cue::Clink(_) => one(shot("clink", 0.4, 5.).send(0.3).vary(0.08)),
        Cue::Can(_, strength) => one(shot("can", 0.2 + 0.5 * strength.clamp(0., 1.), 7.).send(0.4).vary(0.12)),
        Cue::Whoosh => one(shot("toss", 0.3, 1.).vary(0.08)),
        Cue::Douse(_) => one(shot("douse", 0.55, 6.).send(0.4)),
        Cue::Honk(_) => one(shot("honk", 0.95, 16.).send(0.6)),
        Cue::Chirp(_) => one(shot("chirp", 0.6, 12.).send(0.5)),
        Cue::Kindle(_) => one(shot("kindle", 0.4, 6.).send(0.3)),
        Cue::Ignite(_) => one(shot("ignite", 0.8, 10.).vary(0.08).send(0.5)),
        Cue::Powder(_) => one(shot("powder", 0.9, 11.).send(0.7)),
        Cue::Dial(_) => one(shot("flick", 0.5, 3.).send(0.15).vary(0.05)),
        Cue::Vend(_) => one(shot("vend", 0.7, 7.).send(0.4)),
        Cue::Dent(_) => one(shot("dent", 0.8, 9.).vary(0.08).send(0.5)),
        Cue::Snap(_) => one(shot("snap", 0.9, 14.).send(0.6)),
        Cue::Creak(_) => one(shot("creak", 0.5, 8.).vary(0.1).send(0.6)),
        Cue::Wreck(_, load) => {
            let family = match load {
                Load::Cargo => "wreck_cargo",
                Load::Scrap => "wreck_scrap",
                Load::Chandelier | Load::Vials => "wreck_glass",
            };
            one(shot(family, 1.3, 18.).vary(0.03).send(0.8))
        }
        Cue::Puff(_) => one(shot("puff", 0.45, 6.).vary(0.08).send(0.4)),
        Cue::Burst(_) => one(shot("burst", 1., 13.).send(0.7)),
        Cue::Blast(_) => one(shot("blast", 1.9, 30.).send(1.)),
        Cue::Spark(_) => one(shot("spark", 0.5, 6.).vary(0.12)),
        Cue::Door(_, open) => one(shot(if open { "door_open" } else { "door_shut" }, 0.55, 6.)),
        Cue::Lift(_, go) => one(shot(if go { "lift_go" } else { "lift_stop" }, 0.65, 8.)),
        Cue::Breaker(_, on) => {
            one(shot(if on { "breaker_on" } else { "breaker_off" }, 0.85, 12.).send(0.8))
        }
        Cue::Squeak(_) => one(shot("squeak", 0.3, 3.5).vary(0.1)),
        Cue::Patter(_) => one(shot("patter", 0.32, 3.).vary(0.08)),
        Cue::Glue(_) => one(shot("glue", 0.7, 8.).send(0.3)),
        Cue::Unglue(_) => one(shot("unglue", 0.6, 8.).send(0.3)),
        Cue::Reel => one(shot("reel", 0.4, 1.).send(0.15).vary(0.03)),
        // The grapple: the launcher on the wrist, the claw where it bites, the line itself.
        Cue::Optic(true) => one(shot("optic_on", 0.34, 1.).vary(0.02)),
        Cue::Optic(false) => one(shot("optic_off", 0.28, 1.).vary(0.02)),
        // The closer, the higher: the ring has less way to go.
        Cue::Zoom(n) => one(shot("optic_step", 0.26, 1.).pitch(0.9 + 0.045 * n as f32).vary(0.02)),
        Cue::Cast => one(shot("cast", 0.62, 1.).send(0.4).vary(0.03)),
        Cue::Bite(_, stuff) => {
            let family = match stuff {
                Stuff::Metal => "bite_metal",
                Stuff::Stone => "bite_stone",
                Stuff::Wood => "bite_wood",
                Stuff::Soft => "bite_soft",
            };
            let loud = if stuff == Stuff::Soft { 0.55 } else { 0.85 };
            one(shot(family, loud, 11.).send(0.6).vary(0.05))
        }
        Cue::Taut => one(shot("taut", 0.42, 1.).send(0.2).vary(0.05)),
        Cue::Unhook(_) => one(shot("unhook", 0.5, 8.).send(0.4).vary(0.05)),
        // The same line and the same claw, only without a hold: the drum bites, then it knocks
        // about, lower than a claw that goes in, with the fingers rattling after it.
        Cue::Brake => [Some(shot("taut", 0.26, 1.).pitch(0.72).send(0.2).vary(0.05)), Some(shot("gear", 0.20, 1.).pitch(1.25).vary(0.06))],
        Cue::Clatter(_, stuff, hard) => {
            let (family, loud) = match stuff {
                Stuff::Metal => ("bite_metal", 0.62),
                Stuff::Stone => ("bite_stone", 0.66),
                Stuff::Wood => ("bite_wood", 0.62),
                Stuff::Soft => ("bite_soft", 0.45),
            };
            let hard = 0.3 + 0.7 * hard;
            [Some(shot(family, loud * hard, 10.).pitch(0.80).send(0.6).vary(0.09)), Some(shot("clatter", 0.62 * hard, 10.).send(0.5).vary(0.09))]
        }
        Cue::Scrape(_, stuff) => {
            let (loud, pitch) = match stuff {
                Stuff::Metal => (0.52, 1.08),
                Stuff::Stone => (0.50, 0.92),
                Stuff::Wood | Stuff::Soft => (0.36, 0.76),
            };
            one(shot("scrape", loud, 7.).pitch(pitch).send(0.4).vary(0.08))
        }
        // One tone of a cheap little speaker behind a grille, tuned.
        Cue::Chip(_, tone, long) => one(shot(if long { "chip_long" } else { "chip" }, if long { 0.30 } else { 0.24 }, 3.2).pitch(2f32.powf(tone as f32 / 12.)).send(0.25).vary(0.)),
        Cue::Latch => one(shot("latch", 0.42, 1.).send(0.1).vary(0.04)),
        // The howl is meant to be heard two floors away.
        Cue::Howl(_) => one(shot("howl", 1.1, 30.).send(1.3).vary(0.03)),
        Cue::Snarl(_) => one(shot("snarl", 0.8, 10.).send(0.6).vary(0.05)),
        Cue::Sniff(_) => one(shot("sniff", 0.55, 8.).send(0.5).vary(0.06)),
        // Lower relatives of the player's own sounds, out in the room.
        Cue::Charge(_) => one(shot("power", 0.6, 11.).pitch(0.62).send(0.7).vary(0.02)),
        Cue::Blink(_) => one(shot("blink", 0.95, 14.).pitch(0.78).send(0.9).vary(0.03)),
        Cue::Ward(_) => one(shot("parry", 0.8, 9.).pitch(0.72).send(0.6).vary(0.03)),
        Cue::Splash(_) => one(shot("splash", 0.6, 7.)),
        Cue::Spatter(_, much) => one(shot("spatter", 0.2 + 0.4 * much.clamp(0., 1.), 5.).vary(0.12)),
        Cue::Body(_) => one(shot("body", 0.75, 6.)),
        Cue::Alarm(_) => one(shot("alarm", 0.6, 20.).send(0.8).vary(0.)),
        Cue::Bark(_, line) => {
            let loud = match line {
                Bark::Spotted | Bark::BodyFound | Bark::Scream | Bark::Alone => 1.15,
                Bark::Report | Bark::Curious => 0.7,
                // Two who search call to each other. That tells where they are, so it has to
                // come through a room full of machines (balance.rs).
                Bark::Here | Bark::Call => 0.8,
                _ => 0.9,
            };
            one(shot(bark(line), loud, 10.).send(0.6).vary(0.015))
        }
        // Conversations do not carry far. That is why one has to sneak up on them.
        Cue::Say(Some(_), line) => one(shot(line, 0.72, 6.).send(0.45).vary(0.)),
        Cue::Say(None, line) => one(shot(line, 0.6, 1.).send(0.04).vary(0.)),
        // Handled by the mixer.
        Cue::Hush(_) | Cue::Piano(..) => [None, None],
    }
}
