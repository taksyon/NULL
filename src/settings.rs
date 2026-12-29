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
    /// Vertical field of view in degrees.
    pub fov: f32,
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
    /// Off: no shadows, reflections or glow, for slower machines.
    pub quality: bool,
    /// Size of the picture before it is stretched to the window, in percent. The
    /// text and symbols on top always stay sharp.
    pub scale: i32,
    pub keys: Keys,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            mouse: 1.,
            invert: false,
            fov: 74.,
            distance: boom::LENGTHS.2,
            effects: 8,
            voices: 8,
            music: 6,
            wren: true,
            marker: true,
            subtitles: true,
            flashes: true,
            quality: true,
            scale: 100,
            keys: Keys::default(),
        }
    }
}
/// Number of lines in the options screen.
pub const LINES: usize = 13;

impl Settings {
    /// Label and current value of one line in the options screen.
    pub fn line(&self, i: usize) -> (&'static str, String) {
        let switch = |on: bool| if on { "ON" } else { "OFF" }.to_string();
        match i {
            0 => ("MOUSE SPEED", format!("{:.1}", self.mouse)),
            1 => ("INVERT MOUSE", switch(self.invert)),
            2 => ("FIELD OF VIEW", format!("{:.0}", self.fov)),
            3 => ("THIRD-PERSON DISTANCE", format!("{:.1} M", self.distance)),
            4 => ("EFFECTS VOLUME", format!("{}", self.effects)),
            5 => ("VOICE VOLUME", format!("{}", self.voices)),
            6 => ("MUSIC VOLUME", format!("{}", self.music)),
            7 => ("WREN ON THE RADIO", switch(self.wren)),
            8 => ("SUBTITLES", switch(self.subtitles)),
            9 => ("OBJECTIVE MARKER", switch(self.marker)),
            10 => ("LIGHTNING", if self.flashes { "FLASHES" } else { "SOFT" }.to_string()),
            11 => ("HIGH QUALITY", switch(self.quality)),
            _ => ("RESOLUTION", format!("{} %", self.scale)),
        }
    }
    /// Change one line up (`by` = 1) or down (`by` = -1).
    pub fn adjust(&mut self, i: usize, by: i32) {
        let f = by as f32;
        match i {
            0 => self.mouse = ((self.mouse + f * 0.1) * 10.).round().clamp(1., 40.) / 10.,
            1 => self.invert = !self.invert,
            2 => self.fov = (self.fov + f * 2.).clamp(56., 100.),
            3 => {
                let (short, long, _) = boom::LENGTHS;
                self.distance = (((self.distance + f * 0.5) * 2.).round() / 2.).clamp(short, long)
            }
            4 => self.effects = (self.effects + by).clamp(0, 10),
            5 => self.voices = (self.voices + by).clamp(0, 10),
            6 => self.music = (self.music + by).clamp(0, 10),
            7 => self.wren = !self.wren,
            8 => self.subtitles = !self.subtitles,
            9 => self.marker = !self.marker,
            10 => self.flashes = !self.flashes,
            11 => self.quality = !self.quality,
            _ => self.scale = (self.scale + by * 10).clamp(50, 100),
        }
    }
    fn write(&self) -> String {
        format!(
            "mouse {}\ninvert {}\nfov {}\ndistance {}\nscale {}\neffects {}\nvoices {}\nmusic {}\nwren {}\nmarker {}\nsubtitles {}\nflashes {}\nquality {}\n{}",
            self.mouse,
            self.invert,
            self.fov,
            self.distance,
            self.scale,
            self.effects,
            self.voices,
            self.music,
            self.wren,
            self.marker,
            self.subtitles,
            self.flashes,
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
                ("fov", Some(n)) => s.fov = n.clamp(56., 100.),
                ("distance", Some(n)) => s.distance = n.clamp(boom::LENGTHS.0, boom::LENGTHS.1),
                ("scale", Some(n)) => s.scale = (n as i32).clamp(50, 100),
                ("effects", Some(n)) => s.effects = (n as i32).clamp(0, 10),
                ("voices", Some(n)) => s.voices = (n as i32).clamp(0, 10),
                ("music", Some(n)) => s.music = (n as i32).clamp(0, 10),
                ("invert", _) => s.invert = on,
                ("key", _) => s.keys.read(value),
                ("wren", _) => s.wren = on,
                ("marker", _) => s.marker = on,
                ("subtitles", _) => s.subtitles = on,
                ("flashes", _) => s.flashes = on,
                ("quality", _) => s.quality = on,
                _ => {}
            }
        }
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

fn folder() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("XDG_CONFIG_HOME").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p).join("null"));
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
            Some(g) => {
                *self = g;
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
            && self.slings.len() == loads::RIGS.len()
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
        let odd = Settings::read("fov 9000\nmouse NaN\nnonsense\nmusic -4");
        assert_eq!((odd.fov, odd.mouse, odd.music), (100., 1., 0));
    }
}
