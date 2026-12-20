//! Joining a ride to the buildings at its two ends, so that the change of scene cannot be seen.
//!
//! A zone and a link are separate scenes in separate coordinates. Where a slide meets a
//! building, the same length of enclosed tube is built into both scenes by the shared tube
//! builder, in the same pose relative to the rider: a hidden bend between the tube the zone
//! models and the start (or end) of the slide's course. While the rider is in that bend only
//! its lining and its water can be seen, and both are drawn by shaders that take nothing from
//! the scene around them, so the two scenes give the same picture and one can be exchanged
//! for the other between two frames.
//!
//! [`Placement`] is the rigid move from hill space into a zone that makes the two copies
//! coincide. [`leave`] and [`arrive`] lay the bend out; [`add_tunnel`] builds it.

use relic::core::Vertex;
use relic::prelude::*;

use super::meshkit::Batch;
use super::rail::Rail;
use super::tube::{self, Form, Section, TubeStyle};
use crate::zone::{BuildCtx, BuildResult, Chute};

/// Distance between the points a hidden bend is laid out with, in metres.
const STEP: f32 = 0.25;
/// Radius of the hidden bend's centreline. With the tube's own radius this decides how far a
/// rider can see along it: under a hundred degrees of arc.
const BEND_RADIUS: f32 = 4.0;
/// The least a hidden bend turns through, in radians: more than a rider can see round.
const LEAST_TURN: f32 = 1.92;
/// Straight tube between the slide's course and the bend. The scenes are exchanged at its end,
/// where the course is too far behind to be seen and the bend hides everything ahead.
pub(super) const LEAD: f32 = 2.2;
/// Straight tube between the bend and the zone's own tube.
const TAIL: f32 = 1.0;
/// How far the lining stands inside the bore the zone models, and inside the first lengths of the
/// slide's own tube: far enough to cover that tube's ribs and the gaskets in them.
pub(super) const INSET: f32 = 0.055;

/// A turn about the vertical and a shift: where a point of hill space lies in a zone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    /// Rotation about `+Y`.
    pub rotation: Quat,
    /// Translation applied after the rotation.
    pub shift: Vec3,
}

impl Placement {
    /// The placement that carries `from` onto `to` and the horizontal heading `from_dir` onto
    /// `to_dir`.
    pub fn align(from: Vec3, from_dir: Vec3, to: Vec3, to_dir: Vec3) -> Self {
        let angle = |d: Vec3| d.x.atan2(d.z);
        let rotation = Quat::from_rotation_y(angle(to_dir) - angle(from_dir));
        Self {
            rotation,
            shift: to - rotation * from,
        }
    }

    /// Where `point` lies after the move.
    pub fn point(&self, point: Vec3) -> Vec3 {
        self.rotation * point + self.shift
    }

    /// Where `direction` points after the move.
    pub fn direction(&self, direction: Vec3) -> Vec3 {
        self.rotation * direction
    }

    /// The move back.
    pub fn inverse(&self) -> Self {
        let rotation = self.rotation.inverse();
        Self {
            rotation,
            shift: -(rotation * self.shift),
        }
    }
}

/// The unit horizontal direction of `v`.
fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z).normalize_or(Vec3::NEG_Z)
}

/// Length of the polyline through `points`.
pub fn length(points: &[Vec3]) -> f32 {
    points.windows(2).map(|p| (p[1] - p[0]).length()).sum()
}

/// `path` as points about [`STEP`] apart on a smooth curve through it.
fn dense(path: &[Vec3]) -> Vec<Vec3> {
    if path.len() < 2 {
        return path.to_vec();
    }
    let curve = CatmullRomCurve::new(path.to_vec());
    let divisions = ((curve.length() / STEP).ceil() as u32).max(1);
    curve.spaced_points(divisions)
}

