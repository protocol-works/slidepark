//! The shed becomes the tunnel the last tram flies through. The arched windows of its long walls, which the night has
//! filled with coloured glass, lift out of the brick one pair after the other from the doors on, grow, and take their
//! places round the shed; more of them come up from beyond the doors and stand between them. Together they are the rows
//! the ride begins in (`links/late/passage.rs`), only larger, so that floor, trusses and all the walls fit in: nobody
//! can reach one, and none goes through anything one walks on. All of it turns, once in [`TURNS`] seconds.
//!
//! Before the doors its rows bend over to where the funnel begins ([`super::bloom`]).

pub mod window;

use std::f32::consts::TAU;

use relic::glam::{Mat3, Vec4};
use relic::prelude::*;

use super::super::shell::{WINDOW_HALF, WINDOW_SILL, WINDOW_SPRING};
use super::super::{HALF_L, HALF_W, WALL_T};
use super::path::{WALL, axis};
use super::state::{ease, leave};
use crate::links::late::night;
use crate::neon::{Neon, Shape, Turns};
use crate::vision::{chance, pane_colour};
use window::{APART, BODY, FOLDS, HALF, LEAVES, ROUND, SPRING};

/// Seconds for once round, as in the ride.
pub const TURNS: f32 = 84.0;
/// How much larger it is than in the ride, and where its middle is in the shed: high enough for the ridge, and low enough
/// for the edges of the floor.
const LARGER: f32 = 1.7;
const MIDDLE: Vec2 = Vec2::new(0.0, 3.6);
/// How far its panes are from the middle.
#[cfg(test)]
pub const RADIUS: f32 = ROUND * LARGER;
/// The rows: how many there are, how many of those stand before the doors, and where the first in the shed is.
pub const ROWS: usize = 6;
const BEFORE: usize = 2;
const FIRST: f32 = -15.7;
/// How far out over the hill it is on the axis of the funnel, and how far in from the wall it begins to bend.
const JOINS: f32 = 20.0;
const BENDS: f32 = 8.0;
/// When the first pair of windows leaves the walls, in seconds after the car let go, how many seconds after it each of
/// the others does, and how long one is on its way.
const GOES: f32 = 8.6;
const NEXT: f32 = 0.8;
pub const TAKES: f32 = 8.0;
/// When the last of the windows has taken its place.
pub const WHOLE: f32 = GOES + NEXT * 7.0 + TAKES;
/// Seconds before it goes in which the glass of a window has filled with colour.
const FILLS: f32 = 3.6;
/// When the others set out, and how many seconds later for every row.
const COMES: (f32, f32) = (9.4, 0.9);
/// How far a leaf stands off the glass of a window that is still in its wall: that is a hand's breadth deep in it.
const PROUD: f32 = WALL_T * 0.45 + 0.05;
/// The colours of the neon, row by row from the one that is farthest out, as in the ride.
const HUES: [f32; ROWS] = [0.41, 0.47, 0.60, 0.76, 0.93, 1.02];
/// How warm the glass is there, row by row.
const WARM: [f32; ROWS] = [0.62, 0.26, 0.05, 0.0, 0.0, 0.0];
/// How bright the panes are.
const GLOWS: f32 = 1.15;

/// When the windows go that are so far along the shed, `z`.
pub fn leaves_wall(z: f32) -> f32 {
    GOES + NEXT * ((z + HALF_L) / 5.0).floor()
}

/// How far the glass in the walls has filled with colour along the shed, for the shader of what stands in the windows:
/// the `z` up to which it has.
pub fn filled(t: f32) -> f32 {
    -HALF_L + 5.0 * (t - (GOES - FILLS)) / NEXT
}

/// The middle of the tunnel at `z` along the shed.
pub fn middle(z: f32) -> Vec3 {
    let w = WALL - z;
    MIDDLE.extend(z).lerp(axis(w), ease((w + BENDS) / (JOINS + BENDS)))
}

/// Where row `row` is, and how it is turned before it turns: its −Z goes on along the tunnel.
fn frame(row: usize) -> (Vec3, Quat) {
    let z = FIRST + APART * LARGER * (row as f32 - BEFORE as f32);
    let on = (middle(z - 2.0) - middle(z + 2.0)).normalize_or(Vec3::NEG_Z);
    let right = on.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(on);
    (middle(z), Quat::from_mat3(&Mat3::from_cols(right, up, -on)))
}

