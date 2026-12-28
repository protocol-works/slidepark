//! How the third lap begins: after the goodbye a glint runs up the vault, and where it stops
//! something lets go that belongs to a projector. It falls into the pool, with a splash that sets
//! everything on the water rocking, and does not stay down: it comes up in the middle of a swim ring.
//! Whoever takes it has the ring in their hands when the goggles show the grey summer for the first
//! time, and the ring is still red. That is the rule of the whole third lap: what one holds comes
//! along, and brings its colour. One guest knows what to do about the rest.

mod fall;
mod lido;

use std::f32::consts::TAU;

use relic::prelude::*;

use super::WATER_Y;
use crate::hud_state::Chapter;
use crate::interact::film::{
    Acts, Drive, Facts, FilmSet, Leak, Machine, Story, Thing, Year, go_on, run_by,
};
use crate::interact::kit::{self, Parts};
use crate::interact::runtime::ItemState;
use crate::interact::spec::{Effect, EffectKind, Gameplay, Pose3, Trigger};
use crate::interact::things::{self, Stuff};
use crate::script::Step;
use crate::shared::Shared;
use crate::zones::guests::{Act, Dress, Figure, Hat, Manner};

/// Where it falls from, a little under the ridge, and where it comes to hang.
const TOP: Vec3 = Vec3::new(0.7, 9.2, -2.3);
const HANGS: Vec3 = Vec3::new(0.7, 1.12, -2.3);
/// Seconds after the last card, and seconds it is gone under the water.
const PAUSE: f32 = 3.4;
const UNDER: f32 = 1.5;
/// Seconds it takes to come up again.
const RISE: f32 = 2.6;
/// Where the glint starts on the glass, and seconds it takes from there to the top.
const GLINT: Vec3 = Vec3::new(-4.35, 6.2, -9.5);
const RUNS: f32 = 2.1;
/// Seconds it waits for somebody to look before it runs up the glass, and seconds it waits at the
/// top before the thing falls anyway.
const WAITS: (f32, f32) = (14.0, 9.0);
/// How straight somebody has to look at something to see it.
const SEES: (f32, f32) = (0.74, 0.7);
/// Seconds the fall takes, and those until it is as fast as it gets.
const FALLS: f32 = 2.7;
const GAINS: f32 = 0.55;
/// How deep it goes.
const DEEP: f32 = 0.5;
/// How fast the wave of the splash goes, how far it is felt, and how hard.
const WAVE: f32 = 1.9;
const FELT: f32 = 3.4;
const SHOVES: f32 = 1.15;
/// How fast it finds back to its place, per second, and how far off it may be pushed.
const FINDS: f32 = 1.3;
const ASTRAY: f32 = 0.8;
/// Where the guest sits, up to the ankles in the flood.
const GUEST: Vec3 = Vec3::new(-1.75, 0.0, -5.6);
/// Seconds in the grey picture until the guest greets, and until they point.
const GREETS: f32 = 2.2;
const POINTS: f32 = 26.0;
/// Metres per second squared.
const GRAVITY: f32 = 9.81;
/// How much of the evening sun there is in the film.
const FILMED: f32 = 0.62;
/// How far the slide's colour reaches, and that of the ring in one's hands.
const COLOUR: f32 = 2.5;
const RING: f32 = 2.4;
/// Seconds in the grey picture until it is said out loud what has come along.
const SAID: f32 = 3.2;
/// How the ring hangs over the water: turned to whoever comes, with the lens in its middle.
const LEANS: f32 = 1.1;

