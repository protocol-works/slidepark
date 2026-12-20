//! The plant room: behind a staff door of 1988 that has been tiled up since, a lobby in the corner
//! of the changing room, two flights of steps, and a long room under the hall's deck with a window
//! into the pool. Nothing in it has been touched; it is there today as it was then, only dark.

use relic::prelude::*;

use super::kit::{Frame, Hole, Panel, Sheet};
use super::{Baths, Mats, ROOM_A, door, porthole, works};
use crate::assets::detail::Surface;
use crate::interact::kit::Parts;
use crate::zone::{BuildCtx, BuildResult, Collider};

/// The lobby: its `x` and `z`, and its height.
pub(super) const LOBBY: ((f32, f32), (f32, f32), f32) = ((2.9, ROOM_A.0), (6.0, 6.9), 2.35);
/// The box it makes in the changing room: the face of its front and that of its side.
pub(super) const FRONT: f32 = 7.05;
pub(super) const CHEEK: f32 = 2.75;

/// One step: how high and how deep. Nine of them go down along `x` to the landing, five more along
/// `z` to the floor.
pub(super) const RISE: f32 = 2.55 / 14.0;
pub(super) const GOING: f32 = 0.225;
pub(super) const TURN: f32 = 0.2375;
/// Where the landing begins, and the left side of the second flight.
const LANDING_X: f32 = ROOM_A.0 + 8.0 * GOING;
pub(super) const SECOND_X: f32 = 6.35;
pub(super) const LANDING_Y: f32 = -9.0 * RISE;
/// Height of the ceiling over the landing.
pub(super) const LANDING_TOP: f32 = 0.75;

/// The room: `x`, `z`, and the heights of its floor and ceiling.
pub(super) const ROOM: ((f32, f32), (f32, f32), (f32, f32)) =
    ((3.35, 7.25), (-4.6, 5.05), (-2.55, -0.3));

/// How high the green paint goes up the walls.
const GREEN: f32 = 1.15;

/// What the plant room is made of besides what the baths have.
#[derive(Clone, Copy)]
pub(super) struct Masonry {
    /// Brick under many coats of white, and the same in the green of its lower half.
    pub(super) white: StandardMaterial,
    pub(super) green: StandardMaterial,
    pub(super) floor: StandardMaterial,
    pub(super) ceiling: StandardMaterial,
    /// The blocks the door was walled up with.
    pub(super) block: StandardMaterial,
}

impl Masonry {
    pub(super) fn load(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Self> {
        let mut lent = |dir: &'static str, name: &str, repeat: f32, sunk: f32| {
            let mut there = BuildCtx {
                assets: &mut *ctx.assets,
                dir,
            };
            there.material_with(scene, name, repeat, Surface::NONE.with_relief(sunk))
        };
        // Flatter than they are lent: the lamps down here hang close to the walls.
        let white = lent("cistern", "white", 1.35, 0.0)?.with_normal_scale(0.42);
        let screed = lent("whale", "screed", 2.4, 0.0)?.with_normal_scale(0.3);
        let formed = lent("whale", "formed", 2.2, 0.0)?.with_normal_scale(0.28);
        let block = lent("whale", "block", 1.6, 0.004)?;
        Ok(Self {
            white: white.with_color_hex(0xe6dfcc),
            green: white.with_color_hex(0x6f9a86),
            floor: screed.with_color_hex(0x9c8f80),
            ceiling: formed.with_color_hex(0xcfc8b8),
            block: block.with_color_hex(0xd6cdbf),
        })
    }
}

/// The name of the mesh that throws the shadows of what is in it.
pub(super) const SHADE: &str = "plant-shade";

/// Where somebody stands in it.
pub(super) const STAND: Vec3 = Vec3::new(5.6, -0.95, 1.5);

/// Whether the eye at `p` is in here, below the changing room's floor or in the lobby.
pub(super) fn holds(p: Vec3) -> bool {
    let (x, z, y) = ROOM;
    let below = p.x > x.0 && p.x < x.1 && p.z > z.0 && p.z < z.1 && p.y < y.1;
    below || on_the_stairs(p)
}

