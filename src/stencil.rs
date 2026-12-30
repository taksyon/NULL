//! Painted letters: numbers on gates and tanks, names on doors, sprayed through cut-out sheets.
//!
//! The letters of the display are made of square dots. On a screen that is right, but on steel
//! it gives the game away at once. A stencil is cut from cardboard with straight cuts, corners
//! are taken off at an angle, and whatever is round needs a bridge, or its middle would fall out.
//! So a letter here is a few strokes, and a round one has two gaps.

/// Width of a stroke. A letter is 5 wide and 7 high, as those of the display are, and the
/// next one begins 6 further on.
const STROKE: f32 = 1.15;
/// The strokes of each letter. Two signs are one point: across from 0 to 8, then down from 0
/// to 9 and a, b, c. Every `/` begins a new stroke.
const SHEET: [(char, &str); 40] = [
    ('A', "0c 02 20 30/50 60 82 8c/07 87"),
    ('B', "00 0c/20 60 82 84 66 26/66 88 8a 6c 2c"),
    ('C', "82 60 20 02 0a 2c 6c 8a"),
    ('D', "00 0c/20 60 82 8a 6c 2c"),
    ('E', "80 00 0c 8c/06 66"),
    ('F', "80 00 0c/06 66"),
    ('G', "82 60 20 02 0a 2c 6c 8a 87 57"),
    ('H', "00 0c/80 8c/06 86"),
    ('I', "40 4c"),
    ('J', "80 8a 6c 2c 0a"),
    ('K', "00 0c/80 26 8c"),
    ('L', "00 0c 8c"),
    ('M', "0c 00/00 46/46 80/80 8c"),
    ('N', "0c 00/00 8c/8c 80"),
    ('O', "30 20 02 0a 2c 3c/50 60 82 8a 6c 5c"),
    ('P', "00 0c/20 60 82 85 67 27"),
    ('Q', "30 20 02 0a 2c 3c/50 60 82 8a 6c 5c/59 8c"),
    ('R', "00 0c/20 60 82 85 67 27/57 8c"),
    ('S', "82 60 20 02 04 26 66 88 8a 6c 2c 0a"),
    ('T', "00 80/42 4c"),
    ('U', "00 0a 2c 6c 8a 80"),
    ('V', "00 4c/80 4c"),
    ('W', "00 2c/2c 45/45 6c/6c 80"),
    ('X', "00 8c/80 0c"),
    ('Y', "00 46/80 46/46 4c"),
    ('Z', "00 80/80 0c/0c 8c"),
    ('0', "30 20 02 0a 2c 3c/50 60 82 8a 6c 5c"),
    ('1', "12 40/40 4c"),
    ('2', "02 20 60 82 84 0c/0c 8c"),
    ('3', "02 20 60 82 84 66 36/66 88 8a 6c 2c 0a"),
    ('4', "6c 60/60 08/08 88"),
    ('5', "80 00 05 65 87 8a 6c 2c 0a"),
    ('6', "82 60 20 02 0a 2c 6c 8a 88 66 26"),
    ('7', "00 80/80 3c"),
    ('8', "30 20 02 04 26 08 0a 2c 3c/50 60 82 84 66 88 8a 6c 5c/26 36/56 66"),
    ('9', "0a 2c 6c 8a 82 60 20 02 04 26 66"),
    ('.', "3c 5c"),
    ('-', "26 66"),
    ('/', "80 0c"),
    ('?', "02 20 60 82 84 46 47/3c 5c"),
];
/// Corners of one piece of a stroke, against the clock for whoever looks at them. To the
/// right, then down.
pub(super) type Piece = [(f32, f32); 4];

/// Everything a piece of text consists of, from its upper left corner.
pub(super) fn cut(text: &str) -> Vec<Piece> {
    let mut all = Vec::new();
    for (i, c) in text.chars().enumerate() {
        let Some((_, strokes)) = SHEET.iter().find(|(k, _)| *k == c) else { continue };
        for line in strokes.split('/') {
            let points: Vec<(f32, f32)> = line.split(' ').map(|p| point(i, p)).collect();
            stroke(&points, &mut all);
        }
    }
    all
}
fn point(i: usize, p: &str) -> (f32, f32) {
    let n = |c: Option<char>| c.and_then(|c| c.to_digit(16)).unwrap_or(0) as f32;
    let mut c = p.chars();
    let (x, y) = (n(c.next()), n(c.next()));
    let edge = STROKE * 0.5;
    (i as f32 * 6. + edge + x / 8. * (5. - STROKE), edge + y / 12. * (7. - STROKE))
}
/// A line of some width through these points. Where it bends a little, both pieces share the
/// cut. Around a sharp corner each of them runs on past it.
fn stroke(points: &[(f32, f32)], all: &mut Vec<Piece>) {
    let half = STROKE * 0.5;
    let way = |i: usize| {
        let (a, b) = (points[i], points[i + 1]);
        let (x, y) = (b.0 - a.0, b.1 - a.1);
        let long = (x * x + y * y).sqrt();
        (x / long, y / long)
    };
    let last = points.len() - 2;
    for i in 0..=last {
        let d = way(i);
        // Where the edge of this piece meets that of its neighbour, seen from their common point.
        let joint = |other: Option<usize>, forward: f32| -> ((f32, f32), (f32, f32)) {
            let side = (-d.1 * half, d.0 * half);
            let Some(k) = other else { return (side, (-side.0, -side.1)) };
            let e = way(k);
            let turn = d.0 * e.0 + d.1 * e.1;
            if turn > 0.3 {
                let m = half / (1. + turn);
                let share = (-(d.1 + e.1) * m, (d.0 + e.0) * m);
                return (share, (-share.0, -share.1));
            }
            let on = (d.0 * half * forward, d.1 * half * forward);
            ((side.0 + on.0, side.1 + on.1), (on.0 - side.0, on.1 - side.1))
        };
        let (a, b) = (points[i], points[i + 1]);
        let (a0, a1) = joint(i.checked_sub(1), -1.);
        let (b0, b1) = joint((i < last).then_some(i + 1), 1.);
        let at = |p: (f32, f32), q: (f32, f32)| (p.0 + q.0, p.1 + q.1);
        // The first side is on the right of the way when down is down, so it comes first.
        all.push([at(a, a0), at(b, b0), at(b, b1), at(a, a1)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn letters_stay_in_their_place_and_look_at_the_reader() {
        for (c, _) in SHEET {
            let pieces = cut(&format!("A{c}"));
            let own = &pieces[cut("A").len()..];
            assert!(!own.is_empty(), "{c}");
            for p in own {
                for (x, y) in p {
                    assert!((5.4..=11.6).contains(x) && (-0.6..=7.6).contains(y), "{c} reaches {x}, {y}");
                }
                // Twice the area. Down counts as down, so against the clock is negative.
                let area: f32 = (0..4).map(|i| p[i].0 * p[(i + 1) % 4].1 - p[(i + 1) % 4].0 * p[i].1).sum();
                assert!(area < -0.5, "{c} has a piece that is inside out or nothing: {area}");
            }
        }
    }
    #[test]
    fn whatever_can_be_painted_has_a_stencil() {
        for c in ('A'..='Z').chain('0'..='9').chain(['.', '-']) {
            assert!(SHEET.iter().any(|(k, _)| *k == c), "{c}");
        }
    }
}
