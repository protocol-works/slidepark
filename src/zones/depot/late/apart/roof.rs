//! The roof goes: once it is night its boards let go, bay after bay from the doors on, those at the ridge before
//! those at the eaves, and with them the skylights in one piece each and the purlins. They rise over the shed and
//! hang there. The trusses stay.

use relic::core::math::hash;
use relic::prelude::*;

use super::super::super::roof::{PURLINS, Roof, SKY_HALF, SKY_T, TIES, skylights, slope};
use super::super::super::{EAVES, HALF_L, HALF_W, RIDGE};
use super::Looks;
use super::cut::{self, Corner, Triangle};
use super::flock::{Bound, Flock, Loose};

/// When the first bay goes, in seconds after the car let go: it has to be night by then. And how many seconds
/// after it each of the others does.
pub const GOES: f32 = 7.6;
const NEXT: f32 = 1.25;
/// How long a bay is, and a board: two to a bay. Twelve boards lie side by side in the two metres of the picture.
const BAY: f32 = 5.0;
const BOARD: f32 = 2.5;
const WIDE: f32 = 1.0 / 6.0;
const THICK: f32 = 0.03;
/// The boards that are cut out of the picture.
const CUTS: [u32; 4] = [1, 4, 7, 10];

fn length() -> f32 {
    ((RIDGE - EAVES).powi(2) + HALF_W * HALF_W).sqrt()
}

/// The way up the slope on `side`, and the way out of the roof there.
fn lie(side: f32) -> (Vec3, Vec3) {
    let up = (slope(side, 1.0, 0.0, 0.0) - slope(side, 0.0, 0.0, 0.0)).normalize_or(Vec3::Y);
    (up, slope(side, 0.5, 0.0, 1.0) - slope(side, 0.5, 0.0, 0.0))
}

/// How something lies in the roof on `side` whose X goes up the slope and whose Y looks out of it.
fn laid(side: f32) -> Quat {
    let (up, out) = lie(side);
    let [x, y, z] = [up, out, up.cross(out)].map(|way| way.extend(0.0));
    Quat::from_mat4(&Mat4::from_cols(x, y, z, Vec3::ZERO.extend(1.0)))
}

/// When something at `z` along the shed and `t` up the slope goes.
fn leaves(z: f32, t: f32, own: f32) -> f32 {
    let bay = ((z + HALF_L) / BAY).clamp(0.0, 8.0);
    GOES + NEXT * bay + 1.5 * (1.0 - t) + 1.1 * own
}

/// Something that lay there and goes up out of the roof.
fn rises(at: Vec3, turned: Quat, (side, t): (f32, f32), nth: usize) -> Loose {
    let own = |salt: i32| hash(nth as i32 + 20_000, salt);
    let (up, out) = lie(side);
    // A few hang close over the trusses. The most go far up, and leave those bare before the stars.
    let high = if own(1) < 0.10 { 1.2 + 4.0 * own(9) } else { 13.0 + 30.0 * own(9) };
    let aside = up * -(0.5 + 6.0 * own(2)) + Vec3::Z * 5.0 * (own(3) - 0.62);
    let round = (Vec3::Z * (own(4) - 0.5) + Vec3::X * (own(5) - 0.5) + Vec3::Y * 0.2).normalize_or(Vec3::Z);
    Loose {
        at,
        turned,
        size: Vec3::ONE,
        after: Vec3::ONE,
        bound: Bound::Hangs(at + out * high + aside * (0.35 + 0.05 * high)),
        from: leaves(at.z, t, own(6)),
        pace: 1.15,
        round,
        spins: 0.05 + 0.13 * own(7),
        own: own(8),
    }
}

/// Every board, by which of the cuts it is.
fn boards() -> [Vec<Loose>; CUTS.len()] {
    let mut sorts: [Vec<Loose>; CUTS.len()] = Default::default();
    let mut nth = 0;
    let rows = (length() / WIDE).ceil() as u32;
    for side in [-1.0_f32, 1.0] {
        for row in 0..rows {
            let t = (row as f32 + 0.5) * WIDE / length();
            let lit = |z: f32| {
                skylights().any(|(own, at, _)| own == side && (at - z).abs() < 0.1) && t > SKY_T.0 && t < SKY_T.1
            };
            for bay in 0..8 {
                let middle = -HALF_L + BAY * (bay as f32 + 0.5);
                // Beside a skylight a board is only as long as there is room.
                let long = if lit(middle) { BAY * 0.5 - SKY_HALF } else { BOARD };
                for end in [-1.0_f32, 1.0] {
                    let at = slope(side, t, middle + end * (BAY - long) * 0.5, THICK * 0.5);
                    let size = Vec3::new(1.0, 1.0, long / BOARD);
                    let one = Loose { size, after: size, ..rises(at, laid(side), (side, t), nth) };
                    let cut = (0..CUTS.len()).min_by_key(|cut| CUTS[*cut].abs_diff(row % 12)).unwrap_or(0);
                    sorts[cut].push(one);
                    nth += 1;
                }
            }
        }
    }
    sorts
}

