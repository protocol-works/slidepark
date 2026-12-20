//! The whale put together: its bones in the scene, its skin and wrapping bound to them, and the
//! hook that swims it.

use std::cell::RefCell;
use std::rc::Rc;

use relic::prelude::*;

use super::body::{self, Skinned};
use super::errand::Swimmer;
use super::lids;
use super::swim::{self, BONES, ENDS, LINKS, Pose, SPINE};
use super::wrap;
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;
use crate::zone::{BuildCtx, BuildResult};

/// The whale in the scene.
pub struct Beast {
    bones: Vec<NodeId>,
    ends: Vec<NodeId>,
    /// How she swims, shared with the puzzle: it calls her, and she brings what she carries.
    pub swimmer: Rc<RefCell<Swimmer>>,
    /// Her bones, for whatever else is drawn on them.
    pub skeleton: Skeleton,
}

/// The body, as one skin.
pub fn hide() -> Skinned {
    let mut skin = Skinned::default();
    skin.add(body::hull(false), |p| swim::along(p.z / body::LENGTH + 0.5));
    skin
}

/// The whale's shape in a twelfth of the triangles, all of it just under the skin: this is what
/// throws the shadow.
pub fn core() -> Skinned {
    let mut skin = Skinned::default();
    skin.add(body::hull(true), |p| swim::along(p.z / body::LENGTH + 0.5));
    fins(&mut skin, true);
    skin
}

/// Adds the flippers, the flukes and the back fin.
fn fins(skin: &mut Skinned, core: bool) {
    let mirrored = |mesh: &MeshData| {
        let mut mesh = mesh.clone();
        for v in &mut mesh.vertices {
            v.pos[0] = -v.pos[0];
            v.normal[0] = -v.normal[0];
        }
        for tri in mesh.indices.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
        mesh
    };
    let flipper = body::flipper(core);
    skin.add(mirrored(&flipper), swim::flipper);
    skin.add(flipper, swim::flipper);
    let fluke = body::fluke(core);
    skin.add(mirrored(&fluke), swim::fluke);
    skin.add(fluke, swim::fluke);
    skin.add(body::back_fin(core), |p| {
        swim::along(p.z / body::LENGTH + 0.5)
    });
}

/// The fins, the knobs and the collars: the rest of what is moulded in gelcoat.
pub fn limbs() -> Skinned {
    let mut skin = Skinned::default();
    fins(&mut skin, false);
    for side in [-1.0, 1.0] {
        skin.add(body::lids(side), |p| swim::along(p.z / body::LENGTH + 0.5));
    }
    lids::lids(&mut skin);
    for (s, mesh) in body::knobs() {
        skin.add(mesh, |_| swim::along(s));
    }
    let (collars, _) = wrap::collars();
    if let Some(mesh) = collars.mesh {
        skin.add(mesh, |p| swim::along(p.z / body::LENGTH + 0.5));
    }
    skin
}

/// The two eyeballs.
pub fn eyes() -> Skinned {
    let mut skin = Skinned::default();
    for (bone, side) in [(swim::EYES, 1.0), (swim::EYES + 1, -1.0)] {
        let mut ball = Parts::new();
        let (at, out) = body::eye(side);
        // The painted pupil lies level, along the whale.
        let along = (Vec3::Z - out * out.z).normalize_or(Vec3::Z);
        let turn = Quat::from_mat3(&relic::core::glam::Mat3::from_cols(
            out.cross(along).cross(out),
            out.cross(along),
            out,
        ));
        ball.egg(
            Vec3::new(0.066, 0.058, 0.046) * body::GROWN,
            at - out * (0.012 * body::GROWN),
            turn,
        );
        skin.add(ball.mesh(), |_| {
            ([bone as u16, 0, 0, 0], [1.0, 0.0, 0.0, 0.0])
        });
    }
    skin
}

