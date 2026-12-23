//! The door, plain and white, with nothing round it; the small table beside it; and what becomes of the
//! goggles and the diamond.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::sea::{DAWN_WGSL, STAR, SUN};
use super::state::{HINGE, LastDoor, RISES, smooth};
use super::{DOOR, FLOOR, OPENING, TABLE};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::viewer;
use crate::zone::{BuildCtx, BuildResult, Collider};

/// How wide the frame is, how far it stands out of the wall there is not, and how thick the leaf is.
const JAMB: f32 = 0.095;
const DEEP: f32 = 0.16;
pub(super) const LEAF: f32 = 0.042;
/// The top of the table, and its height.
const TOP: Vec3 = Vec3::new(0.62, 0.028, 0.44);
/// How far away the diamond is when it has become a star, and how large it was in the goggles.
const AWAY: f32 = 240.0;
const STONE: f32 = 0.017;

/// What of it moves.
#[derive(Clone, Copy, Debug)]
pub(super) struct Threshold {
    whole: NodeId,
    leaf: NodeId,
    goggles: NodeId,
    /// The tube of the goggles.
    screen: Option<NodeId>,
    stone: NodeId,
    light: usize,
    /// In the doorway, on the inner sides of the posts and of the leaf.
    warm: usize,
    /// What the diamond throws on the table and the door as it goes up.
    cool: usize,
}

/// What the player can use: the parts of the table and of the leaf, and what is solid.
#[derive(Clone, Debug, Default)]
pub(super) struct Uses {
    pub table: Vec<NodeId>,
    pub leaf: Vec<NodeId>,
    pub solid: Vec<Collider>,
}

/// The four panels of the leaf: their middles and half sizes, from the hinge and the sill.
fn panels() -> [(Vec2, Vec2); 4] {
    let (wide, high) = (OPENING.x, OPENING.y);
    let half = (wide - 0.115 * 3.0) * 0.25;
    let (left, right) = (0.115 + half, wide - 0.115 - half);
    let (low, tall) = (0.21, 0.83);
    let upper = low + tall + 0.16;
    let rest = high - 0.12 - upper;
    [
        (
            Vec2::new(left, low + tall * 0.5),
            Vec2::new(half, tall * 0.5),
        ),
        (
            Vec2::new(right, low + tall * 0.5),
            Vec2::new(half, tall * 0.5),
        ),
        (
            Vec2::new(left, upper + rest * 0.5),
            Vec2::new(half, rest * 0.5),
        ),
        (
            Vec2::new(right, upper + rest * 0.5),
            Vec2::new(half, rest * 0.5),
        ),
    ]
}

/// Lays the paint over all of `mesh` at once, so that no two of its boards are alike.
pub(super) fn painted(mut mesh: MeshData) -> MeshData {
    for vertex in &mut mesh.vertices {
        let [x, y, z] = vertex.pos;
        vertex.uv = [x + z, y];
    }
    mesh
}

/// The leaf, hinged at the origin and closed towards +X.
pub(super) fn leaf() -> MeshData {
    let mut parts = Parts::new();
    let still = Quat::IDENTITY;
    let (wide, high) = (OPENING.x - 0.006, OPENING.y - 0.006);
    let mut bar = |x: (f32, f32), y: (f32, f32)| {
        let size = Vec3::new(x.1 - x.0, y.1 - y.0, LEAF);
        let at = Vec3::new((x.0 + x.1) * 0.5, (y.0 + y.1) * 0.5, 0.0);
        parts.block(size, 0.003, at, still);
    };
    bar((0.0, 0.115), (0.006, high));
    bar((wide - 0.115, wide), (0.006, high));
    bar((0.115, wide - 0.115), (0.006, 0.21));
    bar((0.115, wide - 0.115), (1.04, 1.20));
    bar((0.115, wide - 0.115), (high - 0.12, high));
    let middle = wide * 0.5;
    bar((middle - 0.0575, middle + 0.0575), (0.21, 1.04));
    bar((middle - 0.0575, middle + 0.0575), (1.20, high - 0.12));
    for (at, half) in panels() {
        // A thin field with a raised one on it, and a bead all round.
        let place = at.extend(0.0);
        let field = Vec3::new(half.x * 2.0 + 0.01, half.y * 2.0 + 0.01, 0.014);
        parts.block(field, 0.001, place, still);
        let raised = Vec3::new(half.x * 2.0 - 0.07, half.y * 2.0 - 0.07, 0.028);
        parts.block(raised, 0.009, place, still);
        for side in [-1.0_f32, 1.0] {
            for face in [-1.0_f32, 1.0] {
                let z = face * 0.012;
                let up = Vec3::new(0.016, half.y * 2.0, 0.018);
                let on = place + Vec3::new(side * (half.x - 0.006), 0.0, z);
                parts.block(up, 0.006, on, still);
                let along = Vec3::new(half.x * 2.0, 0.016, 0.018);
                let on = place + Vec3::new(0.0, side * (half.y - 0.006), z);
                parts.block(along, 0.006, on, still);
            }
        }
    }
    parts.mesh()
}

