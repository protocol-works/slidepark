//! What is outside the slit and what comes in through it: the sunset over the hills, the sun
//! and its glare, and the beam in the dusty air.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::kit::{self, Batch, Rng};
use super::{DOME_BASE, DOME_RADIUS, ROOM_RADIUS, SLIT_ANGLE, Set, dir, sun_dir};
use crate::assets::{TexKind, register};
use crate::zone::BuildResult;

/// How far away the backdrop hangs.
const DISTANCE: f32 = 26.0;
/// Half the angle the backdrop spans either side of the slit.
const SPAN: f32 = 1.3;
/// Elevation of the panorama's horizon on the backdrop: the hills hide everything below it.
const HORIZON: f32 = 0.2;
/// Where the sun sits on the backdrop, as (angle from the slit's bearing, elevation). The slit
/// is narrow, so the true sun cannot be seen from beside its own beam; this puts the disc where
/// the opening view finds it, a little off the light's bearing.
const DISC: (f32, f32) = (-0.32, 0.3);

/// A point on the backdrop sphere, relative to the dome's centre.
fn on_sky(offset: f32, elevation: f32, distance: f32) -> Vec3 {
    (dir(SLIT_ANGLE + offset) * elevation.cos() + Vec3::Y * elevation.sin()) * distance
}

/// An unlit material: a negative emissive strength draws colour times texture as it is.
fn unlit(strength: f32) -> StandardMaterial {
    StandardMaterial::new([strength, strength, strength], 0.0, 1.0).with_emissive(-1.0)
}

/// The sky: the hillside's sunset panorama on a patch of sphere behind the slit, turned so its
/// sun sits at [`DISC`].
fn backdrop(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let panorama = set
        .ctx
        .assets
        .texture("links/hill_sky.jpg", TexKind::Color)?;
    let map = register(&mut set.scene, &panorama);
    let (cols, rows) = (24u16, 16u16);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=rows {
        for i in 0..=cols {
            let offset = (f32::from(i) / f32::from(cols) - 0.5) * 2.0 * SPAN;
            let elevation = HORIZON + (FRAC_PI_2 - HORIZON) * f32::from(j) / f32::from(rows);
            let p = on_sky(offset, elevation, DISTANCE);
            let t = (elevation - HORIZON) / (FRAC_PI_2 - HORIZON);
            mesh.vertices.push(Vertex::new(
                p.to_array(),
                (-p.normalize()).to_array(),
                [0.5 + (offset - DISC.0) / TAU, (1.0 - t).clamp(0.004, 0.996)],
            ));
        }
    }
    let stride = cols + 1;
    for j in 0..rows {
        for i in 0..cols {
            let a = j * stride + i;
            mesh.indices
                .extend([a, a + 1, a + stride + 1, a, a + stride + 1, a + stride]);
        }
    }
    kit::fix_winding(&mut mesh);
    let centre = Vec3::Y * DOME_BASE;
    let node = set.scene.add(
        Mesh::new(Geometry::custom(mesh), unlit(1.95).with_albedo_map(map))
            .with_name("sky")
            .with_position(centre)
            .with_cast_shadow(false),
    );
    set.probe_lit.push(node);

    // The hills the sun is setting behind: two ridges with conifer silhouettes on the nearer one.
    let mut rng = Rng::new(77);
    for (distance, top, rough, tint) in [
        (
            DISTANCE - 0.6,
            HORIZON - 0.005,
            0.032,
            [0.11_f32, 0.075, 0.095],
        ),
        (DISTANCE - 1.2, HORIZON - 0.045, 0.052, [0.028, 0.022, 0.03]),
    ] {
        const COLUMNS: u16 = 360;
        let phases = [
            rng.range(0.0, TAU),
            rng.range(0.0, TAU),
            rng.range(0.0, TAU),
        ];
        let mut ridge = MeshData::new(Vec::new(), Vec::new());
        for i in 0..=COLUMNS {
            let offset = (f32::from(i) / f32::from(COLUMNS) - 0.5) * 2.0 * SPAN;
            let swell = (offset * 3.1 + phases[0]).sin() * 0.5
                + (offset * 7.3 + phases[1]).sin() * 0.3
                + (offset * 17.0 + phases[2]).sin() * 0.12;
            // Treetops: sharper conifer and rounded crowns along the crest.
            let crown = |k: f32, p: f32| (offset * k + p).sin().abs().powf(0.55);
            let trees = (crown(140.0, phases[0]) * 0.5
                + crown(310.0, phases[1]) * 0.35
                + crown(77.0, phases[2]) * 0.4)
                * rough
                * 0.36;
            let crest = top + swell * rough + trees;
            for elevation in [-0.2, crest] {
                let p = on_sky(offset, elevation, distance);
                ridge.vertices.push(Vertex::new(
                    p.to_array(),
                    (-p.normalize()).to_array(),
                    [0.0, 0.0],
                ));
            }
        }
        for i in 0..COLUMNS {
            let a = i * 2;
            ridge.indices.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
        }
        kit::fix_winding(&mut ridge);
        let node = set.scene.add(
            Mesh::new(
                Geometry::custom(ridge),
                // Distant dusk ridges: cooler plum-blue shadow hazed by the sunset.
                StandardMaterial::new(tint, 0.0, 1.0)
                    .with_emissive(-1.0)
                    .with_double_sided(true),
            )
            .with_name("ridge")
            .with_position(centre)
            .with_cast_shadow(false),
        );
        set.probe_lit.push(node);
    }
    Ok(())
}

