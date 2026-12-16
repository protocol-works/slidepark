//! What thirty years have left in the tube: curled leaves washed up along the stream and in
//! drifts behind every rib.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1};
use super::super::rail::Rail;
use super::parts::{frame, outward};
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

/// Scatters fallen leaves through the tube: drifts fetched up against the upstream face of
/// every rib, more under broken panels and in open flumes, and strays along the stream.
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
    let shade = scene.add_texture(Texture2D::from_linear_rgba8(1, 1, vec![170, 170, 170, 255]));
    let material = StandardMaterial::new([1.5, 1.25, 0.85], 0.0, 0.55)
        .with_ao_map(shade)
        .with_albedo_map(register(scene, &texture))
        .with_alpha_cutoff(0.5)
        .with_alpha_to_coverage(true)
        .with_double_sided(true);

    let mut leaves = Batch::new();
    for (index, form) in forms.iter().enumerate() {
        if *form == Form::Sleeve {
            continue;
        }
        let from = index as f32 * step;
        // How much has collected here: wind and broken panels let more in.
        let share = match form {
            Form::Open => 3.2,
            Form::Cracked => 2.2,
            _ => 1.0,
        };
        let count = (step * 16.0 * style.litter * share) as u32;
        for k in 0..count {
            let seed = index as u32 * 977 + k;
            let pick = hash1(seed, 21);
            let spread = hash1(seed, 22) * 2.0 - 1.0;
            // A drift against the rib at the section's downstream end, banked up either side of
            // the stream; or a stray anywhere along it.
            let (s, phi) = if pick < 0.7 {
                let back = hash1(seed, 27).powf(2.2) * 0.7;
                let bank = 0.42 + spread.abs().powf(1.6) * (0.75 - back * 0.5);
                (from + step - 0.07 - back, spread.signum() * bank)
            } else {
                let reach = if *form == Form::Closed { 0.35 } else { 1.15 };
                (
                    from + hash1(seed, 26) * step,
                    spread.signum() * (0.42 + spread.abs().powf(1.8) * reach),
                )
            };
            let (center, right, up) = frame(rail, s);
            let out = outward(right, up, phi);
            // Leaves in a drift lie on one another.
            let pile = if pick < 0.7 {
                hash1(seed, 29) * 0.012
            } else {
                0.0
            };
            let at = center + out * (style.radius - 0.005 - pile);
            let heading = Quat::from_axis_angle(out, hash1(seed, 23) * TAU) * rail.tangent(s);
            let size = 0.034 + 0.04 * hash1(seed, 24).powi(2);
            let curl = size * (0.1 + 0.4 * hash1(seed, 28));
            leaf(
                &mut leaves,
                at,
                out,
                heading,
                size,
                curl,
                (hash1(seed, 25) * 16.0) as u32 % 16,
            );
        }
    }
    add_batch(scene, leaves, material, "tube-leaves", false);

    // Twigs and bits of branch, mostly where the roof is gone, lying along the flow.
    let mut twigs = Batch::new();
    for (index, form) in forms.iter().enumerate() {
        let count = match form {
            Form::Open => (step * 2.2 * style.litter) as u32,
            Form::Cracked => 2,
            _ => 0,
        };
        for k in 0..count {
            let seed = index as u32 * 613 + k;
            let s = (index as f32 + hash1(seed, 51)) * step;
            let side = if hash1(seed, 52) < 0.5 { -1.0 } else { 1.0 };
            let phi = side * (0.42 + hash1(seed, 53).powi(2) * 0.8);
            let (center, right, up) = frame(rail, s);
            let out = outward(right, up, phi);
            let at = center + out * (style.radius - 0.009);
            let heading =
                Quat::from_axis_angle(out, (hash1(seed, 54) - 0.5) * 1.4) * rail.tangent(s);
            let half = heading * (0.05 + 0.14 * hash1(seed, 55));
            let thick = 0.0025 + 0.004 * hash1(seed, 56);
            twigs.rod(at - half, at + half, thick, 5);
            // A side shoot on some.
            if hash1(seed, 57) < 0.5 {
                let shoot = Quat::from_axis_angle(out, 0.7) * half * 0.6;
                twigs.rod(at, at + shoot, thick * 0.7, 4);
            }
        }
    }
    let bark = StandardMaterial::new([0.16, 0.12, 0.08], 0.0, 0.9).with_ao_map(shade);
    add_batch(scene, twigs, bark, "tube-twigs", false);
    Ok(())
}
