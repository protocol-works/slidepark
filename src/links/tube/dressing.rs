//! What thirty years have left in the tube: curled leaves washed up along the stream and
//! behind every rib, mats of leaf mould, and the steel plates riveted over the worst cracks.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1};
use super::super::rail::Rail;
use super::parts::{frame, outward, strip};
use super::{Form, TubeStyle};
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// One leaf lying on the wall at `at`: a small sheet curled up at its edges and tip.
fn leaf(batch: &mut Batch, at: Vec3, out: Vec3, heading: Vec3, size: f32, curl: f32, cell: u32) {
    let (a, b) = (heading * size, heading.cross(out) * size * 0.62);
    let (u0, v0) = ((cell % 4) as f32 * 0.25, (cell / 4) as f32 * 0.25);
    // A 3 x 3 grid of points; the rim lifts off the wall.
    let point = |i: usize, j: usize| {
        let (x, y) = (i as f32 - 1.0, j as f32 - 1.0);
        let lift = curl * (0.35 * x * x + y * y) + 0.0015;
        (
            at + a * x + b * y - out * lift,
            [u0 + 0.25 * (0.5 + 0.5 * x), v0 + 0.25 * (0.5 + 0.5 * y)],
            (-out + (a * x * 0.6 + b * y) * (curl / size.max(1e-3)) * 0.5).normalize_or(-out),
        )
    };
    for i in 0..2 {
        for j in 0..2 {
            let corners = [
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            ];
            batch.quad_n(
                corners.map(|c| c.0),
                corners.map(|c| c.1),
                corners.map(|c| c.2),
                -out,
            );
        }
    }
}

/// A mat lying on the wall between `span.0` and `span.1` metres along the tube, centred `phi`
/// round from the bottom and `half_width` either side, with its texture laid over it once.
fn mat(batch: &mut Batch, rail: &Rail, span: (f32, f32), radius: f32, phi: f32, half_width: f32) {
    const STEPS: u32 = 4;
    let spread = half_width / radius;
    let edge = |t: f32, side: f32| {
        let (center, right, up) = frame(rail, span.0 + (span.1 - span.0) * t);
        let out = outward(right, up, phi + side * spread);
        (center + out * radius, -out)
    };
    for i in 0..STEPS {
        let (a, b) = (i as f32 / STEPS as f32, (i + 1) as f32 / STEPS as f32);
        let corners = [edge(a, -1.0), edge(a, 1.0), edge(b, 1.0), edge(b, -1.0)];
        batch.quad_n(
            corners.map(|c| c.0),
            [[a, 0.0], [a, 1.0], [b, 1.0], [b, 0.0]],
            corners.map(|c| c.1),
            corners[0].1,
        );
    }
}

/// Scatters leaves and leaf mould through the tube: along the edges of the stream, and in
/// drifts on the upstream side of every rib.
pub(super) fn add_litter(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    style: &TubeStyle,
    forms: &[Form],
    step: f32,
) -> BuildResult<()> {
    let texture = ctx
        .assets
        .texture("links/tube_leaves_albedo.png", TexKind::Color)?;
    // Down in the bottom of the tube, little of the sky reaches the litter.
    let shade = scene.add_texture(Texture2D::from_linear_rgba8(1, 1, vec![110, 110, 110, 255]));
    let leaves_material = StandardMaterial::new([0.42, 0.4, 0.36], 0.0, 0.5)
        .with_ao_map(shade)
        .with_albedo_map(register(scene, &texture))
        .with_alpha_cutoff(0.5)
        .with_double_sided(true);
    let texture = ctx
        .assets
        .texture("links/tube_litter_albedo.png", TexKind::Color)?;
    let mould_material = StandardMaterial::new([0.2, 0.17, 0.13], 0.0, 0.85)
        .with_ao_map(shade)
        .with_albedo_map(register(scene, &texture))
        .with_alpha_cutoff(0.42);

    let form_at = |s: f32| {
        forms
            .get((s / step).max(0.0) as usize)
            .copied()
            .unwrap_or(Form::Sleeve)
    };
    let mut leaves = Batch::new();
    let mut mould = Batch::new();
    let per_metre = 14.0 * style.litter;
    let count = (rail.length() * per_metre) as u32;
    for i in 0..count {
        let pick = hash1(i, 21);
        // Where along the tube: most leaves have fetched up against the next rib.
        let s = if pick < 0.6 {
            let joint = ((hash1(i, 26) * forms.len() as f32) as usize).max(1) as f32 * step;
            joint - 0.06 - hash1(i, 27).powi(2) * 0.55
        } else {
            hash1(i, 26) * rail.length()
        };
        let form = form_at(s);
        if form == Form::Sleeve || s <= 0.0 || s >= rail.length() {
            continue;
        }
        // Where round it: the stream's edge, or anywhere low in an open flume.
        let spread = hash1(i, 22) * 2.0 - 1.0;
        let reach = if form == Form::Open && i % 2 == 0 {
            1.2
        } else {
            0.3
        };
        let phi = spread.signum() * (0.5 + spread.abs().powf(1.8) * reach);
        let (center, right, up) = frame(rail, s);
        let out = outward(right, up, phi);
        let at = center + out * (style.radius - 0.004);
        let heading = Quat::from_axis_angle(out, hash1(i, 23) * TAU) * rail.tangent(s);
        let size = 0.02 + 0.02 * hash1(i, 24);
        let curl = size * (0.1 + 0.35 * hash1(i, 28));
        leaf(
            &mut leaves,
            at,
            out,
            heading,
            size,
            curl,
            (hash1(i, 25) * 16.0) as u32 % 16,
        );
    }
    // Mats of leaf mould behind most ribs, either side of the stream.
    for (i, form) in forms.iter().enumerate().skip(1) {
        if *form == Form::Sleeve {
            continue;
        }
        let joint = i as f32 * step;
        for (k, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            let seed = (i * 2 + k) as u32;
            if hash1(seed, 41) > 0.3 * style.litter {
                continue;
            }
            let long = 0.2 + 0.4 * hash1(seed, 42);
            let wide = 0.07 + 0.09 * hash1(seed, 43);
            let phi = side * (0.56 + wide / style.radius + 0.08 * hash1(seed, 44));
            mat(
                &mut mould,
                rail,
                ((joint - 0.05 - long).max(0.0), joint - 0.05),
                style.radius - 0.005,
                phi,
                wide,
            );
        }
    }
    add_batch(scene, leaves, leaves_material, "tube-leaves", false);
    add_batch(scene, mould, mould_material, "tube-mould", false);
    Ok(())
}

