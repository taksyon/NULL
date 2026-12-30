//! MOTH, the game inside the arcade machine: a moth, eight lamps a night, and bats.
//!
//! It is a complete little game of its own and knows nothing about the city around it
//! (cabinet.rs does). A moth flies through a night above the roofs. Exactly one lamp burns;
//! drink from it before the cold wins. Bats hear wings: whoever folds them drops like a
//! stone and is lost to them. Sitting on a roof with folded wings nothing can happen,
//! except that it gets colder. After eight lamps comes the dawn, and then a longer night.
//!
//! Everything is counted in pixels of a picture of 96 by 80, with y going down, and the
//! picture is a list of numbers of colours. So it can be tested without a screen.
use super::*;

pub const WIDE: usize = 96;
pub const TALL: usize = 80;
/// The colours by their number. 0 is the night and stays as dark as the tube allows.
pub const INKS: [u32; 12] = [
    0x05060d, 0x10142c, 0x1c2350, 0x2f3f86, 0xf4efd8, 0xffc860, 0xff8a3a, 0x7a4a2a, 0xb8a8e0, 0xe05070, 0x58d8e0, 0x3a2c58,
];
const SKY: u8 = 0;
const FAR: u8 = 1;
const NEAR: u8 = 2;
const EDGE: u8 = 3;
const WHITE: u8 = 4;
const GOLD: u8 = 5;
const EMBER: u8 = 6;
const DARK: u8 = 7;
const LILAC: u8 = 8;
const RED: u8 = 9;
const ICE: u8 = 10;

/// Six lamps on two wires.
pub const LAMPS: [(f32, f32); 6] = [(15., 18.), (48., 22.), (81., 18.), (15., 41.), (48., 46.), (81., 41.)];
/// Lamps in a night, and lives in a game.
const NIGHT: u32 = 8;
const LIVES: i32 = 3;
/// How fast it flies, how fast it falls with folded wings, and how fast it freezes in the first night.
const FLIES: f32 = 40.;
const FALLS: f32 = 88.;
const COLD: f32 = 1. / 17.;
/// How far a bat hears wings, and how near it has to come.
const HEARS: f32 = 34.;
const CATCHES: f32 = 5.2;
/// The best ones so far. The first of them is somebody who does not remember it.
const RECORDS: [(&str, u32); 5] = [("NULL", 1040), ("WREN", 720), ("RAT7", 480), ("NOVA", 300), ("MILK", 140)];
/// Whoever plays today.
const TODAY: &str = "YOU";

data! {
    #[derive(Default)]
    enum Scene {
        #[default] Title,
        Night, Struck, Dawn, Over,
    }
}
data! {
    #[derive(Copy, Debug)]
    struct Bat { p: V, v: V, flap: f32 }
}
data! {
    #[derive(Debug)]
    struct Moth {
        scene: Scene,
        /// Seconds in this scene, and altogether.
        t: f32,
        clock: f32,
        /// The machine plays by itself, to be looked at.
        demo: bool,
        p: V,
        v: V,
        left: bool,
        folded: bool,
        lives: i32,
        score: u32,
        night: u32,
        eaten: u32,
        /// 1 is warm, at 0 it freezes.
        warmth: f32,
        /// The lamp that burns, and how much light is left in it.
        lamp: usize,
        light: f32,
        /// Seconds in which nothing can touch it, after it has come back.
        safe: f32,
        bats: Vec<Bat>,
        /// The table: who, by number, 9 for the one who plays now, and how much.
        table: Vec<(usize, u32)>,
        /// Has the first place ever been taken from whoever had it?
        beaten: bool,
        dice: u32,
        /// A melody that is being played: which, and the note that comes next.
        tune: usize,
        note: usize,
        rest: f32,
    }
}
/// What the player's hands do.
#[derive(Clone, Copy, Default)]
pub struct Hands {
    pub x: f32,
    pub y: f32,
    pub fold: bool,
}
/// Notes, as half tones from the middle one, and how long until the next.
const TUNES: [&[(i32, f32)]; 6] = [
    &[],
    // Begin, the dawn, the end, a record, and what the machine calls out into the street.
    &[(0, 0.10), (4, 0.10), (7, 0.10), (12, 0.22)],
    &[(7, 0.12), (12, 0.12), (16, 0.12), (19, 0.12), (16, 0.12), (24, 0.3)],
    &[(12, 0.16), (8, 0.16), (5, 0.16), (0, 0.4)],
    &[(12, 0.09), (16, 0.09), (19, 0.09), (24, 0.18), (19, 0.09), (24, 0.09), (28, 0.09), (31, 0.4)],
    &[(12, 0.14), (7, 0.14), (9, 0.14), (16, 0.3)],
];

