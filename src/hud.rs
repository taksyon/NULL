//! Everything drawn flat on top of the 3D picture: status bars, markers,
//! prompts, documents and menus.
//!
//! Coordinates are in a virtual screen that is always 720 units high and as wide
//! as the window's shape demands, so the layout scales with any resolution.
//! `text` and `measure` come from letters.rs. Capitals are 7 * size units high.
use super::*;
use crate::keys::ACTIONS;
use crate::settings::{Settings, LINES};

// Cameras: the count of hijacked ones, and the screen while looking through one.
#[path = "feed.rs"]
pub(super) mod feed;
// The card with the keys, shown when a mission begins.
#[path = "briefing.rs"]
mod briefing;
// The page after the mission, and the best results.
#[path = "debrief.rs"]
pub(super) mod debrief;
// At the grand piano.
#[path = "concert.rs"]
mod concert;
#[path = "callout.rs"]
mod callout;
// What the grapple would do, beside the crosshair.
#[path = "hooksign.rs"]
mod hook;
// The numbers beside the lens in the mask.
#[path = "magnified.rs"]
mod magnified;
// The page with the test functions, and the label while one is on.
#[path = "testing.rs"]
mod testing;

const DIM: u32 = 0x7f93a8;

/// Which page of the pause menu is open.
#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum Page {
    #[default]
    Main,
    Options,
    Controls,
    Testing,
}
/// Menu state. Not part of `Game`, since it is not part of the mission.
#[derive(Default)]
pub(super) struct Ui {
    pub page: Page,
    cursor: usize,
    /// How far the scene behind the title screen has faded to black.
    pub dark: f32,
    /// The action that gets the next key pressed.
    asking: Option<usize>,
    /// The first start says "jack in", later visits say "resume".
    pub started: bool,
    /// The page with the test functions tells what the last choice did.
    pub told: bool,
    /// RESTART MISSION was chosen once. It throws away everything since the last
    /// quicksave, and R is also the key for the next round: so it takes a second press.
    sure: bool,
}
/// What the window has to do after a key press in the menu.
#[derive(PartialEq)]
pub(super) enum Request {
    Nothing,
    Quit,
    /// Options changed. Apply them and write them to disk.
    Apply,
}
/// The controls stand in three columns: moving, fighting and looking, powers.
/// Each entry is the first action of a column, the last one is the end of the list.
const COLUMNS: [usize; 4] = [0, 12, 22, ACTIONS.len() + 1];
const HEADINGS: [&str; 3] = ["MOVE AND ACT", "FIGHT AND LOOK", "POWERS"];
/// Where the columns begin and how wide they are, the first line, and the step
/// from line to line.
const GRID: (f32, f32, f32, f32) = (57., 296., 284., 27.);
/// Column and row of a line of the controls.
fn cell(i: usize) -> (usize, usize) {
    let column = (1..3).rev().find(|c| i >= COLUMNS[*c]).unwrap_or(0);
    (column, i - COLUMNS[column])
}
const MAIN: [&str; 7] = ["RESUME", "OPTIONS", "CONTROLS", "TESTING", "LOAD QUICKSAVE", "RESTART MISSION", "QUIT"];
/// The line RESTART MISSION.
const AGAIN: usize = 5;
/// How far apart these lines are.
const MAIN_STEP: f32 = 42.;

impl Ui {
    /// Handle a key while the pause menu is open.
    pub fn key(&mut self, k: i32, g: &mut Game, set: &mut Settings) -> Request {
        let rows = match self.page {
            Page::Main => MAIN.len(),
            Page::Options => LINES,
            // One more to put everything back.
            Page::Controls => ACTIONS.len() + 1,
            Page::Testing => testing::COUNT,
        };
        if self.page == Page::Testing && testing::key(self, k, g) {
            return Request::Nothing;
        }
        self.told = false;
        let sure = std::mem::take(&mut self.sure);
        match k {
            80 | 4 | 79 | 7 if self.page == Page::Controls => {
                let (column, row) = cell(self.cursor);
                let to = (column + if matches!(k, 79 | 7) { 1 } else { 2 }) % 3;
                self.cursor = (COLUMNS[to] + row).min(COLUMNS[to + 1] - 1);
            }
            82 | 26 => self.cursor = (self.cursor + rows - 1) % rows,
            81 | 22 => self.cursor = (self.cursor + 1) % rows,
            // Escape goes back one page, and from the first page into the game.
            41 if self.page != Page::Main => self.open(Page::Main),
            41 => self.resume(g),
            // Left and right change options.
            80 | 4 | 79 | 7 if self.page == Page::Options => {
                set.adjust(self.cursor, if matches!(k, 79 | 7) { 1 } else { -1 });
                return Request::Apply;
            }
            40 | 44 => match self.page {
                Page::Controls if self.cursor < ACTIONS.len() => self.asking = Some(self.cursor),
                Page::Controls => {
                    set.keys = Default::default();
                    return Request::Apply;
                }
                Page::Options => {
                    set.adjust(self.cursor, 1);
                    return Request::Apply;
                }
                Page::Main => match self.cursor {
                    0 => self.resume(g),
                    1 => self.open(Page::Options),
                    2 => self.open(Page::Controls),
                    3 => self.open(Page::Testing),
                    4 => {
                        g.quickload();
                        self.entered(g);
                    }
                    AGAIN => self.restart(g, sure),
                    _ => return Request::Quit,
                },
                // Has answered above.
                Page::Testing => {}
            },
            // Only here: on the page of the keys, R is easily pressed by mistake.
            21 if self.page == Page::Main => {
                self.cursor = AGAIN;
                self.restart(g, sure);
            }
            _ => {}
        }
        Request::Nothing
    }
    /// Begin the mission again. The first press only asks, unless nothing would be lost.
    fn restart(&mut self, g: &mut Game, sure: bool) {
        let running = self.started && !g.won && g.hp > 0. && g.tally.time > 5.;
        if running && !sure {
            self.sure = true;
            return;
        }
        g.key(21);
        self.entered(g);
    }
    /// Whether the next input goes to [`Ui::answer`].
    pub fn waiting(&self) -> bool {
        self.asking.is_some()
    }
    /// Whether that input may also be a thumb button that is held down.
    pub fn can_wait(&self) -> bool {
        self.asking.is_some_and(crate::keys::Keys::can_wait)
    }
    /// The key or mouse button for the action that was asked about. Escape changes
    /// nothing.
    pub fn answer(&mut self, input: i32, set: &mut Settings) {
        let Some(action) = self.asking else { return };
        if input == 41 || set.keys.bind(action, input) {
            self.asking = None;
        }
    }
    /// The mouse points at (x, y) on the virtual screen. Returns whether there is
    /// something to click on.
    pub fn point(&mut self, x: f32, y: f32) -> bool {
        // Same places as in `menu` below.
        let (top, step, rows) = match self.page {
            Page::Main => (270., MAIN_STEP, MAIN.len()),
            Page::Options => (251., 22., LINES),
            Page::Controls => {
                let column = ((x - GRID.0 + 12.) / GRID.1).floor();
                let row = ((y - GRID.2 + 6.) / GRID.3).floor();
                if !(0. ..3.).contains(&column) || row < 0. {
                    return false;
                }
                let cell = COLUMNS[column as usize] + row as usize;
                let on = cell < COLUMNS[column as usize + 1];
                if on {
                    self.cursor = cell;
                }
                return on;
            }
            Page::Testing => {
                let line = testing::point(x, y);
                self.told &= line.is_none_or(|l| l == self.cursor);
                self.cursor = line.unwrap_or(self.cursor);
                return line.is_some();
            }
        };
        let row = ((y - top) / step).floor();
        let on = (40. ..640.).contains(&x) && row >= 0. && (row as usize) < rows;
        if on {
            self.sure &= self.cursor == row as usize;
            self.cursor = row as usize;
        }
        on
    }
    fn open(&mut self, page: Page) {
        self.page = page;
        self.cursor = 0;
        self.told = false;
    }
    fn resume(&mut self, g: &mut Game) {
        g.menu = false;
        self.entered(g);
    }
    /// The menu may just have been left, by whatever way: resumed, restarted, or with a
    /// quicksave, which also works from the title screen. From then on F5 saves and Escape
    /// opens the pause menu. That one begins at RESUME again, so that Escape and Enter never
    /// restart or load a second time by mistake.
    pub fn entered(&mut self, g: &Game) {
        if !g.menu {
            self.started = true;
            self.open(Page::Main);
        }
    }
}