/// The sun's disc, the glare round it and the glow where its light wraps the slit's edges.
fn sun(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let glow = set
        .ctx
        .texture(&mut set.scene, "glow.jpg", TexKind::Color)?;
    let centre = Vec3::Y * DOME_BASE;
    let at = centre + on_sky(DISC.0, DISC.1, DISTANCE - 2.0);
    let facing = |from: Vec3, to: Vec3| Quat::from_rotation_arc(Vec3::Y, (to - from).normalize());
    let mut disc = Batch::new();
    disc.at(
        &cylinder_mesh(0.3, 0.3, 0.01, 40, false),
        at,
        facing(at, centre),
    );
    // Far brighter than white, so the bloom takes it.
    set.overlay(
        disc,
        StandardMaterial::new([220.0, 180.0, 110.0], 0.0, 1.0).with_emissive(-1.0),
        "sun",
    );

    let additive = |strength: f32| {
        unlit(strength)
            .with_albedo_map(glow)
            .additive()
            .with_depth_write(false)
            .with_double_sided(true)
    };
    let mut glare = Batch::new();
    let near = centre + on_sky(DISC.0, DISC.1, DISTANCE - 2.4);
    glare.at(&kit::card(16.0, 16.0), near, facing(near, centre));
    glare.at(&kit::card(4.5, 4.5), near, facing(near, centre));
    set.overlay(glare, additive(1.7), "sun-glare");

    // The haze in the slit itself, lit from behind: it spills over the frame and the stone.
    let mut wrap = Batch::new();
    // The flare as the opening view has it, across the slit's edge.
    let from = super::SPAWN_EYE;
    let flare = from + (at - from).normalize() * 7.6;
    wrap.at(&kit::card(1.7, 1.7), flare, facing(flare, from));
    let slit = centre + on_sky(-0.04, 0.34, DOME_RADIUS + 0.05);
    let inward = Vec3::new(1.6, 1.6, -2.2);
    wrap.at(&kit::card(2.4, 2.4), slit, facing(slit, inward));
    set.overlay(wrap, additive(0.28), "slit-glow");
    Ok(())
}

