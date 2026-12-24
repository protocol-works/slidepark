//! The ride to the Cutting Room, the film vortex. Out of Terminus the roof stops, and the trough runs
//! straight and level through the middle of three hundred slides, each with a lamp behind it, that wind
//! round it to a point far ahead: every one a picture of a room one has been in, in the order one has been
//! there. A hand held out turns one over, and it has the same room on its back as it was in August 1988;
//! three in a row, and they all turn over, one after the other, down to the end: a wave of light runs away from
//! one, and behind it the lamps are bright and the dark is blue. Three times film comes down across the way, and
//! is drawn on just in time (`vortex/gates.rs`). The last slides show this slide with somebody on it; and at
//! the end, there from the start, is the one that one slides into.
//!
//! `vortex/slides.rs`: the slides; `vortex/trough.rs`: the glass one lies in.

mod gates;
mod slides;
mod trough;

use std::f32::consts::{PI, TAU};

use relic::glam::Vec4;
use relic::prelude::*;

use super::super::cord::Aboard;
use super::super::meshkit::{hash1, smooth, tint};
use super::super::rail::{Pace, Rail};
use super::super::slides::course::Course;
use super::film::{Film, Stock, add_lining, show_lining};
use super::kit::{Metals, RIDER, along};
use super::strike::{IN_A_ROW, Strikes};
use crate::assets::{TexKind, register};
use crate::shared::Shared;
use crate::zone::{Animator, BuildCtx, BuildResult, yaw_towards};
use crate::zones::deep_sky::looks::sparks::{self, Spark};
use crate::zones::deep_sky::looks::unseen;
use crate::zones::guests::summer::{Bottom, Casual, Holiday, Outfit, Top};
use crate::zones::guests::{Act, Held};
use gates::{GATES, Gates};
use slides::{Now, Slides};

/// How long the vortex is, from where the roof stops to the picture one slides into, in metres.
pub const LONG: f32 = 132.0;
/// The bend before it: its radius, how far it turns and falls; and what is left of the way behind it.
const BEND: (f32, f32, f32) = (9.0, -70.0, 1.6);
const REST: f32 = 9.0;
/// How far the straight falls.
const FALL: f32 = 1.2;
/// Metres of the ride before the vortex, and all of it.
const BEFORE: f32 = 16.08 + BEND.0 * 1.2217 + 0.12 + 1.0;
const WHOLE: f32 = BEFORE + LONG + REST + 10.05;
/// Where the trough has no roof, as fractions of the ride, and where a slide is in reach.
pub const OPEN: (f32, f32) = (BEFORE / WHOLE, (BEFORE + LONG) / WHOLE);
pub const REACH: (f32, f32) = (OPEN.0, OPEN.1 - 0.06);
/// How far the middle of the vortex is over the middle of the ride: where the eyes are.
const OVER: f32 = 0.32;

/// Seconds the vortex takes to go round once with the rider `x` metres along it: slowly, and faster where it is
/// close about one; hardly at all in the widest place; and then it winds up. It is all that one sees, so that it
/// never goes round in less than half a minute.
fn round(x: f32) -> f32 {
    const KEYS: [(f32, f32); 6] = [
        (30.0, 90.0),
        (46.0, 34.0),
        (60.0, 34.0),
        (78.0, 150.0),
        (98.0, 150.0),
        (118.0, 30.0),
    ];
    let mut seconds = KEYS[0].1;
    for pair in KEYS.windows(2) {
        let ((a, from), (b, to)) = (pair[0], pair[1]);
        if x > a {
            seconds = 1.0 / (1.0 / from + (1.0 / to - 1.0 / from) * smooth(a, b, x));
        }
    }
    seconds
}

/// The course between the straights at both ends.
pub fn course(course: Course) -> Course {
    course
        .arc(BEND.0, BEND.1, BEND.2)
        .straight(1.0 + LONG + REST, FALL)
}

/// `x` metres along the vortex as a fraction of the ride.
pub const fn at(x: f32) -> f32 {
    (BEFORE + x) / WHOLE
}

