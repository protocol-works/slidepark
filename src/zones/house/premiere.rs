//! Opening night. The house is sold out and every hat is turned to the hoist: the last reel is put
//! on by the player. Then the picture is in colour, and the colour does not stay on the screen. It
//! comes down the rows one by one, poppies come up where it has been, and whoever it reaches gets
//! up and claps. They want to see somebody take a bow, and then the picture closes round a ball in
//! the sky.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::cast;
use super::forest;
use crate::interact::film::{Acts, Facts, Leak};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;
use crate::shared::Shared;
use crate::zones::cinema::{self, hash, seats, shash};
use crate::zones::guests::{Act, Bearing, Crowd, Manner};

/// Where the colour comes from: the ball in the last scene of the picture.
pub const BALL_IN_FILM: Vec3 = Vec3::new(-1.12, 4.5, -10.25);
/// That scene.
pub const LAST_SCENE: u8 = 14;
/// Seconds of a dark screen before it, how many rows a second the colour takes, and how deep a row
/// is.
const LATE: f32 = 1.5;
const RATE: f32 = 2.2;
const ROW: f32 = 0.98;
/// How far it has to go, and the part of that which is in full colour.
const ALL: f32 = 27.0;
const FULL: f32 = 0.86;
/// Seconds the applause waits for somebody to bow.
const WAITS: f32 = 80.0;
/// How far down somebody has to look for that to be a bow, and for how long.
const DOWN: f32 = -0.55;
const HELD: f32 = 0.3;
/// Seconds from the bow until the picture may close, and until it does not wait to be looked at.
const THANKS: (f32, f32) = (4.6, 13.0);
/// The picture closes round the ball, stays so, and closes: when, in seconds.
const IRIS: [f32; 3] = [2.0, 3.3, 4.3];
/// How large the ball is.
const BALL: f32 = 1.05;
/// When the lights begin to go down, and when they are out.
const LIGHTS: (f32, f32) = (3.4, 5.6);
/// Seconds somebody stays in their seat when the colour has come, and up to one more.
const LINGERS: f32 = 0.5;
const RINGS: usize = 30;
/// The furthest corner of the screen from the ball.
const CORNER: f32 = 5.4;
/// Middle of the screen and half its size.
const SCREEN: (Vec3, Vec2) = (Vec3::new(0.0, 3.72, -10.297), Vec2::new(3.62, 2.05));
/// Flowers in the air after the bow.
const THROWN: usize = 44;
const FLIGHT: f32 = 1.25;

/// How far the evening has come.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Night {
    /// It is another evening.
    #[default]
    Ahead,
    /// They wait for the last reel.
    Waits,
    /// It runs, for so many seconds.
    Runs(f32),
    /// They clap, for so many seconds.
    Stands(f32),
    /// Somebody has bowed, there, so many seconds ago.
    Bowed(f32, Vec3),
    /// The picture closes, for so many seconds; and where the flowers lie.
    Closes(f32, Option<Vec3>),
}

/// The state of it.
#[derive(Clone, Debug)]
pub struct Gala {
    /// How far it has come.
    pub night: Night,
    /// Whoever has only come tonight.
    pub house: Vec<Manner>,
    /// Seconds the player has looked down from the stage.
    bent: f32,
}

impl Default for Gala {
    fn default() -> Self {
        let seated =
            |(row, side, index)| Manner::new(seats::place(row, side, index), 0.0, Bearing::Seated);
        Self {
            night: Night::Ahead,
            house: others().map(seated).collect(),
            bent: 0.0,
        }
    }
}

/// The seat in the front row that nobody has taken.
const FREE: (u32, f32, u32) = (0, 1.0, 0);

