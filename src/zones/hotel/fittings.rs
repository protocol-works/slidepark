//! Everything that is there to be used or that moves at the side: the pot, the coconuts, the tray,
//! the bell and its hats, the bath and its cord, the tea party, the cloud, and the lamps.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::cast::{TEA, on_east_wall};
use super::furniture::{chair, cup, round_table, teapot};
use super::kit::{Kind, Set, Skin, Skins, When, step};
use super::plan::{
    BATH, BELL, CORD, CROWN, Cell, EDGE, FLOORS, GALLERY, HOLLOW, HOOK, PERCH, RAIL, TRAY,
};
use super::rooms::NUTS;
use super::scenes::{HATS, ROUND};
use super::state::Hotel;
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3, Toy};
use crate::interact::things::{self, Stuff};
use crate::zone::Collider;

const FLAT: Quat = Quat::IDENTITY;
/// Radius of a coconut.
pub const NUT: f32 = 0.115;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// What does not move.
pub fn build(set: &mut Set) {
    // The pot, with a hollow just the size of a coconut in its earth.
    let foot = HOLLOW.with_y(0.0);
    let mut pot = set.at(Mat4::from_translation(foot), Kind::Shell, When::Both);
    pot.of(Skin::Marble, |p| {
        p.turned(
            &[
                (0.30, 0.0),
                (0.33, 0.03),
                (0.30, 0.09),
                (0.24, 0.13),
                (0.30, 0.2),
                (0.46, 0.38),
                (0.53, 0.58),
                (0.52, 0.68),
                (0.57, 0.71),
                (0.58, 0.76),
                (0.55, 0.785),
                (0.49, 0.775),
                (0.47, 0.70),
            ],
            44,
            Vec3::ZERO,
            FLAT,
        );
        for k in 0..18_u8 {
            // Fluting.
            let a = f32::from(k) / 18.0 * TAU;
            let way = v(a.cos(), 0.0, a.sin());
            p.bent(
                &[
                    way * 0.32 + Vec3::Y * 0.21,
                    way * 0.468 + Vec3::Y * 0.38,
                    way * 0.536 + Vec3::Y * 0.58,
                ],
                0.022,
                6,
            );
        }
    });
    pot.of(Skin::Soil, |p| {
        p.turned(
            &[
                (0.49, 0.72),
                (0.3, 0.755),
                (0.17, 0.765),
                (0.13, 0.735),
                (0.08, 0.7),
                (0.001, 0.69),
            ],
            30,
            Vec3::ZERO,
            FLAT,
        );
    });
    set.solid.push(Collider::cylinder(foot, 0.5, 0.74));

    // The hook for the fire bucket, with a plate that says so.
    let mut hook = set.at(
        Mat4::from_rotation_translation(Quat::from_rotation_y(PI), HOOK),
        Kind::Prop,
        When::Both,
    );
    hook.of(Skin::Iron, |p| {
        p.block(v(0.09, 0.2, 0.02), 0.006, v(0.0, 0.33, -0.33), FLAT)
            .bent(
                &[
                    v(0.0, 0.33, -0.33),
                    v(0.0, 0.31, -0.12),
                    v(0.0, 0.24, 0.0),
                    v(0.0, 0.28, 0.06),
                ],
                0.013,
                10,
            );
        // A shelf bracket under it, so that it is not all on the handle.
        p.block(v(0.36, 0.025, 0.36), 0.008, v(0.0, -0.148, -0.16), FLAT)
            .bent(
                &[v(0.0, -0.16, 0.0), v(0.0, -0.24, -0.2), v(0.0, -0.4, -0.33)],
                0.012,
                8,
            );
    });
    hook.solid(v(-0.18, -0.16, -0.34), v(0.18, -0.136, 0.02));

    // The arm the tray hangs on.
    let mut arm = set.at(Mat4::from_translation(TRAY), Kind::Prop, When::Both);
    arm.of(Skin::Iron, |p| {
        p.block(v(0.08, 0.03, 0.2), 0.008, v(0.0, -0.085, 0.03), FLAT);
        for x in [-0.2_f32, 0.2] {
            p.bent(
                &[v(0.0, -0.085, 0.0), v(x * 0.8, -0.06, 0.0), v(x, 0.0, 0.0)],
                0.011,
                8,
            );
        }
    });

    // The flower box at the end of the gallery, for the palm to lie down on.
    let base = v(CROWN.x, GALLERY, CROWN.z);
    let mut stone = set.at(Mat4::from_translation(base), Kind::Shell, When::Both);
    stone.of(Skin::Marble, |p| {
        p.block(v(1.3, 0.6, 0.62), 0.03, v(0.0, 0.34, 0.0), FLAT)
            .block(v(1.4, 0.09, 0.72), 0.02, v(0.0, 0.66, 0.0), FLAT)
            .block(v(1.38, 0.09, 0.7), 0.02, v(0.0, 0.045, 0.0), FLAT);
    });
    stone.of(Skin::Soil, |p| {
        p.block(v(1.18, 0.04, 0.5), 0.015, v(0.0, 0.7, 0.0), FLAT);
    });
    stone.solid(v(-0.68, 0.0, -0.35), v(0.68, 0.72, 0.35));

    bath(set);
    tea(set);
    cloud(set);
    corridor(set);
}

