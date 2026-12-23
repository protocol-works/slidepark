//! The player, as somebody else would see them from behind: a yellow raincoat with its hood up. One
//! stands in the tiny loft on the table, and one at the far end of the set, as tall as a house.
//! They stand as the player stands, look where the player looks, and hold what the player holds.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::board::put;
use super::loose::COUNT;
use super::paints::Paints;
use super::scale::{LOFT_BACK, LOFT_FRONT, LOFT_X, TIMES, grown, outside};
use super::small::{Small, Swatch, paint_at, woven};
use super::state::Stage;
use crate::interact::film::Facts;
use crate::interact::kit::Parts;
use crate::zones::guests::{Act, Bearing, Manner};

const LEVEL: Quat = Quat::IDENTITY;
/// Between shoulder and elbow, and between elbow and palm, as the guests have it.
const ARM: (f32, f32) = (0.29, 0.31);

/// How the player stands before anybody has seen them.
pub fn manner() -> Manner {
    Manner::new(Vec3::ZERO, 0.0, Bearing::Standing)
}

/// Moves `me` as the player moves, who looks along `yaw`; `speed` is how fast they walk.
pub fn follow(me: &mut Manner, dt: f32, facts: &Facts<'_>, feet: Vec3, yaw: f32, speed: f32) {
    let ahead = Quat::from_rotation_y(yaw);
    me.stand_at(feet, yaw);
    me.watch(Some(facts.eye + facts.look * 6.0));
    // Whoever looks down at something bends over it, and whoever hurries leans into it.
    me.bow((-facts.look.y).max(0.0) * 0.42 + 0.05 * speed.min(3.0));
    let held = (0..COUNT).find(|index| facts.holds(*index));
    let hands = match held.and_then(|index| facts.items.get(index)) {
        Some(item) => item.pose.position,
        // They hang, and swing a little at every step.
        None => {
            let swing = 0.05 * speed.min(2.0) * (feet.x * 4.0 + feet.z * 4.0).sin();
            feet + ahead * Vec3::new(0.0, 0.80, -0.06 + swing)
        }
    };
    me.act(Act::Raise(hands));
    me.step(dt);
}

/// The nodes of one of them.
#[derive(Clone, Copy, Debug)]
pub struct Myself {
    /// What the one outside hangs in, within the group that shows the year: it is hidden there where
    /// it would hang through the loft.
    clear: Option<NodeId>,
    body: NodeId,
    hood: NodeId,
    /// The right arm and the left one, each from the shoulder and from the elbow down.
    arms: [[NodeId; 2]; 2],
}

/// The tiny one and the giant one; the groups they hang in come with them.
pub fn both(scene: &mut Scene, paints: &Paints) -> [(NodeId, Myself); 2] {
    let shared = |parts: Parts| Geometry::custom(parts.mesh());
    let (body, hood, upper) = (shared(body()), shared(hood()), shared(upper(Swatch::Oil)));
    let fore = [1.0, -1.0].map(|side| shared(sleeved(side)));
    [1.0 / TIMES, TIMES].map(|size| {
        let root = scene.add_group("self-size", grown(size));
        let coat = paints.painted(size).with_double_sided(true);
        let clear = (size > 1.0).then(|| scene.add_group_to(root, CLEAR, Transform::IDENTITY));
        let group = clear.unwrap_or(root);
        let mut hang = |mesh: &Geometry| put(scene, group, mesh, coat, "self");
        let me = Myself {
            clear,
            body: hang(&body),
            hood: hang(&hood),
            arms: [0, 1].map(|side| [hang(&upper), hang(&fore[side])]),
        };
        (root, me)
    })
}

impl Myself {
    /// Draws them as `stage` has the player.
    pub fn draw(&self, scene: &mut Scene, stage: &Stage) {
        if stage.player.is_none() {
            return;
        }
        if let Some(group) = self.clear {
            let clear = stage.player.is_some_and(|(feet, _)| stands_clear(feet));
            scene.set_visible(group, clear);
        }
        let posture = stage.me.posture();
        let left = stage.me.left();
        let places = [
            (self.body, posture.body),
            (self.hood, posture.hat),
            (self.arms[0][0], posture.upper),
            (self.arms[0][1], posture.fore),
            (self.arms[1][0], left.upper),
            (self.arms[1][1], left.fore),
        ];
        for (node, (at, turn)) in places {
            if let Some(node) = scene.transform_mut(node) {
                (node.position, node.rotation) = (at, turn);
            }
        }
    }
}

