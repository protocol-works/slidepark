//! What there is to be seen of the lens coming down: the star of light on the glass, the strand of
//! film it drags behind it, and the splash with its rings.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::WATER_Y;
use super::{HANGS, Lens, RUNS, Way, falls, glints};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zones::cinema::{hash, shash};

/// Drops in the splash, and rings on the water.
const DROPS: usize = 90;
const RINGS: usize = 4;
/// Seconds between two rings, how fast they go, and how far.
const AFTER: f32 = 0.28;
const SPREADS: f32 = 1.05;
const REACH: f32 = 1.75;
/// Metres per second squared.
const GRAVITY: f32 = 9.81;
/// Seconds of splash.
const LASTS: f32 = 3.2;

/// The nodes.
pub struct Fall {
    star: NodeId,
    tail: NodeId,
    drops: NodeId,
    rings: Vec<NodeId>,
}

fn quiet(scene: &mut Scene, parts: Parts, look: StandardMaterial, name: &str) -> NodeId {
    let node = parts.spawn(scene, look, name, Pose3::new(Vec3::ZERO, Quat::IDENTITY));
    if let Some(mut node) = scene.node_mut_by_id(node) {
        node.set_cast_shadow(false);
        node.set_visible(false);
    }
    node
}

impl Fall {
    /// Makes them, all out of sight.
    pub fn build(scene: &mut Scene) -> Self {
        let light = |hex: u32, bright: f32| {
            StandardMaterial::from_hex(hex)
                .with_rim(0.0)
                .with_emissive(bright)
                .with_double_sided(true)
        };
        // Four long rays and four short ones, a metre across.
        let mut star = Parts::new();
        for (count, turn, long, wide) in
            [(4_u8, 0.0_f32, 0.5_f32, 0.011_f32), (4, 0.785, 0.16, 0.012)]
        {
            for k in 0..count {
                let a = turn + f32::from(k) * TAU * 0.25;
                let (s, c) = a.sin_cos();
                star.sheet(1, 2, |u, v| {
                    let w = wide * (1.0 - v) * (u * 2.0 - 1.0);
                    (
                        Vec3::new(c * v * long - s * w, s * v * long + c * w, 0.0),
                        [u, v],
                    )
                });
            }
        }
        star.egg(Vec3::new(0.03, 0.03, 0.004), Vec3::ZERO, Quat::IDENTITY);
        // The film streams up behind it, and curls.
        let mut tail = Parts::new();
        tail.sheet(2, 60, |u, v| {
            let y = 1.9 * v;
            let turn = v * 9.0;
            let wide = 0.0175 * (u * 2.0 - 1.0);
            let sway = Vec3::new((v * 7.0).sin(), 0.0, (v * 5.0).cos() - 1.0) * (0.17 * v);
            (
                sway + Vec3::new(wide * turn.cos(), y, wide * turn.sin()),
                [u, v * 26.0],
            )
        });
        let film = StandardMaterial::from_hex(0x3a2c22)
            .with_roughness(0.18)
            .with_clearcoat(1.0, 0.08)
            .with_translucency(0.6, 0xd89050)
            .with_double_sided(true)
            .with_rim(0.0);
        let mut drop = Parts::new();
        drop.bead(1.0, Vec3::ZERO, Quat::IDENTITY);
        let water = StandardMaterial::from_hex(0xe6f0ee)
            .with_roughness(0.06)
            .with_clearcoat(1.0, 0.04)
            .with_emissive(0.22)
            .with_rim(0.0);
        let drops = scene.add_instanced_mesh(
            InstancedMesh::new(Geometry::custom(drop.mesh()), water, DROPS)
                .with_name("lens-splash")
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        scene.set_visible(drops, false);
        let rings = (0..RINGS)
            .map(|_| {
                // A low swell, a metre from the middle.
                let mut ring = Parts::new();
                ring.sheet(72, 4, |u, v| {
                    let (s, c) = (u * TAU).sin_cos();
                    let r = 0.93 + 0.1 * v;
                    let high = (v * std::f32::consts::PI).sin();
                    (Vec3::new(c * r, high, s * r), [u, v])
                });
                let swell = StandardMaterial::from_hex(0xf4f2e4)
                    .with_roughness(0.05)
                    .transparent(0.0)
                    .with_emissive(0.25)
                    .with_double_sided(true)
                    .with_rim(0.0);
                quiet(scene, ring, swell, "lens-ring")
            })
            .collect();
        Self {
            star: quiet(scene, star, light(0xfff2d0, 14.0), "lens-star"),
            tail: quiet(scene, tail, film, "lens-tail"),
            drops,
            rings,
        }
    }

    /// Draws them as far as `lens` has come.
    pub fn draw(&self, scene: &mut Scene, lens: &Lens) {
        let twinkle = 0.75 + 0.25 * (lens.time * 23.0).sin() * (lens.time * 7.7).cos();
        let (star, tail) = match lens.way {
            Way::Glinting(t) => {
                let k = (t / RUNS).clamp(0.0, 1.0);
                (Some((glints(k), 0.7 + 0.9 * (k * 3.0).min(1.0))), None)
            }
            Way::Blinking(t) => {
                let beat = (t * 2.9 + 1.2).sin().max(0.0).powi(3);
                (Some((glints(1.0), 0.35 + 1.5 * beat)), None)
            }
            Way::Falling(t) => {
                let pose = falls(t);
                let dry = pose.position.y > WATER_Y;
                let size = 0.4 + 0.5 * (t * 5.2).sin().max(0.0).powi(2);
                let star = dry.then_some((pose.position, size));
                (star, dry.then_some((pose.position, t)))
            }
            _ => (None, None),
        };
        scene.set_visible(self.star, star.is_some());
        if let (Some((at, size)), Some(place)) = (star, scene.transform_mut(self.star)) {
            let to = (lens.eye - at).normalize_or(Vec3::Z);
            // A little towards whoever looks, so that nothing cuts it.
            place.position = at + to * 0.12;
            place.rotation = Quat::from_rotation_arc(Vec3::Z, to);
            place.scale = Vec3::splat(size * twinkle);
        }
        scene.set_visible(self.tail, tail.is_some());
        if let (Some((at, t)), Some(place)) = (tail, scene.transform_mut(self.tail)) {
            place.position = at;
            place.rotation =
                Quat::from_rotation_y(t * 2.6) * Quat::from_rotation_z(0.12 * (t * 3.0).sin());
            place.scale = Vec3::new(1.0, (t * 1.2).clamp(0.05, 1.0), 1.0);
        }
        self.splash(scene, lens.splash.filter(|t| *t < LASTS));
    }

    fn splash(&self, scene: &mut Scene, since: Option<f32>) {
        let middle = HANGS.with_y(WATER_Y);
        scene.set_visible(self.drops, since.is_some());
        for (nth, node) in self.rings.iter().enumerate() {
            let own = since.map(|t| t - AFTER * nth as f32).filter(|t| *t > 0.0);
            let shown = own
                .map(|t| (0.12 + SPREADS * t, t))
                .filter(|(r, _)| *r < REACH);
            scene.set_visible(*node, shown.is_some());
            let Some((r, _)) = shown else {
                continue;
            };
            let fades = 1.0 - (r / REACH).powi(2);
            if let Some(place) = scene.transform_mut(*node) {
                place.position = middle + Vec3::Y * 0.004;
                place.scale = Vec3::new(r, 0.03 * fades, r);
            }
            if let Some(look) = scene.material_mut(*node) {
                look.opacity = 0.5 * fades * (1.0 - 0.18 * nth as f32);
            }
        }
        let Some(t) = since else {
            return;
        };
        // The water itself is pushed down, and springs back.
        if t < 0.1 {
            scene.push_water_ripple(WaterRippleImpulse::new([middle.x, middle.z], 0.4, -1.3));
        } else if (0.3..0.4).contains(&t) {
            scene.push_water_ripple(WaterRippleImpulse::new([middle.x, middle.z], 0.3, 0.9));
        }
        let Some(mesh) = scene.instanced_mesh_mut(self.drops) else {
            return;
        };
        mesh.refit_matrices(|slot, matrix| {
            let id = slot as u32;
            // A crown at first, and then one jet out of the middle.
            let jet = slot % 3 == 0;
            let late = if jet {
                0.16 + 0.12 * hash(id, 4)
            } else {
                0.03 * hash(id, 4)
            };
            let t = t - late;
            let a = hash(id, 1) * TAU;
            let (up, out, start) = if jet {
                (2.6 + 2.6 * hash(id, 2), 0.16 * hash(id, 3), 0.03)
            } else {
                (1.7 + 1.9 * hash(id, 2), 0.55 + 0.9 * hash(id, 3), 0.13)
            };
            let way = Vec3::new(a.cos() * out, up, a.sin() * out);
            let at = middle + Vec3::new(a.cos(), 0.0, a.sin()) * start + way * t
                - Vec3::Y * (0.5 * GRAVITY * t * t);
            let flies = t > 0.0 && at.y > WATER_Y - 0.03;
            let size = if flies {
                0.008 + 0.02 * hash(id, 5).powi(2)
            } else {
                1e-4
            };
            let speed = way - Vec3::Y * (GRAVITY * t);
            let long = 1.0 + 0.45 * speed.length().min(5.0);
            *matrix = Mat4::from_scale_rotation_translation(
                Vec3::new(size, size * long, size),
                Quat::from_rotation_arc(Vec3::Y, speed.normalize_or(Vec3::Y))
                    * Quat::from_rotation_y(shash(id, 6)),
                at,
            );
        });
    }
}