/// Knobs, a rose under each, the keyhole and three hinges.
pub(super) fn brass() -> MeshData {
    let mut parts = Parts::new();
    let at = Vec3::new(OPENING.x - 0.063, 0.98, 0.0);
    for face in [-1.0_f32, 1.0] {
        let out = Quat::from_rotation_x(face * PI * 0.5);
        let from = at + Vec3::Z * face * LEAF * 0.5;
        let foot = [
            (0.0, 0.0),
            (0.026, 0.0),
            (0.024, 0.005),
            (0.011, 0.008),
            (0.009, 0.026),
        ];
        let bulb = (3..=16).map(|k| {
            let round = k as f32 / 16.0 * PI;
            (0.0275 * round.sin(), 0.048 - 0.021 * round.cos())
        });
        let line: Vec<(f32, f32)> = foot.into_iter().chain(bulb).collect();
        parts.turned(&line, 28, from, out);
        parts.block(
            Vec3::new(0.02, 0.05, 0.004),
            0.0015,
            from - Vec3::Y * 0.11,
            Quat::IDENTITY,
        );
    }
    for y in [0.24, 1.0, 1.8] {
        let on = Vec3::new(-0.006, y, LEAF * 0.5 + 0.004);
        parts.rod(on - Vec3::Y * 0.05, on + Vec3::Y * 0.05, 0.0075, 12);
        for end in [-1.0, 1.0] {
            parts.egg(
                Vec3::new(0.008, 0.007, 0.008),
                on + Vec3::Y * end * 0.053,
                Quat::IDENTITY,
            );
        }
    }
    parts.mesh()
}

/// The frame: two posts, a head with a small cornice, and a worn sill in the water.
pub(super) fn frame() -> MeshData {
    let mut parts = Parts::new();
    let still = Quat::IDENTITY;
    let (half, high) = (OPENING.x * 0.5, OPENING.y);
    for side in [-1.0_f32, 1.0] {
        let x = side * (half + JAMB * 0.5);
        let size = Vec3::new(JAMB, high + 0.25, DEEP);
        parts.block(size, 0.004, Vec3::new(x, high * 0.5 - 0.125, 0.0), still);
        for face in [-1.0_f32, 1.0] {
            // The architrave, and the plinth it stands on.
            let z = face * (DEEP * 0.5 + 0.007);
            let at = Vec3::new(side * (half + JAMB * 0.62), high * 0.5, z);
            parts.block(Vec3::new(0.075, high + 0.1, 0.018), 0.006, at, still);
            let foot = Vec3::new(side * (half + JAMB * 0.6), 0.05, z + face * 0.004);
            parts.block(Vec3::new(0.09, 0.34, 0.03), 0.004, foot, still);
        }
        // What the leaf shuts against; on the side of the hinges there is no light through the crack.
        let deep = if side < 0.0 { 0.062 } else { 0.03 };
        let stop = Vec3::new(side * (half - 0.006), high * 0.5, deep * 0.5 - 0.027);
        parts.block(Vec3::new(0.012, high, deep), 0.002, stop, still);
    }
    let across = OPENING.x + JAMB * 2.0;
    let head = Vec3::Y * (high + JAMB * 0.5);
    parts.block(Vec3::new(across, JAMB, DEEP), 0.004, head, still);
    for (wide, tall, deep, y) in [
        (across + 0.012, 0.085, DEEP + 0.032, JAMB * 0.55),
        (across + 0.034, 0.016, DEEP + 0.056, JAMB * 1.02),
    ] {
        let at = Vec3::Y * (high + y);
        parts.block(Vec3::new(wide, tall, deep), 0.005, at, still);
    }
    parts.mesh()
}

