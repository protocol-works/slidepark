//! The ride back from the Cutting Room, on the film itself. The tube comes out of one picture of a strip
//! among many, and there is nothing but a ribbon of film, four metres wide: each picture on it lights up as
//! one comes onto it. It runs over sprocket wheels that turn, back past the strips, where one sees the room
//! one was in as the one picture that it is, and round to a projector as large as a house, in by its gate,
//! through its lens; and behind that there is no film any more. One rides on its beam, and throws a shadow on
//! the screen at the far end: as large as the screen at first, and as large as oneself where one meets it.
//!
//! `projector/strips.rs`: all the film; `projector/platter.rs`: the plates that it lies on;
//! `projector/wheels.rs`, `projector/machine.rs` and `projector/house.rs`: the wheels, the projector, and what is in it;
//! `projector/beam.rs`: the beam and the screen; `projector/backdrop.rs`: what is far behind all of it.

mod backdrop;
mod beam;
mod house;
mod machine;
mod platter;
mod strips;
mod wheels;

use relic::glam::Mat3;
use relic::prelude::*;

use super::super::cord::Aboard;
use super::super::meshkit::{smooth, tint};
use super::super::rail::{Pace, Rail};
use super::super::slides::course::Course;
use super::film::{Film, Stock, add_lining, show_lining};
use super::kit::{Metals, RIDER, along};
use super::strike::Strikes;
use crate::assets::{TexKind, register};
use crate::shared::Shared;
use crate::zone::{Animator, BuildCtx, BuildResult, yaw_towards};
use crate::zones::guests::Act;
use crate::zones::guests::summer::{Bottom, Casual, Holiday, Outfit, Top};
use beam::Beam;
use machine::{GLASSES, HOLE, Machine, OVER};
use platter::Platters;
use strips::{Loop, RUNS, Strips};

/// The lengths that the way is made of from where the tube ends: over the first wheel, round, past the
/// strips, round, over the second, from there round to where one looks along the beam, up to the gate, through
/// the projector, and on its beam. How long each is and how far it falls.
const LEAD: f32 = 9.0;
const CLIMB: [(f32, f32); 3] = [(9.0, 0.4), (8.0, -2.2), (9.0, 4.0)];
const BENDS: f32 = 11.0;
/// How far round it goes the first time, in degrees: far enough that the picture one came out of is ahead.
const TURN: f32 = 205.0;
const PAST: (f32, f32) = (8.0, 0.5);
/// So many degrees are left of the way back when it goes over the second wheel: there one sees the machine and
/// its beam from the side.
const ASIDE: f32 = 55.0;
const AGAIN: [(f32, f32); 3] = [(6.0, 0.3), (7.0, -1.8), (9.0, 3.2)];
const UP_TO: (f32, f32) = (18.0, 0.4);
const HOUSE: (f32, f32) = (30.0, 0.22);
const LIGHT: (f32, f32) = (42.0, 1.6);
const REST: f32 = 4.0;

/// How long a bend of so many degrees is.
const fn bend(degrees: f32) -> f32 {
    BENDS * degrees * std::f32::consts::PI / 180.0
}

/// Where all of that is along the ride, about, in metres: see [`Way`] for the ride as it is built.
const MOUTH: f32 = 25.1;
/// From the mouth: the strips, the second bend, the straight over the second wheel, and the last bend.
const STRIPS: f32 = 27.2 + bend(TURN);
const BACK: f32 = STRIPS + PAST.0;
const SECOND: f32 = BACK + bend(TURN - ASIDE);
const SWING: f32 = SECOND + 22.9;
const GATE: f32 = MOUTH + SWING + bend(ASIDE) + UP_TO.0;
const FALLS: f32 = GATE + HOUSE.0 + LIGHT.0;
const WHOLE: f32 = FALLS + REST + 10.05;
/// The stretch without a tube, as fractions of the ride, and where the film is in reach.
pub const BARE: (f32, f32) = (MOUTH / WHOLE, FALLS / WHOLE);
pub const REACH: (f32, f32) = (BARE.0, BARE.1 - 0.03);

/// Where one is on the film, where its claw is, one tooth after the other, and where the glasses of the lens
/// are.
pub const ON_FILM: (f32, f32) = (BARE.0, at(GATE));
pub const CLAWS: [f32; 2] = [at(GATE + house::CLAW - 1.6), at(GATE + house::CLAW + 1.6)];
pub const LENS: [f32; 3] = [
    at(GATE + GLASSES[0]),
    at(GATE + GLASSES[1]),
    at(GATE + GLASSES[2]),
];

