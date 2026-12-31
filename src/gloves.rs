//! The hands of the player seen from outside: the ones with five fingers that the first person
//! has in front of the camera, in place of the old mittens of three.
//!
//! The body for the third person (suit.nac) was made before the arms (suit_arms.nac) and still
//! wears its first gloves. Both skeletons agree up to the wrist. So the hands of the arms are
//! cut off their mesh when the game starts, hung on the wrists of the body, and the old gloves
//! are folded into the wrist where nobody sees them. The fingers do what they do in the first
//! person at this moment: around the blade, open for a power, closed on a rung.
//!
//! Shadows are still thrown by the old hands, which are the same size.
use super::*;
use arms::{arm_bones, Arms, ArmPose, JOINTS, LEFT, RIGHT};

/// The triangles of the arms that are hand: all three corners hang mostly on the bones from
/// the wrist outwards.
pub(super) fn faces(vertices: &[Vertex], indices: &[u32]) -> Vec<u32> {
    let mut hand = [false; 256];
    for arm in [LEFT, RIGHT] {
        arm_bones::<JOINTS>(arm, 3).for_each(|b| hand[b] = true);
    }
    let of_hand = |i: &u32| {
        let v = &vertices[*i as usize];
        (0..4).filter(|&k| hand[v.joints[k] as usize]).map(|k| v.weights[k] as u32).sum::<u32>() > 140
    };
    indices.chunks_exact(3).filter(|f| f.iter().all(of_hand)).flatten().copied().collect()
}

/// A placement after the matrix of one bone.
fn after(palette: &[[f32; 4]], slot: usize, f: Frame) -> [[f32; 4]; 3] {
    let axes = f.turn.axes();
    std::array::from_fn(|r| {
        let m = palette[slot * 3 + r];
        let turn = |v: V| m[0] * v.0 + m[1] * v.1 + m[2] * v.2;
        [turn(axes[0]), turn(axes[1]), turn(axes[2]), turn(f.at) + m[3]]
    })
}

/// The matrices that put the hands of `arms`, with the fingers of `pose`, on the wrists of the
/// body whose bones are in `palette`. `bind` is the unposed skeleton of that body.
pub(super) fn wear(arms: &Arms, pose: &ArmPose, bind: &[Frame; BONES], palette: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let own = &arms.body.bind;
    let bones = arms.body.bones(arms.parents(), pose);
    let mut all = vec![[0.; 4]; JOINTS * 3];
    for arm in [LEFT, RIGHT] {
        let wrist = arm + 3;
        // From the posed arms to the unposed body: the wrist on the wrist, and a hand that is
        // turned like the unposed one of the arms looks like the unposed one of the body.
        let fit = Frame { turn: own[wrist].turn, at: bind[wrist].at }.then(bones[wrist].inverse());
        for bone in arm_bones::<JOINTS>(arm, 0) {
            let rows = after(palette, wrist, fit.then(bones[bone]).then(own[bone].inverse()));
            all[bone * 3..bone * 3 + 3].copy_from_slice(&rows);
        }
    }
    all
}

/// Fold the old gloves of the body into its wrists.
pub(super) fn fold(bind: &[Frame; BONES], palette: &mut [[f32; 4]]) {
    for arm in [LEFT, RIGHT] {
        let wrist = arm + 3;
        let at = bind[wrist].at;
        let p: [f32; 3] = std::array::from_fn(|r| {
            let m = palette[wrist * 3 + r];
            m[0] * at.0 + m[1] * at.1 + m[2] * at.2 + m[3]
        });
        for bone in arm_bones::<BONES>(arm, 3) {
            for r in 0..3 {
                palette[bone * 3 + r] = [0., 0., 0., p[r]];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_hands_of_the_first_person_sit_on_the_wrists_of_the_body() {
        let (hero, _) = super::super::tests::hero();
        let lib = super::super::tests::library();
        let arms = hero.arms.as_ref().unwrap();
        let bind = &hero.body.body.bind;
        let mut g = super::super::tests::street();
        let mut figure = Figure::default();
        super::super::tests::hold(&mut g, &[26, 225], 0.6, |_| {});
        hero.stand(&lib, &g, &mut figure);
        let rows = wear(arms, &arms.pose(&g, None).pose, bind, &figure.palette);
        let put = |m: &[[f32; 4]], slot: usize, p: V| {
            let row = |r: usize| m[slot * 3 + r][0] * p.0 + m[slot * 3 + r][1] * p.1 + m[slot * 3 + r][2] * p.2 + m[slot * 3 + r][3];
            V(row(0), row(1), row(2))
        };
        for arm in [LEFT, RIGHT] {
            let wrist = arm + 3;
            let (new, old) = (put(&rows, wrist, arms.body.bind[wrist].at), put(&figure.palette, wrist, bind[wrist].at));
            assert!((new - old).len() < 0.002, "the wrist of the new hand is {} m off", (new - old).len());
            // The fingers point where the old ones did: away from the elbow.
            let elbow = put(&figure.palette, arm + 2, bind[arm + 2].at);
            let knuckle = arms::fingers::<JOINTS>(arm)[2][0];
            let middle = put(&rows, knuckle, arms.body.bind[knuckle].at);
            assert!((middle - new).unit().dot((new - elbow).unit()) > 0.5, "the hand is on backwards");
            assert!((0.05..0.14).contains(&(middle - new).len()), "a hand of {} m", (middle - new).len());
        }
        // Enough of the mesh is hand, and not the sleeves.
        let file = assets::read("suit_arms.nac");
        let avatar = AvatarOf::<JOINTS>::read(&file).unwrap();
        let part = faces(&avatar.vertices, &avatar.indices).len() as f32 / avatar.indices.len() as f32;
        assert!((0.15..0.8).contains(&part), "{part} of the arms is hand");
        // The old gloves are gone into the wrists.
        let mut folded = figure.palette;
        fold(bind, &mut folded);
        let tip = arms::fingers::<BONES>(LEFT)[1][1];
        assert!((put(&folded, tip, bind[tip].at) - put(&folded, LEFT + 3, bind[LEFT + 3].at)).len() < 1e-4);
    }
}
