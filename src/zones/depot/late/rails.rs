//! What the last tram runs on: the rails come out of the floor of the shed, with their sleepers and with the
//! floor, and go where [`path`] says. The ground they leave is open, and the yard comes along.

use std::f32::consts::TAU;

use relic::core::math::hash;
use relic::prelude::*;

use super::super::{HALF_GAUGE, TRACKS, TRAM_Z};
use super::Kit;
use super::apart::BEFORE;
use super::path::{self, LONG, TORN, Tear, WALL};
use super::rubble::Rubble;
use super::state::ease;
use crate::assets::uv;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::shared::Shared;

/// How many pieces each track has. There is a sleeper to every one, and to every second in the shed.
const PIECES: usize = 210;
/// How many pieces of the yard come along.
const PAVING: usize = 700;
/// How wide the ground is open to either side of a track.
pub const OPEN: f32 = 1.34;

/// The rails, which can bend.
pub struct Rails {
    rails: NodeId,
    ties: NodeId,
    /// The setts that hang in the air round them outside.
    paving: NodeId,
    /// The floor, in pieces.
    rubble: Rubble,
    /// The ground they came out of: in the yard, in the shed, and the shade under the car.
    yard: NodeId,
    ground: [NodeId; 2],
    /// How far the tear had run when they were last drawn.
    torn: Shared<Option<Tear>>,
}

/// A piece of the ground as it broke out of it, a metre across: flat above, with `corners` corners and the
/// broken faces between them, `deep` metres thick.
fn slab(corners: u32, deep: f32) -> Parts {
    let mut slab = Parts::new();
    let edge = |i: u32, k: f32, y: f32| {
        let i = (i % corners) as i32;
        let turn = (i as f32 + 0.5 * hash(i, 8)) / corners as f32 * TAU;
        let r = 0.5 * k * (0.72 + 0.36 * hash(i, 5));
        // No two corners are broken off at the same slant.
        let slant = 1.0 - y * (0.05 + 0.30 * hash(i, 6));
        Vec3::new(turn.sin() * r * slant, -y * deep, turn.cos() * r * slant)
    };
    let on = |at: Vec3| [at.x * 0.6, at.z * 0.6];
    // From the next corner back to this one: so it faces outwards.
    let between = |i: u32, u: f32, k: f32, y: f32| edge(i + 1, k, y).lerp(edge(i, k, y), u);
    for i in 0..corners {
        // The top, the bottom, and the face between two corners, which is flat.
        slab.sheet(1, 1, |u, v| {
            let at = between(i, u, 0.004 + 0.996 * v, 0.0);
            (at, on(at))
        });
        slab.sheet(1, 1, |u, v| {
            let at = between(i, u, 1.0 - 0.996 * v, 1.0);
            (at, on(at))
        });
        slab.sheet(1, 1, |u, v| {
            let at = between(i, u, 1.0, 0.0).lerp(between(i, u, 1.0, 1.0), v);
            (at, [(i as f32 + 1.0 - u) * 0.4, v * deep])
        });
    }
    slab
}

/// Which stretch of a track piece `s` is: from where, and how long. They are shorter in the shed, where one
/// stands beside them.
fn span(s: usize) -> (f32, f32) {
    const FINE: usize = 48;
    const SHORT: f32 = 0.375;
    let rest = (LONG - FINE as f32 * SHORT) / (PIECES - FINE) as f32;
    if s < FINE {
        (s as f32 * SHORT, SHORT)
    } else {
        (FINE as f32 * SHORT + (s - FINE) as f32 * rest, rest)
    }
}

