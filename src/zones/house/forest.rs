//! The forest on the screen does not keep to the screen: nearest to it the house's columns are
//! birches from half their height up, further back only the bark has started, and where whole
//! blocks of seats are missing a meadow stands in their place. The house takes it as it comes: every
//! tree has a brass collar with its name on it, and somebody has hung lamps in the branches.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::cinema::{self, hash, shash, sheet};

/// What the forest is made of.
#[derive(Clone, Copy, Debug)]
pub struct Looks {
    bark: StandardMaterial,
    fringe: StandardMaterial,
    leaves: StandardMaterial,
    poppies: StandardMaterial,
    /// Brass, for what the house puts round a tree.
    collar: StandardMaterial,
}

impl Looks {
    /// Loads it; the collars are of `brass`.
    pub fn load(
        ctx: &mut BuildCtx<'_>,
        scene: &mut Scene,
        brass: StandardMaterial,
    ) -> BuildResult<Self> {
        let bark = ctx.material(scene, "bark", 0.8)?.with_rim(0.0);
        let cut = |map: TextureId, through: u32| {
            StandardMaterial::from_hex(0xffffff)
                .with_rim(0.0)
                .with_roughness(0.7)
                .with_albedo_map(map)
                .with_alpha_cutoff(0.42)
                .with_alpha_to_coverage(true)
                .with_translucency(0.4, through)
                .with_double_sided(true)
        };
        let fringe = ctx.texture(scene, "bark_fringe.png", TexKind::Color)?;
        let twigs = ctx.texture(scene, "twigs.png", TexKind::Color)?;
        let poppies = ctx.texture(scene, "poppies.png", TexKind::Color)?;
        Ok(Self {
            bark,
            fringe: bark_flakes(fringe),
            leaves: cut(twigs, 0xc8dc70),
            poppies: cut(poppies, 0xff6a4a),
            collar: brass,
        })
    }
}

impl Looks {
    /// So many flowers of `kind`, one of the four in the picture, a metre high on their feet.
    pub fn flowers(&self, scene: &mut Scene, kind: usize, count: usize) -> NodeId {
        let mut flower = Parts::new();
        let part = kind as f32 * 0.25;
        for turn in [0.0, FRAC_PI_2] {
            flower.card(
                Vec3::Y * 0.5,
                Quat::from_rotation_y(turn) * Vec3::X * 0.5,
                Vec3::Y,
                [part, 0.0, part + 0.25, 1.0],
            );
        }
        scene.add_instanced_mesh(
            InstancedMesh::new(Geometry::custom(flower.mesh()), self.poppies, count)
                .with_name("poppies")
                .with_cast_shadow(false)
                .with_frustum_culled(false),
        )
    }
}

/// Bark that has only started to grow: flakes of it, the thinner the further down.
fn bark_flakes(map: TextureId) -> StandardMaterial {
    StandardMaterial::from_hex(0xffffff)
        .with_rim(0.0)
        .with_roughness(0.8)
        .with_albedo_map(map)
        .with_alpha_cutoff(0.5)
        .with_alpha_to_coverage(true)
}

/// The columns along the walls: which of them has turned, and how far.
const TURNED: [(f32, f32); 3] = [(-6.6, 1.0), (-3.4, 0.72), (-0.2, 0.3)];
/// Half the width of the house.
const WALL: f32 = 7.0;
/// Where the ceiling is, for the leaves.
const CEILING: f32 = 8.4;

/// The height where a column's plaster has all become bark, and where it starts to.
///
/// All but the foremost keep their lamps, so theirs begins above those.
fn seam(turned: f32) -> (f32, f32) {
    if turned > 0.9 {
        // It starts over the foot of the column.
        (3.3, 2.5)
    } else {
        // Kept clear above the Art Deco wall sconces (whose tops reach ~3.85..4.15 m).
        (5.95 - 0.65 * turned, 4.9 - 0.45 * turned)
    }
}

