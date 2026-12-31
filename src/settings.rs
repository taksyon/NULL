//! Player options and the files kept between sessions.
//!
//! Both live in `$XDG_CONFIG_HOME/null` (usually `~/.config/null`). The options
//! file is plain text, one `name value` pair per line, so it can be edited by
//! hand. Unknown or broken lines are ignored.
use super::*;
use crate::keys::Keys;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    /// Mouse speed, 1 is the default.
    pub mouse: f32,
    pub invert: bool,
    /// Vertical field of view in degrees. That is what the drawing needs. Players
    /// know the horizontal one, see `across`.
    pub fov: f32,
    /// Size of the player's own hands and weapons on the screen, in percent.
    pub hands: i32,
    /// How much the head goes along with cuts, shots and falls, in percent.
    pub nodding: i32,
    /// How far behind the player the third-person camera hangs, in metres.
    pub distance: f32,
    /// Volumes, 0..10.
    pub effects: i32,
    pub voices: i32,
    pub music: i32,
    /// Whether Wren talks to the player over the radio.
    pub wren: bool,
    /// Distance marker on the current objective.
    pub marker: bool,
    pub subtitles: bool,
    /// Hard lightning. Off: a slow, gentle glow instead.
    pub flashes: bool,
    /// Help by situation (tips.rs).
    pub hints: bool,
    /// Blood on walls and floors.
    pub blood: bool,
    /// Off: no shadows, reflections or glow, for slower machines.
    pub quality: bool,
    /// How many pixels are drawn before steady.rs makes a full picture out of them. The
    /// text and symbols on top always stay sharp.
    pub detail: Detail,
    pub keys: Keys,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            mouse: 1.,
            invert: false,
            fov: upright(105.),
            hands: 100,
            nodding: 100,
            distance: boom::LENGTHS.2,
            effects: 8,
            voices: 8,
            music: 6,
            wren: true,
            marker: true,
            subtitles: true,
            flashes: true,
            hints: true,
            blood: true,
            quality: true,
            detail: Detail::Auto,
            keys: Keys::default(),
        }
    }
}
/// The option RESOLUTION.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Detail {
    /// As many pixels as the graphics card can draw as often as the screen shows them (pace.rs).
    Auto,
    Sharp,
    Balanced,
    Fast,
    Fastest,
}
impl Detail {
    const ALL: [(Self, &'static str, i32); 5] = [
        (Self::Auto, "AUTO", 100),
        (Self::Sharp, "SHARP", 100),
        (Self::Balanced, "BALANCED", 80),
        (Self::Fast, "FAST", 67),
        (Self::Fastest, "FASTEST", 50),
    ];
    fn place(self) -> usize {
        Self::ALL.iter().position(|d| d.0 == self).unwrap_or(0)
    }
    pub fn name(self) -> &'static str {
        Self::ALL[self.place()].1
    }
    /// Width of the drawn picture in percent of the window. For AUTO that is where it begins.
    pub fn share(self) -> i32 {
        Self::ALL[self.place()].2
    }
    /// Up to more pixels, down to fewer. AUTO is above SHARP.
    fn step(self, by: i32) -> Self {
        Self::ALL[(self.place() as i32 - by).clamp(0, Self::ALL.len() as i32 - 1) as usize].0
    }
    fn read(name: &str) -> Option<Self> {
        Self::ALL.iter().find(|d| d.1.eq_ignore_ascii_case(name)).map(|d| d.0)
    }
}
/// Number of lines in the options screen.
pub const LINES: usize = 17;

/// The horizontal field of view, in degrees, that a vertical one gives on a screen
/// of 16 to 9. Wider screens show more at the sides, narrower ones less.
fn across(upright: f32) -> f32 {
    2. * ((upright.to_radians() * 0.5).tan() * 16. / 9.).atan().to_degrees()
}
/// The other way round.
fn upright(across: f32) -> f32 {
    2. * ((across.to_radians() * 0.5).tan() * 9. / 16.).atan().to_degrees()
}
/// Narrowest and widest picture, horizontally.
const VIEW: (f32, f32) = (75., 120.);