pub fn course(course: Course) -> Course {
    let course = course.straight(LEAD, 0.9);
    let course = CLIMB
        .into_iter()
        .fold(course, |c, (long, drop)| c.straight(long, drop));
    let course =
        course
            .arc(BENDS, TURN, 1.6)
            .straight(PAST.0, PAST.1)
            .arc(BENDS, ASIDE - TURN, 1.4);
    let course = AGAIN
        .into_iter()
        .fold(course, |c, (long, drop)| c.straight(long, drop));
    course
        .arc(BENDS, -ASIDE, 0.2)
        .straight(UP_TO.0, UP_TO.1)
        .straight(HOUSE.0, HOUSE.1)
        .straight(LIGHT.0, LIGHT.1)
        .straight(REST, 0.4)
}

/// `s` metres along the ride as a fraction of it.
const fn at(s: f32) -> f32 {
    s / WHOLE
}

pub const PACE: &[Pace] = &[
    Pace {
        at: 0.0,
        speed: 4.2,
    },
    Pace {
        at: at(MOUTH),
        speed: 4.6,
    },
    Pace {
        at: at(MOUTH + 16.0),
        speed: 4.2,
    },
    Pace {
        at: at(MOUTH + 28.0),
        speed: 6.8,
    },
    Pace {
        at: at(MOUTH + 58.0),
        speed: 5.6,
    },
    Pace {
        at: at(MOUTH + 78.0),
        speed: 5.2,
    },
    Pace {
        at: at(MOUTH + SECOND),
        speed: 4.2,
    },
    Pace {
        at: at(MOUTH + SECOND + 13.0),
        speed: 3.8,
    },
    Pace {
        at: at(MOUTH + SWING),
        speed: 5.2,
    },
    Pace {
        at: at(GATE - 10.0),
        speed: 5.6,
    },
    Pace {
        at: at(GATE + 3.0),
        speed: 3.6,
    },
    Pace {
        at: at(GATE + HOUSE.0 - 3.0),
        speed: 3.6,
    },
    Pace {
        at: at(GATE + HOUSE.0 + 6.0),
        speed: 4.4,
    },
    Pace {
        at: 1.0,
        speed: 6.0,
    },
];

pub const MARKS: &[(f32, &str)] = &[
    (at(17.0), "a-tunnel-of-film"),
    (at(MOUTH + 1.0), "out-on-the-film"),
    (at(MOUTH + 9.0), "up-the-wheel"),
    (at(MOUTH + 17.5), "over-the-wheel"),
    (at(MOUTH + 24.0), "down"),
    (at(MOUTH + 44.0), "round"),
    (at(MOUTH + 58.0), "one-picture-of-many"),
    (at(MOUTH + 67.0), "the-room-one-was-in"),
    (at(MOUTH + BACK + 12.0), "round-again"),
    (at(MOUTH + SECOND + 1.0), "the-projector"),
    (at(MOUTH + SECOND + 13.5), "over-the-second-wheel"),
    (at(MOUTH + SWING), "from-the-side"),
    (at(MOUTH + SWING + 8.0), "it-looms"),
    (at(GATE - 9.0), "into-the-gate"),
    (at(GATE - 1.0), "in-the-gate"),
    (at(GATE + 4.6), "in-the-lamp-house"),
    (at(GATE + 10.0), "the-claw"),
    (at(GATE + GLASSES[0] - 1.0), "through-the-lens"),
    (at(GATE + GLASSES[2] - 1.4), "the-last-glass"),
    (at(GATE + HOUSE.0 + 1.9), "on-the-beam"),
    (at(GATE + HOUSE.0 + 11.4), "ones-own-shadow"),
    (at(GATE + HOUSE.0 + 24.4), "smaller"),
    (at(FALLS - 9.0), "it-opens"),
    (at(FALLS - 2.5), "as-large-as-oneself"),
];
pub const TOUCHES: &[f32] = &[
    at(MOUTH + 5.0),
    at(MOUTH + 52.0),
    at(MOUTH + SECOND - 6.0),
    at(MOUTH + SECOND),
    at(MOUTH + SECOND + 6.0),
    at(GATE + HOUSE.0 + 9.0),
    at(GATE + HOUSE.0 + 20.0),
];