/// What the whale and its wrapping are made of.
#[derive(Clone, Copy)]
pub struct Skins {
    /// The plates in its mouth.
    pub baleen: StandardMaterial,
    /// Painted gelcoat.
    pub gelcoat: StandardMaterial,
    /// The painted eye.
    pub eye: StandardMaterial,
    /// Clear film.
    pub film: StandardMaterial,
    /// Orange webbing.
    pub webbing: StandardMaterial,
    /// Zinc-plated steel.
    pub zinc: StandardMaterial,
    /// Packing foam.
    pub foam: StandardMaterial,
    /// Cardboard.
    pub card: StandardMaterial,
    /// Pallet wood.
    pub pallet: StandardMaterial,
    /// The sheet of stickers.
    pub stickers: StandardMaterial,
    /// The gelcoat as it left the mould.
    pub clean: StandardMaterial,
}

/// Loads them.
pub fn skins(ctx: &mut BuildCtx<'_>, scene: &mut Scene, stuff: &Stuff) -> BuildResult<Skins> {
    let film = ctx.texture(scene, "film.webp", TexKind::Color)?;
    let film_bumps = ctx
        .assets
        .normal_from_height("whale/film_height.jpg", 2.6)?;
    let film_bumps = crate::assets::register(scene, &film_bumps);
    let web = ctx.texture(scene, "webbing.jpg", TexKind::Color)?;
    let sheet = ctx.texture(scene, "stickers.webp", TexKind::Color)?;
    let eye = ctx.texture(scene, "eye.jpg", TexKind::Color)?;
    let beads = ctx
        .assets
        .normal_from_height("whale/screed_height.jpg", 1.5)?;
    let beads = crate::assets::register(scene, &beads);
    let plain = |hex: u32, rough: f32| {
        StandardMaterial::from_hex(hex)
            .with_roughness(rough)
            .with_metallic(0.0)
            .with_rim(0.0)
    };
    let new = ctx.texture(scene, "gelnew_albedo.jpg", TexKind::Color)?;
    let plates = ctx.texture(scene, "baleen_albedo.jpg", TexKind::Color)?;
    let combs = ctx.texture(scene, "baleen_normal.png", TexKind::Data)?;
    Ok(Skins {
        baleen: plain(0xffffff, 0.55)
            .with_albedo_map(plates)
            .with_normal_map(combs)
            .with_double_sided(true),
        clean: plain(0xffffff, 0.30)
            .with_albedo_map(new)
            .with_clearcoat(0.8, 0.10),
        gelcoat: ctx
            .material(scene, "gelcoat", 1.0)?
            .with_metallic(0.0)
            .with_rim(0.0)
            .with_normal_scale(0.55)
            .with_clearcoat(0.30, 0.28),
        eye: plain(0xffffff, 0.22)
            .with_albedo_map(eye)
            .with_clearcoat(1.0, 0.06),
        film: plain(0xffffff, 0.24)
            .with_albedo_map(film)
            .with_normal_map(film_bumps)
            .with_normal_scale(1.0)
            .transparent(1.0)
            .with_double_sided(true),
        webbing: plain(0xffffff, 0.82)
            .with_albedo_map(web)
            .with_double_sided(true),
        zinc: stuff.metal(0xb4b2a6, 0.46).with_rim(0.0),
        // Any steeper, and its beads light up white on the sides the sun just misses.
        foam: plain(0xd9d6cc, 0.92)
            .with_normal_map(beads)
            .with_normal_scale(0.10)
            .with_uv_scale(5.0, 5.0),
        card: ctx
            .material(scene, "card", 0.4)?
            .with_normal_scale(0.22)
            .with_rim(0.0)
            .with_double_sided(true),
        pallet: ctx
            .material(scene, "sawn", 0.72)?
            .with_color_hex(0xe8d2ae)
            .with_rim(0.0),
        stickers: plain(0xffffff, 0.45)
            .with_albedo_map(sheet)
            .with_alpha_cutoff(0.5)
            .with_double_sided(true),
    })
}

impl Beast {
    /// Her head, her heart and her tail: what stirs the air as she goes by.
    pub fn stirs(&self) -> [NodeId; 3] {
        [2, 7, 14].map(|k| self.bones[k])
    }