/// The name of the group the giant one hangs in.
pub(super) const CLEAR: &str = "self-clear";

/// How far round itself the giant one reaches with its arms, in metres of the set.
const REACH: f32 = 13.0;

/// Whether the giant one, whose small self stands at `feet`, is clear of the loft: from close to the
/// table its coat would hang through the room.
pub(super) fn stands_clear(feet: Vec3) -> bool {
    let far = outside(feet);
    let nearest = far.clamp(
        Vec3::new(-LOFT_X, far.y, LOFT_FRONT),
        Vec3::new(LOFT_X, far.y, LOFT_BACK),
    );
    nearest.distance(far) > REACH
}

/// A skin through `rings`, each with its middle, its half axes and how high it is; `folds` stands
/// out or in by a share of that. It is closed at the front, where nobody sees it.
pub(super) fn skin(rings: &[[f32; 4]], round: u16, folds: impl Fn(f32, f32) -> f32) -> MeshData {
    let last = rings.len() as u16 - 1;
    woven(round, last, |i, j| {
        let [y, rx, rz, z] = rings[usize::from(j)];
        let a = -PI * 0.5 - f32::from(i) / f32::from(round) * TAU;
        let r = 1.0 + folds(a, y);
        let at = Vec3::new(a.cos() * rx * r, y, z + a.sin() * rz * r);
        (at, [a * 0.2, y])
    })
}

/// Everything in one mesh, by its colour.
pub(super) fn coloured<const N: usize>(parts: [(Small, Swatch); N]) -> Parts {
    let mut all = Parts::new();
    for (part, swatch) in parts {
        all.add(&paint_at(part.mesh(), swatch, 0.35), Mat4::IDENTITY);
    }
    all
}

/// The coat with its yoke and its belt, and the boots. The origin is on the floor.
fn body() -> Parts {
    let mut oil = Small::new();
    // Broad in the shoulders, drawn in by the belt, and wide at the hem, where it falls in folds.
    let coat = [
        [0.470, 0.286, 0.226, 0.0],
        [0.462, 0.300, 0.240, 0.0],
        [0.500, 0.298, 0.238, 0.0],
        [0.620, 0.282, 0.222, 0.0],
        [0.760, 0.262, 0.204, 0.0],
        [0.900, 0.240, 0.186, 0.0],
        [1.010, 0.222, 0.170, 0.0],
        [1.050, 0.212, 0.162, 0.0],
        [1.110, 0.212, 0.162, 0.0],
        [1.150, 0.224, 0.166, 0.0],
        [1.250, 0.236, 0.166, 0.0],
        [1.340, 0.240, 0.158, 0.0],
        [1.400, 0.226, 0.142, 0.0],
        [1.445, 0.186, 0.124, 0.0],
        [1.480, 0.130, 0.106, 0.0],
        [1.520, 0.092, 0.094, 0.0],
    ];
    let folds = |a: f32, y: f32| {
        let loose = ((1.04 - y) / 0.5).clamp(0.0, 1.0);
        let puckers = 1.0 - ((y - 1.08).abs() / 0.10).min(1.0);
        0.055 * loose * ((a * 8.0 + 0.6).sin() + 0.4 * (a * 13.0).sin())
            + 0.020 * puckers * (a * 26.0).sin()
    };
    oil.add(&skin(&coat, 56, folds), Mat4::IDENTITY);
    // The yoke lies over the shoulders, with an edge that stands off.
    let yoke = [
        [1.255, 0.240, 0.171, 0.0],
        [1.250, 0.256, 0.186, 0.0],
        [1.290, 0.255, 0.182, 0.0],
        [1.350, 0.252, 0.171, 0.0],
        [1.405, 0.236, 0.154, 0.0],
        [1.450, 0.196, 0.135, 0.0],
        [1.490, 0.138, 0.114, 0.0],
    ];
    let hangs = |a: f32, y: f32| 0.018 * ((1.36 - y) / 0.11).clamp(0.0, 1.0) * (a * 7.0).sin();
    oil.add(&skin(&yoke, 48, hangs), Mat4::IDENTITY);
    let belt = [
        [1.052, 0.214, 0.164, 0.0],
        [1.053, 0.226, 0.176, 0.0],
        [1.107, 0.226, 0.176, 0.0],
        [1.108, 0.214, 0.164, 0.0],
    ];
    oil.add(&skin(&belt, 36, |_, _| 0.0), Mat4::IDENTITY);
    let mut dark = Small::new();
    // Two buttons on the belt, the slit up the back, and the seam over it.
    for x in [-0.055, 0.055] {
        let at = Vec3::new(x, 1.080, 0.170);
        dark.rod(at, at + Vec3::Z * 0.008, 0.013, 10);
    }
    dark.sheet(1, 6, |u, v| {
        let y = 0.47 + 0.36 * v;
        let wide = 0.016 * (1.0 - v) + 0.003;
        let z = 0.246 - 0.052 * v;
        (Vec3::new((u - 0.5) * wide, y, z + 0.010), [u, v])
    });
    for side in [-1.0, 1.0] {
        dark.cone(
            Vec3::new(side * 0.105, 0.05, 0.0),
            Vec3::new(side * 0.105, 0.38, 0.0),
            0.066,
            0.084,
            16,
        );
        dark.cone(
            Vec3::new(side * 0.105, 0.38, 0.0),
            Vec3::new(side * 0.095, 0.60, 0.0),
            0.070,
            0.085,
            12,
        );
        dark.egg(
            Vec3::new(0.058, 0.052, 0.13),
            Vec3::new(side * 0.110, 0.050, -0.055),
            LEVEL,
        );
        dark.block(
            Vec3::new(0.105, 0.024, 0.25),
            0.010,
            Vec3::new(side * 0.110, 0.012, -0.045),
            LEVEL,
        );
    }
    let [canvas, leather, brass, blanket] = rucksack();
    coloured([
        (oil, Swatch::Oil),
        (dark, Swatch::Dark),
        (canvas, Swatch::Navy),
        (leather, Swatch::Bark),
        (brass, Swatch::Gold),
        (blanket, Swatch::Red),
    ])
}

