//! What time has done to the paint and the brick: skins with alpha laid over the ironwork where
//! rust gathers (edges, lower rims, bolts and what runs down from them), and one over the
//! brickwork that takes no notice of the single brick.

use std::f32::consts::TAU;

use relic::core::{BlendMode, DetailMap};
use relic::prelude::*;

use super::geo::{self, hash};
use super::{BOND, Set};
use crate::assets::TexKind;
use crate::interact::kit;
use crate::interact::spec::{Effect, EffectKind, Trigger};
use crate::zone::{BuildCtx, BuildResult};

/// How far a skin stands off what it covers.
const OFF: f32 = 0.0012;
/// Metres of edge that one repeat of the rust covers.
const ALONG: f32 = 0.7;
/// Metres that one repeat of the brickwork's age covers, along the courses and down, and how far
/// over the springing it starts.
const AGE: Vec2 = Vec2::new(7.0 * BOND.x, 3.5 * BOND.y);
const OVER: f32 = 3.0;

/// The skins' materials.
#[derive(Clone, Copy)]
pub(super) struct Skins {
    rust: StandardMaterial,
    age: StandardMaterial,
}

pub(super) fn skins(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Skins> {
    let skin = |material: StandardMaterial| {
        material
            .with_rim(0.0)
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false)
    };
    let rust = skin(ctx.material(scene, "rust", 1.0)?.with_roughness(0.9));
    let mut age = skin(ctx.material(scene, "age", 1.0)?)
        .with_uv_scale(1.0 / AGE.x, 1.0 / AGE.y)
        .with_uv_offset(0.0, OVER / AGE.y);
    // The brick under it keeps its relief and its grain.
    let colour = ctx
        .assets
        .texture("cistern/brick_albedo.jpg", TexKind::Color)?;
    let relief = ctx
        .assets
        .normal_from_height("cistern/brick_height.jpg", 2.5)?;
    if let Some(map) = Texture2D::pack_detail_map(&evened(&colour), &relief) {
        let map = scene.add_texture(
            map.with_wrap(TextureWrap::Repeat)
                .with_filter(TextureFilter::Linear)
                .with_anisotropy(8),
        );
        age = age.with_detail_map(
            DetailMap::new(map)
                .with_uv_scale(AGE.x / BOND.x, AGE.y / BOND.y)
                .with_uv_offset(0.0, -OVER / BOND.y)
                .with_albedo_strength(0.55)
                .with_normal_strength(0.9),
        );
    }
    Ok(Skins { rust, age })
}

/// `texture` in greys about the middle one.
fn evened(texture: &Texture2D) -> Texture2D {
    let greys: Vec<f32> = texture
        .rgba()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| 0.3 * f32::from(p[0]) + 0.6 * f32::from(p[1]) + 0.1 * f32::from(p[2]))
        .collect();
    let mean = (greys.iter().sum::<f32>() / greys.len().max(1) as f32).max(1.0);
    let even = greys
        .iter()
        .flat_map(|g| {
            let g = (g * 128.0 / mean).clamp(0.0, 255.0) as u8;
            [g, g, g, 255]
        })
        .collect::<Vec<u8>>();
    Texture2D::from_linear_rgba8(texture.width(), texture.height(), even)
}

/// Lays its age over the brickwork as it is today, once the bake has lit the hall: the same mesh
/// in the same light. `brick` are the brick's own nodes.
pub(super) fn age(scene: &mut Scene, skins: &Skins, brick: &[NodeId]) -> Vec<Effect> {
    let mut effects = Vec::new();
    for node in brick {
        let Some(skin) = kit::twin(scene, *node, skins.age) else {
            continue;
        };
        if let Some(mesh) = scene.mesh_mut(skin) {
            mesh.cast_shadow = false;
        }
        effects.push(Effect::new(Trigger::Now, 0.0, EffectKind::Show(skin)));
    }
    effects
}

/// The brickwork near enough for its age to be seen.
pub(super) fn weathered(scene: &Scene) -> Vec<NodeId> {
    kit::find(scene, "brick")
        .into_iter()
        .filter(|node| {
            scene.node_world_aabb(*node).is_some_and(|b| {
                b.min.x < super::EAST + super::PITCH && b.max.z > super::NORTH - super::PITCH
            })
        })
        .collect()
}

/// Rust on one piece of ironwork, while it is being built.
pub(super) struct Rust(MeshData);

impl Rust {
    pub(super) fn new() -> Self {
        Self(geo::empty())
    }

