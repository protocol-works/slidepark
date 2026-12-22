//! The hall: timber walls and roof, the tank, the floor one arrives on, and the room behind the sky.

use relic::prelude::*;

use super::plan::{
    BACK, BRIDGE, BRIDGE_SIZE, CLOTH, EAVES, EDGE, FLOOR, FRONT, HALL, RENT, RIDGE, SEAM,
};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;
use crate::zone::{BuildCtx, BuildResult, Collider};

/// The slide in and the slide out: the middles of their mouths.
pub const LIP: Vec3 = Vec3::new(0.5, 1.1, FRONT);
pub const MOUTH: Vec3 = Vec3::new(BRIDGE.x, BRIDGE.y + 1.05, BACK);
/// Half the side of the square holes behind them.
const HOLE: f32 = 0.93;
/// Half the width of the room behind the sky, and its height.
const BEHIND: (f32, f32) = (2.4, 3.3);
/// The hole in the roof today: from where to where along the hall, and how far up its slope.
pub const BREACH: (f32, f32) = (-7.2, 1.6);

/// What the hall is made of.
#[derive(Clone, Copy, Debug)]
pub struct Skins {
    pub boards: StandardMaterial,
    pub concrete: StandardMaterial,
    pub jetty: StandardMaterial,
    pub tower: StandardMaterial,
    pub rock: StandardMaterial,
    pub ply: StandardMaterial,
    pub waves: StandardMaterial,
    pub canvas: StandardMaterial,
    pub timber: StandardMaterial,
    pub iron: StandardMaterial,
}

impl Skins {
    /// Loads them.
    pub fn new(ctx: &mut BuildCtx<'_>, scene: &mut Scene, stuff: &Stuff) -> BuildResult<Self> {
        let mut skin = |name: &str, tile: f32| -> BuildResult<StandardMaterial> {
            Ok(ctx.material(scene, name, tile)?.with_rim(0.0))
        };
        let (boards, jetty, tower) = (
            skin("boards", 2.4)?,
            skin("jetty", 1.0)?,
            skin("tower", 1.5)?,
        );
        let (rock, ply, waves) = (skin("rock", 2.2)?, skin("ply", 1.6)?, skin("waves", 1.7)?);
        let canvas = skin("canvas", 1.8)?;
        Ok(Self {
            boards: boards.with_normal_scale(0.55),
            concrete: ctx
                .assets
                .material(scene, "cinema", "concrete", 2.6)?
                .with_rim(0.0),
            jetty: jetty.with_normal_scale(0.6),
            tower: tower.with_normal_scale(0.4),
            rock,
            ply: ply.with_normal_scale(0.22),
            waves: waves.with_normal_scale(0.3),
            canvas: canvas.with_normal_scale(0.25),
            timber: stuff.timber(0x5a4733),
            iron: stuff.metal(0x3b3a39, 0.55),
        })
    }
}

/// The set while it is being put up.
pub struct Set<'a> {
    pub scene: &'a mut Scene,
    pub skins: Skins,
    pub colliders: Vec<Collider>,
    /// What gets no lightmap.
    pub loose: Vec<NodeId>,
}

