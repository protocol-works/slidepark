//! The three pools that keep to their place: basins of small tiles with a scum trough under a
//! rounded coping, steps with navy nosings, lane lines and the drain.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::kit::{Frame, Hole, Panel, Sheet, arc, sweep};
use super::{Baths, DRAIN, MOUTH, POOL_X, POOL_Y, POOL_Z, SLOPE_Z, pool_floor, porthole, skin};
use crate::zone::Collider;

/// Width of the coping round a pool.
const COPING: f32 = 0.3;
/// Where the tiled wall of a basin starts, under the lip of its trough.
const LIP: f32 = -0.3;
/// Depth of a step.
pub(super) const TREAD: f32 = 0.3;
/// Side of the square drain in the floor of the long pool.
const GRATE: f32 = 0.6;

/// A pool in the floor: its `x` and `z` ranges.
#[derive(Clone, Copy)]
pub(super) struct Basin {
    pub(super) x: (f32, f32),
    pub(super) z: (f32, f32),
}

pub(super) const LONG: Basin = Basin {
    x: (-POOL_X, POOL_X),
    z: POOL_Z,
};
/// The small pool of the changing room.
pub(super) const SPLASH: Basin = Basin {
    x: (-3.7, -0.6),
    z: (7.0, 10.5),
};
pub(super) const SPLASH_Y: f32 = -1.14;
/// The shallow one of the plunge room.
pub(super) const PLUNGE: Basin = Basin {
    x: (-2.4, 2.4),
    z: (-18.9, -14.4),
};
pub(super) const PLUNGE_Y: f32 = -0.84;

impl Basin {
    /// The hole it needs in the deck, coping included.
    pub(super) const fn hole(&self) -> ((f32, f32), (f32, f32)) {
        (
            (self.x.0 - COPING, self.x.1 + COPING),
            (self.z.0 - COPING, self.z.1 + COPING),
        )
    }
}

/// A flight of steps down into a pool from its edge.
#[derive(Clone, Copy)]
pub(super) struct Flight {
    /// Middle of the top edge, on the deck.
    pub(super) top: Vec3,
    /// Horizontal unit vector down the steps.
    pub(super) down: Vec3,
    pub(super) width: f32,
    pub(super) risers: u32,
    pub(super) floor: f32,
}

pub(super) const LONG_STEPS: Flight = Flight {
    top: Vec3::new(0.0, 0.0, POOL_Z.1),
    down: Vec3::NEG_Z,
    width: 2.4,
    risers: 4,
    floor: POOL_Y.0,
};
pub(super) const SPLASH_STEPS: Flight = Flight {
    top: Vec3::new(-0.6, 0.0, 8.75),
    down: Vec3::NEG_X,
    width: 1.5,
    risers: 4,
    floor: SPLASH_Y,
};
pub(super) const PLUNGE_STEPS: Flight = Flight {
    top: Vec3::new(0.0, 0.0, -14.4),
    down: Vec3::NEG_Z,
    width: 3.0,
    risers: 3,
    floor: PLUNGE_Y,
};

impl Flight {
    fn rise(&self) -> f32 {
        -self.floor / self.risers as f32
    }

    /// Along the edge of a step, so that the step is on its left.
    fn along(&self) -> Vec3 {
        Vec3::Y.cross(self.down)
    }

    /// A point `a` metres along the edge from the middle and `d` metres down the flight.
    pub(super) fn at(&self, a: f32, d: f32, y: f32) -> Vec3 {
        self.top + self.along() * a + self.down * d + Vec3::Y * y
    }
}

/// Section of the edge of a pool, from the wall up over the trough and the coping.
pub(super) fn edge_section() -> Vec<(f32, f32)> {
    let mut s = vec![(0.0, LIP - 0.01), (0.0, -0.237)];
    s.extend(arc((0.022, -0.237), 0.022, PI, 0.0, 8));
    s.extend([
        (0.044, -0.262),
        (0.052, -0.274),
        (0.064, -0.279),
        (0.112, -0.279),
        (0.125, -0.272),
        (0.131, -0.258),
        (0.131, -0.112),
        (0.125, -0.104),
        (0.014, -0.098),
        (0.003, -0.092),
        (0.0, -0.082),
    ]);
    s.extend(arc((0.045, -0.042), 0.045, PI, FRAC_PI_2, 8));
    s.extend([(0.297, 0.003), (COPING, -0.003)]);
    s
}