/// The seats of those who have only come tonight. One in the front row is free.
fn others() -> impl Iterator<Item = (u32, f32, u32)> {
    seats::all().filter(|seat| !cast::TAKEN.contains(seat) && *seat != FREE)
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Something of its own for whoever is at `at`, `0.0..1.0`.
fn own(at: Vec3) -> f32 {
    (at.x * 7.31 + at.z * 3.17).sin().abs()
}

impl Night {
    /// Seconds since the last reel started to run.
    fn clock(self) -> f32 {
        match self {
            Self::Ahead | Self::Waits => 0.0,
            Self::Runs(t) => t,
            _ => 1e3,
        }
    }

    /// How far the colour has come from the screen: from row to row, with a breath at each.
    fn reach(self) -> f32 {
        let rows = ((self.clock() - LATE) * RATE).max(0.0);
        ((rows.floor() + smooth(rows.fract())) * ROW).min(ALL)
    }

    /// Seconds since the colour came to `at`; negative before.
    fn since(self, at: Vec3) -> f32 {
        let rows = at.distance(BALL_IN_FILM) / FULL / ROW;
        self.clock() - LATE - rows / RATE
    }

    /// How far down the cushion of the seat at `place` is: they fold up when somebody has got up, but
    /// for the `free` one.
    fn seated(self, place: Vec3, free: bool) -> f32 {
        let head = Manner::new(place, 0.0, Bearing::Seated).head();
        let up = self.since(head) - LINGERS - own(head) - 0.35;
        if free { 1.0 } else { 1.0 - smooth(up / 0.5) }
    }

    /// How far something at `at` has come up where the colour has been, a little over `1.0` for a
    /// moment.
    pub fn bloom(self, at: Vec3) -> f32 {
        let k = ((self.since(at) - 0.8 * own(at)) / 1.1).clamp(0.0, 1.0);
        let back = k - 1.0;
        1.0 + 2.7 * back * back * back + 1.7 * back * back
    }

    /// How wide the picture still is round the ball, or `None` if it is all there.
    fn iris(self) -> Option<f32> {
        let Self::Closes(t, _) = self else {
            return None;
        };
        let [closes, holds, shuts] = IRIS;
        Some(if t < closes {
            CORNER + (BALL - CORNER) * smooth(t / closes)
        } else {
            BALL * (1.0 - smooth((t - holds) / (shuts - holds)))
        })
    }

    /// Seconds since flowers were thrown to somebody, and where they stood.
    fn thrown(self) -> Option<(f32, Vec3)> {
        match self {
            Self::Bowed(t, at) => Some((t, at)),
            Self::Closes(_, at) => at.map(|at| (1e3, at)),
            _ => None,
        }
    }

    /// Whether the last scene is on.
    pub fn runs(self) -> bool {
        !matches!(self, Self::Ahead | Self::Waits)
    }
}

impl Gala {
    /// The evening begins, or begins where the last reel is `up` already.
    pub fn arrive(&mut self, tonight: bool, up: bool) {
        *self = Self::default();
        self.night = match (tonight, up) {
            (false, _) => Night::Ahead,
            (true, false) => Night::Waits,
            (true, true) => Night::Runs(LATE),
        };
    }

    /// The last reel has got to the booth.
    pub fn start(&mut self) {
        if self.night == Night::Waits {
            self.night = Night::Runs(0.0);
        }
    }

    /// Moves on by `dt`. Everybody without anything better to do looks at `matter`.
    pub fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts, matter: Vec3) {
        let there = facts.feet.is_some();
        let sees =
            |at: Vec3| there && facts.look.dot((at - facts.eye).normalize_or(Vec3::Z)) > 0.82;
        let on_stage = facts.feet.filter(|feet| feet.y > 0.9 && feet.z < -6.0);
        let bends = on_stage.is_some() && facts.look.y < DOWN && facts.look.z > 0.0;
        self.bent = if bends { self.bent + dt } else { 0.0 };
        self.night = match self.night {
            Night::Runs(t) if self.night.reach() >= ALL => {
                acts.cue("applause", SCREEN.0 + Vec3::Z * 12.0, 1.0);
                let _ = t;
                Night::Stands(0.0)
            }
            Night::Runs(t) => {
                if t < LATE && t + dt >= LATE {
                    acts.cue("colour-comes", BALL_IN_FILM, 1.0);
                }
                Night::Runs(t + dt)
            }
            Night::Stands(_) if self.bent > HELD => {
                acts.cue("flowers-fly", SCREEN.0 + Vec3::Z * 5.0, 0.8);
                Night::Bowed(0.0, on_stage.unwrap_or_default())
            }
            Night::Stands(t) if t > WAITS && (sees(SCREEN.0) || t > WAITS + 12.0) => {
                acts.cue("iris", SCREEN.0, 0.8);
                Night::Closes(0.0, None)
            }
            Night::Stands(t) => Night::Stands(t + dt),
            Night::Bowed(t, at) if t > THANKS.0 && (sees(SCREEN.0) || t > THANKS.1) => {
                acts.cue("iris", SCREEN.0, 0.8);
                Night::Closes(0.0, Some(at))
            }
            Night::Bowed(t, at) => Night::Bowed(t + dt, at),
            Night::Closes(t, at) => Night::Closes(t + dt, at),
            same => same,
        };
        if self.night.reach() > 0.0 {
            acts.leaks.push(Leak::new(BALL_IN_FILM, self.night.reach()));
        }
        if let Night::Closes(t, _) = self.night {
            acts.curtain = smooth((t - LIGHTS.0) / (LIGHTS.1 - LIGHTS.0));
            if t >= LIGHTS.1 {
                acts.curtain = 1.0;
            }
        }
        acts.objective = match self.night {
            Night::Runs(_) => Some("It was in colour all along."),
            Night::Stands(t) if t < 16.0 => Some("They are clapping. The stage is yours."),
            Night::Stands(_) => Some("Take a bow: up on the stage, face them and look down."),
            Night::Bowed(..) => Some("Behind you."),
            Night::Closes(..) => Some("The end."),
            _ => acts.objective,
        };
        let night = self.night;
        for guest in &mut self.house {
            attend(guest, night, matter, facts.eye);
            guest.step(dt);
        }
    }
}

