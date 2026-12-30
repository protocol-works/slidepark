//! The last tram: "Tram 14 does not stop". Out of the night of the depot through a tunnel of its windows
//! into the evening, up over the valley as the ground falls away, past the stop at the observatory, through
//! the cloud and on along the top of it into the night, to Terminus. It is the car of the first lap (`tram.rs`) and is boarded and left by the
//! same door.
//!
//! Everything on the way is a function of the seconds since the car began to move, which its
//! [`line::Clock`] tells from how far it has come. The rails climb, the car does not: it stays as level
//! as that of a funicular, and so does the view out of it.
//!
//! | Seconds | |
//! | --- | --- |
//! | 0 to 12 | the tunnel, night between its panes and evening at its end (`late/passage.rs`) |
//! | 12 to 24 | the valley, the greenhouse below, while the sun goes (`late/evening.rs`) |
//! | 24 to 37 | the bell, the stop, the dome that turns after the tram (`late/stop.rs`) |
//! | 37 to 46 | the cloud with another tram in it, and dusk over it (`late/mist.rs`, `late/sky.rs`) |
//! | 42 to 64 | the whale (`late/whale.rs`) |
//! | 59 to 81 | water and kelp, and then the ball (`late/water.rs`, `late/passengers.rs`) |
//! | 67 to 81 | a funnel, a cobweb and a tunnel of petals (`late/lights.rs`) |
//! | 80 to 95 | the car opens onto the same car (`late/train.rs`) |
//! | 86 to 101 | the lantern and the platform (`late/landing.rs`) |
//!
//! Never more than one thing that cannot be begins at a time, and the last of them has gone when the car
//! begins to repeat itself.
//!
//! The bell cord (`late/rings.rs`) can be pulled all the way.

pub(crate) mod breath;
mod evening;
mod green;
mod landing;

mod lights;
mod line;
mod mist;
pub(crate) mod night;

mod passage;
mod passengers;
mod rails;
mod rings;
mod sign;
mod sky;
pub(crate) mod station;
mod stop;
#[cfg(test)]
mod tests;
mod train;
mod water;
mod whale;

use relic::prelude::*;

use super::cord::{Aboard, Cord};
use super::hill::{self, GOLDEN, GREENHOUSE, OBSERVATORY};
use super::rail::{Gaze, RideSpec};
use super::{Link, RideMark, tram};
use crate::assets::{TexKind, register};
use crate::interact::things::Stuff;
use crate::shared::Shared;
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, Shot};
use line::Clock;
pub(super) use line::along;
use sky::Now;

/// Where the passenger looks, by the second: radians to the left of straight ahead and up. First down
/// the car into the tunnel, then out of their own window at that and the valley, the greenhouse, the stop and the dome, then ahead into the
/// cloud, across the aisle to the whale and after her, down the car, and at last to the lantern.
/// Sixteen are as many as there may be.
const LOOKS: [(f32, f32, f32); 16] = [
    (3.4, 0.10, 0.03),
    (8.0, -0.72, 0.06),
    (13.4, -1.22, 0.0),
    (22.6, -0.96, -0.12),
    (26.8, -0.26, -0.02),
    (29.6, -0.52, -0.08),
    (33.3, -1.40, -0.25),
    (35.8, -2.02, -0.16),
    (40.0, -0.30, 0.04),
    (44.6, 0.85, 0.06),
    (49.0, 1.24, 0.02),
    (53.8, 1.26, 0.02),
    (58.8, 0.82, -0.12),
    (63.5, 0.20, -0.12),
    (95.0, 0.62, 0.02),
    (100.0, 1.42, 0.05),
];

/// The pictures of the playthrough, by the second.
const MARKS: [(f32, &str); 17] = [
    (4.0, "leaving-the-depot"),
    (8.5, "the-glass-gets-warm"),
    (11.8, "out-of-the-mouth"),
    (16.0, "the-ground-falls-away"),
    (22.5, "over-the-greenhouse"),
    (29.0, "waved-on"),
    (34.7, "the-dome-turns"),
    (39.0, "in-the-cloud"),
    (44.5, "over-the-cloud"),
    (51.0, "an-eye-at-the-window"),
    (58.0, "she-draws-ahead"),
    (65.5, "water-and-kelp"),
    (70.5, "the-ball"),
    (75.5, "petals"),
    (87.0, "the-same-car-and-the-same"),
    (94.0, "one-lantern"),
    (99.5, "quiet"),
];