/// What they have on their back, since that is the side one sees: a canvas rucksack with leather
/// straps, brass buckles, and a rolled blanket across the top of it.
fn rucksack() -> [Small; 4] {
    let [mut canvas, mut leather, mut brass, mut blanket] = std::array::from_fn(|_| Small::new());
    let back = 0.262;
    canvas.block(
        Vec3::new(0.300, 0.340, 0.150),
        0.045,
        Vec3::new(0.0, 1.170, back),
        LEVEL,
    );
    // Its flap, the pocket on it, and one at either side.
    canvas.block(
        Vec3::new(0.316, 0.170, 0.172),
        0.040,
        Vec3::new(0.0, 1.275, back + 0.004),
        LEVEL,
    );
    canvas.block(
        Vec3::new(0.190, 0.130, 0.060),
        0.022,
        Vec3::new(0.0, 1.090, back + 0.082),
        LEVEL,
    );
    for side in [-1.0, 1.0] {
        canvas.block(
            Vec3::new(0.060, 0.170, 0.110),
            0.022,
            Vec3::new(side * 0.168, 1.110, back),
            LEVEL,
        );
        // The straps that close the flap, each with its buckle.
        let x = side * 0.082;
        let strap = [
            Vec3::new(x, 1.362, back - 0.020),
            Vec3::new(x, 1.362, back + 0.080),
            Vec3::new(x, 1.300, back + 0.094),
            Vec3::new(x, 1.190, back + 0.094),
        ];
        for pair in strap.windows(2) {
            let way = pair[1] - pair[0];
            leather.block(
                Vec3::new(0.026, way.length() + 0.008, 0.008),
                0.002,
                (pair[0] + pair[1]) * 0.5,
                Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y)),
            );
        }
        brass.block(
            Vec3::new(0.036, 0.028, 0.008),
            0.003,
            Vec3::new(x, 1.212, back + 0.099),
            LEVEL,
        );
        // Over the shoulder, and under the arm.
        leather.through(
            &[
                Vec3::new(side * 0.095, 1.380, back - 0.060),
                Vec3::new(side * 0.112, 1.462, 0.090),
                Vec3::new(side * 0.118, 1.478, -0.020),
                Vec3::new(side * 0.122, 1.390, -0.160),
                Vec3::new(side * 0.130, 1.240, -0.178),
                Vec3::new(side * 0.200, 1.120, -0.080),
                Vec3::new(side * 0.215, 1.060, 0.120),
                Vec3::new(side * 0.130, 1.030, back - 0.060),
            ],
            0.013,
            8,
        );
    }
    let roll = Vec3::new(0.0, 1.412, back + 0.010);
    blanket.rod(roll - Vec3::X * 0.205, roll + Vec3::X * 0.205, 0.056, 18);
    for x in [-0.082, 0.082] {
        leather.ring(roll + Vec3::X * x, Vec3::X, 0.057, 0.006);
    }
    [canvas, leather, brass, blanket]
}

