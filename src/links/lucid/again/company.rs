//! Everybody: the guests on their sunbeds left and right of the rider, tram 14 on its rails beside the
//! river with arms waving out of it, the whale over them all, and the ball. Pegs for now.
//!
//! Where they are goes by how far the rider has come, so that nobody is left behind or run down whatever
//! the ride does. In the last climb they fall back one after the other, each with a wave.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::ball::{Ball, YOU};
use super::course::{Way, along};
use super::grey;
use super::shells::TURNS;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things::{Stuff, beach_ball};
use crate::links::cord::Aboard;
use crate::links::lucid::kit::RIDER;
use crate::links::meshkit::{Batch, smooth};
use crate::links::rail::Rail;
use crate::links::whale::shape::{Held, Weave};
use crate::links::whale::{self, Make};
use crate::shared::Shared;

/// A guest on a sunbed: metres ahead of the rider and to the right, and after how many metres of the
/// climb they fall back.
const GUESTS: [(f32, f32, f32); 9] = [
    (4.6, -3.2, 151.0),
    (6.2, 3.0, 170.0),
    (9.8, -1.6, 107.0),
    (12.6, 3.7, 86.0),
    (15.0, -3.9, 66.0),
    (1.2, 3.8, 199.0),
    (19.5, 1.2, 43.0),
    (0.4, -4.0, 138.0),
    (24.0, -2.8, 22.0),
];
/// How many ride in the tram.
const ABOARD: usize = 8;
/// How long a car is, how wide, and how high its floor, its sills, its eaves and its roof are.
const CAR: [f32; 6] = [10.6, 2.4, 0.55, 1.42, 2.62, 3.1];
/// How far the tram is ahead of the rider by metres from where the river is widest.
const TRAM: [(f32, f32); 7] = [
    (-90.0, -40.0),
    (-20.0, -14.0),
    (12.0, 4.0),
    (45.0, 7.0),
    (72.0, 14.0),
    (110.0, 40.0),
    (160.0, 90.0),
];
/// The whale: metres ahead of the rider, over the water, and aside, by metres from the widest place.
const AHEAD: [(f32, f32); 4] = [(20.0, -150.0), (70.0, 0.0), (110.0, 95.0), (170.0, 190.0)];
const OVER: [(f32, f32); 4] = [(20.0, 40.0), (70.0, 23.0), (110.0, 30.0), (170.0, 120.0)];
const ASIDE: [(f32, f32); 3] = [(20.0, 30.0), (85.0, 5.0), (170.0, -230.0)];
/// How many times as large as in the sea, where she is sixteen metres long.
const SIZE: f32 = 5.0;

/// Where a guest is, and what they do.
#[derive(Clone, Copy, Debug)]
struct Seat {
    at: Vec3,
    turn: Quat,
    waves: f32,
    /// Where they reach to.
    wants: Option<Vec3>,
}

/// How far guest `k` is ahead of a rider at `s`, how far aside, and how much they wave for a farewell.
fn floats(way: &Way, k: usize, s: f32) -> (f32, f32, f32) {
    let (ahead, aside, falls) = GUESTS[k];
    let stops = &way.stops;
    // The rider comes up with them where the river widens.
    let waits = 60.0 * (1.0 - smooth(stops.hall.1 - 10.0, stops.wide - 12.0, s));
    let left = (s - stops.lift - falls).max(0.0);
    let ahead = ahead + waits - 0.012 * left * left - 0.25 * left;
    let room = (way.half(s + ahead) - 0.75).max(0.0);
    // They leave by the edge, past those who stay.
    let edge = room * aside.signum();
    let aside = aside + (edge - aside) * smooth(-14.0, 6.0, s - stops.lift - falls);
    let waves = smooth(-9.0, 0.0, s - stops.lift - falls) * smooth(60.0, 40.0, left);
    (ahead, aside.clamp(-room, room), waves)
}