/// How deep the grain of the varnish is. Lit along by a low sun or by neon it would sparkle, so on the way
/// it is worn smooth; at both ends the wood is that of the places there.
const GRAIN: [(f32, f32); 4] = [(4.0, 1.0), (9.0, 0.25), (93.0, 0.25), (97.0, 1.0)];

/// When the scripted passenger pulls the cord: for the stop, in the water, and down the train.
const PULLS: [f32; 4] = [23.6, 64.5, 74.0, 85.0];

/// How bright the lamps of the car are: as in the depot at first, brighter as it gets dark, low while the whale looks in, and low
/// at last.
const LAMPS: [(f32, f32); 10] = [
    (5.0, 1.9),
    (13.0, 1.0),
    (37.0, 1.0),
    (43.0, 1.9),
    (46.2, 1.9),
    (49.4, 1.15),
    (55.0, 1.15),
    (60.0, 2.3),
    (91.0, 2.3),
    (96.5, 0.75),
];
/// How much of the sun is left in the car.
const SUN: [(f32, f32); 6] = [
    (6.0, 1.0),
    (20.0, 0.6),
    (34.0, 0.12),
    (41.0, 0.22),
    (47.0, 0.22),
    (49.5, 0.0),
];

/// How the passenger rides, but for where they look.
fn spec() -> RideSpec {
    let mut ride = tram::seated(line::CRUISE);
    // The view keeps to the car, which does not lean.
    ride.bank = 0.0;
    ride.level = true;
    ride
}

/// The same with their glances.
fn ride(clock: &Clock) -> RideSpec {
    let gaze = LOOKS.map(|(at, yaw, pitch)| Gaze {
        at: clock.progress(at),
        yaw,
        pitch,
    });
    spec().with_gaze(&gaze)
}

/// Everything that moves on the way.
struct Show {
    clock: Clock,
    aboard: Shared<Aboard>,
    carriage: NodeId,
    /// The bell cord's rings, and when each part was last told.
    rings: rings::Rings,
    passage: passage::Passage,
    sky: sky::Sky,
    evening: evening::Evening,
    mist: mist::Mist,

    stop: stop::Stop,
    whale: whale::Whale,
    train: train::Train,
    /// The woodwork, and how deep its grain is where the ride begins.
    wood: Vec<(NodeId, f32)>,
    /// The globes of the lamps and what burns in them, and how bright.
    globes: Vec<(NodeId, f32)>,
    lights: lights::Lights,
    water: water::Water,
    rope: rings::Rope,
    passengers: passengers::Passengers,
    landing: landing::Landing,
    breath: breath::Breath,
}

impl Show {
    /// How far the ride has come. What is left of the ride before does not count: until the car
    /// moves, it stands where it starts.
    fn progress(&self, scene: &Scene) -> f32 {
        let stands = (scene.graph().node(self.carriage))
            .is_some_and(|car| car.transform.position.distance(line::seat().position(0.0)) < 0.5);
        let told = self.aboard.borrow().progress;
        if stands { told.min(0.01) } else { told }
    }

