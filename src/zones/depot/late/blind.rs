//! Where the car says it is going. The blinds over its end windows have always said OBSERVATORY; when it lets go of its
//! rails, another is let down over that. The same word is on a box under the head of the window at either end, with a
//! lamp in it, as in the car of the ride.

use relic::prelude::*;

use super::super::{TRACKS, TRAM_Z, tram};
use super::queue::DOORS;
use super::state::ease;
use super::{Kit, sheet};
use crate::interact::kit::Parts;
use crate::zone::Collider;
use crate::interact::spec::Pose3;

/// The outer blind, and the word on the box: half as wide and as high, where its middle is, and how bright it is.
const OUTER: (Vec2, f32, f32) = (Vec2::new(0.5, 0.11), 2.98, 2.4);
const INNER: (Vec2, f32, f32) = (Vec2::new(0.317, 0.094), tram::CANT - 0.13, 1.5);
/// Where the box is along the car from its middle, and half as thick as it is.
const END: f32 = tram::HALF_LEN - 0.09;
const DEEP: f32 = 0.045;
/// How far from the middle of the car whoever stands on a platform is kept: before the controller and the brake there.
/// Further on the board would be right before their eyes, and one letter of it half of all they see.
const STAND: f32 = 4.68;
/// Seconds after the car let go when it is let down, and how long that takes.
const ROLLS: (f32, f32) = (0.3, 1.5);

/// The stands of the driver at both ends of the car, as one walks into them: a wall across the platform whose corners
/// by the doorways are cut off, so that whoever gets in close to one is led past it. And the gates on the far side.
pub fn stands() -> Vec<Collider> {
    let high = tram::CANT - tram::FLOOR;
    let middle = Vec3::new(TRACKS[1], tram::FLOOR + high * 0.5, TRAM_Z);
    let wide = tram::HALF_WID - CUT;
    (DOORS.into_iter())
        .flat_map(|door| {
            let end = (door - TRAM_Z).signum();
            let wall = Collider::cuboid(middle + Vec3::Z * end * (STAND + 0.2), Vec3::new(wide * 2.0, high, 0.4));
            let corner = |side: f32| Collider::Box {
                center: middle + Vec3::new(side * wide, 0.0, end * (STAND + CUT)),
                half_extents: Vec3::new(CUT * 0.5_f32.sqrt(), high * 0.5, CUT * 0.5_f32.sqrt()),
                rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_4),
            };
            // The gate of the doorway on the other side is always shut: one would step out over nothing.
            let gate = Vec3::new(tram::HALF_WID, 0.0, door - TRAM_Z);
            let far = Collider::cuboid(middle + gate, Vec3::new(0.12, high, 1.0));
            [wall, corner(-1.0), corner(1.0), far]
        })
        .collect()
}
/// How much of those corners is cut off, in metres.
const CUT: f32 = 0.35;

pub struct Blinds {
    /// The boxes, which go up with the car.
    pub cases: NodeId,
    words: [(NodeId, f32, f32); 2],
}

impl Blinds {
    pub fn new(scene: &mut Scene, kit: &Kit) -> Self {
        let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
        let mut case = Parts::new();
        for end in [-1.0_f32, 1.0] {
            let size = Vec3::new(INNER.0.x * 2.0 + 0.024, INNER.0.y * 2.0 + 0.020, DEEP * 2.0);
            case.block(size, 0.006, Vec3::new(TRACKS[1], INNER.1, TRAM_Z + end * END), Quat::IDENTITY);
        }
        let cases = case.spawn(scene, kit.stuff.paint(0x1d1a17), "late-blind-cases", still);
        let out = tram::HALF_LEN + 0.028 + 0.010;
        let words = [(OUTER, vec![(-out, -1.0), (out, 1.0)]), (
            INNER,
            [-1.0_f32, 1.0].into_iter().flat_map(|end| [-1.0_f32, 1.0].map(|side| (end * END + side * (DEEP + 0.002), side))).collect(),
        )]
        .map(|((half, y, bright), faces)| {
            let mut word = Parts::new();
            for (z, side) in faces {
                // It hangs from its upper edge, by which it is let down.
                let middle = Vec3::new(TRACKS[1], -half.y, TRAM_Z + z);
                word.card(middle, Vec3::X * side * half.x * 2.0, Vec3::Y * half.y * 2.0, [0.0, 0.0, 1.0, 1.0]);
            }
            let sheet = StandardMaterial { emissive_map: kit.sheet.albedo_map, ..kit.sheet };
            let look = sheet.with_emissive(bright).with_roughness(0.4);
            let top = y + half.y;
            (word.spawn(scene, look, "late-blind", Pose3::new(Vec3::Y * top, Quat::IDENTITY)), top, bright)
        });
        let blinds = Self { cases, words };
        blinds.draw(scene, 0.0, 0.0);
        blinds
    }

    pub fn words(&self) -> [NodeId; 2] {
        self.words.map(|(node, ..)| node)
    }

    /// Draws them `t` seconds after the car let go, which hangs `lift` high.
    pub fn draw(&self, scene: &mut Scene, t: f32, lift: f32) {
        let down = ease((t - ROLLS.0) / ROLLS.1);
        let [left, top, right, bottom] = sheet::SKY;
        for (node, high, _) in self.words {
            scene.set_visible(node, down > 0.0);
            if let Some(place) = scene.transform_mut(node) {
                place.position = Vec3::Y * (high + lift);
                place.scale = Vec3::new(1.0, down.max(1e-3), 1.0);
            }
            if let Some(look) = scene.material_mut(node) {
                // Its lower edge comes first.
                look.uv_scale = [right - left, (bottom - top) * down];
                look.uv_offset = [left, top + (bottom - top) * (1.0 - down)];
            }
        }
    }
}
