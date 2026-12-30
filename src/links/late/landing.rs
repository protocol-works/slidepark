//! Where the line ends: a lantern in the dark, a platform on the top of the cloud, and quiet.

use relic::prelude::*;

use super::line::{self, along};
use crate::assets::{TexKind, register};
use crate::links::hill::GOLDEN;
use crate::links::meshkit::{Batch, add_batch, smooth};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::terminus::Distant;

/// When it can be seen at all, and the station behind it, and how bright the lantern is, second by second:
/// a star first.
const THERE: f32 = 84.0;
const STATION: f32 = 91.6;
const BURNS: [(f32, f32); 3] = [(88.0, 0.0), (92.0, 0.6), (96.5, 1.0)];
/// And the lamps of the station behind it, which come out of the dark after it.
const LAMPS: [(f32, f32); 2] = [(92.5, 0.0), (98.0, 1.0)];

/// How far the platform goes on before and behind the middle of the car where it stops, how wide it is, how high over the
/// rails, and how far from their middle. Terminus has a railing where it ends.
const AHEAD: f32 = 8.95;
const BEHIND: f32 = 12.6;
const LONG: f32 = AHEAD + BEHIND;
const WIDE: f32 = 6.5;
pub(super) const HIGH: f32 = 0.36;
const OFF: f32 = 1.42;
/// Where the lantern stands, before the middle of the car where it stops, and from the edge.
const LANTERN: (f32, f32) = (2.7, 1.5);

/// How far the halo in the haze reaches round the glow, in radii of it.
const HALO: f32 = 2.8;

/// The glow round the flame. Uniform 0 = (how bright, how far the halo round it reaches: none at 0).
const GLOW_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let wide = max(model.custom[0].y, 1.0);
    let r = length(in.uv * 2.0 - 1.0) * wide;
    let far = length(scene.camera_pos.xyz - in.world_pos);
    let soft = exp(-r * r * 9.0) * 0.55 + exp(-r * 5.5) * 0.35 * smoothstep(1.0, 0.6, r);
    // Fine drops of cloud hang round it: a wide glow, and a ring in that, red outside.
    let ring = (vec3<f32>(r) - vec3<f32>(1.92, 1.84, 1.76)) / 0.15;
    let mist = (vec3<f32>(1.0, 0.62, 0.32) * exp(-r * 1.5) * 0.085 + vec3<f32>(1.0, 0.70, 0.46) * exp(-ring * ring) * 0.007)
        * smoothstep(wide, wide * 0.72, r) * step(1.5, wide);
    return vec4<f32>((vec3<f32>(1.0, 0.56, 0.22) * soft + mist) * model.custom[0].x * (0.5 + 0.5 * smoothstep(2.0, 12.0, far)), 1.0);
}
"#;

/// The landing, wherever it is wanted: the ride goes to it, and Terminus is it.
pub(super) struct Stage {
    /// Everything but the glow.
    pub all: NodeId,
    pub glow: NodeId,
    /// The flame, in the scene.
    pub flame: Vec3,
}

/// The landing at the end of the ride.
pub(super) struct Landing {
    stage: Stage,
    light: usize,
    /// All that is behind the platform.
    station: Distant,
}