impl Default for Moth {
    fn default() -> Self {
        let mut m = Moth {
            scene: Scene::Title,
            t: 0.,
            clock: 0.,
            demo: true,
            p: V(48., 60., 0.),
            v: O,
            left: false,
            folded: false,
            lives: LIVES,
            score: 0,
            night: 1,
            eaten: 0,
            warmth: 1.,
            lamp: 1,
            light: 1.,
            safe: 2.,
            bats: Vec::new(),
            table: RECORDS.iter().enumerate().map(|(i, r)| (i, r.1)).collect(),
            beaten: false,
            dice: 7,
            tune: 0,
            note: 0,
            rest: 0.,
        };
        m.nightfall();
        m
    }
}

/// Top of the roofs below a place: the silhouette in front.
fn roof(x: f32) -> f32 {
    let x = x.clamp(0., WIDE as f32 - 1.) as i32;
    match x {
        0..=17 => 66.,
        18..=33 => 71.,
        34..=60 => 68.,
        61..=74 => 73.,
        _ => 67.,
    }
}

impl Moth {
    /// Is somebody at it, in the middle of a game?
    pub fn running(&self) -> bool {
        !self.demo && !matches!(self.scene, Scene::Title | Scene::Over)
    }
    fn roll(&mut self, n: u32) -> u32 {
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.dice >> 16) % n
    }
    fn play(&mut self, tune: usize) {
        (self.tune, self.note, self.rest) = (tune, 0, 0.);
    }
    /// Calls out, while nobody plays.
    pub fn call(&mut self) {
        self.play(5);
    }
    fn turn(&mut self, scene: Scene) {
        (self.scene, self.t) = (scene, 0.);
    }
    /// START: a new game, unless one is running.
    pub fn start(&mut self) {
        if self.running() || !self.demo && self.scene == Scene::Over && self.t < 0.8 {
            return;
        }
        self.begin(false);
        self.play(1);
    }
    fn begin(&mut self, demo: bool) {
        (self.demo, self.lives, self.score, self.night) = (demo, LIVES, 0, 1);
        self.dice = self.dice.wrapping_add((self.clock * 977.) as u32);
        self.nightfall();
        self.turn(Scene::Night);
    }
    /// Nobody holds the stick any more.
    pub fn leave(&mut self) {
        if self.demo {
            return;
        }
        if self.running() {
            self.record();
        }
        (self.demo, self.tune) = (true, 0);
        self.turn(Scene::Title);
    }
    fn nightfall(&mut self) {
        (self.eaten, self.warmth, self.light) = (0, 1., 1.);
        self.lamp = 1 + self.roll(4) as usize;
        self.bats.clear();
        for i in 0..self.night.min(4) {
            let side = if i % 2 == 0 { -8. } else { WIDE as f32 + 8. };
            let y = 12. + self.roll(40) as f32;
            self.bats.push(Bat { p: V(side, y, 0.), v: V(-side.signum() * 14., 0., 0.), flap: i as f32 });
        }
        self.settle();
    }
    /// Back in the middle, on the roof.
    fn settle(&mut self) {
        (self.p, self.v, self.safe, self.folded) = (V(48., 62., 0.), V(0., -14., 0.), 2., false);
        self.warmth = self.warmth.max(0.7);
    }
    /// Into the table with it. At the first place, somebody else has lost it.
    fn record(&mut self) -> bool {
        if self.demo || self.score == 0 {
            return false;
        }
        let first = self.score > self.table[0].1;
        self.table.push((9, self.score));
        // Who was there before stays above whoever only got as far.
        self.table.sort_by_key(|r| std::cmp::Reverse(r.1));
        self.table.truncate(RECORDS.len());
        first
    }

    /// One step. What is to be heard goes into `out`: half tones from the middle one, and
    /// whether it is a long note.
    pub fn step(&mut self, dt: f32, hands: Hands, out: &mut Vec<(i32, bool)>) {
        self.t += dt;
        self.clock += dt;
        self.rest -= dt;
        if self.tune > 0 && self.rest <= 0. {
            match TUNES[self.tune].get(self.note) {
                Some(&(tone, rest)) => {
                    out.push((tone, rest > 0.17));
                    (self.note, self.rest) = (self.note + 1, rest);
                }
                None => self.tune = 0,
            }
        }
        match self.scene {
            Scene::Title => {
                // The title over an empty night, the table, and then the machine shows how it goes.
                if self.t > 9. {
                    self.begin(true);
                }
            }
            Scene::Night => {
                let hands = if self.demo { self.itself() } else { hands };
                self.fly(dt, hands, out);
            }
            Scene::Struck => {
                // Down it goes, turning.
                self.v = V((self.t * 14.).sin() * 26., 40., 0.);
                self.p = self.p + self.v * dt;
                self.hunt(dt);
                if self.t > 1.1 {
                    if self.lives > 0 {
                        self.settle();
                        self.turn(Scene::Night);
                    } else {
                        let first = self.record();
                        self.beaten |= first;
                        if !self.demo {
                            self.play(if first { 4 } else { 3 });
                        }
                        self.turn(Scene::Over);
                    }
                }
            }
            Scene::Dawn => {
                if self.t > 2.4 && self.demo && self.night >= 2 {
                    // Enough to see how it goes. The rest is for whoever comes.
                    self.turn(Scene::Title);
                } else if self.t > 2.4 {
                    self.night += 1;
                    self.nightfall();
                    self.turn(Scene::Night);
                }
            }
            Scene::Over => {
                if self.t > if self.demo { 2. } else { 12. } {
                    self.demo = true;
                    self.turn(Scene::Title);
                }
            }
        }
    }
    fn fly(&mut self, dt: f32, hands: Hands, out: &mut Vec<(i32, bool)>) {
        self.safe = (self.safe - dt).max(0.);
        let ground = roof(self.p.0) - 2.;
        if hands.fold && !self.folded && self.p.1 < ground - 1. && !self.demo {
            out.push((-12, false));
        }
        self.folded = hands.fold;
        if hands.fold {
            // No steering, only down.
            self.v = V(self.v.0 * (1. - 5. * dt), (self.v.1 + 260. * dt).min(FALLS), 0.);
        } else {
            let way = V(hands.x, hands.y, 0.);
            let way = if way.len() > 1. { way.unit() } else { way };
            // A moth never flies straight.
            let dither = V((self.clock * 9.).sin() * 7., (self.clock * 13.).cos() * 8. + 4., 0.);
            self.v = self.v.mix(way * FLIES + dither, 1. - (-7. * dt).exp());
        }
        if hands.x != 0. {
            self.left = hands.x < 0.;
        }
        self.p = self.p + self.v * dt;
        self.p.0 = self.p.0.clamp(3., WIDE as f32 - 4.);
        self.p.1 = self.p.1.clamp(9., (roof(self.p.0) - 2.).max(9.));
        self.warmth -= dt * COLD * (1. + 0.16 * (self.night - 1) as f32);
        // At the lamp.
        let at = LAMPS[self.lamp];
        if (self.p - V(at.0, at.1, 0.)).len() < 7.5 && !self.folded {
            let sip = (dt * 1.7).min(self.light);
            let before = (self.light * 5.) as i32;
            self.light -= sip;
            self.warmth = (self.warmth + sip * 0.34).min(1.);
            if (self.light * 5.) as i32 != before && !self.demo {
                out.push((12 + 2 * (5 - before) + self.eaten as i32 % 5, false));
            }
            if self.light <= 0. {
                self.eaten += 1;
                self.score += 10 * self.night + (self.warmth * 5.) as u32;
                if self.eaten >= NIGHT {
                    self.score += 50 * self.night;
                    if !self.demo {
                        self.play(2);
                    }
                    return self.turn(Scene::Dawn);
                }
                let on = self.roll(5) as usize;
                self.lamp = (self.lamp + 1 + on) % 6;
                self.light = 1.;
            }
        }
        self.hunt(dt);
        let caught = self.safe <= 0. && !self.folded && self.bats.iter().any(|b| (b.p - self.p).len() < CATCHES);
        if caught || self.warmth <= 0. {
            self.warmth = self.warmth.max(0.);
            self.lives -= 1;
            if !self.demo {
                out.extend([(-5, true), (-17, true)]);
            }
            self.turn(Scene::Struck);
        }
    }
    /// The bats: across the picture, up and down, and after every wing they hear.
    fn hunt(&mut self, dt: f32) {
        let fast = 15. + 3. * self.night.min(8) as f32;
        let (p, loud) = (self.p, !self.folded && self.scene == Scene::Night && self.safe <= 0.);
        for b in &mut self.bats {
            b.flap += dt;
            let to = p - b.p;
            let wish = if loud && to.len() < HEARS {
                to.unit() * (fast * 1.25)
            } else {
                V(if b.v.0 < 0. { -fast } else { fast }, (b.flap * 1.9).sin() * 13., 0.)
            };
            b.v = b.v.mix(wish, 1. - (-1.7 * dt).exp());
            b.p = b.p + b.v * dt;
            // Out on one side means back again, at another height.
            if b.p.0 < -10. && b.v.0 < 0. || b.p.0 > WIDE as f32 + 10. && b.v.0 > 0. {
                b.v.0 = -b.v.0;
                b.p.1 = 12. + (b.flap * 37.) % 42.;
            }
            b.p.1 = b.p.1.clamp(6., 62.);
        }
    }
    /// How the machine plays: to the light, and it folds its wings a little too late.
    fn itself(&self) -> Hands {
        let near = self.bats.iter().map(|b| (b.p - self.p).len()).fold(99., f32::min);
        if near < 7. && self.safe <= 0. {
            return Hands { fold: true, ..Hands::default() };
        }
        let at = LAMPS[self.lamp];
        let to = V(at.0, at.1, 0.) - self.p;
        let to = if to.len() > 3. { to.unit() } else { O };
        Hands { x: to.0 * 0.62, y: to.1 * 0.62, fold: false }
    }

    // --- the picture -----------------------------------------------------------

    /// The whole picture, line by line from the top.
    pub fn picture(&self) -> Vec<u8> {
        let mut s = Sheet { dots: vec![SKY; WIDE * TALL] };
        // Stars, some of which twinkle.
        for i in 0..26 {
            let (x, y) = ((i * 37 + 11) % 96, 9 + (i * 23 + 5) % 44);
            let on = i % 5 > 0 || ((self.clock * 1.5) as i32 + i) % 4 > 0;
            s.dot(x, y, if on { NEAR } else { FAR });
        }
        // The moon gets lower from night to night.
        let low = 10 + (self.night as i32 * 3).min(24);
        if matches!(self.scene, Scene::Night | Scene::Struck) {
            s.disc(30, low, 5, LILAC);
            s.disc(32, low - 1, 4, SKY);
        }
        self.town(&mut s);
        match self.scene {
            Scene::Title => self.title(&mut s),
            Scene::Over => {
                s.block(16, 13, 64, 53, SKY);
                self.table(&mut s, 17);
                if !self.demo {
                    s.middle("GAME OVER", 71, RED, 1);
                    s.block(24, 9, 48, 7, SKY);
                    s.middle(&format!("SCORE {}", self.score), 10, WHITE, 1);
                }
            }
            _ => self.night(&mut s),
        }
        if self.demo && self.scene == Scene::Night {
            if self.clock.fract() < 0.6 {
                s.middle("FREE PLAY", 72, GOLD, 1);
            }
        }
        s.dots
    }
    fn town(&self, s: &mut Sheet) {
        // At dawn the sky behind the houses fills with colour from below.
        if self.scene == Scene::Dawn {
            let high = (self.t * 26.) as i32;
            for y in (66 - high).max(9)..70 {
                let ink = if y > 66 - high / 3 { GOLD } else if y > 66 - high * 2 / 3 { EMBER } else { 11 };
                for x in 0..96 {
                    // Bands with teeth, as screens like this one have always done it.
                    if (x + y) % 2 == 0 || y % 3 == 0 {
                        s.dot(x, y, ink);
                    }
                }
            }
        }
        for x in 0..96 {
            let back = 58 + [4, 1, 6, 3, 7, 2, 5][(x / 9 % 7) as usize];
            for y in back..80 {
                s.dot(x, y, FAR);
            }
            let front = roof(x as f32) as i32;
            for y in front..80 {
                s.dot(x, y, if y == front { EDGE } else { NEAR });
            }
        }
        for i in 0..9 {
            let (x, y) = (5 + i * 11, 74 + i % 2 * 3);
            if (i * 7 + self.night as i32) % 3 > 0 {
                s.block(x, y, 2, 2, DARK);
            }
        }
    }
    fn night(&self, s: &mut Sheet) {
        // Two wires with their lamps.
        for row in [&LAMPS[..3], &LAMPS[3..]] {
            for x in 0..96 {
                let t = x as f32;
                let k = (t - 48.) / 33.;
                let y = row[1].1 - 5. - (row[1].1 - row[0].1) * k * k;
                s.dot(x, y as i32, EDGE);
            }
        }
        for (i, l) in LAMPS.iter().enumerate() {
            let (x, y) = (l.0 as i32, l.1 as i32);
            let on = i == self.lamp && self.scene == Scene::Night;
            s.block(x, y - 4, 1, 2, EDGE);
            if on {
                // The light is smaller the less there is left of it.
                let r = 2. + 5. * self.light + 0.4 * (self.clock * 11.).sin();
                s.ring(x, y, r + 1.6, DARK);
                s.ring(x, y, r, EMBER);
            }
            s.block(x - 1, y - 2, 3, 4, if on { GOLD } else { NEAR });
            s.block(x - 1, y - 1, 3, 2, if on { WHITE } else { DARK });
        }
        for b in &self.bats {
            let up = (b.flap * 9.).sin() > 0.;
            let shape: [&str; 4] = if up { ["#.....#", "##.#.##", ".#####.", "...#..."] } else { ["...#...", ".#####.", "##.#.##", "#.....#"] };
            s.sprite(b.p, &shape, LILAC, false);
            s.dot(b.p.0 as i32 - 1, b.p.1 as i32, RED);
        }
        // The moth. After it has come back it blinks for a while.
        let hidden = self.safe > 0. && self.safe < 1.9 && (self.clock * 8.).fract() < 0.35;
        if !hidden {
            let beat = (self.clock * 14.) as i32 % 2 == 0;
            let shape: [&str; 5] = if self.scene == Scene::Struck {
                [".....", ".#.#.", "..#..", ".#.#.", "....."]
            } else if self.folded {
                ["..#..", ".###.", ".###.", ".###.", "..#.."]
            } else if beat {
                ["#...#", "##.##", ".###.", "..#..", "..#.."]
            } else {
                [".....", ".#.#.", "#####", ".###.", "..#.."]
            };
            s.sprite(self.p, &shape, if self.warmth < 0.25 { ICE } else { WHITE }, self.left);
        }
        // Points, lives, and how warm it is.
        s.block(0, 0, 96, 8, SKY);
        s.text(&format!("{:04}", self.score), 2, 1, WHITE, 1);
        for i in 0..self.lives {
            s.sprite(V(24. + 7. * i as f32, 3., 0.), &[".....", "#...#", ".###.", "..#..", "....."], LILAC, false);
        }
        let long = (self.warmth * 34.).ceil() as i32;
        s.block(48, 2, 34, 3, FAR);
        let cold = self.warmth < 0.25;
        if !cold || (self.clock * 5.).fract() < 0.6 {
            s.block(48, 2, long, 3, if cold { ICE } else { EMBER });
        }
        s.text(&format!("N{}", self.night), 86, 1, GOLD, 1);
        match self.scene {
            Scene::Dawn => {
                s.block(20, 25, 56, 17, SKY);
                s.middle(&format!("DAWN {}", self.night), 28, WHITE, 1);
                s.middle(&format!("+{}", 50 * self.night), 35, GOLD, 1);
            }
            Scene::Night if self.t < 1.6 && self.eaten == 0 && !self.demo => {
                s.middle(&format!("NIGHT {}", self.night), 29, WHITE, 1);
            }
            _ => {}
        }
    }
    fn title(&self, s: &mut Sheet) {
        if self.t > 4.5 {
            s.block(16, 13, 64, 53, SKY);
            return self.table(s, 17);
        }
        let up = (self.clock * 3.).sin() as i32;
        s.middle("MOTH", 20 + up, DARK, 4);
        s.middle("MOTH", 19 + up, GOLD, 4);
        s.middle("LIGHT IS WARM", 44, LILAC, 1);
        s.middle("WINGS ARE LOUD", 51, LILAC, 1);
        if self.clock.fract() < 0.6 {
            s.middle("FREE PLAY", 72, WHITE, 1);
        }
    }
    fn table(&self, s: &mut Sheet, top: i32) {
        s.middle("THE BRIGHTEST", top + 2, GOLD, 1);
        for (i, (who, score)) in self.table.iter().enumerate() {
            let y = top + 13 + 7 * i as i32;
            let ink = if *who == 9 { ICE } else if i == 0 { WHITE } else { LILAC };
            let name = RECORDS.get(*who).map_or(TODAY, |r| r.0);
            s.text(&format!("{} {name}", i + 1), 22, y, ink, 1);
            let score = score.to_string();
            s.text(&score, 74 - 4 * score.len() as i32 + 1, y, ink, 1);
        }
    }
}