impl Settings {
    /// Label and current value of one line in the options screen.
    pub fn line(&self, i: usize) -> (&'static str, String) {
        let switch = |on: bool| if on { "ON" } else { "OFF" }.to_string();
        match i {
            0 => ("FIELD OF VIEW", format!("{:.0}", across(self.fov))),
            1 => ("SIZE OF YOUR HANDS", format!("{} %", self.hands)),
            2 => ("MOUSE SPEED", format!("{:.1}", self.mouse)),
            3 => ("INVERT MOUSE", switch(self.invert)),
            4 => ("THIRD-PERSON DISTANCE", format!("{:.1} M", self.distance)),
            5 => ("EFFECTS VOLUME", format!("{}", self.effects)),
            6 => ("VOICE VOLUME", format!("{}", self.voices)),
            7 => ("MUSIC VOLUME", format!("{}", self.music)),
            8 => ("WREN ON THE RADIO", switch(self.wren)),
            9 => ("SUBTITLES", switch(self.subtitles)),
            10 => ("OBJECTIVE MARKER", switch(self.marker)),
            11 => ("LIGHTNING", if self.flashes { "FLASHES" } else { "SOFT" }.to_string()),
            12 => ("BLOOD", switch(self.blood)),
            13 => ("HEAD MOVEMENT", format!("{} %", self.nodding)),
            14 => ("HIGH QUALITY", switch(self.quality)),
            16 => ("HINTS", switch(self.hints)),
            _ => ("RESOLUTION", match self.detail {
                Detail::Auto => "AUTO".to_string(),
                d => format!("{}, {} %", d.name(), d.share()),
            }),
        }
    }
    /// Wider (`by` = 1) or narrower (`by` = -1), in steps of five degrees. Also on
    /// F7 and F6.
    pub fn widen(&mut self, by: i32) {
        let now = across(self.fov).round() / 5.;
        let next = if by > 0 { now.floor() + 1. } else { now.ceil() - 1. } * 5.;
        self.fov = upright(next.clamp(VIEW.0, VIEW.1));
    }
    /// How far the picture spreads at present, compared with a new game.
    pub fn spread(&self) -> f32 {
        let half = |fov: f32| (fov.to_radians() * 0.5).tan();
        half(self.fov) / half(Self::default().fov)
    }
    /// Change one line up (`by` = 1) or down (`by` = -1).
    pub fn adjust(&mut self, i: usize, by: i32) {
        let f = by as f32;
        match i {
            0 => self.widen(by),
            1 => self.hands = (self.hands + by * 10).clamp(70, 130),
            2 => self.mouse = ((self.mouse + f * 0.1) * 10.).round().clamp(1., 40.) / 10.,
            3 => self.invert = !self.invert,
            4 => {
                let (short, long, _) = boom::LENGTHS;
                self.distance = (((self.distance + f * 0.5) * 2.).round() / 2.).clamp(short, long)
            }
            5 => self.effects = (self.effects + by).clamp(0, 10),
            6 => self.voices = (self.voices + by).clamp(0, 10),
            7 => self.music = (self.music + by).clamp(0, 10),
            8 => self.wren = !self.wren,
            9 => self.subtitles = !self.subtitles,
            10 => self.marker = !self.marker,
            11 => self.flashes = !self.flashes,
            12 => self.blood = !self.blood,
            13 => self.nodding = (self.nodding + by * 10).clamp(0, 100),
            14 => self.quality = !self.quality,
            16 => self.hints = !self.hints,
            _ => self.detail = self.detail.step(by),
        }
    }
    fn write(&self) -> String {
        format!(
            "mouse {}\ninvert {}\nfov {}\nhands {}\nnodding {}\ndistance {}\ndetail {}\neffects {}\nvoices {}\nmusic {}\nwren {}\nmarker {}\nsubtitles {}\nflashes {}\nhints {}\nblood {}\nquality {}\n{}",
            self.mouse,
            self.invert,
            self.fov,
            self.hands,
            self.nodding,
            self.distance,
            self.detail.name(),
            self.effects,
            self.voices,
            self.music,
            self.wren,
            self.marker,
            self.subtitles,
            self.flashes,
            self.hints,
            self.blood,
            self.quality,
            self.keys.write()
        )
    }
    fn read(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let Some((name, value)) = line.split_once(' ') else {
                continue;
            };
            let value = value.trim();
            let on = value == "true";
            let number = value.parse::<f32>().ok().filter(|n| n.is_finite());
            match (name, number) {
                ("mouse", Some(n)) => s.mouse = n.clamp(0.1, 4.),
                ("fov", Some(n)) => s.fov = n.clamp(upright(VIEW.0), upright(VIEW.1)),
                ("hands", Some(n)) => s.hands = (n as i32).clamp(70, 130),
                ("nodding", Some(n)) => s.nodding = (n as i32).clamp(0, 100),
                ("distance", Some(n)) => s.distance = n.clamp(boom::LENGTHS.0, boom::LENGTHS.1),
                ("detail", _) => s.detail = Detail::read(value).unwrap_or(s.detail),
                // Up to the sixth build it was a number, and the whole picture was the default.
                ("scale", Some(n)) if n < 100. => s.detail = if n < 60. { Detail::Fastest } else if n < 75. { Detail::Fast } else { Detail::Balanced },
                ("effects", Some(n)) => s.effects = (n as i32).clamp(0, 10),
                ("voices", Some(n)) => s.voices = (n as i32).clamp(0, 10),
                ("music", Some(n)) => s.music = (n as i32).clamp(0, 10),
                ("invert", _) => s.invert = on,
                ("key", _) => s.keys.read(value),
                ("wren", _) => s.wren = on,
                ("marker", _) => s.marker = on,
                ("subtitles", _) => s.subtitles = on,
                ("flashes", _) => s.flashes = on,
                ("hints", _) => s.hints = on,
                ("blood", _) => s.blood = on,
                ("quality", _) => s.quality = on,
                _ => {}
            }
        }
        s.keys.mend();
        s
    }
    pub fn load() -> Self {
        let text = folder().and_then(|f| std::fs::read_to_string(f.join("settings")).ok());
        text.map_or_else(Self::default, |t| Self::read(&t))
    }
    pub fn save(&self) {
        store_file("settings", self.write().as_bytes());
    }
}