/// Where piece `index` of the setts of the yard is `t` seconds after the car let go.
fn paving(index: usize, t: f32) -> Mat4 {
    let own = |salt: i32| hash(index as i32, salt);
    // It lay somewhere in the yard, and rises when the rails beside it have.
    let out = 3.0 + 46.0 * own(1);
    let home = Vec3::new((own(2) - 0.5) * 13.0, -0.03, WALL - out);
    let up = ease((t - 7.0 - out * 0.06 - 1.2 * own(3)) / (5.0 + 3.0 * own(4)));
    // Then it goes round the way of the rails, slowly, some of it near and some far off.
    let along = 10.0 + 118.0 * own(5).powf(1.3);
    let far = path::wide(along) + 2.1 + 6.5 * own(6) * own(6) + 0.02 * along;
    let turn = own(7) * TAU + t * (0.05 + 0.05 * own(8));
    let round = path::axis(along) + Vec3::new(turn.cos(), turn.sin(), 0.0) * far;
    // Nothing goes back into the ground.
    let round = round.with_y(round.y.max(0.9 + 1.5 * own(9)));
    let bob = 0.12 * (t * (0.3 + 0.3 * own(10)) + own(11) * TAU).sin();
    let place = home.lerp(round, up) + Vec3::Y * (bob + 1.6 * (up * TAU * 0.5).sin()) * up;
    // Single setts, and whole pieces with a dozen of them.
    let size = 0.20 + 0.75 * own(16).powi(4);
    Mat4::from_scale_rotation_translation(Vec3::splat(size), tumbles(index, t, up), place)
}

/// How something that hangs in the air is turned, when it is `up`.
pub fn tumbles(index: usize, t: f32, up: f32) -> Quat {
    let own = |salt: i32| hash(index as i32, salt);
    let round = Vec3::new(own(12) - 0.5, 0.35, own(13) - 0.5).normalize_or(Vec3::Y);
    Quat::from_axis_angle(
        round,
        up * (own(14) * 2.4 + t * 0.07 * (own(15) - 0.3)),
    )
}

/// The ground a track has left, from `near` to `far` along the shed: a bed half a metre deep in the earth under the
/// floor, whose sides are broken concrete above and crumble below.
fn open(sheet: &mut Parts, x: f32, (near, far): (f32, f32)) {
    const ACROSS: u32 = 14;
    let rows = ((near - far) / 0.30).ceil() as u32;
    sheet.sheet(ACROSS, rows, |u, v| {
        let (i, row) = ((u * ACROSS as f32).round() as i32, (v * rows as f32).round() as i32);
        let own = |salt: i32| hash(row * 31 + i, salt) - 0.5;
        // From the edge of the floor straight down, out over what has fallen, and along the bottom.
        let side = 2.0 * u - 1.0;
        let edge = (1.0 - side.abs()) * ACROSS as f32 * 0.5;
        let (out, down) = match edge.round() as i32 {
            0 => (OPEN, 0.0),
            1 => (OPEN - 0.03, 0.17),
            2 => (OPEN - 0.10 + 0.10 * own(1), 0.31 + 0.05 * own(2)),
            3 => (OPEN - 0.32 + 0.16 * own(1), 0.42 + 0.07 * own(2)),
            _ => (OPEN * 0.62 * side.abs() / 0.57, 0.49 + 0.09 * own(2)),
        };
        let ends = ease((v * rows as f32) / 1.6) * ease(((1.0 - v) * rows as f32) / 1.6);
        let at = Vec3::new(x + side.signum() * out, 0.004 - down * ends, near + (far - near) * v);
        (at, [at.x + at.y * side.signum(), at.z])
    });
}

