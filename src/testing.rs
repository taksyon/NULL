//! The page TESTING of the pause menu, and the small label that tells what is on.
//!
//! Left the switches, right the places to jump to. What they do is in cheats.rs. A
//! click or Enter flips a switch, and a place closes the menu and is there at once.
use super::*;
use crate::cheats::PLACES;

/// The switches in the order of the page, with a line of help for each.
const SWITCHES: [(&str, &str); 12] = [
    ("GOD MODE", "NOTHING HURTS. FALLING OUT OF THE WORLD PUTS YOU BACK. GUARDS STILL SEE YOU"),
    ("NOCLIP", "FLY THROUGH EVERYTHING. [JUMP] UP, [CROUCH] DOWN, [SPRINT] FAST, WHEEL FOR THE SPEED"),
    ("REFILL", "HEALTH, FLUX, ALL ROUNDS AND CAR BATTERIES. ALSO BRINGS YOU BACK AFTER DEATH"),
    ("GUARDS IGNORE YOU", "GUARDS, CAMERAS AND MACHINES DO NOT SEE OR HEAR YOU"),
    ("ENDLESS FLUX, ROUNDS", "POWERS AND SHOTS COST NOTHING"),
    ("SPEED OF TIME", "FOR EVERYTHING, YOU INCLUDED. LEFT AND RIGHT CHANGE IT TOO"),
    ("ALL UPGRADES", "INSTALLS ALL OF THEM. ONCE MORE TAKES ALL OF THEM OUT"),
    ("1000 CREDITS", "AND 10 SHARDS AND 4 BLUEPRINTS"),
    ("KILL GUARDS NEAR", "WITHIN 30 M. COUNTS FOR NO STATISTIC"),
    ("WAKE GUARDS NEAR", "WITHIN 30 M. THE SLEEPING AND THE DEAD GET UP AGAIN"),
    ("KEEP FOR A NEW GAME", "OFF: A RESTART ENDS ALL TEST FUNCTIONS"),
    ("EVERYTHING OFF", "BACK TO THE NORMAL RULES. WHAT YOU WERE GIVEN YOU KEEP"),
];
/// The line that also listens to left and right.
const PACE: usize = 5;
/// Number of things to choose on this page.
pub(in super::super) const COUNT: usize = SWITCHES.len() + PLACES.len();
/// Where the three columns begin, the first line, and the step from line to line.
const LEFT: [f32; 3] = [57., 480., 724.];
const TOP: f32 = 286.;
const STEP: f32 = 20.;
/// How many places stand in one column.
const TALL: usize = PLACES.len().div_ceil(2);
/// Where the values of the switches stand.
const VALUE: f32 = 300.;

/// Column and row of a line.
fn cell(i: usize) -> (usize, usize) {
    match i.checked_sub(SWITCHES.len()) {
        None => (0, i),
        Some(k) => (1 + k / TALL, k % TALL),
    }
}
/// The line in a column that is closest to a row.
fn line(column: usize, row: usize) -> usize {
    match column {
        0 => row.min(SWITCHES.len() - 1),
        c => SWITCHES.len() + ((c - 1) * TALL + row).min(PLACES.len() - 1),
    }
}

/// A key on this page. Returns whether it was one that only this page knows.
pub(super) fn key(ui: &mut Ui, k: i32, g: &mut Game) -> bool {
    match k {
        80 | 4 | 79 | 7 if ui.cursor == PACE => g.change_pace(if matches!(k, 79 | 7) { 1 } else { -1 }),
        80 | 4 | 79 | 7 => {
            let (column, row) = cell(ui.cursor);
            ui.cursor = line((column + if matches!(k, 79 | 7) { 1 } else { 2 }) % 3, row);
        }
        40 | 44 => match ui.cursor {
            0 => g.toggle_god(),
            1 => g.toggle_fly(),
            2 => g.refill(),
            3 => g.toggle_unseen(),
            4 => g.toggle_endless(),
            PACE => g.change_pace(1),
            6 => g.all_upgrades(),
            7 => g.windfall(),
            8 => g.kill_near(),
            9 => g.wake_near(),
            10 => g.toggle_keep(),
            11 => g.all_off(),
            i => {
                g.teleport(i - SWITCHES.len());
                ui.resume(g);
                return true;
            }
        },
        _ => return false,
    }
    // What came of it is told until the player looks at another line.
    ui.told = matches!(k, 40 | 44) || ui.cursor == PACE;
    true
}
/// The line under the mouse, if there is one.
pub(super) fn point(x: f32, y: f32) -> Option<usize> {
    let row = ((y - TOP + 6.) / STEP).floor();
    let column = LEFT.iter().rposition(|left| x >= left - 12.)?;
    let wide = [400., 236., 236.][column];
    if row < 0. || x > LEFT[column] + wide {
        return None;
    }
    let i = line(column, row as usize);
    (cell(i) == (column, row as usize)).then_some(i)
}