/// Board `cut` of the picture.
fn board(cut: u32) -> MeshData {
    cut::block(Vec3::new(WIDE, THICK, BOARD), |face, u, v| match face {
        // Above and below `u` goes across it.
        2 | 3 => [v * BOARD / 2.0, (cut as f32 + u) / 12.0],
        4 | 5 => [u * BOARD / 2.0, (cut as f32 + 0.4 + 0.2 * v) / 12.0],
        _ => [0.02 * u, (cut as f32 + 0.4 + 0.2 * v) / 12.0],
    })
}

/// The pieces of the purlins and the ties, a bay long each, and the braces.
fn beams() -> Vec<Loose> {
    let mut all = Vec::new();
    let mut nth = 5000;
    let mut add = |from: Vec3, to: Vec3, size: Vec2, place: (f32, f32)| {
        let turned = Quat::from_rotation_arc(Vec3::Z, (to - from).normalize_or(Vec3::Z));
        let size = size.extend(from.distance(to));
        let one = rises((from + to) * 0.5, turned, place, nth);
        // They go when the boards over them have gone.
        all.push(Loose { size, after: size, from: one.from + 1.6, ..one });
        nth += 1;
    };
    for bay in 0..8 {
        let (z0, z1) = (-HALF_L + BAY * bay as f32, -HALF_L + BAY * (bay + 1) as f32);
        for side in [-1.0_f32, 1.0] {
            for t in PURLINS {
                add(slope(side, t, z0, -0.1), slope(side, t, z1, -0.1), Vec2::new(0.07, 0.2), (side, t));
            }
            if matches!(bay, 1 | 6) {
                let brace = Vec2::splat(0.028);
                add(slope(side, 0.04, z0, -0.24), slope(side, 0.96, z1, -0.24), brace, (side, 0.5));
                add(slope(side, 0.96, z0, -0.24), slope(side, 0.04, z1, -0.24), brace, (side, 0.5));
            }
        }
        for x in TIES {
            let y = EAVES - 0.15;
            add(Vec3::new(x, y, z0), Vec3::new(x, y, z1), Vec2::splat(0.06), (1.0, 0.1));
        }
    }
    all
}

/// The timbers of one skylight, lifted out of the mesh of all of them, round its own middle.
fn skylight(scene: &Scene, frames: &[NodeId]) -> Vec<Triangle> {
    const LIKE: (f32, f32) = (1.0, 2.5);
    let middle = slope(LIKE.0, sky_middle(), LIKE.1, 0.05);
    let back = laid(LIKE.0).inverse();
    (frames.iter())
        .flat_map(|node| cut::triangles(scene, *node))
        .filter(|one| {
            let (low, high) = cut::reach(one);
            low.x > 0.0 && low.z > LIKE.1 - BAY * 0.5 && high.z < LIKE.1 + BAY * 0.5
        })
        .map(|one| {
            one.map(|corner| {
                let (at, out) = (back * (corner.at - middle), back * corner.out);
                Corner { at, out, ..corner }
            })
        })
        .collect()
}

fn sky_middle() -> f32 {
    (SKY_T.0 + SKY_T.1) * 0.5
}

/// The roof, and what becomes of it.
pub struct Lid {
    /// What it was built of, and the trusses alone.
    built: NodeId,
    /// The timbers of the skylights, which break the light that falls in.
    frames: Vec<NodeId>,
    trusses: Vec<NodeId>,
    pieces: Vec<Flock>,
    /// What hangs from the trusses.
    pub hung: Vec<NodeId>,
}