/// The table: a top, four turned legs and an apron.
fn table() -> MeshData {
    let mut parts = Parts::new();
    let still = Quat::IDENTITY;
    let top = -TOP.y * 0.5;
    parts.block(TOP, 0.008, Vec3::Y * top, still);
    let apron = -TOP.y - 0.045;
    for (x, z) in [(1.0_f32, 0.0_f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let size = if x == 0.0 {
            Vec3::new(TOP.x - 0.12, 0.09, 0.018)
        } else {
            Vec3::new(0.018, 0.09, TOP.z - 0.12)
        };
        let at = Vec3::new(x * (TOP.x * 0.5 - 0.05), apron, z * (TOP.z * 0.5 - 0.05));
        parts.block(size, 0.002, at, still);
    }
    let tall = TABLE.y - FLOOR + 0.03;
    for (x, z) in [(1.0_f32, 1.0_f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let at = Vec3::new(x * (TOP.x * 0.5 - 0.05), 0.0, z * (TOP.z * 0.5 - 0.05));
        parts.block(
            Vec3::new(0.046, 0.13, 0.046),
            0.003,
            at + Vec3::Y * (-TOP.y - 0.065),
            still,
        );
        let long = tall - TOP.y - 0.13;
        let turned = [
            (0.0, 0.0),
            (0.011, 0.0),
            (0.017, 0.03),
            (0.013, 0.07),
            (0.02, 0.10),
            (0.0225, 0.36),
            (0.021, 0.76),
            (0.014, 0.84),
            (0.022, 0.89),
            (0.015, 0.94),
            (0.023, 1.0),
            (0.0, 1.0),
        ]
        .map(|(r, y)| (r, if y < 0.2 { y } else { y * long }));
        parts.turned(&turned, 20, at - Vec3::Y * tall, still);
    }
    parts.mesh()
}

/// The dust on the table, with a clean place in it the shape of the goggles.
fn dust() -> Texture2D {
    let (wide, high) = (512_u32, 364_u32);
    let mut texels = Vec::with_capacity((wide * high * 4) as usize);
    for y in 0..high {
        for x in 0..wide {
            let at = Vec2::new(
                (x as f32 / wide as f32 - 0.5) * TOP.x,
                (y as f32 / high as f32 - 0.5) * TOP.z,
            );
            // The shell of the goggles, turned as they are to lie.
            let own = Vec2::from_angle(-0.3).rotate(at);
            let from = (own.abs() - Vec2::new(0.1, 0.038)).max(Vec2::ZERO).length();
            // And the two eyecups behind it.
            let cup = Vec2::new(own.x.abs() - 0.034, own.y + 0.052).length() - 0.027;
            let off = from.min(cup.max(0.0));
            let clean = smooth((off - 0.002) / 0.014);
            // It lies thickest right round where something has stood.
            let rim = 0.20 * (-((off - 0.022) / 0.012).powi(2)).exp();
            let edge = (Vec2::new(TOP.x, TOP.z) * 0.5 - at.abs()).min_element();
            // Finer and coarser patches, as it falls.
            let speck = |size: u32, seed: u32| {
                let cell =
                    (x / size).wrapping_mul(0x9e37_79b1) ^ (y / size).wrapping_mul(0x85eb_ca77);
                let mixed = (cell ^ seed).wrapping_mul(0xc2b2_ae3d);
                ((mixed ^ (mixed >> 15)) % 1024) as f32 / 1024.0
            };
            let cover = 0.13 + 0.09 * speck(1, 3) + 0.05 * speck(2, 5) + 0.03 * speck(5, 7) + rim;
            let alpha = cover * clean * (0.35 + 0.65 * smooth(edge / 0.13)) * smooth(edge / 0.03);
            texels.extend([196, 186, 170, (alpha.clamp(0.0, 1.0) * 255.0) as u8]);
        }
    }
    Texture2D::from_rgba8(wide, high, texels)
}

/// The place the goggles have kept clean: their shell and the two eyecups behind it, seen from above. Its rim lies under
/// the dust, or it would be cut out.
fn patch() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut fan = |middle: Vec2, rim: &dyn Fn(f32) -> Vec2| {
        const SIDES: u16 = 40;
        let first = mesh.vertices.len() as u16;
        let around = (0..SIDES).map(|k| middle + rim(f32::from(k) / f32::from(SIDES) * TAU));
        for at in std::iter::once(middle).chain(around) {
            let uv = [at.x / 0.2 + 0.5, at.y / 0.2 + 0.5];
            (mesh.vertices).push(Vertex::new([at.x, 0.0, at.y], [0.0, 1.0, 0.0], uv));
        }
        for k in 0..SIDES {
            let (a, b) = (first + 1 + k, first + 1 + (k + 1) % SIDES);
            mesh.indices.extend([first, b, a]);
        }
    };
    let corner = |angle: f32| {
        let way = Vec2::from_angle(angle);
        // Nearly a box, with round corners.
        let far = ((way.x / 0.124).abs().powi(8) + (way.y / 0.062).abs().powi(8)).powf(-0.125);
        way * far
    };
    fan(Vec2::ZERO, &corner);
    for side in [-1.0, 1.0] {
        fan(Vec2::new(side * 0.034, -0.052), &|angle| {
            Vec2::from_angle(angle) * 0.047
        });
    }
    mesh
}

/// A cut stone mirrors the sky on its facets, and through them one sees those of its far side, each with a piece of the
/// sky from somewhere else: most are dark, and the few that catch the sun split it. Uniforms: 0 = how much of a star it
/// is, the time, and how much of the night there is; 1 = where the sun is.
const STONE_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let star = model.custom[0].x;
    let time = model.custom[0].y;
    let night = model.custom[0].z;
    let sun = normalize(model.custom[1].xyz);
    let way = normalize(in.world_pos - scene.camera_pos.xyz);
    let n = normalize(in.world_normal);
    let facing = clamp(-dot(way, n), 0.0, 1.0);
    let out = reflect(way, n);
    var c = sky_at_dawn(out, sun, time) * (0.07 + 0.60 * pow(1.0 - facing, 4.0)) * select(0.55, 1.0, out.y > 0.0);
    // The far side: two sets of kites that point against each other.
    let side = (atan2(in.uv.y, in.uv.x) / 6.2831853 + 0.5) * 16.0;
    let ring = floor(length(in.uv) * 3.4 + abs(fract(side) - 0.5) * 1.6);
    let cell = vec2<f32>(floor(side) + 40.0 * step(0.0, n.y), ring);
    let leans = vec3<f32>(hash(cell + 1.3), hash(cell + 4.7), hash(cell + 8.9)) * 2.0 - 1.0;
    let back = normalize(reflect(refract(way, n, 0.42), normalize(n + leans * 0.9)));
    c += sky_at_dawn(vec3<f32>(back.x, abs(back.y), back.z), sun, time) * (0.08 + 1.5 * pow(hash(cell + 2.1), 2.5));
    // At night it is dark in there but for the colours of what stands round it.
    c *= mix(1.0, 0.13, night);
    // Every colour leaves it another way: a facet that catches a light has one, and as it turns the next.
    let turn = dot(back, normalize(leans + vec3<f32>(0.0, 0.3, 0.0))) * 1.7 + hash(cell + 3.3);
    let one = 0.5 + 0.5 * cos(6.2831853 * (turn + vec3<f32>(0.0, 0.33, 0.67)));
    let catches = pow(hash(cell + 6.6), 3.0) * smoothstep(-0.2, 0.9, dot(back, normalize(vec3<f32>(sun.x, 0.5, sun.z))));
    c += one * one * catches * mix(2.2, 3.4, night);
    let glare = max(dot(back, sun), 0.0);
    c += (0.35 + 0.65 * one) * (pow(glare, 60.0) * 9.0 + pow(glare, 9.0) * 1.6) * (1.0 - 0.6 * night);
    return vec4<f32>(mix(c, vec3<f32>(5.5, 6.4, 7.0), star), 1.0);
}
";