/// The car on its way out of the shed, with the tunnel closing round it.
#[derive(Clone, Copy, Debug)]
pub struct Leaving {
    /// The middle of the car on its rails, and seconds since it set out.
    pub car: Vec3,
    pub drives: f32,
    /// How far the tunnel of the ride has turned, in radians.
    pub turned: f32,
}

/// Where a row is, how it is turned but for its turning, how large it is, and how far it has turned.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    at: Vec3,
    on: Quat,
    size: f32,
    turned: f32,
}

impl Row {
    /// Row `row`, `t` seconds after the car let go: round the shed, or on the way to where the ride has it.
    fn at(row: usize, t: f32, leaving: Option<Leaving>) -> Self {
        let (at, on) = frame(row);
        let turned = t * TAU / TURNS;
        let Some(leaving) = leaving else {
            return Self { at, on, size: LARGER, turned };
        };
        let k = leave::closes(leaving.drives);
        // In the end the rows go by as slowly as they do then.
        let ahead = night::row(row) + night::PACE * (leave::THERE - leaving.drives);
        let to = leaving.car + Vec3::new(0.0, night::OVER, -ahead);
        // One window further round looks the same.
        let every = TAU / FOLDS as f32;
        let off = (leaving.turned - turned + every * 0.5).rem_euclid(every) - every * 0.5;
        Self {
            at: at.lerp(to, k),
            on: on.slerp(Quat::IDENTITY, k),
            size: LARGER + (1.0 - LARGER) * k,
            turned: turned + off * k,
        }
    }
}

/// Where a window is.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// Where its arch begins, and how it is turned: up is its Y, and its Z looks at whoever is in the shed.
    hub: Vec3,
    turn: Quat,
    /// How much larger its head is than [`window`] has it, and its body along its height.
    head: f32,
    body: f32,
    /// How far its leaves stand off it, and how large they are.
    proud: f32,
    wears: f32,
    /// How far it has got to its bay.
    there: f32,
}

impl Place {
    fn head(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::splat(self.head), self.turn, self.hub)
    }

    fn body(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(Vec3::new(self.head, self.body, self.head), self.turn, self.hub)
    }

    /// Where a leaf is that stands at `own` round it.
    fn leaf(&self, own: &Mat4) -> Mat4 {
        let at = own.w_axis;
        let high = if at.y > 0.0 { self.head } else { self.body };
        let at = Vec3::new(at.x * self.head, at.y * high, at.z * self.head + self.proud);
        let size = self.head * self.wears;
        let turned = |axis: Vec4| (self.turn * axis.truncate() * size).extend(0.0);
        Mat4::from_cols(
            turned(own.x_axis),
            turned(own.y_axis),
            turned(own.z_axis),
            (self.hub + self.turn * at).extend(1.0),
        )
    }
}

/// Bay `fold` of row `row`, `t` seconds after the car let go.
fn bay(row: usize, fold: usize, t: f32) -> Place {
    bay_of(&Row::at(row, t, None), row, fold)
}

/// Bay `fold` of `place`, which is row `row`.
fn bay_of(place: &Row, row: usize, fold: usize) -> Place {
    let turn = (fold as f32 + 0.5 * (row % 2) as f32) / FOLDS as f32 * TAU + place.turned;
    let on = place.on * Quat::from_rotation_z(turn);
    let size = place.size;
    // Its right is round the tunnel, its top is towards the end of it, and it faces the middle.
    let turn = on * Quat::from_mat3(&Mat3::from_cols(Vec3::Y, Vec3::NEG_Z, Vec3::NEG_X));
    Place {
        hub: place.at + on * Vec3::new(ROUND, 0.0, -SPRING) * size,
        turn,
        head: size,
        body: size,
        proud: 0.0,
        wears: 1.0,
        there: 1.0,
    }
}

/// The window in the wall on `side` that is `z` along the shed.
fn in_wall(z: f32, side: f32) -> Place {
    let into = Vec3::X * -side;
    Place {
        // Just behind what stands in it until then.
        hub: Vec3::new(side * (HALF_W + WALL_T * 0.45 + 0.05), WINDOW_SPRING, z),
        turn: Quat::from_mat3(&Mat3::from_cols(Vec3::Y.cross(into), Vec3::Y, into)),
        head: WINDOW_HALF / HALF.x,
        body: (WINDOW_SPRING - WINDOW_SILL) / BODY,
        proud: PROUD,
        wears: 0.0,
        there: 0.0,
    }
}

/// One window: the bay that is meant for it, and where it comes from.
#[derive(Clone, Copy, Debug)]
struct Own {
    row: usize,
    fold: usize,
    /// Where along the shed and in which wall it is built, if it is.
    built: Option<(f32, f32)>,
    from: f32,
}