/// A bath with feet, on the ceiling, which to the ducks is the floor.
fn bath(set: &mut Set) {
    let world = Mat4::from_rotation_translation(Quat::from_rotation_x(PI), BATH);
    let mut tub = set.at(world, Kind::Prop, When::Both);
    tub.of(Skin::Enamel, |p| {
        let shape = |u: f32, w: f32, inset: f32| {
            let a = u * TAU;
            let (s, c) = a.sin_cos();
            // From the bottom up to the rolled rim; one end leans further out.
            let grow = 0.72 + 0.28 * w.powf(0.6);
            let lean = if c > 0.0 { 0.07 * w } else { 0.0 };
            let x = c.signum() * c.abs().powf(0.75) * (0.80 * grow + lean - inset);
            let z = s.signum() * s.abs().powf(0.85) * (0.37 * grow - inset);
            (v(x, 0.13 + 0.48 * w + inset * (1.0 - w), z), [x, z])
        };
        p.sheet(56, 10, |u, w| shape(1.0 - u, w, 0.0));
        p.sheet(56, 10, |u, w| shape(u, w, 0.022));
        let rim: Vec<Vec3> = (0..=40)
            .map(|k| shape(k as f32 / 40.0, 1.0, 0.01).0)
            .collect();
        p.bent(&rim, 0.026, 10);
        p.sheet(1, 1, |a, b| {
            let at = v((a - 0.5) * 1.2, 0.14, (0.5 - b) * 0.5);
            (at, [a, b])
        });
    });
    tub.of(Skin::Brass, |p| {
        for (x, z) in [
            (-0.5_f32, -0.24_f32),
            (0.5, -0.24),
            (-0.5, 0.24),
            (0.5, 0.24),
        ] {
            p.bent(
                &[
                    v(x, 0.2, z),
                    v(x * 1.12, 0.12, z * 1.25),
                    v(x * 1.05, 0.03, z * 1.15),
                ],
                0.026,
                8,
            )
            .egg(v(0.045, 0.035, 0.045), v(x * 1.05, 0.03, z * 1.15), FLAT);
        }
        // The taps stand on the ceiling, as they should.
        p.rod(v(-1.02, 0.0, 0.0), v(-1.02, 0.78, 0.0), 0.02, 12)
            .bent(
                &[
                    v(-1.02, 0.76, 0.0),
                    v(-0.98, 0.84, 0.0),
                    v(-0.82, 0.84, 0.0),
                    v(-0.78, 0.76, 0.0),
                ],
                0.02,
                12,
            );
        for z in [-0.09_f32, 0.09] {
            p.rod(v(-1.02, 0.7, 0.0), v(-1.02, 0.7, z), 0.014, 10).ring(
                v(-1.02, 0.7, z),
                Vec3::Z,
                0.035,
                0.008,
            );
        }
    });
    // The water lies in it as it would in any bath.
    tub.only(When::Film).of(Skin::Glass, |p| {
        p.sheet(20, 10, |u, w| {
            let (x, z) = ((u - 0.5) * 1.52, (0.5 - w) * 0.66);
            let round = 1.0 - ((x / 0.8).powi(6) + (z / 0.36).powi(6)).min(1.0);
            let y = 0.5 + 0.006 * ((x * 9.0).sin() + (z * 13.0 + 1.0).sin());
            (v(x, if round > 0.0 { y } else { 0.45 }, z), [x, z])
        });
    });
}

