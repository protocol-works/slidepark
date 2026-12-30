//! The works of the plant room: two sand filters, a pump and their pipes.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::kit::{Frame, Sheet};
use super::plant::{Masonry, ROOM};
use super::{Baths, downstairs, keepsakes, plant, porthole, signs};
use crate::interact::kit::Parts;
use crate::zone::Collider;

pub(super) const FLOOR: f32 = ROOM.2.0;
const ROOF: f32 = ROOM.2.1;

/// The two filters, across from the window where its light falls, and their radius.
const FILTERS: [Vec3; 2] = [Vec3::new(6.57, FLOOR, -2.74), Vec3::new(6.57, FLOOR, -3.94)];
const WIDE: f32 = 0.52;
/// The pump, by the foot of the steps: the middle of its plinth.
const PUMP: Vec3 = Vec3::new(6.76, FLOOR, 1.75);

/// What is built in the plant room, with the light of the window going over it.
pub(super) struct Set<'a, 'b, 'c> {
    pub(super) baths: &'a mut Baths<'b, 'c>,
    film: Sheet,
    /// All that is of bare iron.
    iron: Parts,
    /// A plain body a finger's breadth inside of each thing that throws a shadow worth having: the
    /// shadows of the whole room are drawn from this one mesh.
    pub(super) shade: Parts,
}

impl Set<'_, '_, '_> {
    /// Adds one thing, film and all.
    pub(super) fn add(&mut self, name: &str, parts: Parts, material: StandardMaterial) {
        let mesh = parts.mesh();
        self.film.take(&mesh);
        self.small(name, mesh, material);
    }

    /// Adds something so small, or so far out of the window's light, that it needs no film.
    pub(super) fn small(&mut self, name: &str, mesh: MeshData, material: StandardMaterial) {
        self.baths.works(name, mesh, material);
    }

    /// Adds to what is of iron.
    pub(super) fn iron(&mut self, parts: Parts) {
        self.iron.add(&parts.mesh(), Mat4::IDENTITY);
    }
}

/// How far inside of what it stands for the body is that throws its shadow.
pub(super) const INSIDE: f32 = 0.012;

/// Adds all that stands and lies in it.
pub(super) fn build(baths: &mut Baths<'_, '_>, masonry: &Masonry) {
    let mut set = Set {
        baths,
        film: Sheet::new(),
        iron: Parts::new(),
        shade: Parts::new(),
    };
    filters(&mut set);
    pump(&mut set, masonry);
    pipes(&mut set);
    keepsakes::build(&mut set);
    downstairs::lane(&mut set);
    downstairs::lamps(&mut set);
    let Set {
        baths,
        mut film,
        iron,
        shade,
    } = set;
    let steel = baths.mats.steel;
    baths.works("plant-iron", iron.mesh(), steel);
    let black = StandardMaterial::from_hex(0x050505).with_roughness(1.0);
    baths.fitting(plant::SHADE, shade.mesh(), black);
    plant::lit(&mut film);
    porthole::net(baths, &film);
}

/// Bolts round a flange of `radius` about the axis `turn` gives.
fn bolts(parts: &mut Parts, at: Vec3, turn: Quat, radius: f32, count: u32, size: f32) {
    for k in 0..count {
        let a = k as f32 / count as f32 * TAU;
        parts.turned(
            &[
                (size, 0.0),
                (size, size * 0.8),
                (size * 0.8, size),
                (0.0, size),
            ],
            6,
            at + turn * (Vec3::new(a.cos(), 0.0, a.sin()) * radius),
            turn * Quat::from_rotation_y(a),
        );
    }
}