impl Own {
    /// Where it is `t` seconds after the car let go.
    fn at(&self, t: f32) -> Place {
        let goal = bay(self.row, self.fold, t);
        let gone = t - self.from;
        let k = ease(gone / TAKES);
        let Some((z, side)) = self.built else {
            // Out of the night before the doors, far off at first, and closing round the shed.
            let (middle, _) = frame(self.row);
            let wide = 1.0 + 1.5 * (1.0 - k);
            let hub = middle + (goal.hub - middle) * wide + Vec3::NEG_Z * 22.0 * (1.0 - k);
            let size = LARGER * k.max(1e-3);
            return Place { hub, head: size, body: size, there: k, ..goal };
        };
        let built = in_wall(z, side);
        // Straight out of the brick first, and then on; only once it is clear of that it grows.
        let out = Vec3::X * side * 3.4 * ease(gone / 3.0);
        let on = ease((gone - 2.2) / (TAKES - 2.2));
        let turns = ease((gone - 1.2) / (TAKES - 1.2));
        let grows = ease((gone - 2.6) / (TAKES - 2.6));
        let mix = |a: f32, b: f32, k: f32| a + (b - a) * k;
        Place {
            hub: (built.hub + out).lerp(goal.hub, on),
            turn: built.turn.slerp(goal.turn, turns),
            head: mix(built.head, goal.head, grows),
            body: mix(built.body, goal.body, grows),
            proud: PROUD * (1.0 - on),
            // Its leaves have grown while it still was in the wall.
            wears: ease((gone + FILLS - 0.4) / 3.0),
            there: k,
        }
    }
}

/// All of the windows: those of the walls at `places`, each with the bay it has the shortest way to, and the others.
fn all(places: &[(f32, f32)]) -> Vec<Own> {
    let mut all: Vec<Own> = (0..ROWS)
        .flat_map(|row| (0..FOLDS).map(move |fold| (row, fold)))
        .map(|(row, fold)| {
            let from = COMES.0 + COMES.1 * (row as f32 - BEFORE as f32).abs() + 1.6 * chance((row * FOLDS + fold) as u32);
            Own { row, fold, built: None, from }
        })
        .collect();
    // The last to go choose first, or what is left for them would be on the far side of the roof.
    let mut places = places.to_vec();
    places.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)));
    for (z, side) in places {
        let from = leaves_wall(z);
        let was = in_wall(z, side).hub;
        let far = |own: &Own| bay(own.row, own.fold, from + TAKES).hub.distance(was);
        let free = all.iter_mut().filter(|own| own.built.is_none() && own.row >= BEFORE);
        if let Some(own) = free.min_by(|a, b| far(a).total_cmp(&far(b))) {
            (own.built, own.from) = (Some((z, side)), from);
        }
    }
    all
}

/// The leaves of all of them, by which window each is at, and its colour.
pub struct Leaves {
    pub all: Vec<(usize, Mat4)>,
    pub colours: Vec<[f32; 3]>,
}

pub struct Tunnel {
    windows: Vec<Own>,
    /// Where they are now.
    pub places: Vec<Place>,
    iron: [NodeId; 2],
    panes: [NodeId; 2],
    ribs: NodeId,
    /// The neon in the arches of each row, which has a clock of its own, and when all of the row is there.
    neon: Vec<(Neon, NodeId, f32)>,
}

