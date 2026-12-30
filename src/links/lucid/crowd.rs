//! Bathrobes with nobody in them, as the rides to and from the Other Yous have them: a crowd that is drawn in a
//! few instanced meshes, each robe wherever its [`Figure`] says.

use relic::core::color::{hex_rgb, srgb_to_linear};
use relic::prelude::*;

use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::guests::robe::{self, Robe, SHOULDER, SLEEVE};

/// What they come in: pink, green and blue.
pub const WEARS: [u32; 3] = [0xf0_7a_9c, 0x46_b9_8a, 0x4f_86_e0];
/// Hands that hang, right and left.
pub const HANGS: [Vec3; 2] = [Vec3::new(0.27, 0.80, -0.05), Vec3::new(-0.27, 0.80, -0.05)];

/// One of them: its feet, its own upright frame looking along `-Z`, and its hands, right and left.
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub at: Vec3,
    pub turn: Quat,
    pub hands: [Vec3; 2],
    /// How much air there is in it, `0.0..=1.0`.
    pub full: f32,
}

/// Which way somebody looks who goes `on` and stands `up`.
pub fn stands(on: Vec3, up: Vec3) -> Quat {
    let right = on.cross(up).normalize_or(Vec3::X);
    Quat::from_mat3(&relic::glam::Mat3::from_cols(right, up, right.cross(up)))
}

/// What takes the colour of whoever wears it.
const WORN: u32 = 0xff_ff_ff;
/// The collars, belts and cuffs.
const WHITE: u32 = 0xf4_f0_e6;
/// Slippers have been on many floors.
const SLIPPERS: u32 = 0xd0_c0_a4;
/// From how far off they are made of fewer corners, in metres.
const ACROSS: f32 = 5.0;
const FAR: f32 = 14.0;

/// Where whoever is not there is: too small to be seen.
const NOWHERE: Mat4 = Mat4::from_cols_array(&[
    1e-4, 0.0, 0.0, 0.0, 0.0, 1e-4, 0.0, 0.0, 0.0, 0.0, 1e-4, 0.0, 0.0, 900.0, 0.0, 1.0,
]);

/// The turn that takes `Y` along `way`.
fn towards(way: Vec3) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::NEG_Y))
}

/// Half a sleeve from one place to another.
fn half(from: Vec3, to: Vec3) -> Mat4 {
    let long = Vec3::new(1.0, from.distance(to).max(1e-3), 1.0);
    Mat4::from_scale_rotation_translation(long, towards(to - from), from)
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
    let falls = Vec3::new(shoulder.x.signum() * 0.35, -1.0, 0.25);
    let out = (falls - along * falls.dot(along)).normalize_or(Vec3::Z);
    shoulder + along * k + out * (a * a - k * k).max(0.0).sqrt()
}

/// The pieces of an arm: the upper half of its sleeve, the lower one, and the cuff.
fn arm(shoulder: Vec3, elbow: Vec3, hand: Vec3) -> [Mat4; 3] {
    [
        half(shoulder, elbow),
        half(elbow, hand),
        Mat4::from_rotation_translation(towards(hand - elbow), hand),
    ]
}

/// Limb `k` of `one` on one `side`: the pieces of its arm, and its slipper.
fn limb(one: &Figure, k: usize, side: f32) -> Mat4 {
    let stands = Mat4::from_rotation_translation(one.turn, one.at);
    if k == 3 {
        let toes = Quat::from_rotation_y(-0.10 * side);
        return stands * Mat4::from_rotation_translation(toes, Vec3::new(0.085 * side, 0.0, -0.01));
    }
    let hand = one.hands[usize::from(side < 0.0)];
    // A raised arm takes its shoulder along, or one sees it from inside the collar.
    let raised = ((hand.y - 1.0) / 0.6).clamp(0.0, 1.0);
    let wide = 1.0 + 0.10 * one.full + 0.18 * raised;
    let shoulder = SHOULDER * Vec3::new(side * wide, 1.0, 1.0);
    stands * arm(shoulder, elbow(shoulder, hand), hand)[k]
}

/// Everybody, as the meshes that show them: bodies, collars with belts, and the limbs of [`limb`], of which the
/// last is the rider's own.
pub struct Crowd {
    bodies: [NodeId; 2],
    limbs: [NodeId; 4],
}

impl Crowd {
    /// As many as `wears` has colours, and the rider's own sleeve in the colour `own`. They are of the towelling of
    /// the Other Yous, with some light through it.
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        wears: &[u32],
        own: u32,
    ) -> BuildResult<Self> {
        let loops = ctx.assets.texture("yous/terry.png", TexKind::Data)?;
        let loops = register(scene, &loops);
        let cloth = robe::towelling(scene, loops).with_translucency(0.6, 0xffffff);
        let cuts = robe::robes();
        let mut add = |of: fn(&Robe) -> &Geometry, hex: u32, each: usize, name: &str| {
            let (cloth, tinted) = (cloth.with_color_hex(hex), hex == WORN);
            let many = wears.len() * each + usize::from(each == 2);
            let mut mesh = InstancedMesh::new(of(&cuts[0]).clone(), cloth, many)
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false);
            mesh.push_lod_level(ACROSS, of(&cuts[1]).clone());
            mesh.push_lod_level(FAR, of(&cuts[2]).clone());
            if tinted {
                for i in 0..many {
                    let hex = wears.get(i / each).copied().unwrap_or(own);
                    mesh.set_color_at(i, srgb_to_linear(hex_rgb(hex)));
                }
            }
            scene.add_instanced_mesh(mesh)
        };
        Ok(Self {
            bodies: [
                add(|cut| &cut.body, WORN, 1, "lucid-robes"),
                add(|cut| &cut.trim, WHITE, 1, "lucid-collars"),
            ],
            limbs: [
                add(|cut| &cut.upper, WORN, 2, "lucid-sleeves"),
                add(|cut| &cut.fore, WORN, 2, "lucid-sleeves"),
                add(|cut| &cut.cuff, WHITE, 2, "lucid-cuffs"),
                add(|cut| &cut.slipper, SLIPPERS, 2, "lucid-slippers"),
            ],
        })
    }

    /// Puts them where `all` says, and the rider's own sleeve from one place to another.
    pub fn show(&self, scene: &mut Scene, all: &[Option<Figure>], own: Option<(Vec3, Vec3)>) {
        let get = |i: usize| all.get(i).and_then(Option::as_ref);
        for node in self.bodies {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.refit_matrices(|i, m| {
                    *m = get(i).map_or(NOWHERE, |one| {
                        let wide = Vec3::new(1.0 + 0.22 * one.full, 1.0, 1.0 + 0.45 * one.full);
                        Mat4::from_scale_rotation_translation(wide, one.turn, one.at)
                    });
                });
            }
        }
        let own = own.map(|(shoulder, hand)| {
            let elbow = hand + (shoulder - hand).normalize_or(Vec3::NEG_Y) * SLEEVE.1;
            arm(shoulder, elbow, hand)
        });
        for (k, node) in self.limbs.into_iter().enumerate() {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.refit_matrices(|i, m| {
                    *m = if i == all.len() * 2 {
                        (own.and_then(|arm| arm.get(k).copied())).unwrap_or(NOWHERE)
                    } else {
                        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                        get(i / 2).map_or(NOWHERE, |one| limb(one, k, side))
                    };
                });
            }
        }
    }
}