/// What somebody in the audience does `tonight`, to whom `eye` has come. Until the reel runs they
/// look at `matter`.
pub fn attend(guest: &mut Manner, tonight: Night, matter: Vec3, eye: Vec3) {
    let head = guest.head();
    let up = tonight.since(head) > LINGERS + own(head);
    guest.rise(up);
    let (gaze, act, bow) = match tonight {
        Night::Ahead | Night::Waits => (matter, Act::Rest, 0.0),
        Night::Runs(_) if up => (SCREEN.0, Act::Clap, 0.0),
        Night::Runs(_) => (SCREEN.0, Act::Rest, 0.0),
        Night::Stands(_) => (eye, Act::Clap, 0.0),
        Night::Bowed(t, _) if t < 0.35 + 0.5 * own(head) => (eye, Act::Clap, 0.0),
        Night::Bowed(t, _) if t < 2.3 + 0.5 * own(head) => (eye, Act::Rest, 0.4),
        // All of them know what is behind the player.
        Night::Bowed(..) if own(head) > 0.72 => (SCREEN.0, Act::Point(SCREEN.0), 0.0),
        Night::Bowed(..) => (SCREEN.0, Act::Clap, 0.0),
        Night::Closes(..) => (SCREEN.0, Act::Rest, 0.0),
    };
    guest.watch(Some(gaze));
    guest.act(act);
    guest.bow(bow);
}

/// Everything there is to be seen only tonight.
pub struct Show {
    crowd: Crowd,
    /// One mesh for each of the four flowers in the picture.
    flowers: Vec<(NodeId, Vec<Sprout>)>,
    thrown: NodeId,
    rings: Vec<NodeId>,
    sparks: NodeId,
    cushions: NodeId,
    /// Whether the cushions are down for a full house.
    full: Shared<bool>,
}

/// One flower, which grows when the colour has come.
#[derive(Clone, Copy, Debug)]
struct Sprout {
    from: Root,
    yaw: f32,
    size: f32,
}

