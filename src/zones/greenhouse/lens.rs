//! How the third lap begins: after the goodbye something drops into the pool that belongs to a
//! projector, and does not stay down. It fits the goggles, and in the grey summer they show then
//! there is one thing with a colour, and one guest who knows what to do about it.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::WATER_Y;
use crate::hud_state::Chapter;
use crate::interact::film::{Acts, Drive, Facts, FilmSet, Leak, Machine, Thing, Year, run_by};
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{Effect, EffectKind, Gameplay, Item, Nature, Pose3, Trigger};
use crate::interact::things::Stuff;
use crate::script::Step;
use crate::shared::Shared;
use crate::zones::guests::{Act, Bearing, Dress, Figure, Hat, Manner};

/// Where it falls from, a little under the ridge, and where it comes to hang.
const TOP: Vec3 = Vec3::new(0.7, 9.2, -2.3);
const HANGS: Vec3 = Vec3::new(0.7, 1.12, -2.3);
/// Seconds after the last card, and seconds it is gone under the water.
const PAUSE: f32 = 3.4;
const UNDER: f32 = 1.5;
/// Seconds it takes to come up again.
const RISE: f32 = 2.6;
/// How high over the water it is let go of on its way down, so that it splashes like anything else,
/// and how long it may take from there: something may float where it lands.
const LET_GO: f32 = 0.5;
const LANDS: f32 = 1.2;
/// How fast it finds back to its place, per second, and how far off it may be pushed.
const FINDS: f32 = 1.3;
const ASTRAY: f32 = 0.8;
/// Where the guest waits, up to the ankles in the flood.
const GUEST: Vec3 = Vec3::new(-2.15, 0.0, -5.7);
/// Seconds in the grey picture until the guest greets, and until they point.
const GREETS: f32 = 2.2;
const POINTS: f32 = 26.0;
/// Metres per second squared.
const GRAVITY: f32 = 9.81;
/// How far the slide's colour reaches.
const COLOUR: f32 = 2.5;

/// How far it has come with the lens.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Way {
    /// Nothing has happened, for so many seconds since the goodbye.
    #[default]
    Awaited,
    /// The goodbye has been said, so many seconds ago.
    Coming(f32),
    /// It is in the air, for so many seconds.
    Falling(f32),
    /// It has been let go of, so many seconds ago.
    Landing(f32),
    /// It is in the pool, for so many seconds.
    Under(f32),
    /// It is on its way up from where it was, for so many seconds.
    Rising(f32, Vec3),
    /// It hangs over the water, where anybody can take it.
    Hanging,
    /// The goggles have it.
    Fitted,
}

/// The room's part in it.
#[derive(Clone, Debug)]
pub struct Lens {
    way: Way,
    /// Which item it is, and the mouth of the slide.
    index: usize,
    mouth: Vec3,
    /// Seconds the grey picture has been on.
    seen: f32,
    guest: Manner,
    time: f32,
    year: Year,
}

impl Lens {
    fn new(index: usize, mouth: Vec3) -> Self {
        Self {
            way: Way::default(),
            index,
            mouth,
            seen: 0.0,
            guest: Manner::new(GUEST, PI * 0.8, Bearing::Standing),
            time: 0.0,
            year: Year::default(),
        }
    }

    /// What the guest does while they are to be seen.
    fn receive(&mut self, dt: f32, facts: &Facts<'_>) {
        let before = self.seen;
        self.seen += dt;
        let crossed = |at: f32| before < at && self.seen >= at;
        // First whoever has come, then what they came for.
        let greets = self.seen < GREETS + 2.6;
        let at = if greets { facts.eye } else { self.mouth };
        self.guest.watch(Some(at));
        if crossed(GREETS) {
            self.guest.tip();
        }
        if self.seen > POINTS {
            self.guest.act(Act::Point(self.mouth));
        }
        self.guest.step(dt);
    }
}

impl Machine for Lens {
    fn reset(&mut self) {
        *self = Self::new(self.index, self.mouth);
    }