/// The middle of the trunk that leaves the column at `z` on the side of `sign`, at height `y`.
fn stem(sign: f32, z: f32, turned: f32, y: f32) -> Vec3 {
    let k = ((y - seam(turned).1) / (CEILING - seam(turned).1)).clamp(0.0, 1.0);
    let free = k * k * (3.0 - 2.0 * k);
    let sway = ((y * 0.9 + z).sin() * 0.07 + (y * 2.1 + z * 3.0).sin() * 0.02) * free;
    Vec3::new(
        sign * (WALL - 0.08 - (0.55 + 0.7 * turned) * free * turned + sway),
        y,
        z - (0.35 * turned * free + sway),
    )
}

/// Height of the stretch in which flakes of bark become a whole skin.
const FRINGE: f32 = 1.7;

/// The skin of a column that turns into a tree: the reeded profile of its shaft below, a round and
/// crooked trunk above, and no edge between them. With `fringe`, the lowest stretch of it, where
/// the bark has only started.
fn trunk(sign: f32, z: f32, turned: f32, fringe: bool) -> MeshData {
    let (whole, start) = seam(turned);
    let seed = (z * 10.0) as u32 ^ u32::from(sign > 0.0);
    sheet(44, if fringe { 26 } else { 52 }, move |u, v| {
        let angle = (u - 0.5) * TAU;
        let base = start - 0.5;
        let y = if fringe {
            base + FRINGE * v
        } else {
            base + FRINGE - 0.01 + (CEILING - base - FRINGE) * v
        };
        let k = ((y - start) / (whole - start + 0.9)).clamp(0.0, 1.0);
        let round = k * k * (3.0 - 2.0 * k);
        let (sin, cos) = angle.sin_cos();
        // The shaft: 72 cm wide, 15 cm proud, with five reeds.
        let across = 0.365 * sin.signum() * sin.abs().powf(0.45);
        let reed = 0.05 * (across / 0.125 * std::f32::consts::PI).cos().abs();
        let proud = if cos > 0.0 {
            0.075 + (0.09 + reed) * cos.powf(0.22)
        } else {
            0.04 * cos
        };
        let thin = 0.27 - 0.1 * ((y - whole) / (CEILING - whole)).clamp(0.0, 1.0);
        let knots = 1.0
            + 0.035 * (y * 5.0 + angle * 2.0).sin()
            + 0.02 * (y * 11.0 - angle * 3.0).sin()
            + 0.012 * hash(seed, (y * 9.0) as u32);
        let trunk = Vec2::new(sin, cos) * thin * knots;
        let mut at = Vec2::new(across, proud).lerp(trunk + Vec2::Y * 0.1, round);
        at *= if fringe { 1.022 } else { 1.02 };
        let mid = stem(sign, z, turned, y);
        let point = mid + Vec3::new(-sign * at.y, 0.0, sign * at.x);
        let uv = if fringe {
            [u * 1.6, 1.0 - v]
        } else {
            [u * 1.9, -y]
        };
        (point, uv)
    })
}

/// A limb from `from` to `to`, bending up on its way, as a chain of points.
fn limb(from: Vec3, to: Vec3, up: f32) -> Vec<Vec3> {
    (0..=8_u8)
        .map(|k| {
            let k = f32::from(k) / 8.0;
            from.lerp(to, k) + Vec3::Y * (up * (k * (1.0 - k) * 4.0))
        })
        .collect()
}

/// Hangs a spray of leaves with its stalk at `at`.
fn spray(leaves: &mut Parts, at: Vec3, size: f32, seed: u32) {
    let yaw = hash(seed, 21) * TAU;
    for turn in [0.0, FRAC_PI_2 * 1.1] {
        let turn =
            Quat::from_rotation_y(yaw + turn) * Quat::from_rotation_x(shash(seed, 22) * 0.35);
        let up = turn * Vec3::Y * size;
        leaves.card(
            at - up * 0.47,
            turn * Vec3::X * size,
            up,
            [0.0, 0.0, 1.0, 1.0],
        );
    }
}