    /// Rust that creeps over a turned piece from one of its edges. `profile` is the piece's own,
    /// from that edge on as `(radius, height)`; it is paint again after `reach` metres. `at` and
    /// `turn` are the piece's.
    pub(super) fn round(
        &mut self,
        profile: &[(f32, f32)],
        reach: f32,
        at: Vec3,
        turn: Quat,
    ) -> &mut Self {
        let shift = hash((at.x * 977.0 + at.y * 313.0 + at.z * 71.0).to_bits());
        let mut gone = 0.0;
        for pair in profile.windows(2) {
            let ((r0, h0), (r1, h1)) = (pair[0], pair[1]);
            let (dr, dh) = (r1 - r0, h1 - h0);
            let long = dr.hypot(dh);
            if long < 1e-5 || gone >= reach {
                continue;
            }
            let part = ((reach - gone) / long).min(1.0);
            let mut n = Vec2::new(dh, -dr) / long;
            if n.x < -1e-4 || (n.x.abs() <= 1e-4 && n.y < 0.0) {
                n = -n;
            }
            let widest = r0.max(r1);
            let sides = (8.0 + widest * 120.0).min(40.0) as u16;
            geo::patch(&mut self.0, (sides, 1), |a, b| {
                let angle = a * TAU;
                let out = Vec3::new(angle.cos(), 0.0, angle.sin());
                let (r, h) = (r0 + dr * part * b, h0 + dh * part * b);
                let p = out * (r + n.x * OFF) + Vec3::Y * (h + n.y * OFF);
                let v = (gone + long * part * b) / reach;
                // Whole repeats round it, or it would show a seam.
                let round = (widest * TAU / ALONG * 4.0).ceil() / 4.0;
                (
                    at + turn * p,
                    (turn * (out * n.x + Vec3::Y * n.y)).normalize_or(Vec3::Y),
                    [a * round + shift, 0.01 + 0.48 * v],
                )
            });
            gone += long * part;
        }
        self
    }

    /// Rust that creeps from the straight edge `a..b` by `over`, on a face that looks `out`.
    pub(super) fn edge(&mut self, a: Vec3, b: Vec3, over: Vec3, out: Vec3) -> &mut Self {
        let shift = hash((a.x * 977.0 + a.y * 313.0 + b.z * 71.0).to_bits());
        let long = (b - a).length() / ALONG;
        geo::patch(&mut self.0, (1, 1), |s, t| {
            (
                a + (b - a) * s + over * t + out * OFF,
                out,
                [shift + s * long, 0.01 + 0.48 * t],
            )
        });
        self
    }

    /// What has run `down` from under `top`, as wide as twice `half`, on a face that looks `out`.
    pub(super) fn run(&mut self, top: Vec3, half: Vec3, down: Vec3, out: Vec3) -> &mut Self {
        let shift = hash((top.x * 977.0 + top.y * 313.0 + top.z * 71.0).to_bits());
        geo::patch(&mut self.0, (1, 1), |s, t| {
            (
                top + half * (s * 2.0 - 1.0) + down * t + out * OFF,
                out,
                [shift + half.length() * 2.0 * s / 0.5, 0.515 + 0.47 * t],
            )
        });
        self
    }

    /// A bolt or rivet head `radius` wide and `high` at `at`, rusted through, and the bloom round
    /// its foot.
    pub(super) fn bolt(&mut self, radius: f32, high: f32, at: Vec3, turn: Quat) -> &mut Self {
        let shift = hash((at.x * 977.0 + at.y * 313.0 + at.z * 71.0).to_bits());
        let (r, h) = (radius + OFF, high + OFF);
        for (n, pair) in [(r, 0.0), (r, h * 0.7), (r * 0.6, h), (0.0, h * 1.02)]
            .windows(2)
            .enumerate()
        {
            let ((r0, h0), (r1, h1)) = (pair[0], pair[1]);
            geo::patch(&mut self.0, (8, 1), |a, b| {
                let angle = a * TAU;
                let out = Vec3::new(angle.cos(), 0.0, angle.sin());
                let lift = [0.2, 1.0, 4.0][n.min(2)];
                (
                    at + turn * (out * (r0 + (r1 - r0) * b) + Vec3::Y * (h0 + (h1 - h0) * b)),
                    turn * (out + Vec3::Y * lift).normalize_or(Vec3::Y),
                    [shift + a * 0.25, 0.02 + 0.05 * (n as f32 + b)],
                )
            });
        }
        self.round(
            &[(radius * 0.95, 0.0), (radius * 2.6, 0.0)],
            radius * 1.65,
            at,
            turn,
        )
    }

    pub(super) fn mesh(self) -> MeshData {
        self.0
    }
}

/// Adds the rust of everything that stands still.
pub(super) fn lay(set: &mut Set<'_, '_>) {
    let mesh = std::mem::replace(&mut set.rust, Rust::new()).mesh();
    skin(set, mesh);
}

/// Adds one skin of rust, for as long as it is today.
pub(super) fn skin(set: &mut Set<'_, '_>, mesh: MeshData) -> NodeId {
    let node = set.detail(mesh, set.mats.skins.rust, "now-rust");
    if let Some(mesh) = set.scene.mesh_mut(node) {
        mesh.cast_shadow = false;
        mesh.pickable = false;
    }
    node
}