    fn restore(&mut self, _done: u8, _reels: u8) {}

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.time += dt;
        self.year = facts.year;
        let at = (facts.items.get(self.index)).map_or(TOP, |item| item.pose.position);
        let mut drive = |by: Drive| acts.drives.push((self.index, by));
        let mut splash = false;
        self.way = match (self.way, facts.chapter) {
            (Way::Fitted, Chapter::Summer) => Way::Fitted,
            (_, Chapter::Summer) => {
                drive(Drive::Away);
                Way::Fitted
            }
            (Way::Awaited, Chapter::Farewell) => Way::Coming(0.0),
            (way @ (Way::Awaited | Way::Coming(_)), Chapter::Park | Chapter::Home) => way,
            (Way::Coming(t), _) if t < PAUSE => Way::Coming(t + dt),
            (Way::Coming(_), _) => Way::Falling(0.0),
            (Way::Falling(t), _) => {
                let drop = 0.5 * GRAVITY * t * t;
                let to = Pose3::new(
                    TOP - Vec3::Y * drop,
                    Quat::from_rotation_x(0.6 + t * 2.0) * Quat::from_rotation_z(t),
                );
                if to.position.y > WATER_Y + LET_GO {
                    drive(Drive::To(to));
                    Way::Falling(t + dt)
                } else {
                    drive(Drive::Free(Vec3::NEG_Y * (GRAVITY * t)));
                    Way::Landing(0.0)
                }
            }
            (Way::Landing(t), _) if at.y > WATER_Y && t < LANDS => Way::Landing(t + dt),
            (Way::Landing(_), _) => {
                splash = true;
                Way::Under(0.0)
            }
            (Way::Under(t), _) if t < UNDER => Way::Under(t + dt),
            (Way::Under(_), _) => Way::Rising(0.0, at),
            (Way::Rising(t, from), _) if t < RISE => {
                let k = t / RISE;
                let ease = k * k * (3.0 - 2.0 * k);
                let turn = Quat::from_rotation_y(k * 2.4) * Quat::from_rotation_x(1.1);
                drive(Drive::To(Pose3::new(from.lerp(HANGS, ease), turn)));
                Way::Rising(t + dt, from)
            }
            (Way::Hanging, _) if at.distance(HANGS) > ASTRAY => Way::Rising(0.0, at),
            (Way::Rising(..) | Way::Hanging, _) => {
                // It has forgotten what it weighs.
                let sway = Vec3::new(
                    (self.time * 0.7).sin() * 0.05,
                    (self.time * 1.1).sin() * 0.045,
                    (self.time * 0.5).cos() * 0.04,
                );
                let to = (HANGS + sway - at) * FINDS;
                drive(Drive::Free(to + Vec3::Y * GRAVITY * dt));
                Way::Hanging
            }
            (way, _) => way,
        };
        if splash {
            acts.cue("lens", at, 1.0);
        }
        if matches!(self.way, Way::Under(_) | Way::Rising(..) | Way::Hanging) {
            acts.objective = Some("Something has fallen into the pool.");
        } else {
            acts.objective = None;
        }
        if facts.year == Year::Film {
            // The one thing that is not from here.
            acts.leaks.push(Leak::new(self.mouth, COLOUR));
            acts.leaks
                .push(Leak::new(self.mouth + Vec3::new(0.0, 0.2, -1.8), COLOUR));
            self.receive(dt, facts);
        }
    }
}

/// What of it is drawn anew every frame.
pub struct Scenery {
    guest: Figure,
    glass: NodeId,
    lens: Shared<Lens>,
    /// The colour of the evening sun.
    sun: [f32; 3],
    /// The bore of the slide, as it is and as the only thing in colour. It changes in place: what an
    /// effect shows and hides stays whole where the rides are joined to the room, and would stand
    /// in the tube.
    bore: Vec<(NodeId, [StandardMaterial; 2])>,
}