/// The tea table on the wall, laid.
fn tea(set: &mut Set) {
    let world = Mat4::from_rotation_translation(on_east_wall(), TEA);
    let mut place = set.at(world, Kind::Prop, When::Both);
    round_table(&mut place, 0.4, 0.72);
    chair(&mut place.moved(step(-0.86, 0.0, 0.0, FRAC_PI_2)));
    chair(&mut place.moved(step(0.86, 0.0, 0.0, -FRAC_PI_2)));
    place.of(Skin::Enamel, |p| {
        cup(p, v(-0.2, 0.725, 0.13));
        cup(p, v(0.2, 0.725, 0.13));
        // Cakes, on two floors.
        for (y, r) in [(0.75_f32, 0.13_f32), (0.88, 0.09)] {
            p.turned(
                &[
                    (0.001, y),
                    (r, y + 0.004),
                    (r + 0.012, y + 0.016),
                    (0.001, y + 0.01),
                ],
                24,
                v(0.0, 0.0, -0.16),
                FLAT,
            );
        }
    });
    place.of(Skin::Brass, |p| {
        p.rod(v(0.0, 0.72, -0.16), v(0.0, 0.99, -0.16), 0.006, 8)
            .ring(v(0.0, 1.01, -0.16), Vec3::Z, 0.02, 0.005);
    });
    place.of(Skin::Leather, |p| {
        for k in 0..7_u8 {
            let a = f32::from(k) / 7.0 * TAU;
            let (r, y) = if k < 5 {
                (0.085, 0.785)
            } else {
                (0.045, 0.915)
            };
            p.egg(
                v(0.028, 0.022, 0.028),
                v(a.cos() * r, y, -0.16 + a.sin() * r),
                FLAT,
            );
        }
    });
    // One may lean on the wall beside it, but not on the cake.
    let at = TEA + v(-0.45, 0.0, 0.0);
    set.solid.push(Collider::cuboid(at, v(0.95, 2.6, 0.95)));
}

/// A cloud of plywood on ropes over the roof.
fn cloud(set: &mut Set) {
    let top = FLOORS[3] + 1.12;
    let mut place = set.at(
        Mat4::from_translation(v(3.2, top, -5.85)),
        Kind::Prop,
        When::Both,
    );
    place.of(Skin::Linen, |p| {
        // Three cut-outs, one behind the other.
        for (n, z) in [0.86_f32, 0.0, -0.95].into_iter().enumerate() {
            let shift = n as f32 * 0.7;
            let puff = |x: f32| {
                let k = (x * 2.3 + shift).sin().abs().powf(0.6);
                let fall = 1.0 - (x / 2.45).powi(4);
                (0.10 + 0.30 * k) * fall.max(0.0)
            };
            for side in [1.0_f32, -1.0] {
                p.sheet(80, 2, |u, w| {
                    let x = (u - 0.5) * 4.9 * side;
                    let high = if n == 0 { puff(x) } else { puff(x) * 1.6 };
                    let low = -0.32 * (1.0 - (x / 2.45).powi(2)).max(0.0) - 0.06;
                    let y = low + (high + 0.02 - low) * w;
                    (v(x, y - 0.06, z + 0.012 * side), [x, y])
                });
            }
        }
    });
    place.of(Skin::Boards, |p| {
        p.block(v(4.2, 0.05, 1.75), 0.01, v(0.0, -0.045, -0.02), FLAT);
    });
    place.of(Skin::Husk, |p| {
        for (x, z) in [(-1.9_f32, 0.7_f32), (1.9, 0.7), (-1.9, -0.75), (1.9, -0.75)] {
            p.rod(v(x, -0.05, z), v(x * 0.96, 2.2, z), 0.014, 6);
        }
    });
    // The harp.
    let mut harp = place.moved(step(1.02, 0.0, 0.45, -0.5));
    harp.of(Skin::Brass, |p| {
        p.bent(
            &[
                v(-0.06, 0.05, 0.0),
                v(-0.12, 0.6, 0.0),
                v(-0.22, 1.18, 0.0),
                v(-0.08, 1.32, 0.0),
                v(0.12, 1.17, 0.0),
                v(0.34, 1.22, 0.0),
                v(0.42, 1.02, 0.0),
            ],
            0.03,
            12,
        )
        .bent(
            &[v(0.42, 1.04, 0.0), v(0.24, 0.5, 0.0), v(-0.02, 0.07, 0.0)],
            0.045,
            12,
        )
        .block(v(0.34, 0.07, 0.24), 0.02, v(0.02, 0.035, 0.0), FLAT);
        for k in 0..16_u8 {
            let t = (f32::from(k) + 1.0) / 17.0;
            let foot = v(-0.02, 0.07, 0.0).lerp(v(0.42, 1.04, 0.0), t);
            let top = v(-0.17, 1.24, 0.0).lerp(v(0.4, 1.16, 0.0), t);
            p.rod(
                foot,
                v(foot.x * 0.35 + top.x * 0.65, top.y - 0.06, 0.0),
                0.0022,
                5,
            );
        }
    });
    let mut stool = place.moved(step(1.3, 0.0, -0.1, -0.9));
    stool.of(Skin::Velvet, |p| {
        p.turned(
            &[(0.16, 0.36), (0.2, 0.4), (0.19, 0.45), (0.001, 0.46)],
            22,
            Vec3::ZERO,
            FLAT,
        );
    });
    stool.of(Skin::Wood, |p| {
        p.turned(
            &[(0.18, 0.0), (0.17, 0.02), (0.03, 0.06), (0.03, 0.37)],
            18,
            Vec3::ZERO,
            FLAT,
        );
    });
}

