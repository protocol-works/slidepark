//! The way out: a round portal of dressed stone through the drum, holding the mouth of a teal
//! slide tube with its steel hoops, a short pool ladder, a film of water running out over the
//! lip and the glow of the dusk through the plastic further down.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::kit::{self, Batch, Rng};
use super::shell::HOLE_RADIUS;
use super::{MOUTH_HEIGHT, ROOM_RADIUS, SLIDE_ANGLE, Set, dir, wall_point};
use crate::assets::{TexKind, register};
use crate::zone::{BuildResult, Collider, Exit};

/// Inner radius of the tube; the links use the same.
const TUBE_RADIUS: f32 = 0.85;
/// How far along the tunnel's axis, from the room's axis, the tube's lip is.
const LIP: f32 = 4.42;
/// The same for the front face of the stone portal.
const PORTAL_FACE: f32 = 4.79;

/// A length of tube wall (or a strip of it) swept along `path` between parameters `t0`, `t1`.
///
/// `arc` is the part of the circle covered, as angles from the tube's right-hand side through
/// its top; `inward` turns the surface to face the tube's axis.
fn sweep(
    path: &CatmullRomCurve3,
    (t0, t1): (f32, f32),
    radius: f32,
    arc: (f32, f32),
    sides: u32,
    inward: bool,
) -> MeshData {
    let rings = (((t1 - t0) * 40.0).ceil() as u32).max(2);
    let length: f32 = (0..64)
        .map(|k| (path.point((k + 1) as f32 / 64.0) - path.point(k as f32 / 64.0)).length())
        .sum();
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=rings {
        let t = t0 + (t1 - t0) * ring as f32 / rings as f32;
        let centre = path.point(t);
        let tangent = (path.point((t + 0.004).min(1.0)) - path.point((t - 0.004).max(0.0)))
            .normalize_or(Vec3::X);
        let right = tangent.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(tangent);
        for k in 0..=sides {
            let a = arc.0 + (arc.1 - arc.0) * k as f32 / sides as f32;
            let out = right * a.cos() + up * a.sin();
            let normal = if inward { -out } else { out };
            mesh.vertices.push(Vertex::new(
                (centre + out * radius).to_array(),
                normal.to_array(),
                [a * radius, t * length],
            ));
        }
    }
    let stride = (sides + 1) as u16;
    for ring in 0..rings as u16 {
        for k in 0..sides as u16 {
            let a = ring * stride + k;
            mesh.indices
                .extend([a, a + 1, a + stride, a + 1, a + stride + 1, a + stride]);
        }
    }
    kit::fix_winding(&mut mesh);
    mesh
}

