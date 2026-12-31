//! Saves the graphics card from painting walls nobody can see.
//!
//! A wall costs a lot per pixel: photographs, ten lamps, dirt, shadows of people. In a
//! tower full of rooms most of that work used to be thrown away, because something else
//! was in front, painted a moment later. So the scenery is now drawn twice. The first
//! time without any colour, only to note how far away the nearest thing is in every
//! pixel. That is very cheap. The second time in full, and only where a wall really is
//! the nearest thing.
//!
//! Chunks of scenery that lie completely behind others are left out altogether. For
//! that, the card is asked whether the box around a chunk could be seen. What it answered
//! for the last picture decides what is drawn first. Then the boxes of all the others are
//! held against that, and the card draws those that are in view after all. It does so on
//! its own and in the same picture: nothing can appear late when the player turns around.
//!
//! Every question costs a little time too. So hidden chunks that are close together are
//! asked about as a group, and those in view only now and then.
use super::*;
use geometry::Form;

extern "C" {
    fn glColorMask(r: u8, g: u8, b: u8, a: u8);
    fn glGetBooleanv(what: u32, values: *mut u8);
    fn glGenQueries(n: i32, ids: *mut u32);
    fn glBeginQuery(what: u32, id: u32);
    fn glEndQuery(what: u32);
    fn glBeginConditionalRender(id: u32, mode: u32);
    fn glEndConditionalRender();
    fn glGetQueryObjectuiv(id: u32, what: u32, value: *mut u32);
}
/// Asks whether anything of what is drawn can be seen.
const ANY: u32 = 0x8C2F;
/// Wait for the answer. The card itself does the waiting, not the game.
const WAIT: u32 = 0x8E13;
const RESULT: u32 = 0x8866;
const READY: u32 = 0x8867;
/// The boxes are a little larger than what is in them, or their faces would lie in the
/// walls and flicker between visible and not.
const MARGIN: f32 = 0.05;
/// This close to a box, the camera could look out from inside of it.
const INSIDE: f32 = 0.45;
/// Answers take a picture or two to arrive, so that many sets of questions are in use.
const ROUNDS: usize = 4;
/// Most questions in one picture. Whatever is left over is drawn without asking.
const MOST: usize = 400;
/// Hidden chunks in the same square of this many metres share a question...
const SQUARE: f32 = 16.;
/// ...but no more than this many.
const SHARE: usize = 10;
/// Something in view is asked about every so many pictures.
const PAUSE: u32 = 8;

/// Which colours are being written right now. In high quality the fourth channel belongs
/// to steady.rs, so nothing here may simply switch all of them on.
pub(super) unsafe fn channels() -> [u8; 4] {
    let mut now = [1; 4];
    glGetBooleanv(0x0C23, now.as_mut_ptr());
    now
}
pub(super) unsafe fn write([r, g, b, a]: [u8; 4]) {
    glColorMask(r, g, b, a);
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    /// Drawn right away.
    Seen,
    /// Somebody in its group was in view the last time. Ask about each one alone.
    Unsure,
    Hidden,
}
/// What is known about the chunks from one point of view.
pub(super) struct Watch {
    state: Vec<State>,
    ids: [Vec<u32>; ROUNDS],
    /// The chunks each question was about.
    about: [Vec<Vec<usize>>; ROUNDS],
    round: usize,
    count: u32,
}
/// The boxes around all chunks, and the program that draws distances only.
pub(super) struct Hidden {
    program: u32,
    boxes: geometry::Depot,
    bounds: Vec<(V, V)>,
    /// Chunks with the same number are close together.
    groups: Vec<usize>,
}
/// The chunks of one picture. Those that are certainly drawn, and those the card decides
/// about, with the number of the question.
pub(super) struct Sorted {
    sure: Vec<usize>,
    asked: Vec<(u32, Vec<usize>)>,
}