/// How far it has come with the lens.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Way {
    /// Nothing has happened, for so many seconds since the goodbye.
    #[default]
    Awaited,
    /// The goodbye has been said, so many seconds ago.
    Coming(f32),
    /// A glint runs up the vault, for so many seconds.
    Glinting(f32),
    /// It has got to the top and blinks there, for so many seconds.
    Blinking(f32),
    /// It is in the air, for so many seconds.
    Falling(f32),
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
    /// Seconds since it hit the water, and the things afloat that have felt that, as a bit mask.
    splash: Option<f32>,
    felt: u32,
    /// Which items are afloat in the pool.
    afloat: Vec<usize>,
    /// The eye of whoever is here.
    eye: Vec3,
    /// Which item the ring is that it comes up in, where the lens is while it can be seen, and the
    /// mouth of the slide.
    index: usize,
    pose: Option<Pose3>,
    mouth: Vec3,
    /// Seconds the grey picture has been on.
    seen: f32,
    guest: Manner,
    time: f32,
    year: Year,
}

impl Lens {
    fn new(index: usize, mouth: Vec3, afloat: Vec<usize>) -> Self {
        Self {
            way: Way::default(),
            splash: None,
            felt: 0,
            afloat,
            eye: Vec3::ZERO,
            index,
            pose: None,
            mouth,
            seen: 0.0,
            guest: lido::guest(),
            time: 0.0,
            year: Year::default(),
        }
    }