/// A nosing over the edge of a step.
fn nosing() -> Vec<(f32, f32)> {
    let mut s = vec![(0.0, -0.058), (-0.003, -0.055), (-0.003, -0.02)];
    s.extend(arc((0.019, -0.019), 0.022, PI, FRAC_PI_2, 6));
    s.extend([(0.058, 0.003), (0.061, -0.001)]);
    s
}

struct Tiles {
    pool: Sheet,
    navy: Sheet,
    deck: Sheet,
    trim: Sheet,
    nosing: Sheet,
}

impl Tiles {
    /// The coping and trough round `basin`, broken where `flight` goes down.
    fn rim(&mut self, basin: &Basin, flight: &Flight) {
        let (x, z) = (basin.x, basin.z);
        let half = flight.width * 0.5;
        let corner = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        let (a, b) = (flight.at(half, 0.0, 0.0), flight.at(-half, 0.0, 0.0));
        let path = if flight.down.z.abs() > 0.5 {
            let (left, right) = if a.x < b.x { (a, b) } else { (b, a) };
            vec![
                left,
                corner(x.0, z.1),
                corner(x.0, z.0),
                corner(x.1, z.0),
                corner(x.1, z.1),
                right,
            ]
        } else {
            let (near, far) = if a.z > b.z { (a, b) } else { (b, a) };
            vec![
                near,
                corner(x.1, z.1),
                corner(x.0, z.1),
                corner(x.0, z.0),
                corner(x.1, z.0),
                far,
            ]
        };
        sweep(&mut self.trim, &path, false, Vec3::Y, &edge_section());
        // The ends of the trough, against the steps.
        for s in [-1.0_f32, 1.0] {
            let n = flight.along() * s;
            let corners = [(0.002, LIP), (-0.14, LIP), (-0.14, -0.09), (0.002, -0.09)]
                .map(|(d, y)| flight.at(s * half, d, y));
            self.pool.quad(
                corners,
                n,
                corners.map(|p| Vec2::new(p.dot(flight.down), -p.y)),
            );
        }
    }

    /// A piece of basin floor over `x` and `z`, following `height` in straight slopes.
    fn floor(
        &mut self,
        navy: bool,
        x: (f32, f32),
        z: (f32, f32),
        height: impl Fn(f32) -> f32,
        breaks: &[f32],
        holes: &[Hole],
    ) {
        let mut cuts = vec![z.1, z.0];
        cuts.extend(breaks.iter().copied().filter(|b| *b > z.0 && *b < z.1));
        cuts.sort_by(|a, b| b.total_cmp(a));
        for pair in cuts.windows(2) {
            let (near, far) = (pair[0], pair[1]);
            let fall = Vec3::new(0.0, height(far) - height(near), far - near);
            let v = fall.normalize_or(Vec3::NEG_Z);
            // The origin is where `z` is zero on this slope, so the joints run on.
            let o = Vec3::new(0.0, height(near), near) - v * (near / v.z);
            let frame = Frame {
                o,
                u: Vec3::X,
                v,
                n: Vec3::X.cross(v),
            };
            Panel {
                frame,
                u: x,
                v: (near / v.z, far / v.z),
                holes,
                vault: None,
            }
            .add_to(if navy { &mut self.navy } else { &mut self.pool });
        }
    }