fn filters(set: &mut Set<'_, '_, '_>) {
    let (mut shell, mut iron, mut brass) = (Parts::new(), Parts::new(), Parts::new());
    let mut plates = Parts::new();
    let face = Quat::from_rotation_z(FRAC_PI_2);
    for (k, foot) in FILTERS.into_iter().enumerate() {
        let r = WIDE;
        let mut profile = vec![(0.0, 0.16), (r * 0.55, 0.18), (r * 0.9, 0.25), (r, 0.36)];
        // Three courses of plate, lapped.
        for (y0, y1, out) in [(0.36, 0.78, 0.0), (0.78, 1.20, 0.006), (1.20, 1.60, 0.0)] {
            profile.extend([(r + out, y0 + 0.004), (r + out, y1)]);
        }
        profile.extend([
            (r * 0.97, 1.68),
            (r * 0.80, 1.78),
            (r * 0.45, 1.855),
            (0.12, 1.875),
            (0.0, 1.875),
        ]);
        shell.turned(&profile, 48, foot, Quat::IDENTITY);
        // Rivets along the laps.
        for y in [0.40, 0.745, 0.815, 1.165, 1.235, 1.565] {
            for j in 0..34 {
                let a = j as f32 / 34.0 * TAU;
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                let out = if (0.78..1.20).contains(&y) {
                    0.006
                } else {
                    0.0
                };
                shell.turned(
                    &[(0.0115, 0.0), (0.0085, 0.0070), (0.0, 0.0098)],
                    7,
                    foot + d * (r + out - 0.001) + Vec3::Y * y,
                    Quat::from_rotation_arc(Vec3::Y, d),
                );
            }
        }
        for a in [0.4_f32, 2.0, 3.7, 5.3] {
            let d = Vec3::new(a.cos(), 0.0, a.sin()) * (r * 0.74);
            iron.cone(foot + d * 1.06, foot + d + Vec3::Y * 0.34, 0.038, 0.030, 12);
            iron.turned(
                &[(0.075, 0.0), (0.075, 0.012), (0.04, 0.018), (0.0, 0.018)],
                18,
                foot + d * 1.06,
                Quat::IDENTITY,
            );
        }
        // The door one cleans it by, towards the room, and the neck on top.
        let door = foot + Vec3::new(-r + 0.01, 0.82, 0.0);
        shell.turned(
            &[
                (0.0, 0.0),
                (0.175, 0.0),
                (0.175, 0.030),
                (0.168, 0.036),
                (0.11, 0.036),
                (0.09, 0.054),
                (0.0, 0.060),
            ],
            36,
            door,
            face,
        );
        bolts(&mut iron, door + Vec3::X * -0.035, face, 0.142, 12, 0.0125);
        iron.bent(
            &[
                door + Vec3::new(-0.055, -0.045, 0.0),
                door + Vec3::new(-0.095, -0.04, 0.0),
                door + Vec3::new(-0.095, 0.04, 0.0),
                door + Vec3::new(-0.055, 0.045, 0.0),
            ],
            0.007,
            8,
        );
        let neck = foot + Vec3::Y * 1.86;
        shell.turned(
            &[
                (0.070, 0.0),
                (0.070, 0.05),
                (0.115, 0.052),
                (0.115, 0.072),
                (0.07, 0.074),
            ],
            28,
            neck,
            Quat::IDENTITY,
        );
        bolts(
            &mut iron,
            neck + Vec3::Y * 0.072,
            Quat::IDENTITY,
            0.094,
            8,
            0.009,
        );
        // A pressure gauge on a bent pipe.
        let gauge = foot + Vec3::new(-r - 0.075, 1.36, 0.17);
        brass.bent(
            &[
                foot + Vec3::new(-r + 0.06, 1.24, 0.17),
                foot + Vec3::new(-r - 0.04, 1.24, 0.17),
                foot + Vec3::new(-r - 0.07, 1.26, 0.17),
                gauge - Vec3::Y * 0.05,
            ],
            0.008,
            10,
        );
        brass.turned(
            &[
                (0.0, -0.022),
                (0.056, -0.022),
                (0.060, -0.016),
                (0.060, 0.010),
                (0.054, 0.014),
                (0.052, 0.006),
            ],
            32,
            gauge,
            face,
        );
        let back = Mat4::from_rotation_translation(
            Frame::wall_x(0.0, -1.0).rotation(),
            gauge - Vec3::X * 0.004,
        );
        plates.add(
            &signs::plate(Vec2::splat(0.104), signs::GAUGES[k], true),
            back,
        );
        set.shade.turned(
            &[
                (0.0, 0.18),
                (r - INSIDE, 0.36),
                (r - INSIDE, 1.60),
                (r * 0.78, 1.765),
                (0.0, 1.85),
            ],
            28,
            foot,
            Quat::IDENTITY,
        );
        set.baths
            .colliders
            .push(Collider::cylinder(foot, WIDE + 0.04, 2.0));
    }
    let (green, brassy) = (
        set.baths.mats.green.with_uv_scale(0.42, 0.42),
        set.baths.mats.brass,
    );
    let enamel = set.baths.mats.signs;
    set.add("plant-filters", shell, green);
    set.iron(iron);
    set.small("plant-brass", brass.mesh(), brassy);
    set.small("plant-gauges", plates.mesh(), enamel);
}