impl Watch {
    pub unsafe fn new(chunks: usize) -> Self {
        let questions = |_| {
            let mut ids = vec![0; MOST];
            glGenQueries(MOST as i32, ids.as_mut_ptr());
            ids
        };
        Self { state: vec![State::Seen; chunks], ids: std::array::from_fn(questions), about: Default::default(), round: 0, count: 0 }
    }
    /// Was this chunk out of sight in the newest picture that the card has told about?
    pub fn hides(&self, chunk: usize) -> bool {
        self.state[chunk] == State::Hidden
    }
    /// Take in the newest answers that have arrived.
    unsafe fn listen(&mut self) {
        for back in 1..=ROUNDS {
            let n = (self.round + ROUNDS - back) % ROUNDS;
            if self.about[n].is_empty() {
                continue;
            }
            let read = |i: usize, what: u32| {
                let mut value = 0;
                glGetQueryObjectuiv(self.ids[n][i], what, &mut value);
                value != 0
            };
            if !read(self.about[n].len() - 1, READY) {
                continue;
            }
            let answers: Vec<bool> = (0..self.about[n].len()).map(|i| read(i, RESULT)).collect();
            for (chunks, yes) in std::mem::take(&mut self.about[n]).into_iter().zip(answers) {
                let state = match (yes, chunks.len()) {
                    (false, _) => State::Hidden,
                    (true, 1) => State::Seen,
                    (true, _) => State::Unsure,
                };
                chunks.into_iter().for_each(|i| self.state[i] = state);
            }
            break;
        }
    }
    /// Sort the chunks in `list` into those to draw at once, those to draw and ask about,
    /// and groups of others to ask about first.
    fn plan(&mut self, list: &[usize], groups: &[usize], inside: impl Fn(usize) -> bool) -> (Vec<usize>, Vec<Vec<usize>>, Vec<Vec<usize>>) {
        self.count = self.count.wrapping_add(1);
        let (mut sure, mut checked, mut asked) = (Vec::new(), Vec::new(), Vec::new());
        let mut hidden: Vec<usize> = Vec::new();
        for &i in list {
            if inside(i) {
                self.state[i] = State::Seen;
            }
            match self.state[i] {
                State::Seen => {
                    sure.push(i);
                    if (self.count + i as u32) % PAUSE == 0 && !inside(i) {
                        checked.push(vec![i]);
                    }
                }
                State::Unsure => asked.push(vec![i]),
                State::Hidden => hidden.push(i),
            }
        }
        hidden.sort_by_key(|i| groups[*i]);
        for same in hidden.chunk_by(|a, b| groups[*a] == groups[*b]) {
            asked.extend(same.chunks(SHARE).map(<[usize]>::to_vec));
        }
        // More questions than there is room for: rather draw too much than too little.
        for rest in asked.split_off(asked.len().min(MOST)) {
            sure.extend(rest);
        }
        checked.truncate(MOST - asked.len());
        (sure, checked, asked)
    }
}