/// The diamond, one metre from its girdle to its middle.
fn stone() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let ring = |r: f32, y: f32, from: f32| {
        (0..16).map(move |k| {
            let angle = (k as f32 + from) / 16.0 * TAU;
            Vec3::new(angle.cos() * r, y, angle.sin() * r)
        })
    };
    let table: Vec<Vec3> = ring(0.55, 0.38, 0.0).collect();
    let girdle: Vec<Vec3> = ring(1.0, 0.0, 0.5).collect();
    // Between the girdle and the point below every other edge is a little out, which cuts it into kites.
    let below: Vec<Vec3> = (ring(0.52, -0.5, 0.5).enumerate())
        .map(|(k, at)| {
            if k % 2 == 0 {
                at
            } else {
                at * Vec3::new(0.86, 1.0, 0.86)
            }
        })
        .collect();
    let mut face = |a: Vec3, b: Vec3, c: Vec3| {
        let mut normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let (mut b, mut c) = (b, c);
        if normal.dot(a + b + c) < 0.0 {
            (normal, b, c) = (-normal, c, b);
        }
        for p in [a, b, c] {
            mesh.indices.push(mesh.vertices.len() as u16);
            let uv = [p.x, p.z];
            (mesh.vertices).push(Vertex::new(p.to_array(), normal.to_array(), uv));
        }
    };
    for k in 0..16 {
        let next = (k + 1) % 16;
        face(Vec3::Y * 0.38, table[k], table[next]);
        face(table[k], girdle[k], table[next]);
        face(table[next], girdle[k], girdle[next]);
        face(girdle[k], girdle[next], below[k]);
        face(girdle[next], below[next], below[k]);
        face(below[k], below[next], Vec3::NEG_Y * 1.05);
    }
    mesh
}