    fn show(&mut self, scene: &mut Scene, time: f32) {
        let progress = self.progress(scene);
        let ride = self.clock.seconds(progress);
        let (at, way) = line::car(progress);
        let now = Now {
            ride,
            time,
            s: progress * line::seat().length(),
            at,
            way,
        };
        let pulls = self.aboard.borrow().pulls;
        let turn = Quat::from_rotation_arc(Vec3::NEG_Z, way);
        let body = Mat4::from_rotation_translation(turn, at);
        self.rings.step(ride, pulls);
        let inside = passage::inside(ride);
        let (lamps, sun) = (
            along(&LAMPS, ride) * night::lamps(ride),
            along(&SUN, ride) * (1.0 - inside),
        );
        let drawn = train::Drawn::at(ride, time);

        self.passage.show(scene, &now);
        self.sky.show(scene, &now);
        (self.evening).show(scene, ride, now.s, sky::Sky::cloud(ride));
        self.mist.show(scene, &now);
        self.stop.show(scene, &self.clock, (ride, time));
        self.whale.show(scene, &now, lamps * 0.4);
        let wet = (water::Water::stands(ride) / 0.16).clamp(0.0, 1.0);
        self.train.draw(scene, &drawn, body, (lamps, sun, wet));
        for (node, deep) in &self.wood {
            let deep = deep * along(&GRAIN, ride);
            if let Some(mesh) = scene.mesh_mut(*node) {
                mesh.material.normal_scale = deep;
            }
            if let Some(row) = scene.instanced_mesh_mut(*node) {
                row.material.normal_scale = deep;
            }
        }
        for (node, bright) in &self.globes {
            let bright = bright * night::lamps(ride);
            if let Some(mesh) = scene.mesh_mut(*node) {
                mesh.material.emissive = bright;
            }
            if let Some(row) = scene.instanced_mesh_mut(*node) {
                row.material.emissive = bright;
            }
        }
        let (dusk, night) = sky::Sky::hours(ride);
        let mix = |hours: [Vec3; 3]| {
            let [day, late, dark] = hours;
            (day.lerp(late, dusk).lerp(dark, night))
                .lerp(dark, inside)
                .to_array()
        };
        self.lights.show(scene, &now, &drawn, &self.rings);
        let [left, right] = self.lights.thrown(scene, body);
        let thrown = (left + right) * 0.5;
        self.sky.lit_by(scene, self.lights.on_the_cloud(scene));
        let lit = water::Lit {
            lamps,
            air: mix([
                Vec3::new(0.42, 0.30, 0.20).lerp(Vec3::new(0.10, 0.11, 0.18), evening::gone(ride)),
                Vec3::new(0.13, 0.085, 0.13),
                Vec3::new(0.012, 0.012, 0.028),
            ]),
            outside: mix([
                Vec3::new(1.0, 0.72, 0.48).lerp(Vec3::new(0.20, 0.22, 0.35), evening::gone(ride)),
                Vec3::new(0.40, 0.20, 0.25),
                Vec3::new(0.014, 0.013, 0.040),
            ]),
            neon: [left, right],
            thrown,
        };
        let (_, wet) = passengers::ball(ride);
        (self.water).show(scene, (ride, time), &drawn, &self.rings, &lit, wet);
        self.rope.draw(scene, body, &self.rings, time);

        let sight = stop::Stop::sight(ride)
            .map(|at| body.inverse().transform_point3(at))
            .or_else(|| whale::Whale::eye(ride).filter(|eye| eye.length() < 60.0));
        (self.passengers).show(scene, (ride, time), &drawn, &self.rings, sight);
        (self.landing).show(scene, (ride, time), at + Vec3::Y * 1.76);
        self.breath.hold(scene, breath::after(ride));
    }
}

/// The review cameras. The car stands where it starts for them, within the tunnel, and so do they; what
/// comes later is in the pictures of the playthrough.
fn shots() -> Vec<Shot> {
    let (middle, way) = line::car(0.0);
    let right = way.cross(Vec3::Y);
    let at = |x: f32, y: f32, z: f32| middle + right * x + Vec3::Y * y + way * z;
    vec![
        Shot::new(
            "down-the-car-into-the-tunnel",
            at(-0.25, 2.05, -3.2),
            at(-0.1, 1.9, 6.0),
        )
        .with_fov(62.0),
        Shot::new(
            "the-tunnel-from-the-seat",
            at(tram::SEAT - 0.3, 1.8, -0.6),
            at(6.0, 2.3, 3.2),
        )
        .with_fov(62.0),
    ]
}

/// What is looked at on the way: no tree may stand before it, and the hill is planted finely along the
/// way between.
fn sights(clock: &Clock) -> Vec<(Vec3, Vec3)> {
    let rail = line::seat();
    [
        (13.5, GREENHOUSE),
        (18.0, GREENHOUSE),
        (22.5, GREENHOUSE),
        (29.0, OBSERVATORY),
    ]
    .map(|(at, sight)| (rail.position(clock.progress(at) * rail.length()), sight))
    .to_vec()
}

/// The seconds of the ride for somebody who has come as far as `progress`: for the sound, which has nothing else to
/// go by. Built with the ride.
pub(crate) fn seconds(progress: f32) -> f32 {
    line::clock().seconds(progress)
}

/// What the sound goes by on the way: where there are rails again, in metres; from when to when the whale looks in; when the water comes, stands, goes and
/// is gone; and the same for the petals.
pub(crate) const RAILS: f32 = line::RAILS;
pub(crate) const LOOKS_IN: (f32, f32) = (whale::LOOKS[1].0, whale::LOOKS[2].0);
pub(crate) const WATER: [f32; 4] = times(water::WATER);
pub(crate) const PETALS: [f32; 4] = times(lights::PETALS);

const fn times(keys: [(f32, f32); 4]) -> [f32; 4] {
    [keys[0].0, keys[1].0, keys[2].0, keys[3].0]
}

/// When the ball is touched, and whether that is by the water.
pub(crate) const BALL: [(f32, bool); 11] = passengers::touches();