impl Set<'_> {
    /// Adds `parts` where they were modelled.
    pub fn put(&mut self, parts: Parts, skin: StandardMaterial, name: &str) -> NodeId {
        parts.spawn(
            self.scene,
            skin,
            name,
            Pose3::new(Vec3::ZERO, Quat::IDENTITY),
        )
    }

    /// [`Self::put`] without a lightmap: for what is small or thin.
    pub fn trim(&mut self, parts: Parts, skin: StandardMaterial, name: &str) -> NodeId {
        let node = self.put(parts, skin, name);
        self.loose.push(node);
        node
    }

    /// A solid box from corner to corner, added to `parts` as well.
    pub fn solid(&mut self, parts: &mut Parts, a: Vec3, b: Vec3) {
        parts.cuboid((b - a).abs(), (a + b) * 0.5, Quat::IDENTITY);
        self.colliders.push(Collider::aabb(a, b));
    }
}

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Puts up the hall.
pub fn build(set: &mut Set<'_>) {
    let thick = 0.35;
    let skins = set.skins;
    // The side walls, in lengths, so that each gets its own light.
    for side in [-1.0_f32, 1.0] {
        let wall = side * HALL;
        let mut boards = Parts::new();
        let mut studs = Parts::new();
        let bays = 8_u8;
        let bay = (FRONT - BACK) / f32::from(bays);
        for k in 0..bays {
            let z = BACK + bay * f32::from(k);
            boards.cuboid(
                v(thick, EAVES - FLOOR, bay),
                v(
                    wall + side * thick * 0.5,
                    (EAVES + FLOOR) * 0.5,
                    z + bay * 0.5,
                ),
                Quat::IDENTITY,
            );
            if k > 0 {
                studs.cuboid(
                    v(0.2, EAVES - FLOOR, 0.22),
                    v(wall - side * 0.1, (EAVES + FLOOR) * 0.5, z),
                    Quat::IDENTITY,
                );
            }
        }
        for y in [2.9_f32, 5.9] {
            studs.cuboid(
                v(0.14, 0.18, FRONT - BACK),
                v(wall - side * 0.07, y, 0.0),
                Quat::IDENTITY,
            );
        }
        set.put(boards, skins.boards, "wall");
        set.trim(studs, skins.timber, "studs");
        set.colliders.push(Collider::aabb(
            v(wall, FLOOR - 1.0, BACK - 1.0),
            v(wall + side * thick, 14.0, FRONT + 1.0),
        ));
    }
    front(set, thick);
    back(set, thick);
    floors(set);
    roof(set);
}

/// The wall one comes in through, with the hole for the slide.
fn front(set: &mut Set<'_>, thick: f32) {
    let skins = set.skins;
    let mut wall = Parts::new();
    let (z0, z1) = (FRONT, FRONT + thick);
    let (left, right) = (LIP.x - HOLE, LIP.x + HOLE);
    set.solid(&mut wall, v(-HALL, FLOOR, z0), v(left, EAVES, z1));
    set.solid(&mut wall, v(right, FLOOR, z0), v(HALL, EAVES, z1));
    set.solid(&mut wall, v(left, LIP.y + HOLE, z0), v(right, EAVES, z1));
    set.solid(&mut wall, v(left, FLOOR, z0), v(right, LIP.y - HOLE, z1));
    gable(&mut wall, z0 + thick * 0.5, thick);
    set.put(wall, skins.boards, "wall");
    set.colliders
        .push(Collider::aabb(v(-HALL, EAVES, z0), v(HALL, 14.0, z1)));
    // One comes out of the slide, and does not climb back into it.
    set.colliders.push(Collider::aabb(
        v(left, FLOOR, z0 + 0.05),
        v(right, LIP.y + HOLE, z0 + 0.15),
    ));
    collar(set, LIP, 1.0);
}

/// The triangle over a wall at `z`.
fn gable(wall: &mut Parts, z: f32, thick: f32) {
    for side in [-1.0_f32, 1.0] {
        let z = z + side * thick * 0.5;
        wall.sheet(1, 6, |a, b| {
            let half = HALL * (1.0 - b);
            let x = (a - 0.5) * 2.0 * half * -side;
            let y = EAVES + (RIDGE - EAVES) * b;
            (v(-x, y, z), [x, y])
        });
    }
}

/// The ring of a slide's mouth and the plate it sits in; `out` is the way it faces along `z`.
fn collar(set: &mut Set<'_>, at: Vec3, out: f32) {
    let skins = set.skins;
    let paint = StandardMaterial::from_hex(0xc9b04a)
        .with_roughness(0.45)
        .with_rim(0.0);
    let into = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2 * out);
    let mut ring = Parts::new();
    ring.turned(
        &[
            (0.86, 0.32),
            (0.86, -0.06),
            (0.88, -0.1),
            (0.98, -0.1),
            (1.0, -0.06),
            (1.0, 0.32),
        ],
        32,
        at,
        into.inverse(),
    );
    set.trim(ring, paint, "collar");
    let mut plate = Parts::new();
    plate.turned(
        &[(0.99, -0.012), (1.42, -0.012), (1.42, 0.03)],
        32,
        at,
        into.inverse(),
    );
    for k in 0..12_u8 {
        let a = f32::from(k) / 12.0 * std::f32::consts::TAU;
        let bolt = at + v(a.cos() * 1.22, a.sin() * 1.22, -out * 0.012);
        plate.egg(v(0.028, 0.028, 0.02), bolt, Quat::IDENTITY);
    }
    set.trim(plate, skins.tower.with_color_hex(0x5a5f5c), "collar");
}

