//! Bathrobes with nobody in them: everybody the player has been, on any wall, in this room and in every one that is
//! to be seen through its arches, and the player's own sleeve.

use std::f32::consts::PI;

use relic::core::color::{hex_rgb, srgb_to_linear};
use relic::prelude::*;

use super::row::Rooms;
use crate::interact::kit::{Parts, plain};
use crate::zones::guests::robe::{self, SHOULDER, SLEEVE};
use crate::zones::yous::finale::AT_LAST;

/// Most robes in this room, and in all the others.
const MOST: usize = AT_LAST + 8;
const OTHERS: usize = 800;
/// From how far off they are made of fewer corners, in metres.
const ACROSS: f32 = 5.0;
const FAR: f32 = 14.0;
/// Up to how many of them throw shadows. Of a crowd nobody looks for them.
const FEW: usize = 8;

/// One robe and how it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure {
    /// Its feet.
    pub at: Vec3,
    /// Its own upright frame, looking along `-Z`, in the room.
    pub turn: Quat,
    /// How far it has walked, in metres, and whether it does so now, `0.0..=1.0`.
    pub walked: f32,
    pub walks: f32,
    /// Where its hands are, right and left, in its own frame.
    pub hands: [Vec3; 2],
    /// How far it has turned round to look at somebody, in radians.
    pub looks: f32,
    /// Its colour, sRGB, and how large it is.
    pub colour: u32,
    pub size: f32,
    /// Whether it is the player's own: they do not see themselves in the room they are in.
    pub own: bool,
    /// It hangs on a hook: flat, narrow, and without slippers.
    pub limp: bool,
    /// How dark the floor is under it, `0.0..=1.0`: of a crowd nobody throws a real shadow.
    pub shade: f32,
}

/// Hands that hang.
pub const HANGS: [Vec3; 2] = [Vec3::new(0.27, 0.80, -0.05), Vec3::new(-0.27, 0.80, -0.05)];

impl Figure {
    /// Somebody who stands there and does nothing.
    pub fn new(at: Vec3, turn: Quat, colour: u32) -> Self {
        Self {
            at,
            turn,
            walked: 0.0,
            walks: 0.0,
            hands: HANGS,
            looks: 0.0,
            colour,
            size: 1.0,
            own: false,
            limp: false,
            shade: 0.0,
        }
    }

    /// A place in the room in its own frame.
    pub fn own(&self, at: Vec3) -> Vec3 {
        self.turn.inverse() * (at - self.at)
    }
}

/// Where everything of one robe is.
#[derive(Clone, Copy)]
struct Hangs {
    body: Mat4,
    /// Right and left: the upper half of a sleeve, the lower one, the cuff, the slipper.
    limbs: [[Mat4; 4]; 2],
    colour: [f32; 3],
    own: bool,
    shade: Mat4,
}

/// Bodies, collars, sleeves and slippers, one mesh each.
struct Rail {
    body: NodeId,
    trim: NodeId,
    limbs: [NodeId; 4],
}

/// Everybody in this room, with the player's own sleeve, and everybody in the others.
pub struct Robes {
    here: Rail,
    there: Rail,
    spots: NodeId,
    hang: Vec<Hangs>,
}

/// Where whoever is not there is: too small to be seen.
const NOWHERE: Mat4 = Mat4::from_cols_array(&[
    1e-4, 0.0, 0.0, 0.0, 0.0, 1e-4, 0.0, 0.0, 0.0, 0.0, 1e-4, 0.0, 0.0, -40.0, 0.0, 1.0,
]);

/// Half a sleeve from one place to another.
fn along(from: Vec3, to: Vec3) -> Mat4 {
    let way = to - from;
    let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::NEG_Y));
    let long = way.length().max(1e-3);
    Mat4::from_scale_rotation_translation(Vec3::new(1.0, long, 1.0), turn, from)
}

/// The elbow of an arm from `shoulder` to `hand`: it hangs down and a little outwards.
fn elbow(shoulder: Vec3, hand: Vec3) -> Vec3 {
    let (a, b) = SLEEVE;
    let way = hand - shoulder;
    let far = way.length().clamp(0.05, 4.0);
    let along = way / far;
    if far >= a + b {
        return shoulder + way * (a / (a + b));
    }
    let k = ((far * far + a * a - b * b) / (2.0 * far)).clamp(-a, a);
    let off = (a * a - k * k).max(0.0).sqrt();
    let falls = Vec3::new(shoulder.x.signum() * 0.35, -1.0, 0.25);
    let out = (falls - along * falls.dot(along)).normalize_or(Vec3::Z);
    shoulder + along * k + out * off
}

