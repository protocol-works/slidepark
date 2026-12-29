//! The dome: a skin of painted plates in gores between ribs, lap straps, rivets and the open
//! slit with its frame. The slit has parallel sides and runs from a sill to the zenith.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::kit::{self, Batch, Rng};
use super::{AROUND, DOME_BASE, DOME_RADIUS, SLIT_ANGLE, SLIT_WIDTH, Set, dir};
use crate::script::wrap_angle;
use crate::zone::BuildResult;

/// Rings of plates from the equator to the zenith.
const UP: u32 = 20;
/// The slit is open above this ring.
const SILL: u32 = 1;
/// Columns per gore (the plates between two ribs).
const GORE: u32 = 4;
/// Rings per plate.
const PLATE: u32 = 4;

fn elevation(k: u32) -> f32 {
    k as f32 / UP as f32 * FRAC_PI_2
}

/// Half the angle the slit takes up at `elevation`, seen from the dome's axis.
fn slit_half_angle(elevation: f32) -> f32 {
    let reach = DOME_RADIUS * elevation.cos();
    if reach <= SLIT_WIDTH * 0.5 {
        FRAC_PI_2
    } else {
        (SLIT_WIDTH * 0.5 / reach).asin()
    }
}

/// The unit vector at `angle` around and `elevation` up the dome.
fn sphere(angle: f32, elevation: f32) -> Vec3 {
    dir(angle) * elevation.cos() + Vec3::Y * elevation.sin()
}

/// Distance of a dome point from the vertical plane through the middle of the slit, or a large
/// number on the half of the dome away from the slit.
fn slit_clearance(angle: f32, elevation: f32) -> f32 {
    let phi = wrap_angle(angle - SLIT_ANGLE);
    if phi.abs() >= FRAC_PI_2 {
        return f32::MAX;
    }
    DOME_RADIUS * elevation.cos() * phi.sin().abs()
}

/// The inner skin in two halves (each has its own unwrapped texture: `u` runs half way round
/// from the rib beside the slit, `v` down from the crown) and, a little outside them, the
/// outward-facing skin that casts the shadow.
fn skins() -> ([MeshData; 2], MeshData) {
    let mut halves = [
        MeshData::new(Vec::new(), Vec::new()),
        MeshData::new(Vec::new(), Vec::new()),
    ];
    let mut outer = MeshData::new(Vec::new(), Vec::new());
    for k in 0..UP {
        for i in 0..AROUND {
            let open = k >= SILL;
            let inner = &mut halves[usize::from(i < AROUND / 2)];
            // Columns either side of the slit are pulled back to its edge.
            let column = |i: u32, k: u32| {
                let angle = i as f32 / AROUND as f32 * TAU;
                let e = elevation(k);
                let phi = wrap_angle(angle - SLIT_ANGLE);
                let half = slit_half_angle(e);
                if open && phi.abs() < half {
                    (SLIT_ANGLE + half.copysign(phi), e, phi)
                } else {
                    (angle, e, phi)
                }
            };
            let corners = [
                column(i, k),
                column(i + 1, k),
                column(i + 1, k + 1),
                column(i, k + 1),
            ];
            // A quad whose two columns were pulled to opposite edges would span the slit.
            let spans = |a: (f32, f32, f32), b: (f32, f32, f32)| {
                open && a.2 * b.2 < 0.0 && a.2.abs() < 1.0 && b.2.abs() < 1.0
            };
            if spans(corners[0], corners[1]) || spans(corners[3], corners[2]) {
                continue;
            }
            let points = corners.map(|(angle, e, _)| sphere(angle, e));
            let area = (points[1] - points[0])
                .cross(points[2] - points[0])
                .length()
                + (points[2] - points[0])
                    .cross(points[3] - points[0])
                    .length();
            if area < 1e-6 {
                continue;
            }
            let base = inner.vertices.len() as u16;
            for (p, (angle, e, _)) in points.iter().zip(corners) {
                let u = wrap_angle(angle - PI).abs() / PI;
                let v = 1.0 - e / FRAC_PI_2;
                inner.vertices.push(Vertex::new(
                    (*p * DOME_RADIUS).to_array(),
                    (-*p).to_array(),
                    [u, v],
                ));
                outer.vertices.push(Vertex::new(
                    (*p * (DOME_RADIUS + 0.08)).to_array(),
                    p.to_array(),
                    [0.0, 0.0],
                ));
            }
            let outer_base = outer.vertices.len() as u16 - 4;
            inner
                .indices
                .extend([0u16, 1, 2, 0, 2, 3].map(|n| base + n));
            outer
                .indices
                .extend([0u16, 1, 2, 0, 2, 3].map(|n| outer_base + n));
        }
    }
    for half in &mut halves {
        kit::fix_winding(half);
    }
    kit::fix_winding(&mut outer);
    (halves, outer)
}