/// The wall that the gallery's runner goes up is a corridor to whoever lives there.
fn corridor(set: &mut Set) {
    let turn = Quat::from_rotation_z(-FRAC_PI_2);
    let world = Mat4::from_rotation_translation(turn, v(-super::plan::WIDE, 8.2, 5.55));
    let mut place = set.at(world, Kind::Prop, When::Both);
    let mut table = place.moved(step(0.2, 0.0, -1.05, 0.0));
    super::furniture::table(&mut table, 0.7, 0.34, 0.76);
    super::furniture::lamp(&mut table, v(0.0, 0.76, 0.0), 0.44);
    chair(&mut place.moved(step(1.35, 0.0, -1.0, 0.0)));
    super::furniture::parlour_palm(&mut place.moved(step(-1.0, 0.0, -1.1, 0.0)), 1.5, 900);
}

/// A coconut that starts at `home`.
fn coconut(scene: &mut Scene, stuff: &Stuff, name: &'static str, home: Vec3, green: bool) -> Item {
    let husk = if green {
        stuff.matt(0x7c6a34)
    } else {
        stuff.matt(0x6b4a2a)
    };
    let mut nut = Parts::new();
    nut.sheet(26, 18, |u, w| {
        let (a, b) = (-u * TAU, w * PI);
        let ridge = 1.0 + 0.035 * (a * 3.0).cos() * b.sin() + 0.008 * (a * 23.0).sin() * b.sin();
        let r = NUT * ridge;
        let at = v(
            a.cos() * b.sin() * r,
            -b.cos() * r * 1.12,
            a.sin() * b.sin() * r,
        );
        (at, [a * NUT, b * NUT])
    });
    let mut eyes = Parts::new();
    for k in 0..3_u8 {
        let a = f32::from(k) / 3.0 * TAU;
        eyes.egg(
            v(0.014, 0.008, 0.014),
            v(a.cos() * 0.035, NUT * 1.075, a.sin() * 0.035),
            FLAT,
        );
    }
    let home = Pose3::new(home, Quat::from_rotation_x(0.9));
    let parts = vec![
        nut.spawn(scene, husk, "coconut", home),
        eyes.spawn(scene, stuff.matt(0x24180f), "coconut-eyes", home),
    ];
    Item {
        name,
        parts,
        half: Vec3::splat(NUT),
        home,
        mass: 1.6,
        hold: Quat::from_rotation_x(0.5),
        nature: Nature {
            ball: true,
            ..Nature::PLAIN.with_bounce(0.3).with_density(0.7).kicked()
        },
    }
}