/// The rails of the tram: beside the river, and away to the depot.
fn rails(way: &Way) -> Rail {
    let (turns, aside, radius) = TURNS;
    let from = way.stops.hall.1 + 12.0;
    let to = way.stops.wide + turns;
    let many = ((to - from) / 3.0) as u32;
    let mut points: Vec<Vec3> = (0..=many)
        .map(|k| {
            let s = from + (to - from) * k as f32 / many as f32;
            way.afloat(s, 0.0, aside).0 + Vec3::Y * 0.45
        })
        .collect();
    let last = points[points.len() - 1];
    // To the right, which is west here, as far as the gable and in.
    let middle = last - Vec3::X * radius;
    for k in 1..=12 {
        let a = k as f32 / 12.0 * FRAC_PI_2;
        points.push(middle + Vec3::new(a.cos(), 0.0, a.sin()) * radius);
    }
    for k in 1..=10 {
        points.push(middle + Vec3::new(-6.0 * k as f32, 0.0, radius));
    }
    Rail::from_curve(&CatmullRomCurve::new(points), 0.5).upright()
}

fn peg() -> [(MeshData, u32); 3] {
    let mut bed = Parts::new();
    bed.block(
        Vec3::new(0.78, 0.16, 1.35),
        0.07,
        Vec3::new(0.0, 0.10, -0.25),
        Quat::IDENTITY,
    )
    .block(
        Vec3::new(0.78, 0.16, 0.85),
        0.07,
        Vec3::new(0.0, 0.32, 0.72),
        Quat::from_rotation_x(-0.75),
    );
    let mut body = Parts::new();
    let lean = Quat::from_rotation_x(-0.42);
    // `-Z` is ahead: they lean back towards `+Z`.
    body.egg(
        Vec3::new(0.24, 0.40, 0.17),
        Vec3::new(0.0, 0.58, 0.30),
        lean,
    )
    .egg(
        Vec3::new(0.20, 0.13, 0.50),
        Vec3::new(0.0, 0.27, -0.35),
        Quat::IDENTITY,
    );
    let mut arm = Parts::new();
    arm.rod(Vec3::ZERO, Vec3::Y * 0.62, 0.05, 8)
        .bead(0.085, Vec3::Y * 0.66, Quat::IDENTITY);
    [
        (bed.mesh(), 0xffffff),
        (body.mesh(), 0xffffff),
        (arm.mesh(), 0xe8c8a8),
    ]
}

const SHOULDER: Vec3 = Vec3::new(0.27, 0.80, 0.36);
const COLOURS: [u32; 6] = [0xd8543a, 0x2f8f9c, 0xe8b23a, 0x7a5aa8, 0x3f9a5a, 0xe07aa0];

/// All who go along.
pub struct Company {
    beds: NodeId,
    bodies: NodeId,
    arms: NodeId,
    tram: NodeId,
    rails: Rail,
    whale: NodeId,
    ball: Vec<NodeId>,
    game: Ball,
    aboard: Shared<Aboard>,
    heard: u32,
    then: f32,
    seats: [Seat; GUESTS.len() + ABOARD],
}

impl Company {
    pub fn new(scene: &mut Scene, way: &Way, stuff: &Stuff, aboard: Shared<Aboard>) -> Self {
        let everybody = GUESTS.len() + ABOARD;
        let [bed, body, arm] = peg();
        let mut many = |(mesh, hex): (MeshData, u32), count: usize, name: &str| {
            let mut all = InstancedMesh::new(Geometry::custom(mesh), grey(hex), count)
                .with_name(name)
                .with_pickable(false)
                .with_frustum_culled(false);
            if hex == 0xffffff {
                for k in 0..count {
                    let hue = COLOURS[(k * 5 + usize::from(count == everybody)) % COLOURS.len()];
                    all.set_color_at(k, crate::links::meshkit::tint(hue, 1.0));
                }
            }
            scene.add_instanced_mesh(all)
        };
        let beds = many(bed, GUESTS.len(), "again-beds");
        let bodies = many(body, everybody, "again-guests");
        let arms = many(arm, 2 * everybody, "again-arms");
        let tram = tram(scene);
        let mut her = whale::eyeless(&WHALE);
        let whale = scene.add(
            Mesh::new(
                Geometry::custom(std::mem::take(&mut her).mesh()),
                grey(0x6a7a88).with_double_sided(true),
            )
            .with_name("again-whale")
            .with_scale(Vec3::splat(SIZE))
            .with_frustum_culled(false),
        );
        let ball = beach_ball(
            scene,
            stuff,
            [0xd8402f, 0x2f7fb8],
            Pose3::new(Vec3::ZERO, Quat::IDENTITY),
        )
        .parts;
        you(scene, way);
        let nobody = Seat {
            at: Vec3::ZERO,
            turn: Quat::IDENTITY,
            waves: 0.0,
            wants: None,
        };
        Self {
            beds,
            bodies,
            arms,
            tram,
            rails: rails(way),
            whale,
            ball,
            game: Ball::new(),
            aboard,
            heard: 0,
            then: 0.0,
            seats: [nobody; GUESTS.len() + ABOARD],
        }
    }