/// A straight, an arc and a straight, starting at `from` along the horizontal `heading`; the
/// gradient eases from `slopes.0` to `slopes.1` (rise per metre). `turn` is positive to the
/// right. The start itself is not returned.
fn bend(from: Vec3, heading: Vec3, slopes: (f32, f32), parts: (f32, f32, f32)) -> Vec<Vec3> {
    let (lead, turn, tail) = parts;
    let arc = BEND_RADIUS * turn.abs();
    let total = lead + arc + tail;
    let side = turn.signum();
    let right = heading.cross(Vec3::Y);
    let ahead = |angle: f32| heading * angle.cos() + right * angle.sin();
    let arc_start = from + heading * lead;
    let center = arc_start + right * (BEND_RADIUS * side);
    let count = (total / STEP).ceil().max(1.0) as u32;
    (1..=count)
        .map(|i| {
            let d = total * i as f32 / count as f32;
            let plan = if d <= lead {
                from + heading * d
            } else if d <= lead + arc {
                let angle = (d - lead) / BEND_RADIUS * side;
                center - ahead(angle).cross(Vec3::Y) * (BEND_RADIUS * side)
            } else {
                let angle = turn;
                center - ahead(angle).cross(Vec3::Y) * (BEND_RADIUS * side)
                    + ahead(angle) * (d - lead - arc)
            };
            let t = d / total;
            let fall = slopes.0 * d + (slopes.1 - slopes.0) * total * (t * t * t - 0.5 * t.powi(4));
            Vec3::new(plan.x, from.y + fall, plan.z)
        })
        .collect()
}

/// One end of a slide, laid out: the tube between the room and the slide's course.
#[derive(Clone, Debug, PartialEq)]
pub struct Approach {
    /// The centreline in ride order and in the zone's coordinates, from the room to the course
    /// when leaving and from the course to the room when arriving.
    pub path: Vec<Vec3>,
    /// The part of [`Self::path`] that is the hidden bend, as a range of points. The rest is
    /// the tube the zone models.
    pub hidden: (usize, usize),
    /// Distance along [`Self::path`] at which the scenes are exchanged.
    pub swap: f32,
    /// Hill space into the zone.
    pub place: Placement,
    /// Inner radius of the lining.
    pub radius: f32,
}

impl Approach {
    /// The points of the hidden bend.
    pub fn bend(&self) -> &[Vec3] {
        &self.path[self.hidden.0..=self.hidden.1]
    }

    /// The points of the tube the zone models (one point when there is none to speak of).
    pub fn modelled(&self, leaving: bool) -> &[Vec3] {
        if leaving {
            &self.path[..=self.hidden.0]
        } else {
            &self.path[self.hidden.1..]
        }
    }

    /// Length of the whole approach in metres.
    pub fn length(&self) -> f32 {
        length(&self.path)
    }

    /// The direction the light of a tube with lamps comes from, in the zone: from over the
    /// rider's head and a little to one side, the same at every mouth once the mouths are laid
    /// one on another.
    pub fn lamplight(&self, leaving: bool) -> Vec3 {
        let n = self.path.len();
        let ahead = flat(if leaving {
            self.path[n - 1] - self.path[n - 2]
        } else {
            self.path[1] - self.path[0]
        });
        (Vec3::Y + ahead.cross(Vec3::Y) * 0.35 + ahead * 0.2).normalize()
    }

    /// The direction the lining's light comes from, in the zone. The lining's pattern of
    /// shade is laid out in the plane across this direction, so only a move along it leaves
    /// the pattern where it was: the light of both copies points along the move between them.
    pub fn light(&self) -> Vec3 {
        let along = self.place.shift.normalize_or(Vec3::Y);
        let up = if along.y < 0.0 { -along } else { along };
        // Never straight down the vertical, which the pattern is laid out against.
        if up.y > 0.999_99 {
            (up + Vec3::new(0.12, 0.0, 0.05)).normalize()
        } else {
            up
        }
    }
}