/// Whether it is in the lobby or on the steps.
pub(super) fn on_the_stairs(p: Vec3) -> bool {
    let lobby = p.x > LOBBY.0.0 && p.x < ROOM.0.1 && p.z > LOBBY.1.0 && p.z < LOBBY.1.1;
    lobby || (p.x > SECOND_X && p.x < ROOM.0.1 && p.z > ROOM.1.1 && p.z <= LOBBY.1.0)
}

/// Walls in two colours.
#[derive(Default)]
struct Walls {
    white: Sheet,
    green: Sheet,
}

impl Walls {
    /// A wall on `frame` along stations of `(u, floor, ceiling)`, which goes on `under` the floor.
    fn run(&mut self, frame: &Frame, line: &[(f32, f32, f32)], under: f32) {
        for pair in line.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let piece = |sheet: &mut Sheet, low: (f32, f32), high: (f32, f32)| {
                if high.0 - low.0 < 1e-3 && high.1 - low.1 < 1e-3 {
                    return;
                }
                let corners = [
                    frame.at(a.0, low.0, 0.0),
                    frame.at(b.0, low.1, 0.0),
                    frame.at(b.0, high.1, 0.0),
                    frame.at(a.0, high.0, 0.0),
                ];
                sheet.quad(corners, frame.n, corners.map(|p| frame.uv(p)));
            };
            let mid = ((a.1 + GREEN).min(a.2), (b.1 + GREEN).min(b.2));
            piece(&mut self.green, (a.1 - under, b.1 - under), mid);
            piece(&mut self.white, mid, (a.2, b.2));
        }
    }
}

/// Adds it: walls, steps, what is in it and the window.
pub(super) fn build(baths: &mut Baths<'_, '_>) -> BuildResult<()> {
    let masonry = {
        let Baths { ctx, scene, .. } = baths;
        Masonry::load(ctx, scene)?
    };
    shell(baths, &masonry);
    solid(baths);
    earth(baths);
    door::build(baths, &masonry);
    works::build(baths, &masonry);
    porthole::build(baths);
    Ok(())
}

/// The height of the steps' pitch line at `x` in the first flight, and at `z` in the second.
fn first(x: f32) -> f32 {
    -RISE * ((x - ROOM_A.0) / GOING).clamp(0.0, 9.0)
}