    /// Adds the whale to `scene`. Nothing of it is baked: it is never in the same place.
    pub fn new(scene: &mut Scene, skins: &Skins) -> Self {
        let mut group = |name: &str| scene.add_group(name, Transform::IDENTITY);
        let bones: Vec<NodeId> = (0..BONES).map(|_| group("whale-bone")).collect();
        let ends: Vec<NodeId> = (0..ENDS * LINKS).map(|_| group("whale-end")).collect();
        let back = |p: Vec3| Mat4::from_translation(-p);
        let body = Skeleton::new(
            bones.clone(),
            (0..BONES).map(|b| back(swim::bind(b))).collect(),
        );
        let loose = (0..ENDS * LINKS)
            .map(|k| back(Vec3::Z * (swim::LOOSE[k / LINKS].link * (k % LINKS) as f32)));
        let loose = Skeleton::new(ends.clone(), loose.collect());

        let mut baleen = Skinned::default();
        for mesh in body::baleen() {
            baleen.add(mesh, |p| swim::along(p.z / body::LENGTH + 0.5));
        }
        let mut pallet = Skinned::default();
        pallet.add(wrap::pallet(), |_| {
            ([swim::PALLET as u16, 0, 0, 0], [1.0, 0.0, 0.0, 0.0])
        });
        // Their bolts go with the rest of the steel.
        let mut steel = wrap::ironwork();
        if let Some(bolts) = wrap::collars().1.mesh {
            steel.add(bolts, |p| swim::along(p.z / body::LENGTH + 0.5));
        }
        let parts = [
            ("whale-core", core(), &body, skins.clean, true),
            ("whale", hide(), &body, skins.gelcoat, false),
            ("whale-fins", limbs(), &body, skins.gelcoat, false),
            ("whale-eyes", eyes(), &body, skins.eye, false),
            ("whale-baleen", baleen, &body, skins.baleen, false),
            (
                "whale-stickers",
                wrap::stickers(),
                &body,
                skins.stickers,
                false,
            ),
            ("whale-foam", wrap::foam(), &body, skins.foam, false),
            ("whale-card", wrap::card(), &body, skins.card, false),
            ("whale-straps", wrap::straps(), &body, skins.webbing, false),
            ("whale-tails", wrap::tails(), &loose, skins.webbing, false),
            ("whale-pallet", pallet, &body, skins.pallet, true),
            ("whale-steel", steel, &body, skins.zinc, false),
            ("whale-cables", wrap::cables(), &loose, skins.zinc, false),
            ("whale-film", wrap::film(), &body, skins.film, false),
            (
                "whale-streamers",
                wrap::streamers(),
                &loose,
                skins.film,
                false,
            ),
        ];
        for (name, skin, skeleton, material, shadow) in parts {
            let Some(mesh) = skin.mesh else { continue };
            scene.add_skinned_mesh(
                SkinnedMesh::new(mesh, skin.bones, skin.weights, skeleton.clone(), material)
                    .with_name(name)
                    .with_cast_shadow(shadow)
                    .with_pickable(false),
            );
        }
        let beast = Self {
            bones,
            ends,
            swimmer: Rc::default(),
            skeleton: body,
        };
        beast.place(scene, 0.0, 0.0, None);
        beast
    }

    /// Puts every bone where it is at `time`, and returns where that is. `greet` is how far she is
    /// through an answering roll, and `seen` whoever she may be looking at.
    pub fn place(&self, scene: &mut Scene, time: f32, greet: f32, seen: Option<Vec3>) -> Pose {
        let (now, mut pose) = self.swimmer.borrow_mut().drawn(time, greet);
        if let Some(seen) = seen {
            pose.look(seen, 0.35 + 0.65 * now.calm);
        }
        let ends = pose.ends.iter().flatten();
        let nodes = self.bones.iter().chain(&self.ends);
        for (node, at) in nodes.zip(pose.bones.iter().chain(ends)) {
            if let Some(t) = scene.transform_mut(*node) {
                t.position = at.position;
                t.rotation = at.rotation;
            }
        }
        pose
    }
}

const _: () = assert!(SPINE < 64 && BONES < 64 && ENDS * LINKS <= 64);