/// Where a point in the world appears on the virtual screen.
struct Lens {
    eye: V,
    forward: V,
    right: V,
    up: V,
    width: f32,
    slope: f32,
}
impl Lens {
    fn new(g: &Game, width: f32, slope: f32) -> Self {
        let (eye, yaw, pitch, roll) = g.sight();
        let c = hall::Camera::new(eye, yaw, pitch, 1., slope).rolled(roll);
        Self { eye, forward: c.forward, right: c.right, up: c.up(), width, slope }
    }
    /// Screen position, and whether the point is in front of the camera.
    fn at(&self, p: V) -> (f32, f32, bool) {
        let d = p - self.eye;
        let depth = d.dot(self.forward);
        let scale = 360. / (self.slope * depth.max(0.1));
        (
            self.width / 2. + d.dot(self.right) * scale,
            360. - d.dot(self.up) * scale,
            depth > 0.1,
        )
    }
}

unsafe fn centered(x: f32, y: f32, s: &str, z: f32, c: u32) {
    text(x - measure(s, z) * 0.5, y, s, z, c);
}
/// Text on a dark plate that fits its length.
unsafe fn plate(x: f32, y: f32, s: &str, z: f32, c: u32) {
    let w = measure(s, z);
    rect(x - w / 2. - 12., y - 8., w + 24., 7. * z + 16., INK, 0.86);
    centered(x, y, s, z, c);
}
/// A small square standing on its corner.
unsafe fn diamond(x: f32, y: f32, r: f32, c: u32, a: f32) {
    color(c, a);
    for p in [V(x, y - r, 0.), V(x + r, y, 0.), V(x, y + r, 0.), V(x - r, y, 0.)] {
        vertex(p);
    }
}

/// Draw the whole overlay. `width` is the virtual screen width.
pub(super) unsafe fn draw(
    g: &Game,
    view: &View,
    width: f32,
    slope: f32,
    reach: Option<Reach>,
) {
    let (ui, set) = (&view.ui, &view.settings);
    letters::begin();
    glBegin(7);
    if g.won && !g.away() {
        // The way out (departure.rs): nothing but the picture, and the dark that closes over it.
        rect(0., 0., width, 720., 0, g.leaving_dark());
    } else if g.won || g.hp <= 0. {
        debrief::draw(g, &view.debrief, width);
    } else if g.menu {
        menu(g, ui, set, width);
    } else if g.shop {
        shop(g, set, width);
    } else {
        playing(g, view, &Lens::new(g, width, slope), reach);
        if let Some(i) = g.reading {
            document(i, set, width);
        } else if g.journal {
            journal(g, width);
        }
    }
    glEnd();
    letters::finish();
}

unsafe fn title(width: f32, sub: &str) {
    rect(0., 0., width, 720., INK, 0.47);
    rect(0., 0., 640., 720., INK, 0.91);
    heading(sub);
}
pub(super) unsafe fn heading(sub: &str) {
    rect(54., 55., 48., 5., ICE, 1.);
    text(55., 80., "NULL", 17., WHITE);
    text(57., 222., sub, 2., ICE);
}

unsafe fn menu(g: &Game, ui: &Ui, set: &Settings, width: f32) {
    if ui.started {
        // The options leave the right side clear, to judge the picture by.
        rect(0., 0., width, 720., INK, if ui.page == Page::Options { 0.1 } else { 0.47 });
        rect(0., 0., if matches!(ui.page, Page::Controls | Page::Testing) { width } else { 640. }, 720., INK, 0.91);
        heading("MISSION 01   /   A DEBT OF MEMORY   /   2189");
    } else {
        // Nothing hides the scene except where there is something to read.
        rect(0., 0., width, 720., INK, ui.dark);
        shade(0., 0., 420., 720., 0.88, 0.7);
        shade(420., 0., 480., 720., 0.7, 0.);
        if matches!(ui.page, Page::Controls | Page::Testing) {
            rect(0., 0., width, 720., INK, 0.6);
        }
        heading("MISSION 01   /   A DEBT OF MEMORY   /   2189");
    }
    match ui.page {
        Page::Main => {
            for (i, label) in MAIN.iter().enumerate() {
                let y = 282. + i as f32 * MAIN_STEP;
                let on = i == ui.cursor;
                if on {
                    rect(56., y - 11., 372., 36., ICE, 1.);
                }
                let label = match i {
                    0 if !ui.started => "JACK IN",
                    AGAIN if ui.sure => "SURE? PRESS AGAIN",
                    _ => label,
                };
                text(74., y, label, 2.4, if on { INK } else { WHITE });
            }
            for (i, line) in [
                "DIRECTOR VOSS SOLD THE DISTRICT'S MEMORIES.",
                "GET INTO HIS TOWER. STOP HIM. GET OUT.",
            ]
            .iter()
            .enumerate()
            {
                text(57., 590. + i as f32 * 26., line, 2., GOLD);
            }
            text(57., 668., "MOUSE, OR ARROWS AND ENTER", 1.6, DIM);
            if g.timer > 0. {
                text(330., 668., &set.keys.spell(&g.msg), 1.6, GOLD);
            }
        }
        Page::Options => {
            for i in 0..LINES {
                let (name, value) = set.line(i);
                let y = 256. + i as f32 * 22.;
                let on = i == ui.cursor;
                text(57., y, name, 2., if on { ICE } else { WHITE });
                text(400., y, &value, 2., if on { ICE } else { GOLD });
                if on {
                    rect(40., y, 5., 14., ICE, 1.);
                }
            }
            text(57., 640., "CLICK, OR LEFT AND RIGHT TO CHANGE   /   ESC BACK", 1.6, DIM);
            text(57., 664., "F6 AND F7 CHANGE THE FIELD OF VIEW AT ANY TIME", 1.6, DIM);
        }
        Page::Testing => testing::page(g, ui, set),
        Page::Controls => {
            for (i, heading) in HEADINGS.iter().enumerate() {
                text(GRID.0 + i as f32 * GRID.1, 256., heading, 1.5, ICE);
            }
            for i in 0..=ACTIONS.len() {
                let (column, row) = cell(i);
                let (x, y) = (GRID.0 + column as f32 * GRID.1, GRID.2 + row as f32 * GRID.3);
                let on = i == ui.cursor;
                if on {
                    rect(x - 12., y - 1., 4., 14., ICE, 1.);
                }
                let c = if on { ICE } else { WHITE };
                let Some(action) = ACTIONS.get(i) else {
                    text(x, y, "ALL BACK TO NORMAL", 1.7, c);
                    break;
                };
                text(x, y, action.0, 1.7, c);
                let key = x + if column == 2 { 172. } else { 138. };
                if ui.asking == Some(i) {
                    text(key, y, if ui.can_wait() { "PRESS OR HOLD" } else { "PRESS A KEY" }, 1.7, RED);
                } else {
                    text(key, y, set.keys.name(i), 1.7, if on { ICE } else { GOLD });
                }
            }
            // Not a key of its own, so it cannot be moved. It goes where SPRINT goes.
            let (x, y) = (GRID.0 + GRID.1, GRID.2 + (COLUMNS[2] - COLUMNS[1]) as f32 * GRID.3);
            text(x, y, "LOOK CLOSER", 1.7, DIM);
            text(x + 138., y, &set.keys.spell("[SPRINT] + WHEEL"), 1.7, DIM);
            let help = match (ui.asking, ACTIONS.get(ui.cursor)) {
                (Some(_), _) if ui.can_wait() => "TAP A THUMB BUTTON, OR HOLD IT DOWN TO USE THE HOLD.  ESC LEAVES IT AS IT WAS",
                (Some(_), _) => "ANY KEY OR MOUSE BUTTON.  ESC LEAVES IT AS IT WAS",
                (_, Some(action)) => action.3,
                _ => "EVERY KEY AS IT WAS WHEN THE GAME WAS NEW",
            };
            text(57., 648., help, 1.6, WHITE);
            text(57., 672., "F5 SAVE   F8 LOAD   F6 F7 FIELD OF VIEW   F9 F10 VOLUME   F11 FULLSCREEN   ESC BACK", 1.6, DIM);
        }
    }
}