/// A small file of ours beside the options, or None if there is none.
pub fn kept(name: &str) -> Option<String> {
    std::fs::read_to_string(folder()?.join(name)).ok()
}
pub fn keep(name: &str, bytes: &[u8]) -> bool {
    store_file(name, bytes)
}
fn folder() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("XDG_CONFIG_HOME").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p).join("null"));
    }
    // Windows has a folder of its own for what programs remember.
    #[cfg(windows)]
    if let Some(p) = std::env::var_os("APPDATA").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p).join("NULL"));
    }
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".config/null"))
}
/// Write to a temporary file first, so a crash cannot leave half a save behind.
fn store_file(name: &str, bytes: &[u8]) -> bool {
    let Some(dir) = folder() else { return false };
    let temporary = dir.join(format!("{name}.part"));
    std::fs::create_dir_all(&dir).is_ok()
        && std::fs::write(&temporary, bytes).is_ok()
        && std::fs::rename(&temporary, dir.join(name)).is_ok()
}

impl Game {
    /// F5. Works at any time, even in the middle of a jump.
    pub fn quicksave(&mut self) {
        if self.won || self.hp <= 0. {
            return;
        }
        // Loading should not repeat old sounds.
        self.sounds.clear();
        let ok = store_file("quicksave", &store::encode(self));
        self.say(if ok { "SAVED" } else { "COULD NOT WRITE THE SAVE FILE" });
    }
    /// F8. Leaves the running mission alone if there is no usable save.
    pub fn quickload(&mut self) {
        let bytes = folder().and_then(|f| std::fs::read(f.join("quicksave")).ok());
        match bytes.and_then(|b| store::decode::<Self>(&b)).filter(Self::sound) {
            Some(mut g) => {
                g.cheats.after_load(&self.cheats);
                // An arc burning at this moment, here or in the save, goes out.
                let lit = std::mem::replace(self, g).arc.lit;
                self.arc.lit |= lit;
                self.arc_out();
                self.menu = false;
                self.say("LOADED");
            }
            None => self.say("NO SAVE FOR THIS VERSION"),
        }
    }
    /// Check that a loaded mission fits the current level, because the lists in
    /// it are indexed in parallel with the level's own.
    fn sound(&self) -> bool {
        let l = level();
        self.w.len() == l.w.len()
            && self.dark.len() == l.lamps.len()
            && self.guards.len() == l.cast.len()
            && self.charged.len() == l.pools.len()
            && self.props.len() == PROPS.len()
            && self.owned.len() == Upgrade::ALL.len()
            && self.steam.len() == steam::VALVES.len()
            && self.singe.len() == blaze::fuels().len()
            && self.spent.len() == blaze::extinguishers().len()
            && self.nozzles.len() == sprinkle::heads().len()
            && self.embers.len() == hearth::HEARTHS.len()
            && self.motors.len() == motor::CARS.len()
            && self.automats.len() == vending::machines().count()
            && self.radios.len() == radio::sets().len()
            && self.slings.len() == loads::RIGS.len()
            && self.limps.iter().all(|l| l.who < self.guards.len())
            && self.climber.line.is_none_or(|(i, _)| i < lines::LINES.len())
            && self.climber.on.is_none_or(|i| i < pipes::ROUTES.len())
            && self.arc.who.max(self.arc.side).is_none_or(|i| i < self.guards.len())
            && self.finish.is_none_or(|f| f.victim.max(f.second.unwrap_or(0)) < self.guards.len())
            && self.assassin.now.is_none_or(|s| s.victim < self.guards.len())
            && self.assassin.dead.iter().all(|r| r.who < self.guards.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn options_survive_a_round_trip_and_bad_input() {
        let mut s = Settings::default();
        for i in 0..LINES {
            s.adjust(i, -1);
        }
        assert_eq!(Settings::read(&s.write()), s);
        let odd = Settings::read("fov 9000\nhands 5\nmouse NaN\nnonsense\nmusic -4");
        assert_eq!((odd.line(0).1.as_str(), odd.hands, odd.mouse, odd.music), ("120", 70, 1., 0));
    }

    #[test]
    fn the_resolution_of_an_older_version_is_understood() {
        let read = |text: &str| Settings::read(text).detail;
        assert_eq!([read(""), read("scale 100"), read("detail nonsense")], [Detail::Auto; 3]);
        assert_eq!([read("scale 85"), read("scale 67"), read("scale 50")], [Detail::Balanced, Detail::Fast, Detail::Fastest]);
    }

    /// The way over the disk, beginning without a folder. Everything else about saves is
    /// tested in memory. Call it with a folder of its own, or it leaves things alone:
    /// `XDG_CONFIG_HOME=/tmp/null-saves dev/test -v saves_reach_the_disk`
    #[test]
    #[ignore = "writes files"]
    fn saves_reach_the_disk() {
        let Some(dir) = folder().filter(|f| f.starts_with("/tmp")) else {
            println!("nothing done: XDG_CONFIG_HOME is not below /tmp");
            return;
        };
        let _ = std::fs::remove_dir_all(&dir);
        let mut options = Settings::default();
        options.adjust(0, 1);
        options.save();
        assert_eq!(Settings::load(), options);
        let mut g = Game::new();
        g.tick(1. / 120., &[0; 512]);
        let here = g.b.p;
        g.quicksave();
        assert!(dir.join("quicksave").is_file());
        g.b.p = here + V(5., 0., 0.);
        g.quickload();
        assert!((g.b.p - here).len() < 0.001, "back where it was saved");
        // A file of another build is refused, and the running mission goes on.
        std::fs::write(dir.join("quicksave"), b"something else").unwrap();
        g.b.p = here + V(5., 0., 0.);
        g.quickload();
        assert!((g.b.p - here).len() > 4.);
        println!("saved, loaded and refused in {}", dir.display());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The number in the menu is the horizontal one, in even steps.
    #[test]
    fn field_of_view_is_shown_as_players_know_it() {
        // 90 degrees across are 59 upright on a 16:9 screen.
        assert!((across(58.715) - 90.).abs() < 0.01 && (upright(90.) - 58.715).abs() < 0.01);
        let mut s = Settings::default();
        assert_eq!(s.line(0), ("FIELD OF VIEW", "105".to_string()));
        assert!((s.spread() - 1.).abs() < 1e-5);
        s.widen(1);
        assert_eq!(s.line(0).1, "110");
        for _ in 0..20 {
            s.widen(-1);
        }
        assert_eq!(s.line(0).1, "75");
        // The 74 upright of the last version are 107. The next step is even again.
        let mut old = Settings::read("fov 74");
        assert_eq!(old.line(0).1, "107");
        old.adjust(0, 1);
        assert_eq!(old.line(0).1, "110");
        old = Settings::read("fov 74");
        old.adjust(0, -1);
        assert_eq!(old.line(0).1, "105");
        for _ in 0..20 {
            old.widen(1);
        }
        assert_eq!(old.line(0).1, "120");
    }
}
