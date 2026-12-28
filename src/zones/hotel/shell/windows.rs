//! The three arched windows over the gallery.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::kit::{Kind, Set, Skin, When};
use super::super::plan::SOUTH;
use super::super::slab::Slab;
/// The three windows in the wall behind the gallery: the middle of each, and half its size.
pub fn windows() -> [(Vec3, Vec2); 3] {
    [-4.3_f32, 0.0, 4.3].map(|x| (Vec3::new(x, 8.3, SOUTH - 0.03), Vec2::new(0.85, 1.6)))
}

/// Their frames and panes, with an arch over each.
pub(super) fn glaze(set: &mut Set) {
    for (at, half) in windows() {
        let world = Mat4::from_rotation_translation(Quat::from_rotation_y(PI), at);
        let mut place = set.at(world, Kind::Prop, When::Both);
        // The line of an arched opening, from the foot on the one side round to the other.
        let r = half.x + 0.07;
        let foot = Vec3::new(-r, -half.y - 0.07, 0.0);
        let mut line = vec![foot];
        line.extend((0..=16_u8).map(|k| {
            let a = PI * (1.0 - f32::from(k) / 16.0);
            Vec3::new(a.cos() * r, half.y + a.sin() * r, 0.0)
        }));
        line.push(foot * Vec3::new(-1.0, 1.0, 1.0));
        place.of(Skin::Marble, |parts| {
            for pair in line.windows(2) {
                let way = pair[1] - pair[0];
                let turn = Quat::from_rotation_z(way.y.atan2(way.x));
                let size = Vec3::new(way.length() + 0.02, 0.15, 0.12);
                parts.slab(size, 0.02, pair[0].lerp(pair[1], 0.5), turn);
            }
            let sill = Vec3::new(half.x * 2.0 + 0.5, 0.1, 0.24);
            parts.slab(sill, 0.02, Vec3::NEG_Y * (half.y + 0.1), Quat::IDENTITY);
        });
        place.of(Skin::Iron, |parts| {
            for k in -2..=2_i8 {
                let x = f32::from(k) / 3.0 * half.x;
                let top = half.y + (half.x * half.x - x * x).sqrt();
                parts.cuboid(
                    Vec3::new(0.03, top + half.y, 0.03),
                    Vec3::new(x, (top - half.y) * 0.5, 0.02),
                    Quat::IDENTITY,
                );
            }
            for k in 1..=6_u8 {
                let y = -half.y + f32::from(k) * half.y / 3.0;
                parts.cuboid(
                    Vec3::new(half.x * 2.0, 0.03, 0.03),
                    Vec3::new(0.0, y, 0.02),
                    Quat::IDENTITY,
                );
            }
        });
        place.of(Skin::Pane, |parts| {
            parts.sheet(16, 1, |u, v| {
                let x = (u * 2.0 - 1.0) * half.x;
                let top = half.y + (half.x * half.x - x * x).max(0.0).sqrt();
                (Vec3::new(x, -half.y + v * (top + half.y), 0.0), [u, v])
            });
        });
    }
}