fn shell(baths: &mut Baths<'_, '_>, masonry: &Masonry) {
    let ((lx0, lx1), (lz0, lz1), top) = LOBBY;
    let ((x0, x1), (z0, z1), (low, high)) = ROOM;
    let mut walls = Walls::default();
    // As much wall as a step is high goes on below the line of the steps.
    let under = RISE + 0.05;

    // The first flight: the lobby's back wall goes on down it, and the front one opposite.
    let back = Frame::wall_z(lz0, 1.0);
    walls.run(&back, &[(lx0, 0.0, top), (lx1, 0.0, top)], 0.0);
    walls.run(
        &back,
        &[
            (lx1, 0.0, top),
            (LANDING_X, first(LANDING_X), LANDING_TOP),
            (SECOND_X, LANDING_Y, LANDING_TOP),
        ],
        under,
    );
    let front = Frame::wall_z(lz1, -1.0);
    walls.run(
        &front,
        &[
            (-x1, LANDING_Y, LANDING_TOP),
            (-LANDING_X, LANDING_Y, LANDING_TOP),
            (-lx1, 0.0, top),
        ],
        under,
    );
    let hole = [Hole::rect(
        (-door::OPENING.1, -door::OPENING.0),
        (-1.0, door::TOP),
    )];
    for (sheet, v) in [
        (&mut walls.green, (0.0, GREEN)),
        (&mut walls.white, (GREEN, top)),
    ] {
        Panel {
            frame: front,
            u: (-lx1, -lx0),
            v,
            holes: &hole,
            vault: None,
        }
        .add_to(sheet);
    }
    let end = Frame::wall_x(lx0, 1.0);
    walls.run(&end, &[(-lz1, 0.0, top), (-lz0, 0.0, top)], 0.0);
    // The second flight, between the outer wall and a short one.
    let outer = Frame::wall_x(x1, -1.0);
    walls.run(
        &outer,
        &[
            (z0, low, high),
            (z1, low, high),
            (lz0, LANDING_Y, LANDING_TOP),
            (lz1, LANDING_Y, LANDING_TOP),
        ],
        under,
    );
    let inner = Frame::wall_x(SECOND_X, 1.0);
    walls.run(
        &inner,
        &[(-lz0, LANDING_Y, LANDING_TOP), (-z1, low, high)],
        under,
    );

    // The room.
    walls.run(
        &Frame::wall_z(z0, 1.0),
        &[(x0, low, high), (x1, low, high)],
        0.0,
    );
    walls.run(
        &Frame::wall_z(z1, -1.0),
        &[(-SECOND_X, low, high), (-x0, low, high)],
        0.0,
    );
    let pool_side = Frame::wall_x(x0, 1.0);
    let pane = [porthole::hole(-1.0)];
    for (sheet, v) in [
        (&mut walls.green, (low, low + GREEN)),
        (&mut walls.white, (low + GREEN, high)),
    ] {
        Panel {
            frame: pool_side,
            u: (-z1, -z0),
            v,
            holes: &pane,
            vault: None,
        }
        .add_to(sheet);
    }
    baths.tiled("plant-walls", walls.white, masonry.white);
    baths.tiled("plant-dado", walls.green, masonry.green);

    // Ceilings: flat over the lobby, down with the first flight, flat, and down with the second.
    let mut over = Sheet::new();
    let slope = |sheet: &mut Sheet, p: [Vec3; 4]| {
        let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::NEG_Y);
        let n = if n.y > 0.0 { -n } else { n };
        // The first flight goes down along `x`, the second towards -`z`: the boards keep their size.
        let leans = |by: f32| if by.abs() > 0.01 { 1.0 } else { 0.0 };
        let (along_x, along_z) = (leans(n.x), leans(n.z));
        sheet.quad(
            p,
            n,
            p.map(|q| Vec2::new(q.x - q.y * along_x, q.z + q.y * along_z)),
        );
    };
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let across = |x: (f32, f32), y: (f32, f32), z: (f32, f32)| {
        [
            at(x.0, y.0, z.0),
            at(x.1, y.1, z.0),
            at(x.1, y.1, z.1),
            at(x.0, y.0, z.1),
        ]
    };
    slope(&mut over, across((lx0, lx1), (top, top), (lz0, lz1)));
    slope(
        &mut over,
        across((lx1, LANDING_X), (top, LANDING_TOP), (lz0, lz1)),
    );
    slope(
        &mut over,
        across((LANDING_X, x1), (LANDING_TOP, LANDING_TOP), (lz0, lz1)),
    );
    slope(
        &mut over,
        [
            at(SECOND_X, high, z1),
            at(x1, high, z1),
            at(x1, LANDING_TOP, lz0),
            at(SECOND_X, LANDING_TOP, lz0),
        ],
    );
    slope(&mut over, across((x0, x1), (high, high), (z0, z1)));
    baths.tiled("plant-ceiling", over, masonry.ceiling);

    // Floors and steps, with a steel edge to each.
    let mut floor = Sheet::new();
    let mut steel = Parts::new();
    let flat = |sheet: &mut Sheet, x: (f32, f32), z: (f32, f32), y: f32| {
        let p = [
            at(x.0, y, z.1),
            at(x.1, y, z.1),
            at(x.1, y, z.0),
            at(x.0, y, z.0),
        ];
        sheet.quad(p, Vec3::Y, p.map(|q| Vec2::new(q.x, q.z)));
    };
    for (x, z, y) in treads() {
        flat(&mut floor, x, z, y);
    }
    flat(&mut floor, (lx0, lx1), (lz0, lz1), 0.0);
    flat(&mut floor, (x0, x1), (z0, z1), low);
    for k in 0..9 {
        let (x, y) = (lx1 + k as f32 * GOING, -(k as f32) * RISE);
        let p = [
            at(x, y - RISE, lz1),
            at(x, y - RISE, lz0),
            at(x, y, lz0),
            at(x, y, lz1),
        ];
        floor.quad(p, Vec3::X, p.map(|q| Vec2::new(q.z, q.y)));
        steel.block(
            Vec3::new(0.05, 0.012, lz1 - lz0 - 0.01),
            0.004,
            at(x - 0.021, y - 0.003, (lz0 + lz1) * 0.5),
            Quat::IDENTITY,
        );
    }
    for k in 0..5 {
        let (z, y) = (lz0 - k as f32 * TURN, LANDING_Y - k as f32 * RISE);
        let p = [
            at(x1, y - RISE, z),
            at(SECOND_X, y - RISE, z),
            at(SECOND_X, y, z),
            at(x1, y, z),
        ];
        floor.quad(p, Vec3::NEG_Z, p.map(|q| Vec2::new(q.x, q.y)));
        steel.block(
            Vec3::new(x1 - SECOND_X - 0.01, 0.012, 0.05),
            0.004,
            at((x1 + SECOND_X) * 0.5, y - 0.003, z + 0.021),
            Quat::IDENTITY,
        );
    }
    baths.tiled("plant-floor", floor, masonry.floor);
    rail(&mut steel);
    let Mats { steel: bare, .. } = baths.mats;
    baths.works("plant-edges", steel.mesh(), bare);
}