/// How fast it goes.
pub const PACE: &[Pace] = &[
    Pace {
        at: 0.0,
        speed: 4.0,
    },
    Pace {
        at: at(-6.0),
        speed: 4.6,
    },
    Pace {
        at: at(6.0),
        speed: 3.6,
    },
    Pace {
        at: at(32.0),
        speed: 4.0,
    },
    Pace {
        at: at(46.0),
        speed: 5.4,
    },
    Pace {
        at: at(64.0),
        speed: 5.4,
    },
    Pace {
        at: at(80.0),
        speed: 2.9,
    },
    Pace {
        at: at(98.0),
        speed: 2.9,
    },
    Pace {
        at: at(116.0),
        speed: 5.2,
    },
    Pace {
        at: at(LONG),
        speed: 5.4,
    },
    // Behind the picture there is only the way to the room.
    Pace {
        at: 1.0,
        speed: 6.8,
    },
];

/// Pictures for the playthrough.
pub const MARKS: &[(f32, &str)] = &[
    (at(-9.0), "pictures-on-the-wall"),
    (at(1.5), "the-vortex"),
    (at(10.5), "one-turns-over"),
    (at(19.0), "they-all-turn-over"),
    (at(22.5), "the-wave"),
    (at(28.5), "somebody-in-it"),
    (at(34.0), "through-the-frame"),
    (at(44.0), "close"),
    (at(54.0), "among-the-pools"),
    (at(63.0), "the-next-frame"),
    (at(72.0), "wide-open"),
    (at(80.0), "they-float"),
    (at(88.0), "in-the-widest-place"),
    (at(97.0), "the-third-frame"),
    (at(109.0), "somebody-on-this-slide"),
    (at(118.0), "the-bright-one"),
    (at(126.5), "nearly"),
    (at(131.2), "in-it"),
    (at(LONG + 2.0), "in-the-picture"),
];
/// Where the scripted player holds a hand out.
pub const TOUCHES: &[f32] = &[at(8.0), at(12.0), at(16.0)];

/// The straight line that everything here winds round, and the two ways across it.
#[derive(Clone, Copy, Debug)]
pub struct Axis {
    pub origin: Vec3,
    pub on: Vec3,
    pub right: Vec3,
    pub up: Vec3,
}

impl Axis {
    fn new(rail: &Rail) -> Self {
        let from = OPEN.0 * rail.length();
        let (a, b) = (rail.position(from), rail.position(from + LONG));
        let on = (b - a).normalize_or(Vec3::X);
        let right = on.cross(Vec3::Y).normalize_or(Vec3::Z);
        let up = right.cross(on);
        Self {
            origin: a + up * OVER,
            on,
            right,
            up,
        }
    }

    /// The way across it at `angle`: to the right first, and then up.
    pub fn across(&self, angle: f32) -> Vec3 {
        self.right * angle.cos() + self.up * angle.sin()
    }

    /// What is `x` metres along it, and `out` from it at `angle`.
    pub fn at(&self, x: f32, out: f32, angle: f32) -> Vec3 {
        self.origin + self.on * x + self.across(angle) * out
    }

    /// The same for a shader.
    fn wgsl(&self) -> String {
        let vector = |v: Vec3| format!("vec3<f32>({:.6}, {:.6}, {:.6})", v.x, v.y, v.z);
        format!(
            "const ORIGIN = {};\nconst ON = {};\nconst RIGHT = {};\nconst UP = {};\nconst LONG = {LONG:.1};\n",
            vector(self.origin),
            vector(self.on),
            vector(self.right),
            vector(self.up)
        )
    }
}

/// Who stands in what was cut out of the film, and who has come loose in the widest place.
const THERE: [Outfit; 6] = [
    Outfit::new(
        Top::Blouson {
            cloth: 0xe04a7c,
            trim: 0x35b8b0,
        },
        Bottom::Trousers(0xd8d4c8),
    )
    .bands(0xf2c230),
    Outfit::new(Top::Dress(0xf4b84a), Bottom::Nothing).gloves(0xfaf6ea),
    Outfit::new(Top::Uniform(0xb4242c), Bottom::Trousers(0x20222c)),
    Outfit::new(
        Top::Shirt {
            cloth: 0xf2ece0,
            trim: Some(0x2f7fb8),
        },
        Bottom::Shorts(0x2f7fb8),
    )
    .socks()
    .ring(0xf0a828),
    Outfit::new(Top::Print(0xf08a5a), Bottom::Shorts(0x3a8f80))
        .gloves(0xfaf6ea)
        .holds(Held::Ball, 0xf0e2c0),
    Outfit::new(Top::Dress(0x5ac0b4), Bottom::Nothing).bands(0xe04a7c),
];
/// How many of them stand; the others float.
const STAND: usize = 3;
/// Where who floats is: how far along, how far out, at what angle, and seconds for turning over once.
const FLOATS: [(f32, f32, f32, f32); 3] = [
    (84.0, 2.7, 0.62, 13.0),
    (90.0, 3.1, 2.55, -17.0),
    (97.0, 2.9, 1.25, 15.0),
];