/// Where the lines of the upgrade screen begin, and how far apart they are.
const SHOP: (f32, f32) = (97., 38.2);
/// Which upgrade the mouse points at, on a virtual screen this wide.
pub(super) fn point_shop((x, y): (f32, f32), width: f32) -> Option<usize> {
    let half = UPGRADES.len().div_ceil(2);
    let column = ((x - 44.) / ((width - 112.) / 2.)).floor();
    let row = ((y - SHOP.0 + 8.) / SHOP.1).floor();
    let on = (0. ..2.).contains(&column) && (0. ..half as f32).contains(&row);
    // An odd number of offers leaves the last place of the right column empty.
    on.then(|| column as usize * half + row as usize).filter(|i| *i < UPGRADES.len())
}
unsafe fn shop(g: &Game, set: &Settings, width: f32) {
    rect(0., 0., width, 720., INK, 0.93);
    text(56., 40., "UPGRADES", 5., WHITE);
    text(
        400.,
        52.,
        &format!("{} CREDITS     {} SHARDS     {} BLUEPRINTS", g.credits, g.shards, g.plans),
        2.4,
        GOLD,
    );
    let half = UPGRADES.len().div_ceil(2);
    let column = (width - 112.) / 2.;
    for (i, o) in UPGRADES.iter().enumerate() {
        let x = 56. + (i / half) as f32 * column;
        let y = SHOP.0 + (i % half) as f32 * SHOP.1;
        let on = i == g.cursor;
        if on {
            rect(x - 12., y - 8., column - 16., 37., STEEL, 0.75);
            rect(x - 12., y - 8., 4., 37., ICE, 1.);
        }
        let owned = g.owned[i];
        let price = if owned {
            "INSTALLED".into()
        } else if o.plans > 0 {
            format!("BLUEPRINT + {} CR", o.credits)
        } else if o.shards > 0 {
            format!("{} SHARD{}", o.shards, if o.shards > 1 { "S" } else { "" })
        } else {
            format!("{} CR", o.credits)
        };
        let affordable = g.affords(o);
        let c = if owned {
            ICE
        } else if affordable {
            WHITE
        } else {
            DIM
        };
        text(x, y - 4., o.name, 2., c);
        text(x, y + 17., o.group, 1.4, ICE);
        text(x + 78., y + 17., &set.keys.spell(o.effect), 1.4, 0xa9b9c9);
        let end = x + column - 40.;
        text(end - measure(&price, 1.5), y + 3., &price, 1.5, if owned { ICE } else { GOLD });
    }
    text(56., 676., &set.keys.spell("CLICK, OR ARROWS AND ENTER TO INSTALL   /   [UPGRADES] TO RETURN"), 1.8, GOLD);
}

unsafe fn document(i: usize, set: &Settings, width: f32) {
    let (heading, lines) = NOTES[i];
    let x = width / 2. - 360.;
    rect(0., 0., width, 720., INK, 0.6);
    rect(x, 120., 720., 470., 0x0d1826, 0.97);
    rect(x, 120., 720., 4., ICE, 1.);
    text(x + 36., 150., heading, 2.4, ICE);
    for (j, line) in lines.iter().enumerate() {
        text(x + 36., 206. + j as f32 * 32., line, 2.2, WHITE);
    }
    text(x + 36., 556., &set.keys.spell("[USE]   /   CLOSE"), 1.7, GOLD);
}

unsafe fn journal(g: &Game, width: f32) {
    let x = width - 640.;
    let goals = g.goals();
    rect(x, 110., 612., 80. + goals.len() as f32 * 32., INK, 0.92);
    text(x + 24., 130., "OBJECTIVES", 2.4, ICE);
    for (i, o) in goals.iter().enumerate() {
        let y = 172. + i as f32 * 32.;
        let c = if o.done { ICE } else { DIM };
        diamond(x + 32., y + 6., 6., c, if o.done { 1. } else { 0.5 });
        let c = match (o.done, o.optional) {
            (true, _) => DIM,
            (false, true) => WHITE,
            (false, false) => GOLD,
        };
        text(x + 52., y, &o.text, 1.8, c);
    }
}