    /// Moves everybody on to `time` for a rider at `s` metres.
    pub fn show(&mut self, scene: &mut Scene, way: &Way, s: f32, time: f32) {
        let mut left = (time - self.then).clamp(0.0, 0.25);
        self.then = time;
        let stops = &way.stops;
        let pulls = self.aboard.borrow().pulls;
        if pulls < self.heard {
            // Another ride.
            self.game = Ball::new();
        }
        let mut hit = pulls > self.heard;
        self.heard = pulls;
        // Who is near enough to play, and still here.
        let plays = |k: usize| {
            let (ahead, ..) = floats(way, k - 1, s);
            s > stops.wide - 22.0
                && s < stops.lift + GUESTS[k - 1].2 - 6.0
                && (-1.0..21.0).contains(&ahead)
        };
        let far = |k: usize| GUESTS[k - 1].0.hypot(GUESTS[k - 1].1);
        while left > 1e-5 {
            let dt = left.min(1.0 / 60.0);
            left -= dt;
            self.game.step(dt, hit, GUESTS.len(), plays, far);
            hit = false;
        }
        self.aboard.borrow_mut().away = !self.game.in_reach();

        let visible = s > stops.hall.0 - 60.0 && s < stops.rose;
        let hands = |k: usize| {
            if k == YOU {
                return way.afloat(s, 1.15, 0.0).0 + Vec3::Y * 0.95;
            }
            let (ahead, aside, _) = floats(way, k - 1, s);
            way.afloat(s, ahead + 0.2, aside).0 + Vec3::Y * 1.45
        };
        let ball = self.game.at(hands);
        for (k, seat) in self.seats.iter_mut().enumerate().take(GUESTS.len()) {
            let (ahead, aside, waves) = floats(way, k, s);
            let (at, on) = way.afloat(s, ahead, aside);
            let beat = k as f32 * 1.7;
            // Each turns a little on its own way, and rocks.
            let yaw = (-on.x).atan2(-on.z) + 0.30 * (time * 0.23 + beat).sin();
            let up = way.rail.tangent(s + ahead).y.asin();
            *seat = Seat {
                at: at + Vec3::Y * (0.04 * (time * 1.3 + beat).sin()),
                turn: Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_x(up + 0.03 * (time * 1.1 + beat).sin())
                    * Quat::from_rotation_z(0.04 * (time * 0.9 + beat).sin()),
                waves: waves
                    .max(smooth(0.1, 0.4, self.game.cheered) * smooth(1.9, 1.2, self.game.cheered)),
                wants: (self.game.wanted_by() == Some(k + 1))
                    .then_some(ball)
                    .flatten(),
            };
        }
        // The tram, and who is in it.
        let on = s + along(&TRAM, s - stops.wide) - (stops.hall.1 + 12.0);
        let there = (6.0..self.rails.length() - 6.0).contains(&on);
        let at = self.rails.position(on);
        let ahead = self.rails.tangent(on).with_y(0.0).normalize_or(Vec3::Z);
        let turn = Quat::from_rotation_y((-ahead.x).atan2(-ahead.z));
        if let Some(transform) = scene.transform_mut(self.tram) {
            transform.visible = there;
            transform.position = at;
            transform.rotation = turn;
        }
        for (k, seat) in self.seats.iter_mut().skip(GUESTS.len()).enumerate() {
            // Along the side towards the river, turned to it: the river is on the left of the tram.
            let own = Vec3::new(-0.45, CAR[2] + 0.35, -4.0 + 1.14 * k as f32);
            *seat = Seat {
                at: at + turn * own,
                turn: turn * Quat::from_rotation_y(FRAC_PI_2),
                waves: smooth(26.0, 14.0, (on - (s - stops.hall.1 - 12.0) - 6.0).abs()),
                wants: None,
            };
        }
        let nowhere = Mat4::from_scale(Vec3::splat(1e-4));
        let seats = &self.seats;
        let shown = |k: usize| if k < GUESTS.len() { visible } else { there };
        let place = |k: usize| {
            if shown(k) {
                Mat4::from_rotation_translation(seats[k].turn, seats[k].at)
            } else {
                nowhere
            }
        };
        for node in [self.beds, self.bodies] {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.refit_matrices(|k, matrix| *matrix = place(k));
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.arms) {
            mesh.refit_matrices(|n, matrix| {
                let (k, side) = (n / 2, if n % 2 == 0 { 1.0 } else { -1.0 });
                let seat = &seats[k];
                let shoulder = SHOULDER * Vec3::new(side, 1.0, 1.0);
                let rest = Vec3::new(0.35 * side, -0.75, -0.55);
                let up = Vec3::new(
                    side * (0.30 + 0.34 * (time * 5.2 + k as f32).sin()),
                    1.0,
                    -0.1,
                );
                let mut to = rest.lerp(
                    up,
                    if side > 0.0 {
                        seat.waves
                    } else {
                        0.35 * seat.waves
                    },
                );
                if let Some(ball) = seat.wants {
                    to = seat.turn.inverse() * (ball - seat.at) - shoulder;
                }
                let to = Quat::from_rotation_arc(Vec3::Y, to.normalize_or(Vec3::Y));
                *matrix = place(k) * Mat4::from_rotation_translation(to, shoulder);
            });
        }
        for node in &self.ball {
            if let Some(transform) = scene.transform_mut(*node) {
                transform.visible = ball.is_some();
                transform.scale = Vec3::splat(1.35);
                transform.position = ball.unwrap_or(Vec3::ZERO);
                transform.rotation =
                    Quat::from_rotation_x(time * 1.3) * Quat::from_rotation_z(0.5 + time * 0.6);
            }
        }
        self.whale(scene, way, s, time);
    }