/// The hidden bend's straights and turn, with the last straight trimmed so that the bend is a
/// whole number of tube sections and a half: no rounding can then lay the two copies out
/// with different joints.
fn fitted(
    from: Vec3,
    heading: Vec3,
    slopes: (f32, f32),
    parts: (f32, f32, f32),
    section: f32,
) -> Vec<Vec3> {
    let run = |points: &[Vec3]| (from - points[0]).length() + length(points);
    let mut parts = parts;
    let mut points = bend(from, heading, slopes, parts);
    let want = ((run(&points) / section - 0.5).ceil() + 0.5) * section;
    for _ in 0..4 {
        parts.2 += want - run(&points);
        points = bend(from, heading, slopes, parts);
    }
    points
}

/// Lays out the way from the mouth of `chute` to the start of a slide's course, which begins
/// at `start` along `tangent` in hill space. `section` is the length of one tube section.
pub fn leave(chute: &Chute, start: Vec3, tangent: Vec3, section: f32) -> Approach {
    let mut path = dense(&chute.path);
    let last = path.len() - 1;
    let out = (path[last] - path[last - 1]).normalize_or(Vec3::NEG_Z);
    let turn = chute.turn.signum() * chute.turn.abs().max(LEAST_TURN);
    let modelled = length(&path);
    let hidden = fitted(
        path[last],
        flat(out),
        (out.y / flat_len(out), tangent.y / flat_len(tangent)),
        (TAIL, turn, LEAD),
        section,
    );
    path.extend(hidden);
    let end = path.len() - 1;
    let heading = flat(path[end] - path[end - 1]);
    Approach {
        hidden: (last, end),
        // The far end of the bend, where the straight into the course begins.
        swap: modelled + TAIL + BEND_RADIUS * turn.abs() * 0.04,
        place: Placement::align(start, flat(tangent), path[end], heading),
        radius: chute.radius - INSET,
        path,
    }
}

/// Lays out the way from the end of a slide's course, at `end` along `tangent` in hill space,
/// to the lip of `chute`.
pub fn arrive(chute: &Chute, end: Vec3, tangent: Vec3, section: f32) -> Approach {
    let modelled = dense(&chute.path);
    let back = (modelled[0] - modelled[1]).normalize_or(Vec3::Z);
    let turn = chute.turn.signum() * chute.turn.abs().max(LEAST_TURN);
    // Laid out backwards from the zone's tube, then turned round.
    let mut path = fitted(
        modelled[0],
        flat(back),
        (back.y / flat_len(back), -tangent.y / flat_len(tangent)),
        (TAIL, -turn, LEAD),
        section,
    );
    path.reverse();
    let heading = flat(path[1] - path[0]);
    let hidden = (0, path.len());
    let run = length(&path) + (modelled[0] - path[path.len() - 1]).length();
    path.extend(modelled);
    Approach {
        hidden,
        swap: run - TAIL - BEND_RADIUS * turn.abs() * 0.96,
        place: Placement::align(end, flat(tangent), path[0], heading),
        radius: chute.radius - INSET,
        path,
    }
}

/// Length of the horizontal part of `v`, never zero.
fn flat_len(v: Vec3) -> f32 {
    Vec2::new(v.x, v.z).length().max(1e-3)
}

/// What a tunnel keeps of the tube the shared builder makes for it: the lining and the water,
/// which look the same in every scene, and the outer wall that hides them from outside.
/// Everything else (ribs, bolts, litter, the dark ends) is lit by the scene around it and
/// would give the change of scene away.
const KEPT: [&str; 3] = ["tube-lining", "tube-water", "tube-section"];