/// Status display during the mission.
unsafe fn playing(g: &Game, view: &View, lens: &Lens, reach: Option<Reach>) {
    let set = &view.settings;
    let width = lens.width;
    let x = width / 2.;
    // Red when hurt.
    rect(0., 0., width, 720., RED, g.hit);
    testing::label(g, width);
    if g.block {
        rect(x - 60., 356., 24., 8., ICE, 0.8);
        rect(x + 36., 356., 24., 8., ICE, 0.8);
    }

    // Looking through a camera, there is only what the camera's own screen shows.
    if let Some(i) = g.remote.filter(|&i| i < g.cams.len()) {
        feed::screen(g, set, lens, i);
        if g.timer > 0. {
            plate(x, 505., &set.keys.spell(&g.msg), 2., WHITE);
        }
        if set.subtitles {
            subtitles(g, x, SPEECH);
        }
        feed::count(g);
        status(g);
        powers(g, set, view.thumb.progress(&set.keys), x);
        return;
    }

    // At the piano there are only the keys, and whatever comes up behind the player.
    if g.at_piano() {
        awareness(g, lens);
        concert::draw(g, set, lens);
        if g.timer > 0. {
            plate(x, 505., &set.keys.spell(&g.msg), 2., WHITE);
        }
        return;
    }

    // Nor at the arcade machine, whose own display says the rest.
    if g.at_cabinet() {
        awareness(g, lens);
        if g.cabinet.held {
            plate(x, 676., &set.keys.spell(if g.cabinet.moth.running() { "[FORWARD] [LEFT] [BACK] [RIGHT]  /  FLY      [JUMP]  /  FOLD WINGS      [USE]  /  LET GO" } else { "[JUMP]  /  START      [USE]  /  LET GO" }), 1.5, 0xa9c6d4);
        }
        if g.timer > 0. {
            // Up on the head of the machine, where it covers nothing of the flight.
            plate(x, 40., &set.keys.spell(&g.msg), 2., WHITE);
        }
        if set.subtitles {
            // Under the machine's own screen, just above the keys.
            subtitles(g, x, 656.);
        }
        return;
    }

    // Objective marker, clamped to the screen edges.
    // Between two places there is nothing to point at: the arrow and the distance are
    // gone until a Glitch has landed.
    let landed = g.rift.age >= rift::LANDING;
    let told = g.timer > 0. && !g.engrossed();
    let mut goal = None;
    if let Some((place, name)) = g.waypoint().filter(|_| set.marker) {
        let (mut mx, my, ahead) = lens.at(place + Y * 2.4);
        if !ahead {
            // Behind the camera the projection flips. Push it to one side.
            mx = if mx > x { 0. } else { width };
        }
        let mx = mx.clamp(60., width - 60.);
        let my = my.clamp(98., if told { 500. } else { 520. });
        // Whoever looks through the lens wants to see what is there.
        if landed && g.optic < 0.5 {
            goal = Some((mx, my));
            let label = format!("{} M", (place - g.b.p).len() as i32);
            centered(mx, my, &label, 2., GOLD);
            diamond(mx, my + 26., 6., INK, 0.8);
            diamond(mx, my + 26., 4., GOLD, 1.);
        }
        nightmare::caption(g, 46., 36., name, 2.4, WHITE, set.flashes, 0);
    } else {
        let open = g.goals().into_iter().find(|o| !o.done && !o.optional);
        if let Some(o) = open {
            text(46., 36., &o.text, 2.4, WHITE);
        }
    }
    // Where, and what to do. A single line on the left holds it together.
    rect(32., 34., 3., 58., ICE, 0.9);
    let place = g.zone_at(g.b.p + Y * 0.5).map_or("THE EDGE", |z| z.name);
    nightmare::caption(g, 46., 60., place, 1.5, 0xa9b9c9, set.flashes, 1);
    text(46., 80., &format!("{} CR", g.credits), 1.5, GOLD);
    text(110., 80., &format!("{} SHARDS", g.shards), 1.5, 0xff8fe0);

    awareness(g, lens);
    feed::distances(g, lens);

    // Alarm and lasting security level.
    if g.alarm > 0. {
        let c = if (g.clock * 3.).fract() < 0.6 { RED } else { WHITE };
        plate(x, 40., "ALARM", 2.4, c);
    }
    for i in 0..g.heat {
        rect(x - 30. + i as f32 * 22., 76., 16., 4., RED, 0.9);
    }

    crosshair(g, x, reach);
    magnified::dial(g, lens);
    hook::sign(g, set, lens);
    callout::draw(g, lens, &reach, goal);
    if g.windup.is_some_and(|t| t > heave::LEAST) {
        // How much force is behind the throw. Gold when there is no more to gain.
        let full = g.force();
        rect(x - 90., 463., 180., 5., INK, 0.8);
        rect(x - 90., 463., 180. * full.max(0.03), 5., if full >= 1. { GOLD } else { WHITE }, 0.95);
    }
    if let Some((_, left)) = g.grab {
        rect(x - 60., 420., 120., 6., INK, 0.9);
        rect(x - 60., 420., 120. * (1. - left / 2.4).clamp(0.05, 1.), 6., ICE, 1.);
    } else if g.remote.is_none() && g.optic < 0.5 {
        if g.prey().is_some() {
            plate(x, 405., &set.keys.spell("[BLADE]  /  DROP KILL      [SUBDUE]  /  KNOCK OUT"), 2., RED);
        } else if g.unsuspecting().is_some() {
            // An arm around the neck reaches less far than a lunge.
            let choke = if g.holdable().is_some() { "      [SUBDUE]  /  CHOKE" } else { "" };
            plate(x, 405., &set.keys.spell(&format!("[BLADE]  /  ASSASSINATE{choke}")), 2., RED);
        } else if g.dangling().is_some() {
            plate(x, 405., &set.keys.spell("[BLADE]  /  PULL DOWN AND KILL      [SUBDUE]  /  PULL DOWN"), 2., RED);
        } else if let Some(close) = g.tempting() {
            let how = if close { "[BLADE]  /  CUT IT LOOSE" } else { "[FIRE]  /  CUT IT LOOSE" };
            plate(x, 405., &set.keys.spell(how), 2., RED);
        }
        if g.beside_a_stop() {
            plate(x, 405., &set.keys.spell("[JUMP]  /  STEP ONTO THE LEDGE"), 2., ICE);
        }
        if g.under_line() {
            plate(x, 405., &set.keys.spell("[JUMP]  /  RIDE THE ROPE DOWN"), 2., ICE);
        }
        // Nobody thinks of carrying somebody who has not even hit the floor yet.
        let falling = |i: usize| {
            let m = &g.guards[i].motion;
            m.act == crate::motion::Act::Fall && m.time < 0.7
        };
        if let Some(what) = g.target_use().filter(|u| !matches!(u, world::Use::Lift(i) if falling(*i))) {
            // With something to throw in the hand, say how.
            let throw = match what {
                world::Use::Drop if g.held.is_some() => "[BLADE]  /  THROW      ",
                _ if g.carry.is_some() => "[FIRE]  /  THROW      ",
                _ => "",
            };
            // A sleeper on the shoulder: how far it still is until he can be bound (mercy.rs).
            let bind = match g.binding() {
                Some(0) => "      FAR ENOUGH TO BIND HIM".to_string(),
                Some(n) => format!("      {n} M MORE TO BIND HIM"),
                None => String::new(),
            };
            plate(x, 435., &set.keys.spell(&format!("{throw}[USE]  /  {}{bind}", g.use_label(what))), 2., GOLD);
        }
    }
    if told {
        let words = set.keys.spell(&g.msg);
        // At the spyglass the sentence stands above the view: lower down it covered the lens's own numbers.
        let high = if g.spyglass.on() { 70. } else { message(goal, x, measure(&words, 2.)) };
        plate(x, high, &words, 2., WHITE);
    } else if let Some(tip) = g.tips.line().filter(|_| set.hints && !g.engrossed()) {
        // Help by situation (tips.rs): smaller and paler than a message, and high up (`tip_at`).
        let words = set.keys.spell(tip);
        let wide = measure(&words, 1.5);
        let y = tip_at(goal, x, wide, if g.spyglass.on() { 1. } else { g.optic });
        rect(x - wide / 2. - 12., y - 8., wide + 24., 7. * 1.5 + 16., INK, 0.86);
        text(x - wide * 0.5, y, &words, 1.5, 0xa9c6d4);
    }
    hints(g, lens);
    if set.subtitles {
        subtitles(g, x, SPEECH);
    }

    briefing::card(g, set, width);
    feed::count(g);
    status(g);
    launcher(g, set, width);
    powers(g, set, view.thumb.progress(&set.keys), x);
}