/// A flat piece of floor: from and to in `x` and in `z`, and its height.
pub(super) type Flat = ((f32, f32), (f32, f32), f32);

/// The treads and the landing.
pub(super) fn treads() -> Vec<Flat> {
    let ((_, lx1), (lz0, lz1), _) = LOBBY;
    let x1 = ROOM.0.1;
    let mut all = Vec::new();
    for k in 0..8 {
        let x = lx1 + k as f32 * GOING;
        all.push(((x, x + GOING), (lz0, lz1), -RISE * (k + 1) as f32));
    }
    all.push(((LANDING_X, x1), (lz0, lz1), LANDING_Y));
    for k in 0..4 {
        let z = lz0 - k as f32 * TURN;
        let y = LANDING_Y - RISE * (k + 1) as f32;
        all.push(((SECOND_X, x1), (z - TURN, z), y));
    }
    all
}

/// Adds what of the room the light of the window falls on to its film.
pub(super) fn lit(film: &mut Sheet) {
    let ((x0, x1), (z0, z1), (low, high)) = ROOM;
    for (frame, u, v) in [
        (Frame::floor(low), (x0, x1), (-z1, -z0)),
        (Frame::ceiling(high), (x0, x1), (z0, z1)),
        (Frame::wall_x(x1, -1.0), (z0, z1), (low, high)),
        (Frame::wall_z(z0, 1.0), (x0, x1), (low, high)),
        (Frame::wall_z(z1, -1.0), (-SECOND_X, -x0), (low, high)),
    ] {
        Panel {
            frame,
            u,
            v,
            holes: &[],
            vault: None,
        }
        .add_to(film);
    }
}

/// A bent handrail down the first flight and round the corner into the second.
fn rail(steel: &mut Parts) {
    let up = 0.92;
    let (z, x) = (LOBBY.1.1 - 0.075, ROOM.0.1 - 0.075);
    let line = [
        Vec3::new(ROOM_A.0 - 0.28, up, z),
        Vec3::new(ROOM_A.0, up, z),
        Vec3::new(5.4, first(5.4) + up, z),
        Vec3::new(LANDING_X, LANDING_Y + up + 0.06, z),
        Vec3::new(x - 0.18, LANDING_Y + up, z),
        Vec3::new(x - 0.03, LANDING_Y + up, z - 0.03),
        Vec3::new(x, LANDING_Y + up, z - 0.18),
        Vec3::new(x, LANDING_Y + up, LOBBY.1.0),
        Vec3::new(x, ROOM.2.0 + up + 0.10, ROOM.1.1 + 0.06),
        Vec3::new(x, ROOM.2.0 + up, ROOM.1.1 - 0.16),
    ];
    steel.bent(&line, 0.018, 12);
    for (at, out) in [
        (line[1] + Vec3::X * 0.05, Vec3::Z),
        (line[3], Vec3::Z),
        (line[7], Vec3::X),
        (line[9], Vec3::X),
    ] {
        steel.bent(
            &[
                at - Vec3::Y * 0.012,
                at - Vec3::Y * 0.05,
                at - Vec3::Y * 0.066 + out * 0.03,
                at - Vec3::Y * 0.066 + out * 0.08,
            ],
            0.007,
            8,
        );
    }
}

