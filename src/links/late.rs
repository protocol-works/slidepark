//! The last tram: "Tram 14 does not stop". Out of the depot as ever, up over the valley as the ground
//! falls away, past the stop at the observatory, through the cloud and on along the top of it into
//! the night, to Terminus. It is the car of the first lap (`tram.rs`) and is boarded and left by the
//! same door.
//!
//! Everything on the way is a function of the seconds since the car began to move, which its
//! [`line::Clock`] tells from how far it has come. The rails climb, the car does not: it stays as level
//! as that of a funicular, and so does the view out of it.
//!
//! | Seconds | |
//! | --- | --- |
//! | 0 to 24 | the yard, the valley, the greenhouse below |
//! | 24 to 37 | the bell, the stop, the dome that turns after the tram (`late/stop.rs`) |
//! | 37 to 46 | the cloud, and dusk over it (`late/sky.rs`) |
//! | 42 to 60 | the whale (`late/whale.rs`) |
//! | 50 to 85 | water, kelp and the ball (`late/water.rs`, `late/passengers.rs`) |
//! | 53 to 86 | webs, spirals and lattices of neon, and a tunnel of it (`late/lights.rs`) |
//! | 64 to 87 | the car opens onto the same car (`late/train.rs`) |
//! | 80 to 91 | the lantern and the platform (`late/landing.rs`) |
//!
//! The bell cord (`late/rings.rs`) can be pulled all the way.

mod landing;
mod lights;
mod line;
mod passengers;
mod rails;
mod rings;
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
use super::hill::{self, GOLDEN, OBSERVATORY};
use super::rail::{Gaze, RideSpec};
use super::{Link, RideMark, tram};
use crate::assets::{TexKind, register};
use crate::interact::things::Stuff;
use crate::shared::Shared;
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, Shot};
use line::{Clock, along};
use sky::Now;

/// Where the passenger looks, by the second: radians to the left of straight ahead and up. First
/// about the car, then down out of their own window at the valley, the greenhouse, the stop and the
/// dome, then ahead into the cloud, across the aisle to the whale, down the car, and at last to the
/// lantern. Sixteen are as many as there may be.
const LOOKS: [(f32, f32, f32); 16] = [
    (0.0, 0.12, 0.0),
    (7.5, 0.20, 0.0),
    (13.0, -1.05, -0.18),
    (22.6, -0.78, -0.26),
    (26.8, -0.26, -0.02),
    (29.6, -0.46, -0.08),
    (31.4, -0.98, -0.28),
    (33.3, -1.66, -0.40),
    (35.8, -2.02, -0.34),
    (40.0, -0.30, 0.04),
    (44.6, 0.85, 0.06),
    (49.0, 1.50, 0.02),
    (53.2, 1.50, 0.02),
    (57.0, 0.22, -0.10),
    (78.0, 0.12, -0.02),
    (87.0, 0.62, 0.02),
];

/// The pictures of the playthrough, by the second.
const MARKS: [(f32, &str); 13] = [
    (6.0, "leaving-the-depot"),
    (15.0, "the-ground-falls-away"),
    (22.5, "over-the-greenhouse"),
    (29.0, "waved-on"),
    (34.7, "the-dome-turns"),
    (45.5, "over-the-cloud"),
    (51.0, "an-eye-at-the-window"),
    (58.0, "water-and-kelp"),
    (63.5, "the-ball"),
    (70.0, "the-same-car"),
    (77.0, "and-the-same"),
    (84.0, "one-lantern"),
    (90.5, "quiet"),
];

/// When the scripted passenger pulls the cord: for the stop, in the water, and down the train.
const PULLS: [f32; 4] = [23.6, 59.0, 72.5, 75.5];