    /// Whatever is afloat is thrown up and away when the wave gets to it.
    fn rock(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let Some(t) = self.splash else {
            return;
        };
        self.splash = Some(t + dt);
        let middle = HANGS.with_y(WATER_Y);
        for (nth, index) in self.afloat.iter().enumerate() {
            let bit = 1_u32.checked_shl(nth as u32).unwrap_or(0);
            let Some(item) = facts.items.get(*index).filter(|item| item.lies()) else {
                continue;
            };
            let way = (item.pose.position - middle).with_y(0.0);
            let far = way.length();
            let afloat = (item.pose.position.y - WATER_Y).abs() < 0.3;
            if self.felt & bit != 0 || far > FELT || t < far / WAVE {
                continue;
            }
            self.felt |= bit;
            if afloat {
                let force = SHOVES * (1.0 - 0.6 * far / FELT);
                let shove = way.normalize_or(Vec3::X) * force + Vec3::Y * (force * 1.1);
                acts.drives.push((*index, Drive::Free(shove)));
            }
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
        *self = Self::new(self.index, self.mouth, std::mem::take(&mut self.afloat));
    }

    fn restore(&mut self, _done: u8, _story: Story) {}

    fn resume(&mut self, was: &dyn Machine) -> bool {
        go_on(self, was)
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.time += dt;
        self.year = facts.year;
        let ring = facts.items.get(self.index);
        let held = ring.is_some_and(ItemState::is_held);
        let lies = ring.map_or(Pose3::new(HANGS, Quat::IDENTITY), |item| item.pose);
        let at = lies.position;
        self.eye = facts.eye;
        self.rock(dt, facts, acts);
        let sees = |at: Vec3, how: f32| {
            facts.feet.is_some() && facts.look.dot((at - facts.eye).normalize_or(Vec3::Y)) > how
        };
        self.way = match (self.way, facts.chapter) {
            (Way::Fitted, Chapter::Summer | Chapter::Late) => Way::Fitted,
            (_, Chapter::Summer | Chapter::Late) => {
                // The lens is in the goggles, and the ring stays in the hand.
                if !held {
                    acts.drives.push((self.index, Drive::Away));
                }
                Way::Fitted
            }
            (Way::Awaited, Chapter::Farewell) => Way::Coming(0.0),
            (way @ (Way::Awaited | Way::Coming(_)), Chapter::Park | Chapter::Home) => way,
            (Way::Coming(t), _) if t < PAUSE => Way::Coming(t + dt),
            (Way::Coming(t), _) if sees(GLINT, SEES.0) || t > PAUSE + WAITS.0 => {
                acts.cue("lens-glint", GLINT, 0.7);
                Way::Glinting(0.0)
            }
            (Way::Coming(t), _) => Way::Coming(t + dt),
            (Way::Glinting(t), _) if t < RUNS => Way::Glinting(t + dt),
            (Way::Glinting(_), _) => Way::Blinking(0.0),
            // It has to be seen, but nobody waits for ever.
            (Way::Blinking(t), _)
                if t > 0.5 && (sees(TOP.lerp(HANGS, 0.45), SEES.1) || t > WAITS.1) =>
            {
                acts.cue("lens-slips", TOP, 0.8);
                Way::Falling(0.0)
            }
            (Way::Blinking(t), _) => {
                if (t / 2.2).fract() > ((t + dt) / 2.2).fract() {
                    acts.cue("lens-glint", TOP, 0.5);
                }
                Way::Blinking(t + dt)
            }
            (Way::Falling(t), _) => {
                let to = falls(t);
                self.pose = Some(to);
                let wet = to.position.y < WATER_Y;
                if wet && self.splash.is_none() {
                    acts.cue("lens", to.position, 1.0);
                    (self.splash, self.felt) = (Some(0.0), 0);
                }
                if to.position.y > WATER_Y - DEEP {
                    Way::Falling(t + dt)
                } else {
                    Way::Under(0.0)
                }
            }
            (Way::Under(t), _) if t < UNDER => Way::Under(t + dt),
            (Way::Under(_), _) => Way::Rising(0.0, self.pose.map_or(at, |pose| pose.position)),
            (Way::Rising(t, from), _) if t < RISE => {
                let k = t / RISE;
                let ease = k * k * (3.0 - 2.0 * k);
                // Round once, and it faces the coping one comes along.
                let turn =
                    Quat::from_rotation_y(0.7 + (1.0 - ease) * TAU) * Quat::from_rotation_x(LEANS);
                let to = Pose3::new(from.lerp(HANGS, ease), turn);
                acts.drives.push((self.index, Drive::To(to)));
                self.pose = Some(to);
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
                acts.drives
                    .push((self.index, Drive::Free(to + Vec3::Y * GRAVITY * dt)));
                self.pose = Some(lies);
                Way::Hanging
            }
            (way, _) => way,
        };
        if self.way == Way::Fitted {
            self.pose = None;
        }
        if matches!(self.way, Way::Under(_) | Way::Rising(..) | Way::Hanging) {
            acts.objective = Some("Something has fallen into the pool.");
        } else {
            acts.objective = None;
        }
        let film = facts.year == Year::Film;
        acts.barrier(0, !film);
        let there = facts
            .feet
            .is_some_and(|feet| (feet - GUEST).with_y(0.0).length() < 1.0);
        acts.refuses = (!film && there).then_some("Somebody is sitting where you are");
        if film {
            if self.seen < SAID && self.seen + dt >= SAID && held {
                acts.toast = Some("The ring has come along, and its colour");
            }
            // The slide is not from here either.
            acts.leaks.push(Leak::new(self.mouth, COLOUR));
            acts.leaks
                .push(Leak::new(self.mouth + Vec3::new(0.0, 0.2, -1.8), COLOUR));
            self.receive(dt, facts);
        }
    }
}

/// Where it is `t` seconds after it has let go: it never gets faster than one can follow, and swings
/// from side to side on its strand of film.
fn falls(t: f32) -> Pose3 {
    let run = |t: f32| t - GAINS * (1.0 - (-t / GAINS).exp());
    let down = (TOP.y - WATER_Y) * run(t) / run(FALLS);
    let swing = (t * 1.3).min(1.0) * 0.2;
    let at = Vec3::new(
        TOP.x + swing * (t * 3.1).sin(),
        TOP.y - down,
        TOP.z + swing * 0.6 * (t * 2.3).cos(),
    );
    let turn = Quat::from_rotation_y(t * 1.8)
        * Quat::from_rotation_z(0.5 * (t * 3.1).cos())
        * Quat::from_rotation_x(0.6 + 0.4 * (t * 2.3).sin());
    Pose3::new(at, turn)
}

/// Where the glint is on the glass, a part `k` of the way to the top.
fn glints(k: f32) -> Vec3 {
    // Along the curve of the vault, not through the air.
    let mid = Vec3::Y * super::SPRING_Y;
    let k = k * k * (3.0 - 2.0 * k);
    let (a, b) = (GLINT - mid, TOP - mid);
    let flat = |v: Vec3| v.with_z(0.0);
    let way = flat(a).lerp(flat(b), k).normalize_or(Vec3::Y);
    let r = flat(a).length() + (flat(b).length() - flat(a).length()) * k;
    mid + way * r + Vec3::Z * (a.z + (b.z - a.z) * k)
}

/// What of it is drawn anew every frame.
pub struct Scenery {
    guest: Figure,
    fall: fall::Fall,
    /// The lens itself, its glass first.
    parts: [NodeId; 3],
    lens: Shared<Lens>,
    /// The deck chair, and what goes with it.
    lido: lido::Lido,
    /// The colour of the evening sun, and how bright it is.
    sun: ([f32; 3], f32),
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
        self.fall.draw(scene, &lens);
        self.lido.draw(scene, lens.time);
        for part in self.parts {
            scene.set_visible(part, lens.pose.is_some());
            if let (Some(pose), Some(place)) = (lens.pose, scene.transform_mut(part)) {
                (place.position, place.rotation) = (pose.position, pose.rotation);
            }
        }
        if let Some(glass) = scene.material_mut(self.parts[0]) {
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
            let (colour, bright) = self.sun;
            let light = &mut scene.directional_light;
            (light.color, light.intensity) = match lens.year {
                // No colour: the beams in the haze keep what they are given. And the ironwork is white
                // now, which is more than a film can take.
                Year::Film => ([grey(colour); 3], bright * FILMED),
                _ => (colour, bright),
            };
        }
    }
}

