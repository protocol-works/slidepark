//! The hall: timber walls and roof, the tank and the floor one arrives on.

use relic::prelude::*;

use super::plan::{BACK, BRIDGE, CLOTH, EAVES, EDGE, FLOOR, FRONT, HALL, RIDGE};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things::{Stuff, unshadowed};
use crate::zone::{BuildCtx, BuildResult, Collider};

/// The slide in and the slide out: the middles of their mouths.
pub const LIP: Vec3 = Vec3::new(0.5, 1.1, FRONT);
pub const MOUTH: Vec3 = Vec3::new(BRIDGE.x, BRIDGE.y + 1.05, BACK);
/// Half the side of the square holes behind them.
pub const HOLE: f32 = 0.93;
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
            boards: boards.with_normal_scale(0.32),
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
                    v(EAVES - FLOOR, 0.2, 0.22),
                    v(wall - side * 0.1, (EAVES + FLOOR) * 0.5, z),
                    Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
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
pub fn gable(wall: &mut Parts, z: f32, thick: f32) {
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
pub fn collar(set: &mut Set<'_>, at: Vec3, out: f32) {
    let skins = set.skins;
    let paint = skins.tower.with_color_hex(0xd8b64a).with_roughness(0.62);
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
        72,
        at,
        into.inverse(),
    );
    set.put(ring, paint, "collar");
    let mut plate = Parts::new();
    plate.turned(
        &[(0.99, -0.012), (1.42, -0.012), (1.42, 0.03)],
        72,
        at,
        into.inverse(),
    );
    for k in 0..12_u8 {
        let a = f32::from(k) / 12.0 * std::f32::consts::TAU;
        let bolt = at + v(a.cos() * 1.22, a.sin() * 1.22, -out * 0.012);
        plate.egg(v(0.028, 0.028, 0.02), bolt, Quat::IDENTITY);
    }
    set.put(plate, skins.tower.with_color_hex(0x6d736f), "collar");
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
    let mut steps = Parts::new();
    for (x0, x1) in [(-4.0, -2.6), (-0.4, 1.0)] {
        for k in 0..5_u8 {
            let k = f32::from(k);
            let y = -0.217 * (k + 1.0);
            set.solid(
                &mut steps,
                v(x0, FLOOR, EDGE - 0.3 * (k + 1.0)),
                v(x1, y, EDGE - 0.3 * k),
            );
        }
    }
    set.put(tank, skins.concrete, "tank");
    // The kerb keeps the lamp of 1936 off their sides: a trace of the light that is there all the same.
    let steps_skin = skins.concrete.with_emissive(0.03);
    set.trim(steps, steps_skin, "steps");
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
    // The sky of today over it, a white summer's morning.
    let mut above = Parts::new();
    above.sheet(1, 1, |u, w| {
        (v(-2.0 + 17.0 * w, 14.6 - 4.4 * w, -15.0 + 25.0 * u), [u, w])
    });
    let bright = StandardMaterial::from_hex(0xcfdde8)
        .with_roughness(1.0)
        .with_rim(0.0)
        .with_emissive(1.1)
        .with_double_sided(true);
    let node = set.trim(above, bright, "today-heaven");
    unshadowed(set.scene, node);
    // What is left of the boards at the edges of the hole: irregular splintered widths & exposed purlins.
    let mut broken = Parts::new();
    let roof_tilt = Quat::from_rotation_z(-(RIDGE - EAVES).atan2(HALL));
    let at_slope = |k: f32, z: f32| v(HALL * (1.0 - k), EAVES + (RIDGE - EAVES) * k + 0.05, z);
    // Two weathered purlins still spanning the breach.
    for k in [0.48_f32, 0.76] {
        let mid = at_slope(k, (a + b) * 0.5) - Vec3::Y * 0.09;
        broken.cuboid(v(0.11, 0.13, b - a + 0.2), mid, roof_tilt);
    }
    for k in 0..22_u8 {
        let n = f32::from(k);
        let z = a + (b - a) * (n + 0.5) / 22.0 + 0.05 * (n * 4.1).sin();
        let h1 = (n * 2.7 + 0.4).sin() * 0.5 + 0.5;
        let h2 = (n * 5.3 + 1.1).cos() * 0.5 + 0.5;
        let long = 0.08 + 0.26 * h1 * (0.45 + 0.55 * h2);
        let wide = 0.14 + 0.16 * h2;
        let lower = (n * 1.9).sin() > -0.1;
        let (from, to) = if lower {
            (0.21, 0.21 + long)
        } else {
            (1.0 - long * 0.85, 1.0)
        };
        let (p, q) = (at_slope(from, z), at_slope(to, z));
        let sag = -0.05 * h1;
        let twist = roof_tilt
            * Quat::from_rotation_y(0.08 * (n * 3.7).sin())
            * Quat::from_rotation_x(0.07 * (n * 2.9).cos());
        broken.cuboid(v((q - p).length(), 0.028, wide), (p + q) * 0.5 + Vec3::Y * sag, twist);
        // Narrow splintered tongue extending past the main snap line.
        let tip = if lower { q } else { p };
        let dir = if lower { (q - p).normalize_or(Vec3::NEG_X) } else { (p - q).normalize_or(Vec3::X) };
        let spl = 0.18 + 0.34 * h2;
        broken.cuboid(
            v(spl, 0.022, wide * 0.42),
            tip + dir * (spl * 0.4) + Vec3::Y * (sag - 0.02),
            twist * Quat::from_rotation_z(if lower { -0.09 * h1 } else { 0.09 * h1 }),
        );
    }
    set.trim(broken, skins.boards, "today-broken-roof");
    set.colliders
        .push(Collider::aabb(v(-HALL, RIDGE, BACK), v(HALL, 14.0, FRONT)));

    let mut truss = Parts::new();
    let mut truss_iron = Parts::new();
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
            // Iron gusset strap at chord/strut node.
            truss_iron.cuboid(v(0.32, 0.32, 0.23), v(side * 4.6, chord, z), Quat::IDENTITY);
        }
        beam(v(0.0, chord, z), v(0.0, RIDGE - 0.2, z), 0.15);
        // King-post iron stirrup & apex gusset plate.
        truss_iron
            .cuboid(v(0.28, 0.34, 0.24), v(0.0, chord, z), Quat::IDENTITY)
            .cuboid(v(0.42, 0.30, 0.24), v(0.0, RIDGE - 0.24, z), Quat::IDENTITY);
    }
    set.trim(truss, skins.timber, "truss");
    set.trim(truss_iron, skins.iron, "truss-iron");
}