/// How high the line of help (tips.rs) stands on the virtual screen of 720 lines. It used to stand
/// in the lower middle with the messages, and that is where the fist and the blade pump at a sprint,
/// where the boot lies in a slide, where the own legs come up at a glance down, and where the whole
/// body is when it is seen from outside. Up here, a little above the upper third, there is only
/// street and sky: below the alarm and its marks, above the crosshair, the prompts and every hand.
/// The marker of the goal wanders, so the line steps up when it would cover it, as a message
/// steps down. At the spyglass and with the lens of the mask up (`glass`, 0..1) the middle belongs
/// to what is looked at: the line goes up to the rim with the lens, as softly as the lens rises.
const TIP: f32 = 168.;
fn tip_at(goal: Option<(f32, f32)>, x: f32, wide: f32, glass: f32) -> f32 {
    let t = glass.clamp(0., 1.);
    let y = TIP - (TIP - 70.) * t * t * (3. - 2. * t);
    let covered = goal.is_some_and(|(mx, my)| (mx - x).abs() < wide * 0.5 + 42. && my > y - 42. && my < y + 25.);
    if covered { TIP - 64. } else { y }
}

/// How high a message stands: lower than usual while the marker of the goal is where it would be, so
/// that nobody loses the way because of a sentence.
fn message(goal: Option<(f32, f32)>, x: f32, wide: f32) -> f32 {
    let covered = goal.is_some_and(|(mx, my)| (mx - x).abs() < wide * 0.5 + 42. && my > 463. && my < 530.);
    if covered { 548. } else { 505. }
}

/// A dark patch that fades out towards one side, behind the status displays.
unsafe fn shade(x: f32, y: f32, w: f32, h: f32, left: f32, right: f32) {
    color(INK, left);
    vertex(V(x, y, 0.));
    color(INK, right);
    vertex(V(x + w, y, 0.));
    vertex(V(x + w, y + h, 0.));
    color(INK, left);
    vertex(V(x, y + h, 0.));
}
/// A straight stroke, for the little drawings of the powers.
unsafe fn stroke(a: (f32, f32), b: (f32, f32), thick: f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let k = thick * 0.5 / (dx * dx + dy * dy).sqrt().max(0.01);
    let (nx, ny) = (-dy * k, dx * k);
    for (p, s) in [(a, 1.), (b, 1.), (b, -1.), (a, -1.)] {
        vertex(V(p.0 + nx * s, p.1 + ny * s, 0.));
    }
}

/// Seconds the light has to stay in a new band before the word beside the meter changes.
const WORD_HOLDS: f32 = 0.3;
thread_local! {
    /// The word of the light meter as shown (0 HIDDEN, 1 DIM, 2 EXPOSED, 9 none yet), the one
    /// the light asks for, and the step since which it has asked.
    static WORD: std::cell::Cell<(u8, u8, u32)> = const { std::cell::Cell::new((9, 9, 0)) };
}

/// Health, Flux and how visible the player is.
unsafe fn status(g: &Game) {
    const LONG: f32 = 190.;
    shade(0., 606., 330., 114., 0.75, 0.);
    let full = (g.hp / g.vitality()).clamp(0., 1.);
    let low = full < 0.3 && (g.clock * 2.5).fract() < 0.5;
    text(34., 624., "VITAL", 1.5, if low { RED } else { WHITE });
    text(34., 650., "FLUX", 1.5, ICE);
    for (y, share, c) in [(626., full, RED), (652., g.energy / 100., ICE)] {
        rect(86., y, LONG, 6., 0x6f8296, 0.25);
        rect(86., y, LONG * share, 6., c, 1.);
        // A bright end makes small changes easier to see.
        rect(86. + LONG * share - 2., y - 2., 2., 10., WHITE, if share > 0. { 0.9 } else { 0. });
    }
    // One mark per Glitch the present charge still pays for.
    let cost = g.glitch_cost();
    for i in 1..=(100. / cost) as i32 {
        let at = i as f32 * cost;
        rect(86. + LONG * at / 100., 660., 2., 3., if g.energy >= at { ICE } else { DIM }, 0.9);
    }
    let standing = if g.cloak > 0. { guest::Standing::Stranger } else { g.standing() };
    // Light, in a word as well: that decides whether to stay or to move.
    let light = if g.cloak > 0. { 0. } else { g.light };
    let (word, c) = match light {
        _ if g.shrouded() && g.cloak <= 0. => ("SHROUDED", ICE),
        _ if standing == guest::Standing::Guest => ("CUSTOMER", ICE),
        _ if standing == guest::Standing::Odd => ("WALK NORMALLY", if g.patience > 0. { GOLD } else { RED }),
        _ if standing == guest::Standing::Astray => ("STAFF ONLY", if g.patience > 0. { GOLD } else { RED }),
        _ if g.mingled && g.cloak <= 0. => ("IN THE CROWD", ICE),
        l => {
            // The bar shows the light as it is at every moment. The word beside it waits:
            // at the start of a slide the light drops within a tenth of a second while the
            // whole picture moves, and a word that flips then is one more thing that
            // jumps. So a new word has to hold for a moment before it is shown. This is
            // memory of the display only: no rule reads it, and it is not saved.
            let now = if l < 0.22 { 0 } else if l < 0.5 { 1 } else { 2 };
            let shown = WORD.with(|w| {
                let (mut shown, mut next, mut since) = w.get();
                let waited = g.beat.wrapping_sub(since);
                // A loaded game or a new one: the count of steps jumped, nothing is kept.
                if shown > 2 || waited > 240 {
                    (shown, next, since) = (now, now, g.beat);
                } else if now == shown {
                    (next, since) = (now, g.beat);
                } else if now != next {
                    (next, since) = (now, g.beat);
                } else if waited as f32 / 120. >= WORD_HOLDS {
                    shown = now;
                }
                w.set((shown, next, since));
                shown
            });
            [("HIDDEN", 0x7f93a8), ("DIM", 0xc7a878), ("EXPOSED", GOLD)][shown as usize]
        }
    };
    text(34., 676., "LIGHT", 1.5, DIM);
    rect(86., 680., LONG, 3., 0x6f8296, 0.25);
    rect(86., 680., LONG * light, 3., GOLD, 0.95);
    text(86. + LONG + 10., 676., word, 1.4, c);
}

