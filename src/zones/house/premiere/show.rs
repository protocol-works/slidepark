//! What there is to be seen only on opening night: the full house, the flowers that come up where
//! the colour has been, those that are thrown, and the ring that closes round the picture.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::super::{cast, forest};
use super::posy;
use super::{BALL_IN_FILM, CORNER, FREE, Gala, Night, SCREEN, visitor};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;
use crate::shared::Shared;
use crate::zones::cinema::{self, hash, seats, shash};
use crate::zones::guests::{Crowd, Detail};

pub(super) const RINGS: usize = 30;
/// Flowers in the air after the bow.
const THROWN: usize = 44;
const FLIGHT: f32 = 1.25;

/// Everything there is to be seen only tonight.
pub struct Show {
    /// Those who have only come tonight.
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
            .map(|(who, manner)| {
                let (dress, style) = visitor(who);
                (dress, style, *manner)
            })
            .collect();
        let crowd = Crowd::styled(scene, stuff, &audience, Detail::Middle);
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
        let moving = matches!(night, Night::Runs(_)) || (gala.climbed > 0.0 && gala.climbed < 9.0);
        if self.full.replace(tonight) != tonight || moving {
            seats::sit(scene, self.cushions, |seat| {
                if tonight {
                    let (row, side, index) = seat;
                    night.seated(seats::place(row, side, index), seat == FREE, gala.climbed)
                } else {
                    f32::from(u8::from(cast::TAKEN.contains(&seat)))
                }
            });
        }
        let shown = film && tonight;
        (self.crowd).draw(scene, |who| gala.house.get(who).copied().filter(|_| shown));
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
    // They leave some room round the one thing that is not a poppy.
    let off = (to - posy::lands(at)).with_y(0.0);
    let to = to + off.normalize_or(Vec3::NEG_X) * (posy::CLEAR - off.length()).max(0.0);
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
pub(super) fn edge(ring: usize) -> f32 {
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
