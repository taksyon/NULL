//! Films of the places in tour.rs, and how much light the Glitch marker gives off in
//! every picture of such a film.
//!
//! `film=marker-close-a,0.0167,32` takes a place thirty-two times, each picture 0.0167
//! seconds later than the one before. portrait.rs does the same for shots of the player.
//! `dev/film` asks for either.
//!
//! With `NULL_LIGHT=1` every picture is drawn a second time without the marker. The
//! difference is what the marker adds and takes away. Seen by eye, a flicker always looks
//! stronger or weaker than it is, depending on the picture one happens to look at.
//! `NULL_LIGHT=only` keeps the numbers and no pictures, for films of many seconds.
use super::*;

/// One picture to take: the place, how many simulation steps later than usual, and the
/// number to put behind its name.
pub(super) type Take = (Stop, usize, String);

/// The places as they are, and in front of them those that are to be filmed.
pub(super) fn takes(list: Vec<Stop>, all: Vec<Stop>, wanted: &[String]) -> Vec<Take> {
    let mut out = Vec::new();
    for film in wanted.iter().filter_map(|w| w.strip_prefix("film=")) {
        let mut parts = film.split(',');
        let (Some(name), Some(step), Some(count)) =
            (parts.next(), parts.next().and_then(|x| x.parse::<f32>().ok()), parts.next().and_then(|x| x.parse::<usize>().ok()))
        else {
            continue;
        };
        let Some(stop) = all.iter().find(|s| s.name == name) else { continue };
        let digits = (count.max(1) - 1).to_string().len().max(2);
        out.extend((0..count).map(|i| (Stop { ..*stop }, (step * i as f32 * 120.).round() as usize, format!("+{i:0digits$}"))));
    }
    out.extend(list.into_iter().map(|s| (s, 0, String::new())));
    out
}

/// What the marker does to a picture, all numbers as shares of the whole picture.
#[derive(Clone, Copy, Default)]
pub(super) struct Glow {
    /// Light added and taken away, in thousandths of what an all white picture gives off.
    pub more: f32,
    pub less: f32,
    /// The brightest place it made brighter, 0 to 1 as on the display.
    pub peak: f32,
    /// Percent of the picture that can be told apart from the one without it.
    pub area: f32,
    /// How far its strongest third stands out from what is behind it, as a distance between
    /// colours (CIELAB): 2 is the least anybody can see, 100 is black next to white.
    pub clear: f32,
}

/// The way a colour looks: how light it is, from red to green and from blue to yellow.
fn looks(p: [f32; 3]) -> [f32; 3] {
    let mix = |a: f32, b: f32, c: f32, white: f32| {
        let t = (p[0] * a + p[1] * b + p[2] * c) / white;
        if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16. / 116. }
    };
    let (x, y, z) = (mix(0.4124, 0.3576, 0.1805, 0.9505), mix(0.2126, 0.7152, 0.0722, 1.), mix(0.0193, 0.1192, 0.9505, 1.089));
    [116. * y - 16., 500. * (x - y), 200. * (y - z)]
}

/// Compare a picture with the same one without the marker.
pub(super) fn glow(with: &[u8], without: &[u8]) -> Glow {
    // From what the display is told to the light it gives off.
    let table: Vec<f32> = (0..256).map(|i| (i as f32 / 255.).powf(2.2)).collect();
    let light = |p: &[u8]| 0.2126 * table[p[0] as usize] + 0.7152 * table[p[1] as usize] + 0.0722 * table[p[2] as usize];
    let mut g = Glow::default();
    let mut apart = Vec::new();
    for (a, b) in with.chunks_exact(4).zip(without.chunks_exact(4)) {
        if a[..3] == b[..3] {
            continue;
        }
        let by = light(a) - light(b);
        if by > 0. { g.more += by } else { g.less -= by }
        let far = (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap_or(0);
        if far > 5 {
            g.area += 1.;
            let [p, q] = [a, b].map(|p| looks([0, 1, 2].map(|i| table[p[i] as usize])));
            apart.push((0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f32>().sqrt());
            if by > 0. {
                g.peak = g.peak.max(a[..3].iter().copied().max().unwrap_or(0) as f32 / 255.);
            }
        }
    }
    apart.sort_by(|a, b| b.total_cmp(a));
    apart.truncate(apart.len().div_ceil(3));
    g.clear = apart.iter().sum::<f32>() / apart.len().max(1) as f32;
    let pixels = (with.len() / 4).max(1) as f32;
    (g.more, g.less, g.area) = (g.more * 1000. / pixels, g.less * 1000. / pixels, g.area * 100. / pixels);
    g
}

/// The numbers of a whole film: a line for each picture into `light.txt`, and the curve
/// as one line of text, a letter for each picture.
#[derive(Default)]
pub(super) struct Curve(Vec<Glow>, String);

impl Curve {
    /// Whether anybody asked for it.
    pub fn wanted() -> bool {
        std::env::var_os("NULL_LIGHT").is_some()
    }
    /// Whether nobody wants to see the pictures.
    pub fn alone() -> bool {
        std::env::var_os("NULL_LIGHT").is_some_and(|x| x == "only")
    }
    pub fn add(&mut self, name: &str, g: Glow) {
        self.1 += &format!("{name:26} light +{:.3} -{:.3}  brightest {:.2}  area {:.2} %  clear {:.0}\n", g.more, g.less, g.peak, g.area, g.clear);
        self.0.push(g);
    }
    pub fn tell(&self) {
        if self.0.is_empty() {
            return;
        }
        _ = std::fs::write("light.txt", &self.1);
        let mean = |f: fn(&Glow) -> f32| self.0.iter().map(f).sum::<f32>() / self.0.len() as f32;
        let most = |f: fn(&Glow) -> f32| self.0.iter().map(f).fold(0., f32::max);
        println!(
            "light on average +{:.3} -{:.3}, at most +{:.3}, brightest {:.2}, area {:.2} %, at most {:.2} %, clear {:.0}, at least {:.0}",
            mean(|g| g.more), mean(|g| g.less), most(|g| g.more), most(|g| g.peak), mean(|g| g.area), most(|g| g.area), mean(|g| g.clear), self.0.iter().map(|g| g.clear).fold(f32::MAX, f32::min)
        );
        let top = most(|g| g.area).max(1e-6);
        let curve: String = self.0.iter().map(|g| [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'][(g.area / top * 8.).round() as usize]).collect();
        println!("light |{curve}|");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_and_darkness_are_counted_apart() {
        let without = [100u8, 100, 100, 255, 100, 100, 100, 255, 100, 100, 100, 255, 100, 100, 100, 255];
        let mut with = without;
        with[0..3].copy_from_slice(&[200, 200, 200]);
        with[4..7].copy_from_slice(&[0, 0, 0]);
        let g = glow(&with, &without);
        assert!(g.more > 0. && g.less > 0. && g.more > g.less, "{} {}", g.more, g.less);
        assert_eq!((g.area, g.peak), (50., 200. / 255.));
        // Black next to white, and nothing at all.
        assert!((glow(&[255; 4], &[0, 0, 0, 255]).clear - 100.).abs() < 0.5);
        assert_eq!(glow(&without, &without).clear, 0.);
    }
}