/// The hood, about where the brim of a hat would be: it is up, there is a seam from the brow to
/// the nape, and nothing is to be seen in it.
fn hood() -> Parts {
    let mut oil = Small::new();
    // Rings from the brow back to the crown.
    let rings: [[f32; 5]; 9] = [
        // How far back, half as wide, half as high, where its middle is, and how it leans forward.
        [-0.120, 0.104, 0.130, -0.030, 0.045],
        [-0.126, 0.117, 0.143, -0.028, 0.045],
        [-0.090, 0.124, 0.150, -0.024, 0.035],
        [-0.030, 0.131, 0.158, -0.020, 0.018],
        [0.040, 0.131, 0.158, -0.020, 0.0],
        [0.095, 0.115, 0.143, -0.020, 0.0],
        [0.138, 0.086, 0.108, -0.012, 0.0],
        [0.162, 0.048, 0.062, -0.002, 0.0],
        [0.172, 0.004, 0.006, 0.006, 0.0],
    ];
    let shell = woven(36, 8, |i, j| {
        let [back, rx, ry, y, lean] = rings[usize::from(j)];
        let a = f32::from(i) / 36.0 * TAU - PI * 0.5;
        let (x, up) = (a.cos() * rx, a.sin() * ry);
        // A little crumpled, like anything that was in a rucksack.
        let crease = 1.0 + 0.012 * (a * 6.0 + back * 40.0).sin();
        let at = Vec3::new(
            x * crease,
            y + up * crease,
            back + 0.03 - lean * a.sin().max(0.0),
        );
        (at, [a * 0.1, back])
    });
    oil.add(&shell, Mat4::IDENTITY);
    // The seam, that stands up.
    let seam: Vec<Vec3> = (0..=14)
        .map(|k| {
            let a = 0.35 + k as f32 / 14.0 * 2.35;
            Vec3::new(0.0, -0.020 + 0.161 * a.sin(), 0.050 - 0.146 * a.cos())
        })
        .collect();
    // Where it is gathered round the neck, and lies on the shoulders.
    let neck = [
        [-0.262, 0.226, 0.150, 0.015],
        [-0.254, 0.234, 0.158, 0.015],
        [-0.215, 0.196, 0.146, 0.02],
        [-0.170, 0.150, 0.132, 0.03],
        [-0.125, 0.124, 0.122, 0.03],
        [-0.075, 0.116, 0.118, 0.03],
    ];
    let gathers = |a: f32, y: f32| 0.045 * ((-0.09 - y) / 0.1).clamp(0.0, 1.0) * (a * 11.0).sin();
    oil.add(&skin(&neck, 40, gathers), Mat4::IDENTITY);
    let mut dark = Small::new();
    dark.through(&seam, 0.0062, 6);
    dark.egg(
        Vec3::new(0.108, 0.132, 0.060),
        Vec3::new(0.0, -0.028, -0.040),
        LEVEL,
    );
    coloured([(oil, Swatch::Oil), (dark, Swatch::Dark)])
}

/// A sleeve from the shoulder down along `-Y` to the elbow.
pub(super) fn upper(coat: Swatch) -> Parts {
    let mut oil = Small::new();
    let rings = [
        [0.062, 0.004, 0.004, 0.0],
        [0.056, 0.036, 0.036, 0.0],
        [0.030, 0.066, 0.068, 0.0],
        [-0.020, 0.080, 0.082, 0.0],
        [-0.100, 0.078, 0.080, 0.0],
        [-0.200, 0.071, 0.072, 0.0],
        [-ARM.0, 0.066, 0.067, 0.0],
        [-ARM.0 - 0.04, 0.046, 0.046, 0.0],
        [-ARM.0 - 0.056, 0.004, 0.004, 0.0],
    ];
    sleeve(&mut oil, &rings);
    coloured([(oil, coat)])
}

