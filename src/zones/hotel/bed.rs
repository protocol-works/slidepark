//! Door 1: a big brass bed that folds out of the wall over the hole, and somebody in it who had been
//! asleep. Its head is at the open front of the room, so that the whole house sees who sits up.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::doors::Leaf;
use super::fall::smooth;
use super::kit::{Kind, Set, Skin, Skins, When, room, step};
use super::plan::{Cell, DOOR_1, FRONT, HOLE_BACK, THICK, WALLS};
use super::slab::Slab;
use super::state::Hotel;
use crate::interact::film::Year;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things;

/// How long it is, how wide, and how high one lies on it.
const LONG: f32 = FRONT - HOLE_BACK - 0.04;
const WIDE: f32 = DOOR_1.1 - DOOR_1.0 - 0.04;
const TOP: f32 = 0.38;
/// How far it folds up.
const FOLDS: f32 = -FRAC_PI_2 * 0.97;
/// Where the sleeper's hips are, in the space of the bed, and how much nearer to the pillow they are
/// once there is a piano on their feet.
const HIPS: Vec3 = Vec3::new(-0.52, TOP + 0.09, LONG - 0.80);
const SHRINKS: f32 = 0.28;
/// From there up: the shoulders and the brim of the cap.
const SHOULDERS: f32 = 0.5;
const CAP: f32 = 0.74;
/// Where the lamp beside it stands, in the space of the room.
const LAMP: Vec3 = Vec3::new(1.19, 0.5, -0.4);

/// Seconds after the bang until the lamp is on and until the sleeper is up, how long that lasts,
/// and when the light goes out again.
const SNAPS: f32 = 0.22;
const STARTS: f32 = 0.34;
const STAYS: f32 = 3.2;
pub const OUT: f32 = 5.2;

/// The bed's own space: the middle of its hinge edge, on the floor of its room, `+Y` up from that
/// floor and `+Z` towards the front of the house.
pub fn hinge() -> Pose3 {
    let y = (DOOR_1.0 + DOOR_1.1) * 0.5;
    let at = Vec3::new(WALLS[1] - THICK * 0.5, y, HOLE_BACK);
    Pose3::new(at, Cell::Bed.turn())
}

/// Where the light of the lamp comes from.
pub fn light() -> Vec3 {
    Cell::Bed.at(LAMP.x - 0.25, LAMP.y + 0.75, -0.35)
}

/// Where whoever sits up in it is, for the lamp on them.
pub fn sits() -> Vec3 {
    let bed = hinge();
    bed.position + bed.rotation * (HIPS + Vec3::Y * 0.4)
}

/// Whoever sleeps there, as empty as everybody else, and the lamp.
#[derive(Clone, Copy, Debug)]
pub struct Sleeper {
    shirt: NodeId,
    arms: NodeId,
    cap: NodeId,
    lamp: NodeId,
}

impl Sleeper {
    /// Every node.
    pub fn nodes(&self) -> [NodeId; 4] {
        [self.shirt, self.arms, self.cap, self.lamp]
    }
}

/// Whether the lamp is on, `alarm` seconds after the bang.
pub fn burns(alarm: Option<f32>) -> bool {
    alarm.is_some_and(|t| (SNAPS..OUT).contains(&t))
}

/// How far up the sleeper sits: `0.0` lies, `1.0` is bolt upright, and a little more is on the way
/// there.
pub fn upright(alarm: Option<f32>) -> f32 {
    let Some(t) = alarm.map(|t| t - STARTS).filter(|t| *t > 0.0) else {
        return 0.0;
    };
    let up = 1.0 - (-t * 13.0).exp() * (t * 17.0).cos();
    up * (1.0 - smooth((t - STAYS) / 0.35))
}

/// What stands beside it: the table, and the lamp while it is out.
pub fn beside(set: &mut Set) {
    let mut place = set.at(room(Cell::Bed), Kind::Prop, When::Both);
    let mut table = place.moved(step(LAMP.x, 0.0, LAMP.z, 0.0));
    table.of(Skin::Wood, |p| {
        p.slab(
            Vec3::new(0.4, 0.03, 0.36),
            0.01,
            Vec3::Y * 0.485,
            Quat::IDENTITY,
        )
        .slab(
            Vec3::new(0.34, 0.12, 0.3),
            0.01,
            Vec3::Y * 0.41,
            Quat::IDENTITY,
        );
        for (x, z) in [
            (-0.15, -0.13),
            (0.15, -0.13),
            (-0.15, 0.13),
            (0.15, 0.13_f32),
        ] {
            p.rod(Vec3::new(x, 0.0, z), Vec3::new(x, 0.38, z), 0.018, 8);
        }
    });
    table.of(Skin::Brass, |p| {
        p.turned(
            &[(0.09, 0.0), (0.08, 0.02), (0.02, 0.05), (0.014, 0.3)],
            16,
            Vec3::Y * 0.5,
            Quat::IDENTITY,
        );
    });
    table.of(Skin::Paper, |p| {
        shade(p, 1.0);
    });
}