/// Where everything is along the ride as it is built, in metres, and what hangs beside it.
pub struct Way {
    /// Where the tube ends, where the gate is, where the last glass is, and the screen.
    pub mouth: f32,
    pub gate: f32,
    pub lens: f32,
    pub screen: f32,
    /// Where it goes over a wheel.
    pub crests: [f32; 2],
    /// Wheels that it does not touch: the middle, how they are turned, and where in the turn.
    pub idle: Vec<(Vec3, Quat, f32)>,
    pub loops: Vec<Loop>,
    /// The turning plates that the film lies on, one inside each of the two long bends.
    pub platters: [Vec3; 2],
}

impl Way {
    fn new(rail: &Rail) -> Self {
        let long = rail.length();
        let (mouth, screen) = (BARE.0 * long, BARE.1 * long);
        let gate = screen - LIGHT.0 - HOUSE.0;
        let crest = |from: f32, to: f32| {
            (0..=100)
                .map(|k| from + (to - from) * k as f32 / 100.0)
                .max_by(|a, b| rail.position(*a).y.total_cmp(&rail.position(*b).y))
                .unwrap_or(from)
        };
        let crests = [
            crest(mouth + 12.0, mouth + 22.0),
            crest(mouth + SECOND + 8.0, mouth + SECOND + 18.0),
        ];
        let base = rail.position(mouth);
        let up_right = |x: f32| {
            let axle = Vec3::new(x.sin(), 0.0, x.cos());
            Quat::from_mat3(&Mat3::from_cols(Vec3::Y.cross(axle), Vec3::Y, axle))
        };
        let on = rail.tangent(gate + 6.0);
        let beside = on.cross(Vec3::Y).normalize_or(Vec3::Z);
        let facing = Quat::from_mat3(&Mat3::from_cols(beside, Vec3::Y, beside.cross(Vec3::Y)));
        let front = rail.position(gate) + Vec3::Y * 0.6 + on * 2.0;
        let idle = vec![
            (base + Vec3::new(52.0, 5.5, 6.0), up_right(0.5), 0.0),
            // Before the beam, where one comes out.
            (base + Vec3::new(84.0, 4.0, 22.0), up_right(1.1), 0.3),
            (base + Vec3::new(-6.0, 8.0, 62.0), up_right(0.9), 0.1),
            // One beside the projector, facing whoever comes. On the other side one looks past it.
            (front + beside * 13.4, facing, 0.4),
        ];
        let ring = |at: Vec3, a: Vec3, b: Vec3, wide: f32, waves: f32| Loop {
            middle: base + at,
            axes: (a, b),
            wide,
            waves,
        };
        // Each hangs clear of the way.
        let loops = vec![
            ring(
                Vec3::new(62.0, -3.0, -20.0),
                Vec3::new(9.0, 0.0, 6.0),
                Vec3::Y * 15.0,
                3.2,
                1.6,
            ),
            ring(
                Vec3::new(46.0, 6.0, -10.0),
                Vec3::new(16.0, 0.0, 3.0),
                Vec3::Y * 9.0,
                3.0,
                2.2,
            ),
            ring(
                Vec3::new(-2.0, 12.0, 44.0),
                Vec3::new(8.0, 0.0, 12.0),
                Vec3::Y * 11.0,
                3.2,
                2.0,
            ),
            ring(
                Vec3::new(40.0, 9.0, 27.0),
                Vec3::new(15.0, 0.0, 3.0),
                Vec3::new(0.0, 4.0, 4.0),
                2.6,
                1.0,
            ),
        ];
        // In the middle of each, and under the lowest of it.
        let inside = |from: f32, long: f32, side: f32| {
            let s = from + 0.5 * long;
            let right = rail.tangent(s).cross(Vec3::Y).normalize_or(Vec3::Z);
            let middle = rail.position(s) + right * side * BENDS;
            let low = rail.position(from + long).y;
            Vec3::new(middle.x, low - 2.3, middle.z)
        };
        let platters = [
            inside(mouth + 27.2, bend(TURN), 1.0),
            inside(mouth + BACK, bend(TURN - ASIDE), -1.0),
        ];
        Self {
            platters,
            mouth,
            gate,
            lens: gate + GLASSES[2] + 0.4,
            screen,
            crests,
            idle,
            loops,
        }
    }
}