/// Where it grows.
#[derive(Clone, Copy, Debug)]
enum Root {
    Floor(Vec3),
    /// Out of a hat: of this one of those who have only come tonight.
    Hat(usize),
}

impl Show {
    /// Makes it. `cushions` are those of the seats.
    pub fn build(
        scene: &mut Scene,
        stuff: &Stuff,
        looks: &forest::Looks,
        cushions: NodeId,
    ) -> Self {
        let gala = Gala::default();
        let audience: Vec<_> = (gala.house.iter().enumerate())
            .map(|(k, manner)| (cast::dress(k * 5 + k / 9 + 3), *manner))
            .collect();
        let crowd = Crowd::rising(scene, stuff, &audience, true);
        let mut kinds = vec![Vec::new(); 4];
        for (k, root) in roots(gala.house.len()).enumerate() {
            let id = k as u32;
            // A few are still in bud, but nobody wears one of those.
            let kind = match root {
                Root::Floor(_) => (hash(id, 71) * 4.6 - 0.6).max(0.0),
                Root::Hat(_) => 1.0 + hash(id, 71) * 2.99,
            };
            kinds[kind as usize].push(Sprout {
                from: root,
                yaw: hash(id, 72) * TAU,
                size: match root {
                    Root::Floor(_) => 0.4 + 0.42 * hash(id, 73),
                    Root::Hat(_) => 0.3 + 0.2 * hash(id, 73),
                },
            });
        }
        let flowers = (kinds.into_iter().enumerate())
            .map(|(kind, sprouts)| (looks.flowers(scene, kind, sprouts.len()), sprouts))
            .collect();
        let thrown = looks.flowers(scene, 2, THROWN);
        let black = plain(0x000000, 1.0, 0.0).with_double_sided(true);
        let rings = (0..RINGS)
            .map(|ring| {
                let node =
                    shut(ring).spawn(scene, black, "iris", Pose3::new(Vec3::ZERO, Quat::IDENTITY));
                if let Some(mut node) = scene.node_mut_by_id(node) {
                    node.set_cast_shadow(false);
                }
                node
            })
            .collect();
        let mut spark = Parts::new();
        spark.bead(1.0, Vec3::ZERO, Quat::IDENTITY);
        let sparks = scene.add_instanced_mesh(
            InstancedMesh::new(
                Geometry::custom(spark.mesh()),
                StandardMaterial::from_hex(0xfff0d8)
                    .with_rim(0.0)
                    .with_emissive(9.0),
                26,
            )
            .with_name("seat-sparks")
            .with_cast_shadow(false)
            .with_frustum_culled(false),
        );
        Self {
            crowd,
            flowers,
            thrown,
            rings,
            sparks,
            cushions,
            full: Shared::new(false),
        }
    }

