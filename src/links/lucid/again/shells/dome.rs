//! The observatory: the river comes in where its slit was. As one comes the shell of the dome opens like a
//! flower, and the light of the rose falls on the telescope and on mushrooms as high as that.

use std::f32::consts::{FRAC_PI_4, TAU};

use relic::prelude::*;

use super::borrowed::{Hole, part, raise};
use super::{DRUM, Site, TIMES};
use crate::links::hill::{Building, Hour};
use crate::links::lucid::again::course::Way;
use crate::links::meshkit::{Batch, add_batch, smooth};
use crate::zone::{BuildCtx, BuildResult};

/// How high over the drum the petals turn, and how far they do.
const HINGE: f32 = 3.3;
const OPENS: f32 = 1.12;
/// How many there are.
const PETALS: usize = 8;

/// A petal of the dome: what it consists of, where it is hung, and what it turns about.
#[derive(Clone, Debug)]
struct Petal {
    nodes: Vec<NodeId>,
    at: Vec3,
    axis: Vec3,
}

/// See the head of the file.
pub struct Dome {
    petals: Vec<Petal>,
}

impl Dome {
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        (way, hour): (&Way, &Hour),
        site: &Site,
    ) -> BuildResult<Self> {
        let (radius, wall, round) = DRUM;
        let (water, on, right) = way.water(0.5 * (way.stops.dome.0 + way.stops.dome.1));
        // Its slit looks up the river.
        let turned = Hour {
            sun_dir: -on,
            ..*hour
        };
        let hole = Hole::arch(water, on, (-27.0, 27.0), 4.6, (-0.7, 2.8));
        let place =
            Mat4::from_scale_rotation_translation(Vec3::splat(TIMES), Quat::IDENTITY, site.at);
        let parts = raise(scene, ctx, &turned, Building::Observatory, place, &[hole])?;
        let base = site.at + Vec3::Y * wall;
        let out = |a: f32| on * a.cos() + right * a.sin();
        let hinge = (round * round - HINGE * HINGE).sqrt();
        let mut petals: Vec<Petal> = (0..PETALS)
            .map(|k| {
                let way = out(k as f32 * FRAC_PI_4);
                Petal {
                    nodes: Vec::new(),
                    at: base + Vec3::Y * HINGE + way * hinge,
                    axis: Vec3::Y.cross(way),
                }
            })
            .collect();
        let level = base + Vec3::Y * HINGE;
        for (name, node) in parts {
            if name != "observatory-dome" && name != "observatory-iron" {
                continue;
            }
            let Some(entry) = scene.meshes().iter().find(|entry| entry.node == node) else {
                continue;
            };
            let mesh = entry.geometry.to_mesh_data();
            // One sees it from within as well.
            let material = entry.material.with_double_sided(true);
            scene.remove_node(node);
            let foot = part(&mesh, &Hole::between(vec![(level, Vec3::Y)]));
            if !foot.indices.is_empty() {
                scene.add(
                    Mesh::new(Geometry::custom(foot), material)
                        .with_name("again-dome-foot")
                        .with_pickable(false),
                );
            }
            for (k, petal) in petals.iter_mut().enumerate() {
                let (from, to) = ((k as f32 - 0.5) * FRAC_PI_4, (k as f32 + 0.5) * FRAC_PI_4);
                let side = |a: f32| out(a + 0.25 * TAU);
                let room = Hole::between(vec![
                    (level, Vec3::NEG_Y),
                    (base, -side(from)),
                    (base, side(to)),
                ]);
                let mut mesh = part(&mesh, &room);
                if mesh.indices.is_empty() {
                    continue;
                }
                for v in &mut mesh.vertices {
                    v.pos = (Vec3::from(v.pos) - petal.at).to_array();
                }
                petal.nodes.push(
                    scene.add(
                        Mesh::new(Geometry::custom(mesh), material)
                            .with_name("again-dome-petal")
                            .with_position(petal.at)
                            .with_pickable(false),
                    ),
                );
            }
        }
        // The floor one floats over.
        let flags = ctx.assets.material(scene, "observatory", "flags", 7.0)?;
        let mut floor = Batch::new();
        for k in 0..48 {
            let p = |k: u32, r: f32| {
                let a = k as f32 / 48.0 * TAU;
                base + Vec3::new(a.cos() * r, 0.04, a.sin() * r)
            };
            let corners = [p(k, 0.5), p(k + 1, 0.5), p(k + 1, radius), p(k, radius)];
            floor.quad(corners, corners.map(|p| [p.x, p.z]), Vec3::Y);
        }
        add_batch(scene, floor, flags, "again-dome-floor", false);
        telescope(scene, ctx, base, (on, right))?;
        Ok(Self { petals })
    }

    /// It opens for a rider at `s`.
    pub fn show(&self, scene: &mut Scene, way: &Way, s: f32) {
        let dome = way.stops.dome;
        for (k, petal) in self.petals.iter().enumerate() {
            // One after the other round it, from the one the river comes in by.
            let late = (k as f32 - 4.0).abs() * 4.5;
            let open = OPENS * smooth(dome.0 - 64.0 + late, dome.0 - 10.0 + late, s);
            for node in &petal.nodes {
                if let Some(transform) = scene.transform_mut(*node) {
                    transform.rotation = Quat::from_axis_angle(petal.axis, open);
                }
            }
        }
    }
}

