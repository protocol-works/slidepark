//! The auditorium shell: raked floor and carpets, side walls with dado, pilasters and panels,
//! the coffered ceiling with its hole, and the balcony with the projection booth.

use super::meshkit::{Kit, hash, shash};
use super::{
    BALCONY, CEIL, DOOR_Z, HOLE, HW, RISE, Set, Z_APRON, Z_BACK, Z_BOOTH, Z_PROS, Z_RAKE,
    Z_STAGE_BACK, floor_y,
};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult, Collider};
use relic::prelude::*;

/// Centres of the pilasters along each side wall.
pub(super) const PILASTERS: [f32; 5] = [-6.6, -3.4, -0.2, 3.0, 6.2];
/// Half the width of the side exit opening and its height.
pub(super) const DOOR: (f32, f32) = (0.95, 2.15);
/// Height of the dado above the floor next to it.
const DADO: f32 = 1.3;

/// The slope of the rake as an angle, and its length along the slope.
fn rake() -> (f32, f32) {
    let run = Z_RAKE.1 - Z_RAKE.0;
    (RISE.atan2(run), run.hypot(RISE))
}

pub(super) fn build(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    floors(set);
    walls(set);
    ceiling(set, ctx)?;
    super::balcony::build(set);
    Ok(())
}

/// A rectangle lying on the stalls floor between two `z` values, lifted by `lift`.
fn floor_quad(kit: &mut Kit, x: (f32, f32), z: (f32, f32), lift: f32) {
    let p = |x: f32, z: f32| Vec3::new(x, floor_y(z) + lift, z);
    let normal = Vec3::new(0.0, z.1 - z.0, floor_y(z.0) - floor_y(z.1)).normalize();
    kit.quad([p(x.0, z.0), p(x.1, z.0), p(x.1, z.1), p(x.0, z.1)], normal);
}

fn floors(set: &mut Set) {
    let mut concrete = Kit::new();
    let spans = [
        (Z_APRON - 0.2, Z_RAKE.0),
        (Z_RAKE.0, Z_RAKE.1),
        (Z_RAKE.1, Z_BACK),
    ];
    for z in spans {
        floor_quad(&mut concrete, (-HW, HW), z, 0.0);
    }
    concrete.add(&mut set.scene, set.mats.concrete, "floor");

    // Carpet: the two cross aisles and the three aisles up the rake.
    let mut carpet = Kit::new();
    floor_quad(
        &mut carpet,
        (-HW + 0.12, HW - 0.12),
        (Z_APRON + 0.12, Z_RAKE.0),
        0.012,
    );
    floor_quad(
        &mut carpet,
        (-HW + 0.12, HW - 0.12),
        (Z_RAKE.1, Z_BACK - 0.1),
        0.012,
    );
    for x in [(-0.78, 0.78), (5.62, HW - 0.12), (-HW + 0.12, -5.62)] {
        floor_quad(&mut carpet, x, Z_RAKE, 0.012);
    }
    carpet.add(&mut set.scene, set.mats.carpet, "carpet");

    let (angle, length) = rake();
    let normal = Vec3::new(0.0, angle.cos(), -angle.sin());
    set.colliders.extend([
        Collider::floor(-1.5, -6.0, 17.5, 3.7, 0.0),
        Collider::Box {
            center: Vec3::new(0.0, RISE * 0.5, (Z_RAKE.0 + Z_RAKE.1) * 0.5) - normal * 0.25,
            half_extents: Vec3::new(HW + 0.5, 0.25, length * 0.5 + 0.03),
            rotation: Quat::from_rotation_x(-angle),
        },
        Collider::floor(
            0.0,
            (Z_RAKE.1 + Z_BACK) * 0.5,
            15.0,
            Z_BACK - Z_RAKE.1 + 0.6,
            RISE,
        ),
        // The outer walls.
        Collider::aabb(
            Vec3::new(HW, -1.0, Z_STAGE_BACK - 0.5),
            Vec3::new(HW + 0.5, CEIL, Z_BACK + 0.5),
        ),
        Collider::aabb(
            Vec3::new(-HW - 0.5, -1.0, Z_STAGE_BACK - 0.5),
            Vec3::new(-HW, CEIL, DOOR_Z - DOOR.0),
        ),
        Collider::aabb(
            Vec3::new(-HW - 0.5, -1.0, DOOR_Z + DOOR.0),
            Vec3::new(-HW, CEIL, Z_BACK + 0.5),
        ),
        Collider::aabb(
            Vec3::new(-HW - 0.5, DOOR.1, DOOR_Z - DOOR.0),
            Vec3::new(-HW, CEIL, DOOR_Z + DOOR.0),
        ),
        Collider::aabb(
            Vec3::new(-HW - 0.5, -1.0, Z_BACK),
            Vec3::new(HW + 0.5, CEIL, Z_BACK + 0.5),
        ),
        Collider::aabb(
            Vec3::new(-HW - 0.5, -1.0, Z_STAGE_BACK - 0.5),
            Vec3::new(HW + 0.5, CEIL, Z_STAGE_BACK),
        ),
    ]);
}

