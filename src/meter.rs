//! A stopwatch for the parts of a picture, only used while measuring (--benchmark
//! with --profile-passes, or --tour with --meter).
//!
//! `mark("walls")` says that everything drawn from here on belongs to the walls. The
//! graphics card notes the time when it gets there, and so does the processor. The
//! table at the end says how long both were busy with each part (the median, so that
//! hiccups do not count), and how many draw calls and triangles it took. While nobody measures, a mark costs next to nothing.
use super::*;
use std::cell::{Cell, RefCell};

extern "C" {
    fn glGenQueries(n: i32, ids: *mut u32);
    fn glQueryCounter(id: u32, what: u32);
    fn glGetQueryObjectui64v(id: u32, what: u32, value: *mut u64);
}
const TIMESTAMP: u32 = 0x8E28;
const RESULT: u32 = 0x8866;
/// Most marks in one picture.
const MOST: usize = 64;

/// One part of the picture: milliseconds in each of many pictures.
#[derive(Clone, Default)]
struct Row {
    name: &'static str,
    card: Vec<f64>,
    processor: Vec<f64>,
    calls: u64,
    triangles: u64,
}
#[derive(Default)]
struct Watch {
    queries: Vec<u32>,
    marks: Vec<(&'static str, Instant, u64, u64)>,
    rows: Vec<Row>,
    pictures: u32,
}
thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static HELD: Cell<bool> = const { Cell::new(false) };
    static DRAWN: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    static WATCH: RefCell<Watch> = RefCell::default();
}

/// Start or stop measuring. Forgets what was measured before.
pub(super) fn switch(on: bool) {
    ON.set(on);
    WATCH.with_borrow_mut(|w| {
        w.marks.clear();
        w.rows.clear();
        w.pictures = 0;
    });
}
/// Something was drawn: called by geometry.rs.
pub(super) fn drew(commands: u64, corners: i32) {
    let (calls, triangles) = DRAWN.get();
    DRAWN.set((calls + commands, triangles + corners as u64 / 3));
}
/// While this is on, no mark counts: a mirror draws the walls again, and all of that belongs
/// to the mirror.
pub(super) fn hold(on: bool) {
    HELD.set(on);
}
/// From here on, everything belongs to `name`.
pub(super) unsafe fn mark(name: &'static str) {
    if !ON.get() || HELD.get() {
        return;
    }
    WATCH.with_borrow_mut(|w| {
        if w.queries.is_empty() {
            w.queries = vec![0; MOST];
            glGenQueries(MOST as i32, w.queries.as_mut_ptr());
        }
        if w.marks.len() < MOST {
            glQueryCounter(w.queries[w.marks.len()], TIMESTAMP);
            let (calls, triangles) = DRAWN.get();
            w.marks.push((name, Instant::now(), calls, triangles));
        }
    });
}
/// The picture is finished: collect the times. Waits for the graphics card.
pub(super) unsafe fn collect() {
    if !ON.get() {
        return;
    }
    mark("end");
    WATCH.with_borrow_mut(|w| {
        let marks = std::mem::take(&mut w.marks);
        let mut times = vec![0u64; marks.len()];
        for (id, time) in w.queries.iter().zip(&mut times) {
            glGetQueryObjectui64v(*id, RESULT, time);
        }
        w.rows.iter_mut().for_each(|r| {
            r.card.push(0.);
            r.processor.push(0.);
        });
        let now = w.pictures as usize;
        for i in 1..marks.len() {
            let (a, b) = (&marks[i - 1], &marks[i]);
            let n = w.rows.iter().position(|r| r.name == a.0).unwrap_or_else(|| {
                w.rows.push(Row { name: a.0, card: vec![0.; now + 1], processor: vec![0.; now + 1], ..Row::default() });
                w.rows.len() - 1
            });
            let row = &mut w.rows[n];
            row.card[now] += times[i].saturating_sub(times[i - 1]) as f64 / 1e6;
            row.processor[now] += (b.1 - a.1).as_secs_f64() * 1e3;
            row.calls += b.2 - a.2;
            row.triangles += b.3 - a.3;
        }
        w.pictures += 1;
    });
}
/// Print the averages per picture.
pub(super) fn report(title: &str) {
    if !ON.get() {
        return;
    }
    WATCH.with_borrow(|w| {
        let n = w.pictures.max(1) as u64;
        // With `--best` the fastest tenth instead of the middle: what it costs while nobody
        // else uses the machine, even if somebody does now and then.
        let part = if std::env::args().any(|a| a == "--best") { 10 } else { 2 };
        let middle = |times: &[f64]| {
            let mut times = times.to_vec();
            times.sort_by(f64::total_cmp);
            times.get(times.len() / part).copied().unwrap_or(0.)
        };
        println!("{title:<16} {:>8} {:>10} {:>7} {:>10}", "card ms", "proc. ms", "calls", "triangles");
        let mut sum = (0., 0., 0, 0);
        for r in &w.rows {
            let (card, processor) = (middle(&r.card), middle(&r.processor));
            println!("  {:<15} {card:8.3} {processor:10.3} {:7} {:10}", r.name, r.calls / n, r.triangles / n);
            sum = (sum.0 + card, sum.1 + processor, sum.2 + r.calls / n, sum.3 + r.triangles / n);
        }
        println!("  {:<15} {:8.3} {:10.3} {:7} {:10}", "SUM", sum.0, sum.1, sum.2, sum.3);
    });
}