    /// Draws it as `gala` has it at `time`, or not at all in another year or on another evening.
    pub fn draw(&self, scene: &mut Scene, gala: &Gala, film: bool, time: f32) {
        let night = gala.night;
        let tonight = night != Night::Ahead;
        // They fold up behind whoever gets up.
        let moving = matches!(night, Night::Runs(_));
        if self.full.replace(tonight) != tonight || moving {
            seats::sit(scene, self.cushions, |seat| {
                if tonight {
                    let (row, side, index) = seat;
                    night.seated(seats::place(row, side, index), seat == FREE)
                } else {
                    f32::from(u8::from(cast::TAKEN.contains(&seat)))
                }
            });
        }
        let shown = film && tonight;
        self.crowd
            .draw(scene, |who| gala.house.get(who).copied().filter(|_| shown));
        for (node, sprouts) in &self.flowers {
            scene.set_visible(*node, shown && night.runs());
            if !(shown && night.runs()) {
                continue;
            }
            let Some(mesh) = scene.instanced_mesh_mut(*node) else {
                continue;
            };
            mesh.refit_matrices(|slot, matrix| {
                if let Some(sprout) = sprouts.get(slot) {
                    *matrix = sprout.at(gala, time);
                }
            });
        }
        let flying = night.thrown().filter(|_| shown);
        scene.set_visible(self.thrown, flying.is_some());
        if let (Some((t, at)), Some(mesh)) = (flying, scene.instanced_mesh_mut(self.thrown)) {
            mesh.refit_matrices(|slot, matrix| *matrix = in_the_air(slot as u32, t, at, gala));
        }
        let iris = night.iris().filter(|_| shown);
        for (ring, node) in self.rings.iter().enumerate() {
            scene.set_visible(*node, iris.is_some_and(|wide| edge(ring) >= wide));
        }
        // The lamps along the aisle run up to the hoist, one row after the other.
        let waits = shown && night == Night::Waits;
        scene.set_visible(self.sparks, waits);
        if let (true, Some(mesh)) = (waits, scene.instanced_mesh_mut(self.sparks)) {
            mesh.refit_matrices(|slot, matrix| {
                let (row, side) = ((slot / 2) as f32, if slot % 2 == 0 { -1.0 } else { 1.0 });
                let z = -3.3 + row * 0.92;
                let at = Vec3::new(side * 0.775, cinema::floor_y(z) + 0.3, z + 0.02);
                let behind = (time * 9.0 - row).rem_euclid(17.0);
                let lit = (-behind * 0.55).exp();
                *matrix = Mat4::from_scale_rotation_translation(
                    Vec3::splat(0.004 + 0.04 * lit),
                    Quat::IDENTITY,
                    at,
                );
            });
        }
    }
}

/// Everywhere a flower comes up: between the rows, along the aisle, on the lip of the stage, and out
/// of every other hat of `hats`.
fn roots(hats: usize) -> impl Iterator<Item = Root> {
    let floor = |x: f32, z: f32| Root::Floor(Vec3::new(x, cinema::floor_y(z), z));
    let rows = seats::all().flat_map(move |(row, side, index)| {
        let id = row * 64 + index + if side > 0.0 { 32 } else { 0 };
        let seat = seats::place(row, side, index);
        (0..2).filter_map(move |k| {
            let id = id * 2 + k;
            // In front of the knees, or behind the back.
            let z = seat.z - 0.5 + 0.12 * shash(id, 61);
            (hash(id, 62) < 0.62).then_some(floor(seat.x + 0.27 * shash(id, 63), z))
        })
    });
    let aisle = (0..110_u32).filter_map(move |k| {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let z = -4.0 + 13.0 * hash(k, 64);
        (hash(k, 65) < 0.8).then_some(floor(side * (0.62 + 0.12 * shash(k, 66)), z))
    });
    let stage = (0..60_u32).map(|k| {
        let x = -5.4 + 10.8 * hash(k, 67);
        Root::Floor(Vec3::new(x, cinema::STAGE_Y, -6.32 - 0.22 * hash(k, 68)))
    });
    rows.chain(aisle).chain(stage).chain(
        (0..hats)
            .filter(|k| k % 2 == 0 || hash(*k as u32, 69) < 0.3)
            .map(Root::Hat),
    )
}

impl Sprout {
    fn at(&self, gala: &Gala, time: f32) -> Mat4 {
        let turn = Quat::from_rotation_y(self.yaw);
        let (foot, turn) = match self.from {
            Root::Floor(at) => (at, turn),
            Root::Hat(who) => {
                let Some(guest) = gala.house.get(who) else {
                    return Mat4::from_scale(Vec3::splat(1e-4));
                };
                let (at, hat) = guest.posture().hat;
                (at + hat * (turn * Vec3::new(0.09, 0.0, 0.0)), hat * turn)
            }
        };
        let grown = gala.night.bloom(foot).max(1e-3);
        let sway = (time * 0.8 + foot.x * 1.3 + self.yaw).sin() * 0.06;
        Mat4::from_scale_rotation_translation(
            Vec3::splat(self.size * grown),
            Quat::from_rotation_z(sway) * turn,
            foot,
        )
    }
}