/// What a hand has turned over, the last six of it.
#[derive(Debug, Default)]
struct Touched {
    places: [(Vec3, f32); 6],
    many: u32,
}

impl Touched {
    /// How far a touch spreads, and in how many seconds.
    const SPREADS: (f32, f32) = (4.6, 1.5);

    /// `pulls` is how often a hand was held out on this ride.
    fn step(&mut self, dt: f32, pulls: u32, reached: impl Fn(u32) -> Vec3) {
        if pulls < self.many {
            *self = Self::default();
        }
        for (_, age) in &mut self.places {
            *age += dt;
        }
        while self.many < pulls {
            self.many += 1;
            let slot = self.many as usize % self.places.len();
            self.places[slot] = (reached(self.many), 0.0);
        }
    }

    fn spread(&self) -> [[f32; 4]; 6] {
        std::array::from_fn(|k| {
            let (at, age) = self.places[k];
            let there = self.many as usize >= self.places.len()
                || (1..=self.many as usize).contains(&k)
                || (k == 0 && self.many as usize == self.places.len());
            let much = if there {
                0.6 + Self::SPREADS.0 * smooth(0.0, Self::SPREADS.1, age)
            } else {
                0.0
            };
            at.extend(much).to_array()
        })
    }
}

/// The wave of light that turns everything over: where it began, metres along the vortex, and how long ago.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wave {
    from: f32,
    age: f32,
}

impl Wave {
    /// How fast it runs, metres a second: more than twice as fast as whoever rides, and slowly enough to
    /// look after it.
    pub const FAST: f32 = 9.0;
    /// Where it begins by itself: when the third frame has come to stand.
    pub const AT_LAST: f32 = GATES[2] - 11.0;

    /// The wave after `dt` more seconds, with the rider at `x`; `called` is whether three in a row were turned
    /// over.
    fn step(wave: Option<Self>, dt: f32, x: f32, called: bool) -> Option<Self> {
        match wave {
            // Another ride.
            Some(_) if x < -4.0 => None,
            Some(wave) => Some(Self {
                age: wave.age + dt,
                ..wave
            }),
            None if (0.0..LONG).contains(&x) && (called || x > Self::AT_LAST) => {
                Some(Self { from: x, age: 0.0 })
            }
            None => None,
        }
    }

    /// From where to where it has been.
    fn over(wave: Option<Self>) -> (f32, f32) {
        wave.map_or((-60.0, -40.0), |Self { from, age }| {
            let far = Self::FAST * age;
            (from - 3.0 - far, from + 4.0 + far)
        })
    }
}