/// Everything loose but the piano, in the order of the indices in `state.rs`.
pub fn items(scene: &mut Scene, stuff: &Stuff) -> Vec<Item> {
    let bucket = things::bucket(scene, stuff, Pose3::new(HOOK, Quat::from_rotation_y(0.4)));
    let mut items = vec![Item {
        name: "fire bucket",
        ..bucket
    }];
    for at in NUTS {
        items.push(coconut(scene, stuff, "coconut", at, false));
    }
    for k in 0..3_u8 {
        let x = (f32::from(k) - 1.0) * 0.27;
        let at = v(
            CROWN.x - 0.28 + x,
            GALLERY + 0.72 + NUT + 0.004,
            CROWN.z + 0.1,
        );
        items.push(coconut(scene, stuff, "coconut", at, true));
    }
    items
}

/// What moves at the side.
#[derive(Clone, Debug)]
pub struct Gear {
    tray: NodeId,
    bell: [NodeId; 2],
    cord: NodeId,
    hats: Vec<(NodeId, Vec3, Vec3, Quat)>,
    pot: NodeId,
    stream: NodeId,
    lamps: Vec<(NodeId, NodeId, Cell)>,
    /// Those that are there in 1936 only.
    pub film: Vec<NodeId>,
}

/// Where the lamp of a room hangs from, in the room's own space.
fn hook(cell: Cell) -> Vec3 {
    let right = match cell {
        Cell::Study | Cell::Loft => 0.0,
        Cell::Bed => 0.95,
        Cell::Parlour => -0.9,
        _ => 0.0,
    };
    let deep = if matches!(cell, Cell::Bar | Cell::Safe | Cell::Desk) {
        1.2
    } else {
        1.75
    };
    v(right, cell.size().y, -deep)
}

/// Where the light of the lamp in `cell` comes from.
pub fn light(cell: Cell) -> Vec3 {
    let hang = length(cell);
    let at = hook(cell) - Vec3::Y * (hang + 0.1);
    cell.foot() + cell.turn() * at
}

fn length(cell: Cell) -> f32 {
    match cell {
        Cell::Bed | Cell::Parlour => 1.3,
        Cell::Safe => 0.5,
        _ => 0.75,
    }
}