    /// Tiles a flight, and gives what is solid of it.
    fn steps(&mut self, flight: &Flight) -> Vec<Collider> {
        let half = flight.width * 0.5;
        let rise = flight.rise();
        let (along, down) = (flight.along(), flight.down);
        let mut solids = Vec::new();
        let quad = |sheet: &mut Sheet, c: [Vec3; 4], n: Vec3| {
            let (u, v) = if n.y.abs() > 0.5 {
                (Vec3::X, Vec3::Z)
            } else {
                (Vec3::Y.cross(n), Vec3::NEG_Y)
            };
            sheet.quad(c, n, c.map(|p| Vec2::new(p.dot(u), p.dot(v))));
        };
        for k in 0..flight.risers {
            let (d, top) = (k as f32 * TREAD, -(k as f32) * rise);
            let foot = top - rise;
            let at = |a: f32, d: f32, y: f32| flight.at(a * half, d, y);
            quad(
                &mut self.pool,
                [
                    at(-1.0, d, foot),
                    at(1.0, d, foot),
                    at(1.0, d, top),
                    at(-1.0, d, top),
                ],
                down,
            );
            let edge = [at(-1.0, d, top), at(1.0, d, top)];
            sweep(&mut self.nosing, &edge, false, Vec3::Y, &nosing());
            if k == 0 {
                // The strip of deck the coping leaves open.
                quad(
                    &mut self.deck,
                    [
                        at(-1.0, d, top),
                        at(1.0, d, top),
                        at(1.0, -COPING, top),
                        at(-1.0, -COPING, top),
                    ],
                    Vec3::Y,
                );
            }
            if k + 1 == flight.risers {
                break;
            }
            quad(
                &mut self.pool,
                [
                    at(-1.0, d, foot),
                    at(1.0, d, foot),
                    at(1.0, d + TREAD, foot),
                    at(-1.0, d + TREAD, foot),
                ],
                Vec3::Y,
            );
            for s in [-1.0_f32, 1.0] {
                quad(
                    &mut self.pool,
                    [
                        at(s, d, flight.floor),
                        at(s, d + TREAD, flight.floor),
                        at(s, d + TREAD, foot),
                        at(s, d, foot),
                    ],
                    along * s,
                );
            }
            let (a, b) = (at(-1.0, 0.0, flight.floor - 0.2), at(1.0, d + TREAD, foot));
            solids.push(Collider::aabb(a.min(b), a.max(b)));
        }
        solids
    }
}

/// The walls of a basin down to `floor`, with `holes` in the one at its far end and a `window` in
/// the right one.
fn walls(sheet: &mut Sheet, basin: &Basin, floor: f32, holes: &[Hole], window: &[Hole]) {
    let (x, z) = (basin.x, basin.z);
    for (frame, u, holes) in [
        (Frame::wall_x(x.0, 1.0), (-z.1, -z.0), &[][..]),
        (Frame::wall_x(x.1, -1.0), z, window),
        (Frame::wall_z(z.0, 1.0), x, holes),
        (Frame::wall_z(z.1, -1.0), (-x.1, -x.0), &[]),
    ] {
        Panel {
            frame,
            u,
            v: (floor - 0.02, LIP),
            holes,
            vault: None,
        }
        .add_to(sheet);
    }
}

/// The solid earth round a basin, from its floor to the deck. `bore` is left open in the far
/// wall: `(half width, lowest, highest)`.
fn earth(baths: &mut Baths<'_, '_>, basin: &Basin, floor: f32, bore: Option<(f32, f32, f32)>) {
    let (x, z) = (basin.x, basin.z);
    let low = floor - 0.4;
    let out = COPING;
    baths.solid(
        Vec3::new(x.0 - out, low, z.0 - out),
        Vec3::new(x.0, 0.0, z.1 + out),
    );
    baths.solid(
        Vec3::new(x.1, low, z.0 - out),
        Vec3::new(x.1 + out, 0.0, z.1 + out),
    );
    baths.solid(Vec3::new(x.0, low, z.1), Vec3::new(x.1, 0.0, z.1 + out));
    match bore {
        None => baths.solid(Vec3::new(x.0, low, z.0 - out), Vec3::new(x.1, 0.0, z.0)),
        Some((half, y0, y1)) => {
            baths.solid(Vec3::new(x.0, low, z.0 - out), Vec3::new(-half, 0.0, z.0));
            baths.solid(Vec3::new(half, low, z.0 - out), Vec3::new(x.1, 0.0, z.0));
            baths.solid(Vec3::new(-half, y1, z.0 - out), Vec3::new(half, 0.0, z.0));
            baths.solid(Vec3::new(-half, low, z.0 - out), Vec3::new(half, y0, z.0));
        }
    }
}