/// Rivets a steel plate over the inside of the wall in some of the closed sections.
pub(super) fn add_patches(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    style: &TubeStyle,
    forms: &[Form],
    step: f32,
) -> BuildResult<()> {
    if style.patches <= 0.0 {
        return Ok(());
    }
    let mut plates = Batch::new();
    let mut rivets = Vec::new();
    for (i, form) in forms.iter().enumerate() {
        let seed = i as u32;
        if *form != Form::Closed || hash1(seed, 61) > style.patches {
            continue;
        }
        let from = i as f32 * step + 0.25 + 0.9 * hash1(seed, 62);
        let long = 0.35 + 0.4 * hash1(seed, 63);
        let to = (from + long).min((i + 1) as f32 * step - 0.15);
        let half = 0.13 + 0.1 * hash1(seed, 64);
        let side = if hash1(seed, 65) < 0.5 { -1.0 } else { 1.0 };
        let phi = side * (0.95 + 1.3 * hash1(seed, 66));
        let radius = style.radius - 0.012;
        strip(&mut plates, rail, from, to, radius, phi, half, true);
        // Rivets round the edge, every nine centimetres or so.
        let spread = (half - 0.03) / radius;
        let rivet = |s: f32, at: f32| {
            let (center, right, up) = frame(rail, s);
            let out = outward(right, up, phi + at);
            // The plate is flat across, so it stands proud of the wall in the middle.
            let sag = radius * (1.0 - (spread.cos() / at.cos()).min(1.0)) + 0.004;
            Mat4::from_rotation_translation(
                Quat::from_rotation_arc(Vec3::Y, -out),
                center + out * (radius - sag),
            )
        };
        let along = ((to - from - 0.06) / 0.09).ceil().max(1.0) as u32;
        for j in 0..=along {
            let s = from + 0.03 + (to - from - 0.06) * j as f32 / along as f32;
            rivets.push(rivet(s, -spread));
            rivets.push(rivet(s, spread));
        }
        let across = ((2.0 * half - 0.06) / 0.09).ceil().max(1.0) as u32;
        for j in 1..across {
            let at = -spread + 2.0 * spread * j as f32 / across as f32;
            rivets.push(rivet(from + 0.03, at));
            rivets.push(rivet(to - 0.03, at));
        }
    }
    let mut steel = ctx.material(scene, "rust_steel", 0.7)?.with_metallic(0.15);
    steel.color = [1.5, 1.45, 1.35];
    add_batch(scene, plates, steel, "tube-plates", false);
    if !rivets.is_empty() {
        scene.add_instanced_mesh(
            InstancedMesh::from_matrices(
                CylinderGeometry::new(0.007, 0.012, 0.009, 8),
                StandardMaterial::from_hex(0x5a4a40)
                    .with_metallic(0.9)
                    .with_roughness(0.5),
                rivets,
            )
            .with_name("tube-rivets")
            .with_pickable(false)
            .with_cast_shadow(false),
        );
    }
    Ok(())
}