/// A rectangle on the inner face of a side wall (`sgn` is `1` for the right wall).
fn wall_quad(kit: &mut Kit, sgn: f32, inset: f32, z: (f32, f32), y: (f32, f32)) {
    let x = sgn * (HW - inset);
    kit.quad(
        [
            Vec3::new(x, y.0, z.0),
            Vec3::new(x, y.0, z.1),
            Vec3::new(x, y.1, z.1),
            Vec3::new(x, y.1, z.0),
        ],
        Vec3::new(-sgn, 0.0, 0.0),
    );
}

/// One run of wood dado along a side wall, following the floor.
fn dado(wood: &mut Kit, sgn: f32, z: (f32, f32)) {
    let (x_wall, x_face) = (sgn * HW, sgn * (HW - 0.05));
    let (b0, b1) = (floor_y(z.0) - 0.05, floor_y(z.1) - 0.05);
    let n = Vec3::new(-sgn, 0.0, 0.0);
    wood.quad(
        [
            Vec3::new(x_face, b0, z.0),
            Vec3::new(x_face, b1, z.1),
            Vec3::new(x_face, b1 + DADO, z.1),
            Vec3::new(x_face, b0 + DADO, z.0),
        ],
        n,
    );
    let length = (z.1 - z.0).hypot(b1 - b0);
    let slope = Quat::from_rotation_x(-(b1 - b0).atan2(z.1 - z.0));
    let mid = |lift: f32, inset: f32| {
        Vec3::new(
            sgn * (HW - inset),
            (b0 + b1) * 0.5 + lift,
            (z.0 + z.1) * 0.5,
        )
    };
    // Dado rail, a bead under it and the skirting board.
    wood.cuboid_rot(mid(DADO + 0.03, 0.06), Vec3::new(0.12, 0.07, length), slope);
    wood.cuboid_rot(mid(DADO - 0.1, 0.045), Vec3::new(0.09, 0.03, length), slope);
    wood.cuboid_rot(mid(0.14, 0.04), Vec3::new(0.08, 0.2, length), slope);
    // Stiles every metre or so.
    let count = ((z.1 - z.0) / 1.05).round().max(1.0) as u32;
    for i in 0..=count {
        let zs = z.0 + (z.1 - z.0) * i as f32 / count as f32;
        wood.cuboid(
            Vec3::new(sgn * (HW - 0.06), floor_y(zs) + DADO * 0.5, zs),
            Vec3::new(0.035, DADO - 0.25, 0.09),
        );
    }
    let _ = x_wall;
}

