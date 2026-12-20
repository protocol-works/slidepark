//! Enamel signs. All their lettering is on one picture, drawn twice: as it was, and after forty
//! years of damp.

use relic::prelude::*;

use super::{Set, geo};
use crate::assets::TexKind;
use crate::interact::kit::{self, Parts};
use crate::interact::spec::Pose3;
use crate::zone::BuildResult;

/// A sign's place on the picture: left, top, width and height in 1024ths.
#[derive(Clone, Copy)]
pub(super) struct Sign([f32; 4]);

pub(super) const INLET: Sign = Sign([0.0, 0.0, 512.0, 128.0]);
pub(super) const OUTLET: Sign = Sign([512.0, 0.0, 512.0, 128.0]);
pub(super) const BOATS: Sign = Sign([0.0, 128.0, 512.0, 640.0]);
pub(super) const MIND: Sign = Sign([512.0, 128.0, 512.0, 170.0]);
pub(super) const RING: Sign = Sign([512.0, 298.0, 512.0, 170.0]);
pub(super) const HOLD: Sign = Sign([512.0, 468.0, 512.0, 300.0]);
pub(super) const LEVEL: Sign = Sign([0.0, 768.0, 512.0, 128.0]);
pub(super) const WAY_OUT: Sign = Sign([512.0, 768.0, 512.0, 128.0]);
pub(super) const NUMBER: Sign = Sign([0.0, 896.0, 512.0, 128.0]);
pub(super) const KEEPER: Sign = Sign([512.0, 896.0, 512.0, 128.0]);

/// The face of `sign`, `wide` metres across, slightly domed, and the plate behind it.
pub(super) fn plate(sign: Sign, wide: f32) -> (MeshData, MeshData) {
    let [x, y, w, h] = sign.0;
    let tall = wide * h / w;
    let mut face = geo::empty();
    geo::patch(&mut face, (12, 8), |a, b| {
        let (u, v) = (a * 2.0 - 1.0, b * 2.0 - 1.0);
        let dome = 0.006 * (1.0 - u.powi(4)).max(0.0).sqrt() * (1.0 - v.powi(4)).max(0.0).sqrt();
        (
            Vec3::new(u * wide * 0.5, -v * tall * 0.5, 0.004 + dome),
            Vec3::new(u.powi(5) * 0.35, -v.powi(5) * 0.35, 1.0).normalize(),
            [
                (x + 4.0 + a * (w - 8.0)) / 1024.0,
                (y + 4.0 + b * (h - 8.0)) / 1024.0,
            ],
        )
    });
    let mut back = Parts::new();
    back.block(
        Vec3::new(wide + 0.004, tall + 0.004, 0.006),
        0.002,
        Vec3::Z * 0.0005,
        Quat::IDENTITY,
    );
    for s in [-1.0, 1.0] {
        for t in [-1.0, 1.0] {
            back.turned(
                &[(0.007, 0.0), (0.0055, 0.0035), (0.0, 0.0045)],
                10,
                Vec3::new(s * (wide * 0.5 - 0.022), t * (tall * 0.5 - 0.022), 0.0065),
                Quat::from_rotation_arc(Vec3::Y, Vec3::Z),
            );
        }
    }
    (face, back.mesh())
}

/// The enamel itself, `"now"` or `"then"`.
pub(super) fn enamel(set: &mut Set<'_, '_>, when: &str) -> BuildResult<StandardMaterial> {
    let map = set.ctx.texture(
        &mut set.scene,
        &format!("signs{when}_albedo.jpg"),
        TexKind::Color,
    )?;
    let mut paint = StandardMaterial::new([1.0; 3], 0.0, 0.3)
        .with_albedo_map(map)
        .with_rim(0.0)
        .with_clearcoat(0.6, 0.15);
    if when == "now" {
        let rough = set
            .ctx
            .texture(&mut set.scene, "signsnow_roughness.jpg", TexKind::Data)?;
        paint = paint
            .with_roughness(1.0)
            .with_roughness_map(rough)
            .with_clearcoat(0.0, 0.5);
    }
    Ok(paint)
}

/// Puts `sign` up at `at`, facing `out`, worn today and new then.
pub(super) fn put(
    set: &mut Set<'_, '_>,
    sign: Sign,
    at: Vec3,
    out: Vec3,
    wide: f32,
) -> BuildResult<()> {
    let turn = Quat::from_rotation_arc(Vec3::Z, out);
    let (face, back) = plate(sign, wide);
    let mut nodes = Vec::new();
    for when in ["now", "then"] {
        let paint = enamel(set, when)?;
        let node = set.detail(face.clone(), paint, &format!("{when}-sign"));
        set.scene.set_visible(node, when == "now");
        nodes.push(node);
    }
    nodes.push(set.detail(back, set.mats.iron, "sign-back"));
    for node in nodes {
        if let Some(t) = set.scene.transform_mut(node) {
            t.position = at;
            t.rotation = turn;
        }
    }
    Ok(())
}

