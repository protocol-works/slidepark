//! What the station is built with: its materials, its solids, and what is only there from a visit on.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zone::{BuildCtx, BuildResult, Collider};

/// What things are made of. All of it is borrowed from rooms that were there before.
#[derive(Clone, Copy)]
pub struct Skins {
    /// Wet setts, and their picture, whose repeats [`super::ground`] lays itself.
    pub setts: StandardMaterial,
    /// Dressed stone of arches, tower and steps, and the kerb.
    pub stone: StandardMaterial,
    pub ashlar: StandardMaterial,
    pub kerb: StandardMaterial,
    /// The green paint of the station's iron, and iron without any.
    pub iron: StandardMaterial,
    pub black: StandardMaterial,
    /// Iron that was dipped in zinc: pale enough to be seen by night.
    pub zinc: StandardMaterial,
    pub brass: StandardMaterial,
    pub slats: StandardMaterial,
    /// What a flower pot is made of, and what is in it.
    pub clay: StandardMaterial,
    pub soil: StandardMaterial,
    /// Gelcoat of the slides.
    pub shell: StandardMaterial,
    /// Leaded glass, which glows as much as the lamps behind it: four pictures in a square.
    pub leaded: StandardMaterial,
    /// Glass, not quite clean, and the enamel of a dial lit from behind.
    pub glass: StandardMaterial,
    pub dial: StandardMaterial,
}

impl Skins {
    fn new(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Self> {
        let from = |ctx: &mut BuildCtx<'_>, scene: &mut Scene, dir, name, size| {
            let mut there = BuildCtx {
                assets: ctx.assets,
                dir,
            };
            there.material(scene, name, size).map(|m| m.with_rim(0.0))
        };
        let picture = ctx
            .assets
            .texture("links/reel_cobbles_albedo.jpg", TexKind::Color)?;
        let picture = register(scene, &picture);
        // The setts of the ride, with a relief and with water in their joints: here one walks on them.
        let relief = ctx
            .assets
            .normal_from_height("terminus/setts_height.jpg", 2.2)?;
        let relief = register(scene, &relief);
        let wet = ctx
            .assets
            .texture("terminus/setts_roughness.jpg", TexKind::Data)?;
        let wet = register(scene, &wet);
        let panes = ctx.assets.texture("terminus/glass.jpg", TexKind::Color)?;
        let panes = register(scene, &panes);
        // The lead is dark in the picture, and stands out of the glass.
        let lead = ctx.assets.normal_from_height("terminus/glass.jpg", -1.6)?;
        let lead = register(scene, &lead);
        let mut leaded = StandardMaterial::new([0.8, 0.8, 0.8], 0.0, 0.22)
            .with_albedo_map(panes)
            .with_normal_map(lead)
            .with_emissive_map(panes)
            .with_emissive(super::vault::PANES)
            .with_rim(0.0)
            .transparent(0.90);
        leaded.double_sided = true;
        let coat = ctx
            .assets
            .texture("links/tube_wall_coral_clean_albedo.jpg", TexKind::Color)?;
        let coat = register(scene, &coat);
        let worn = ctx
            .assets
            .texture("links/tube_wall_clean_roughness.jpg", TexKind::Data)?;
        let worn = register(scene, &worn);
        let paint = from(ctx, scene, "links", "tram_paint", 1.4)?;
        let behind = register(scene, &super::clock::glow());
        Ok(Self {
            leaded,
            setts: StandardMaterial::new([0.44, 0.42, 0.47], 0.0, 0.70)
                .with_albedo_map(picture)
                .with_normal_map(relief)
                .with_roughness_map(wet)
                .with_rim(0.0),
            stone: from(ctx, scene, "observatory", "dressed", 1.6)?,
            ashlar: from(ctx, scene, "observatory", "ashlar", 2.6)?,
            kerb: {
                let mut kerb = from(ctx, scene, "observatory", "dressed", 1.6)?;
                kerb.color = [1.3; 3];
                kerb
            },
            iron: (paint.with_color_hex(0x35584a).with_roughness(0.5)).with_normal_scale(0.45),
            black: (paint.with_color_hex(0x2c3a36).with_roughness(0.62)).with_normal_scale(0.4),
            zinc: (paint.with_color_hex(0xd2dcd8).with_roughness(0.42))
                .with_metallic(0.25)
                .with_normal_scale(0.4),
            brass: from(ctx, scene, "links", "tram_brass", 1.0)?.with_metallic(1.0),
            clay: from(ctx, scene, "greenhouse", "terracotta", 0.5)?,
            soil: from(ctx, scene, "greenhouse", "soil", 0.6)?,
            slats: from(ctx, scene, "links", "tram_bench", 1.1)?,
            shell: StandardMaterial::from_hex(0xaaa0f0)
                .with_albedo_map(coat)
                .with_roughness_map(worn)
                .with_roughness(0.8)
                .with_clearcoat(0.35, 0.25)
                .with_rim(0.0),
            glass: StandardMaterial::from_hex(0x9fb0a8)
                .with_roughness(0.22)
                .with_rim(0.0)
                .transparent(0.11),
            dial: StandardMaterial::new([1.05, 0.98, 0.86], 0.0, 0.4)
                .with_albedo_map(behind)
                .with_rim(0.0)
                .with_emissive_map(behind)
                .with_emissive(0.70),
        })
    }
}