/// Builds the trees. They are there only in the film.
pub fn trees(scene: &mut Scene, looks: &Looks, stuff: &Stuff) -> Vec<NodeId> {
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mut wood = Parts::new();
    let mut flakes = Parts::new();
    let mut leaves = Parts::new();
    for side in [-1.0_f32, 1.0] {
        for (k, (z, turned)) in TURNED.into_iter().enumerate() {
            wood.add(&trunk(side, z, turned, false), Mat4::IDENTITY);
            flakes.add(&trunk(side, z, turned, true), Mat4::IDENTITY);
            let seed = k as u32 * 40 + if side > 0.0 { 400 } else { 0 };
            let limbs = (8.0 * turned) as u32 + 1;
            for n in 0..limbs {
                let id = seed + n;
                let y = seam(turned).0 + 0.5 + (6.9 - seam(turned).0) * hash(id, 1);
                let from = stem(side, z, turned, y);
                let reach = (0.7 + 1.5 * hash(id, 2)) * (0.45 + 0.55 * turned);
                let way = Vec3::new(-side * (0.35 + 0.65 * hash(id, 3)), 0.0, shash(id, 4));
                let to = (from + way.normalize_or(Vec3::X) * reach + Vec3::Y * 0.7).min(Vec3::new(
                    9.0,
                    CEILING + 0.2,
                    9.0,
                ));
                let points = limb(from, to, 0.12);
                wood.bent(&points, 0.018 + 0.016 * hash(id, 5), 7);
                for (m, at) in points.iter().enumerate().skip(3) {
                    let id = id * 16 + m as u32;
                    if hash(id, 6) < 0.85 {
                        spray(&mut leaves, *at, 0.55 + 0.45 * hash(id, 7), id);
                    }
                }
            }
        }
    }
    let mut nodes = keep(scene, looks, stuff);
    let wood = wood.spawn(scene, looks.bark, "birches", origin);
    let leaves = leaves.spawn(scene, looks.leaves, "birch-leaves", origin);
    let flakes = flakes.spawn(scene, looks.fringe, "birch-flakes", origin);
    nodes.extend([wood, flakes, leaves]);
    nodes
}

/// What the house has done about its trees: a collar round every column where the bark begins, a
/// plate with a name on it, and a string of lamps from branch to branch.
fn keep(scene: &mut Scene, looks: &Looks, stuff: &Stuff) -> Vec<NodeId> {
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let (mut brass, mut cord, mut lamps) = (Parts::new(), Parts::new(), Parts::new());
    for side in [-1.0_f32, 1.0] {
        for (z, turned) in TURNED {
            let y = seam(turned).1 - 0.36;
            let wall = side * WALL;
            // Round the three sides of the column that there are.
            let half = Vec2::new(0.245, 0.402);
            let corners = [
                Vec3::new(wall, y, z - half.y),
                Vec3::new(wall - side * half.x, y, z - half.y),
                Vec3::new(wall - side * half.x, y, z + half.y),
                Vec3::new(wall, y, z + half.y),
            ];
            for (up, r) in [(-0.045, 0.012), (0.0, 0.02), (0.045, 0.012)] {
                for pair in corners.windows(2) {
                    let up = Vec3::Y * up;
                    brass.rod(pair[0] + up, pair[1] + up, r, 10);
                }
                for corner in &corners[1..3] {
                    brass.egg(Vec3::splat(r), *corner + Vec3::Y * up, Quat::IDENTITY);
                }
            }
            // Stepped brass botanical nameplate with a raised bezel border and four corner rivets.
            let plate = Vec3::new(wall - side * (half.x + 0.022), y, z);
            brass
                .block(Vec3::new(0.014, 0.145, 0.24), 0.004, plate, Quat::IDENTITY)
                .cuboid(
                    Vec3::new(0.018, 0.115, 0.21),
                    plate - Vec3::X * (side * 0.004),
                    Quat::IDENTITY,
                );
            for dy in [-0.046_f32, 0.046] {
                for dz in [-0.092_f32, 0.092] {
                    brass.bead(
                        0.0055,
                        plate + Vec3::new(-side * 0.011, dy, dz),
                        Quat::IDENTITY,
                    );
                }
            }
        }
        // From the first tree to the second and on to the third.
        let mut hooks: Vec<Vec3> = (TURNED.iter())
            .map(|(z, turned)| stem(side, *z, *turned, 6.1) - Vec3::X * (side * 0.24))
            .collect();
        hooks.insert(0, Vec3::new(side * 5.5, 6.5, -9.0));
        for pair in hooks.windows(2) {
            let sag = 0.55;
            let points: Vec<Vec3> = (0..=16_u8)
                .map(|k| {
                    let k = f32::from(k) / 16.0;
                    pair[0].lerp(pair[1], k) - Vec3::Y * (sag * 4.0 * k * (1.0 - k))
                })
                .collect();
            cord.bent(&points, 0.007, 5);
            for at in points.iter().skip(1).step_by(3) {
                cord.rod(*at, *at - Vec3::Y * 0.046, 0.012, 8);
                brass.turned(
                    &[
                        (0.012, -0.042),
                        (0.019, -0.046),
                        (0.019, -0.062),
                        (0.014, -0.066),
                    ],
                    10,
                    *at,
                    Quat::IDENTITY,
                );
                lamps.egg(
                    Vec3::new(0.034, 0.045, 0.034),
                    *at - Vec3::Y * 0.09,
                    Quat::IDENTITY,
                );
            }
        }
    }
    let lamp = StandardMaterial::from_hex(0xffe2b0)
        .with_rim(0.0)
        .with_emissive(5.0);
    let lamps = lamps.spawn(scene, lamp, "tree-lamps", origin);
    if let Some(mut node) = scene.node_mut_by_id(lamps) {
        node.set_cast_shadow(false);
    }
    vec![
        brass.spawn(scene, looks.collar, "tree-collars", origin),
        cord.spawn(scene, stuff.matt(0x2a2622), "tree-cord", origin),
        lamps,
    ]
}