    fn whale(&self, scene: &mut Scene, way: &Way, s: f32, time: f32) {
        let on = s - way.stops.wide;
        let place = |on: f32| {
            // She keeps to a line of her own, not to every bend of the river.
            let (at, ..) = way.water(way.stops.wide + on.max(0.0));
            at + Vec3::new(
                -along(&ASIDE, on),
                along(&OVER, on),
                along(&AHEAD, on) + on.min(0.0),
            )
        };
        let there = (AHEAD[0].0..AHEAD[3].0).contains(&on);
        if let Some(transform) = scene.transform_mut(self.whale) {
            transform.visible = there;
            let goes = (place(on + 2.0) - place(on - 2.0)).normalize_or(Vec3::Z);
            let flat = goes.with_y(0.0).normalize_or(Vec3::Z);
            transform.position = place(on);
            transform.rotation = Quat::from_rotation_y((-flat.x).atan2(-flat.z))
                * Quat::from_rotation_x(goes.y.asin() * 0.7 + 0.04 * (time * 0.5).sin())
                * Quat::from_rotation_z(0.10 * (time * 0.21).sin());
        }
    }
}

const WHALE: Make<'static> = Make {
    weave: Weave {
        body: (60, 44),
        over: 0.36,
        fins: (30, 9),
    },
    held: [
        Held {
            up: -0.10,
            back: 0.35,
        },
        Held {
            up: -0.10,
            back: 0.35,
        },
    ],
    straps: &[],
    from_below: true,
    one_side: false,
};

/// The rider's own sunbed, and what throws their shadow on the screen: it sits behind the eye.
fn you(scene: &mut Scene, way: &Way) {
    let rider = scene.add_group(RIDER, Transform::from_translation(way.rail.position(0.0)));
    let [bed, body, _] = peg();
    let mut head = Parts::new();
    head.egg(Vec3::new(0.11, 0.14, 0.12), Vec3::ZERO, Quat::IDENTITY);
    let head = (head.mesh(), 0);
    for ((mesh, _), hex, at, name) in [
        (
            head,
            0xe8c8a8,
            Vec3::new(0.0, 0.34, 0.50),
            "again-your-head",
        ),
        (bed, 0xe8b23a, Vec3::new(0.0, -0.74, 0.0), "again-your-bed"),
        (body, 0x8a6a5a, Vec3::new(0.0, -0.66, 0.34), "again-you"),
    ] {
        let mesh = Mesh::new(Geometry::custom(mesh), grey(hex))
            .with_name(name)
            .with_position(at);
        scene.add_mesh_to(rider, mesh);
    }
}