/// What one bumps into.
fn solid(baths: &mut Baths<'_, '_>) {
    let ((lx0, lx1), (lz0, lz1), top) = LOBBY;
    let ((x0, x1), (z0, z1), (low, high)) = ROOM;
    let (bottom, roof) = (low - 0.3, ROOM_A.2);
    let (a, b) = door::OPENING;
    for (min, max) in [
        // The room: the pool's side, the outer wall, the ends, floor and ceiling.
        ([x0 - 0.3, bottom, z0 - 0.2], [x0, high + 0.06, z1 + 0.2]),
        ([x1, bottom, z0 - 0.2], [x1 + 0.25, roof, FRONT]),
        ([x0, bottom, z0 - 0.25], [x1, high + 0.06, z0]),
        ([x0, bottom, z1], [SECOND_X, high + 0.06, z1 + 0.25]),
        ([x0, bottom, z0], [x1, low, z1]),
        ([x0, high, z0], [x1 + 0.2, high + 0.15, z1]),
        // The second flight's short wall, and what is over its head.
        ([SECOND_X - 0.3, bottom, z1], [SECOND_X, roof, lz0]),
        ([SECOND_X, high, z1 - 0.2], [x1, roof, z1]),
        // The lobby: behind, beside, over it, and the front round the opening.
        ([CHEEK, bottom, lz0 - 0.14], [SECOND_X, roof, lz0]),
        ([CHEEK, 0.0, lz0], [lx0, roof, FRONT]),
        ([lx0, top, lz0], [x1, top + 0.15, lz1]),
        ([lx0, 0.0, lz1], [a, roof, FRONT]),
        ([b, 0.0, lz1], [lx1, roof, FRONT]),
        ([lx1, bottom, lz1], [x1, roof, FRONT]),
        ([a, door::TOP, lz1], [b, roof, FRONT]),
    ] {
        baths.solid(Vec3::from_array(min), Vec3::from_array(max));
    }
    for (x, z, y) in treads() {
        baths.solid(Vec3::new(x.0, bottom, z.0), Vec3::new(x.1, y, z.1));
    }
    // The slope over the first flight, so that nothing thrown goes through it.
    let way = Vec3::new(LANDING_X - lx1, LANDING_TOP - top, 0.0);
    let turn = Quat::from_rotation_z(way.y.atan2(way.x));
    let middle = Vec3::new(
        (lx1 + LANDING_X) * 0.5,
        (top + LANDING_TOP) * 0.5,
        (lz0 + lz1) * 0.5,
    );
    baths.colliders.push(Collider::Box {
        center: middle + turn * Vec3::Y * 0.05,
        half_extents: Vec3::new(way.length() * 0.5, 0.05, (lz1 - lz0) * 0.5),
        rotation: turn,
    });
}

/// The ground round it, so that no sun comes in.
fn earth(baths: &mut Baths<'_, '_>) {
    let ((x0, x1), (z0, z1), (low, high)) = ROOM;
    let roof = LOBBY.2 + 0.1;
    let mut ground = Parts::new();
    for (min, max) in [
        // Thick, or the bias of the sun's shadow reaches through it.
        (
            [x1 + 0.03, low - 0.2, z0 - 0.3],
            [x1 + 1.40, roof + 0.1, FRONT + 0.1],
        ),
        (
            [x0 + 0.02, high + 0.03, z0 - 0.3],
            [x1 + 0.25, high + 0.18, z1 - 0.05],
        ),
        (
            [SECOND_X - 0.03, high + 0.05, z1 - 0.25],
            [x1 + 0.25, roof + 0.1, z1 - 0.03],
        ),
        (
            [ROOM_A.0 + 0.35, roof, LOBBY.1.0 - 0.14],
            [x1 + 0.25, roof + 0.1, FRONT + 0.1],
        ),
        (
            [SECOND_X - 0.03, roof, z1 - 0.2],
            [x1 + 0.25, roof + 0.1, LOBBY.1.0],
        ),
        (
            [x0, low - 0.2, z0 - 0.25],
            [x1 + 0.25, high + 0.1, z0 - 0.03],
        ),
    ] {
        let (min, max) = (Vec3::from_array(min), Vec3::from_array(max));
        ground.cuboid(max - min, (min + max) * 0.5, Quat::IDENTITY);
    }
    let black = StandardMaterial::from_hex(0x020303).with_roughness(1.0);
    baths.fitting("plant-earth", ground.mesh(), black);
}