/// The sunbeam in the dusty air: a few additive sheets hung in the light's path from the slit
/// down to where it lands. They are soft at the edges and fade along their length.
fn beam(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let map = set
        .ctx
        .texture(&mut set.scene, "beam.jpg", TexKind::Color)?;
    let along = dir(SLIT_ANGLE);
    let across = dir(SLIT_ANGLE + FRAC_PI_2);
    let sun = sun_dir();
    let (cos, sin) = (sun.dot(along), sun.y);
    let (from, to) = (0.1_f32, 1.3_f32);
    let (columns, rows) = (28u16, 10u16);
    let mut sheets = Batch::new();
    for offset in [-0.4_f32, -0.02, 0.36] {
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        for i in 0..=columns {
            let u = i as f32 / columns as f32;
            let theta = from + (to - from) * u;
            let start = Vec3::Y * (DOME_BASE + DOME_RADIUS * theta.sin())
                + along * (DOME_RADIUS * theta.cos());
            // The ray ends on the floor or on the far wall, whichever comes first.
            let to_floor = start.y / sin;
            let to_wall = (DOME_RADIUS * theta.cos() + ROOM_RADIUS - 0.05) / cos;
            let length = to_floor.min(to_wall);
            for j in 0..=rows {
                let t = length * j as f32 / rows as f32;
                let p = start - sun * t + across * offset;
                mesh.vertices.push(Vertex::new(
                    p.to_array(),
                    across.to_array(),
                    [u, 0.999 * t / length],
                ));
            }
        }
        let stride = rows + 1;
        for i in 0..columns {
            for j in 0..rows {
                let a = i * stride + j;
                mesh.indices
                    .extend([a, a + 1, a + stride + 1, a, a + stride + 1, a + stride]);
            }
        }
        sheets.at(&mesh, Vec3::ZERO, Quat::IDENTITY);
    }
    set.overlay(
        sheets,
        // A negative emissive strength draws the texture unlit; golden-hour amber contrast
        // keeps the riveted dome ribs behind the beam crisp while warming the shaft core.
        StandardMaterial::new([0.42, 0.33, 0.22], 0.0, 1.0)
            .with_albedo_map(map)
            .with_emissive(-1.0)
            .additive()
            .with_depth_write(false)
            .with_double_sided(true),
        "sunbeam",
    );

    // Subtle golden dust motes suspended in the sunbeam volume.
    let glow = set
        .ctx
        .texture(&mut set.scene, "glow.jpg", TexKind::Color)?;
    let mut motes = Batch::new();
    let mut rng = Rng::new(313);
    let facing = |from: Vec3, to: Vec3| Quat::from_rotation_arc(Vec3::Y, (to - from).normalize());
    for _ in 0..110 {
        let theta = rng.range(0.18, 1.15);
        let start =
            Vec3::Y * (DOME_BASE + DOME_RADIUS * theta.sin()) + along * (DOME_RADIUS * theta.cos());
        let to_floor = start.y / sin;
        let to_wall = (DOME_RADIUS * theta.cos() + ROOM_RADIUS - 0.2) / cos;
        let length = to_floor.min(to_wall);
        let t = rng.range(0.08, 0.92) * length;
        let p = start - sun * t + across * rng.jitter(0.65);
        let size = rng.range(0.014, 0.036);
        motes.at(&kit::card(size, size), p, facing(p, super::SPAWN_EYE));
    }
    set.overlay(
        motes,
        unlit(1.05)
            .with_color_hex(0xffcc7c)
            .with_albedo_map(glow)
            .additive()
            .with_depth_write(false)
            .with_double_sided(true),
        "sun-motes",
    );
    Ok(())
}

/// Builds the sky, the sun and the beam.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    backdrop(set)?;
    sun(set)?;
    beam(set)
}

/// The beam past the pier in the middle of the room. Uniform 0 = its tint, 1 = how far from the
/// middle and over which height nothing of it is left, and where all of it is there.
const BEAM_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let r = model.custom[1];
    let beside = smoothstep(r.x, r.y, length(p.xz));
    let there = max(beside, smoothstep(r.z, r.w, p.y));
    let dust = textureSample(tex0, tex_sampler, in.uv).rgb;
    return vec4<f32>(dust * model.custom[0].rgb * there, 1.0);
}
"#;

/// Thins the sunbeam out towards the telescope's pier, which would cut its sheets off in straight
/// lines.
pub(super) fn clear_of_the_pier(scene: &mut Scene) {
    for node in crate::interact::kit::find(scene, "sunbeam") {
        let Some(mesh) = scene.mesh_mut(node) else {
            continue;
        };
        let own = mesh.material;
        let Some(map) = own.albedo_map else { continue };
        let [r, g, b] = own.color;
        mesh.shader = Some(
            ShaderMaterial::from_fragment(BEAM_WGSL)
                .with_uniform(0, [r, g, b, 1.0])
                .with_uniform(1, [0.45, 1.25, 2.1, 3.2])
                .with_texture(0, map)
                .additive()
                .with_depth_write(false)
                .with_double_sided(true),
        );
    }
}