impl Tunnel {
    /// Builds it round the shed whose windows are at `places`. The bars are of `iron`.
    pub fn new(scene: &mut Scene, iron: StandardMaterial, places: &[(f32, f32)]) -> (Self, Leaves) {
        let windows = all(places);
        let count = windows.len();
        let mut many = |mesh: MeshData, look: StandardMaterial, name: &str| {
            let mesh = InstancedMesh::new(Geometry::custom(mesh), look, count)
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_reflect_in_mirrors(false);
            let node = scene.add_instanced_mesh(mesh);
            scene.set_visible(node, false);
            node
        };
        let bars = window::iron().map(|part| many(part.mesh(), iron, "late-tunnel-iron"));
        let ribs = many(window::ribs().mesh(), iron, "late-tunnel-ribs");
        let picture = crate::assets::register(scene, &window::leaded());
        let glass = StandardMaterial::new([0.30; 3], 0.0, 0.22)
            .with_albedo_map(picture)
            .with_emissive_map(picture)
            .with_alpha_cutoff(0.5)
            .with_cutout_mip_coverage(true)
            .with_double_sided(true)
            .with_rim(0.2);
        let panes = window::panes().map(|part| {
            let mut mesh = InstancedMesh::new(Geometry::custom(part.mesh()), glass, count)
                .with_name("late-tunnel-panes")
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_reflect_in_mirrors(true);
            for (index, own) in windows.iter().enumerate() {
                let warm = Vec3::ONE.lerp(Vec3::new(1.55, 0.86, 0.40), WARM[own.row]);
                mesh.set_color_at(index, (warm * (0.70 + 0.45 * chance(index as u32 + 90))).to_array());
            }
            let node = scene.add_instanced_mesh(mesh);
            scene.set_visible(node, false);
            node
        });
        let neon = (0..ROWS)
            .map(|row| {
                let shape = arches(row);
                let still = Turns { round: Vec3::Z, seconds: f32::MAX };
                let mut neon = Neon::default();
                let node = neon.hang(scene, &shape, 0.045 * LARGER, Transform::default(), still);
                if let Some(tubes) = scene.lines_mut(node) {
                    tubes.blend_mode = BlendMode::Additive;
                    tubes.depth_write = false;
                }
                scene.set_visible(node, false);
                let last = (windows.iter()).filter(|own| own.row == row).map(|own| own.from).fold(0.0, f32::max);
                (neon, node, last + TAKES)
            })
            .collect();
        let leaves = Leaves {
            all: (0..count).flat_map(|k| window::leaves(k as u32).map(move |leaf| (k, leaf))).collect(),
            colours: (0..count * LEAVES)
                .map(|index| {
                    let row = windows[index / LEAVES].row;
                    let index = index as u32;
                    let night = [0.16, 0.92, 0.72, 0.05][(chance(index + 7) * 3.99) as usize];
                    let autumn = 0.30 + 0.16 * chance(index + 9);
                    let hue = if chance(index + 11) < WARM[row] { autumn } else { night };
                    pane_colour(hue, 5000 + index)
                })
                .collect(),
        };
        let places = windows.iter().map(|own| own.at(0.0)).collect();
        (Self { windows, places, iron: bars, panes, ribs, neon }, leaves)
    }

    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        let rows = self.neon.iter().map(|(_, node, _)| *node);
        self.iron.into_iter().chain(self.panes).chain([self.ribs]).chain(rows)
    }

    /// Everything that has to be out of sight when it is another year.
    pub fn hide(&self, scene: &mut Scene) {
        for node in self.nodes() {
            scene.set_visible(node, false);
        }
    }

    /// Where leaf `own` of window `which` is now.
    pub fn leaf(&self, (which, own): &(usize, Mat4)) -> Mat4 {
        self.places.get(*which).map_or(Mat4::ZERO, |place| place.leaf(own))
    }

    /// Draws it `t` seconds after the car let go.
    pub fn draw(&mut self, scene: &mut Scene, t: f32, leaving: Option<Leaving>) {
        let rows: [Row; ROWS] = std::array::from_fn(|row| Row::at(row, t, leaving));
        let seen = t > GOES - FILLS - 0.6;
        for node in self.iron.into_iter().chain(self.panes) {
            scene.set_visible(node, seen);
        }
        scene.set_visible(self.ribs, t > GOES + TAKES * 0.8);
        if !seen {
            for (_, node, _) in &self.neon {
                scene.set_visible(*node, false);
            }
            return;
        }
        for (place, own) in self.places.iter_mut().zip(&self.windows) {
            *place = match leaving {
                Some(_) => bay_of(&rows[own.row], own.row, own.fold),
                None => own.at(t),
            };
        }
        for nodes in [self.iron, self.panes] {
            for (piece, node) in nodes.into_iter().enumerate() {
                if let Some(mesh) = scene.instanced_mesh_mut(node) {
                    mesh.refit_matrices(|index, matrix| {
                        if let Some(place) = self.places.get(index) {
                            *matrix = if piece == 0 { place.head() } else { place.body() };
                        }
                    });
                }
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.ribs) {
            mesh.refit_matrices(|index, matrix| {
                if let (Some(place), Some(own)) = (self.places.get(index), self.windows.get(index)) {
                    let row = &rows[own.row];
                    let bay = bay_of(row, own.row, own.fold);
                    let grown = ease((place.there - 0.86) / 0.14).max(1e-3);
                    let size = Vec3::splat(row.size * grown);
                    *matrix = Mat4::from_scale_rotation_translation(size, bay.turn, bay.hub)
                        * Mat4::from_translation(Vec3::NEG_Y * SPRING);
                }
            });
        }
        for node in self.panes {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.material.emissive = GLOWS * ease((t - GOES + FILLS + 0.6) / 4.0);
            }
        }
        for (row, (neon, node, from)) in self.neon.iter_mut().enumerate() {
            let lit = ease((t - *from + 1.0) / 3.0);
            scene.set_visible(*node, lit > 0.0);
            neon.run(scene, t, 0.85 * lit);
            let row = rows[row];
            if let Some(place) = scene.transform_mut(*node) {
                (place.position, place.rotation) = (row.at, row.on * Quat::from_rotation_z(row.turned));
                place.scale = Vec3::splat(row.size / LARGER);
            }
        }
    }
}