/// The wall behind the painted sky, the room behind that, and the slide out of it.
fn back(set: &mut Set<'_>, thick: f32) {
    let skins = set.skins;
    let z1 = CLOTH - 0.42;
    let z0 = z1 - 0.2;
    let (left, right) = (SEAM.x - RENT.x, SEAM.x + RENT.x);
    let (low, top) = (BRIDGE.y, SEAM.y + RENT.y);
    let mut wall = Parts::new();
    set.solid(&mut wall, v(-HALL, FLOOR, z0), v(left, EAVES, z1));
    set.solid(&mut wall, v(right, FLOOR, z0), v(HALL, EAVES, z1));
    set.solid(&mut wall, v(left, top, z0), v(right, EAVES, z1));
    set.solid(&mut wall, v(left, FLOOR, z0), v(right, low, z1));
    gable(&mut wall, (z0 + z1) * 0.5, 0.2);
    set.put(wall, skins.boards, "wall");
    set.colliders
        .push(Collider::aabb(v(-HALL, EAVES, z0), v(HALL, 14.0, z1)));

    let (half, high) = BEHIND;
    let (x0, x1) = (BRIDGE.x - half, BRIDGE.x + half);
    let mut room = Parts::new();
    for x in [x0 - thick, x1] {
        set.solid(
            &mut room,
            v(x, low - 0.3, BACK),
            v(x + thick, low + high, z0),
        );
    }
    set.solid(
        &mut room,
        v(x0, low + high, BACK),
        v(x1, low + high + 0.2, z0),
    );
    let (a, b) = (MOUTH.x - HOLE, MOUTH.x + HOLE);
    let (d, u) = (MOUTH.y - HOLE, MOUTH.y + HOLE);
    set.solid(&mut room, v(x0, low, BACK - thick), v(a, low + high, BACK));
    set.solid(&mut room, v(b, low, BACK - thick), v(x1, low + high, BACK));
    set.solid(&mut room, v(a, u, BACK - thick), v(b, low + high, BACK));
    set.solid(&mut room, v(a, low, BACK - thick), v(b, d, BACK));
    set.put(room, skins.boards, "behind");
    let mut floor = Parts::new();
    set.solid(&mut floor, v(x0, low - 0.3, BACK), v(x1, low, z0));
    // And over the gap to the bridge.
    set.solid(
        &mut floor,
        v(left, low - 0.1, z1),
        v(right, low, BRIDGE.z - BRIDGE_SIZE.z * 0.5),
    );
    set.put(floor, skins.ply, "behind-floor");
    collar(set, MOUTH, -1.0);
}

/// The floor one arrives on, the tank and its steps.
fn floors(set: &mut Set<'_>) {
    let skins = set.skins;
    let mut deck = Parts::new();
    // In two halves, for the light.
    for (a, b) in [(-HALL, 0.0), (0.0, HALL)] {
        deck.cuboid(
            v(b - a, 0.12, FRONT - EDGE),
            v((a + b) * 0.5, -0.06, (FRONT + EDGE) * 0.5),
            Quat::IDENTITY,
        );
    }
    set.put(deck, skins.boards.with_uv_scale(0.5, 0.5), "platform");
    set.colliders.push(Collider::aabb(
        v(-HALL, FLOOR - 0.5, EDGE),
        v(HALL, 0.0, FRONT),
    ));
    let mut tank = Parts::new();
    tank.cuboid(
        v(2.0 * HALL, 0.4, EDGE - CLOTH + 0.6),
        v(0.0, FLOOR - 0.2, (EDGE + CLOTH - 0.6) * 0.5),
        Quat::IDENTITY,
    );
    tank.cuboid(
        v(2.0 * HALL, -FLOOR - 0.12, 0.3),
        v(0.0, (FLOOR - 0.12) * 0.5, EDGE + 0.15),
        Quat::IDENTITY,
    );
    // A kerb at the edge of the tank.
    tank.block(
        v(2.0 * HALL, 0.12, 0.3),
        0.02,
        v(0.0, -0.045, EDGE + 0.13),
        Quat::IDENTITY,
    );
    set.colliders
        .push(Collider::floor(0.0, -1.0, 2.0 * HALL, 28.0, FLOOR));
    // Steps out of it on either side of the jetty.
    for (x0, x1) in [(-4.0, -2.6), (-0.4, 1.0)] {
        for k in 0..5_u8 {
            let k = f32::from(k);
            let y = -0.217 * (k + 1.0);
            set.solid(
                &mut tank,
                v(x0, FLOOR, EDGE - 0.3 * (k + 1.0)),
                v(x1, y, EDGE - 0.3 * k),
            );
        }
    }
    set.put(tank, skins.concrete, "tank");
}

