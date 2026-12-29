//! Hanging ivy, strand by strand. Every strand is its own narrow ribbon of leaves with its own
//! length, heading, swing and place in depth, so a curtain of them has air in it and the low
//! sun comes through between the strands instead of stopping at a sheet.

use std::f32::consts::TAU;

use relic::prelude::*;

use crate::assets::TexKind;
use crate::zone::BuildResult;

use super::Gh;
use super::geo::{Builder, Rng};

/// The strands in the ivy picture: the `u` range each one fills.
const WINDOWS: [(f32, f32); 5] = [
    (0.1, 0.27),
    (0.32, 0.45),
    (0.44, 0.58),
    (0.6, 0.74),
    (0.74, 0.92),
];
/// Where the short and long kinds start in the picture, and how far down they reach: both span
/// from the natural scalloped top (`0.0`) to the tapering leaf tips (`0.98`) so neither end
/// ever shows a straight horizontal cut-off.
const V_TOP: [f32; 2] = [0.0, 0.0];
const V_REACH: [f32; 2] = [0.98, 0.98];
/// Strands longer than this use the whole picture; shorter ones only its leafy top.
const LONG_FROM: f32 = 1.3;
/// How far forward each kind's tip swings, as a share of its length.
const SWING: [f32; 5] = [0.02, 0.11, -0.07, 0.17, 0.05];

/// One strand, a unit wide and a unit long, hanging from the origin and swinging forward by
/// `swing` at its tip. Its normals lean upwards so the leaves take the sky's light.
fn strand_mesh(u: (f32, f32), v_top: f32, v_reach: f32, swing: f32) -> MeshData {
    let mut b = Builder::new();
    let segments = 3;
    let point = |t: f32, x: f32| Vec3::new(x, -t, swing * t * t);
    for i in 0..segments {
        let (t0, t1) = (i as f32 / segments as f32, (i + 1) as f32 / segments as f32);
        let corners = [
            point(t1, -0.5),
            point(t1, 0.5),
            point(t0, 0.5),
            point(t0, -0.5),
        ];
        let (v0, v1) = (v_top + v_reach * t0, v_top + v_reach * t1);
        let uvs = [
            Vec2::new(u.0, v1),
            Vec2::new(u.1, v1),
            Vec2::new(u.1, v0),
            Vec2::new(u.0, v0),
        ];
        b.quad(corners, uvs, (Vec3::Z * 0.55 + Vec3::Y * 0.45).normalize());
    }
    b.finish().pop().unwrap_or_default()
}

/// All the hanging ivy of the house, gathered by kind of strand.
pub(super) struct Vines {
    transforms: Vec<Vec<Transform>>,
    tints: Vec<Vec<[f32; 3]>>,
}

impl Vines {
    /// An empty collection.
    pub(super) fn new() -> Self {
        let kinds = WINDOWS.len() * 2;
        Self {
            transforms: vec![Vec::new(); kinds],
            tints: vec![Vec::new(); kinds],
        }
    }

    /// One strand hanging from `at`, `length` long.
    pub(super) fn strand(&mut self, rng: &mut Rng, at: Vec3, length: f32) {
        let window = rng.index(WINDOWS.len());
        let long = usize::from(length > LONG_FROM);
        let span = WINDOWS[window].1 - WINDOWS[window].0;
        let width = length * span / V_REACH[long] * rng.range(0.85, 1.2);
        let kind = window * 2 + long;
        self.transforms[kind].push(
            Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_y(rng.range(0.0, TAU)))
                .with_scale(Vec3::new(width, length, length)),
        );
        let shade = rng.range(0.4, 0.95);
        self.tints[kind].push([
            shade * rng.range(0.8, 1.1),
            shade,
            shade * rng.range(0.6, 0.9),
        ]);
    }

    /// A curtain of strands hanging from a line `width` long through `at`, running at `yaw`:
    /// the strands start anywhere within a forearm's reach in front of or behind the line.
    pub(super) fn curtain(&mut self, rng: &mut Rng, at: Vec3, yaw: f32, width: f32, height: f32) {
        let side = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        let face = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        let count = (width * 12.0).ceil() as usize;
        for _ in 0..count {
            let mut length = height * rng.range(0.25, 1.1);
            if rng.chance(0.12) {
                length *= 1.45;
            }
            let from = at
                + side * (rng.range(-0.5, 0.5) * width)
                + face * rng.jitter(0.28)
                + Vec3::Y * rng.jitter(0.04);
            self.strand(rng, from, length);
        }
    }

    /// A loose bunch of `count` strands hanging from about `at`.
    pub(super) fn bunch(&mut self, rng: &mut Rng, at: Vec3, height: f32, count: usize) {
        for _ in 0..count {
            let from = at + Vec3::new(rng.jitter(0.2), rng.jitter(0.03), rng.jitter(0.2));
            let length = height * rng.range(0.4, 1.1);
            self.strand(rng, from, length);
        }
    }

    /// Adds the strands to the scene.
    pub(super) fn finish(self, gh: &mut Gh<'_, '_>) -> BuildResult<()> {
        let map = gh.ctx.texture(&mut gh.scene, "ivy.png", TexKind::Color)?;
        // Thin leaves let the sun behind them through, and glow a little in their own green
        // where the irradiance volume gives them little.
        let material = StandardMaterial::from_hex(0xe8f4d4)
            .with_albedo_map(map)
            .with_alpha_cutoff(0.4)
            .with_alpha_to_coverage(true)
            .with_translucency(0.45, super::flora::LEAF_GLOW)
            .with_wind_sway(0.35)
            .with_roughness(0.6)
            .with_emissive_map(map)
            .with_emissive(0.1)
            .with_double_sided(true);
        for (kind, (transforms, tints)) in self.transforms.into_iter().zip(self.tints).enumerate() {
            if transforms.is_empty() {
                continue;
            }
            let (window, long) = (kind / 2, kind % 2);
            let mesh = strand_mesh(WINDOWS[window], V_TOP[long], V_REACH[long], SWING[window]);
            let mut instanced =
                InstancedMesh::from_transforms(Geometry::custom(mesh), material, transforms)
                    .with_name("ivy-strands")
                    .with_cast_shadow(false)
                    .with_pickable(false);
            for (i, tint) in tints.iter().enumerate() {
                instanced.set_color_at(i, *tint);
            }
            gh.scene.add_instanced_mesh(instanced);
        }
        Ok(())
    }
}