/// Builds an enclosed length of tube along `points` with the shared tube builder. Called with
/// the same points (moved by a [`Placement`]), colour and style for both scenes.
pub fn add_tunnel(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    points: &[Vec3],
    style: &TubeStyle,
    color: u32,
) -> BuildResult<Vec<NodeId>> {
    if points.len() < 2 || length(points) < 0.6 {
        return Ok(Vec::new());
    }
    let rail = Rail::from_curve(&CatmullRomCurve::new(points.to_vec()), 0.3);
    let before = (scene.meshes().len(), scene.instanced_meshes().len());
    let style = TubeStyle {
        sleeve: 0.0,
        litter: 0.0,
        patches: 0.0,
        ..*style
    };
    tube::add_tube(scene, ctx, &rail, &style, &|_, _| Section {
        color,
        form: Form::Closed,
    })?;
    let added: Vec<NodeId> = scene.meshes()[before.0..]
        .iter()
        .map(|m| m.node)
        .chain(scene.instanced_meshes()[before.1..].iter().map(|m| m.node))
        .collect();
    let outside = named(scene, IN_THE_SEA).find_map(|mesh| mesh.shader.clone());
    let mut kept = Vec::new();
    for node in added {
        let name = scene
            .graph()
            .node(node)
            .map_or_else(String::new, |n| n.name.clone());
        if !KEPT.contains(&name.as_str()) {
            scene.remove_node(node);
            continue;
        }
        kept.push(node);
        if let ("tube-section", Some(shader), Some(mesh)) =
            (name.as_str(), &outside, scene.mesh_mut(node))
        {
            mesh.shader = Some(shader.clone());
        }
    }
    if let Some(shader) = outside {
        let ends = [
            (points[0], points[0] - points[1]),
            (
                points[points.len() - 1],
                points[points.len() - 1] - points[points.len() - 2],
            ),
        ];
        for (at, out) in ends {
            if !goes_on(scene, &kept, at) {
                let cap = lid(at, out.normalize_or(Vec3::Z), style.radius + 0.05);
                kept.push(
                    scene.add(
                        Mesh::from_shader(Geometry::custom(cap), shader.clone())
                            .with_name("tube-lid")
                            .with_pickable(false)
                            .with_cast_shadow(false),
                    ),
                );
            }
        }
    } else {
        one_outside(scene, &mut kept);
    }
    Ok(kept)
}

/// Makes one mesh of the outer walls of the tunnel `kept`. It lies in a building or in the dark
/// sleeve of a slide, so that its sections differ a little in brightness is never seen; but each
/// would be drawn again into every shadow map, all the way down the hill.
fn one_outside(scene: &mut Scene, kept: &mut Vec<NodeId>) {
    let mut walls: Vec<(StandardMaterial, Batch)> = Vec::new();
    kept.retain(|node| {
        let named = scene.graph().node(*node).map(|n| n.name == "tube-section");
        let Some(mesh) = scene.mesh_mut(*node).filter(|_| named == Some(true)) else {
            return true;
        };
        let (mut data, material) = (mesh.geometry.to_mesh_data(), mesh.material);
        // The shift that tells neighbours apart goes into the mesh.
        for vertex in &mut data.vertices {
            for k in 0..2 {
                vertex.uv[k] += material.uv_offset[k] / material.uv_scale[k];
            }
        }
        let like = StandardMaterial {
            uv_offset: [0.0; 2],
            ..material
        };
        let place = walls.iter().position(|(wall, _)| {
            *wall
                == StandardMaterial {
                    color: wall.color,
                    ..like
                }
        });
        let place = place.unwrap_or_else(|| {
            walls.push((like, Batch::new()));
            walls.len() - 1
        });
        walls[place].1.append(&data, Mat4::IDENTITY);
        scene.remove_node(*node);
        false
    });
    for (material, wall) in walls {
        for mesh in wall.finish() {
            kept.push(
                scene.add(
                    Mesh::new(Geometry::custom(mesh), material)
                        .with_name("tube-section")
                        .with_cast_shadow(true),
                ),
            );
        }
    }
}