/// The roof on its trusses. Today there is a hole in it, and the sun comes in.
fn roof(set: &mut Set<'_>) {
    let skins = set.skins;
    let slope = |side: f32, z0: f32, z1: f32, from: f32, to: f32| {
        let mut slab = Parts::new();
        let at = |k: f32, z: f32| v(side * HALL * (1.0 - k), EAVES + (RIDGE - EAVES) * k, z);
        for up in [0.0, 0.1] {
            slab.sheet(6, 3, |a, b| {
                let z = if (side > 0.0) == (up > 0.0) {
                    z1 + (z0 - z1) * a
                } else {
                    z0 + (z1 - z0) * a
                };
                let k = from + (to - from) * b;
                (at(k, z) + Vec3::Y * up, [k * 10.4, z])
            });
        }
        slab
    };
    set.put(slope(-1.0, BACK, FRONT, 0.0, 1.0), skins.boards, "roof");
    let (a, b) = BREACH;
    set.put(slope(1.0, BACK, a, 0.0, 1.0), skins.boards, "roof");
    set.put(slope(1.0, b, FRONT, 0.0, 1.0), skins.boards, "roof");
    set.put(slope(1.0, a, b, 0.0, 0.22), skins.boards, "roof");
    set.trim(slope(1.0, a, b, 0.22, 1.0), skins.boards, "film-roof");
    // What is left of the boards at the edges of the hole.
    let mut broken = Parts::new();
    for k in 0..26_u8 {
        let n = f32::from(k);
        let z = a + (b - a) * (n + 0.5) / 26.0;
        let long = 0.25 + 0.75 * ((n * 2.7).sin() * 0.5 + 0.5) * ((n * 0.9).cos() * 0.4 + 0.6);
        let (from, to) = if k % 2 == 0 {
            (0.22, 0.22 + long * 0.22)
        } else {
            (1.0 - long * 0.2, 1.0)
        };
        let at = |k: f32| v(HALL * (1.0 - k), EAVES + (RIDGE - EAVES) * k + 0.05, z);
        let (p, q) = (at(from), at(to));
        broken.cuboid(
            v((q - p).length(), 0.03, 0.29),
            (p + q) * 0.5 + Vec3::Y * (0.03 * (n * 1.9).sin()),
            Quat::from_rotation_z(-(RIDGE - EAVES).atan2(HALL))
                * Quat::from_rotation_x(0.06 * (n * 3.1).sin()),
        );
    }
    set.trim(broken, skins.boards, "today-broken-roof");
    set.colliders
        .push(Collider::aabb(v(-HALL, RIDGE, BACK), v(HALL, 14.0, FRONT)));

    let mut truss = Parts::new();
    for k in 0..7_u8 {
        let z = -14.25 + 4.75 * f32::from(k);
        if z < CLOTH {
            continue;
        }
        let chord = EAVES - 0.1;
        truss.cuboid(v(2.0 * HALL, 0.26, 0.2), v(0.0, chord, z), Quat::IDENTITY);
        let mut beam = |a: Vec3, b: Vec3, w: f32| {
            let turn = Quat::from_rotation_arc(Vec3::X, (b - a).normalize_or(Vec3::X));
            truss.cuboid(v((b - a).length(), w, w * 0.8), (a + b) * 0.5, turn);
        };
        for side in [-1.0_f32, 1.0] {
            beam(v(side * HALL, EAVES, z), v(0.0, RIDGE - 0.12, z), 0.22);
            beam(v(side * 4.6, chord, z), v(side * 4.6, 10.1, z), 0.14);
            beam(
                v(side * 4.6, chord, z),
                v(side * 0.1, RIDGE - 0.35, z),
                0.13,
            );
            beam(v(side * 4.6, chord, z), v(side * 8.2, 9.05, z), 0.12);
            beam(v(side * HALL, 6.7, z), v(side * 7.9, chord, z), 0.17);
        }
        beam(v(0.0, chord, z), v(0.0, RIDGE - 0.2, z), 0.15);
    }
    set.trim(truss, skins.timber, "truss");
}