/// The ARC runs on a battery: ten cells and a bolt, in the place of the number of rounds.
/// The cells are red when there is too little left to strike.
unsafe fn battery(edge: f32, top: f32, g: &Game) {
    let a = &g.arc;
    let left = edge - 52.;
    let c = if a.charge < 20. { RED } else { GOLD };
    // The case, with its pole on the right.
    rect(left, top, 48., 2., c, 0.8);
    rect(left, top + 20., 48., 2., c, 0.8);
    rect(left, top, 2., 22., c, 0.8);
    rect(left + 46., top, 2., 22., c, 0.8);
    rect(left + 48., top + 7., 4., 8., c, 0.8);
    for k in 0..10 {
        let part = (a.charge / 10. - k as f32).clamp(0., 1.);
        let x = left + 4. + k as f32 * 4.1;
        rect(x, top + 4., 3.1, 14., 0x6f8296, 0.22);
        // It charges from below, and runs out the same way.
        rect(x, top + 18. - 14. * part, 3.1, 14. * part, c, if a.lit { 1. } else { 0.85 });
    }
    // The bolt: three strokes, brighter while it burns.
    let (x, glow) = (left - 15., 0.55 + 0.45 * a.on);
    for (k, (dx, dy, w)) in [(5., 0., 4.), (3.5, 4., 4.), (2., 8., 8.), (5., 12., 4.), (3.5, 16., 3.)].iter().enumerate() {
        rect(x + dx, top + dy, *w, 4. + (k == 4) as u8 as f32, if a.on > 0. { WHITE } else { c }, glow);
    }
}

/// From line to line in the list of rounds, and its upper edge. The card with the keys
/// (briefing.rs) ends above it, because both are there in the first half minute.
const ROW: f32 = 21.;
const LIST: f32 = 588. - ROW * AMMO.len() as f32;

/// The loaded round, and what else is in the bracelet.
unsafe fn launcher(g: &Game, set: &Settings, width: f32) {
    let edge = width - 34.;
    shade(width - 330., 606., 330., 114., 0., 0.75);
    let left = g.ammo[g.round];
    let count = format!("{left:02}");
    let name = AMMO[g.round];
    match g.round {
        ARC => battery(edge, 624., g),
        _ => text(edge - measure(&count, 5.), 624., &count, 5., if left > 0 { GOLD } else { RED }),
    }
    let name_at = edge - if g.round == ARC { 78. } else { 66. };
    text(name_at - measure(name, 2.4), 624., name, 2.4, WHITE);
    let hint = set.keys.spell(if g.round == ARC { "HOLD [FIRE]" } else if g.optic > 0.5 { "[NEXT ROUND]" } else { "[NEXT ROUND] / WHEEL" });
    text(name_at - measure(&hint, 1.4), 648., &hint, 1.4, DIM);
    // One short bar for every kind of round.
    for (i, n) in g.ammo.iter().enumerate() {
        let x = edge - (g.ammo.len() - i) as f32 * 16.;
        let on = i == g.round;
        rect(x + 4., 676., 12., 4., 0x6f8296, 0.25);
        let full = if i == ARC { 100. } else { 12. };
        rect(x + 4., 676., 12. * (*n as f32 / full).min(1.), 4., if on { GOLD } else { WHITE }, if on { 1. } else { 0.55 });
    }
    // While choosing: the whole list, with the chosen one lit.
    let fade = (g.picked / 0.4).min(1.);
    if fade <= 0. {
        return;
    }
    let top = LIST + 8.;
    shade(width - 250., LIST, 250., ROW * AMMO.len() as f32 + 12., 0., 0.7 * fade);
    // The widest number, a full battery, decides where the names end.
    let names = edge - measure("100%", 1.9) - 10.;
    for (i, (name, n)) in AMMO.iter().zip(&g.ammo).enumerate() {
        let y = top + i as f32 * ROW;
        let c = match i {
            _ if *n <= 0 => 0x5b6a7a,
            i if i == g.round => GOLD,
            _ => 0xb6c4d0,
        };
        if i == g.round {
            rect(width - 6., y - 2., 6., ROW - 3., GOLD, fade);
        }
        let count = if i == ARC { format!("{n}%") } else { format!("{n:02}") };
        text(edge - measure(&count, 1.9), y, &count, 1.9, c);
        text(names - measure(name, 1.9), y, name, 1.9, c);
    }
}

/// The five powers: which are running, and which the charge is enough for.
/// `coming` is a power whose thumb button is being held, and how far along it is.
unsafe fn powers(g: &Game, set: &Settings, coming: Option<(i32, f32)>, middle: f32) {
    const BOX: f32 = 38.;
    const NAMES: [&str; 5] = ["GLITCH", "TIME", "HACK", "PUSH", "VEIL"];
    // Their keys, see keys.rs.
    const CASTS: [&str; 5] = ["[GLITCH]", "[OVERCLOCK]", "[GHOSTWIRE]", "[IMPULSE]", "[BLACKOUT]"];
    for (i, name) in NAMES.iter().enumerate() {
        let (x, y) = (middle + (i as f32 - 2.5) * 56. + 9., 650.);
        // Seconds left of a power that is running, as a share of its height.
        let running = match i {
            1 => g.slow / 5.,
            4 => g.cloak / 5.,
            _ => 0.,
        }
        .clamp(0., 1.);
        let ready = g.energy >= g.cost(i);
        let c = if running > 0. {
            INK
        } else if ready {
            ICE
        } else {
            0x5b6a7a
        };
        rect(x, y, BOX, BOX, INK, 0.62);
        rect(x, y + BOX * (1. - running), BOX, BOX * running, ICE, 0.9);
        rect(x, y + BOX - 2., BOX, 2., if ready { ICE } else { 0x5b6a7a }, 0.8);
        color(c, 1.);
        let at = |u: f32, v: f32| (x + BOX * 0.5 + u, y + BOX * 0.5 - 2. + v);
        match i {
            // A body in two places.
            0 => {
                for (u, v, h) in [(-7., -7., 6.), (-7., 1., 7.), (6., -9., 5.), (6., -2., 5.), (6., 5., 5.)] {
                    stroke(at(u, v), at(u, v + h), 5.);
                }
                stroke(at(-3., 0.), at(3., 0.), 2.);
            }
            // A clock.
            1 => {
                for k in 0..10 {
                    let p = |k: i32| {
                        let a = k as f32 * std::f32::consts::TAU / 10.;
                        at(a.sin() * 10., -a.cos() * 10.)
                    };
                    stroke(p(k), p(k + 1), 2.2);
                }
                stroke(at(0., 1.), at(0., -7.), 2.2);
                stroke(at(0., 0.), at(5., 3.), 2.2);
            }
            // Three points on one wire.
            2 => {
                stroke(at(-8., 7.), at(0., -7.), 2.);
                stroke(at(0., -7.), at(8., 7.), 2.);
                for (u, v) in [(-8., 7.), (0., -7.), (8., 7.)] {
                    let (px, py) = at(u, v);
                    diamond(px, py, 5., c, 1.);
                }
            }
            // A wave going out.
            3 => {
                for k in 0..3 {
                    let u = -8. + k as f32 * 7.;
                    let v = 4. + k as f32 * 2.5;
                    stroke(at(u, -v), at(u + 4., 0.), 2.4);
                    stroke(at(u + 4., 0.), at(u, v), 2.4);
                }
            }
            // An eye that sees nothing.
            _ => {
                for v in [-1., 1.] {
                    stroke(at(-11., 0.), at(-4., 6. * v), 2.2);
                    stroke(at(-4., 6. * v), at(4., 6. * v), 2.2);
                    stroke(at(4., 6. * v), at(11., 0.), 2.2);
                }
                stroke(at(-8., 9.), at(8., -9.), 2.4);
            }
        }
        text(x + 3., y + 3., &set.keys.spell(CASTS[i]), 1.1, if running > 0. { INK } else { DIM });
        // The thumb button, above the box. A thin line fills while it is held.
        let code = 30 + i as i32;
        if let Some((button, long)) = set.keys.thumb(code) {
            let label = if long { format!("M{button} HOLD") } else { format!("M{button}") };
            centered(x + BOX * 0.5, y - 14., &label, 1.1, if ready { 0xa9b9c9 } else { 0x5b6a7a });
        }
        if let Some((_, share)) = coming.filter(|c| c.0 == code) {
            rect(x, y - 4., BOX, 2., 0x6f8296, 0.35);
            rect(x, y - 4., BOX * share, 2., GOLD, 1.);
        }
        centered(x + BOX * 0.5, y + BOX + 6., name, 1.2, if ready { 0xc4d4e2 } else { 0x5b6a7a });
    }
}