/// The station under construction.
pub struct Set<'a> {
    pub scene: &'a mut Scene,
    pub skins: Skins,
    pub solids: Vec<Collider>,
    /// What is there from the first, the second, the third and the fourth visit on.
    pub since: [NodeId; 4],
    /// The Terminus overhead, and the same groups there.
    pub overhead: NodeId,
    pub over: [NodeId; 4],
}

/// Iron too thin or too high for its shadow to be seen on the setts, which would cost as much as itself
/// for every map it is drawn into.
const THIN: [&str; 9] = [
    "terminus-arcade",
    "terminus-frieze",
    "terminus-scrolls",
    "terminus-strokes",
    "terminus-mouldings",
    "terminus-tower-mouldings",
    "terminus-railing",
    "terminus-brackets",
    "terminus-lantern",
];

impl<'a> Set<'a> {
    pub fn new(scene: &'a mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let skins = Skins::new(ctx, scene)?;
        let since = ["visit-1", "visit-2", "visit-3", "visit-4"]
            .map(|name| scene.add_group(name, Transform::default()));
        let overhead = scene.add_group("other-terminus", Transform::default());
        let over = ["other-1", "other-2", "other-3", "other-4"].map(|name| {
            let node = scene.add_group(name, Transform::default());
            scene.graph_mut().set_parent(node, Some(overhead));
            node
        });
        Ok(Self {
            scene,
            skins,
            solids: Vec::new(),
            since,
            overhead,
            over,
        })
    }

    /// Adds `parts`, which are where they belong, from visit `since` on.
    pub fn put(
        &mut self,
        parts: Parts,
        skin: StandardMaterial,
        name: &str,
        since: usize,
    ) -> NodeId {
        let node = parts.spawn(self.scene, skin, name, still(Vec3::ZERO));
        if THIN.contains(&name) {
            self.shadowless(node);
        }
        self.join(node, since)
    }

    /// Lets `node` be there from visit `since` on.
    pub fn join(&mut self, node: NodeId, since: usize) -> NodeId {
        let group = self.since[since.min(3)];
        self.scene.graph_mut().set_parent(node, Some(group));
        node
    }

    /// Something that glows or is seen through: it throws no shadow.
    pub fn lit(
        &mut self,
        parts: Parts,
        skin: StandardMaterial,
        name: &str,
        since: usize,
    ) -> NodeId {
        let node = self.put(parts, skin, name, since);
        self.shadowless(node)
    }

    pub fn shadowless(&mut self, node: NodeId) -> NodeId {
        if let Some(mesh) = self.scene.mesh_mut(node) {
            mesh.cast_shadow = false;
        }
        node
    }

    /// A box nobody walks through.
    pub fn solid(&mut self, centre: Vec3, size: Vec3, yaw: f32) {
        self.solids.push(Collider::cuboid_yaw(centre, size, yaw));
    }
}

/// At `at`, not turned.
pub const fn still(at: Vec3) -> Pose3 {
    Pose3::new(at, Quat::IDENTITY)
}

/// A block between eight corners: four round one face and the four opposite, in the same order.
/// The texture lies on every side of it in metres.
pub fn hewn(parts: &mut Parts, near: [Vec3; 4], far: [Vec3; 4]) {
    hewn_at(parts, near, far, 0.0);
}

/// A box with worn edges: what [`Parts::block`] makes, with a fifth of its corners. Enough for all that
/// nobody takes into their hands.
pub fn block(parts: &mut Parts, size: Vec3, radius: f32, at: Vec3, turn: Quat) {
    parts.add(
        &crate::assets::uv::rounded_box_m(size, radius, 1),
        Mat4::from_rotation_translation(turn, at),
    );
}