/// Tram 14, as a box with windows.
fn tram(scene: &mut Scene) -> NodeId {
    let [long, wide, floor, sill, eaves, roof] = CAR;
    let (long, wide) = (0.5 * long, 0.5 * wide);
    let mut paint = Batch::new();
    let mut pale = Batch::new();
    let mut bx = |pale_: bool, min: [f32; 3], max: [f32; 3]| {
        let (min, max) = (Vec3::from(min), Vec3::from(max));
        let batch = if pale_ { &mut pale } else { &mut paint };
        batch.cuboid((min + max) * 0.5, (max - min) * 0.5, Quat::IDENTITY);
    };
    bx(false, [-wide, floor - 0.25, -long], [wide, floor, long]);
    for side in [-1.0_f32, 1.0] {
        let (a, b) = (side * wide, side * (wide - 0.06));
        let (x0, x1) = (a.min(b), a.max(b));
        bx(false, [x0, floor, -long], [x1, sill, long]);
        for k in 0..=8 {
            let z = -long + 0.05 + (2.0 * long - 0.1) * k as f32 / 8.0;
            bx(true, [x0, sill, z - 0.05], [x1, eaves, z + 0.05]);
        }
        bx(
            false,
            [-wide, floor, side * long - 0.03],
            [wide, sill, side * long + 0.03],
        );
    }
    bx(
        true,
        [-wide - 0.1, eaves, -long - 0.2],
        [wide + 0.1, eaves + 0.2, long + 0.2],
    );
    bx(
        true,
        [-0.7 * wide, eaves + 0.2, -0.8 * long],
        [0.7 * wide, roof, 0.8 * long],
    );
    for z in [-1.6_f32, 1.6] {
        bx(false, [-0.9, 0.0, z - 0.5], [0.9, floor - 0.2, z + 0.5]);
    }
    let node = scene.add_group("again-tram", Transform::IDENTITY);
    for (batch, hex) in [(paint, 0x2f6a58), (pale, 0xe8dcc0)] {
        for mesh in batch.finish() {
            let mesh = Mesh::new(Geometry::custom(mesh), grey(hex))
                .with_name("again-tram")
                .with_frustum_culled(false);
            scene.add_mesh_to(node, mesh);
        }
    }
    node
}

#[cfg(test)]
mod tests {
    use super::super::course::way;
    use super::*;

    /// Everybody stays on the water, nobody comes nearer to anybody than a sunbed is wide, and they fall
    /// back one by one until the rider is alone.
    #[test]
    fn they_keep_their_places_and_leave_one_by_one() {
        let way = way();
        let mut left = [None; GUESTS.len()];
        let mut s = way.stops.wide - 40.0;
        while s < way.stops.rose {
            for (a, gone) in left.iter_mut().enumerate() {
                let (ahead, aside, _) = floats(way, a, s);
                assert!(aside.abs() <= way.half(s + ahead));
                // They pass the rider by the side of them, not through them.
                assert!(ahead.abs() > 1.6 || aside.abs() > 1.0, "guest {a} at {s}");
                if ahead < -6.0 && gone.is_none() {
                    *gone = Some(way.when(s));
                }
                for b in 0..a {
                    let (on, off, _) = floats(way, b, s);
                    assert!(
                        (on - ahead).abs() > 1.9 || (off - aside).abs() > 0.85 || ahead < -3.0,
                        "{a} and {b} at {s}: {ahead} {aside} and {on} {off}"
                    );
                }
            }
            s += 0.5;
        }
        let mut times: Vec<f32> = left.into_iter().map(|t| t.expect("all go")).collect();
        times.sort_by(f32::total_cmp);
        println!("they are gone at {times:?}");
        assert!(way.when(way.stops.rose) - times[times.len() - 1] > 4.0);
        for pair in times.windows(2) {
            assert!(pair[1] - pair[0] > 0.6, "{times:?}");
        }
    }

    /// The whale is over the river and never in it, nor in the way of anybody.
    #[test]
    fn she_swims_over_them() {
        let way = way();
        let hull = crate::links::whale::shape::hull(&WHALE.weave, &[]);
        let low = (hull.vertices.iter()).fold(0.0_f32, |m, v| m.min(v.pos[1])) * SIZE;
        for (_, over) in OVER {
            assert!(over + low > 5.0, "{over} {low}");
        }
        assert!(way.when(way.stops.wide + 110.0) > way.when(way.stops.wide + 70.0) + 3.0);
    }
}