impl Hangs {
    fn of(figure: &Figure) -> Self {
        let step = figure.walked * 4.2;
        let (swing, bob) = (
            step.sin() * 0.035 * figure.walks,
            (step * 2.0).cos().abs() * 0.03 * figure.walks,
        );
        // Cloth leans back a little when its wearer hurries.
        let lean = Quat::from_rotation_y(figure.looks)
            * Quat::from_rotation_z(swing)
            * Quat::from_rotation_x(-0.05 * figure.walks);
        let stands =
            Mat4::from_scale_rotation_translation(Vec3::splat(figure.size), figure.turn, figure.at);
        let mut body = stands * Mat4::from_rotation_translation(lean, Vec3::Y * bob);
        if figure.limp {
            body *= Mat4::from_scale(Vec3::new(0.62, 1.0, 0.42));
        }
        let limbs = [1.0_f32, -1.0].map(|side| {
            let k = usize::from(side < 0.0);
            let shoulder = SHOULDER * Vec3::new(side, 1.0, 1.0);
            let mut hand = figure.hands[k];
            if (hand - HANGS[k]).length_squared() < 1e-4 {
                hand.z += step.sin() * side * 0.16 * figure.walks;
            } else {
                hand = Quat::from_rotation_y(-figure.looks) * hand;
            }
            let elbow = elbow(shoulder, hand);
            let turn = Quat::from_rotation_arc(Vec3::Y, (hand - elbow).normalize_or(Vec3::NEG_Y));
            let walk = (step + if side > 0.0 { 0.0 } else { PI }).sin();
            let slipper = Vec3::new(
                0.085 * side,
                (walk * 0.08 * figure.walks).max(0.0),
                -0.01 - walk * 0.2 * figure.walks,
            );
            let feet = Quat::from_rotation_y(figure.looks * 0.7);
            let slipper = feet * slipper;
            let toes = feet
                * Quat::from_rotation_y(-0.10 * side)
                * Quat::from_rotation_x((-walk * 0.35 * figure.walks).min(0.0));
            [
                body * along(shoulder, elbow),
                body * along(elbow, hand),
                body * Mat4::from_rotation_translation(turn, hand),
                if figure.limp {
                    NOWHERE
                } else {
                    stands * Mat4::from_rotation_translation(toes, slipper)
                },
            ]
        });
        Self {
            body,
            limbs,
            colour: srgb_to_linear(hex_rgb(figure.colour)),
            own: figure.own,
            // What is seen in the water is not where it is, and has no floor.
            shade: if figure.shade > 0.02 && figure.size == 1.0 {
                stands
                    * Mat4::from_scale_rotation_translation(
                        Vec3::new(figure.shade, 1.0, figure.shade),
                        Quat::IDENTITY,
                        Vec3::Y * OVER,
                    )
            } else {
                NOWHERE
            },
        }
    }
}

const WHITE: u32 = 0xf4_f0_e6;
/// The soft dark spot under somebody: how large it is, how dark in its middle, and how far over the floor it lies.
const SPOT: Vec2 = Vec2::new(0.86, 0.72);
const DARK: f32 = 0.55;
const OVER: f32 = 0.008;

/// One such spot, darkest in its middle and gone at its edge.
fn spot(works: &mut super::Works<'_>) -> NodeId {
    const TEXELS: u32 = 64;
    let texels = (0..TEXELS * TEXELS)
        .flat_map(|i| {
            let to = |k: u32| (k as f32 + 0.5) / TEXELS as f32 * 2.0 - 1.0;
            let off = Vec2::new(to(i % TEXELS), to(i / TEXELS)).length().min(1.0);
            let soft = (1.0 - off * off).powi(2);
            [255, 255, 255, (soft * 255.0) as u8]
        })
        .collect::<Vec<u8>>();
    let map = works
        .scene
        .add_texture(Texture2D::from_rgba8(TEXELS, TEXELS, texels));
    let mut card = Parts::new();
    card.card(
        Vec3::ZERO,
        Vec3::X * SPOT.x,
        Vec3::NEG_Z * SPOT.y,
        [0.0, 0.0, 1.0, 1.0],
    );
    let dark = plain(0x18_20_2c, 1.0, 0.0)
        .with_albedo_map(map)
        .with_opacity(DARK)
        .with_blend_mode(BlendMode::Alpha)
        .with_rim(0.0);
    let mesh = InstancedMesh::new(Geometry::custom(card.mesh()), dark, MOST)
        .with_name("robe-spot")
        .with_pickable(false)
        .with_cast_shadow(false)
        .with_frustum_culled(true);
    works.crowd(mesh)
}