/// The boatman's notice as it hung there in 1988, in letters that can be read from the nave: its
/// enamel.
pub(super) fn notice(set: &mut Set<'_, '_>) -> BuildResult<StandardMaterial> {
    let map = (set.ctx).texture(&mut set.scene, "notice_albedo.jpg", TexKind::Color)?;
    Ok(StandardMaterial::new([1.0; 3], 0.0, 0.42)
        .with_albedo_map(map)
        .with_rim(0.0))
}

/// The boatmen's tag as it is today: chipped, but still the one the goggles show.
pub(super) fn tag(set: &mut Set<'_, '_>) -> BuildResult<StandardMaterial> {
    let map = (set.ctx).texture(&mut set.scene, "tag_albedo.jpg", TexKind::Color)?;
    Ok(StandardMaterial::new([1.0; 3], 0.0, 0.5)
        .with_albedo_map(map)
        .with_rim(0.0))
}

/// Hangs the notice in the place of [`BOATS`] at `at`, which faces `+X`. It is seen through the
/// goggles only.
pub(super) fn hang(scene: &mut Scene, enamel: StandardMaterial, at: Vec3, wide: f32) {
    for node in kit::find(scene, "then-sign") {
        if scene.world_position(node).distance(at) < 0.01 {
            scene.remove_node(node);
        }
    }
    let (mut face, _) = plate(BOATS, wide);
    let [x, y, w, h] = BOATS.0.map(|v| v / 1024.0);
    for vertex in &mut face.vertices {
        let [u, v] = vertex.uv;
        vertex.uv = [(u - x) / w, (v - y) / h];
    }
    let node = scene.add(
        Mesh::new(Geometry::custom(face), enamel)
            .with_name("then-notice")
            .with_position(at)
            .with_rotation(Quat::from_rotation_arc(Vec3::Z, Vec3::X))
            .with_cast_shadow(false),
    );
    scene.set_visible(node, false);
}

/// The boatmen's tag of the gauge on the pier face at `face`, which faces `out`, as it is today.
/// Its screws have rusted through, and it has fallen: up, from whichever band it hung at, until
/// the pier's head stopped it.
pub(super) fn fallen(scene: &mut Scene, paint: StandardMaterial, face: Vec3, out: Vec3) {
    /// Where the head of the pier begins, and how the tag has come to lie under it.
    const HEAD: f32 = super::SPRING - 0.252;
    const ASKEW: f32 = 0.62;
    const WIDE: f32 = 0.3;
    let (mut tag, mut back) = plate(LEVEL, WIDE);
    let [x, y, w, h] = LEVEL.0.map(|v| v / 1024.0);
    for vertex in &mut tag.vertices {
        let [u, v] = vertex.uv;
        vertex.uv = [(u - x) / w, (v - y) / h];
    }
    for vertex in &mut back.vertices {
        // Its edges are as its lowest corner is: rust.
        vertex.uv = [0.985, 0.96];
    }
    let first = tag.vertices.len() as u16;
    tag.vertices.append(&mut back.vertices);
    tag.indices.extend(back.indices.iter().map(|k| k + first));
    let half = Vec2::new(WIDE, WIDE * 0.25) * 0.5;
    let tall = half.x * ASKEW.sin() + half.y * ASKEW.cos();
    let at = face.with_y(HEAD - tall) + Vec3::Y.cross(out) * 0.285 + out * 0.026;
    let turn = Quat::from_rotation_arc(Vec3::Z, out)
        * Quat::from_rotation_x(0.07)
        * Quat::from_rotation_z(ASKEW);
    scene.add(
        Mesh::new(Geometry::custom(tag), paint)
            .with_name("now-tag")
            .with_position(at)
            .with_rotation(turn)
            .with_cast_shadow(false),
    );
}

/// Makes one mesh of everything called `name`, which is all of one paint and never moves: each
/// little plate would be drawn on its own, and again in the water. For after the bake.
pub(super) fn gather(scene: &mut Scene, name: &str) {
    let nodes = kit::find(scene, name);
    let (mut all, mut paint) = (Parts::new(), None);
    for node in &nodes {
        let own = (scene.meshes().iter())
            .find(|mesh| mesh.node == *node)
            .map(|mesh| (mesh.geometry.to_mesh_data(), mesh.material));
        if let Some((mesh, material)) = own {
            all.add(&mesh, scene.world_matrix(*node));
            paint = Some((material, scene.graph().world_visible(*node)));
        }
    }
    let Some((paint, seen)) = paint else { return };
    for node in nodes {
        scene.remove_node(node);
    }
    let node = all.spawn(scene, paint, name, Pose3::new(Vec3::ZERO, Quat::IDENTITY));
    scene.set_visible(node, seen);
}