/// Its shade, in the space of the table.
fn shade(p: &mut Parts, grow: f32) {
    p.turned(
        &[(0.17 * grow, 0.74), (0.09 * grow, 0.96)],
        26,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
}

/// The bed itself, which is a door.
pub fn leaf(scene: &mut Scene, skins: &Skins) -> Leaf {
    let hinge = hinge();
    let flat = Quat::IDENTITY;
    let v = Vec3::new;
    let mut frame = Parts::new();
    frame.slab(v(WIDE, 0.1, LONG), 0.02, v(0.0, 0.05, LONG * 0.5), flat);
    // Head and foot of brass: posts with balls on them, and rods under a rail in a bow.
    let mut brass = Parts::new();
    for (z, high, bow) in [(LONG - 0.05, 0.62_f32, 0.24_f32), (0.05, 0.5, 0.1)] {
        for side in [-1.0_f32, 1.0] {
            let x = side * (WIDE * 0.5 - 0.05);
            brass.rod(v(x, 0.0, z), v(x, high, z), 0.03, 14).egg(
                Vec3::splat(0.055),
                v(x, high + 0.05, z),
                flat,
            );
        }
        let half = WIDE * 0.5 - 0.05;
        let rail = |t: f32| v(half * t, high - 0.04 + bow * (1.0 - t * t), z);
        let line: Vec<Vec3> = (0..=20_u8)
            .map(|k| rail(f32::from(k) / 10.0 - 1.0))
            .collect();
        brass.bent(&line, 0.024, 10);
        brass.rod(v(-half, 0.3, z), v(half, 0.3, z), 0.018, 10);
        for k in 0..9_u8 {
            let t = (f32::from(k) + 1.0) / 5.0 - 1.0;
            let top = rail(t);
            brass.rod(top.with_y(0.3), top, 0.0095, 8);
        }
    }
    let mut mattress = Parts::new();
    mattress.slab(
        v(WIDE - 0.14, 0.26, LONG - 0.18),
        0.07,
        v(0.0, TOP - 0.13, LONG * 0.5),
        flat,
    );
    let mut sheets = Parts::new();
    for x in [-0.5_f32, 0.46] {
        sheets.slab(
            v(0.8, 0.17, 0.44),
            0.08,
            v(x, TOP + 0.07, LONG - 0.36),
            Quat::from_rotation_x(-0.2),
        );
    }
    // The counterpane, with somebody's legs under it and turned down at the top.
    let end = LONG - 0.66;
    sheets.sheet(44, 34, |a, b| {
        let x = (a - 0.5) * (WIDE - 0.04);
        let z = 0.12 + (1.0 - b) * (end - 0.12);
        let legs = (-((x - HIPS.x) / 0.21).powi(2)).exp() * (0.10 + 0.09 * z / end);
        let feet = (-((x - HIPS.x) / 0.17).powi(2) - ((z - 0.62) / 0.13).powi(2)).exp() * 0.13;
        let hem = (1.0 - (2.0 * a - 1.0).abs().powi(8)).max(0.0);
        let turned = 0.03 * smooth((z - end + 0.24) / 0.05);
        let crease = 0.007 * (x * 27.0 + z * 8.0).sin() + 0.006 * (z * 23.0 - x * 11.0).sin();
        let y = 0.2 + (TOP - 0.2 + 0.035 + legs + feet + turned + crease) * hem;
        (v(x, y, z), [x, z])
    });
    let wood = skins.of(Skin::Wood).1;
    let nodes = vec![
        frame.spawn(scene, wood, "door-bed", hinge),
        brass.spawn(scene, skins.of(Skin::Brass).1, "door-bed-brass", hinge),
        mattress.spawn(scene, skins.of(Skin::Ticking).1, "door-bed-mattress", hinge),
        sheets.spawn(scene, skins.of(Skin::Linen).1, "door-bed-sheets", hinge),
    ];
    Leaf {
        nodes,
        door: 0,
        hinge,
        axis: Vec3::X,
        open: FOLDS,
    }
}

/// Whoever is in it: a nightshirt, two sleeves that fly up, and a cap with a tassel.
pub fn sleeper(scene: &mut Scene) -> Sleeper {
    let v = Vec3::new;
    let flat = Quat::IDENTITY;
    let hinge = hinge();
    let mut shirt = Parts::new();
    // Flatter than wide, with shoulders, and an open collar with nothing in it.
    let mut trunk = Parts::new();
    trunk.turned(
        &[
            (0.21, -0.06),
            (0.205, 0.1),
            (0.2, 0.28),
            (0.215, 0.4),
            (0.2, 0.47),
            (0.12, 0.53),
            (0.075, 0.55),
            (0.082, 0.6),
            (0.066, 0.6),
            (0.06, 0.54),
        ],
        30,
        Vec3::ZERO,
        flat,
    );
    shirt.add(&trunk.mesh(), Mat4::from_scale(v(1.0, 1.0, 0.66)));
    for k in 0..4_u8 {
        shirt.egg(
            Vec3::splat(0.012),
            v(0.0, 0.18 + 0.09 * f32::from(k), -0.142),
            flat,
        );
    }
    let mut arms = Parts::new();
    for side in [-1.0_f32, 1.0] {
        // From the shoulder out and up, wide at the cuff, and a glove with its fingers spread.
        let (a, b, c) = (
            v(side * 0.17, 0.0, 0.0),
            v(side * 0.36, 0.17, -0.05),
            v(side * 0.42, 0.45, -0.07),
        );
        arms.cone(a, b, 0.075, 0.07, 14)
            .cone(b, c, 0.07, 0.092, 14)
            .egg(Vec3::splat(0.072), b, flat)
            .egg(v(0.045, 0.055, 0.026), c + v(side * 0.01, 0.06, 0.0), flat);
        for k in 0..5_u8 {
            let turn = (f32::from(k) - 2.0) * 0.36 - side * 0.1;
            let way = v(turn.sin(), turn.cos(), 0.0);
            let palm = c + v(side * 0.01, 0.07, 0.0);
            arms.rod(palm, palm + way * 0.12, 0.0135, 7);
        }
    }
    let mut cap = Parts::new();
    // Over the head that is not there, and down to one side.
    let line = [
        v(0.0, 0.0, 0.0),
        v(0.0, 0.16, 0.0),
        v(0.06, 0.31, 0.01),
        v(0.21, 0.37, 0.02),
        v(0.33, 0.27, 0.03),
        v(0.37, 0.12, 0.03),
    ];
    let wide = [0.15_f32, 0.145, 0.115, 0.075, 0.042, 0.016];
    for (pair, r) in line.windows(2).zip(wide.windows(2)) {
        cap.cone(pair[0], pair[1], r[0], r[1], 20);
        cap.egg(Vec3::splat(r[1] * 0.99), pair[1], flat);
    }
    cap.ring(Vec3::ZERO, Vec3::Y, 0.155, 0.028)
        .egg(Vec3::splat(0.062), v(0.37, 0.06, 0.03), flat);
    let mut lamp = Parts::new();
    shade(&mut lamp, 1.03);
    let lit = StandardMaterial::new([1.0, 0.84, 0.56], 0.0, 0.8)
        .with_emissive(1.0)
        .with_double_sided(true)
        .with_rim(0.0);
    let beside = Pose3::new(Cell::Bed.at(LAMP.x, 0.0, -LAMP.z), Cell::Bed.turn());
    // Whiter than any sheet: it is all one sees of them.
    let linen = plain(0xb9b5aa, 0.85, 0.0);
    let own = Sleeper {
        shirt: shirt.spawn(scene, linen, "sleeper", hinge),
        arms: arms.spawn(scene, linen, "sleeper-arms", hinge),
        cap: cap.spawn(scene, linen, "sleeper-cap", hinge),
        lamp: lamp.spawn(scene, lit, "bed-lamp", beside),
    };
    for node in own.nodes() {
        things::unshadowed(scene, node);
    }
    own
}

impl Sleeper {
    /// Puts them where `hotel` has them; `folds` is how the bed has turned about its hinge.
    pub fn draw(&self, scene: &mut Scene, hotel: &Hotel, folds: Quat) {
        let film = hotel.year == Year::Film;
        let alarm = hotel.alarm;
        scene.set_visible(self.lamp, film && burns(alarm));
        let up = upright(alarm);
        let t = alarm.map_or(9.0, |t| t - STARTS);
        // Down, the head is on the pillow; up, it looks round at the house.
        let lean = Quat::from_rotation_x(1.42 * (1.0 - up));
        let shakes = 0.05 * (t * 31.0).sin() * (-t * 0.8).exp() * up.clamp(0.0, 1.0);
        let round = Quat::from_rotation_y(shakes);
        let hips = HIPS + Vec3::Z * SHRINKS * up.clamp(0.0, 1.0);
        let bed = hinge();
        let frame = bed.rotation * folds;
        let mut put = |node: NodeId, at: Vec3, turn: Quat| {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_position(bed.position + frame * at);
                node.set_rotation(frame * turn);
            }
        };
        let turn = lean * round;
        put(self.shirt, hips, turn);
        // The arms go up with a will of their own, and shake.
        let fright = up.clamp(0.0, 1.1);
        let raise = Quat::from_rotation_x(-2.6 * (1.0 - fright));
        let shoulders = hips + turn * Vec3::Y * SHOULDERS;
        put(self.arms, shoulders, turn * raise);
        // The cap stays where it was for a moment, which is over the head.
        let hop = 4.0 * 0.34 * ((t - 0.05) / 0.62).clamp(0.0, 1.0);
        let hop = hop * (1.0 - ((t - 0.05) / 0.62).clamp(0.0, 1.0));
        let spin = Quat::from_rotation_y(TAU * smooth((t - 0.05) / 0.62));
        put(self.cap, hips + turn * Vec3::Y * (CAP + hop), turn * spin);
    }
}