fn pump(set: &mut Set<'_, '_, '_>, masonry: &Masonry) {
    let mut plinth = Parts::new();
    plinth.block(
        Vec3::new(0.62, 0.17, 1.42),
        0.02,
        PUMP + Vec3::new(0.0, 0.085, 0.12),
        Quat::IDENTITY,
    );
    let axis = Quat::from_rotation_x(FRAC_PI_2);
    let shaft = PUMP + Vec3::new(0.0, 0.47, 0.0);
    let (mut body, mut motor, mut iron) = (Parts::new(), Parts::new(), Parts::new());
    // The volute, with its way in at the front and its way out on top.
    body.turned(
        &[
            (0.0, -0.10),
            (0.10, -0.10),
            (0.20, -0.085),
            (0.262, -0.05),
            (0.275, 0.0),
            (0.262, 0.05),
            (0.20, 0.085),
            (0.10, 0.10),
            (0.0, 0.10),
        ],
        44,
        shaft - Vec3::Z * 0.28,
        axis,
    );
    for (from, to, r) in [
        (shaft - Vec3::Z * 0.36, shaft - Vec3::Z * 0.50, 0.082),
        (
            shaft + Vec3::new(-0.19, 0.0, -0.28),
            shaft + Vec3::new(-0.19, 0.34, -0.28),
            0.075,
        ),
    ] {
        body.rod(from, to, r, 24);
        let way = (to - from).normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_arc(Vec3::Y, way);
        body.turned(
            &[
                (r, -0.016),
                (r + 0.052, -0.016),
                (r + 0.052, 0.012),
                (r, 0.014),
            ],
            28,
            to,
            turn,
        );
        bolts(&mut iron, to - way * 0.030, turn, r + 0.030, 8, 0.010);
        bolts(&mut iron, to + way * 0.012, turn, r + 0.030, 8, 0.010);
    }
    // The motor: a ribbed drum with a box for its cables on top.
    motor.turned(
        &[
            (0.0, -0.27),
            (0.115, -0.27),
            (0.165, -0.245),
            (0.172, -0.22),
            (0.172, 0.22),
            (0.165, 0.245),
            (0.115, 0.27),
            (0.0, 0.27),
        ],
        36,
        shaft + Vec3::Z * 0.36,
        axis,
    );
    for k in 0..22 {
        let a = k as f32 / 22.0 * TAU;
        let d = Vec3::new(a.cos(), a.sin(), 0.0);
        motor.block(
            Vec3::new(0.026, 0.0075, 0.40),
            0.002,
            shaft + Vec3::Z * 0.36 + d * 0.180,
            Quat::from_rotation_z(a),
        );
    }
    motor.block(
        Vec3::new(0.15, 0.10, 0.20),
        0.012,
        shaft + Vec3::new(0.0, 0.225, 0.36),
        Quat::IDENTITY,
    );
    iron.rod(shaft - Vec3::Z * 0.20, shaft + Vec3::Z * 0.12, 0.024, 16);
    for s in [-1.0_f32, 1.0] {
        motor.block(
            Vec3::new(0.06, 0.14, 0.44),
            0.01,
            shaft + Vec3::new(s * 0.15, -0.235, 0.36),
            Quat::IDENTITY,
        );
        body.block(
            Vec3::new(0.05, 0.16, 0.14),
            0.01,
            shaft + Vec3::new(s * 0.17, -0.22, -0.28),
            Quat::IDENTITY,
        );
    }
    // A guard of sheet over the coupling.
    motor.turned(
        &[(0.07, -0.06), (0.075, -0.06), (0.075, 0.06), (0.07, 0.06)],
        24,
        shaft - Vec3::Z * 0.04,
        axis,
    );
    set.shade
        .rod(
            shaft + Vec3::Z * 0.10,
            shaft + Vec3::Z * 0.62,
            0.172 - INSIDE,
            20,
        )
        .rod(
            shaft - Vec3::Z * 0.35,
            shaft - Vec3::Z * 0.21,
            0.27 - INSIDE,
            24,
        )
        .cuboid(
            Vec3::new(0.60, 0.15, 1.40),
            PUMP + Vec3::new(0.0, 0.08, 0.12),
            Quat::IDENTITY,
        );
    body.add(&motor.mesh(), Mat4::IDENTITY);
    let stuff = set.baths.stuff;
    // Nameplate and bearing oil cups on the pump motor housing (merged into plant-iron).
    iron.cuboid(
        Vec3::new(0.006, 0.055, 0.095),
        shaft + Vec3::new(-0.078, 0.225, 0.36),
        Quat::IDENTITY,
    );
    for z in [-0.14_f32, 0.14] {
        iron.turned(
            &[
                (0.010, 0.0),
                (0.010, 0.018),
                (0.016, 0.022),
                (0.016, 0.036),
                (0.012, 0.040),
                (0.0, 0.040),
            ],
            10,
            shaft + Vec3::new(0.0, 0.172, 0.36 + z),
            Quat::IDENTITY,
        );
    }
    set.small("plant-plinth", plinth.mesh(), masonry.floor);
    set.small("plant-pump", body.mesh(), stuff.paint(0x5b8376));
    set.iron(iron);
    set.baths.solid(
        PUMP + Vec3::new(-0.34, 0.0, -0.80),
        PUMP + Vec3::new(0.34, 0.80, 0.86),
    );
}