impl Stage {
    /// Builds it beside a car that stands at `place`, facing `-Z` there.
    pub(super) fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        place: Transform,
    ) -> BuildResult<Self> {
        let all = scene.add_group("late-platform", place);
        let (mut top, mut edge, mut iron) = (Batch::new(), Batch::new(), Batch::new());
        // Setts, a little uneven, with a kerb of dressed stone along the rails.
        const CELLS: (u32, u32) = (16, 43);
        let height = |x: f32, z: f32| {
            HIGH + 0.018 * (crate::links::meshkit::noise(x * 0.9, z * 0.9, 77) - 0.5)
                - 0.02 * smooth(0.0, 3.0, x.abs() - OFF)
        };
        for i in 0..CELLS.0 {
            for k in 0..CELLS.1 {
                let x = |i: u32| -(OFF + 0.34) - (WIDE - 0.34) * i as f32 / CELLS.0 as f32;
                let z = |k: u32| BEHIND - LONG * k as f32 / CELLS.1 as f32;
                let p = |i: u32, k: u32| Vec3::new(x(i), height(x(i), z(k)), z(k));
                let uv = |p: Vec3| [p.x / 1.9, p.z / 1.9];
                let corners = [p(i, k), p(i + 1, k), p(i + 1, k + 1), p(i, k + 1)];
                top.quad(corners, corners.map(uv), Vec3::Y);
            }
        }
        let stones = 18;
        for k in 0..stones {
            let z = BEHIND - LONG * (k as f32 + 0.5) / stones as f32;
            edge.cuboid(
                Vec3::new(-(OFF + 0.17), HIGH - 0.22, z),
                Vec3::new(0.17, 0.225, LONG / stones as f32 * 0.5 - 0.006),
                Quat::IDENTITY,
            );
        }
        for (x, z, half) in [
            (
                OFF + WIDE,
                (BEHIND - AHEAD) * 0.5,
                Vec3::new(0.12, 0.24, LONG * 0.5),
            ),
            (OFF + WIDE * 0.5, BEHIND, Vec3::new(WIDE * 0.5, 0.24, 0.12)),
            (OFF + WIDE * 0.5, -AHEAD, Vec3::new(WIDE * 0.5, 0.24, 0.12)),
        ] {
            edge.cuboid(Vec3::new(-x, HIGH - 0.26, z), half, Quat::IDENTITY);
        }
        // The lantern: a post with a bracket, a cage of iron and the glass in it.
        let foot = Vec3::new(-(OFF + LANTERN.1), HIGH, -LANTERN.0);
        let up = |y: f32| foot + Vec3::Y * y;
        iron.cone(up(0.0), up(0.07), 0.14, 0.115, 14);
        iron.cone(up(0.07), up(0.28), 0.11, 0.07, 14);
        iron.cone(up(0.28), up(0.36), 0.085, 0.05, 14);
        iron.cone(up(0.36), up(2.25), 0.042, 0.032, 14);
        iron.cone(up(2.25), up(2.31), 0.06, 0.095, 14);
        let flame = up(2.52);
        for k in 0..6 {
            let a0 = k as f32 / 6.0 * std::f32::consts::TAU;
            let a1 = (k + 1) as f32 / 6.0 * std::f32::consts::TAU;
            let o0 = Vec3::new(a0.cos(), 0.0, a0.sin());
            let o1 = Vec3::new(a1.cos(), 0.0, a1.sin());
            iron.rod(up(2.31) + o0 * 0.085, up(2.70) + o0 * 0.145, 0.008, 6);
            // Upper and lower hexagonal glazing rings binding the cage.
            iron.rod(up(2.32) + o0 * 0.088, up(2.32) + o1 * 0.088, 0.007, 6);
            iron.rod(up(2.69) + o0 * 0.145, up(2.69) + o1 * 0.145, 0.008, 6);
        }
        iron.cone(up(2.70), up(2.86), 0.195, 0.05, 12);
        iron.cone(up(2.86), up(2.96), 0.032, 0.012, 10);
        // And a bench under it, with iron end armrests and a lower stretcher.
        let mut bench = Batch::new();
        for k in 0..4 {
            bench.cuboid(
                foot + Vec3::new(-0.55 - 0.1 * k as f32, 0.45, -1.9),
                Vec3::new(0.042, 0.014, 0.85),
                Quat::IDENTITY,
            );
        }
        for y in [0.62, 0.76, 0.9] {
            bench.cuboid(
                foot + Vec3::new(-0.93 - (y - 0.62) * 0.2, y, -1.9),
                Vec3::new(0.014, 0.05, 0.85),
                Quat::IDENTITY,
            );
        }
        for z in [-2.6, -1.2] {
            for (x, high) in [(-0.55, 0.45), (-0.9, 0.95)] {
                iron.beam(
                    foot + Vec3::new(x, 0.0, z),
                    foot + Vec3::new(x - if high > 0.5 { 0.08 } else { 0.0 }, high, z),
                    0.04,
                    0.03,
                );
            }
            // Seat frame bar and end armrest.
            iron.beam(
                foot + Vec3::new(-0.52, 0.42, z),
                foot + Vec3::new(-0.93, 0.42, z),
                0.03,
                0.025,
            );
            iron.beam(
                foot + Vec3::new(-0.55, 0.45, z),
                foot + Vec3::new(-0.55, 0.64, z),
                0.026,
                0.026,
            );
            iron.beam(
                foot + Vec3::new(-0.54, 0.64, z),
                foot + Vec3::new(-0.95, 0.64, z),
                0.028,
                0.024,
            );
        }
        iron.rod(
            foot + Vec3::new(-0.72, 0.22, -2.6),
            foot + Vec3::new(-0.72, 0.22, -1.2),
            0.016,
            8,
        );

        let setts = register(
            scene,
            &ctx.assets
                .texture("links/reel_cobbles_albedo.jpg", TexKind::Color)?,
        );
        let wet = StandardMaterial::new([0.55, 0.52, 0.56], 0.0, 0.34)
            .with_albedo_map(setts)
            .with_clearcoat(0.35, 0.22);
        // One dressed stone each, as in `crate::zones::terminus`, and as pale as the walls are.
        let mut stone = ctx.assets.material(scene, "observatory", "dressed", 1.6)?;
        stone.color = [1.3; 3];
        let dark = ctx
            .material(scene, "tram_paint", 1.4)?
            .with_color_hex(0x2c3a36);
        let slats = ctx.material(scene, "tram_bench", 1.1)?;
        let mut nodes = add_batch(scene, top, wet, "late-setts", false);
        nodes.extend(add_batch(scene, edge, stone, "late-kerb", false));
        nodes.extend(add_batch(scene, iron, dark, "late-lantern", false));
        nodes.extend(add_batch(scene, bench, slats, "late-bench", false));
        nodes.push(
            scene.add(
                Mesh::new(
                    SphereGeometry::new(0.085, 20),
                    StandardMaterial::from_hex(0xffc47a).with_emissive(4.5),
                )
                .with_name("late-flame")
                .with_position(flame)
                .with_cast_shadow(false),
            ),
        );
        for node in nodes {
            scene.graph_mut().set_parent(node, Some(all));
        }
        let mut card = Batch::new();
        card.quad(
            [
                Vec3::new(-1.0, -1.0, 0.0),
                Vec3::new(1.0, -1.0, 0.0),
                Vec3::new(1.0, 1.0, 0.0),
                Vec3::new(-1.0, 1.0, 0.0),
            ],
            [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            Vec3::Z,
        );
        let glow = scene.add(
            Mesh::from_shader(
                Geometry::custom(card.finish().into_iter().next().unwrap_or_default()),
                ShaderMaterial::from_fragment(GLOW_WGSL)
                    .additive()
                    .with_depth_write(false)
                    .with_double_sided(true),
            )
            .with_name("late-glow")
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false)
            .with_frustum_culled(false),
        );
        Ok(Self {
            all,
            glow,
            flame: place.position + place.rotation * flame,
        })
    }

    /// Turns the glow to `eye`, with `burns` for how bright the flame is.
    pub(super) fn face(&self, scene: &mut Scene, burns: f32, eye: Vec3) {
        let off = eye - self.flame;
        let far = off.length();
        if let Some(transform) = scene.transform_mut(self.glow) {
            transform.position = self.flame;
            transform.rotation =
                Quat::from_rotation_arc(Vec3::Z, off.try_normalize().unwrap_or(Vec3::Z));
            // Never less than a good star.
            transform.scale = Vec3::splat(0.75 + 0.02 * far);
        }
        if let Some(shader) = scene.shader_mut(self.glow) {
            shader.uniforms[0][0] = burns;
        }
    }
}