/// Where the subtitles end as a rule: above the names of the thumb buttons, see `powers`.
pub const SPEECH: f32 = 628.;

/// What people nearby are saying. The newest line is at the bottom, which is where `end` is.
unsafe fn subtitles(g: &Game, x: f32, end: f32) {
    // The room between the status boxes in the corners.
    const WIDTH: f32 = 600.;
    const SIZE: f32 = 1.9;
    let mut rows = Vec::new();
    for (_, line, _) in &g.speech[g.speech.len().saturating_sub(2)..] {
        let c = match line.split(':').next() {
            Some("WREN") => ICE,
            Some("MEMORY") => 0xd9a8ff,
            Some("VOSS") => GOLD,
            _ => 0xc9d6e4,
        };
        // Break long lines between words, into rows of about the same length.
        let all = measure(line, SIZE);
        let limit = (all / (all / WIDTH).ceil() * 1.1).min(WIDTH);
        let mut row = String::new();
        for word in line.split(' ') {
            if measure(&row, SIZE) + measure(word, SIZE) > limit {
                rows.push((std::mem::take(&mut row), c));
            }
            row += word;
            row += " ";
        }
        rows.push((row, c));
    }
    let top = end - rows.len() as f32 * 23.;
    for (i, (row, c)) in rows.iter().enumerate() {
        let (row, y) = (row.trim_end(), top + i as f32 * 23.);
        let w = measure(row, SIZE);
        rect(x - w / 2. - 9., y - 5., w + 18., 23., INK, 0.55);
        centered(x, y, row, SIZE, *c);
    }
}

/// Things that a conversation or a memory gave away: a mark that shines through
/// walls and grows faint towards the end.
unsafe fn hints(g: &Game, lens: &Lens) {
    for h in &g.hints {
        let (sx, sy, ahead) = lens.at(h.p + Y * 0.15);
        let on = ahead && (30. ..lens.width - 30.).contains(&sx) && (100. ..590.).contains(&sy);
        if !on {
            continue;
        }
        let fade = (h.left / 6.).min(1.);
        let pulse = 5. + (g.clock * 3.).sin();
        diamond(sx, sy, pulse + 3., INK, 0.7 * fade);
        diamond(sx, sy, pulse, 0xd9a8ff, fade);
        let label = format!("{}  {}M", h.what.label(), (h.p - g.b.p).len() as i32);
        if fade > 0.3 {
            centered(sx, sy - 22., &label, 1.5, 0xd9a8ff);
        }
    }
}

/// Who has noticed the player, and how much. Guards in view get a marker above
/// the head, all others a tick on a ring around the crosshair.
unsafe fn awareness(g: &Game, lens: &Lens) {
    let x = lens.width / 2.;
    for p in &g.guards {
        if !p.up() {
            continue;
        }
        let head = p.b.p + Y * (p.size().1 * 2. + 0.25);
        let (sx, sy, ahead) = lens.at(head);
        let on = ahead && sx > 20. && sx < lens.width - 20. && sy > 20. && sy < 700.;
        if p.marked > 0. && on {
            diamond(sx, sy + 14., 4., if p.boss { GOLD } else { 0xff8a5c }, 0.8);
        }
        let hunting = p.mind == Mind::Combat;
        let curious = matches!(p.mind, Mind::Suspicious | Mind::Investigate | Mind::Search);
        if !p.hostile() || p.turned > 0. || p.alert < 0.04 && !curious && !hunting {
            continue;
        }
        let to = p.b.p - g.b.p;
        if to.len() > 40. {
            continue;
        }
        let c = if hunting {
            RED
        } else if curious {
            GOLD
        } else {
            WHITE
        };
        let level = if hunting { 1. } else { p.alert };
        if on {
            diamond(sx, sy, 9., INK, 0.75);
            diamond(sx, sy, 2. + 6. * level, c, 1.);
        } else {
            let (side, front) = (to.dot(lens.right), to.dot(lens.forward.flat().unit()));
            let a = side.atan2(front);
            let (ux, uy) = (a.sin(), -a.cos());
            let r = 150.;
            let size = 4. + 7. * level;
            color(c, 0.9);
            for (along, across) in [(r + size, 0.), (r, size), (r - 2., 0.), (r, -size)] {
                vertex(V(
                    x + ux * along - uy * across,
                    360. + uy * along + ux * across,
                    0.,
                ));
            }
        }
    }
}

