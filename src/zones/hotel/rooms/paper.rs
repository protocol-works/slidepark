//! The wallpaper by the pot. Its pattern is little palms; towards the pot they stand off the wall,
//! one by one and further and further, until they are palms.

use relic::prelude::*;

use super::super::fall::smooth;
use super::super::kit::{Kind, Set, Skin, When, hash};
use super::super::palm::crown;
use super::super::plan::WIDE;

/// The paper's repeat in metres, and in it: the first column of palms, from one column to the next,
/// from one palm to the one below it, and where the crowns of the even and odd columns are.
const REPEAT: f32 = 1.5;
const FIRST: f32 = 0.236;
const ACROSS: f32 = 0.25;
const DOWN: f32 = 0.2936;
const CROWNS: [f32; 2] = [0.101, 0.246];
/// How long a printed trunk is.
const TRUNK: f32 = 0.16;

/// Lets them grow out of the wall on the left.
pub(super) fn build(set: &mut Set) {
    let mut place = set.at(Mat4::IDENTITY, Kind::Prop, When::Both);
    let first = ((-4.2 - FIRST) / ACROSS).ceil() as i32;
    for column in first..first + 22 {
        let z = FIRST + column as f32 * ACROSS;
        // From nothing at the front of the house to a palm of its own beside the pot.
        let out = smooth((z + 4.0) / 4.8);
        let from = CROWNS[column.rem_euclid((REPEAT / ACROSS) as i32) as usize % 2];
        for row in 6..14_i32 {
            let y = row as f32 * DOWN - from;
            let id = (column * 31 + row * 7).unsigned_abs();
            let share = 0.1 + 0.42 * out * (1.0 - 0.45 * out);
            if !(1.45..3.85).contains(&y) || hash(id, 3) > share {
                continue;
            }
            let own = (out + 0.25 * (hash(id, 4) - 0.5)).clamp(0.03, 1.0);
            let long = TRUNK + 0.62 * own * own;
            let sway = 0.5 * (hash(id, 5) - 0.5) * own;
            let way = Vec3::new(0.08 + 0.75 * own, 1.0 - 0.25 * own, sway).normalize();
            let foot = Vec3::new(-WIDE + 0.016, y - TRUNK, z);
            // It leaves the wall and then turns up to the light.
            let top = foot + way * long;
            let bend = foot + Vec3::new(way.x * 0.7, way.y * 0.42, way.z * 0.5) * long;
            place.of(Skin::Bark, |p| {
                p.bent(&[foot, bend, top], 0.009 + 0.018 * own, 7);
            });
            let turn = Quat::from_rotation_arc(Vec3::Y, (top - bend).normalize_or(Vec3::Y));
            let mut head = place.moved(Mat4::from_rotation_translation(turn, top));
            let (count, wide) = (7 + (4.0 * own) as u32, 0.12 + 0.46 * own);
            head.of(Skin::Frond, |p| {
                crown(p, Vec3::ZERO, count, wide, id, Vec3::ZERO);
            });
        }
    }
}