/// Builds what moves.
pub fn gear(scene: &mut Scene, stuff: &Stuff, skins: &Skins) -> Gear {
    let brass = stuff.metal(0xcda24e, 0.22);
    let origin = Pose3::new(Vec3::ZERO, FLAT);
    let mut film = Vec::new();
    let mut tray = Parts::new();
    tray.turned(
        &[
            (0.001, -0.02),
            (0.1, -0.016),
            (0.17, 0.0),
            (0.185, 0.03),
            (0.192, 0.034),
            (0.178, 0.004),
            (0.1, -0.008),
            (0.001, -0.012),
        ],
        36,
        Vec3::ZERO,
        FLAT,
    );
    let tray = tray.spawn(scene, brass, "tray", Pose3::new(TRAY, FLAT));

    let at = Pose3::new(BELL, FLAT);
    let mut foot = Parts::new();
    foot.turned(
        &[
            (0.07, -0.038),
            (0.07, -0.028),
            (0.06, -0.02),
            (0.02, -0.018),
            (0.012, 0.0),
        ],
        28,
        Vec3::ZERO,
        FLAT,
    );
    let foot = foot.spawn(scene, stuff.metal(0x35363a, 0.4), "desk-bell-foot", at);
    let mut dome = Parts::new();
    dome.turned(
        &[
            (0.062, -0.018),
            (0.064, -0.014),
            (0.058, 0.012),
            (0.038, 0.034),
            (0.012, 0.042),
            (0.008, 0.044),
            (0.008, 0.055),
            (0.015, 0.058),
            (0.014, 0.066),
            (0.001, 0.068),
        ],
        34,
        Vec3::ZERO,
        FLAT,
    );
    let dome = dome.spawn(scene, brass, "desk-bell", at);

    let mut cord = Parts::new();
    cord.rod(Vec3::ZERO, Vec3::Y * 2.9, 0.007, 6);
    cord.turned(
        &[
            (0.001, -0.07),
            (0.028, -0.06),
            (0.03, -0.02),
            (0.014, 0.0),
            (0.02, 0.012),
            (0.001, 0.02),
        ],
        18,
        Vec3::ZERO,
        FLAT,
    );
    let cord = cord.spawn(
        scene,
        skins.of(Skin::Velvet).1,
        "bath-cord",
        Pose3::new(CORD, FLAT),
    );

    // The hats of the porter who is always somewhere else: where each starts and comes up to.
    let felt = stuff.matt(0x7a2028).with_double_sided(true);
    let desk = Cell::Desk.foot();
    let places: [(Vec3, Vec3, Quat); HATS] = [
        (
            desk + v(-0.75, 0.85, -0.95),
            desk + v(-0.75, 1.42, -0.95),
            FLAT,
        ),
        (
            desk + v(0.62, 0.6, -0.95),
            desk + v(0.5, 1.5, -0.95),
            Quat::from_rotation_z(-0.12),
        ),
        (
            desk + v(1.65, 0.25, -0.75),
            desk + v(1.65, 0.93, -0.7),
            Quat::from_rotation_z(0.1),
        ),
        (
            desk + v(1.32, 0.9, -0.62),
            desk + v(1.25, 1.75, -0.6),
            Quat::from_rotation_z(-0.3),
        ),
        (
            desk + v(-1.1, 4.5, 0.05),
            desk + v(-1.1, 3.72, 0.08),
            Quat::from_rotation_z(PI),
        ),
        (
            HOLLOW + v(0.0, -0.5, 0.0),
            HOLLOW + v(0.3, 0.32, 0.2),
            Quat::from_rotation_z(-0.25),
        ),
    ];
    let hats = places
        .into_iter()
        .map(|(from, to, turn)| {
            let mut hat = Parts::new();
            // A pillbox with a strap, as porters wear.
            hat.turned(
                &[
                    (0.094, 0.0),
                    (0.1, 0.0),
                    (0.1, 0.075),
                    (0.092, 0.084),
                    (0.001, 0.086),
                ],
                30,
                Vec3::ZERO,
                FLAT,
            )
            .bent(
                &[
                    v(-0.098, 0.01, 0.0),
                    v(-0.07, -0.13, 0.02),
                    v(0.0, -0.18, 0.03),
                    v(0.07, -0.13, 0.02),
                    v(0.098, 0.01, 0.0),
                ],
                0.005,
                6,
            );
            for k in 0..9_u8 {
                let a = f32::from(k) / 9.0 * TAU;
                hat.egg(
                    Vec3::splat(0.009),
                    v(a.cos() * 0.1, 0.04, a.sin() * 0.1),
                    FLAT,
                );
            }
            let node = hat.spawn(scene, felt, "porter-hat", Pose3::new(from, turn));
            (node, from, to, turn)
        })
        .collect();

    let mut pot = Parts::new();
    teapot(&mut pot, Vec3::ZERO);
    let pot = pot.spawn(scene, skins.of(Skin::Enamel).1, "tea-pot", origin);
    let mut stream = Parts::new();
    stream.cone(Vec3::ZERO, Vec3::NEG_Y, 0.006, 0.0035, 8);
    let stream = stream.spawn(scene, stuff.plastic(0x8a4a1c), "tea-stream", origin);
    film.push(stream);

    let (dead, lit) = skins.of(Skin::Lamp);
    let _ = dead;
    let lamps = Cell::ALL
        .into_iter()
        .map(|cell| {
            let hang = length(cell);
            let at = Pose3::new(cell.foot() + cell.turn() * hook(cell), cell.turn());
            let mut frame = Parts::new();
            frame
                .turned(
                    &[(0.001, 0.0), (0.09, -0.004), (0.08, -0.03), (0.015, -0.05)],
                    20,
                    Vec3::ZERO,
                    FLAT,
                )
                .rod(Vec3::ZERO, Vec3::NEG_Y * hang, 0.008, 8)
                .egg(v(0.045, 0.06, 0.045), Vec3::NEG_Y * hang, FLAT);
            let mut shade = Parts::new();
            for k in 0..5_u8 {
                let a = f32::from(k) / 5.0 * TAU;
                let way = v(a.cos(), 0.0, a.sin());
                let root = Vec3::NEG_Y * hang;
                let end = root + way * 0.27 + Vec3::Y * 0.05;
                frame.bent(
                    &[
                        root,
                        root + way * 0.12 - Vec3::Y * 0.07,
                        root + way * 0.25 - Vec3::Y * 0.02,
                        end,
                    ],
                    0.009,
                    8,
                );
                shade.turned(
                    &[(0.03, 0.0), (0.066, 0.055), (0.075, 0.12), (0.07, 0.125)],
                    16,
                    end,
                    FLAT,
                );
            }
            let frame = frame.spawn(scene, brass, "chandelier", at);
            let shade = shade.spawn(scene, lit, "chandelier-shade", at);
            things::unshadowed(scene, shade);
            things::unshadowed(scene, frame);
            (frame, shade, cell)
        })
        .collect();
    let _ = (EDGE, RAIL, PERCH);
    Gear {
        tray,
        bell: [foot, dome],
        cord,
        hats,
        pot,
        stream,
        lamps,
        film,
    }
}