/// Who works the machine, and who is out for a walk on the film.
const THERE: [Outfit; 3] = [
    Outfit::new(Top::Uniform(0x2a3f6a), Bottom::Trousers(0x20222c)),
    Outfit::new(
        Top::Blouson {
            cloth: 0xf0a828,
            trim: 0xe04a7c,
        },
        Bottom::Trousers(0xe8e0d0),
    )
    .bands(0x35b8b0),
    Outfit::new(Top::Dress(0xe8543a), Bottom::Nothing).gloves(0xfaf6ea),
];

/// How fast the film runs for a moment when a hand draws it on, metres a second.
const SURGES: f32 = 3.0;

/// The pulses of light that a hand sends along the film.
#[derive(Debug, Default)]
struct Pulses {
    /// Where each is, and how long ago it was sent.
    sent: [Option<(f32, f32)>; 3],
    many: u32,
}

impl Pulses {
    /// How fast they run, in metres per second.
    const FAST: f32 = 17.0;

    fn step(&mut self, dt: f32, pulls: u32, s: f32) {
        if pulls < self.many {
            *self = Self::default();
        }
        for (at, age) in self.sent.iter_mut().flatten() {
            *at += dt * Self::FAST;
            *age += dt;
        }
        while self.many < pulls {
            self.many += 1;
            self.sent[self.many as usize % 3] = Some((s + 1.0, 0.0));
        }
    }

    fn shown(&self) -> [[f32; 4]; 3] {
        self.sent.map(|pulse| {
            pulse.map_or([0.0; 4], |(at, age)| {
                [
                    at,
                    1.8 * smooth(0.0, 0.12, age) * smooth(7.0, 3.0, age),
                    0.0,
                    0.0,
                ]
            })
        })
    }

    /// Seconds since the last was sent.
    fn since(&self) -> f32 {
        (self.sent.iter().flatten())
            .map(|(_, age)| *age)
            .fold(99.0, f32::min)
    }
}