pub(super) fn build(baths: &mut Baths<'_, '_>) {
    let mut t = Tiles {
        pool: Sheet::new(),
        navy: Sheet::new(),
        deck: Sheet::new(),
        trim: Sheet::new(),
        nosing: Sheet::new(),
    };

    // The long pool. Two lanes end in a bar before the deep end's wall.
    t.rim(&LONG, &LONG_STEPS);
    let mouth = Hole::Round {
        centre: Vec2::new(MOUTH.x, MOUTH.y),
        radius: super::slide::COLLAR,
    };
    walls(
        &mut t.pool,
        &LONG,
        POOL_Y.1,
        &[mouth],
        &[porthole::hole(1.0)],
    );
    let breaks = [SLOPE_Z.0, SLOPE_Z.1];
    let (lane, width) = (1.5, 0.15);
    let (far, bar, start) = (-8.85, -8.55, SLOPE_Z.0);
    let grate = Hole::rect(
        (DRAIN.x - GRATE * 0.5, DRAIN.x + GRATE * 0.5),
        (-DRAIN.z - GRATE * 0.5, -DRAIN.z + GRATE * 0.5),
    );
    let (z0, z1) = LONG.z;
    t.floor(false, LONG.x, (start, z1), pool_floor, &breaks, &[]);
    t.floor(false, LONG.x, (z0, far), pool_floor, &breaks, &[]);
    t.floor(
        false,
        (-lane + width, lane - width),
        (bar, start),
        pool_floor,
        &breaks,
        &[grate],
    );
    t.floor(
        false,
        (-lane + 0.45, lane - 0.45),
        (far, bar),
        pool_floor,
        &breaks,
        &[],
    );
    for s in [-1.0_f32, 1.0] {
        let span = |a: f32, b: f32| ((s * a).min(s * b), (s * a).max(s * b));
        t.floor(
            false,
            span(lane + width, POOL_X),
            (bar, start),
            pool_floor,
            &breaks,
            &[],
        );
        t.floor(
            false,
            span(lane + 0.45, POOL_X),
            (far, bar),
            pool_floor,
            &breaks,
            &[],
        );
        t.floor(
            true,
            span(lane - width, lane + width),
            (bar, start),
            pool_floor,
            &breaks,
            &[],
        );
        t.floor(
            true,
            span(lane - 0.45, lane + 0.45),
            (far, bar),
            pool_floor,
            &breaks,
            &[],
        );
    }
    let solids = t.steps(&LONG_STEPS);
    baths.colliders.extend(solids);
    let bore = super::slide::COLLAR;
    earth(
        baths,
        &LONG,
        POOL_Y.1,
        Some((bore - 0.05, POOL_Y.1 - 0.05, MOUTH.y + bore)),
    );
    baths.solid(
        Vec3::new(-POOL_X, POOL_Y.0 - 0.4, SLOPE_Z.0),
        Vec3::new(POOL_X, POOL_Y.0, POOL_Z.1),
    );
    baths.solid(
        Vec3::new(-POOL_X, POOL_Y.1 - 0.4, POOL_Z.0 - 2.4),
        Vec3::new(POOL_X, POOL_Y.1, SLOPE_Z.1),
    );
    let (a, b) = (
        Vec3::new(0.0, POOL_Y.0, SLOPE_Z.0),
        Vec3::new(0.0, POOL_Y.1, SLOPE_Z.1),
    );
    let run = b - a;
    let turn = Quat::from_rotation_x(-(run.y / run.z).atan());
    baths.colliders.push(Collider::Box {
        center: (a + b) * 0.5 - turn * Vec3::Y * 0.2,
        half_extents: Vec3::new(POOL_X, 0.2, run.length() * 0.5 + 0.02),
        rotation: turn,
    });

    // The small pool of the changing room, one lane through it, and the plunge pool.
    for (basin, flight, floor, lane) in [
        (&SPLASH, &SPLASH_STEPS, SPLASH_Y, (-2.3, -2.0)),
        (&PLUNGE, &PLUNGE_STEPS, PLUNGE_Y, (-0.15, 0.15)),
    ] {
        t.rim(basin, flight);
        walls(&mut t.pool, basin, floor, &[], &[]);
        let (x, z) = (basin.x, basin.z);
        let flat = |_: f32| floor;
        t.floor(false, (x.0, lane.0), z, flat, &[], &[]);
        t.floor(true, lane, z, flat, &[], &[]);
        t.floor(false, (lane.1, x.1), z, flat, &[], &[]);
        let solids = t.steps(flight);
        baths.colliders.extend(solids);
        earth(baths, basin, floor, None);
        baths.solid(Vec3::new(x.0, floor - 0.4, z.0), Vec3::new(x.1, floor, z.1));
    }

    skin::basin(baths, &[&t.pool, &t.navy], false);
    skin::basin(baths, &[&t.trim, &t.nosing], true);
    let mats = baths.mats;
    baths.tiled("pools", t.pool, mats.pool);
    baths.tiled("lanes", t.navy, mats.navy);
    baths.tiled("treads", t.deck, mats.deck);
    baths.tiled("coping", t.trim, mats.trim);
    baths.tiled("nosings", t.nosing, mats.navy_trim);
    drain(baths);
}