/// What stands to the right of a switch, and whether it is lit.
fn value(g: &Game, i: usize) -> (String, bool) {
    let c = &g.cheats;
    let switch = |on: bool, key: &str| (format!("{}{key}", if on { "ON" } else { "OFF" }), on);
    match i {
        0 => switch(c.god, "   F1"),
        1 => switch(c.fly, "   F2"),
        2 => ("F3".into(), false),
        3 => switch(c.unseen, "   F4"),
        4 => switch(c.endless, ""),
        PACE => (format!("{} %", c.pace), c.pace != 100),
        6 => {
            let n = g.owned.iter().filter(|o| **o).count();
            (format!("{n} OF {}", g.owned.len()), n == g.owned.len())
        }
        7 => (format!("{} NOW", g.credits), false),
        8 => (format!("{} UP", g.guards_near(true).len()), false),
        9 => (format!("{} DOWN", g.guards_near(false).len()), false),
        10 => switch(c.keep, ""),
        _ => (String::new(), false),
    }
}

pub(super) unsafe fn page(g: &Game, ui: &Ui, set: &Settings) {
    for (x, heading) in LEFT.iter().zip(["TEST FUNCTIONS", "TELEPORT", ""]) {
        text(*x, 258., heading, 1.5, ICE);
    }
    for i in 0..COUNT {
        let (column, row) = cell(i);
        let (x, y) = (LEFT[column], TOP + row as f32 * STEP);
        let on = i == ui.cursor;
        if on {
            rect(x - 12., y - 1., 4., 14., ICE, 1.);
        }
        let name = SWITCHES.get(i).map_or_else(|| PLACES[i - SWITCHES.len()].0, |s| s.0);
        text(x, y, name, 1.7, if on { ICE } else { WHITE });
        if column == 0 {
            let (value, lit) = value(g, i);
            text(VALUE, y, &value, 1.7, if lit { ICE } else { GOLD });
        }
    }
    let help = SWITCHES.get(ui.cursor).map_or("GO THERE AT ONCE", |s| s.1);
    text(57., 648., &set.keys.spell(help), 1.6, WHITE);
    let news = if ui.told { set.keys.spell(&g.msg) } else { "CLICK, OR ARROWS AND ENTER   /   ESC BACK".into() };
    text(57., 672., &news, 1.6, if ui.told { GOLD } else { DIM });
}

/// In the upper right corner, for as long as a test function is on.
pub(super) unsafe fn label(g: &Game, width: f32) {
    const SIZE: f32 = 1.3;
    let words = g.cheats.words().join("   ");
    if words.is_empty() {
        return;
    }
    let x = width - 34. - measure(&words, SIZE);
    text(x, 22., &words, SIZE, 0xa9b9c9);
    text(x - measure("TESTING", SIZE) - 12., 22., "TESTING", SIZE, 0xb98a4a);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every line is found by the mouse where it is drawn, stays on its side, and fits
    /// on the page.
    #[test]
    fn lines_are_found_where_they_are_drawn() {
        for i in 0..COUNT {
            let (column, row) = cell(i);
            let (x, y) = (LEFT[column], TOP + row as f32 * STEP);
            assert_eq!((point(x + 4., y), point(x + 180., y + 12.)), (Some(i), Some(i)));
            assert!(y + 12. < 645. && line(column, row) == i);
            if let Some(p) = i.checked_sub(SWITCHES.len()) {
                assert!(measure(PLACES[p].0, 1.7) < 230., "{}", PLACES[p].0);
            }
        }
        assert_eq!((point(20., 300.), point(60., 200.), point(60., TOP + STEP * 12.), point(1200., 300.)), (None, None, None, None));
        assert!(SWITCHES[PACE].0 == "SPEED OF TIME");
        assert!(SWITCHES.iter().all(|s| measure(s.0, 1.7) < VALUE - LEFT[0] - 6.));
        assert_eq!(crate::cheats::NEAR, 30., "the help says so");
        let keys = Settings::default().keys;
        assert!(SWITCHES.iter().all(|s| !keys.spell(s.1).contains('[')));
    }

    /// The keys walk through the whole page, and a place leads back into the game.
    #[test]
    fn the_page_works_with_keys() {
        let (mut ui, mut g, mut set) = (Ui { page: Page::Testing, ..Ui::default() }, Game::new(), Settings::default());
        ui.key(40, &mut g, &mut set);
        assert!(g.cheats.god);
        (0..PACE).for_each(|_| { ui.key(81, &mut g, &mut set); });
        ui.key(79, &mut g, &mut set);
        assert_eq!((g.cheats.pace, ui.cursor), (200, PACE));
        // The answer stays until another line is looked at.
        assert!(ui.told && ui.point(LEFT[0], TOP + STEP * PACE as f32) && ui.told);
        ui.key(81, &mut g, &mut set);
        assert!(!ui.told);
        ui.key(79, &mut g, &mut set);
        assert_eq!(cell(ui.cursor), (1, 6));
        ui.key(79, &mut g, &mut set);
        ui.key(79, &mut g, &mut set);
        assert_eq!(cell(ui.cursor), (0, 6));
        assert!(g.menu);
        ui.cursor = SWITCHES.len();
        ui.key(40, &mut g, &mut set);
        assert!(!g.menu && ui.started && g.cheats.god);
    }
}