/// What a ride through open water calls the outside of its far end (`under/first/water.rs`). The
/// hidden bends of such a ride are seen from its windows, and take that material outside.
const IN_THE_SEA: &str = "sea-casing";

/// Whether the hidden bends of the ride in `scene` can be seen from outside as they are.
pub fn has_outside(scene: &Scene) -> bool {
    named(scene, IN_THE_SEA).next().is_some()
}

/// The meshes of `scene` called `name`.
fn named<'a>(scene: &'a Scene, name: &'a str) -> impl Iterator<Item = &'a MeshEntry> {
    (scene.meshes().iter()).filter(move |mesh| {
        let node = scene.graph().node(mesh.node);
        node.is_some_and(|node| node.name == name)
    })
}

/// Whether the tube of which `own` is a part is carried on by other tube at its end `at`.
fn goes_on(scene: &Scene, own: &[NodeId], at: Vec3) -> bool {
    ["tube-sleeve", "tube-section"].into_iter().any(|name| {
        named(scene, name)
            .filter(|mesh| !own.contains(&mesh.node))
            .any(|mesh| {
                let data = mesh.geometry.to_mesh_data();
                (data.vertices.iter()).any(|v| Vec3::from(v.pos).distance(at) < 1.1)
            })
    })
}

/// A disc over the end of a tube at `at`, to be seen only from outside, `out` of it.
fn lid(at: Vec3, out: Vec3, radius: f32) -> MeshData {
    const SIDES: u16 = 24;
    let right = out.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(out);
    let vertex = |p: Vec3| Vertex::new(p.to_array(), out.to_array(), [0.0, 0.0]);
    let rim = (0..SIDES).map(|k| {
        let (sin, cos) = (f32::from(k) / f32::from(SIDES) * std::f32::consts::TAU).sin_cos();
        vertex(at + (right * cos + up * sin) * radius)
    });
    let vertices = std::iter::once(vertex(at)).chain(rim).collect();
    let indices = (0..SIDES)
        .flat_map(|k| [0, 1 + k, 1 + (k + 1) % SIDES])
        .collect();
    MeshData::new(vertices, indices)
}

/// What covers the joint at `at` where a narrow length meets a wider one, of `radii`, on the side
/// to which `axis` points: a flat steel ring, or, in a tube lit by lamps, a collar like those at
/// its other joints.
pub fn add_flange(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    at: Vec3,
    axis: Vec3,
    radii: (f32, f32),
) -> BuildResult<()> {
    const SIDES: u16 = 48;
    if let Some((fittings, along)) = lamplit_at(scene, at, radii.0) {
        let wall = radii.1 - 0.02;
        let mut collar = Batch::new();
        tube::end_collar(&mut collar, at, axis, wall, wall - radii.0, along);
        for mesh in collar.finish() {
            scene.add(
                Mesh::from_shader(Geometry::custom(mesh), fittings.clone())
                    .with_name("tube-flange")
                    .with_cast_shadow(false),
            );
        }
        return Ok(());
    }
    let right = axis.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(axis);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..=SIDES {
        let angle = k as f32 / SIDES as f32 * std::f32::consts::TAU;
        let out = right * angle.cos() + up * angle.sin();
        for radius in [radii.0, radii.1] {
            mesh.vertices.push(Vertex::new(
                (at + out * radius).to_array(),
                axis.to_array(),
                [angle * radii.1, radius],
            ));
        }
    }
    for k in 0..SIDES {
        let a = k * 2;
        mesh.indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
    }
    let mut steel = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.5);
    steel.color = [0.3, 0.3, 0.3];
    scene.add(
        Mesh::new(Geometry::custom(mesh), steel.with_double_sided(true))
            .with_name("tube-flange")
            .with_cast_shadow(false),
    );
    Ok(())
}