/// The telescope beside the river, looking out over the rider the way they came.
fn telescope(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    base: Vec3,
    (on, right): (Vec3, Vec3),
) -> BuildResult<()> {
    let iron = ctx.assets.material(scene, "observatory", "iron", 3.0)?;
    let brass = (ctx.assets.material(scene, "observatory", "brass", 2.4)?).with_metallic(1.0);
    let (mut frame, mut tube) = (Batch::new(), Batch::new());
    let foot = base + right * 9.4 + on * 2.0;
    let pivot = foot + Vec3::Y * 7.2;
    let looks = (-on * 0.62 + Vec3::Y * 0.74 - right * 0.30).normalize();
    frame.cone(foot, foot + Vec3::Y * 0.7, 2.5, 2.3, 24);
    frame.cone(foot + Vec3::Y * 0.7, pivot - Vec3::Y * 1.0, 1.7, 0.85, 20);
    let across = looks.cross(Vec3::Y).normalize_or(right);
    frame.rod(pivot - across * 1.9, pivot + across * 1.9, 0.75, 20);
    // A wheel on its axis, and the weight at the other end of that.
    frame.cone(pivot + across * 1.9, pivot + across * 2.3, 1.7, 1.7, 28);
    frame.cone(pivot - across * 3.0, pivot - across * 1.9, 1.0, 1.0, 20);
    let at = |t: f32| pivot + looks * t;
    tube.cone(at(-6.4), at(-5.2), 0.42, 0.62, 24);
    tube.cone(at(-5.2), at(2.0), 0.95, 1.12, 28);
    tube.cone(at(2.0), at(9.4), 1.12, 1.42, 28);
    for (t, wide) in [
        (-5.2, 1.10),
        (-2.2, 1.18),
        (2.0, 1.30),
        (5.6, 1.42),
        (9.2, 1.62),
    ] {
        tube.cone(at(t - 0.16), at(t + 0.16), wide, wide, 28);
    }
    // The finder on top of it.
    let up = looks.cross(across).normalize_or(Vec3::Y);
    let up = if up.y < 0.0 { -up } else { up };
    tube.rod(at(-5.4) + up * 1.6, at(0.4) + up * 1.6, 0.26, 14);
    add_batch(scene, frame, iron, "again-telescope", true);
    add_batch(scene, tube, brass, "again-telescope", true);
    Ok(())
}