/// Where thrown flower `slot` is `t` seconds after a bow at `at`.
fn in_the_air(slot: u32, t: f32, at: Vec3, gala: &Gala) -> Mat4 {
    let nobody = Mat4::from_scale(Vec3::splat(1e-4));
    let t = t - 0.9 - slot as f32 * 0.075;
    // Those in the first rows throw.
    let who = (hash(slot, 81) * 44.0) as usize;
    let (true, Some(guest)) = (t > 0.0, gala.house.get(who)) else {
        return nobody;
    };
    let from = guest.head() - Vec3::Y * 0.3;
    let round = hash(slot, 82) * TAU;
    let far = 0.55 + 1.5 * hash(slot, 83).sqrt();
    let to = Vec3::new(
        (at.x + round.cos() * far).clamp(-4.6, 2.6),
        cinema::STAGE_Y + 0.035,
        (at.z + round.sin() * far).clamp(-9.6, -6.4),
    );
    let k = (t / FLIGHT).min(1.0);
    let high = 4.0 * k * (1.0 - k) * (1.1 + 0.5 * hash(slot, 84));
    // It tumbles, and comes to lie on its side.
    let spin =
        Quat::from_rotation_y(round * 3.0) * Quat::from_rotation_x(FRAC_PI_2 - (1.0 - k) * 9.0);
    Mat4::from_scale_rotation_translation(
        Vec3::splat(0.36 + 0.14 * hash(slot, 85)),
        spin,
        from.lerp(to, k) + Vec3::Y * high,
    )
}

/// The inner edge of ring `ring` of the iris, from the outside in.
fn edge(ring: usize) -> f32 {
    CORNER * (1.0 - (ring + 1) as f32 / RINGS as f32)
}

/// Ring `ring` of the iris: a piece of black in front of the screen that does not leave it.
fn shut(ring: usize) -> Parts {
    let (inner, outer) = (edge(ring), edge(ring) + CORNER / RINGS as f32);
    let (middle, half) = SCREEN;
    let ball = BALL_IN_FILM - middle;
    let mut parts = Parts::new();
    parts.sheet(120, 1, |u, v| {
        let (y, x) = (u * TAU).sin_cos();
        // How far it is to the edge of the screen that way.
        let to = |from: f32, way: f32, half: f32| {
            if way.abs() < 1e-5 {
                f32::MAX
            } else {
                (half * way.signum() - from) / way
            }
        };
        let most = to(ball.x, x, half.x).min(to(ball.y, y, half.y));
        let r = (outer + (inner - outer) * v).min(most);
        let at = Vec3::new(
            BALL_IN_FILM.x + x * r,
            BALL_IN_FILM.y + y * r,
            middle.z + 0.085,
        );
        (at, [u, v])
    });
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_house_is_full_but_for_one_seat() {
        let gala = Gala::default();
        let all = seats::all().count();
        assert_eq!(gala.house.len() + cast::TAKEN.len() + 1, all);
    }

    #[test]
    fn the_colour_comes_to_every_row_and_never_goes_back() {
        let mut last = 0.0;
        for k in 0..2000 {
            let night = Night::Runs(k as f32 * 0.01);
            assert!(night.reach() >= last);
            last = night.reach();
        }
        assert_eq!(last, ALL);
        for guest in &Gala::default().house {
            assert!(guest.head().distance(BALL_IN_FILM) < ALL * FULL);
            assert!(Night::Runs(20.0).bloom(guest.head()) > 0.99);
            assert!(Night::Runs(0.0).bloom(guest.head()).abs() < 1e-3);
        }
    }

    #[test]
    fn the_iris_closes_all_the_way_before_the_lights_are_out() {
        assert_eq!(Night::Bowed(1.0, Vec3::ZERO).iris(), None);
        let wide = |t: f32| Night::Closes(t, None).iris().unwrap_or(f32::MAX);
        assert!((wide(0.0) - CORNER).abs() < 1e-4);
        assert!((wide(2.6) - BALL).abs() < 1e-4, "it stays round the ball");
        assert!(wide(LIGHTS.1) <= 0.0 && edge(RINGS - 1).abs() < 1e-4);
    }
}