/// How bright the lamps of the car are: brighter as it gets dark, and low at last.
const LAMPS: [(f32, f32); 6] = [
    (0.0, 1.0),
    (37.0, 1.0),
    (43.0, 2.0),
    (60.0, 2.6),
    (79.0, 2.6),
    (87.0, 0.75),
];
/// How much of the sun is left in the car.
const SUN: [(f32, f32); 4] = [(37.5, 1.0), (41.0, 0.22), (56.0, 0.10), (68.0, 0.0)];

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
    sky: sky::Sky,
    stop: stop::Stop,
    whale: whale::Whale,
    train: train::Train,
    lights: lights::Lights,
    water: water::Water,
    rope: rings::Rope,
    passengers: passengers::Passengers,
    landing: landing::Landing,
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
        let (lamps, sun) = (along(&LAMPS, ride), along(&SUN, ride));
        let drawn = train::Drawn::at(ride, time);

        self.sky.show(scene, &now);
        self.stop.show(scene, &self.clock, (ride, time));
        self.whale.show(scene, &now, lamps * 0.4);
        let wet = (water::Water::stands(ride) / 0.16).clamp(0.0, 1.0);
        self.train.draw(scene, &drawn, body, (lamps, sun, wet));
        let (dusk, night) = sky::Sky::hours(ride);
        let mix = |hours: [Vec3; 3]| {
            let [day, late, dark] = hours;
            day.lerp(late, dusk).lerp(dark, night).to_array()
        };
        let [left, right] = lights::Lights::thrown(ride, time);
        let thrown = (left + right) * 0.5;
        let lit = water::Lit {
            lamps,
            air: mix([
                Vec3::new(0.42, 0.30, 0.20),
                Vec3::new(0.13, 0.085, 0.13),
                Vec3::new(0.012, 0.012, 0.028),
            ]),
            outside: mix([
                Vec3::new(1.0, 0.72, 0.48),
                Vec3::new(0.40, 0.20, 0.25),
                Vec3::new(0.014, 0.013, 0.040),
            ]),
            neon: [left, right],
            thrown,
        };
        let (_, wet) = passengers::ball(ride);
        (self.water).show(scene, (ride, time), &drawn, &self.rings, &lit, wet);
        self.rope.draw(scene, body, &self.rings, time);
        (self.lights).show(scene, &now, body, &drawn, &self.rings);
        let sight = stop::Stop::sight(ride)
            .map(|at| body.inverse().transform_point3(at))
            .or_else(|| whale::Whale::eye(ride).filter(|eye| eye.length() < 60.0));
        (self.passengers).show(scene, (ride, time), &drawn, &self.rings, sight);
        (self.landing).show(scene, ride, at + Vec3::Y * 1.76);
    }
}

/// The review cameras: the parts of the way that can be looked at while the car is elsewhere.
fn shots(clock: &Clock) -> Vec<Shot> {
    let at = |seconds: f32| line::car(clock.progress(seconds)).0;
    vec![
        Shot::new(
            "the-line-leaves-the-ground",
            at(9.0) + Vec3::new(-16.0, 1.5, 13.0),
            at(12.0) + Vec3::Y * 1.0,
        )
        .with_fov(58.0),
        Shot::new(
            "the-stop",
            at(28.0) + Vec3::new(0.0, 2.2, 0.0),
            at(30.5) + Vec3::new(3.0, 0.5, 0.0),
        )
        .with_fov(58.0),
        Shot::new(
            "the-dome-from-the-line",
            at(32.6) + Vec3::Y * 1.8,
            OBSERVATORY + Vec3::Y * 10.0,
        )
        .with_fov(58.0),
    ]
}

/// Builds the link.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let rail = line::seat().clone();
    let clock = Clock::of(&rail, &spec());
    let mut scene = tram::landscape(ctx)?;
    rails::clear(&mut scene);
    let sky = sky::Sky::new(&mut scene);
    let stuff = Stuff::new(ctx, &mut scene);
    let stop = stop::Stop::new(&mut scene, ctx, &clock)?;
    rails::lay(&mut scene, ctx)?;
    let whale = whale::Whale::new(&mut scene, ctx)?;

    let first = scene.point_lights().len();
    let (carriage, mut sway) = tram::add_moving_car(&mut scene, ctx, &GOLDEN, true)?;
    let lights = first..scene.point_lights().len();
    let body = (scene.meshes().iter())
        .rev()
        .find_map(|mesh| {
            let node = scene.graph().node(mesh.node)?;
            (node.name == "tram-varnish").then_some(node.parent)?
        })
        .ok_or("the tram car has no body")?;
    let train = train::Train::new(&mut scene, body, lights);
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
    let passengers = passengers::Passengers::new(&mut scene, &stuff, body);
    let landing = landing::Landing::new(&mut scene, ctx)?;
    let (_, onward) = line::car(clock.progress(70.0));
    let lights = lights::Lights::new(&mut scene, body, onward);

    let mut post = hill::outdoor_look(1.06, 1.0);
    post.ssao.enabled = true;
    post.ssao.radius = 0.4;

    let aboard = Shared::<Aboard>::default();
    let scripted: &'static [f32] = {
        static PULLED: std::sync::OnceLock<[f32; PULLS.len()]> = std::sync::OnceLock::new();
        PULLED.get_or_init(|| PULLS.map(|at| clock.progress(at)))
    };
    let cord = Cord {
        verb: "Pull",
        object: "bell cord",
        within: (clock.progress(5.0), clock.progress(84.0)),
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
    let shots = shots(&clock);
    let ride = ride(&clock);
    let mut show = Show {
        clock,
        aboard,
        carriage,
        rings: rings::Rings::default(),
        sky,
        stop,
        whale,
        train,
        lights,
        water,
        rope,
        passengers,
        landing,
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