/// A picture on the way to being finished.
struct Sheet {
    dots: Vec<u8>,
}
impl Sheet {
    fn dot(&mut self, x: i32, y: i32, ink: u8) {
        if (0..WIDE as i32).contains(&x) && (0..TALL as i32).contains(&y) {
            self.dots[y as usize * WIDE + x as usize] = ink;
        }
    }
    fn block(&mut self, x: i32, y: i32, w: i32, h: i32, ink: u8) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, ink);
            }
        }
    }
    fn disc(&mut self, x: i32, y: i32, r: i32, ink: u8) {
        for j in -r..=r {
            for i in -r..=r {
                if i * i + j * j <= r * r + 1 {
                    self.dot(x + i, y + j, ink);
                }
            }
        }
    }
    /// A round light with every second dot, so that the night shows through.
    fn ring(&mut self, x: i32, y: i32, r: f32, ink: u8) {
        let n = r.ceil() as i32;
        for j in -n..=n {
            for i in -n..=n {
                if (i * i + j * j) as f32 <= r * r && (i + j) % 2 == 0 {
                    self.dot(x + i, y + j, ink);
                }
            }
        }
    }
    fn sprite(&mut self, p: V, rows: &[&str], ink: u8, flip: bool) {
        let (x, y) = (p.0.round() as i32, p.1.round() as i32);
        for (j, row) in rows.iter().enumerate() {
            let w = row.len() as i32;
            for (i, c) in row.bytes().enumerate() {
                if c == b'#' {
                    let i = if flip { w - 1 - i as i32 } else { i as i32 };
                    self.dot(x + i - w / 2, y + j as i32 - rows.len() as i32 / 2, ink);
                }
            }
        }
    }
    fn text(&mut self, words: &str, x: i32, y: i32, ink: u8, size: i32) {
        let mut x = x;
        for c in words.chars() {
            let (w, bits) = letter(c);
            for k in 0..5 * w {
                if bits >> (5 * w - 1 - k) & 1 == 1 {
                    self.block(x + k % w * size, y + k / w * size, size, size, ink);
                }
            }
            x += (w + 1) * size;
        }
    }
    fn middle(&mut self, words: &str, y: i32, ink: u8, size: i32) {
        let wide = (words.chars().map(|c| letter(c).0 + 1).sum::<i32>() - 1) * size;
        self.text(words, (WIDE as i32 - wide) / 2, y, ink, size);
    }
}
/// The dots of a word five dots high, from its top left corner, and how wide it is.
pub fn dots(word: &str) -> (Vec<(i32, i32)>, i32) {
    let (mut all, mut x) = (Vec::new(), 0);
    for (w, bits) in word.chars().map(letter) {
        all.extend((0..5 * w).filter(|k| bits >> (5 * w - 1 - k) & 1 == 1).map(|k| (x + k % w, k / w)));
        x += w + 1;
    }
    (all, x - 1)
}
/// Letters five dots high: how wide they are, and their dots line by line. Most need three.
fn letter(c: char) -> (i32, u32) {
    let three = match c {
        'M' => return (5, 0b10001_11011_10101_10001_10001),
        'N' => return (4, 0b1001_1101_1011_1001_1001),
        'W' => return (5, 0b10001_10001_10101_11011_10001),
        'A' => 0b010_101_111_101_101,
        'B' => 0b110_101_110_101_110,
        'C' => 0b011_100_100_100_011,
        'D' => 0b110_101_101_101_110,
        'E' => 0b111_100_110_100_111,
        'F' => 0b111_100_110_100_100,
        'G' => 0b011_100_101_101_011,
        'H' => 0b101_101_111_101_101,
        'I' => 0b111_010_010_010_111,
        'K' => 0b101_101_110_101_101,
        'L' => 0b100_100_100_100_111,
        'O' => 0b010_101_101_101_010,
        'P' => 0b110_101_110_100_100,
        'R' => 0b110_101_110_101_101,
        'S' => 0b011_100_010_001_110,
        'T' => 0b111_010_010_010_010,
        'U' => 0b101_101_101_101_111,
        'V' => 0b101_101_101_101_010,
        'Y' => 0b101_101_010_010_010,
        '0' => 0b111_101_101_101_111,
        '1' => 0b010_110_010_010_111,
        '2' => 0b111_001_111_100_111,
        '3' => 0b111_001_011_001_111,
        '4' => 0b101_101_111_001_001,
        '5' => 0b111_100_111_001_111,
        '6' => 0b111_100_111_101_111,
        '7' => 0b111_001_010_010_010,
        '8' => 0b111_101_111_101_111,
        '9' => 0b111_101_111_001_111,
        '+' => 0b000_010_111_010_000,
        _ => 0,
    };
    (3, three)
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    fn run(m: &mut Moth, seconds: f32, hands: Hands) {
        for _ in 0..(seconds / DT) as usize {
            m.step(DT, hands, &mut Vec::new());
        }
    }
    fn begun() -> Moth {
        let mut m = Moth::default();
        m.start();
        assert!(m.running());
        m
    }
    /// Fly to the lamp and drink it, with the bats far away.
    fn drink(m: &mut Moth) {
        let before = (m.eaten, m.night);
        for _ in 0..1200 {
            m.bats.clear();
            let hands = m.itself();
            m.step(DT, hands, &mut Vec::new());
            if (m.eaten, m.night) != before {
                return;
            }
        }
        panic!("never drunk: {m:?}");
    }

    #[test]
    fn eight_lamps_make_a_night_and_the_next_one_is_harder() {
        let mut m = begun();
        for _ in 0..NIGHT {
            drink(&mut m);
        }
        assert!(m.scene == Scene::Dawn && m.score >= 80 + 50 && m.lives == LIVES, "{m:?}");
        run(&mut m, 2.6, Hands::default());
        assert!(m.scene == Scene::Night && m.night == 2 && m.bats.len() == 2);
    }

    #[test]
    fn bats_come_for_wings_and_lose_whoever_folds_them() {
        let mut caught = [0; 2];
        for (i, folded) in [false, true].into_iter().enumerate() {
            for seed in 0..12 {
                let mut m = begun();
                (m.dice, m.safe, m.p) = (seed, 0., V(48., 60., 0.));
                m.bats[0].p = V(20. + seed as f32 * 2., 50., 0.);
                run(&mut m, 5., Hands { fold: folded, ..Hands::default() });
                caught[i] += LIVES - m.lives;
            }
        }
        assert!(caught[0] > 6 && caught[1] == 0, "{caught:?}");
    }

    #[test]
    fn doing_nothing_freezes_and_ends_after_three_lives() {
        let mut m = begun();
        run(&mut m, 90., Hands { fold: true, ..Hands::default() });
        assert!(m.demo, "{m:?}");
        assert_eq!(m.table.len(), 5);
    }

    #[test]
    fn a_record_is_kept_and_the_first_place_can_be_lost() {
        let mut m = begun();
        (m.score, m.lives, m.warmth) = (500, 1, 0.);
        run(&mut m, 1.5, Hands::default());
        assert!(m.scene == Scene::Over && m.table[2] == (9, 500) && !m.beaten, "{:?}", m.table);
        run(&mut m, 1., Hands::default());
        m.start();
        (m.score, m.lives, m.warmth) = (2000, 1, 0.);
        run(&mut m, 1.5, Hands::default());
        assert!(m.table[0] == (9, 2000) && m.beaten);
        // Whoever walks away in the middle keeps what they have.
        run(&mut m, 1., Hands::default());
        m.start();
        m.score = 900;
        m.leave();
        assert!(m.demo && m.table.contains(&(9, 900)));
    }

    /// The machine plays well enough to be watched, not so well that nobody would try.
    #[test]
    fn the_machine_shows_how_it_goes() {
        let (mut nights, mut most, mut dots) = (0, 0, 0);
        let mut m = Moth::default();
        for _ in 0..(240. / DT) as usize {
            m.step(DT, Hands::default(), &mut Vec::new());
            nights += (m.scene == Scene::Dawn && m.t < DT * 1.5) as u32;
            most = most.max(m.score);
            dots += (m.scene == Scene::Title) as u32;
        }
        println!("{nights} nights in four minutes, {most} points");
        assert!(nights >= 2 && most < RECORDS[0].1 && dots > 0, "{nights} {most}");
        assert!(m.table.iter().all(|r| r.0 < 9), "it does not write itself into the table");
    }

    #[test]
    fn every_letter_on_the_screen_can_be_drawn() {
        for c in "MOTHLIGHTISWARMWINGSARELOUDFREEPLAYTHEBRIGHTESTGAMEOVERSCOREDAWNNIGHT0123456789+".chars().chain(RECORDS.iter().flat_map(|r| r.0.chars())).chain(TODAY.chars()) {
            assert!(letter(c).1 != 0, "{c}");
        }
        assert_eq!(Moth::default().picture().len(), WIDE * TALL);
    }

    /// `NULL_MOTH=/tmp/moth dev/test -v pictures_of_moth` writes a few pictures of it.
    #[test]
    #[ignore = "only for looking"]
    fn pictures_of_moth() {
        let Ok(path) = std::env::var("NULL_MOTH") else { return };
        let mut m = Moth::default();
        let mut shots = vec![m.picture()];
        run(&mut m, 5., Hands::default());
        shots.push(m.picture());
        run(&mut m, 7., Hands::default());
        shots.push(m.picture());
        for _ in 0..3 {
            run(&mut m, 6.3, Hands::default());
            shots.push(m.picture());
        }
        let mut n = begun();
        for _ in 0..NIGHT {
            drink(&mut n);
        }
        run(&mut n, 1.4, Hands::default());
        shots.push(n.picture());
        (n.score, n.lives, n.warmth, n.scene) = (815, 1, 0., Scene::Night);
        run(&mut n, 2., Hands::default());
        shots.push(n.picture());
        for (i, s) in shots.iter().enumerate() {
            let mut all = format!("P6\n{WIDE} {TALL}\n255\n").into_bytes();
            for d in s {
                all.extend_from_slice(&INKS[*d as usize].to_be_bytes()[1..]);
            }
            std::fs::write(format!("{path}{i}.ppm"), all).unwrap();
        }
    }
}
