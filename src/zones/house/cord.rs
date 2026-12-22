//! The steps on the right of the stage lead behind the end of the slide, from where nobody sees the
//! house. In 1936 a cord of plush hangs across them between two brass posts.

use relic::prelude::*;

use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// Where the posts stand, and how high the cord hangs on them and how far down in the middle.
const POSTS: [Vec3; 2] = [Vec3::new(3.46, 0.0, -5.12), Vec3::new(4.7, 0.0, -5.12)];
const HIGH: f32 = 0.93;
const SAGS: f32 = 0.24;
/// The steps, and round them on three sides what keeps everybody out: no higher than the cord, since
/// one sees and reaches over it.
const CLOSED: (Vec3, Vec3) = (Vec3::new(3.4, 0.0, -6.2), Vec3::new(4.98, 1.05, -5.05));
pub const SIDES: usize = 3;
/// The middle of the cord.
pub const CORD: Vec3 = Vec3::new(4.08, HIGH - 0.15, -5.12);

/// Whether somebody at `feet` is on the steps or up there behind the slide.
pub fn is_behind(feet: Option<Vec3>) -> bool {
    feet.is_some_and(|feet| {
        let (low, high) = CLOSED;
        let steps = feet.x > low.x - 0.2 && feet.x < high.x + 0.2 && feet.z < high.z + 0.2;
        steps || (feet.y > 0.8 && feet.x > low.x - 0.2 && feet.z < low.z)
    })
}

/// Whether something at `at` lies there, where no hand gets to it.
pub fn keeps(at: Vec3) -> bool {
    let (low, high) = CLOSED;
    // And next to them, behind the popcorn.
    let steps = at.x > low.x && at.z < high.z - 0.1;
    if at.z > low.z {
        steps
    } else {
        at.y > 0.9 && at.x > low.x
    }
}

/// The three sides.
pub fn sides() -> [(Vec3, Vec3); SIDES] {
    const THICK: f32 = 0.12;
    let (low, high) = CLOSED;
    [
        (low.with_z(high.z - THICK), high),
        (low, high.with_x(low.x + THICK)),
        (low.with_x(high.x - THICK), high),
    ]
}

/// Builds it of `brass` and `plush`. Returns its nodes.
pub fn build(scene: &mut Scene, brass: StandardMaterial, plush: StandardMaterial) -> [NodeId; 2] {
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mut posts = Parts::new();
    for post in POSTS {
        posts.turned(
            &[
                (0.001, 0.0),
                (0.155, 0.0),
                (0.155, 0.018),
                (0.13, 0.032),
                (0.05, 0.05),
                (0.028, 0.075),
                (0.021, 0.11),
                (0.021, 0.86),
                (0.036, 0.875),
                (0.036, 0.9),
                (0.022, 0.915),
                (0.022, 0.945),
                (0.045, 0.965),
                (0.052, 0.995),
                (0.045, 1.027),
                (0.022, 1.046),
                (0.001, 1.05),
            ],
            28,
            post,
            Quat::IDENTITY,
        );
        // The ring the cord is hooked into.
        posts.ring(post + Vec3::Y * HIGH, Vec3::Z, 0.036, 0.006);
    }
    let posts = posts.spawn(scene, brass, "cord-posts", origin);
    let [from, to] = POSTS.map(|post| post + Vec3::Y * HIGH);
    let way = (to - from).normalize_or(Vec3::X);
    let (from, to) = (from + way * 0.05, to - way * 0.05);
    let line: Vec<Vec3> = (0..=28_u8)
        .map(|k| {
            let k = f32::from(k) / 28.0;
            from.lerp(to, k) - Vec3::Y * (SAGS * 4.0 * k * (1.0 - k))
        })
        .collect();
    let mut cord = Parts::new();
    cord.bent(&line, 0.021, 14);
    let cord = cord.spawn(scene, plush, "cord", origin);
    [posts, cord]
}