/// A reeded pilaster with a stepped capital on a side wall.
fn pilaster(plaster: &mut Kit, gilt: &mut Kit, sgn: f32, z: f32) {
    let base = floor_y(z) + DADO + 0.06;
    let at = |proj: f32, y0: f32, y1: f32, width: f32, kit: &mut Kit| {
        kit.span(
            Vec3::new(sgn * HW, y0, z - width * 0.5),
            Vec3::new(sgn * (HW - proj), y1, z + width * 0.5),
        );
    };
    at(0.24, base, base + 0.32, 0.86, plaster);
    at(0.15, base + 0.32, 6.9, 0.72, plaster);
    for i in 0..5 {
        let zr = z + (i as f32 - 2.0) * 0.125;
        plaster.rod(
            Vec3::new(sgn * (HW - 0.15), base + 0.36, zr),
            Vec3::new(sgn * (HW - 0.15), 6.86, zr),
            0.048,
            10,
        );
    }
    at(0.19, 6.9, 7.35, 0.74, gilt);
    at(0.2, 7.35, 7.55, 0.82, plaster);
    at(0.26, 7.55, 7.8, 0.92, plaster);
    at(0.32, 7.8, 8.08, 1.02, plaster);
}

fn walls(set: &mut Set) {
    let mut plaster = Kit::new();
    let mut wood = Kit::new();
    let mut gilt = Kit::new();
    let mut panels: Vec<Kit> = Vec::new();

    // Wall faces. The left wall is cut for the side exit.
    wall_quad(&mut plaster, 1.0, 0.0, (Z_PROS, Z_BACK), (-0.1, CEIL));
    let door = (DOOR_Z - DOOR.0, DOOR_Z + DOOR.0);
    wall_quad(&mut plaster, -1.0, 0.0, (Z_PROS, door.0), (-0.1, CEIL));
    wall_quad(&mut plaster, -1.0, 0.0, (door.1, Z_BACK), (-0.1, CEIL));
    wall_quad(&mut plaster, -1.0, 0.0, (door.0, door.1), (DOOR.1, CEIL));
    // Back wall under the balcony.
    plaster.quad(
        [
            Vec3::new(-HW, RISE - 0.1, Z_BACK),
            Vec3::new(HW, RISE - 0.1, Z_BACK),
            Vec3::new(HW, BALCONY.1, Z_BACK),
            Vec3::new(-HW, BALCONY.1, Z_BACK),
        ],
        Vec3::NEG_Z,
    );

    for sgn in [-1.0_f32, 1.0] {
        // Dado runs, broken at the rake's ends and at the exit door.
        let mut runs = vec![(Z_RAKE.0, Z_RAKE.1), (Z_RAKE.1, Z_BACK)];
        if sgn < 0.0 {
            runs.push((Z_PROS, door.0 - 0.14));
            runs.push((door.1 + 0.14, Z_RAKE.0));
        } else {
            runs.push((Z_PROS, Z_RAKE.0));
        }
        for z in runs {
            dado(&mut wood, sgn, z);
        }
        for z in PILASTERS {
            pilaster(&mut plaster, &mut gilt, sgn, z);
        }
        // Painted panels in moulded frames between the pilasters.
        for (bay, pair) in PILASTERS.windows(2).enumerate() {
            let (z0, z1) = (pair[0] + 0.66, pair[1] - 0.66);
            let mut y0 = floor_y(pair[1]) + DADO + 0.55;
            if bay == 0 {
                if sgn > 0.0 {
                    continue; // the slide broke through this bay
                }
                y0 = 3.15;
            }
            let y1 = 6.95;
            let mut panel = Kit::new();
            panel.span(
                Vec3::new(sgn * HW, y0, z0),
                Vec3::new(sgn * (HW - 0.025), y1, z1),
            );
            panels.push(panel);
            for (a, b) in [
                (
                    Vec3::new(0.0, y0 - 0.08, z0 - 0.08),
                    Vec3::new(0.0, y0, z1 + 0.08),
                ),
                (
                    Vec3::new(0.0, y1, z0 - 0.08),
                    Vec3::new(0.0, y1 + 0.08, z1 + 0.08),
                ),
                (Vec3::new(0.0, y0, z0 - 0.08), Vec3::new(0.0, y1, z0)),
                (Vec3::new(0.0, y0, z1), Vec3::new(0.0, y1, z1 + 0.08)),
            ] {
                plaster.span(
                    Vec3::new(sgn * HW, a.y, a.z),
                    Vec3::new(sgn * (HW - 0.06), b.y, b.z),
                );
            }
        }
        // Gilded frieze and the stepped cornice.
        gilt.span(
            Vec3::new(sgn * HW, 7.7, Z_PROS),
            Vec3::new(sgn * (HW - 0.03), 8.08, Z_BOOTH),
        );
        for (proj, y0, y1) in [(0.14, 8.08, 8.36), (0.3, 8.36, 8.66), (0.46, 8.66, CEIL)] {
            plaster.span(
                Vec3::new(sgn * HW, y0, Z_PROS),
                Vec3::new(sgn * (HW - proj), y1, Z_BOOTH),
            );
        }
    }

    // Back wall: dado and two shut pairs of entrance doors.
    wood.span(
        Vec3::new(-HW, RISE - 0.05, Z_BACK - 0.05),
        Vec3::new(HW, RISE + DADO, Z_BACK),
    );
    wood.span(
        Vec3::new(-HW, RISE + DADO, Z_BACK - 0.1),
        Vec3::new(HW, RISE + DADO + 0.07, Z_BACK),
    );
    for x in [-3.4_f32, 3.4] {
        // Frame, two leaves with raised panels, kick plates.
        wood.span(
            Vec3::new(x - 0.98, RISE, Z_BACK - 0.14),
            Vec3::new(x + 0.98, RISE + 2.32, Z_BACK),
        );
        for side in [-1.0_f32, 1.0] {
            let cx = x + side * 0.44;
            let lean = if x < 0.0 && side > 0.0 { 0.06 } else { 0.0 };
            wood.cuboid_rot(
                Vec3::new(cx, RISE + 1.1, Z_BACK - 0.17 - lean),
                Vec3::new(0.84, 2.14, 0.05),
                Quat::from_rotation_y(lean * side * 2.0),
            );
            for (py, ph) in [(0.55, 0.7), (1.55, 0.95)] {
                wood.cuboid(
                    Vec3::new(cx, RISE + py, Z_BACK - 0.2 - lean),
                    Vec3::new(0.6, ph, 0.03),
                );
            }
        }
    }

    plaster.add(&mut set.scene, set.mats.plaster, "walls");
    wood.add(&mut set.scene, set.mats.wood, "dado");
    gilt.add(&mut set.scene, set.mats.gilt, "wall-gilt");
    // Each bay was repainted and has rotted on its own.
    for (k, panel) in panels.into_iter().enumerate() {
        let tint = [0x9fb8b0, 0xb6b894, 0x8ea6b2, 0xa9a48e, 0x98b0a0][k % 5];
        let k = k as u32;
        panel.add(
            &mut set.scene,
            set.mats
                .panel
                .with_color_hex(tint)
                .with_uv_offset(hash(k, 201), hash(k, 202)),
            "wall-panels",
        );
    }
}

