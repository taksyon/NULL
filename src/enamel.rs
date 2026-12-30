//! What is printed, written and stuck on the glass of windows, and how dirty it is.
//!
//! Nobody shall walk into the glass walls of the tower, so they carry a band of white enamel
//! at the height of a belt. It is the handwriting of the company: an impulse that runs along
//! a nerve in the lobby, punched tape in the archive, grass in the garden. The rooms behind
//! glass have their names on them, shops write on their windows, and landlords stick things to
//! them. Letters that seem to stand in the air are the clearest sign of glass there is. From
//! behind they are the wrong way round.
//!
//! glass.frag draws all of it. The lettering comes from the picture of the neon signs.
use super::*;
use crate::glazing::{House, Make, Window};

/// The surface of a window, in the numbers that glass.frag knows. All from 0 to about 1.
#[derive(Clone, Copy, Default)]
pub(super) struct Look {
    /// Which pattern is printed on it, 0 for none.
    pub print: f32,
    pub dust: f32,
    pub fingers: f32,
    pub scratches: f32,
    /// Steam that has settled on the inside.
    pub mist: f32,
    /// A thin layer of metal that keeps the sun out, and mirrors more than bare glass.
    pub coat: f32,
}
pub(super) fn look(w: &Window) -> Look {
    let storey = level::FLOOR.iter().rposition(|f| w.sheet.p.1 > *f).unwrap_or(0);
    let clean = Look { dust: 0.3, fingers: 0.12, ..Look::default() };
    match w.house {
        House::Tower => Look { print: [1., 2., 3., 4., 5., 6.][storey], coat: 0.035, ..clean },
        // Guards look out of the first of them. In the second they talk.
        House::Office => Look { print: [8., 7.][storey.min(1)], dust: 0.12, fingers: 0.35, ..clean },
        House::Lab => Look { print: 3., dust: 0.05, fingers: 0.2, ..clean },
        // Everybody who works here pushes them open.
        House::Gate => Look { fingers: 0.5, ..clean },
        House::Archive => Look { print: 4., ..clean },
        House::Board => Look { print: 6., dust: 0.08, ..clean },
        House::Crown => Look { print: 6., dust: 0.12, coat: 0.12, ..clean },
        House::Deck => Look { print: 10., dust: 0.2, fingers: 0., scratches: 0.35, ..clean },
        House::Roof => Look { print: 9., dust: 0.9, fingers: 0., ..clean },
        House::Works => Look { dust: 1.1, scratches: 0.15, ..clean },
        House::Shop => Look { dust: 0.8, fingers: 0.4, mist: if steamy(w) { 0.85 } else { 0. }, ..clean },
        House::Flat => Look { dust: 0.85, fingers: 0.255, mist: if steamy(w) { 0.4 } else { 0. }, ..clean },
        House::Station => Look { dust: 1., fingers: 0.4, scratches: 1., ..clean },
    }
}
/// Does this pane have an old crack with tape over it? Only where nobody pays for a new one:
/// toughened glass never cracks, it falls to crumbs.
pub(super) fn cracked(w: &Window, pane: usize) -> bool {
    let often = match w.house {
        House::Flat => 0.2,
        House::Works | House::Station => 0.25,
        _ => 0.,
    };
    (pane as f32 * 0.7548).fract() < often
}
/// Is there a kitchen behind it?
fn steamy(w: &Window) -> bool {
    ["LONG NIGHT NOODLES", "WORKS CANTEEN", "THE COOK'S FLAT"].iter().any(|k| faces(w, k).is_some())
}
/// The side on which the window looks at a zone of this name.
fn faces(w: &Window, name: &str) -> Option<f32> {
    let s = w.sheet;
    let holds = |side: f32| level().zones.iter().find(|z| z.holds(s.p + s.n * (side * 0.9))).is_some_and(|z| z.name == name);
    [-1., 1.].into_iter().find(|side| holds(*side))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Ink {
    /// Burnt in, or painted.
    Enamel,
    Gold,
    /// Paper with white or with dark letters.
    White,
    Dark,
}
/// A line of lettering.
#[derive(Clone, Copy, Debug)]
pub(super) struct Word {
    /// Its name in the picture of neon.rs.
    pub name: &'static str,
    /// Its middle: metres along the window from the middle of that, and above the floor.
    pub mid: (f32, f32),
    /// Height of a row of letters.
    pub row: f32,
    pub color: u32,
    pub ink: Ink,
    /// The side it is read from: 1 in front of the window, -1 behind it.
    pub side: f32,
}
/// Most words on one window, as in glass.frag.
pub(super) const WORDS: usize = 2;

/// Which way along the window (1: `sheet.u`) somebody reads who stands on this side of it.
pub(super) fn reads(w: &Window, side: f32) -> f32 {
    let n = w.sheet.n * -side;
    V(-n.2, 0., n.0).dot(w.sheet.u).signum()
}

/// What is written on a window. `size`: width and height of a name in rows, `None` if there
/// is no drawing of it.
pub(super) fn words(w: &Window, size: impl Fn(&str) -> Option<(f32, f32)>) -> Vec<Word> {
    let (s, storey) = (w.sheet, level::FLOOR.iter().rposition(|f| w.sheet.p.1 > *f).unwrap_or(0));
    let mut all = Vec::new();
    // `pane` counts from the left as it is read, from the right if it is below 0. `place`: 0
    // is the left end of the pane and 1 the right one. `high`: middle above the floor.
    let mut write = |name: &'static str, side: f32, (pane, place): (i32, f32), high: f32, row: f32, color: u32, ink: Ink| {
        let Some((wide, _)) = size(name) else { return };
        let way = reads(w, side);
        let count = w.panes.len() as i32;
        let n = pane.rem_euclid(count);
        let n = if way > 0. { n } else { count - 1 - n };
        let pane = glazing::sheet(&level().w[w.panes[n as usize]]);
        // Clear of the frame.
        let room = (pane.w - 0.11 - wide * row * 0.5).max(0.);
        let mid = (pane.p - s.p).dot(s.u) + way * (place * 2. - 1.) * room;
        all.push(Word { name, mid: (mid, high), row, color, ink, side });
    };
    const WHITE: u32 = 0xd9dde0;
    // The laboratory is as grey as its corridor. Letters on bare glass would get lost there, so
    // they stand on a dark label.
    const LABEL: u32 = 0x0f2a27;
    match w.house {
        // On both sides of the entrance.
        House::Tower if storey == 0 && s.n == Z && s.p.2 > -40. => {
            if (-9. ..0.).contains(&s.p.0) {
                write("VOSS NEURAL", 1., (-1, 0.5), 1.86, 0.105, WHITE, Ink::Enamel);
            } else if (0. ..9.).contains(&s.p.0) {
                write("VOSS REMEMBERS", 1., (0, 0.5), 1.86, 0.105, WHITE, Ink::Enamel);
            }
        }
        House::Office if storey == 0 => write("SECURITY", 1., (0, 0.), 1.62, 0.055, WHITE, Ink::Enamel),
        House::Office => write("MEETING", -1., (0, 0.), 1.78, 0.075, WHITE, Ink::Enamel),
        House::Lab if s.n == Z => write("THEATRE", 1., (0, 0.), 1.78, 0.07, LABEL, Ink::White),
        House::Lab => write("CONSENT LAB", -1., (0, 0.), 1.78, 0.07, LABEL, Ink::White),
        House::Archive => write("ARCHIVE CORE", -1., (0, 0.5), 1.62, 0.055, WHITE, Ink::Enamel),
        House::Board => write("BOARDROOM", 1., (0, 0.), 1.62, 0.06, 0xe0b878, Ink::Gold),
        House::Shop => {
            if let Some(room) = faces(w, "SECOND-HAND CLINIC") {
                write("LIVE TWICE", -room, (0, 0.5), 1.90, 0.12, 0xbfe6e2, Ink::Enamel);
            } else if let Some(room) = faces(w, "PAWNBROKER") {
                if s.n == Z {
                    write("NO REFUNDS", -room, (0, 0.5), 2.02, 0.12, 0xe0b878, Ink::Gold);
                } else {
                    write("DREAMS BOUGHT", -room, (0, 0.35), 1.92, 0.16, 0xe0b878, Ink::Gold);
                }
            } else if let Some(room) = faces(w, "LONG NIGHT NOODLES") {
                write("STALL NOODLES", -room, (0, 0.5), 2.0, 0.14, 0xc8402c, Ink::Enamel);
            } else if let Some(room) = faces(w, "WORKS CANTEEN") {
                write("STALL TEA", -room, (0, 0.92), 1.95, 0.13, 0xd8cfb8, Ink::Enamel);
            }
        }
        // The landlord reminds everybody, and the works warn.
        House::Flat if faces(w, "THE COOK'S FLAT").is_none() && (s.p.0 * 3.7 + s.p.1).rem_euclid(2.) < 1.2 => {
            let room = if s.n == X { 1. } else { -1. };
            write("THINK OF THE RENT", room, (0, 0.06), s.p.1 + s.h - w.floor - 0.17, 0.034, 0xa8352a, Ink::White);
        }
        House::Works if s.n == X && s.p.1 < 4. => {
            let room = faces(w, "PUMP HALL").unwrap_or(1.);
            write("DANGER", -room, (0, 0.5), s.p.1 - s.h - w.floor + 0.16, 0.055, 0xc79a1e, Ink::Dark);
        }
        // The train, not the cabin of the foreman further east.
        House::Station if s.p.0 < -19. => write("TRANSIT CLOSED", 1., (-1, 0.7), s.p.1 + s.h - w.floor - 0.20, 0.052, 0xc9b98a, Ink::Dark),
        _ => {}
    }
    all.truncate(WORDS);
    all
}
/// Safety glass carries the mark of its maker.
pub(super) fn stamped(w: &Window) -> bool {
    w.sheet.make == Make::Toughened && w.sheet.n != Y && w.house != House::Gate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn words_stay_inside_their_pane_and_can_be_read_from_the_right_side() {
        let size = |name: &str| neon::find(name).map(|s| (s.wide, s.tall));
        let mut found = Vec::new();
        for w in glazing::windows() {
            for word in words(w, size) {
                let (wide, tall) = size(word.name).unwrap();
                let (wide, tall) = (wide * word.row * 0.5, tall * word.row * 0.5);
                let s = w.sheet;
                let up = word.mid.1 + w.floor - s.p.1;
                assert!(up + tall < s.h && up - tall > -s.h, "{word:?} is too high or too low in {w:?}");
                let pane = |i: &usize| {
                    let p = glazing::sheet(&level().w[*i]);
                    let x = word.mid.0 - (p.p - s.p).dot(s.u);
                    x - wide > -p.w && x + wide < p.w
                };
                assert!(w.panes.iter().any(pane), "{word:?} runs over the frame of {w:?}");
                found.push(word.name);
            }
        }
        for name in ["VOSS NEURAL", "MEETING", "THEATRE", "BOARDROOM", "LIVE TWICE", "NO REFUNDS", "TRANSIT CLOSED", "DANGER", "THINK OF THE RENT"] {
            assert!(found.contains(&name), "nobody wrote {name:?}");
        }
        // Somebody in front of a window that faces south reads towards the east.
        let south = glazing::windows().iter().find(|w| w.sheet.n == Z).unwrap();
        assert_eq!((reads(south, 1.), reads(south, -1.)), (1., -1.));
        let east = glazing::windows().iter().find(|w| w.sheet.n == X).unwrap();
        assert_eq!((reads(east, 1.), reads(east, -1.)), (-1., 1.));
    }

    #[test]
    fn a_few_old_panes_are_cracked_and_none_of_the_tower() {
        let mut count = 0;
        for w in crate::glazing::windows() {
            for &i in w.panes.iter().filter(|i| cracked(w, **i)) {
                assert!(w.sheet.make != Make::Toughened);
                println!("cracked: {:?} at {:?}", w.house, level().w[i].p);
                count += 1;
            }
        }
        assert!((4..20).contains(&count), "{count} cracked panes");
    }

    #[test]
    fn large_panes_of_the_tower_carry_a_band() {
        for w in glazing::windows().iter().filter(|w| stamped(w)) {
            assert!(look(w).print > 0., "nobody sees that there is glass: {w:?}");
            // The band is about 1.2 m above the floor.
            let low = w.sheet.p.1 - w.sheet.h - w.floor;
            assert!((-0.1..1.1).contains(&low) && w.sheet.p.1 + w.sheet.h - w.floor > 1.7, "no room for it in {w:?}");
        }
    }
}