/// The same from the elbow to the cuff, with the hand on `side`, whose palm faces `+Z`.
pub(super) fn fore(side: f32, coat: Swatch, hand: Swatch) -> Parts {
    let (mut oil, mut skin) = (Small::new(), Small::new());
    let rings = [
        [0.050, 0.004, 0.004, 0.0],
        [0.038, 0.044, 0.044, 0.0],
        [0.0, 0.065, 0.066, 0.0],
        [-0.090, 0.066, 0.066, 0.0],
        [-0.190, 0.068, 0.066, 0.0],
        [-0.200, 0.075, 0.073, 0.0],
        [-0.236, 0.077, 0.075, 0.0],
        [-0.240, 0.060, 0.058, 0.0],
        [-0.215, 0.030, 0.030, 0.0],
    ];
    sleeve(&mut oil, &rings);
    let wrist = Vec3::NEG_Y * 0.21;
    skin.cone(wrist, wrist - Vec3::Y * 0.055, 0.029, 0.031, 12);
    skin.block(
        Vec3::new(0.082, 0.090, 0.032),
        0.014,
        Vec3::new(0.0, -ARM.1 + 0.004, 0.0),
        LEVEL,
    );
    for k in 0..4 {
        let x = (k as f32 - 1.5) * 0.0205;
        let long = [0.066, 0.078, 0.074, 0.058][k];
        let knuckle = Vec3::new(x, -ARM.1 - 0.038, 0.0);
        let mid = knuckle + Vec3::new(x * 0.10, -long * 0.55, 0.012);
        let tip = mid + Vec3::new(0.0, -long * 0.36, 0.026);
        skin.through(&[knuckle, mid, tip], 0.0105, 8);
        skin.egg(Vec3::splat(0.0105), tip, LEVEL);
    }
    let thumb = Vec3::new(-side * 0.036, -ARM.1 + 0.020, 0.010);
    let tip = thumb + Vec3::new(-side * 0.036, -0.052, 0.022);
    skin.through(&[thumb, thumb.lerp(tip, 0.55), tip], 0.0125, 8);
    skin.egg(Vec3::splat(0.0125), tip, LEVEL);
    coloured([(oil, coat), (skin, hand)])
}

/// The arm of the raincoat on `side`.
fn sleeved(side: f32) -> Parts {
    fore(side, Swatch::Oil, Swatch::Skin)
}

/// A sleeve through `rings`, from above, with creases round it.
fn sleeve(oil: &mut Small, rings: &[[f32; 4]]) {
    let mut rings = rings.to_vec();
    rings.reverse();
    let creases = |a: f32, y: f32| 0.045 * (y * 62.0 + 1.4 * (a + 0.4).sin()).sin();
    oil.add(&skin(&rings, 20, creases), Mat4::IDENTITY);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_coat_is_seen_from_outside_and_costs_little() {
        let all = [
            body(),
            hood(),
            upper(Swatch::Oil),
            sleeved(1.0),
            sleeved(-1.0),
        ]
        .map(Parts::mesh);
        let count: usize = all.iter().map(|m| m.indices.len() / 3).sum();
        assert!(count < 9_000, "{count} triangles");
        for mesh in all {
            for t in mesh.indices.chunks(3) {
                let p = |k: usize| Vec3::from(mesh.vertices[usize::from(t[k])].pos);
                let face = (p(1) - p(0)).cross(p(2) - p(0));
                let normal = Vec3::from(mesh.vertices[usize::from(t[0])].normal);
                assert!(face.length() < 1e-6 || face.normalize().dot(normal) > -0.6);
            }
        }
    }

    #[test]
    fn hands_hang_when_there_is_nothing_in_them() {
        let mut me = manner();
        me.act(Act::Raise(Vec3::new(0.0, 0.80, -0.06)));
        for _ in 0..120 {
            me.step(1.0 / 60.0);
        }
        let (right, left) = (me.posture().palm, me.left().palm);
        assert!(right.y < 0.86 && left.y < 0.86 && right.x > 0.15 && left.x < -0.15);
    }
}