/// The grate over the drain, its frame, and the sump below it.
fn drain(baths: &mut Baths<'_, '_>) {
    use crate::interact::kit::Parts;
    let half = GRATE * 0.5;
    let mut iron = Parts::new();
    let y = DRAIN.y;
    let bar = |iron: &mut Parts, size: Vec3, at: Vec3| {
        iron.cuboid(size, at, Quat::IDENTITY);
    };
    for s in [-1.0_f32, 1.0] {
        bar(
            &mut iron,
            Vec3::new(GRATE, 0.05, 0.035),
            DRAIN + Vec3::new(0.0, -0.02, s * (half - 0.0175)),
        );
        bar(
            &mut iron,
            Vec3::new(0.035, 0.05, GRATE - 0.07),
            DRAIN + Vec3::new(s * (half - 0.0175), -0.02, 0.0),
        );
    }
    for k in 0..11 {
        let x = -0.235 + k as f32 * 0.047;
        bar(
            &mut iron,
            Vec3::new(0.017, 0.034, GRATE - 0.06),
            DRAIN + Vec3::new(x, -0.022, 0.0),
        );
    }
    bar(
        &mut iron,
        Vec3::new(GRATE - 0.06, 0.02, 0.02),
        DRAIN + Vec3::new(0.0, -0.034, 0.0),
    );
    // Recessed scum-gutter drain grates spaced along the long pool's overflow trough.
    for side in [-1.0_f32, 1.0] {
        let gx = side * (POOL_X + 0.088);
        for gz in [-8.0_f32, -5.0, -2.0, 1.0] {
            bar(
                &mut iron,
                Vec3::new(0.064, 0.008, 0.16),
                Vec3::new(gx, -0.275, gz),
            );
            for slot in -2..=2 {
                bar(
                    &mut iron,
                    Vec3::new(0.052, 0.005, 0.010),
                    Vec3::new(gx, -0.270, gz + slot as f32 * 0.028),
                );
            }
        }
    }
    let metal = crate::interact::kit::plain(0x6a7468, 0.5, 0.75);
    baths.fitting("grate", iron.mesh(), metal);
    let mut sump = Sheet::new();
    for frame in [
        Frame::wall_x(DRAIN.x - half, 1.0),
        Frame::wall_x(DRAIN.x + half, -1.0),
        Frame::wall_z(DRAIN.z - half, 1.0),
        Frame::wall_z(DRAIN.z + half, -1.0),
    ] {
        let middle = DRAIN.dot(frame.u);
        Panel {
            frame,
            u: (middle - half, middle + half),
            v: (y - 0.7, y),
            holes: &[],
            vault: None,
        }
        .add_to(&mut sump);
    }
    Panel {
        frame: Frame::floor(y - 0.7),
        u: (DRAIN.x - half, DRAIN.x + half),
        v: (-DRAIN.z - half, -DRAIN.z + half),
        holes: &[],
        vault: None,
    }
    .add_to(&mut sump);
    let dark = baths.mats.pool.with_color_hex(0x404a46);
    baths.tiled("sump", sump, dark);
}
