//! How many pixels are drawn, so that the picture stays fluent: the options RESOLUTION and AUTO.
//!
//! Nearly everything a picture costs is work per pixel. steady.rs can make a full picture out
//! of the last smaller ones, so drawing fewer is the one thing that makes every place faster.
//! How many are enough depends on the place, the screen and the graphics card. With AUTO the
//! card measures how long it works on a picture, and [`Pace::judge`] goes a step up or down
//! when that is needed. Nobody sees the step, because the average goes on from where it was.
//!
//! Photographs, tests and measurements always begin with everything, so they stay the same
//! from day to day. `--share=67` draws them with 67 percent of the width.
use super::*;
use crate::settings::Settings;

extern "C" {
    fn glGenQueries(n: i32, ids: *mut u32);
    fn glQueryCounter(id: u32, what: u32);
    fn glGetQueryObjectiv(id: u32, what: u32, value: *mut i32);
    fn glGetQueryObjectui64v(id: u32, what: u32, value: *mut u64);
    fn SDL_GetWindowDisplayMode(win: Ptr, mode: *mut [i32; 6]) -> i32;
    fn SDL_GetWindowDisplayIndex(win: Ptr) -> i32;
    fn SDL_GetCurrentDisplayMode(index: i32, mode: *mut [i32; 6]) -> i32;
}
const TIMESTAMP: u32 = 0x8E28;
const RESULT: u32 = 0x8866;
const READY: u32 = 0x8867;

/// The widths AUTO chooses from, in percent. Below two thirds one begins to see it.
const STEPS: [i32; 4] = [100, 87, 77, 67];
/// So much of the time between two pictures on the screen the card may use. The rest is for
/// moments that cost more, and for the desktop.
const FULL: f32 = 0.88;
/// A step up has to leave so much of that free, or the next moment would take it back.
const ROOM: f32 = 0.88;
/// So many seconds have to pass, too slow or quick enough, before a step: down, up.
const WAIT: (f32, f32) = (0.7, 4.);
/// If all steps down together leave more than this of the time, they have not helped: then it is
/// not the pixels that take so long, but the card waits for the processor. So all of them come
/// back, and for so many seconds nothing is tried, each time twice as long, up to the last number.
const VAIN: f32 = 0.9;
const REST: (f32, f32) = (15., 240.);
/// Pictures that are on their way to the screen at the same time.
const RING: usize = 5;