pub fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    aboard: &Shared<Aboard>,
) -> BuildResult<Option<Animator>> {
    let way = Way::new(rail);
    let film = &Film::load(scene, ctx, Stock::Amber)?;
    let throws = (ctx.assets).texture("links/late/terminus.jpg", TexKind::Color)?;
    let throws = register(scene, &throws);
    scene.background = tint(0x070506, 1.0);
    scene.set_environment(Some(
        EnvironmentConfig::new(EnvironmentMap::sunset_sky(
            256,
            128,
            Vec3::new(0.6, 0.35, 0.3),
        ))
        .with_intensity(0.55)
        .with_background_intensity(0.0),
    ));
    let metals = Metals::new(scene, ctx)?;
    let strips = Strips::new(scene, rail, &way, film);
    let machine = Machine::new(scene, rail, &way, film, throws, &metals);
    let platters = Platters::new(scene, film, &metals, &way.platters);
    let backdrop = backdrop::add(
        scene,
        rail.position(way.mouth) + Vec3::new(46.0, 0.0, 20.0),
        film,
    );
    let beam = Beam::new(scene, rail, &way, film, throws);
    let linings = [
        add_lining(scene, rail, film, way.mouth - 0.05, -1.0, 17.0),
        add_lining(scene, rail, film, way.screen + 0.05, 1.0, 14.0),
    ];

    // One stands on the sill beside the gate, one walks along the edge of the film, one sits on it.
    let who = Holiday::new(scene, &THERE);
    let on = rail.tangent(way.gate);
    let right = on.cross(Vec3::Y).normalize_or(Vec3::Z);
    let sill = rail.position(way.gate) + Vec3::Y * (OVER - HOLE.y - 0.07) + right * (HOLE.x + 1.5)
        - on * 0.75;
    let mut keeper = Casual::on_foot(sill, yaw_towards(on, Vec3::ZERO));
    keeper.act(Act::Offer(rail.position(way.gate) + Vec3::Y * 0.5));
    let edge = |s: f32, side: f32| {
        let (_, right, up) = rail.frame(s);
        rail.position(s) + right * (side * 1.72) - up * (strips::UNDER - 0.10)
    };
    let strolls = way.mouth + 39.0;
    let ahead = rail.tangent(strolls);
    let mut walker = Casual::on_foot(edge(strolls, -1.0), yaw_towards(Vec3::ZERO, -ahead));
    walker.act(Act::ClapHigh);
    let waits = way.gate - UP_TO.0 + 6.0;
    let mut dancer = Casual::on_foot(edge(waits, -1.0), yaw_towards(on, Vec3::ZERO));
    dancer.act(Act::Dance);

    // The glow of all that film on the iron and the brass, from over one's shoulder. It throws no shadows, so
    // there is none of it where there are walls round one.
    scene.directional_light =
        DirectionalLight::new(Vec3::new(-0.55, 0.62, -0.5), 0.0).with_color_hex(0xffcf98);
    let near = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffc890, 14.0, 13.0));
    let there = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffd0a0, 40.0, 26.0));
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let mut strikes = Strikes::new(aboard.clone());
    let aboard = aboard.clone();
    let mut pulses = Pulses::default();
    let rail = rail.clone();
    let front = rail.position(way.gate) + Vec3::Y * 4.4 - on * 6.0;
    let wall = rail.position(way.mouth) + rail.tangent(way.mouth) * 6.0 + Vec3::new(0.0, 5.0, 9.0);
    let burns = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xfff0dc, 0.0, 1.0));
    let turn = Quat::from_mat3(&Mat3::from_cols(-right, right.cross(on), on));
    let arc = rail.position(way.gate) + right.cross(on) * OVER + turn * house::ARC;
    let (mut s, mut then, mut wound) = (0.0, 0.0, 0.0);
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        let dt = (time - then).clamp(0.0, 0.1);
        then = time;
        let at = (scene.transform_mut(rider)).map_or(Vec3::ZERO, |t| t.position);
        s = along(&rail, s, at);
        let pulls = aboard.borrow().pulls;
        pulses.step(dt, pulls, s);
        strikes.step(time, |_| at);
        // After three in a row all of the film there is lights up, and stays so.
        let all = (strikes.first_answered()).map_or(0.0, |age| smooth(0.2, 3.0, age));
        // A hand draws it on: it runs away under one for a moment, and all that it runs over with it.
        let surge = smooth(1.5, 0.15, pulses.since()) * smooth(0.0, 0.15, pulses.since());
        wound += dt * (RUNS + (SURGES - RUNS) * surge);
        let now = (s, time);
        // On the beam there is no film.
        aboard.borrow_mut().says = (s > way.lens).then_some(("Wave", "to the screen"));
        let mut shown = pulses.shown();
        if strikes.untouched() {
            // Before the first a faint one runs ahead every few seconds.
            let beat = (time * 0.28).fract();
            shown[0] = [
                s + 2.0 + 40.0 * beat,
                0.45 * smooth(0.0, 0.1, beat) * smooth(1.0, 0.6, beat),
                0.0,
                0.0,
            ];
        }
        strips.show(scene, (s, wound), &shown, all);
        machine.show(scene, (s, time, wound), all);
        platters.show(scene, wound, all);
        // The shadow lifts its arms with one's own; and once at the start, so that one sees whose it is.
        let greets =
            smooth(way.lens + 2.0, way.lens + 6.0, s) * smooth(way.lens + 15.0, way.lens + 11.0, s);
        let hands = smooth(2.6, 1.8, pulses.since()) * smooth(0.0, 0.35, pulses.since());
        // Whoever works the machine sees that, and waves back.
        let back = smooth(5.0, 3.5, pulses.since()) * smooth(0.5, 1.3, pulses.since());
        beam.show(scene, now, greets.max(hands), back, all);
        // One sees it once more from outside, on the way past.
        show_lining(
            scene,
            linings[0],
            time,
            smooth(way.mouth + SECOND - 6.0, way.mouth + SECOND - 9.0, s),
            1.0,
        );
        show_lining(
            scene,
            linings[1],
            time,
            // Not before the cloth in front of it opens.
            smooth(way.screen - beam::OPENS, way.screen - beam::OPENS + 1.5, s),
            1.3,
        );
        // Behind the projector there is less of it: there it is the beam that one looks at.
        backdrop::show(
            scene,
            backdrop,
            time,
            (1.0 + 0.5 * all) * smooth(way.lens + 4.0, way.lens - 3.0, s).max(0.10),
        );

        for guest in [&mut keeper, &mut walker, &mut dancer] {
            guest.watch(Some(at + Vec3::Y * 0.4));
            // The one that walks and the one that dances keep up with what is under their shoes.
            guest.step(dt, 1.7 * wound / RUNS);
        }
        who.draw(scene, |k| {
            let (guest, place) = [(keeper, way.gate), (walker, strolls), (dancer, waits)][k];
            (-3.0..70.0).contains(&(place - s)).then_some(guest)
        });

        let bare = smooth(way.mouth - 5.0, way.mouth, s) * smooth(way.screen, way.screen - 8.0, s);
        scene.directional_light.intensity = 2.4
            * smooth(way.mouth - 1.0, way.mouth + 3.0, s)
            * smooth(way.gate + 1.0, way.gate - 5.0, s);
        if let Some(light) = scene.point_lights_mut().get_mut(near) {
            let (_, _, up) = rail.level_frame(s);
            let place = rail.position((s + 4.0).min(rail.length())) + up * 2.3;
            *light = PointLight::new(place, 0xffc890, 14.0 * bare, 13.0);
        }
        if let Some(light) = scene.point_lights_mut().get_mut(there) {
            // On what one is on the way to: the wheel, the strips, the wheel, the projector.
            let (place, much) = if s < way.crests[0] + 2.0 {
                (
                    rail.position(way.crests[0]) + Vec3::new(-6.5, 0.5, -4.5),
                    60.0,
                )
            } else if s < way.mouth + BACK {
                (wall, 60.0)
            } else if s < way.crests[1] - 4.0 {
                (
                    rail.position(way.crests[1]) + Vec3::new(-6.5, 0.5, -4.5),
                    60.0,
                )
            } else {
                (front, 150.0)
            };
            *light = PointLight::new(place, 0xffd0a0, much * bare, 30.0);
        }
        if let Some(light) = scene.point_lights_mut().get_mut(burns) {
            let within = smooth(way.gate - 8.0, way.gate, s) * smooth(way.lens, way.lens - 6.0, s);
            *light = PointLight::new(arc, 0xfff0dc, (110.0 + 40.0 * all) * within, 22.0);
        }
    })))
}