/// The neon in every second arch of row `row`, round the middle of that.
fn arches(row: usize) -> Shape {
    let mut shape = Shape::default();
    let (at, on) = frame(row);
    for fold in (row % 2..FOLDS).step_by(2) {
        let bay = bay(row, fold, 0.0);
        let points: Vec<Vec3> = (window::arch(0.17, 28).into_iter())
            .map(|p| on.inverse() * (bay.hub + bay.turn * (p.extend(0.12) * LARGER) - at))
            .collect();
        shape.tube(&points, HUES[row], HUES[row] + 0.12);
    }
    shape
}

#[cfg(test)]
mod tests {
    use super::super::super::{EAVES, RIDGE};
    use super::*;

    fn everywhere() -> Vec<(f32, f32)> {
        let both = (0..8).flat_map(|k| [(-17.5 + 5.0 * k as f32, -1.0), (-17.5 + 5.0 * k as f32, 1.0)]);
        both.filter(|(z, side)| *side < 0.0 || *z < 15.0).collect()
    }

    /// Every corner of a window, and the middle of its foot.
    fn corners(place: &Place) -> Vec<Vec3> {
        let head = [-HALF.x, 0.0, HALF.x].map(|x| place.head().transform_point3(Vec3::new(x, HALF.x, 0.0)));
        let foot = [-HALF.x, 0.0, HALF.x].map(|x| place.body().transform_point3(Vec3::new(x, -BODY, 0.0)));
        head.into_iter().chain(foot).collect()
    }

    #[test]
    fn a_window_is_where_it_was_built_until_it_goes() {
        for own in all(&everywhere()) {
            let Some((z, side)) = own.built else { continue };
            let place = own.at(own.from);
            let feet = corners(&place);
            assert!((place.hub - Vec3::new(side * 7.32, 4.7, z)).length() < 0.05, "{}", place.hub);
            assert!((feet[4].y - WINDOW_SILL).abs() < 1e-3 && (feet[1].y - WINDOW_SPRING - WINDOW_HALF).abs() < 1e-3);
        }
    }

    /// They leave through the outside of the wall, and the shed fits into what they become.
    #[test]
    fn none_of_them_comes_into_the_shed() {
        for own in all(&everywhere()) {
            for tick in 0..400 {
                let place = own.at(tick as f32 * 0.1);
                for p in corners(&place).into_iter().chain([place.hub]) {
                    let roof = EAVES + (RIDGE - EAVES) * (1.0 - p.x.abs() / HALF_W);
                    let inside = p.x.abs() < HALF_W && p.y > -0.5 && p.y < roof && p.z.abs() < HALF_L;
                    assert!(!inside, "{own:?} at {p} after {}", tick as f32 * 0.1);
                }
            }
        }
    }

    #[test]
    fn the_shed_fits_in_with_all_its_corners() {
        for z in [-HALF_L - WALL_T, -10.0, 0.0, 10.0, HALF_L] {
            for (x, y) in [(HALF_W + WALL_T, -0.4), (-HALF_W - WALL_T, -0.4), (0.0, RIDGE + 0.3), (HALF_W, EAVES + 0.2)] {
                let off = Vec3::new(x, y, z) - middle(z);
                assert!(off.length() < RADIUS - 0.3, "{x} {y} at {z}: {}", off.length());
            }
        }
    }

    /// Its rows go on where the funnel begins, and nothing of it hurries.
    #[test]
    fn it_is_whole_before_the_way_opens() {
        let all = all(&everywhere());
        assert_eq!(all.iter().filter(|own| own.built.is_some()).count(), 15);
        for own in &all {
            assert!(own.from + TAKES <= WHOLE, "{own:?}");
            for tick in 0..300 {
                let t = tick as f32 * 0.1;
                let (a, b) = (own.at(t).hub, own.at(t + 0.1).hub);
                assert!(a.distance(b) < 0.95, "{own:?} goes {} m in a tenth at {t}", a.distance(b));
            }
        }
    }
}