/// The light of the lantern, at its `flame`, and how bright it is at its brightest.
pub(super) fn lamp(flame: Vec3) -> PointLight {
    PointLight::new(flame, 0xffb060, 11.0, 17.0)
}

impl Landing {
    pub(super) fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let (end, way) = line::car(1.0);
        let turn = Quat::from_rotation_arc(Vec3::NEG_Z, way);
        let place = Transform::from_translation(end).with_rotation(turn);
        let stage = Stage::new(scene, ctx, place)?;
        let light = scene.add_point_light(lamp(stage.flame));
        let setts = Transform::from_translation(end + Vec3::Y * HIGH).with_rotation(turn);
        let station = Distant::new(scene, ctx.assets, setts, 0)?;
        Ok(Self {
            stage,
            light,
            station,
        })
    }

    /// Lights it. `eye` is about where the passenger's is.
    pub(super) fn show(&self, scene: &mut Scene, (ride, time): (f32, f32), eye: Vec3) {
        let there = ride > THERE;
        let burns = along(&BURNS, ride);
        scene.set_visible(self.stage.all, there);
        scene.set_visible(self.stage.glow, there && burns > 0.0);
        if let Some(light) = scene.point_lights_mut().get_mut(self.light) {
            let full = lamp(self.stage.flame).intensity;
            light.intensity = if there { full * burns } else { 0.0 };
        }
        self.stage.face(scene, burns, eye);
        if let Some(transform) = scene.transform_mut(self.stage.glow) {
            transform.scale *= HALO;
        }
        if let Some(shader) = scene.shader_mut(self.stage.glow) {
            shader.uniforms[0][1] = HALO;
        }
        let (_, night) = super::sky::Sky::hours(ride);
        let dusk = (GOLDEN.sun_dir, night);
        (self.station).show(scene, ride > STATION, along(&LAMPS, ride), dusk, time);
    }
}