#[derive(Default)]
pub(super) struct Pace {
    /// Index into `STEPS`.
    step: usize,
    /// Is the choice ours at the moment?
    free: bool,
    /// Milliseconds of the card per picture, calmed.
    cost: Option<f32>,
    /// Since the last step.
    waited: f32,
    /// For how long pictures have taken too long.
    over: f32,
    /// What a picture took with all pixels, until it is known whether fewer help.
    before: Option<f32>,
    /// Seconds until the next try after one that did not, and how long that pause was.
    rest: f32,
    paused: f32,
    last: Option<Instant>,
    /// Milliseconds between two pictures on this screen, and when that was last asked.
    room: f32,
    asked: Option<Instant>,
    queries: Vec<[u32; 2]>,
    /// Pictures begun, pictures whose time is known.
    turn: (usize, usize),
}
impl Pace {
    /// A picture of the game begins.
    pub unsafe fn begin(&mut self, win: Ptr, settings: &Settings, full: bool) {
        self.free = full && settings.detail == settings::Detail::Auto;
        let now = Instant::now();
        let passed = self.last.replace(now).map_or(0., |l| (now - l).as_secs_f32());
        if !self.free {
            return;
        }
        // The window may have moved to another screen.
        if self.asked.is_none_or(|t| (now - t).as_secs_f32() > 2.) {
            self.asked = Some(now);
            self.room = 1000. / refresh(win) as f32;
        }
        if self.queries.is_empty() {
            self.queries = vec![[0; 2]; RING];
            self.queries.iter_mut().for_each(|q| glGenQueries(2, q.as_mut_ptr()));
        }
        // Whatever the card has finished meanwhile. Never wait for it.
        while self.turn.1 < self.turn.0 {
            let q = self.queries[self.turn.1 % RING];
            let mut ready = 0;
            glGetQueryObjectiv(q[1], READY, &mut ready);
            if ready == 0 && self.turn.0 - self.turn.1 < RING {
                break;
            }
            let mut at = [0u64; 2];
            for (id, t) in q.iter().zip(&mut at) {
                glGetQueryObjectui64v(*id, RESULT, t);
            }
            self.turn.1 += 1;
            self.felt(at[1].saturating_sub(at[0]) as f32 / 1e6);
        }
        self.judge(passed.min(0.1));
        glQueryCounter(self.queries[self.turn.0 % RING][0], TIMESTAMP);
    }
    /// The picture is drawn.
    pub unsafe fn end(&mut self) {
        if self.free {
            glQueryCounter(self.queries[self.turn.0 % RING][1], TIMESTAMP);
            self.turn.0 += 1;
        }
    }
    /// One more picture took so many milliseconds. A single slow one is not worth a step.
    fn felt(&mut self, cost: f32) {
        self.cost = Some(self.cost.map_or(cost, |c| c + (cost.min(c * 2.5) - c) * 0.06));
    }
    /// Go a step up or down if it is time to.
    fn judge(&mut self, passed: f32) {
        self.waited += passed;
        self.rest = (self.rest - passed).max(0.);
        let Some(cost) = self.cost else { return };
        let most = self.room * FULL;
        self.over = if cost > most { self.over + passed } else { 0. };
        if self.waited > WAIT.0 {
            if cost <= most {
                (self.before, self.paused) = (None, 0.);
            } else if self.step + 1 == STEPS.len() {
                if self.before.take().is_some_and(|before| cost > before * VAIN) {
                    self.paused = (self.paused * 2.).clamp(REST.0, REST.1);
                    (self.rest, self.waited, self.over) = (self.paused, 0., 0.);
                    self.step = 0;
                    return;
                }
            }
        }
        let next = if self.over > WAIT.0 && self.rest <= 0. && self.step + 1 < STEPS.len() {
            self.step + 1
        } else if self.step > 0 && self.waited > WAIT.1 && cost * growth(self.step, self.step - 1) < most * ROOM {
            self.step - 1
        } else {
            return;
        };
        if self.step == 0 {
            self.before = Some(cost);
        }
        // What it will cost from now on, until the card says so itself.
        self.cost = Some(cost * growth(self.step, next));
        self.step = next;
        (self.waited, self.over) = (0., 0.);
    }
    fn share(&self) -> i32 {
        STEPS[self.step]
    }
}
/// How much more a picture costs after a step. About a third of it is the same in every size.
fn growth(from: usize, to: usize) -> f32 {
    let cost = |i: usize| 0.33 + 0.67 * (STEPS[i] as f32 / 100.).powi(2);
    cost(to) / cost(from)
}
/// Pictures per second of the screen that the window is on.
unsafe fn refresh(win: Ptr) -> i32 {
    // Format, width, height, refresh rate, and a pointer that nobody needs.
    let mut mode = [0i32; 6];
    let index = SDL_GetWindowDisplayIndex(win);
    if index < 0 || SDL_GetCurrentDisplayMode(index, &mut mode) != 0 || mode[3] < 20 {
        SDL_GetWindowDisplayMode(win, &mut mode);
    }
    if mode[3] < 20 { 60 } else { mode[3].min(360) }
}
/// `--share=67`, for photographs and measurements.
fn asked() -> Option<i32> {
    static SHARE: std::sync::OnceLock<Option<i32>> = std::sync::OnceLock::new();
    *SHARE.get_or_init(|| std::env::args().find_map(|a| a.strip_prefix("--share=")?.parse::<i32>().ok()).map(|n| n.clamp(33, 100)))
}
impl View {
    /// How wide the picture is drawn, in percent of the window. `full` quality has an average
    /// that fills in the rest. A `single` picture has none and needs every pixel.
    pub fn share(&self, full: bool, single: bool) -> i32 {
        if full && single {
            return 100;
        }
        if let Some(share) = asked() {
            return share;
        }
        // LOW is only stretched. A change of size would show, so AUTO leaves it alone.
        if full && self.pace.free { self.pace.share() } else { self.settings.detail.share() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A place that costs so many milliseconds at full size, for some seconds.
    fn stay(p: &mut Pace, cost: f32, seconds: f32) -> usize {
        let mut steps = 0;
        for _ in 0..(seconds * 100.) as usize {
            let before = p.step;
            p.felt(cost * (0.33 + 0.67 * (p.share() as f32 / 100.).powi(2)));
            p.judge(0.01);
            steps += (p.step != before) as usize;
        }
        steps
    }
    #[test]
    fn a_slow_place_gets_fewer_pixels_and_a_quick_one_gets_them_back() {
        let mut p = Pace { room: 1000. / 144., ..Pace::default() };
        stay(&mut p, 5., 5.);
        assert_eq!(p.share(), 100, "fast enough as it is");
        stay(&mut p, 20., 6.);
        assert_eq!(p.share(), 67, "as few as nobody notices, and no fewer");
        stay(&mut p, 3., 30.);
        assert_eq!(p.share(), 100);
    }
    #[test]
    fn it_does_not_go_back_and_forth() {
        for tenth in 40..140 {
            let mut p = Pace { room: 1000. / 144., ..Pace::default() };
            stay(&mut p, tenth as f32 / 10., 15.);
            assert_eq!(stay(&mut p, tenth as f32 / 10., 60.), 0, "at {tenth} tenths of a millisecond");
        }
    }
    #[test]
    fn pixels_are_not_given_up_for_nothing() {
        // The processor needs ten milliseconds, whatever the card does.
        let mut p = Pace { room: 1000. / 144., ..Pace::default() };
        let mut short = 0;
        for _ in 0..12000 {
            p.felt(10.);
            p.judge(0.01);
            short += (p.share() < 100) as usize;
        }
        assert!(short < 1500, "{short} of 12000 pictures were smaller");
        // As soon as pixels matter again, they are what is saved.
        stay(&mut p, 20., 250.);
        assert_eq!(p.share(), 67);
    }
    #[test]
    fn one_slow_picture_changes_nothing() {
        let mut p = Pace { room: 1000. / 144., ..Pace::default() };
        stay(&mut p, 5., 5.);
        p.felt(60.);
        p.judge(0.01);
        assert_eq!(p.share(), 100);
    }
    /// Photographs are single pictures. The average has nothing to add to them.
    #[test]
    fn single_pictures_are_drawn_in_full() {
        let mut view = View::default();
        view.settings.detail = settings::Detail::Fastest;
        assert_eq!((view.share(true, true), view.share(true, false), view.share(false, false)), (100, 50, 50));
        view.settings.detail = settings::Detail::Auto;
        assert_eq!((view.share(true, false), view.share(false, false)), (100, 100));
    }
}