impl Scenery {
    /// Poses the guest, and lets the glass catch the light.
    pub fn draw(&self, scene: &mut Scene) {
        let lens = self.lens.borrow();
        self.guest.pose(scene, &lens.guest.posture());
        if let Some(glass) = scene.material_mut(self.glass) {
            let beat = (lens.time * 1.9).sin().max(0.0).powi(6);
            glass.emissive = 0.35 + 3.4 * beat;
        }
        let film = lens.year == Year::Film;
        for (node, looks) in &self.bore {
            if let Some(own) = scene.material_mut(*node) {
                let look = looks[usize::from(film)];
                own.color = look.color;
                own.albedo_map = look.albedo_map;
                own.roughness = look.roughness;
                own.emissive = look.emissive;
            }
        }
        // Before the lens is in the goggles the light is the sea's (`home/passing.rs`).
        if lens.way == Way::Fitted {
            scene.directional_light.color = match lens.year {
                // As bright as it is, and no colour: the beams in the haze keep what they are given.
                Year::Film => [grey(self.sun); 3],
                Year::Today => self.sun,
            };
        }
    }
}

/// Puts it into the room, whose slide has its mouth at `mouth`.
pub fn add(scene: &mut Scene, stuff: &Stuff, gameplay: &mut Gameplay, mouth: Vec3) -> Scenery {
    let index = gameplay.items.len();
    let (item, glass) = model(scene, stuff);
    gameplay.items.push(item);
    let start = Lens::new(index, mouth);
    let guest = Figure::new(
        scene,
        stuff,
        Dress {
            hat: Hat::Bowler,
            coat: 0x3a4450,
            felt: 0x1b1a1d,
        },
        &start.guest,
    );
    let shown = |node| Effect::new(Trigger::Film, 0.0, EffectKind::Show(node));
    gameplay.effects.extend(guest.nodes().map(shown));
    let lens = Shared::new(start);
    let mut things = vec![Thing::today(1.5); index];
    things.push(Thing::today(1.2).waiting());
    gameplay.film = Some(FilmSet {
        things,
        lens: Some(index),
        machine: Some(run_by(&lens)),
        ..FilmSet::default()
    });
    let sun = scene.directional_light.color;
    // It is lit by the pink sky it runs out into. In a clean shell the daylight that soaks through
    // is teal as well, and there is less of it the deeper one looks.
    let bore = (scene.meshes().iter())
        .filter(|m| (scene.graph().node(m.node)).is_some_and(|node| node.name == "teal-bore"))
        .map(|m| {
            let own = m.material;
            let new = kit::scrubbed(kit::repainted(own, 0x2fb5a8, 0.3), own.color[1]);
            (m.node, [own, new.with_emissive(0.55)])
        })
        .collect();
    Scenery {
        guest,
        glass,
        lens,
        sun,
        bore,
    }
}

