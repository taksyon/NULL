//! Which picture sits where on the graphics card: the only place that gives out the numbers.
//!
//! OpenGL knows a picture by one number, its name. Shaders look at it through another one, a
//! unit. Both kinds belong to the whole program. When two parts take the same number, the
//! later one takes the picture away from the other, and nothing complains: windows mirror the
//! haze of a lamp, or the screen stays dull after a Glitch. Both have happened. So every part
//! gets its numbers here, and a test finds whoever takes some of its own.
//!
//! Unit 0 is for whatever is worked on at the moment. Every card has at least 96 of them.

/// The numbers of one part: the first unit and the first name, and how many of each it has.
#[derive(Clone, Copy)]
pub(super) struct Slot {
    pub unit: u32,
    pub units: u32,
    pub name: u32,
    pub names: u32,
}

macro_rules! slots {
    ($($(#[$doc:meta])* $part:ident $unit:literal + $units:literal, $name:literal + $names:literal;)*) => {
        $($(#[$doc])* pub(super) const $part: Slot = Slot { unit: $unit, units: $units, name: $name, names: $names };)*
        #[cfg(test)]
        const ALL: &[(&str, Slot)] = &[$((stringify!($part), $part)),*];
    };
}
// Part, first unit + how many, first name + how many.
slots! {
    /// Stains and scratches that nearly every surface shares (surface.rs).
    WEAR 1 + 1, 2 + 1;
    /// What painted cars mirror (garage.rs): distances, then a box of six pictures for each car.
    GARAGE 5 + 1, 1090 + 9;
    /// Photographs of a single material: walls and steel (surface.rs), barrels and generators
    /// (props.rs), leather. The names are one higher than the units. actor.rs borrows the last two.
    SURFACE 6 + 10, 7 + 10;
    /// Colours and finishes of everything built (hall.rs).
    PAINTS 16 + 2, 900 + 2;
    /// Light that was worked out while the game started (bake.rs).
    LIGHTMAP 18 + 1, 902 + 1;
    /// Glow, step by step, the finished picture, the brightness of the last second and the gloom
    /// in corners (post.rs). It has three more units below.
    POST 19 + 2, 910 + 11;
    /// Shadows of flashlights (beams.rs).
    TORCH 21 + 1, 960 + 1;
    /// Furniture and other models: large and small pictures, colours and finishes (litter.rs).
    LITTER 22 + 4, 970 + 4;
    /// The nearest mirror (looking_glass.rs).
    MIRROR 26 + 1, 990 + 2;
    /// Writing of all neon signs (neon.rs).
    SIGNS 27 + 1, 992 + 1;
    /// Soft shadows of rods and rails (shades.rs).
    SHADES 28 + 1, 996 + 1;
    /// The last picture, for things that mirror (echo.rs).
    ECHO 29 + 1, 998 + 1;
    /// What Glitch and Impulse show for a moment (nightmare.rs).
    NIGHTMARE 30 + 2, 930 + 2;
    /// What wet streets mirror (puddle.rs): the picture and three streaks, then two for the work.
    PUDDLE 32 + 6, 1030 + 6;
    /// Where roofs keep the rain out (downpour.rs).
    ROOFS 38 + 1, 955 + 1;
    /// The big screens of the city (ledwall.rs).
    LEDWALL 39 + 1, 956 + 1;
    /// Gloom in corners, and stray light in the lens (post.rs).
    NOOKS 40 + 2, 921 + 1;
    /// The average of the last pictures (steady.rs). actor.rs looks at it, too.
    STEADY 42 + 1, 1020 + 2;
    /// The last three pictures by themselves (steady.rs).
    LATEST 70 + 2, 1022 + 3;
    /// The grain of broken glass: crumbs and splinters (splinters.rs).
    GRAIN 43 + 1, 940 + 2;
    /// The player as a hologram (hologram.rs).
    HOLOGRAM 44 + 3, 1010 + 3;
    /// Grain, slope and dirt of floors and walls (skins.rs).
    SKINS 50 + 3, 1050 + 3;
    /// How deep the joints of older materials are (hall.rs).
    HEIGHTS 53 + 1, 903 + 1;
    /// The haze around lamps (murk.rs): maps, smoke, the finished haze.
    MURK 54 + 3, 1080 + 4;
    /// Labels, screens and fronts of machines (prints.rs).
    PRINTS 57 + 1, 1084 + 1;
    /// Light that the city throws on its towers (cityglow.rs).
    CITYGLOW 58 + 1, 954 + 1;
    /// The glow in the air of the city, in eight layers one behind the other (halos.rs).
    HALOS 59 + 1, 957 + 1;
    /// What windows mirror (mirrored.rs).
    WINDOWS 60 + 1, 1060 + 2;
    /// What stands behind a window (panes.rs).
    BEHIND 61 + 1, 1062 + 1;
    /// How far away all of that is (panes.rs).
    DEEP 48 + 1, 1064 + 1;
    /// What is to be seen from every window (outlook.rs).
    OUTLOOK 62 + 1, 1063 + 1;
    /// The ground of the streets (paving.rs).
    PAVING 63 + 4, 1036 + 4;
    /// What stands behind the place where a Glitch would end (mist.rs).
    MARKER 67 + 1, 1040 + 0;
    /// Shadows people throw on themselves (ownshade.rs).
    OWN 73 + 1, 1100 + 1;
    /// The finished picture and its distances while a Glitch is on in low quality (lowrift.rs).
    LOWRIFT 74 + 2, 1101 + 2;
    /// Letters of the overlay (letters.rs). They are only ever used through unit 0.
    LETTERS 0 + 0, 980 + 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_parts_share_a_picture() {
        for (i, (one, a)) in ALL.iter().enumerate() {
            for (other, b) in &ALL[..i] {
                let apart = |a: u32, n: u32, b: u32, m: u32| a + n <= b || b + m <= a;
                assert!(a.units == 0 || b.units == 0 || apart(a.unit, a.units, b.unit, b.units), "{one} and {other} share a unit");
                assert!(apart(a.name, a.names, b.name, b.names), "{one} and {other} share a name");
            }
            assert!(a.unit + a.units <= 96, "{one}: not every card has that many units");
            // From 200 on are the clothes of people (actor.rs), and the driver gives out low ones.
            assert!(a.name + a.names <= 200 || a.name >= 900, "{one} takes the names of others");
        }
    }

    /// Choosing how blurred a picture is read has to be switched on in GLSL 1.20. NVIDIA does
    /// not mind if somebody forgets, the drivers for AMD and Intel refuse the shader.
    #[test]
    fn shaders_that_choose_a_level_of_detail_say_so() {
        for file in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap().flatten() {
            let text = std::fs::read_to_string(file.path()).unwrap_or_default();
            let chooses = text.contains("texture2DLod") || text.contains("// SHARED_ECHO");
            // Without a version it is only a part, and whoever puts it together sees to that.
            if text.starts_with("#version") && chooses && file.path().extension().is_some_and(|e| e == "frag") {
                let on = ["GL_ARB_shader_texture_lod", "GL_EXT_gpu_shader4"].iter().any(|e| text.contains(e));
                assert!(on, "{} needs the line #extension GL_ARB_shader_texture_lod : enable", file.path().display());
            }
        }
    }

    /// The numbers only help if everybody asks for them.
    #[test]
    fn nobody_takes_a_number_of_their_own() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let mut own = Vec::new();
        for file in std::fs::read_dir(folder).unwrap().flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".rs") || name == "slots.rs" {
                continue;
            }
            for (i, line) in std::fs::read_to_string(file.path()).unwrap_or_default().lines().enumerate() {
                let line = line.trim();
                // A unit with a plain number, or a name above those the driver gives out.
                let number = |s: &str| s.trim().trim_end_matches(';').parse::<u32>().ok();
                let unit = line.contains("UNIT") && line.contains(": u32 = ") && line.rsplit('=').next().and_then(number).is_some();
                let bound = line.split_once("glBindTexture(").and_then(|(_, l)| l.split(',').nth(1)).and_then(|s| number(s.trim_end_matches([')', ';'])));
                if unit || bound.is_some_and(|n| n > 2) {
                    own.push(format!("{name}:{}: {line}", i + 1));
                }
            }
        }
        assert!(own.is_empty(), "take these from slots.rs:\n{}", own.join("\n"));
    }
}