impl Rails {
    pub fn new(scene: &mut Scene, kit: &Kit) -> Self {
        let mut rail = Parts::new();
        // A grooved rail as streets have them: head, web and foot.
        let long = 1.02;
        for side in [-1.0_f32, 1.0] {
            let x = side * HALF_GAUGE;
            for (size, y) in [
                (Vec3::new(0.062, 0.036, long), -0.018),
                (Vec3::new(0.016, 0.09, long), -0.080),
                (Vec3::new(0.13, 0.016, long), -0.132),
            ] {
                rail.cuboid(size, Vec3::new(x, y, 0.0), Quat::IDENTITY);
            }
        }
        let mut tie = Parts::new();
        let beam = uv::rounded_box_m(Vec3::new(2.15, 0.13, 0.23), 0.012, 1);
        tie.add(&beam, Mat4::from_translation(Vec3::Y * -0.205));
        for side in [-1.0_f32, 1.0] {
            tie.cuboid(
                Vec3::new(0.24, 0.022, 0.15),
                Vec3::new(side * HALF_GAUGE, -0.134, 0.0),
                Quat::IDENTITY,
            );
            // The spikes that held it.
            for out in [-0.085_f32, 0.085] {
                tie.cuboid(
                    Vec3::new(0.026, 0.05, 0.026),
                    Vec3::new(side * HALF_GAUGE + out, -0.115, 0.045 * side),
                    Quat::IDENTITY,
                );
            }
        }
        let mut many = |part: Parts, look, count: usize, name: &str| {
            let mesh = InstancedMesh::new(Geometry::custom(part.mesh()), look, count)
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_reflect_in_mirrors(false);
            scene.add_instanced_mesh(mesh)
        };
        let tracks = TRACKS.len() * PIECES;
        let rails = many(rail, kit.rail, tracks, "late-rails");
        let ties = many(tie, kit.timber, tracks, "late-ties");
        // They hang in the shade of the hill, where nothing but the sky lights them.
        let mut pale = kit.setts;
        pale.color = pale.color.map(|k| k * 1.7);
        let paving = many(slab(9, 0.26), pale, PAVING, "late-paving");
        // Setts closed over the place where they lay outside, with the yard's own texture.
        let mut scar = Parts::new();
        for x in TRACKS {
            let (near, far, half) = (WALL + 0.02, -70.0, HALF_GAUGE + 0.12);
            scar.sheet(1, 1, |u, v| {
                let at = Vec3::new(x + half * (2.0 * u - 1.0), 0.022, near + (far - near) * v);
                (at, [at.x, at.z])
            });
        }
        let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
        let yard = scar.spawn(scene, kit.setts, "late-scar", still);
        let ground = [0, 1].map(|track| {
            let mut earth = Parts::new();
            open(&mut earth, TRACKS[track], (TORN[track] + BEFORE, WALL - 0.05));
            earth.spawn(scene, kit.earth, "late-ground", still)
        });
        Self {
            rails,
            ties,
            paving,
            rubble: Rubble::new(scene, kit),
            yard,
            ground,
            torn: Shared::new(None),
        }
    }

    /// Its meshes, which are there while the rails have left the ground.
    pub fn nodes(&self) -> Vec<NodeId> {
        let mut all = self.rubble.nodes();
        all.extend([self.rails, self.ties, self.paving, self.yard]);
        all.extend(self.ground);
        all
    }

    /// Those that carry the car.
    pub fn tracks(&self) -> [NodeId; 2] {
        [self.rails, self.ties]
    }

    /// Draws them `t` seconds after the car let go of them, when the `tear` has run so far.
    pub fn draw(&self, scene: &mut Scene, tear: Tear, t: f32) {
        if t > 0.0 {
            if let Some(mesh) = scene.instanced_mesh_mut(self.paving) {
                mesh.refit_matrices(|index, matrix| *matrix = paving(index, t));
            }
            self.rubble.draw(scene, tear, t);
        }
        // They come to rest when it has run out at the far end.
        if self.torn.borrow().is_some_and(|was| was == tear) {
            return;
        }
        self.torn.replace(Some(tear));
        for (node, tie) in [(self.rails, false), (self.ties, true)] {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.refit_matrices(|index, matrix| {
                    let (track, s) = (index / PIECES, index % PIECES);
                    let (from, long) = span(s);
                    let there = !tie || long > 0.5 || s % 2 == 0;
                    let size = if tie { Vec3::ONE } else { Vec3::new(1.0, 1.0, long) };
                    let scale = Mat4::from_scale(size * if there { 1.0 } else { 0.0 });
                    *matrix = path::piece(track, (from, long), tear) * scale;
                });
            }
        }
    }
}

/// The middle of the ground under the car.
pub const UNDER: Vec3 = Vec3::new(TRACKS[1], -0.40, TRAM_Z);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_piece_of_the_yard_is_inside_out() {
        let mesh = slab(9, 0.26).mesh();
        let mut holds = 0.0;
        for three in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(mesh.vertices[three[i] as usize].pos));
            holds += a.dot(b.cross(c)) / 6.0;
        }
        assert!(holds > 0.05, "{holds}");
    }

    #[test]
    fn the_yard_lies_still_and_then_never_comes_down_again() {
        for index in 0..PAVING {
            let at = |t: f32| paving(index, t).w_axis.truncate();
            assert!((at(0.0).y + 0.03).abs() < 1e-3, "{index}: {}", at(0.0));
            for t in [30.0, 60.0, 200.0, 900.0] {
                assert!(at(t).y > 0.5, "{index} at {t}: {}", at(t));
                assert!(at(t).z < WALL - 1.0, "{index} at {t}");
            }
        }
    }
}