/// How bright a colour is to the eye, and to a film.
fn grey([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// A projector's lens: a stepped brass barrel with its glass, and a strand of wet film round it.
fn model(scene: &mut Scene, stuff: &Stuff) -> (Item, NodeId) {
    let home = Pose3::new(TOP, Quat::from_rotation_x(0.6));
    let mut barrel = Parts::new();
    let half = 0.085;
    let turn = |parts: &mut Parts, profile: &[(f32, f32)]| {
        parts.turned(profile, 40, Vec3::NEG_Y * half, Quat::IDENTITY);
    };
    turn(
        &mut barrel,
        &[
            (0.036, 0.004),
            (0.040, 0.0),
            (0.047, 0.0),
            (0.049, 0.003),
            (0.049, 0.030),
            (0.045, 0.033),
            (0.045, 0.070),
            (0.056, 0.074),
            (0.056, 0.106),
            (0.052, 0.110),
            (0.052, 0.128),
            (0.064, 0.134),
            (0.066, 0.140),
            (0.066, 0.164),
            (0.063, 0.170),
            (0.056, 0.170),
            (0.053, 0.150),
            (0.036, 0.142),
        ],
    );
    // The knurled ring one turns to focus.
    for k in 0..36_u8 {
        let a = f32::from(k) / 36.0 * TAU;
        barrel.cuboid(
            Vec3::new(0.003, 0.028, 0.004),
            Vec3::new(a.cos() * 0.0565, 0.09 - half, a.sin() * 0.0565),
            Quat::from_rotation_y(-a),
        );
    }
    let mut glass = Parts::new();
    glass.egg(
        Vec3::new(0.054, 0.013, 0.054),
        Vec3::Y * (0.150 - half),
        Quat::IDENTITY,
    );
    glass.egg(
        Vec3::new(0.037, 0.009, 0.037),
        Vec3::Y * (0.006 - half),
        Quat::IDENTITY,
    );
    let mut film = Parts::new();
    film.sheet(2, 44, |u, v| {
        // Twice round the barrel, and then it hangs away.
        let a = v * TAU * 2.4;
        let loose = ((v - 0.62) / 0.38).max(0.0);
        let r = 0.0475 + 0.004 * v + 0.13 * loose * loose;
        let y = -0.032 + 0.035 * (u - 0.5) - 0.17 * loose.powf(1.6) + 0.01 * (v * 9.0).sin();
        (Vec3::new(a.cos() * r, y, a.sin() * r), [u, v * 12.0])
    });
    let brass = stuff.metal(0xc79a4b, 0.24);
    let clear = StandardMaterial::from_hex(0xc9d6d2)
        .with_roughness(0.04)
        .with_clearcoat(1.0, 0.03)
        .with_emissive(0.35);
    let strip = StandardMaterial::from_hex(0x2a211c)
        .with_roughness(0.25)
        .with_double_sided(true)
        .with_rim(0.0);
    let glass = glass.spawn(scene, clear, "lens-glass", home);
    let parts = vec![
        barrel.spawn(scene, brass, "lens-barrel", home),
        glass,
        film.spawn(scene, strip, "lens-film", home),
    ];
    let item = Item {
        name: "lens",
        parts,
        half: Vec3::new(0.066, half, 0.066),
        home,
        mass: 0.9,
        hold: Quat::from_rotation_x(-0.9),
        nature: Nature::PLAIN,
    };
    (item, glass)
}

/// From the goodbye to the grey picture and the slide in it.
pub fn found() -> Vec<Step> {
    vec![
        Step::LookAt(HANGS - Vec3::Y * 0.1),
        Step::Wait(PAUSE - 2.6),
        Step::Film {
            name: "lens-falls",
            frames: 20,
            every: 0.36,
        },
        Step::Wait(8.2),
        Step::WalkTo(Vec3::new(1.35, 0.0, -0.9)),
        Step::LookAt(HANGS),
        Step::Shot("lens"),
        Step::Interact,
        Step::Wait(1.6),
        Step::LookAt(GUEST + Vec3::Y * 1.5),
        Step::Wait(1.0),
        Step::Shot("guest"),
        Step::LookAt(Vec3::new(0.0, 2.0, -13.0)),
        Step::Wait(2.4),
        Step::Shot("season-1936"),
    ]
}

/// And from there into the slide, whose way out is at `exit`: the third lap begins.
pub fn away(exit: Vec3) -> Vec<Step> {
    let mut steps = vec![
        Step::WalkTo(Vec3::new(1.6, 0.0, -3.0)),
        Step::WalkTo(Vec3::new(0.4, 0.0, -2.9)),
        Step::WalkTo(Vec3::new(0.2, 0.0, -4.4)),
        Step::WalkTo(Vec3::new(1.75, 0.0, -7.7)),
    ];
    steps.extend(
        super::shell::stepping_stones()
            .iter()
            .map(|at| Step::WalkTo(*at)),
    );
    steps.extend([Step::WalkTo(Vec3::new(0.0, 0.0, -12.1)), Step::WalkTo(exit)]);
    steps
}
