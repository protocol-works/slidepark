//! The wall of water that stands up round where the diver went in: its sheet, the white of it, and the
//! pale picture of both that shows where there is none for the airbed to lie on.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::mats::Works;
use super::plan::ease;
use super::splash::bead;
use super::state::Cutting;
use super::take::{self, ENTRY};
use crate::interact::kit::Parts;
use crate::zones::cinema::hash;

/// How far out the middle of that wall is, and half of how thick it is, at `a` round it and `up` it, where it is
/// `high`.
fn across_it(a: f32, up: f32, high: f32) -> (f32, f32) {
    // Folds, as in a curtain, that run up into the tongues.
    let folds = 0.030 * up * (a * take::TONGUES as f32 + 1.4 * (a * 4.0).sin()).cos();
    let thick = 0.007
        + 0.006 * (-(1.0 - up) * high / 0.07).exp()
        + 0.014 * (1.0 - up)
        + 0.004 * (a * 9.0 + up * 5.0).sin();
    let foot = 0.16 * (-up * high * 11.0).exp();
    (take::leans(up) + folds, thick + foot)
}

/// The wall of the crown at its highest: a sheet of water with tongues, thicker along its edge, in so
/// many patches round it and up and down it.
pub fn sheet_of_it(across: u32, along: u32) -> Parts {
    let mut wall = Parts::new();
    wall.sheet(across, along, |u, v| {
        let a = u * TAU;
        let high = take::wall(a);
        // Up the inside, over the edge and down the outside.
        let (side, k) = if v < 0.5 {
            (-1.0_f32, 2.0 * v)
        } else {
            (1.0, 2.0 - 2.0 * v)
        };
        let up = (k * PI * 0.5).sin();
        let edge = ((1.0 - k) * high / 0.045).min(1.0);
        let round = (1.0 - (1.0 - edge) * (1.0 - edge)).max(0.0).sqrt();
        let (middle, thick) = across_it(a, up, high);
        let r = middle + side * thick * round;
        (Vec3::new(a.cos() * r, high * up, a.sin() * r), [u, v])
    });
    wall
}

/// The white of the wall: along its edge, thickest at the tips of its tongues, in streaks down from there, and
/// in lumps where it leaves the pool.
pub fn foam_of_it() -> Parts {
    let mut foam = Parts::new();
    foam.sheet(690, 5, |u, v| {
        let a = u * TAU;
        let high = take::wall(a);
        // The higher it is there against what is beside it, the more of it is white.
        let mean = 0.5 * (take::wall(a + 0.09) + take::wall(a - 0.09));
        let tip = ((high - mean) * 5.0).clamp(0.0, 1.0);
        let lumps = 0.5 + 0.5 * (a * 97.0).sin() * (a * 41.0 + 2.0).cos();
        let thick = 0.009 + 0.012 * lumps + 0.010 * tip;
        let (s, c) = (v * TAU).sin_cos();
        let y = high - 0.012 + thick * (1.0 + 2.6 * tip) * s;
        let up = (y / high.max(0.05)).min(1.0);
        let r = across_it(a, up, high).0 + thick * c;
        (Vec3::new(a.cos() * r, y, a.sin() * r), [u, v])
    });
    // Streaks of it, down either face.
    const STREAKS: u32 = 260;
    for k in 0..STREAKS {
        let from = TAU * (k as f32 + 0.8 * hash(k, 41)) / STREAKS as f32;
        let long = 0.10 + 0.55 * hash(k, 42).powi(2);
        let wide = 0.006 + 0.016 * hash(k, 43).powi(2);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        foam.sheet(1, 7, |u, v| {
            let sways = 0.012 * (v * 5.0 + k as f32).sin();
            let a = from + sways + (u - 0.5) * wide * (1.0 - 0.9 * v);
            let (up, high) = (1.0 - long * v, take::wall(a));
            let (middle, thick) = across_it(a, up, high);
            let r = middle + side * (thick + 0.004);
            (Vec3::new(a.cos() * r, high * up, a.sin() * r), [u, v])
        });
    }
    // Round its foot, outside and inside.
    for (out, own) in [(0.15_f32, 0.0_f32), (-0.13, 2.0)] {
        foam.sheet(440, 5, |u, v| {
            let a = u * TAU;
            let lumps = (a * 37.0 + own).sin() * (a * 23.0 + 1.0 + own).cos()
                + 0.35 * (a * 53.0 + own).sin();
            let wide = 0.085 + 0.018 * lumps;
            let (s, c) = (v * PI).sin_cos();
            let r = take::leans(0.0) + out + 0.05 * (a * 9.0 + own).sin() + wide * c;
            (
                Vec3::new(
                    a.cos() * r,
                    -0.03 + (0.055 + 0.018 * lumps) * s,
                    a.sin() * r,
                ),
                [u, v],
            )
        });
    }
    foam
}

/// The splash that is missed: the shape of the real one at its highest, sheet and foam, as pale as breath on
/// glass.
#[derive(Clone, Copy, Debug)]
pub struct Missed([NodeId; 2]);

/// Builds it, out of sight.
pub fn missed(works: &mut Works<'_>) -> Missed {
    // It has the colour of neither the hedge nor the pool behind it, and shines a little by itself.
    let mut sheet = StandardMaterial::from_hex(0xd8f4f6)
        .with_roughness(0.12)
        .with_emissive(0.26)
        .with_rim(0.55)
        .with_double_sided(true)
        .transparent(0.26);
    // One sees the front of it and not all of it at once.
    sheet.depth_write = true;
    let foam = StandardMaterial::from_hex(0xffffff)
        .with_roughness(0.5)
        .with_emissive(0.55)
        .with_double_sided(true)
        .transparent(0.80);
    // Drops over its tongues, or it would be ice.
    let mut white = foam_of_it();
    for k in 0..90 {
        let a = TAU * (k as f32 + hash(k, 51)) / 90.0;
        let over = 0.03 + 0.34 * hash(k, 52).powi(2);
        let out = take::leans(1.0) + 0.05 + 0.5 * over + 0.05 * hash(k, 53);
        let at = Vec3::new(a.cos() * out, take::wall(a) + over, a.sin() * out);
        bead(&mut white, at, 0.008 + 0.020 * hash(k, 54).powi(2), 1.2);
    }
    let nodes = [
        (sheet_of_it(414, 26), sheet, "cutting-missed"),
        (white, foam, "cutting-missed-foam"),
    ]
    .map(|(parts, look, name)| {
        let node = works.mover(parts, look, name, ENTRY);
        works.unshaded(node);
        works.scene.set_visible(node, false);
        node
    });
    Missed(nodes)
}

impl Missed {
    /// Draws it as `room` has it.
    pub fn draw(self, scene: &mut Scene, room: &Cutting) {
        let much = room.missed();
        // It comes up out of the pool, and nobody has any of it in the face.
        let near = ease(room.apart(ENTRY) - 1.9, 0.0, 0.6);
        let (wide, high) = ((0.55 + 0.45 * much) * near, much * near);
        for node in self.0 {
            scene.set_visible(node, high > 0.02);
            if let Some(place) = scene.transform_mut(node) {
                place.scale = Vec3::new(wide, high, wide).max(Vec3::splat(1e-3));
            }
        }
    }
}