/// Builds the link.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let rail = line::seat().clone();
    let clock = line::clock().clone();
    let (mut scene, posts) = tram::landscape_along(ctx, rail.points(), &sights(&clock))?;
    rails::clear(&mut scene);
    green::closer(&mut scene);
    let evening = evening::Evening::new(&mut scene, ctx, &posts)?;
    let sky = sky::Sky::new(&mut scene);
    let passage = passage::Passage::new(&mut scene, ctx)?;
    let mist = mist::Mist::new(&mut scene);
    let stuff = Stuff::new(ctx, &mut scene);
    let stop = stop::Stop::new(&mut scene, ctx, &clock)?;
    rails::lay(&mut scene, ctx)?;
    let whale = whale::Whale::new(&mut scene, ctx)?;

    let first = scene.point_lights().len();
    // It has no blind: the board one hangs up says where it goes, and [`sign`] shows that.
    let (carriage, mut sway) = tram::add_moving_car(&mut scene, ctx, &GOLDEN, tram::Duty::Late)?;
    let lights = first..scene.point_lights().len();
    let body = (scene.meshes().iter())
        .rev()
        .find_map(|mesh| {
            let node = scene.graph().node(mesh.node)?;
            (node.name == "tram-varnish").then_some(node.parent)?
        })
        .ok_or("the tram car has no body")?;
    sign::hang(&mut scene, ctx, body)?;
    let train = train::Train::new(&mut scene, body, lights);
    let varnished = |name: &str| ["tram-varnish", "tram-benches", "late-arch"].contains(&name);
    let wood: Vec<(NodeId, f32)> = (scene.meshes().iter())
        .map(|mesh| (mesh.node, mesh.material.normal_scale))
        .chain(
            (scene.instanced_meshes().iter()).map(|row| (row.node, row.mesh.material.normal_scale)),
        )
        .filter(|(node, _)| (scene.graph().node(*node)).is_some_and(|node| varnished(&node.name)))
        .collect();
    let globes: Vec<(NodeId, f32)> = (scene.meshes().iter())
        .map(|mesh| (mesh.node, mesh.material.emissive))
        .chain((scene.instanced_meshes().iter()).map(|row| (row.node, row.mesh.material.emissive)))
        .filter(|(node, _)| {
            (scene.graph().node(*node)).is_some_and(|node| node.name.starts_with("tram-lamp"))
        })
        .collect();
    let leaves = ctx
        .assets
        .texture("links/first_kelp.webp", TexKind::Color)?;
    let leaves = register(&mut scene, &leaves);
    let water = water::Water::new(&mut scene, body, leaves);
    let cloth = stuff.matt(0x8a2f2a);
    let brass = ctx
        .material(&mut scene, "tram_brass", 1.0)?
        .with_metallic(1.0);
    let rope = rings::Rope::new(&mut scene, body, cloth, brass);
    let passengers = passengers::Passengers::new(&mut scene, &stuff, brass, body);
    let landing = landing::Landing::new(&mut scene, ctx)?;
    let (_, onward) = line::car(clock.progress(70.0));
    let lights = lights::Lights::new(&mut scene, ctx, body, onward)?;

    let mut post = crate::vision::without_ghosts(hill::outdoor_look(1.06, 1.0));
    post.ssao.enabled = true;
    post.ssao.radius = 0.4;

    let aboard = Shared::<Aboard>::default();
    let scripted = PULLS.map(|at| clock.progress(at)).to_vec();
    let cord = Cord {
        verb: "Pull",
        object: "bell cord",
        within: (clock.progress(5.0), clock.progress(93.0)),
        scripted,
        aboard: aboard.clone(),
    };
    let marks = MARKS
        .iter()
        .map(|(at, name)| RideMark {
            at: clock.progress(*at),
            name,
        })
        .collect();
    let shots = shots();
    let ride = ride(&clock);
    let breath = breath::Breath::of(&scene);
    let mut show = Show {
        clock,
        aboard,
        carriage,
        rings: rings::Rings::default(),
        passage,
        sky,
        evening,
        mist,
        stop,
        whale,
        train,
        wood,
        globes,
        lights,
        water,
        rope,
        passengers,
        landing,
        breath,
    };
    show.show(&mut scene, 0.0);
    Ok(Link {
        scene,
        ride,
        post,
        shots,
        marks,
        bore: None,
        cord: Some(cord),
        carriage: Some(carriage),
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate: Some(Box::new(move |scene: &mut Scene, time: f32| {
            sway(scene, time);
            show.show(scene, time);
        })),
        rail,
    })
}