/// Puts it into the room, whose slide has its mouth at `mouth`.
pub fn add(scene: &mut Scene, stuff: &Stuff, gameplay: &mut Gameplay, mouth: Vec3) -> Scenery {
    let index = gameplay.items.len();
    let afloat = (gameplay.items.iter().enumerate())
        .filter(|(_, item)| ["rubber ring", "rubber duck"].contains(&item.name))
        .map(|(index, _)| index)
        .collect();
    let parts = model(scene, stuff);
    let home = Pose3::new(HANGS, Quat::from_rotation_x(LEANS));
    let ring = things::swim_ring(scene, stuff, 0xc8322b, home);
    gameplay.items.push(ring);
    let start = Lens::new(index, mouth, afloat);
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
    let lido = lido::build(scene, stuff);
    gameplay
        .effects
        .extend(guest.nodes().chain(lido.nodes.iter().copied()).map(shown));
    let lens = Shared::new(start);
    let mut things = vec![Thing::today(1.5).unmarked(); index];
    things.push(Thing::today(RING).waiting());
    gameplay.film = Some(FilmSet {
        things,
        lens: Some(index),
        machine: Some(run_by(&lens)),
        barriers: vec![lido::in_the_way()],
        ..FilmSet::default()
    });
    let sun = (
        scene.directional_light.color,
        scene.directional_light.intensity,
    );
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
        fall: fall::Fall::build(scene),
        lido,
        parts,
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
fn model(scene: &mut Scene, stuff: &Stuff) -> [NodeId; 3] {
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
    [
        glass.spawn(scene, clear, "lens-glass", home),
        barrel.spawn(scene, brass, "lens-barrel", home),
        film.spawn(scene, strip, "lens-film", home),
    ]
}

/// From the goodbye to the grey picture and the slide in it.
pub fn found() -> Vec<Step> {
    vec![
        Step::WalkTo(Vec3::new(1.75, 0.0, 2.6)),
        Step::LookAt(Vec3::new(-0.5, 5.3, -3.6)),
        Step::Wait(0.6),
        Step::Film {
            name: "lens-glint",
            frames: 8,
            every: 0.28,
        },
        Step::Wait(1.6),
        // Down after it.
        Step::LookAt(Vec3::new(0.5, 2.6, -2.6)),
        Step::Film {
            name: "lens-falls",
            frames: 22,
            every: 0.2,
        },
        Step::Wait(1.4),
        Step::LookAt(Vec3::new(0.5, 0.5, -2.6)),
        Step::Wait(5.0),
        Step::WalkTo(Vec3::new(1.75, 0.0, 1.9)),
        Step::WalkTo(Vec3::new(1.35, 0.0, -0.9)),
        Step::LookAt(HANGS),
        Step::Shot("lens"),
        Step::Interact,
        Step::Film {
            name: "ring-comes-along",
            frames: 12,
            every: 0.15,
        },
        Step::LookAt(Vec3::new(-0.6, 0.2, -2.6)),
        Step::Wait(1.6),
        Step::Shot("ring-in-1936"),
        Step::LookAt(GUEST + Vec3::Y * 1.1),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glint_stays_under_the_glass_and_ends_where_the_fall_begins() {
        assert!(glints(0.0).distance(GLINT) < 1e-3);
        assert!(glints(1.0).distance(TOP) < 1e-3);
        for k in 0..=20_u8 {
            let at = glints(f32::from(k) / 20.0);
            let r = Vec2::new(at.x, at.y - super::super::SPRING_Y).length();
            assert!(r < super::super::VAULT_R - 0.05, "{at}");
        }
    }

    #[test]
    fn the_fall_can_be_followed_and_ends_in_the_pool() {
        let mut last = falls(0.0).position;
        assert!(last.distance(TOP) < 0.2);
        for tick in 1..=(FALLS * 60.0) as u32 {
            let at = falls(tick as f32 / 60.0).position;
            assert!((at.y - last.y).abs() * 60.0 < 5.0, "it is too fast");
            assert!(at.y < last.y);
            last = at;
        }
        assert!((last.y - WATER_Y).abs() < 0.15, "{last}");
        assert!((last - HANGS).with_y(0.0).length() < 0.35, "{last}");
    }

    /// The goggles take the lens, the ring stays in the hand, and it is the one red thing in 1936.
    #[test]
    fn the_ring_comes_along_into_1936_with_its_colour() {
        use crate::bake::BakeQuality;
        use crate::interact::runtime::{Walker, ZoneRuntime};
        use crate::world::{LoadOptions, World};
        use crate::zones::GREENHOUSE;
        let mut world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(GREENHOUSE),
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("the greenhouse builds");
        let loaded = world.zones[GREENHOUSE].as_mut().expect("loaded");
        let gameplay = &loaded.zone.gameplay;
        let mut rt = ZoneRuntime::new(gameplay, &mut loaded.physics);
        let ring = gameplay.film.as_ref().and_then(|f| f.lens).expect("a lens");
        let dt = 1.0 / 60.0;
        let walker = Walker {
            feet: Vec3::new(1.35, 0.0, -0.9),
            velocity: Vec3::ZERO,
        };
        let run = |rt: &mut ZoneRuntime, chapter: Chapter, seconds: f32| {
            let story = Story {
                chapter,
                ..Story::default()
            };
            let eye = walker.feet + Vec3::Y * 1.65;
            for _ in 0..(seconds / dt) as u32 {
                rt.roll(dt, gameplay, Some((walker, eye, Vec3::NEG_Z)), 0, story);
                rt.step(dt, gameplay, Some(walker));
            }
        };
        run(&mut rt, Chapter::Home, 2.0);
        assert!(rt.items[ring].gone(), "the ring is there before the lens");
        run(&mut rt, Chapter::Farewell, 60.0);
        let at = rt.items[ring].pose.position;
        assert!(at.distance(HANGS) < 0.4, "it hangs at {at}");
        assert!(rt.lens(gameplay).is_none());
        assert!(rt.pick_up(ring).is_some());
        assert_eq!(rt.lens(gameplay), Some(ring));
        run(&mut rt, Chapter::Summer, 0.1);
        rt.show_film(gameplay, true);
        run(&mut rt, Chapter::Summer, 1.0);
        let film = rt.film.as_ref().expect("two years");
        assert!(rt.items[ring].is_held() && film.has_colour(ring));
        assert!(film.colour_at(rt.items[ring].pose.position) > 0.9);
    }
}