/// Its white paint.
pub(super) fn paint(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<StandardMaterial> {
    let paint = (ctx.material(scene, "paint", 0.55)?)
        .with_normal_scale(0.07)
        .with_rim(0.0)
        .with_color_hex(0xe6_e2_d8);
    // It has been painted over so often that only the cracks are left of what was there before.
    Ok(StandardMaterial {
        albedo_map: None,
        ..paint
    })
}

/// What its knobs and hinges are of.
pub(super) fn polish() -> StandardMaterial {
    StandardMaterial::new([0.72, 0.50, 0.22], 1.0, 0.4).with_rim(0.0)
}

impl Threshold {
    /// Builds all of it.
    pub fn new(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<(Self, Uses)> {
        let paint = paint(ctx, scene)?;
        let mut old = BuildCtx {
            assets: ctx.assets,
            dir: "observatory",
        };
        let brass_stuff = polish();
        let wood = (old.material(scene, "wood", 1.3)?)
            .with_color_hex(0xb9_a4_8c)
            .with_normal_scale(0.05)
            .with_rim(0.0);
        let mut uses = Uses::default();
        let whole = scene.add_group("last-door", Transform::IDENTITY);
        let hang = |scene: &mut Scene, mesh, stuff, name: &str, at: Vec3, on: NodeId| {
            let node = scene.add(
                Mesh::new(Geometry::custom(mesh), stuff)
                    .with_name(name)
                    .with_position(at),
            );
            scene.graph_mut().set_parent(node, Some(on));
            node
        };
        hang(scene, painted(frame()), paint, "door-frame", DOOR, whole);
        let sill = {
            let mut parts = Parts::new();
            let size = Vec3::new(OPENING.x + 0.12, 0.16, DEEP + 0.12);
            parts.block(size, 0.012, Vec3::Y * -0.075, Quat::IDENTITY);
            parts.mesh()
        };
        hang(scene, sill, wood, "door-sill", DOOR, whole);
        let turns = hang(scene, painted(leaf()), paint, "door-leaf", HINGE, whole);
        let fittings = hang(scene, brass(), brass_stuff, "door-brass", Vec3::ZERO, turns);
        uses.leaf = vec![turns, fittings];

        // As far as the sea wets it, it is darker and shines.
        let [wet, dark] = {
            let mut parts = Parts::new();
            for side in [-1.0_f32, 1.0] {
                let at = Vec3::new(side * (OPENING.x + JAMB) * 0.5, -0.03, 0.0);
                let size = Vec3::new(JAMB + 0.024, 0.13, DEEP + 0.072);
                parts.block(size, 0.004, at, Quat::IDENTITY);
            }
            let mut legs = Parts::new();
            for (x, z) in [(1.0_f32, 1.0_f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let out = Vec3::new(x * (TOP.x * 0.5 - 0.05), 0.0, z * (TOP.z * 0.5 - 0.05));
                let at = (TABLE + out).with_y(DOOR.y);
                legs.rod(at - Vec3::Y * 0.12, at + Vec3::Y * 0.025, 0.0232, 16);
            }
            [parts, legs].map(Parts::mesh)
        };
        let soaked = StandardMaterial::new([0.30, 0.31, 0.27], 0.0, 0.14).with_rim(0.0);
        hang(scene, wet, soaked, "door-wet", DOOR, whole);
        let black = StandardMaterial::new([0.045, 0.026, 0.017], 0.0, 0.12).with_rim(0.0);
        hang(scene, dark, black, "table-wet", Vec3::ZERO, whole);

        let desk = hang(scene, table(), wood, "table", TABLE, whole);
        // Where there is no dust the wood still has its polish.
        let patch = scene.add(
            Mesh::new(
                Geometry::custom(patch()),
                wood.with_color_hex(0xdc_be_98)
                    .with_roughness(0.34)
                    .with_clearcoat(0.35, 0.22),
            )
            .with_name("table-patch")
            .with_position(TABLE + Vec3::Y * 0.0004)
            .with_rotation(Quat::from_rotation_y(0.3))
            .with_cast_shadow(false),
        );
        scene.graph_mut().set_parent(patch, Some(whole));
        let film = StandardMaterial::new([1.0; 3], 0.0, 0.95)
            .with_albedo_map(crate::assets::register(scene, &dust()))
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false)
            .with_rim(0.0);
        let film = scene.add(
            Mesh::new(PlaneGeometry::new(TOP.x, TOP.z), film)
                .with_name("table-dust")
                .with_position(TABLE + Vec3::Y * 0.0008)
                .with_cast_shadow(false),
        );
        scene.graph_mut().set_parent(film, Some(whole));
        let _ = desk;
        uses.table = vec![patch];

        // The goggles, on their clean place, turned to whoever comes.
        let lie = Pose3::new(TABLE + Vec3::Y * viewer::REST, Quat::from_rotation_y(0.3));
        let goggles = scene.add_group("laid-goggles", Transform::IDENTITY);
        let mut screen = None;
        for part in viewer::spawn(scene, lie).parts {
            scene.graph_mut().set_parent(part, Some(goggles));
            screen = screen.or(scene.shader_mut(part).map(|_| part));
        }
        let glass = ShaderMaterial::from_fragment(format!("{DAWN_WGSL}{STONE_WGSL}"));
        let stone = scene.add(
            Mesh::from_shader(Geometry::custom(stone()), glass)
                .with_name("diamond")
                .with_cast_shadow(false)
                .with_scale(Vec3::splat(STONE)),
        );
        // The evening of the other room falls out over the water.
        // It is as narrow as the doorway, for there is no wall beside that.
        let from = DOOR + Vec3::new(0.0, 1.6, -1.0);
        let to = DOOR + Vec3::new(0.25, 0.0, 1.6);
        let light = SpotLight::new(from, (to - from).normalize(), 0xff_b4_68, 0.0, 16.0, 0.4)
            .with_cast_shadow(true);
        let light = scene.add_spot_light(light);

        let [warm, cool] = [(0xff_a0_50, 1.7), (0xd8_ea_ff, 2.6)]
            .map(|(hex, far)| scene.add_point_light(PointLight::new(Vec3::ZERO, hex, 0.0, far)));

        let post = Vec3::new(JAMB, OPENING.y, DEEP);
        for side in [-1.0, 1.0] {
            let at = Vec3::new(side * (OPENING.x + JAMB) * 0.5, OPENING.y * 0.5, 0.0);
            uses.solid.push(Collider::cuboid(DOOR + at, post));
        }
        Ok((
            Self {
                whole,
                leaf: turns,
                goggles,
                screen,
                stone,
                light,
                warm,
                cool,
            },
            uses,
        ))
    }

    /// Draws it as `door` has it, and returns how much of a star the diamond is.
    pub fn draw(&self, scene: &mut Scene, door: &LastDoor, time: f32) -> f32 {
        if let Some(leaf) = scene.transform_mut(self.leaf) {
            // It opens towards whoever stands before it.
            leaf.rotation = Quat::from_rotation_y(-door.leaf());
        }
        scene.set_visible(self.whole, true);
        let laid = door.laid();
        scene.set_visible(self.goggles, laid.is_some());
        if let Some(light) = scene.spot_lights_mut().get_mut(self.light) {
            // By day the sky outshines it, until the door opens.
            let night = door.night();
            let calm = 13.0 + 17.0 * night + 9.0 * door.stirs();
            light.intensity = door.lights() * (calm + 40.0 * door.flood());
        }
        if let Some(warm) = scene.point_lights_mut().get_mut(self.warm) {
            warm.position = DOOR + Vec3::new(0.0, 1.15, -0.30);
            warm.intensity = 1.5 * door.lights() * door.glare();
        }
        // Without its diamond there is nothing on.
        if let Some(tube) = self.screen.and_then(|screen| scene.shader_mut(screen)) {
            tube.uniforms[0][0] = laid.map_or(0.0, |t| ((t - 2.2) / 0.9).clamp(0.0, 1.0));
        }
        let k = laid.map_or(0.0, |t| ((t - 1.2) / RISES).clamp(0.0, 1.0));
        let from = TABLE + Vec3::new(0.0, viewer::REST + 0.03, 0.05);
        let high = from + Vec3::Y * 1.05 * smooth(k * 2.6);
        // First straight up before one's eyes, where it hangs for a second, and then away.
        let gone = ((k - 0.48) / 0.52).clamp(0.0, 1.0).powi(3);
        let at = high.lerp(DOOR + STAR.normalize() * AWAY, gone);
        let grown = 1.0 + 2.4 * smooth(k * 2.6);
        scene.set_visible(self.stone, laid.is_some() && k < 1.0);
        if let Some(cool) = scene.point_lights_mut().get_mut(self.cool) {
            cool.position = at + Vec3::Z * 0.12;
            cool.intensity = 0.9 * smooth(k * 6.0) * (1.0 - smooth(gone * 40.0));
        }
        if let Some(stone) = scene.transform_mut(self.stone) {
            stone.position = at;
            // A little towards whoever looks at it.
            stone.rotation = Quat::from_rotation_x(0.45) * Quat::from_rotation_y(time * 0.45);
            stone.scale = Vec3::splat(STONE * grown * (1.0 + gone * 26.0));
        }
        if let Some(stuff) = scene.shader_mut(self.stone) {
            // What it is of a stone and what of a star.
            stuff.uniforms[0] = [smooth((k - 0.70) / 0.25), time, door.night(), 0.0];
            stuff.uniforms[1] = SUN.extend(0.0).to_array();
        }
        smooth((k - 0.9) / 0.1)
    }
}