/// In a tube lit by lamps, the material of its metal fittings, and how far along it `at` is. Its
/// own wall tells, which is wider than `narrow`.
fn lamplit_at(scene: &Scene, at: Vec3, narrow: f32) -> Option<(ShaderMaterial, f32)> {
    let fittings = named(scene, "tube-trim").find_map(|mesh| mesh.shader.clone())?;
    let along = named(scene, "tube-lining")
        .filter_map(|mesh| mesh.shader.as_ref())
        .map(|shader| shader.uniforms)
        .filter(|told| told[4][3] > narrow + 0.01)
        .map(|told| {
            let place = |u: [f32; 4]| Vec3::new(u[0], u[1], u[2]);
            let off = at - place(told[4]);
            (off.length_squared(), told[6][3] + off.dot(place(told[5])))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))?
        .1;
    let crown = fittings.uniforms[0][3];
    Some((fittings.with_uniform(0, [0.3, 0.32, 0.29, crown]), along))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chute() -> Chute {
        Chute::new(vec![Vec3::new(1.0, 2.0, -5.0), Vec3::new(1.0, 2.0, -6.5)]).with_turn(2.0)
    }

    #[test]
    fn a_placement_and_its_inverse_cancel() {
        let place = Placement::align(
            Vec3::new(3.0, 60.0, 2.0),
            Vec3::new(0.6, 0.0, 0.8),
            Vec3::new(-4.0, 1.0, 9.0),
            Vec3::NEG_X,
        );
        assert!((place.direction(Vec3::new(0.6, 0.0, 0.8)) - Vec3::NEG_X).length() < 1e-5);
        let p = Vec3::new(7.0, 55.0, -3.0);
        assert!((place.inverse().point(place.point(p)) - p).length() < 1e-4);
    }

    #[test]
    fn the_way_out_meets_the_course_in_line_and_turns_out_of_sight() {
        let (start, tangent) = (
            Vec3::new(20.0, 50.0, 60.0),
            Vec3::new(-0.99, -0.1, 0.0).normalize(),
        );
        let way = leave(&chute(), start, tangent, 3.0);
        let home = way.place.inverse();
        let end = home.point(way.path[way.path.len() - 1]);
        assert!((end - start).length() < 1e-3, "{end}");
        let n = way.path.len();
        let into = home.direction((way.path[n - 1] - way.path[n - 2]).normalize());
        assert!(into.dot(tangent) > 0.999, "{into}");
        // The bend turns through more than a rider can see round, and the lining is whole
        // sections and a half long.
        // Both directions in the zone's coordinates.
        let first = flat(way.bend()[1] - way.bend()[0]);
        let last = flat(way.path[n - 1] - way.path[n - 2]);
        assert!(
            first.dot(last) < (LEAST_TURN - 0.05).cos(),
            "{first} {last}"
        );
        let sections = length(way.bend()) / 3.0;
        assert!((sections.fract() - 0.5).abs() < 0.01, "{sections}");
        assert!(way.swap > length(way.modelled(true)) && way.swap < way.length() - LEAD);
    }

    #[test]
    fn the_way_in_leaves_the_course_in_line_and_ends_at_the_lip() {
        let (end, tangent) = (
            Vec3::new(-20.0, 30.0, 130.0),
            Vec3::new(0.3, -0.2, 0.9).normalize(),
        );
        let way = arrive(&chute(), end, tangent, 3.0);
        let home = way.place.inverse();
        assert!((home.point(way.path[0]) - end).length() < 1e-3);
        let out = home.direction((way.path[1] - way.path[0]).normalize());
        assert!(out.dot(tangent) > 0.999, "{out}");
        assert_eq!(way.path[way.path.len() - 1], Vec3::new(1.0, 2.0, -6.5));
        assert!(way.swap > LEAD * 0.9 && way.swap < length(way.bend()));
        // Points never double back on themselves where the bend meets the zone's tube.
        for pair in way.path.windows(2) {
            assert!((pair[1] - pair[0]).length() > 0.05);
        }
    }
}