impl Gear {
    /// The bell and the cord as things to use.
    pub fn toys(&self) -> Vec<Toy> {
        vec![
            Toy {
                name: "bell",
                verb: "Ring",
                focus: BELL,
                radius: 0.16,
                parts: self.bell.to_vec(),
                states: 1,
                start: 0,
                wheel: None,
            },
            Toy {
                name: "cord",
                verb: "Pull",
                focus: CORD,
                radius: 0.18,
                parts: vec![self.cord],
                states: 1,
                start: 0,
                wheel: None,
            },
        ]
    }

    /// The shades of the lamps, which burn in 1936.
    pub fn shades(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.lamps.iter().map(|(_, shade, _)| *shade)
    }

    /// The porter's hats.
    pub fn hats(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.hats.iter().map(|(hat, ..)| *hat)
    }

    /// Puts everything where `hotel` has it.
    pub fn draw(&self, scene: &mut Scene, hotel: &Hotel) {
        let mut put = |node: NodeId, at: Vec3, turn: Quat, scale: Vec3| {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_position(at);
                node.set_rotation(turn);
                node.set_scale(scale);
            }
        };
        put(
            self.tray,
            TRAY,
            Quat::from_rotation_x(-1.05 * hotel.tipped),
            Vec3::ONE,
        );
        let scenes = &hotel.scenes;
        let ring = (scenes.since * 60.0).sin() * (-scenes.since * 9.0).exp();
        let rung = if scenes.rings > 0 { ring * 0.05 } else { 0.0 };
        put(self.bell[1], BELL, Quat::from_rotation_z(rung), Vec3::ONE);
        let pulled = scenes.bath.map_or(0.0, |t| (t * 2.4).min(PI).sin() * 0.14);
        put(self.cord, CORD - Vec3::Y * pulled, FLAT, Vec3::ONE);
        for ((node, from, to, turn), up) in self.hats.iter().zip(scenes.hats) {
            let spin = Quat::from_rotation_y((1.0 - up) * 2.5);
            let small = Vec3::splat(if up > 0.02 { 1.0 } else { 0.001 });
            put(*node, from.lerp(*to, up), *turn * spin, small);
        }
        // The pot goes round by itself: up, over a cup, tilts, and back; then the other cup.
        let wall = on_east_wall();
        let t = scenes.tea;
        let half = ROUND * 0.5;
        let side = if t < half { -1.0 } else { 1.0 };
        let k = t.rem_euclid(half) / half;
        let lift = super::fall::smooth(k / 0.18) * (1.0 - super::fall::smooth((k - 0.72) / 0.2));
        let tilt =
            super::fall::smooth((k - 0.22) / 0.12) * (1.0 - super::fall::smooth((k - 0.58) / 0.1));
        let rest = v(0.02, 0.725, 0.02);
        let over = v(side * 0.36, 1.02, 0.13);
        let own = rest.lerp(over, lift);
        // Its spout is to its left.
        let turn = Quat::from_rotation_y(if side < 0.0 { PI } else { 0.0 } * lift)
            * Quat::from_rotation_z(0.75 * tilt);
        put(self.pot, TEA + wall * own, wall * turn, Vec3::ONE);
        let spout = own + turn * v(-0.15, 0.125, 0.0);
        let fall = (spout.y - 0.76).max(0.0);
        let flows = if tilt > 0.85 { fall } else { 0.0 };
        put(
            self.stream,
            TEA + wall * spout,
            wall,
            Vec3::new(1.0, flows.max(0.0005), 1.0),
        );
        for (frame, shade, cell) in &self.lamps {
            let swing = hotel.swings[*cell as usize].angle;
            let turn =
                cell.turn() * Quat::from_rotation_z(swing.x) * Quat::from_rotation_x(swing.y);
            let at = cell.foot() + cell.turn() * hook(*cell);
            put(*frame, at, turn, Vec3::ONE);
            put(*shade, at, turn, Vec3::ONE);
        }
    }
}