/// Builds the slide mouth and returns the zone's exit.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<Exit> {
    let outward = dir(SLIDE_ANGLE);
    let tangent = dir(SLIDE_ANGLE + FRAC_PI_2);
    let axis = wall_point(SLIDE_ANGLE, 0.0, MOUTH_HEIGHT);
    let on_axis = |s: f32| axis + outward * s;
    let turned = Quat::from_rotation_arc(Vec3::Y, outward);

    // The portal: a ring of voussoirs standing proud of the wall, none quite flush with the next.
    let mut portal = Batch::new();
    let mut rng = Rng::new(31);
    const BLOCKS: u32 = 13;
    for k in 0..BLOCKS {
        let gap = 0.011;
        let start = k as f32 / BLOCKS as f32 * TAU + gap;
        let sweep_angle = TAU / BLOCKS as f32 - 2.0 * gap;
        let (inner, outer) = (HOLE_RADIUS - 0.03, 1.29 + rng.jitter(0.012));
        let face = PORTAL_FACE + rng.jitter(0.014);
        let block = kit::lathe_arc(
            &[
                (inner, ROOM_RADIUS + 0.3),
                (inner, face + 0.025),
                (inner + 0.025, face),
                (outer - 0.025, face),
                (outer, face + 0.025),
                (outer, ROOM_RADIUS + 0.3),
            ],
            6,
            start,
            sweep_angle,
        );
        portal.at(&block, axis, turned);
    }
    let dressed = set
        .ctx
        .material(&mut set.scene, "dressed", 1.4)?
        .with_color_hex(0xc9c6c0);
    // A two-tier bevelled dressed-stone threshold seating the round portal solidly into the floor,
    // sealing the curved wall-to-floor seam below the bottom voussoirs without a raw block edge.
    let sill_rot = Quat::from_rotation_y(-SLIDE_ANGLE);
    portal.cuboid(
        Vec3::new(0.46, 0.085, 1.88),
        on_axis(PORTAL_FACE + 0.16) - Vec3::Y * (MOUTH_HEIGHT - 0.042),
        sill_rot,
    );
    portal.cuboid(
        Vec3::new(0.38, 0.065, 1.72),
        on_axis(PORTAL_FACE + 0.18) - Vec3::Y * (MOUTH_HEIGHT - 0.105),
        sill_rot,
    );
    set.solid(portal, dressed, "portal");
    let mut joints = Batch::new();
    joints.at(
        &kit::lathe(
            &[
                (HOLE_RADIUS - 0.02, ROOM_RADIUS + 0.3),
                (HOLE_RADIUS - 0.02, PORTAL_FACE + 0.02),
                (1.27, PORTAL_FACE + 0.02),
                (1.27, ROOM_RADIUS + 0.3),
            ],
            40,
        ),
        axis,
        turned,
    );
    set.solid(
        joints,
        StandardMaterial::from_hex(0x15130f).with_roughness(1.0),
        "portal-joints",
    );
    for side in [-1.0, 1.0] {
        set.colliders.push(Collider::cuboid_yaw(
            on_axis(ROOM_RADIUS - 0.05) + tangent * (side * 1.12) - Vec3::Y * (MOUTH_HEIGHT - 0.8),
            Vec3::new(0.5, 1.6, 0.34),
            -SLIDE_ANGLE,
        ));
    }

    // The tube: out through the wall, then down and away. Further sections glow with the dusk.
    let drop = |s: f32, down: f32, across: f32| on_axis(s) - Vec3::Y * down + tangent * across;
    let path = CatmullRomCurve3::new(vec![
        drop(LIP, 0.0, 0.0),
        drop(5.4, 0.0, 0.0),
        drop(6.5, 0.12, 0.0),
        drop(7.7, 0.55, 0.3),
        drop(8.8, 1.3, 1.0),
        drop(9.6, 2.3, 2.0),
    ]);
    let grime = set
        .ctx
        .material(&mut set.scene, "plastic", 1.6)?
        .with_color_hex(0x4fb7a8);
    let plastic = grime
        .with_transmission(0.3, 1.45)
        .with_thickness(0.02)
        .with_clearcoat(0.45, 0.3)
        .with_double_sided(true);
    // Past the wall the tube is the ride's own: the same worn teal fibreglass, lit by the low
    // sun coming through its skin (baked below).
    let skin = set
        .ctx
        .assets
        .texture("links/tube_wall_teal_worn_albedo.jpg", TexKind::Color)?;
    let skin = register(&mut set.scene, &skin);
    // Drawn unlit (a negative emissive strength): the low sun is on the plastic outside and
    // comes through it, brighter round the bend where the tube leaves the tower's shadow.
    let ride = |glow: f32| {
        StandardMaterial::new([glow * 0.74, glow * 0.76, glow * 0.62], 0.0, 1.0)
            .with_albedo_map(skin)
            .with_emissive(-1.0)
            .with_double_sided(true)
    };
    let full = (0.0, TAU);
    let tube_node = set.scene.add(
        Mesh::new(
            Geometry::custom(sweep(&path, (0.0, 0.2), TUBE_RADIUS, full, 64, true)),
            plastic,
        )
        .with_name("tube"),
    );
    set.probe_lit.push(tube_node);
    // The ride's texture runs along the tube in `u` and round it from the bottom line in `v`.
    for (span, glow) in [
        ((0.2, 0.34), 0.5),
        ((0.34, 0.5), 0.8),
        ((0.5, 0.68), 1.15),
        ((0.68, 0.86), 1.5),
        ((0.86, 1.0), 1.0),
    ] {
        let mut far = sweep(
            &path,
            span,
            TUBE_RADIUS,
            (-FRAC_PI_2, TAU - FRAC_PI_2),
            64,
            true,
        );
        for v in &mut far.vertices {
            v.uv = [v.uv[1] / 2.4, (v.uv[0] / TUBE_RADIUS + FRAC_PI_2) / TAU];
        }
        let node = set.scene.add(
            Mesh::new(Geometry::custom(far), ride(glow))
                .with_name("tube-ride")
                .with_cast_shadow(false),
        );
        set.probe_lit.push(node);
    }
    // Leaves that blew in and stuck to the wet floor of the tube.
    let litter = set
        .ctx
        .texture(&mut set.scene, "leaves.png", TexKind::Color)?;
    let mut leaves = Batch::new();
    let mut rng = Rng::new(61);
    for _ in 0..46 {
        let t = rng.range(0.02, 0.6);
        let tangent = (path.point(t + 0.01) - path.point(t - 0.01)).normalize_or(outward);
        let side = tangent.cross(Vec3::Y).normalize_or(Vec3::X);
        let down = side.cross(tangent).normalize_or(Vec3::Y) * -1.0;
        let swing = rng.jitter(0.55);
        let out = down * swing.cos() + side * swing.sin();
        let size = rng.range(0.07, 0.13);
        let k = (rng.unit() * 3.999).floor();
        leaves.at(
            &kit::curled(
                size,
                size,
                [k * 0.25, 0.0, k * 0.25 + 0.25, 0.5],
                size * rng.range(0.05, 0.3),
                rng.range(0.0, TAU),
            ),
            path.point(t) + out * (TUBE_RADIUS - 0.012),
            Quat::from_rotation_arc(Vec3::Y, -out) * Quat::from_rotation_y(rng.range(0.0, TAU)),
        );
    }
    set.overlay(
        leaves,
        StandardMaterial::from_hex(0xffffff)
            .with_roughness(0.7)
            .with_albedo_map(litter)
            .with_alpha_cutoff(0.5)
            .with_alpha_to_coverage(true)
            .with_double_sided(true),
        "tube-leaves",
    );
    // Outside the wall a sleeve keeps the sun off the inside of the tube (the shadow pass only
    // sees faces turned to the light).
    let sleeve = set.scene.add(
        Mesh::new(
            Geometry::custom(sweep(
                &path,
                (0.12, 1.0),
                TUBE_RADIUS + 0.05,
                full,
                16,
                false,
            )),
            StandardMaterial::from_hex(0x0a1211).with_roughness(1.0),
        )
        .with_name("tube-sleeve"),
    );
    set.probe_lit.push(sleeve);
    let plug = set.scene.add(
        Mesh::new(
            CylinderGeometry::new(TUBE_RADIUS + 0.1, TUBE_RADIUS + 0.1, 0.05, 64),
            StandardMaterial::from_hex(0x000000).with_roughness(1.0),
        )
        .with_name("tube-plug")
        .with_position(path.point(1.0))
        .with_rotation(Quat::from_rotation_arc(
            Vec3::Y,
            (path.point(1.0) - path.point(0.97)).normalize_or(Vec3::Y),
        )),
    );
    set.probe_lit.push(plug);

    // Hoops: a bolted flange at the lip, one against the stone, and the joints further in.
    let mut hoops = Batch::new();
    let mut bolts = Batch::new();
    let hoop = |s: f32, width: f32, proud: f32| {
        kit::lathe(
            &[
                (TUBE_RADIUS - 0.012, s),
                (TUBE_RADIUS + proud, s),
                (TUBE_RADIUS + proud + 0.006, s + 0.006),
                (TUBE_RADIUS + proud + 0.006, s + width - 0.006),
                (TUBE_RADIUS + proud, s + width),
                (TUBE_RADIUS - 0.012, s + width),
                (TUBE_RADIUS - 0.012, s),
            ],
            96,
        )
    };
    hoops.at(&hoop(LIP - 0.015, 0.05, 0.075), axis, turned);
    hoops.at(&hoop(PORTAL_FACE - 0.075, 0.06, 0.11), axis, turned);
    for k in 0..18 {
        let a = (k as f32 + 0.5) / 18.0 * TAU;
        let out = tangent * a.cos() + Vec3::Y * a.sin();
        let at = on_axis(LIP - 0.02) + out * (TUBE_RADIUS + 0.045);
        bolts.at(
            &cylinder_mesh(0.016, 0.016, 0.02, 6, false),
            at,
            turned * Quat::from_rotation_y(a * 2.3),
        );
    }
    for t in [0.33, 0.52, 0.7] {
        let at = path.point(t);
        let along = (path.point(t + 0.01) - path.point(t - 0.01)).normalize_or(outward);
        let ring = kit::lathe(
            &[
                (TUBE_RADIUS, 0.04),
                (TUBE_RADIUS - 0.012, 0.03),
                (TUBE_RADIUS - 0.012, -0.03),
                (TUBE_RADIUS, -0.04),
            ],
            72,
        );
        hoops.at(&ring, at, Quat::from_rotation_arc(Vec3::Y, along));
    }
    set.detail(hoops, set.mats.steel.with_color_hex(0x8a9096), "tube-hoops");
    set.detail(bolts, set.mats.steel, "tube-bolts");

    // The pool ladder: two rails up from the floor, over the lip and down onto the tube's floor.
    let mut ladder = Batch::new();
    let half = 0.31;
    let inside = MOUTH_HEIGHT - (TUBE_RADIUS * TUBE_RADIUS - half * half).sqrt();
    for side in [-1.0, 1.0] {
        let rail = |s: f32, y: f32| on_axis(s).with_y(y) + tangent * (side * half);
        let points = [
            rail(LIP - 0.2, 0.0),
            rail(LIP - 0.2, 0.75),
            rail(LIP - 0.17, 1.02),
            rail(LIP - 0.02, 1.16),
            rail(LIP + 0.16, 1.08),
            rail(LIP + 0.24, 0.85),
            rail(LIP + 0.26, inside),
        ];
        ladder.at(
            &kit::pipe(&points, 0.021, 10, true),
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        // Floor flange.
        ladder.at(
            &cylinder_mesh(0.05, 0.05, 0.012, 12, false),
            rail(LIP - 0.2, 0.006),
            Quat::IDENTITY,
        );
    }
    for y in [0.2, 0.43] {
        let at = on_axis(LIP - 0.2).with_y(y);
        ladder.cuboid(
            Vec3::new(2.0 * half, 0.022, 0.075),
            at,
            Quat::from_rotation_y(-SLIDE_ANGLE + FRAC_PI_2) * Quat::from_rotation_x(0.04),
        );
    }
    set.detail(
        ladder,
        set.mats
            .steel
            .with_color_hex(0xa6acb0)
            .with_metallic(0.85)
            .with_roughness(0.55),
        "ladder",
    );

    // Water: a film along the tube's floor, spilling over the lip in a few threads.
    let ripples = set
        .scene
        .add_texture(Texture2D::normal_wave(128, 3.0, 0.25));
    let water = StandardMaterial::from_hex(0x6fb9ae)
        .with_roughness(0.08)
        .with_normal_map(ripples)
        .with_uv_scale(2.2, 0.8)
        .transparent(0.16);
    let below = -FRAC_PI_2;
    let film = set.scene.add(
        Mesh::new(
            Geometry::custom(sweep(
                &path,
                (0.0, 0.7),
                TUBE_RADIUS - 0.006,
                (below - 0.3, below + 0.3),
                6,
                true,
            )),
            water,
        )
        .with_name("tube-water")
        .with_cast_shadow(false),
    );
    set.probe_lit.push(film);
    let threads = set
        .ctx
        .texture(&mut set.scene, "trickle.png", TexKind::Color)?;
    let falling = StandardMaterial::from_hex(0xdff4f0)
        .with_roughness(0.1)
        .with_albedo_map(threads)
        .with_uv_scale(1.0, 0.6)
        .transparent(0.55)
        .with_double_sided(true);
    let lip_floor = MOUTH_HEIGHT - TUBE_RADIUS;
    let mut fall = Batch::new();
    for (across, turn) in [(0.0, 0.0), (0.03, 1.1)] {
        let mut sheet = kit::card(0.3, lip_floor + 0.02);
        kit::metre_uvs(&mut sheet, 1.0, lip_floor);
        fall.at(
            &sheet,
            on_axis(LIP - 0.012).with_y(lip_floor * 0.5) + tangent * across,
            Quat::from_rotation_y(-SLIDE_ANGLE + FRAC_PI_2 + turn)
                * Quat::from_rotation_x(FRAC_PI_2),
        );
    }
    let fall = set.overlay(fall, falling, "trickle");
    let scroll: Vec<NodeId> = fall.into_iter().chain([film]).collect();
    let mut wet_start: Option<f32> = None;
    set.animators
        .push(Box::new(move |scene: &mut Scene, time: f32| {
            for (k, node) in scroll.iter().enumerate() {
                if let Some(material) = scene.material_mut(*node) {
                    // The film creeps; the threads fall.
                    let speed = if k + 1 == scroll.len() { 0.25 } else { 1.7 };
                    material.uv_offset = [0.0, -(time * speed).fract()];
                }
            }
            // Keep the slide mouth dry until the valve starts the water, then ramp wetness
            // smoothly from 0.0 to 0.72.
            let running = scene
                .graph()
                .node(film)
                .is_some_and(|n| n.transform.visible);
            let wetness = if running {
                let t0 = *wet_start.get_or_insert(time);
                ((time - t0) / 0.9).clamp(0.0, 1.0) * 0.72
            } else {
                wet_start = None;
                0.0
            };
            if let Some(mut node) = scene.node_mut_by_id(tube_node) {
                node.set_wetness(wetness);
            }
        }));

    // The glow of the tube: baked, shining out of the mouth onto the wet floor.
    set.baked.rects.push(RectAreaLight::look_at(
        on_axis(LIP - 0.04),
        on_axis(2.6) - Vec3::Y * 1.2,
        0xc8d0a8,
        0.6,
        1.4,
        1.4,
    ));

    let mouth = on_axis(LIP + 0.1);
    Ok(Exit::new(mouth, outward, 0.0))
}