fn ceiling(set: &mut Set, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    const NX: u32 = 5;
    const NZ: u32 = 6;
    let (dx, dz) = (2.0 * HW / NX as f32, (Z_BOOTH - Z_PROS) / NZ as f32);
    let mut coffers = Kit::new();
    let mut holed = Kit::new();
    let mut skin = Kit::new();
    for ix in 0..NX {
        for iz in 0..NZ {
            let (x0, z0) = (-HW + ix as f32 * dx, Z_PROS + iz as f32 * dz);
            let corners = [
                Vec3::new(x0, CEIL, z0),
                Vec3::new(x0 + dx, CEIL, z0),
                Vec3::new(x0 + dx, CEIL, z0 + dz),
                Vec3::new(x0, CEIL, z0 + dz),
            ];
            let is_hole = (x0..x0 + dx).contains(&HOLE.x) && (z0..z0 + dz).contains(&HOLE.z);
            // Turn each coffer a different way so the stains do not repeat.
            let turn = if is_hole {
                0
            } else {
                (hash(ix, iz + 40) * 4.0) as usize
            };
            let base = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            let uvs = [0, 1, 2, 3].map(|k| base[(k + turn) % 4]);
            if is_hole {
                holed.quad_uv(corners, uvs, Vec3::NEG_Y);
            } else {
                coffers.quad_uv(corners, uvs, Vec3::NEG_Y);
                // The top of the ceiling: what shadows the room from the sun above the roof.
                skin.span(
                    Vec3::new(x0, CEIL + 0.03, z0),
                    Vec3::new(x0 + dx, CEIL + 0.08, z0 + dz),
                );
            }
        }
    }
    coffers.add(&mut set.scene, set.mats.coffer, "coffers");
    let hole_albedo = ctx.texture(&mut set.scene, "cofferhole_albedo.png", TexKind::Color)?;
    let hole_material = set
        .mats
        .coffer
        .with_albedo_map(hole_albedo)
        .with_alpha_cutoff(0.5)
        .with_double_sided(true);
    holed.add(&mut set.scene, hole_material, "coffer-hole");
    for node in skin.add(&mut set.scene, set.mats.black, "ceiling-top") {
        set.probe_lit.push(node);
    }

    // Beams between the coffers.
    let mut beams = Kit::new();
    for ix in 1..NX {
        let x = -HW + ix as f32 * dx;
        beams.span(
            Vec3::new(x - 0.17, CEIL - 0.36, Z_PROS),
            Vec3::new(x + 0.17, CEIL + 0.02, Z_BOOTH),
        );
        beams.span(
            Vec3::new(x - 0.25, CEIL - 0.12, Z_PROS),
            Vec3::new(x + 0.25, CEIL + 0.02, Z_BOOTH),
        );
    }
    for iz in 1..NZ {
        let z = Z_PROS + iz as f32 * dz;
        beams.span(
            Vec3::new(-HW, CEIL - 0.29, z - 0.15),
            Vec3::new(HW, CEIL + 0.02, z + 0.15),
        );
        beams.span(
            Vec3::new(-HW, CEIL - 0.08, z - 0.23),
            Vec3::new(HW, CEIL + 0.02, z + 0.23),
        );
    }
    beams.add(&mut set.scene, set.mats.plaster, "ceiling-beams");

    // The roof void seen through the hole: dark boards, joists, split laths and the sky.
    let mut void = Kit::new();
    let (lo, hi) = (
        Vec3::new(HOLE.x - 2.6, CEIL + 0.08, HOLE.z - 2.6),
        Vec3::new(HOLE.x + 2.6, CEIL + 1.75, HOLE.z + 2.6),
    );
    let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    void.quad(
        [
            c(lo.x, hi.y, lo.z),
            c(hi.x, hi.y, lo.z),
            c(hi.x, hi.y, hi.z),
            c(lo.x, hi.y, hi.z),
        ],
        Vec3::NEG_Y,
    );
    void.quad(
        [
            c(lo.x, lo.y, lo.z),
            c(hi.x, lo.y, lo.z),
            c(hi.x, hi.y, lo.z),
            c(lo.x, hi.y, lo.z),
        ],
        Vec3::Z,
    );
    void.quad(
        [
            c(lo.x, lo.y, hi.z),
            c(hi.x, lo.y, hi.z),
            c(hi.x, hi.y, hi.z),
            c(lo.x, hi.y, hi.z),
        ],
        Vec3::NEG_Z,
    );
    void.quad(
        [
            c(lo.x, lo.y, lo.z),
            c(lo.x, lo.y, hi.z),
            c(lo.x, hi.y, hi.z),
            c(lo.x, hi.y, lo.z),
        ],
        Vec3::X,
    );
    void.quad(
        [
            c(hi.x, lo.y, lo.z),
            c(hi.x, lo.y, hi.z),
            c(hi.x, hi.y, hi.z),
            c(hi.x, hi.y, lo.z),
        ],
        Vec3::NEG_X,
    );
    void.add(
        &mut set.scene,
        set.mats.boards.with_color_hex(0x6a6058),
        "roof-void",
    );

    let mut timber = Kit::new();
    for (i, z) in [-1.25_f32, -0.2, 0.55].into_iter().enumerate() {
        let z = HOLE.z + z;
        if i == 1 {
            // The middle joist broke: two stubs, one sagging into the hole.
            timber.span(
                c(lo.x, CEIL + 0.1, z - 0.04),
                c(HOLE.x - 0.5, CEIL + 0.32, z + 0.04),
            );
            timber.cuboid_rot(
                c(HOLE.x + 0.75, CEIL + 0.02, z),
                Vec3::new(1.5, 0.2, 0.075),
                Quat::from_rotation_z(0.27),
            );
        } else {
            timber.span(
                c(lo.x, CEIL + 0.1, z - 0.04),
                c(hi.x, CEIL + 0.32, z + 0.04),
            );
        }
    }
    // Laths under the joists, many missing over the hole, a few hanging by one nail.
    for i in 0..34 {
        let x = lo.x + 0.1 + i as f32 * 0.15;
        let over_hole = (x - HOLE.x).abs() < 0.75;
        if over_hole && hash(i, 3) < 0.7 {
            if hash(i, 4) < 0.45 {
                let len = 0.5 + hash(i, 6) * 0.7;
                let side = if hash(i, 8) < 0.5 { -1.0 } else { 1.0 };
                let z = HOLE.z + side * (0.55 + hash(i, 9) * 0.3);
                let swing = side * (0.25 + hash(i, 7) * 0.5);
                timber.cuboid_rot(
                    c(
                        x,
                        CEIL + 0.02 - len * 0.5 * swing.cos().abs(),
                        z - side * len * 0.24,
                    ),
                    Vec3::new(0.035, len, 0.008),
                    Quat::from_rotation_x(swing) * Quat::from_rotation_z(shash(i, 2) * 0.2),
                );
            }
            continue;
        }
        timber.span(c(x, CEIL + 0.085, lo.z), c(x + 0.04, CEIL + 0.1, hi.z));
    }
    timber.add(
        &mut set.scene,
        set.mats.wood.with_color_hex(0x8a7a66),
        "roof-timber",
    );

    // The sky through the broken roof, up the line of the sun. Its light is a baked panel.
    let up_sun = (HOLE - super::SUN_TARGET).normalize();
    let sky_at = HOLE + up_sun * (1.73 / up_sun.y);
    let sky = set.add_probe_lit(
        Mesh::new(
            PlaneGeometry::new(2.3, 2.1),
            StandardMaterial::emissive_hex(0xffdcae, 0.0).with_rim(0.0),
        )
        .with_name("sky")
        .with_position(sky_at)
        .with_rotation(Quat::from_rotation_x(std::f32::consts::PI))
        .with_cast_shadow(false),
    );
    set.glow([sky], 7.0);
    set.baked.rects.push(RectAreaLight::look_at(
        sky_at - Vec3::Y * 0.05,
        sky_at - Vec3::Y * 3.0,
        0xdfe2f0,
        5.0,
        2.2,
        2.0,
    ));

    // The ceiling of the stage house.
    let mut fly = Kit::new();
    fly.quad(
        [
            c(-HW, CEIL, Z_STAGE_BACK),
            c(HW, CEIL, Z_STAGE_BACK),
            c(HW, CEIL, Z_PROS),
            c(-HW, CEIL, Z_PROS),
        ],
        Vec3::NEG_Y,
    );
    fly.add(
        &mut set.scene,
        set.mats.boards.with_color_hex(0x504840),
        "fly-ceiling",
    );
    Ok(())
}