/// A small domed rivet head standing on `+Y`.
fn rivet_head() -> MeshData {
    lathe_mesh(
        &[
            Vec2::new(0.016, 0.0),
            Vec2::new(0.014, 0.006),
            Vec2::new(0.008, 0.011),
            Vec2::new(0.0, 0.0125),
        ],
        &LatheOptions::new(6),
    )
}

/// Builds the dome.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let centre = Vec3::Y * DOME_BASE;
    let (halves, outer) = skins();
    for (half, name) in halves.into_iter().zip(["domea", "domeb"]) {
        let material = set
            .ctx
            .material(&mut set.scene, name, 1.0)?
            .with_metallic(0.25)
            .with_roughness(0.78)
            .with_normal_scale(0.6);
        set.scene.add(
            Mesh::new(Geometry::custom(half), material)
                .with_name("dome")
                .with_position(centre),
        );
    }
    let hidden = set.scene.add(
        Mesh::new(
            Geometry::custom(outer),
            StandardMaterial::from_hex(0x3a3a3a).with_roughness(1.0),
        )
        .with_name("dome-outside")
        .with_position(centre),
    );
    set.probe_lit.push(hidden);

    let mut frame = Batch::new();
    let mut rivets: Vec<Mat4> = Vec::new();
    let mut rng = Rng::new(5);
    let mut rivet = |on: Vec3, rng: &mut Rng| {
        // Now and then a rivet has gone.
        if rng.unit() < 0.04 {
            return;
        }
        let inward = -on.normalize();
        rivets.push(Mat4::from_scale_rotation_translation(
            Vec3::splat(rng.range(0.9, 1.15)),
            Quat::from_rotation_arc(Vec3::Y, inward),
            centre + on,
        ));
    };

    // Ribs on the gore joints, cut short where they would cross the slit.
    let steps = UP * 2;
    for gore in 0..AROUND / GORE {
        let angle = (gore * GORE) as f32 / AROUND as f32 * TAU;
        let tangent = dir(angle + FRAC_PI_2);
        for s in 0..steps - 1 {
            let (e0, e1) = (
                s as f32 / steps as f32 * FRAC_PI_2,
                (s + 1) as f32 / steps as f32 * FRAC_PI_2,
            );
            let mid = (e0 + e1) * 0.5;
            // Every other rib stops at the last strap so the crown is not a tangle.
            if s >= if gore % 2 == 0 { steps - 4 } else { steps - 8 } {
                continue;
            }
            if mid > elevation(SILL) && slit_clearance(angle, mid) < SLIT_WIDTH * 0.5 + 0.2 {
                continue;
            }
            let radius = DOME_RADIUS - 0.055;
            let (a, b) = (sphere(angle, e0) * radius, sphere(angle, e1) * radius);
            frame.bar(centre + a, centre + b, 0.06, 0.11, sphere(angle, mid));
            // The rib's flange, riveted to the plates either side.
            let flange = DOME_RADIUS - 0.006;
            let (a, b) = (sphere(angle, e0) * flange, sphere(angle, e1) * flange);
            frame.bar(centre + a, centre + b, 0.16, 0.012, sphere(angle, mid));
            // Riveted knee-brace gusset where each rib meets the ring girder.
            if s == 0 {
                let foot = centre + sphere(angle, e0) * (DOME_RADIUS - 0.13);
                let upper = centre + sphere(angle, e1 * 1.15) * (DOME_RADIUS - 0.08);
                frame.bar(foot, upper, 0.032, 0.12, sphere(angle, mid));
            }
            for side in [-1.0, 1.0] {
                let on = sphere(angle, mid) * (DOME_RADIUS - 0.012) + tangent * (side * 0.058);
                rivet(on, &mut rng);
            }
        }
    }

    // Lap straps where one ring of plates meets the next.
    for ring in (PLATE..UP).step_by(PLATE as usize) {
        let e = elevation(ring);
        let half = slit_half_angle(e) + 0.2 / (DOME_RADIUS * e.cos());
        let (inside, face) = (DOME_RADIUS - 0.001, DOME_RADIUS - 0.011);
        let d = 0.045 / DOME_RADIUS;
        let at = |radius: f32, e: f32| (radius * e.cos(), radius * e.sin());
        let strap = kit::lathe_arc(
            &[
                at(inside, e + d),
                at(face, e + d),
                at(face, e - d),
                at(inside, e - d),
            ],
            AROUND,
            SLIT_ANGLE + half,
            TAU - 2.0 * half,
        );
        frame.at(&strap, centre, Quat::IDENTITY);
        let count = (DOME_RADIUS * e.cos() * (TAU - 2.0 * half) / 0.13) as u32;
        for n in 0..count {
            let angle = SLIT_ANGLE + half + (n as f32 + 0.5) / count as f32 * (TAU - 2.0 * half);
            rivet(sphere(angle, e) * (face - 0.001), &mut rng);
        }
    }

    // The slit's frame: an arched girder along each edge, a sill beam and a head beam.
    let across = dir(SLIT_ANGLE + FRAC_PI_2);
    let along = dir(SLIT_ANGLE);
    let reach = (DOME_RADIUS * DOME_RADIUS - SLIT_WIDTH * SLIT_WIDTH * 0.25).sqrt() - 0.07;
    let edge = |side: f32, theta: f32| {
        centre
            + along * (reach * theta.cos())
            + Vec3::Y * (reach * theta.sin())
            + across * (side * (SLIT_WIDTH * 0.5 + 0.05))
    };
    let (from, to) = (elevation(SILL) - 0.02, FRAC_PI_2 + 0.02);
    let arcs = 44;
    for side in [-1.0, 1.0] {
        for s in 0..arcs {
            let (t0, t1) = (
                from + (to - from) * s as f32 / arcs as f32,
                from + (to - from) * (s + 1) as f32 / arcs as f32,
            );
            let (a, b) = (edge(side, t0), edge(side, t1));
            let out = (along * t0.cos() + Vec3::Y * t0.sin()).normalize();
            frame.bar(a, b, 0.1, 0.2, out);
            // The shutter's guide rail standing off the girder.
            frame.bar(
                a - out * 0.13 + across * (side * 0.09),
                b - out * 0.13 + across * (side * 0.09),
                0.035,
                0.06,
                out,
            );
            let mid = (a + b) * 0.5 - centre;
            rivet(mid - out * 0.085 + across * (side * 0.03), &mut rng);
        }
    }
    for theta in [from, to] {
        let out = along * theta.cos() + Vec3::Y * theta.sin();
        frame.bar(edge(-1.0, theta), edge(1.0, theta), 0.14, 0.22, out);
    }
    // Dome shutter hoisting gear: horizontal sill drive shaft, four grooved pulley sheaves
    // flanking the slit guide rails, hoist cables, and a hanging pull-chain loop on the left.
    let sill_out = along * from.cos() + Vec3::Y * from.sin();
    let shaft_l = edge(-1.0, from) - sill_out * 0.14;
    let shaft_r = edge(1.0, from) - sill_out * 0.14;
    frame.rod(shaft_l, shaft_r, 0.022, 10);
    let sheave = kit::lathe(
        &[
            (0.0, -0.026),
            (0.088, -0.026),
            (0.094, -0.020),
            (0.072, -0.008),
            (0.072, 0.008),
            (0.094, 0.020),
            (0.088, 0.026),
            (0.0, 0.026),
        ],
        18,
    );
    let axle_rot = Quat::from_rotation_arc(Vec3::Y, across);
    for side in [-1.0_f32, 1.0] {
        let low_t = from + 0.07;
        let high_t = from + 0.52;
        let low_out = (along * low_t.cos() + Vec3::Y * low_t.sin()).normalize();
        let high_out = (along * high_t.cos() + Vec3::Y * high_t.sin()).normalize();
        let low_p = edge(side, low_t) - low_out * 0.16 + across * (side * 0.04);
        let high_p = edge(side, high_t) - high_out * 0.16 + across * (side * 0.04);
        for (p, out) in [(low_p, low_out), (high_p, high_out)] {
            frame.at(&sheave, p, axle_rot);
            frame.bar(p + out * 0.14, p, 0.036, 0.08, across);
        }
        // Hoist cable running between lower and upper sheaves along the guide rail.
        let cable_pts: Vec<Vec3> = (0..=8)
            .map(|k| {
                let t = low_t + (high_t - low_t) * k as f32 / 8.0;
                let out = (along * t.cos() + Vec3::Y * t.sin()).normalize();
                edge(side, t) - out * 0.21 + across * (side * 0.04)
            })
            .collect();
        frame.at(
            &kit::pipe(&cable_pts, 0.008, 6, false),
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    }
    // Hanging shutter pull-chain loop descending from the left lower sheave toward a wall cleat
    // just below the cornice (well above player head height).
    let chain_top = edge(-1.0, from + 0.07)
        - (along * (from + 0.07).cos() + Vec3::Y * (from + 0.07).sin()).normalize() * 0.18
        - across * 0.06;
    let chain_mid = chain_top.with_y(2.85) - along * 0.08;
    let chain_bot = chain_top.with_y(2.38) - along * 0.02;
    let loop_pts = [
        chain_top + across * 0.055,
        chain_mid + across * 0.045,
        chain_bot,
        chain_mid - across * 0.045,
        chain_top - across * 0.055,
    ];
    frame.at(
        &kit::pipe(&loop_pts, 0.009, 6, false),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    set.solid(
        frame,
        set.mats
            .dome
            .with_color_hex(0x5a4a40)
            .with_uv_scale(0.9, 0.9),
        "dome-frame",
    );

    set.scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            Geometry::custom(rivet_head()),
            set.mats.rust.with_color_hex(0xb0a8a0),
            rivets,
        )
        .with_name("dome-rivets")
        .with_cast_shadow(false),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slit_is_open_and_parallel_sided() {
        let (halves, outer) = skins();
        assert_eq!(
            halves[0].vertices.len() + halves[1].vertices.len(),
            outer.vertices.len()
        );
        let across = dir(SLIT_ANGLE + FRAC_PI_2);
        let along = dir(SLIT_ANGLE);
        for inner in &halves {
            for tri in inner.indices.as_chunks::<3>().0 {
                let p = |i: u16| Vec3::from(inner.vertices[i as usize].pos);
                let c = (p(tri[0]) + p(tri[1]) + p(tri[2])) / 3.0;
                let above_sill = c.y > DOME_RADIUS * elevation(SILL + 1).sin();
                // The last two rings taper in to close the slit's head at the crown.
                let below_head = c.y < DOME_RADIUS * elevation(UP - 2).sin();
                if above_sill && below_head && c.dot(along) > 0.05 {
                    // The frame's girders cover the first 0.1 m inside each edge.
                    assert!(
                        c.dot(across).abs() > SLIT_WIDTH * 0.5 - 0.1,
                        "plate inside the slit at {c}"
                    );
                }
                // Plates face the room (slivers at the slit's edge have no facing to speak of).
                let n = (p(tri[1]) - p(tri[0])).cross(p(tri[2]) - p(tri[0]));
                assert!(n.dot(c) < 1e-4, "plate at {c} faces outwards");
            }
        }
    }
}