fn pipes(set: &mut Set<'_, '_, '_>) {
    let (mut big, mut red, mut small, mut iron) =
        (Parts::new(), Parts::new(), Parts::new(), Parts::new());
    let (x, y) = (FILTERS[0].x, ROOF - 0.20);
    // The main: up from the pump, under the ceiling to the filters, and on through the far wall.
    let up = PUMP + Vec3::new(-0.19, 0.82, -0.28);
    big.bent(
        &[
            up,
            up + Vec3::Y * 0.5,
            Vec3::new(x, y - 0.07, up.z),
            Vec3::new(x, y - 0.01, up.z - 0.06),
            Vec3::new(x, y, up.z - 0.14),
            Vec3::new(x, y, -1.2),
            Vec3::new(x, y, ROOM.1.0 - 0.05),
        ],
        0.068,
        20,
    );
    set.shade.rod(up, up.with_y(y), 0.066 - INSIDE, 10).rod(
        Vec3::new(x, y, up.z),
        Vec3::new(x, y, ROOM.1.0),
        0.068 - INSIDE,
        10,
    );
    for foot in FILTERS {
        big.rod(
            Vec3::new(x, FLOOR + 1.93, foot.z),
            Vec3::new(x, y, foot.z),
            0.066,
            20,
        );
    }
    // What the pump draws comes up out of the floor.
    let draws = PUMP + Vec3::new(0.0, 0.47, -0.50);
    big.bent(
        &[
            draws,
            draws - Vec3::Z * 0.06,
            draws + Vec3::new(0.0, -0.03, -0.13),
            draws + Vec3::new(0.0, -0.11, -0.16),
            draws + Vec3::new(0.0, -0.50, -0.16),
        ],
        0.072,
        20,
    );
    big.turned(
        &[(0.14, 0.0), (0.14, 0.012), (0.07, 0.016)],
        28,
        (draws - Vec3::Z * 0.16).with_y(FLOOR),
        Quat::IDENTITY,
    );
    let sideways = Quat::from_rotation_x(FRAC_PI_2);
    for z in [0.72, -0.95, -3.34] {
        let at = Vec3::new(x, y, z);
        big.turned(
            &[
                (0.066, -0.018),
                (0.112, -0.018),
                (0.112, 0.018),
                (0.066, 0.018),
            ],
            28,
            at,
            sideways,
        );
        bolts(&mut iron, at + Vec3::Z * 0.018, sideways, 0.091, 8, 0.009);
        bolts(
            &mut iron,
            at - Vec3::Z * 0.018,
            sideways * Quat::from_rotation_x(PI),
            0.091,
            8,
            0.009,
        );
        // It hangs from the ceiling in a strap.
        iron.strap(
            &[
                Vec3::new(x - 0.07, ROOF, z - 0.3),
                Vec3::new(x - 0.071, y, z - 0.3),
                Vec3::new(x - 0.05, y - 0.05, z - 0.3),
                Vec3::new(x, y - 0.071, z - 0.3),
                Vec3::new(x + 0.05, y - 0.05, z - 0.3),
                Vec3::new(x + 0.071, y, z - 0.3),
                Vec3::new(x + 0.07, ROOF, z - 0.3),
            ],
            Vec3::Z,
            0.03,
            0.004,
        );
    }
    // The sluice's own pipe, red, along the foot of the pool's side and out at the far end.
    let (rx, ry) = (ROOM.0.0 + 0.13, FLOOR + 0.20);
    red.bent(
        &[
            Vec3::new(rx - 0.18, ry, -2.55),
            Vec3::new(rx - 0.06, ry, -2.55),
            Vec3::new(rx - 0.01, ry, -2.57),
            Vec3::new(rx, ry, -2.64),
            Vec3::new(rx, ry, -3.4),
            Vec3::new(rx, ry, ROOM.1.0 - 0.05),
        ],
        0.060,
        18,
    );
    // Three thin ones to the valves upstairs.
    for k in 0..3 {
        let px = 4.55 + 0.11 * k as f32;
        let py = ROOF - 0.055;
        small.bent(
            &[
                Vec3::new(ROOM.0.0 - 0.02, py - 0.36, 0.55 + 0.11 * k as f32),
                Vec3::new(ROOM.0.0 + 0.05, py - 0.36, 0.55 + 0.11 * k as f32),
                Vec3::new(ROOM.0.0 + 0.07, py - 0.33, 0.55 + 0.11 * k as f32),
                Vec3::new(ROOM.0.0 + 0.07, py - 0.04, 0.55 + 0.11 * k as f32),
                Vec3::new(ROOM.0.0 + 0.11, py, 0.55 + 0.11 * k as f32),
                Vec3::new(px - 0.06, py, 0.55 + 0.11 * k as f32),
                Vec3::new(px, py, 0.49 + 0.11 * k as f32),
                Vec3::new(px, py, -1.0),
                Vec3::new(px, py, ROOM.1.0 - 0.05),
            ],
            0.017,
            10,
        );
    }
    for z in [-0.6, -2.4, -4.0] {
        iron.block(
            Vec3::new(0.34, 0.006, 0.03),
            0.002,
            Vec3::new(4.66, ROOF - 0.075, z),
            Quat::IDENTITY,
        );
    }
    // Cast-iron wall escutcheon collars where the main, sluice and copper pipes pierce the brick.
    let far_collar = [
        (0.115, 0.0),
        (0.115, 0.010),
        (0.088, 0.018),
        (0.072, 0.026),
        (0.0, 0.026),
    ];
    iron.turned(&far_collar, 16, Vec3::new(x, y, ROOM.1.0), sideways);
    iron.turned(&far_collar, 16, Vec3::new(rx, ry, ROOM.1.0), sideways);
    iron.turned(
        &far_collar,
        16,
        Vec3::new(ROOM.0.0, ry, -2.55),
        Quat::from_rotation_z(-FRAC_PI_2),
    );
    let small_collar = [
        (0.034, 0.0),
        (0.034, 0.006),
        (0.024, 0.012),
        (0.019, 0.018),
        (0.0, 0.018),
    ];
    for k in 0..3 {
        let px = 4.55 + 0.11 * k as f32;
        let py = ROOF - 0.055;
        iron.turned(&small_collar, 12, Vec3::new(px, py, ROOM.1.0), sideways);
        iron.turned(
            &small_collar,
            12,
            Vec3::new(ROOM.0.0, py - 0.36, 0.55 + 0.11 * k as f32),
            Quat::from_rotation_z(-FRAC_PI_2),
        );
    }
    let white = set.baths.mats.white;
    let stuff = set.baths.stuff;
    set.add("plant-pipes", big, white.with_uv_scale(0.8, 0.8));
    set.small("plant-red", red.mesh(), stuff.paint(0x9c3527));
    set.small("plant-small", small.mesh(), stuff.metal(0x9a6a48, 0.42));
    set.iron(iron);
}