impl Rail {
    /// For `count` robes in the cuts of `cuts`, each from its distance on.
    fn new(
        works: &mut super::Works<'_>,
        cloth: StandardMaterial,
        cuts: &[(f32, &robe::Robe)],
        count: usize,
    ) -> Option<Self> {
        let ((_, first), rest) = cuts.split_first()?;
        let mut add = |of: fn(&robe::Robe) -> &Geometry, hex: u32, each: usize, name: &str| {
            let material = cloth.with_color_hex(hex);
            let mut mesh = InstancedMesh::new(of(first).clone(), material, count * each + 1)
                .with_name(name)
                .with_pickable(false)
                .with_cast_shadow(false)
                .with_frustum_culled(true);
            for (far, cut) in rest {
                mesh.push_lod_level(*far, of(cut).clone());
            }
            works.crowd(mesh)
        };
        Some(Self {
            body: add(|cut| &cut.body, 0xff_ff_ff, 1, "robe"),
            trim: add(|cut| &cut.trim, WHITE, 1, "robe-trim"),
            limbs: [
                add(|cut| &cut.upper, 0xff_ff_ff, 2, "robe-sleeve"),
                add(|cut| &cut.fore, 0xff_ff_ff, 2, "robe-sleeve"),
                add(|cut| &cut.cuff, WHITE, 2, "robe-cuff"),
                add(|cut| &cut.slipper, WHITE, 2, "robe-slipper"),
            ],
        })
    }

    /// Draws `count` of them. `who` says who hangs where, and `sleeve` is the player's own.
    fn show<'a>(
        &self,
        scene: &mut Scene,
        count: usize,
        shades: bool,
        sleeve: Option<([Vec3; 2], u32)>,
        who: impl Fn(usize) -> Option<(Mat4, &'a Hangs)>,
    ) {
        for (node, tinted) in [(self.body, true), (self.trim, false)] {
            let Some(mesh) = scene.instanced_mesh_mut(node) else {
                continue;
            };
            mesh.cast_shadow = shades;
            mesh.set_instance_count(count.max(1));
            mesh.refit_matrices(|i, m| *m = who(i).map_or(NOWHERE, |(room, one)| room * one.body));
            if tinted {
                for i in 0..count {
                    if let Some((_, one)) = who(i) {
                        mesh.set_color_at(i, one.colour);
                    }
                }
            }
        }
        for (k, node) in self.limbs.iter().enumerate() {
            let Some(mesh) = scene.instanced_mesh_mut(*node) else {
                continue;
            };
            mesh.cast_shadow = shades;
            mesh.set_instance_count(1 + count * 2);
            mesh.refit_matrices(|i, m| {
                *m = match i.checked_sub(1) {
                    None => sleeve.map_or(NOWHERE, |(arm, _)| own(k, arm)),
                    Some(i) => who(i / 2).map_or(NOWHERE, |(room, one)| room * one.limbs[i % 2][k]),
                };
            });
            if k < 2 {
                if let Some((_, hex)) = sleeve {
                    mesh.set_color_at(0, srgb_to_linear(hex_rgb(hex)));
                }
                for i in 0..count * 2 {
                    if let Some((_, one)) = who(i / 2) {
                        mesh.set_color_at(1 + i, one.colour);
                    }
                }
            }
        }
    }
}

/// The player's own arm from elbow to hand: the lower half of a sleeve and its cuff.
fn own(limb: usize, [elbow, hand]: [Vec3; 2]) -> Mat4 {
    match limb {
        1 => along(elbow, hand),
        2 => {
            let way = (hand - elbow).normalize_or(Vec3::Z);
            Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, way), hand)
        }
        _ => NOWHERE,
    }
}

impl Robes {
    /// All of them under the room, of `cloth`.
    pub fn new(works: &mut super::Works<'_>, cloth: StandardMaterial) -> Option<Self> {
        let [near, across, far] = robe::robes();
        let here = [(0.0, &near), (ACROSS, &across), (FAR, &far)];
        let there = [(0.0, &across), (FAR, &far)];
        Some(Self {
            here: Rail::new(works, cloth, &here, MOST)?,
            there: Rail::new(works, cloth, &there, OTHERS)?,
            spots: spot(works),
            hang: Vec::with_capacity(MOST),
        })
    }

    /// Draws `all` in this room and in every one of `rooms`, and the player's own sleeve from elbow to hand.
    pub fn show(
        &mut self,
        scene: &mut Scene,
        all: &[Figure],
        sleeve: ([Vec3; 2], u32),
        rooms: Option<&Rooms>,
    ) {
        self.hang.clear();
        self.hang.extend(all.iter().take(MOST).map(Hangs::of));
        let hang = &self.hang;
        let each = hang.len();
        self.here.show(scene, each, each <= FEW, Some(sleeve), |i| {
            Some((Mat4::IDENTITY, hang.get(i).filter(|one| !one.own)?))
        });
        let crowd = self.hang.iter().any(|one| one.shade != NOWHERE);
        scene.set_visible(self.spots, crowd);
        if let Some(mesh) = scene.instanced_mesh_mut(self.spots).filter(|_| crowd) {
            mesh.set_instance_count(each.max(1));
            mesh.refit_matrices(|i, m| *m = hang.get(i).map_or(NOWHERE, |one| one.shade));
        }
        // Of many there are not so many rooms full.
        let rooms = rooms.map_or(&[][..], |rooms| rooms.for_robes(each, OTHERS));
        self.there
            .show(scene, each * rooms.len(), false, None, |i| {
                Some((*rooms.get(i / each.max(1))?, hang.get(i % each.max(1))?))
            });
    }
}