impl Lid {
    pub fn new(scene: &mut Scene, (group, roof): (NodeId, Roof), looks: &Looks) -> Self {
        // What runs from truss to truss goes; the rest of the iron stays as it is.
        let trusses: Vec<Triangle> = (roof.steel.iter())
            .flat_map(|node| cut::triangles(scene, *node))
            .filter(|one| {
                let (low, high) = cut::reach(one);
                high.z - low.z < 1.0 && high.z.abs() < HALF_L - 1.0
            })
            .collect();
        let timbers = cut::meshes(&skylight(scene, &roof.frames));
        let trusses = (cut::meshes(&trusses).into_iter())
            .map(|mesh| {
                let mesh = Mesh::new(Geometry::custom(mesh), looks.steel)
                    .with_name("late-trusses")
                    .with_cast_shadow(false)
                    .with_reflect_in_mirrors(false)
                    .with_pickable(false);
                let node = scene.add(mesh);
                scene.set_visible(node, false);
                node
            })
            .collect();
        let mut pieces: Vec<Flock> = (boards().into_iter().zip(CUTS))
            .map(|(all, cut)| Flock::new(scene, "late-boards", (board(cut), looks.boards), all, 0.18))
            .collect();
        let beam = cut::block(Vec3::ONE, |_, u, v| [u * 0.2, v * 2.0]);
        pieces.push(Flock::new(scene, "late-beams", (beam, looks.steel), beams(), 0.1));
        let lights = |sheeted: bool| {
            (skylights().enumerate())
                .filter(|(_, light)| light.2 || !sheeted)
                .map(|(nth, (side, z, _))| {
                    let at = slope(side, sky_middle(), z, if sheeted { 0.16 } else { 0.05 });
                    let one = rises(at, laid(side), (side, sky_middle()), 9000 + nth);
                    // The sheets lie on the timbers, and leave first.
                    let from = one.from + if sheeted { 0.0 } else { 0.8 };
                    Loose { from, ..one }
                })
                .collect::<Vec<_>>()
        };
        for mesh in timbers {
            pieces.push(Flock::new(scene, "late-skylights", (mesh, looks.timber), lights(false), 0.0));
        }
        let size = Vec3::new((SKY_T.1 - SKY_T.0 + 0.08) * length(), 0.012, SKY_HALF * 2.0 + 0.12);
        let sheet = cut::block(size, |_, u, v| [v * size.z, u * size.x]);
        pieces.push(Flock::new(scene, "late-sheets", (sheet, looks.sheets), lights(true), 0.0));
        let frames = roof.frames.clone();
        let built: Vec<NodeId> = ([roof.panes, roof.frames, roof.deck, roof.steel].into_iter()).flatten().collect();
        cut::gathered(scene, group, &built);
        Self {
            built: group,
            frames,
            trusses,
            pieces,
            hung: roof.hung,
        }
    }

    /// Shows it as it is `t` seconds after the car let go.
    pub fn draw(&self, scene: &mut Scene, t: Option<f32>) {
        let apart = t.is_some_and(|t| t >= GOES);
        scene.set_visible(self.built, !apart);
        // In 1988 the sun falls between their bars, and not in one broad band.
        for node in &self.frames {
            if let Some(mesh) = scene.mesh_mut(*node) {
                mesh.cast_shadow = t.is_some();
            }
        }
        for node in &self.trusses {
            scene.set_visible(*node, apart);
        }
        for flock in &self.pieces {
            scene.set_visible(flock.node, apart);
            if let Some(t) = t.filter(|_| apart) {
                flock.draw(scene, t);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_of_the_roof_comes_down() {
        for one in boards().iter().flatten().chain(&beams()) {
            let mut was = one.place(GOES).w_axis.truncate();
            assert!((was - one.at).length() < 1e-3);
            for tenth in 0..600 {
                let at = one.place(GOES + tenth as f32 * 0.1).w_axis.truncate();
                assert!(at.y > 7.3, "{at}");
                assert!((at - was).length() < 0.12, "{} m in a tenth", (at - was).length());
                was = at;
            }
        }
    }

    #[test]
    fn the_boards_cover_the_roof() {
        let covers: f32 = boards().iter().flatten().map(|one| one.size.z * BOARD * WIDE).sum();
        let holes = skylights().count() as f32 * 2.0 * SKY_HALF * (SKY_T.1 - SKY_T.0) * length();
        let all = 2.0 * length() * HALF_L * 2.0;
        assert!((covers + holes - all).abs() < 0.04 * all, "{covers} + {holes} of {all}");
    }

    #[test]
    fn it_is_open_over_the_doors_first() {
        let (near, far) = (leaves(-18.0, 0.5, 0.5), leaves(18.0, 0.5, 0.5));
        assert!(far - near > 8.0 && near < GOES + 3.0);
    }
}