/// [`hewn`], with the texture moved on by `own` metres one way and twice that the other.
pub fn hewn_at(parts: &mut Parts, near: [Vec3; 4], far: [Vec3; 4], own: f32) {
    let middle = (near.iter().chain(&far).copied().sum::<Vec3>()) / 8.0;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut face = |p: [Vec3; 4]| {
        let mut normal = (p[2] - p[0]).cross(p[3] - p[1]).normalize_or(Vec3::Y);
        let centre = p.iter().copied().sum::<Vec3>() / 4.0;
        let out = normal.dot(centre - middle) >= 0.0;
        if !out {
            normal = -normal;
        }
        let u = (p[1] - p[0]).normalize_or(Vec3::X);
        let v = normal.cross(u);
        let base = mesh.vertices.len() as u16;
        for corner in p {
            let uv = [
                (corner - middle).dot(u) + own,
                (corner - middle).dot(v) + own * 2.0,
            ];
            mesh.vertices
                .push(Vertex::new(corner.to_array(), normal.to_array(), uv));
        }
        let order: [u16; 6] = if out {
            [0, 1, 2, 0, 2, 3]
        } else {
            [0, 2, 1, 0, 3, 2]
        };
        mesh.indices.extend(order.map(|k| base + k));
    };
    face(near);
    face(far);
    for k in 0..4 {
        let next = (k + 1) % 4;
        face([near[k], near[next], far[next], far[k]]);
    }
    parts.add(&mesh, Mat4::IDENTITY);
}

/// A dressed block of `size`, whose picture lies elsewhere on it than on its neighbours, by its `own` number.
pub fn cut(parts: &mut Parts, size: Vec3, at: Vec3, turn: Quat, own: f32) {
    let mut stone = Parts::new();
    block(&mut stone, size, 0.018, Vec3::ZERO, Quat::IDENTITY);
    let mut mesh = stone.mesh();
    let whim = |salt: f32| ((own + salt).sin() * 43_758.547).fract().abs() * 2.6;
    let (u, v) = (whim(1.7), whim(5.3));
    // Turned over, every other one.
    let flip = if whim(9.1) > 1.3 { -1.0 } else { 1.0 };
    for vertex in &mut mesh.vertices {
        vertex.uv = [vertex.uv[0] * flip + u, vertex.uv[1] + v];
    }
    parts.add(&mesh, Mat4::from_rotation_translation(turn, at));
}

/// Boards side by side, sawn to a round of radius `r` in the plane of `X` and `Y` round `middle`, from
/// `deep.0` to `deep.1` along `Z`. The grain runs along each of them, and none is quite like the next.
pub fn sawn(parts: &mut Parts, count: usize, middle: Vec3, r: f32, deep: (f32, f32)) {
    /// How often a board is cut across its width, so that its ends follow the round.
    const CUTS: usize = 4;
    const GAP: f32 = 0.004;
    let wide = 2.0 * r / count as f32;
    for k in 0..count {
        let own = k as f32 * 0.37;
        let lift = 0.003 * (k as f32 * 2.3).sin();
        let from = k as f32 * wide - r + GAP;
        let edge = |cut: usize| {
            let x = from + (wide - 2.0 * GAP) * cut as f32 / CUTS as f32;
            (x, (r * r - x * x).max(0.0).sqrt())
        };
        let mut board = Parts::new();
        for cut in 0..CUTS {
            let ((a, left), (b, right)) = (edge(cut), edge(cut + 1));
            let ring = |z: f32| {
                [(a, -left), (b, -right), (b, right), (a, left)].map(|(x, y)| Vec3::new(x, y, z))
            };
            hewn(&mut board, ring(deep.0 + lift), ring(deep.1));
        }
        let mut mesh = board.mesh();
        for vertex in &mut mesh.vertices {
            let ([x, y, z], [nx, ny, nz]) = (vertex.pos, vertex.normal);
            // Along the board whichever side of it this is.
            vertex.uv = if nz.abs() > 0.5 {
                [x + own, y + own * 2.0]
            } else if ny.abs() > nx.abs() {
                [x + own, z]
            } else {
                [z + own, y + own * 2.0]
            };
        }
        parts.add(&mesh, Mat4::from_translation(middle));
    }
}

/// What [`Parts::turned`] makes of something flat: its picture lies on it from above.
pub fn plate(parts: &mut Parts, profile: &[(f32, f32)], sides: u32, at: Vec3) {
    let mut round = Parts::new();
    round.turned(profile, sides, Vec3::ZERO, Quat::IDENTITY);
    let mut mesh = round.mesh();
    for vertex in &mut mesh.vertices {
        vertex.uv = [vertex.pos[0], vertex.pos[2] + vertex.pos[1]];
    }
    parts.add(&mesh, Mat4::from_translation(at));
}