pub fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    aboard: &Shared<Aboard>,
) -> BuildResult<Option<Animator>> {
    let length = rail.length();
    let from = OPEN.0 * length;
    let axis = Axis::new(rail);
    let film = &Film::load(scene, ctx, Stock::Cool)?;
    let room = (ctx.assets).texture("links/late/room.jpg", TexKind::Color)?;
    let room = register(scene, &room);
    let metals = Metals::new(scene, ctx)?;
    let slides = Slides::new(scene, axis, film);
    let gates = Gates::new(scene, axis, film, room, metals.gilt);
    // The roof stops where a section of the tube does, and film and glass begin there.
    let open = super::roofless(rail, OPEN);
    let trough = trough::add(scene, &axis, rail, film, open);
    // Their light in the tubes at both ends.
    let linings = [
        add_lining(scene, rail, film, open.0 - 0.05, -1.0, 15.0),
        add_lining(scene, rail, film, open.1 + 0.05, 1.0, length - open.1 - 1.0),
    ];

    // Dust in the light.
    let dust: Vec<Spark> = (0..420)
        .map(|k| {
            let x = LONG * hash1(k, 31);
            let far = 1.5 + (slides::out(x) - 1.2) * hash1(k, 32).sqrt();
            Spark {
                at: axis.at(x, far, TAU * hash1(k, 33)),
                size: 0.018 + 0.03 * hash1(k, 34).powi(3),
                warm: 0.45,
            }
        })
        .collect();
    let dust = Geometry::custom(sparks::mesh(&dust));
    scene.add(unseen(dust, sparks::lit(0.35, 0.5, 0.0), "dust"));

    let who = Holiday::new(scene, &THERE);
    let back = yaw_towards(axis.on, Vec3::ZERO);
    let mut cast: [Casual; THERE.len()] = std::array::from_fn(|k| {
        let mut guest = Casual::on_foot(axis.at(GATES[0], 0.0, 0.0), back);
        guest.act(match k {
            0 => Act::ClapHigh,
            1 => Act::Dance,
            2 => Act::Offer(axis.at(GATES[2] - 6.0, 0.4, PI)),
            3 => Act::Dance,
            4 => Act::Hang,
            _ => Act::Dance,
        });
        guest
    });

    let near = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffc890, 5.0, 9.0));
    let there = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffd8a8, 9.0, 9.0));
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let mut strikes = Strikes::new(aboard.clone());
    let aboard = aboard.clone();
    let mut touched = Touched::default();
    let mut wave = None;
    let rail = rail.clone();
    let (mut s, mut then, mut spin) = (0.0, 0.0, 0.0);
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        let dt = (time - then).clamp(0.0, 0.1);
        then = time;
        let at = (scene.transform_mut(rider)).map_or(Vec3::ZERO, |t| t.position);
        s = along(&rail, s, at);
        let x = s - from;
        spin += TAU * dt / round(x);

        // What a hand turns over; three in a row, and all of them turn over ahead, one after the other.
        let reached = |pull: u32| slides.reached(x, spin, pull);
        touched.step(dt, aboard.borrow().pulls, reached);
        strikes.step(time, reached);
        // Three more later on do not turn them back.
        let called = strikes.first_answered().is_some();
        wave = Wave::step(wave, dt, x, called);
        let over = Wave::over(wave);
        // Where it has been, there is nothing left for a hand to turn over.
        aboard.borrow_mut().done = over.1 > x + slides::FURTHEST;
        let kept = wave.map_or(0.0, |wave| smooth(0.4, 5.0, wave.age));
        // It is never quite dark behind all that: nearly black at first, and then the blue of dusk.
        let (dark, blue) = (tint(0x05070f, 1.0), tint(0x131735, 1.0));
        scene.background = std::array::from_fn(|k| dark[k] + (blue[k] - dark[k]) * kept);
        // Before the first, three of them show themselves one after the other.
        let answer = std::array::from_fn(|k| {
            let shows = strikes.beckon(time, k as u32) * smooth(-2.0, 2.0, x);
            if called || k as u32 >= IN_A_ROW {
                return Vec4::ZERO;
            }
            slides
                .reached(x + 3.0 * k as f32, spin, k as u32)
                .extend(0.9 * shows)
        });
        let bright = 1.16;
        slides.show(
            scene,
            &Now {
                spin,
                x,
                bright,
                over,
                touched: &touched.spread(),
                glows: &strikes.glows(answer),
                close: (0.16, 0.30),
            },
        );
        gates.show(scene, x, bright, time, |at| {
            smooth(over.1, over.1 - 7.0, at) * smooth(over.0, over.0 + 3.0, at)
        });
        trough::show(scene, &trough, over);
        // What is behind the last picture is not seen before one is nearly in it.
        show_lining(scene, linings[0], time, smooth(3.0, 0.0, x), bright);
        show_lining(
            scene,
            linings[1],
            time,
            smooth(LONG - 12.0, LONG - 9.0, x),
            bright,
        );

        // Whoever stands in the film comes down with it.
        let next = Gates::next(x);
        for (k, guest) in cast.iter_mut().enumerate() {
            if k < STAND {
                guest.slide(gates.stand(k, x));
                guest.watch(Some(at + Vec3::Y * 0.4));
            } else {
                let (x, out, angle, turns) = FLOATS[k - STAND];
                let drift = 0.25 * (time * 0.5 + k as f32 * 2.1).sin();
                let turned = Quat::from_axis_angle(axis.right, TAU * time / turns + k as f32)
                    * Quat::from_axis_angle(axis.up, 0.7 * k as f32 + time * 0.21);
                guest.carried(Some((
                    axis.at(x + drift, out, angle + 0.10 * drift),
                    turned,
                )));
            }
            guest.step(dt, time * 1.6);
        }
        who.draw(scene, |k| {
            let seen = if k < STAND {
                k == next && (-1.0..45.0).contains(&(GATES[k] - x))
            } else {
                (-3.0..52.0).contains(&(FLOATS[k - STAND].0 - x))
            };
            seen.then(|| cast[k])
        });

        if let Some(light) = scene.point_lights_mut().get_mut(near) {
            let much = 5.0 * smooth(-12.0, 0.0, x) * smooth(LONG + 9.0, LONG, x);
            let place = axis.at(x + 2.6, 1.5, 0.5 * PI);
            *light = PointLight::new(place, 0xcfd2f0, much * (0.7 + 0.8 * kept), 9.0);
        }
        if let Some(light) = scene.point_lights_mut().get_mut(there) {
            // With whoever is next: in the film, or in the air.
            let floats = (76.0..99.0).contains(&x);
            let place = if floats {
                // Under the one that is next, out from the middle, and as far off as they are large.
                let (there, out, angle, _) = (FLOATS.into_iter())
                    .find(|float| float.0 > x - 1.0)
                    .unwrap_or(FLOATS[2]);
                axis.at(there - 1.6, out * 0.45, angle)
            } else {
                gates.stand(next, x) + axis.up * 1.9 - axis.on * 1.7 - axis.right * 0.2
            };
            *light = PointLight::new(place, 0xffd8a8, if floats { 13.0 } else { 6.0 }, 9.0);
        }
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::rail::Rail;

    fn rail() -> Rail {
        let start = Course::start(Vec3::ZERO, 0.0).straight(16.0, 1.6);
        let points = course(start).straight(10.0, 1.0).finish();
        Rail::from_curve(&CatmullRomCurve::new(points), 0.3)
    }

    #[test]
    fn the_way_runs_through_the_middle_of_it() {
        let rail = rail();
        let axis = Axis::new(&rail);
        assert!((rail.length() - WHOLE).abs() < 1.2, "{}", rail.length());
        for k in 0..=66 {
            let x = 2.0 * k as f32;
            let on = rail.position(OPEN.0 * rail.length() + x);
            let off = on.distance(axis.at(x, 0.0, 0.0) - axis.up * OVER);
            assert!(off < 0.25, "{off} at {x}");
        }
    }

    #[test]
    fn the_wave_runs_on_to_the_end_and_comes_by_itself_if_nobody_calls_it() {
        let ride = |called_at: f32| {
            let (mut wave, mut x, mut seconds, mut last) = (None, -6.0f32, 0.0, -100.0);
            while x < LONG {
                x += 4.2 / 60.0;
                wave = Wave::step(wave, 1.0 / 60.0, x, x > called_at);
                let (from, to) = Wave::over(wave);
                assert!(
                    wave.is_none() || (to >= last && from <= x),
                    "it never goes back"
                );
                last = if wave.is_some() { to } else { last };
                // How long one sees it run ahead.
                if wave.is_some() && to < LONG {
                    assert!(to > x + 3.0, "nobody catches up with it");
                    seconds += 1.0 / 60.0;
                }
            }
            assert!(last > LONG + 8.0, "it comes to the end: {last}");
            // And the next ride begins as this one did.
            assert_eq!(Wave::step(wave, 0.1, -10.0, false), None);
            seconds
        };
        assert!(ride(16.0) > 4.0);
        assert!(ride(1e9) > 3.5);
    }

    #[test]
    fn what_a_hand_turns_over_spreads_and_stays_until_the_next_ride() {
        let mut touched = Touched::default();
        assert!(touched.spread().iter().all(|place| place[3] == 0.0));
        for pull in 1..=8 {
            touched.step(0.1, pull, |k| Vec3::X * k as f32);
            let there = touched.spread().iter().filter(|p| p[3] > 0.0).count();
            assert_eq!(there, (pull as usize).min(6));
        }
        touched.step(3.0, 8, |_| Vec3::ZERO);
        assert!(touched.spread().iter().all(|place| place[3] > 5.0));
        touched.step(0.1, 0, |_| Vec3::ZERO);
        assert!(touched.spread().iter().all(|place| place[3] == 0.0));
    }
}