#[cfg(test)]
mod tests {
    use super::wheels::RIM;
    use super::*;

    fn rail() -> Rail {
        let start = Course::start(Vec3::ZERO, 0.0).straight(16.0, 1.6);
        let points = course(start).straight(10.0, 1.0).finish();
        Rail::from_curve(&CatmullRomCurve::new(points), 0.3).banked(7.5, 0.7)
    }

    #[test]
    fn everything_is_where_the_way_goes() {
        let rail = rail();
        assert!(
            (rail.length() - WHOLE).abs() < 1.5,
            "{} {WHOLE}",
            rail.length()
        );
        let way = Way::new(&rail);
        assert!((way.gate - GATE).abs() < 1.5);
        for crest in way.crests {
            // It goes over a wheel, and is highest there.
            let top = rail.position(crest).y;
            assert!(top > rail.position(crest - 4.0).y + 0.3);
            assert!(top > rail.position(crest + 4.0).y + 0.3);
            // The film does not cut into the wheel under it.
            let axle = rail.position(crest) - Vec3::Y * (strips::UNDER + RIM);
            for k in -40..=40 {
                let on = rail.position(crest + 0.25 * k as f32) - Vec3::Y * strips::UNDER;
                assert!(on.distance(axle) > RIM - 0.12, "{k} at {crest}");
            }
        }
    }

    #[test]
    fn nothing_hangs_in_the_way() {
        let rail = rail();
        let way = Way::new(&rail);
        for (k, path) in way.loops.iter().enumerate() {
            for n in 0..360 {
                let at = path.at(n as f32 / 360.0);
                for m in 0..=((way.screen - way.mouth) as u32) {
                    let on = rail.position(way.mouth + m as f32);
                    let room = 1.5 + 0.5 * path.wide;
                    assert!(
                        at.distance(on) > room,
                        "loop {k} is {} from the way at {m}",
                        at.distance(on)
                    );
                }
            }
        }
        for (k, (at, ..)) in way.idle.iter().enumerate() {
            for m in 0..=((way.screen - way.mouth) as u32) {
                let far = at.distance(rail.position(way.mouth + m as f32));
                assert!(far > RIM + 3.5, "wheel {k} is {far} from the way at {m}");
            }
        }
    }

    #[test]
    fn a_pulse_runs_ahead_and_the_next_ride_has_none() {
        let mut pulses = Pulses::default();
        assert!(pulses.shown().iter().all(|p| p[1] == 0.0) && pulses.since() > 9.0);
        pulses.step(0.1, 1, 50.0);
        pulses.step(0.5, 1, 52.0);
        let [_, pulse, _] = pulses.shown();
        assert!(pulse[0] > 58.0 && pulse[1] > 1.0, "{pulse:?}");
        pulses.step(0.1, 0, 0.0);
        assert!(pulses.shown().iter().all(|p| p[1] == 0.0));
    }
}