unsafe fn crosshair(g: &Game, x: f32, reach: Option<Reach>) {
    // Nor where the claw of the grapple is, which would only be hidden behind it.
    // Nor in the lens in the mask, which has a finer one (magnified.rs).
    if g.optic > 0.6 || g.engrossed() || matches!(g.grapple.phase, crate::grapple::Phase::Flight | crate::grapple::Phase::Pull) {
        return;
    }
    let c = if g.aim { aim_tint(g, &reach) } else { WHITE };
    for s in [-1., 1.] {
        rect(x + 8. * s - 2., 359., 5., 2., c, 1.);
        rect(x - 1., 359. + 8. * s, 2., 5., c, 1.)
    }
}
/// Colour of the Glitch preview: cyan lands or holds on, gold arrives in midair, red fails.
pub(super) fn aim_tint(g: &Game, reach: &Option<Reach>) -> u32 {
    match reach {
        _ if g.energy < g.glitch_cost() => RED,
        Some(r) if r.ground || marker::held(r).is_some() => ICE,
        Some(_) => GOLD,
        None => RED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The places below are the ones `draw` writes at: the crosshair in the middle at 360, the
    /// prompts from 405, the force of a throw at 463, messages at 505, speech up to 628, the row of
    /// powers and the status from 606 down; the alarm and its marks end at 80.
    #[test]
    fn the_line_of_help_stands_high_above_the_hands_and_steps_aside_for_the_marker_of_the_goal() {
        let (x, set) = (640., Settings::default());
        for tip in crate::tips::TIPS {
            let wide = measure(&set.keys.spell(tip), 1.5);
            // The plate around the line: 8 above its capitals, and 8 below their 10.5.
            let plate = |y: f32| (y - 8., y + 18.5);
            let (top, bottom) = plate(tip_at(None, x, wide, 0.));
            assert!(top > 84., "{tip}: in the alarm at the top, from {top}");
            assert!(bottom < 240., "{tip}: down to {bottom}, lower than the upper third");
            // Wherever the marker is, the line is not on it: the distance and the arrow below it, against the plate.
            for my in 98..=520 {
                for mx in (60..1220).step_by(2) {
                    let (mx, my) = (mx as f32, my as f32);
                    let (top, bottom) = plate(tip_at(Some((mx, my)), x, wide, 0.));
                    let apart = (mx - x).abs() > wide * 0.5 + 12. + 28. || my + 32. < top || my > bottom + 3.5;
                    assert!(apart, "{tip}: on the marker at {mx} {my}");
                    assert!(top > 84. && bottom < 240., "{tip}: pushed to {top}");
                }
            }
            // At the spyglass the middle belongs to the glass.
            assert!(tip_at(None, x, wide, 1.) < 100.);
            // And it gets there without a jump while the lens rises.
            let way: Vec<f32> = (0..=60).map(|i| tip_at(None, x, wide, i as f32 / 60.)).collect();
            assert!(way.windows(2).all(|w| w[1] <= w[0] && w[0] - w[1] < 3.), "{way:?}");
        }
    }

    /// Pointing and clicking does what the arrow keys and Enter do.
    #[test]
    fn menus_work_with_the_mouse() {
        let (mut ui, mut g, mut set) = (Ui::default(), Game::new(), Settings::default());
        assert!(!ui.point(100., 100.) && !ui.point(900., 300.));
        assert!(ui.point(100., 330.));
        assert!(ui.key(40, &mut g, &mut set) == Request::Nothing);
        assert!(ui.page == Page::Options);
        // First line: field of view.
        assert!(ui.point(410., 256.));
        let before = set.line(0).1.parse::<i32>().unwrap();
        assert!(ui.key(40, &mut g, &mut set) == Request::Apply);
        assert_eq!(set.line(0).1, (before + 5).to_string());
        ui.key(41, &mut g, &mut set);
        assert!(ui.page == Page::Main && g.menu);
        // Move "forward" to the arrow key.
        assert!(ui.point(100., 282. + 2. * MAIN_STEP));
        ui.key(40, &mut g, &mut set);
        assert!(ui.page == Page::Controls && ui.point(100., 286.) && !ui.waiting());
        ui.key(40, &mut g, &mut set);
        assert!(ui.waiting());
        ui.answer(82, &mut set);
        assert!(!ui.waiting() && set.keys.meaning(82) == 26 && set.keys.meaning(26) == 0);
        // Last line of the third column: everything back.
        assert!(!ui.point(370., 284. + 10. * 27.) && ui.point(670., 284. + 11. * 27.));
        assert!(ui.key(40, &mut g, &mut set) == Request::Apply);
        assert_eq!(set, Settings { fov: set.fov, ..Settings::default() });
        ui.key(41, &mut g, &mut set);
        assert!(ui.point(100., 285.));
        ui.key(40, &mut g, &mut set);
        assert!(!g.menu && ui.started);
        // The last line quits.
        assert!(ui.point(100., 282. + 6. * MAIN_STEP));
        assert!(ui.key(40, &mut g, &mut set) == Request::Quit);
    }

    /// Somebody comes back the next day and loads the quicksave from the title screen. That
    /// is a started mission like any other: F5 has to save it, and Escape must not show
    /// the title again.
    #[test]
    fn however_the_mission_is_entered_it_counts_as_started_and_the_next_pause_begins_at_resume() {
        let (mut g, mut ui, mut set) = (Game::new(), Ui::default(), Settings::default());
        assert!(g.menu && !ui.started);
        // No save was found: still the title screen.
        ui.cursor = 4;
        ui.entered(&g);
        assert!(!ui.started && ui.cursor == 4);
        // What loading does when it works.
        g.menu = false;
        ui.entered(&g);
        assert!(ui.started && ui.cursor == 0);
        // RESTART MISSION, then Escape and Enter: go on, do not restart again.
        g.key(41);
        assert!(g.menu);
        ui.cursor = 5;
        ui.key(40, &mut g, &mut set);
        assert!(!g.menu && g.tally.time == 0.);
        g.b.p = V(1., 0., 12.);
        g.key(41);
        ui.key(40, &mut g, &mut set);
        assert!(!g.menu && g.b.p == V(1., 0., 12.), "restarted by mistake");
    }

    /// Escape, and then R, because the menu was not wanted after all but the next round.
    #[test]
    fn one_wrong_key_does_not_throw_the_mission_away() {
        let (mut g, mut ui, mut set) = (Game::new(), Ui::default(), Settings::default());
        g.menu = false;
        ui.entered(&g);
        g.tally.time = 900.;
        g.key(41);
        ui.key(21, &mut g, &mut set);
        assert!(g.menu && g.tally.time == 900. && ui.sure, "it only asks");
        // Anything else is a no.
        ui.key(82, &mut g, &mut set);
        assert!(!ui.sure);
        ui.key(21, &mut g, &mut set);
        assert!(ui.point(100., 285.) && !ui.sure, "the mouse went elsewhere");
        ui.key(21, &mut g, &mut set);
        ui.key(21, &mut g, &mut set);
        assert!(!g.menu && g.tally.time == 0. && !ui.sure);
        // After the end there is nothing to lose.
        g.tally.time = 900.;
        g.hp = 0.;
        g.key(41);
        g.menu = true;
        ui.key(21, &mut g, &mut set);
        assert_eq!(g.tally.time, 0.);
    }

    #[test]
    fn a_message_never_covers_the_way_to_the_goal() {
        for wide in [80., 400., 900.] {
            for my in 98..=500 {
                for mx in 60..1220 {
                    let (mx, my) = (mx as f32, my as f32);
                    let y = message(Some((mx, my)), 640., wide);
                    // The distance and the arrow below it, against the plate of the message.
                    let apart = (mx - 640.).abs() > wide * 0.5 + 12. + 28. || my + 32. < y - 8. || my > y + 22.;
                    assert!(apart, "{wide} {mx} {my}: {y}");
                }
            }
        }
        assert_eq!(message(None, 640., 400.), 505.);
    }

    /// Every offer of the upgrade screen has its own place for the mouse.
    #[test]
    fn upgrades_are_found_where_they_are_drawn() {
        let width = 1280.;
        let half = UPGRADES.len().div_ceil(2);
        for i in 0..UPGRADES.len() {
            let x = 60. + (i / half) as f32 * (width - 112.) / 2.;
            let y = SHOP.0 + (i % half) as f32 * SHOP.1;
            assert_eq!((point_shop((x, y), width), point_shop((x, y + 25.), width)), (Some(i), Some(i)));
            assert!(y + 30. < 672.);
        }
        assert_eq!(point_shop((700., SHOP.0 + half as f32 * SHOP.1), width), None);
        assert_eq!(point_shop((700., 660.), width).is_some(), UPGRADES.len().is_multiple_of(2));
    }
}