/// A thin bent bar, straight from point to point: a twentieth of what [`Parts::bent`] costs. Where it goes round
/// a sharp corner it is made of two.
pub fn bar(parts: &mut Parts, points: &[Vec3], radius: f32, sides: u32) {
    let way = |k: usize| (points[k + 1] - points[k]).normalize_or(Vec3::Y);
    let mut from = 0;
    for k in 1..points.len() {
        if k + 1 == points.len() || way(k - 1).dot(way(k)) < CORNER {
            length(parts, &points[from..=k], radius, sides as u16);
            from = k;
        }
    }
}

/// A straight bar whose ends share the corners of its sides: half of what [`Parts::rod`] costs.
pub trait Stick {
    fn stick(&mut self, a: Vec3, b: Vec3, radius: f32, sides: u32);
}

impl Stick for Parts {
    fn stick(&mut self, a: Vec3, b: Vec3, radius: f32, sides: u32) {
        length(self, &[a, b], radius, sides as u16);
    }
}

/// The cosine of the sharpest turn a bar takes in one piece.
const CORNER: f32 = 0.80;

/// A bar without a corner in it, closed at both ends.
fn length(parts: &mut Parts, points: &[Vec3], radius: f32, sides: u16) {
    let last = points.len() - 1;
    let round = sides + 1;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let first = (points[1] - points[0]).normalize_or(Vec3::Y);
    let mut out = first.any_orthonormal_vector();
    let mut along = 0.0;
    for (k, at) in points.iter().enumerate() {
        let way = (points[(k + 1).min(last)] - points[k.saturating_sub(1)]).normalize_or(first);
        // Carried on from the point before, so that the bar is not wrung.
        out = (out - way * out.dot(way)).normalize_or(way.any_orthonormal_vector());
        let across = way.cross(out);
        if k > 0 {
            along += at.distance(points[k - 1]);
        }
        for side in 0..=sides {
            let turn = f32::from(side) / f32::from(sides) * TAU;
            let normal = out * turn.cos() + across * turn.sin();
            let place = *at + normal * radius;
            let uv = [turn * radius, along];
            (mesh.vertices).push(Vertex::new(place.to_array(), normal.to_array(), uv));
        }
        if k > 0 {
            let above = k as u16 * round;
            for side in 0..sides {
                let (a, b) = (above - round + side, above + side);
                mesh.indices.extend([a, a + 1, b, b, a + 1, b + 1]);
            }
        }
    }
    let end = last as u16 * round;
    for side in 1..sides - 1 {
        mesh.indices.extend([0, side + 1, side]);
        mesh.indices.extend([end, end + side, end + side + 1]);
    }
    parts.add(&mesh, Mat4::IDENTITY);
}

/// A small ring of iron, for where there are hundreds of them.
pub fn eyelet(parts: &mut Parts, at: Vec3, axis: Vec3, radius: f32, thick: f32) {
    let turn = Quat::from_rotation_arc(Vec3::Z, axis.normalize_or(Vec3::Z));
    // As round as its size asks for.
    let round = (8.0 + radius * 34.0).min(32.0) as u32;
    let mesh = relic::core::torus_mesh(radius, thick, 5, round);
    parts.add(&mesh, Mat4::from_rotation_translation(turn, at));
}

/// A stud, likewise.
pub fn stud(parts: &mut Parts, at: Vec3, radius: f32) {
    let r = radius;
    parts.turned(
        &[
            (0.0, -r),
            (r * 0.8, -r * 0.6),
            (r, 0.0),
            (r * 0.8, r * 0.6),
            (0.0, r),
        ],
        7,
        at,
        Quat::IDENTITY,
    );
}

/// A piece of a ring in the plane of `right` and `up` round `middle`, from radius `r.0` to `r.1` and
/// from the angle `a.0` to `a.1`, reaching `deep` to either side along `ahead`.
pub fn voussoir(
    parts: &mut Parts,
    middle: Vec3,
    (right, up, ahead): (Vec3, Vec3, Vec3),
    r: (f32, f32),
    a: (f32, f32),
    deep: f32,
) {
    let at = |r: f32, a: f32| middle + right * (a.cos() * r) + up * (a.sin() * r);
    let ring = [at(r.0, a.0), at(r.1, a.0), at(r.1, a.1), at(r.0, a.1)];
    // Every one of them is cut from another place in the rock.
    let own = ((a.0 * 7.3 + r.0 * 3.1 + middle.z).sin() * 43_758.547).fract();
    hewn_at(
        parts,
        ring.map(|p| p - ahead * deep),
        ring.map(|p| p + ahead * deep),
        own * 1.6,
    );
}