impl Hidden {
    /// `vertex` has to be the very code the scenery is drawn with later. Only then are
    /// both distances exactly the same.
    pub unsafe fn load(legacy: bool, vertex: &str, bounds: Vec<(V, V)>) -> Self {
        let grow = V(MARGIN, MARGIN, MARGIN);
        let mut boxes = geometry::Depot::new(legacy, false);
        for (low, high) in &bounds {
            let mut b = Batch::default();
            box_faces(&mut b, (*low + *high) * 0.5, *high - *low + grow * 2.);
            boxes.add(b);
        }
        boxes.finish();
        let mut known: HashMap<[i32; 3], usize> = HashMap::new();
        let groups = bounds
            .iter()
            .map(|(low, high)| {
                let mid = (*low + *high) * 0.5;
                let key = [mid.0 / SQUARE, mid.1 / 5., mid.2 / SQUARE].map(|x| x.floor() as i32);
                let next = known.len();
                *known.entry(key).or_insert(next)
            })
            .collect();
        Self { program: compile(vertex, "#version 120\nvoid main(){gl_FragColor=vec4(0.);}"), boxes, bounds, groups }
    }
    /// Draw the chunks in `list` (nearest first) with `program`, except for those that are
    /// hidden behind others. `form`: what the program needs to know. `chunks` has all of them. Whatever
    /// is less than `cut` metres ahead of the camera is not in the picture: a mirror cuts
    /// off its own wall that way.
    pub unsafe fn sift(&self, watch: &mut Watch, camera: &hall::Camera, cut: f32, list: &[usize], program: u32, form: Form, chunks: &geometry::Depot) -> Sorted {
        watch.listen();
        // A box that is cut open has lost its front, so it cannot be asked about.
        let inside = |i: usize| {
            let (low, high) = self.bounds[i];
            lamps::gap(camera.eye, low, high) < INSIDE || (cut > 0. && nearest(camera, low, high) < cut + 2. * MARGIN)
        };
        let (sure, checked, asked) = watch.plan(list, &self.groups, inside);
        let paint = channels();
        glUseProgram(program);
        chunks.open(form);
        chunks.draw_all(&sure);
        // The questions: is any of the box in front of what is there by now?
        glUseProgram(self.program);
        glColorMask(0, 0, 0, 0);
        glDepthMask(0);
        let round = watch.round;
        watch.round = (round + 1) % ROUNDS;
        let ids = &watch.ids[round];
        self.boxes.open(Form::Bare);
        for (id, some) in ids.iter().zip(asked.iter().chain(&checked)) {
            glBeginQuery(ANY, *id);
            self.boxes.draw_all(some);
            glEndQuery(ANY);
        }
        glDepthMask(1);
        write(paint);
        glUseProgram(program);
        chunks.open(form);
        for (id, some) in ids.iter().zip(&asked) {
            glBeginConditionalRender(*id, WAIT);
            chunks.draw_all(some);
            glEndConditionalRender();
        }
        chunks.close();
        let sorted = Sorted { sure, asked: ids.iter().copied().zip(asked.iter().cloned()).collect() };
        watch.about[round] = asked.into_iter().chain(checked).collect();
        sorted
    }
    /// For things far away: `draw` all of them or nothing. That takes a single question, and
    /// tells rooms without a window from places with a view. `ask`: the chunks whose boxes hold
    /// everything that will be drawn.
    pub unsafe fn all_or_none(&self, watch: &mut Watch, eye: V, ask: &[usize], draw: impl FnOnce()) {
        watch.listen();
        // From inside of a box only its far side can be seen, which says nothing about what
        // is in it.
        let inside = |i: usize| lamps::gap(eye, self.bounds[i].0, self.bounds[i].1) < INSIDE;
        let known = ask.iter().all(|i| watch.state[*i] == State::Hidden && !inside(*i));
        // Whoever has a view keeps it for a while. The boxes of a whole city cover the picture
        // dozens of times, so then it is enough to ask now and then.
        watch.count = watch.count.wrapping_add(1);
        let round = watch.round;
        let id = watch.ids[round][0];
        if known || watch.count % PAUSE == 0 {
            watch.round = (round + 1) % ROUNDS;
            let paint = channels();
            glUseProgram(self.program);
            glColorMask(0, 0, 0, 0);
            glDepthMask(0);
            self.boxes.open(Form::Bare);
            glBeginQuery(ANY, id);
            self.boxes.draw_all(ask);
            glEndQuery(ANY);
            glDepthMask(1);
            write(paint);
            watch.about[round] = vec![ask.to_vec()];
        }
        if known {
            glBeginConditionalRender(id, WAIT);
        }
        draw();
        if known {
            glEndConditionalRender();
        }
    }
    /// First pass: fill in the distances of everything in `list` that can be seen.
    pub unsafe fn lay(&self, watch: &mut Watch, camera: &hall::Camera, cut: f32, list: &[usize], chunks: &geometry::Depot) -> Sorted {
        let paint = channels();
        glColorMask(0, 0, 0, 0);
        let sorted = self.sift(watch, camera, cut, list, self.program, Form::Bare, chunks);
        write(paint);
        glDepthFunc(515); // from now on "just as near" counts as visible
        sorted
    }
    pub unsafe fn done(&self) {
        glDepthFunc(513);
    }
}
/// How far ahead of the camera the nearest corner of a box is.
fn nearest(camera: &hall::Camera, low: V, high: V) -> f32 {
    let half = (high - low) * 0.5;
    (low + half - camera.eye).dot(camera.forward) - half.dot(camera.forward.abs())
}
impl Sorted {
    /// Paint the chunks, except for those that turned out to be hidden.
    /// `paint` may keep chunks back to send several at once: `None` tells it to let go of them.
    pub unsafe fn paint(&self, mut paint: impl FnMut(Option<usize>)) {
        for (id, chunks) in &self.asked {
            glBeginConditionalRender(*id, WAIT);
            chunks.iter().for_each(|i| paint(Some(*i)));
            paint(None);
            glEndConditionalRender();
        }
        // From far to near. Where two walls share a place, the nearer chunk wins. All that
        // is in view gets here after four pictures at most, so the winner stays the same.
        self.sure.iter().rev().for_each(|i| paint(Some(*i)));
        paint(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn watch(state: Vec<State>) -> Watch {
        Watch { state, ids: Default::default(), about: Default::default(), round: 0, count: 0 }
    }
    #[test]
    fn every_chunk_is_drawn_or_asked_about_once() {
        for n in [5, 50, 9000] {
            let kinds = [State::Seen, State::Hidden, State::Unsure, State::Hidden];
            let mut w = watch((0..n).map(|i| kinds[i % 4]).collect());
            let list: Vec<usize> = (0..n).collect();
            let groups: Vec<usize> = (0..n).map(|i| i % 7).collect();
            let (sure, checked, asked) = w.plan(&list, &groups, |i| i == 1);
            assert!(checked.len() + asked.len() <= MOST);
            assert!(sure.contains(&1), "the camera is inside of number 1");
            let mut all: Vec<usize> = sure.into_iter().chain(asked.into_iter().flatten()).collect();
            all.sort();
            assert_eq!(all, list);
        }
    }
    #[test]
    fn a_mirror_cuts_open_what_stands_in_its_wall() {
        // The camera is 3 m behind the glass and looks towards -Z.
        let c = hall::Camera::new(Y, 0., 0., 1.6, 0.76);
        let ahead = |z: f32| nearest(&c, V(-1., 0., z - 1.), V(1., 2., z + 1.));
        assert!((ahead(-3.) - 2.).abs() < 1e-3, "reaches into the wall");
        assert!((ahead(-6.) - 5.).abs() < 1e-3);
    }
    #[test]
    fn only_neighbours_share_a_question() {
        let mut w = watch(vec![State::Hidden; 40]);
        let list: Vec<usize> = (0..40).collect();
        let groups: Vec<usize> = (0..40).map(|i| i % 3).collect();
        let (_, _, asked) = w.plan(&list, &groups, |_| false);
        for some in asked {
            assert!(some.len() <= SHARE && some.iter().all(|i| groups[*i] == groups[some[0]]));
        }
    }
}