/// The meadow where the seats are missing.
#[derive(Clone, Debug)]
pub struct Meadow {
    /// Its nodes: one for each of the four flowers in the picture.
    pub nodes: Vec<NodeId>,
    stalks: Vec<Vec<Stalk>>,
}

/// One flower.
#[derive(Clone, Copy, Debug)]
struct Stalk {
    foot: Vec3,
    yaw: f32,
    size: f32,
}

impl Meadow {
    /// Plants it.
    pub fn build(scene: &mut Scene, looks: &Looks) -> Self {
        let mut stalks = vec![Vec::new(); 4];
        for (n, (middle, half)) in cinema::seats::cleared().into_iter().enumerate() {
            for k in 0..46_u32 {
                let id = n as u32 * 64 + k;
                let x = middle.x + shash(id, 31) * half.x;
                let z = middle.z + shash(id, 32) * half.y * 1.2;
                let kind = (hash(id, 33) * 3.99) as usize;
                stalks[kind].push(Stalk {
                    foot: Vec3::new(x, cinema::floor_y(z), z),
                    yaw: hash(id, 34) * TAU,
                    size: 0.42 + 0.3 * hash(id, 35),
                });
            }
        }
        let nodes = (stalks.iter().enumerate())
            .map(|(kind, stalks)| looks.flowers(scene, kind, stalks.len()))
            .collect();
        let meadow = Self { nodes, stalks };
        meadow.draw(scene, 0.0, |_| 0.0);
        meadow
    }

    /// Draws it swaying at `time`. `bloom` says how much a flower at a place has grown because
    /// there is colour, `0.0..=1.0`.
    pub fn draw(&self, scene: &mut Scene, time: f32, bloom: impl Fn(Vec3) -> f32) {
        for (node, stalks) in self.nodes.iter().zip(&self.stalks) {
            let Some(mesh) = scene.instanced_mesh_mut(*node) else {
                continue;
            };
            mesh.refit_matrices(|index, matrix| {
                let Some(stalk) = stalks.get(index) else {
                    return;
                };
                let grown = 0.62 + 0.5 * bloom(stalk.foot);
                let sway = (time * 0.8 + stalk.foot.x * 1.3 + stalk.yaw).sin() * 0.06;
                let turn = Quat::from_rotation_z(sway) * Quat::from_rotation_y(stalk.yaw);
                *matrix = Mat4::from_scale_rotation_translation(
                    Vec3::splat(stalk.size * grown),
                    turn,
                    stalk.foot,
                );
            });
        }
    }
}
