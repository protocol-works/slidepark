//! The door, plain and white, with nothing round it; the small table beside it; and what becomes of the
//! goggles and the diamond.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::diamond::Diamond;
use super::state::{HINGE, LastDoor, smooth};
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

/// How bright the light out of the doorway is by day, and the one in it.
const BY_DAY: f32 = 13.0;
const WARM: f32 = 1.5;

/// What of it moves.
#[derive(Clone, Copy, Debug)]
pub(super) struct Threshold {
    whole: NodeId,
    leaf: NodeId,
    /// The dust on the table.
    dust: NodeId,
    goggles: NodeId,
    /// The tube of the goggles.
    screen: Option<NodeId>,
    diamond: Diamond,
    light: usize,
    /// In the doorway, on the inner sides of the posts and of the leaf.
    warm: usize,
    /// At night: before the leaf, so that it is white among all the colours and one sees its panels; and over the table.
    white: usize,
    lamp: usize,
}

/// What the player can use: the parts of the table and of the leaf.
#[derive(Clone, Debug, Default)]
pub(super) struct Uses {
    pub table: Vec<NodeId>,
    pub leaf: Vec<NodeId>,
}

/// What is solid of the posts. They stand with an edge to the front: whoever walks at one slides past it, and is not
/// stopped by it.
pub(super) fn posts() -> [Collider; 2] {
    [-1.0_f32, 1.0].map(|side| Collider::Box {
        center: DOOR + Vec3::new(side * (OPENING.x * 0.5 + 0.07), OPENING.y * 0.5, 0.0),
        half_extents: Vec3::new(0.05, OPENING.y * 0.5, 0.05),
        rotation: Quat::from_rotation_y(PI * 0.25),
    })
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
        // Where two of them meet there is a joint, and no groove.
        parts.block(size, 0.0015, at, still);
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
        parts.add(&raised(half - 0.035), Mat4::from_translation(place));
        for side in [-1.0_f32, 1.0] {
            for face in [-1.0_f32, 1.0] {
                // A step back from the face of the leaf, which is a line one can see, and not a hair.
                let z = face * 0.008;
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

/// A field of twice `half`, raised to either side: flat, with a slope all round that is wide enough to be seen from
/// across a room.
fn raised(half: Vec2) -> MeshData {
    const SLOPE: f32 = 0.025;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let corners = [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for face in [-1.0_f32, 1.0] {
        let low = corners.map(|(x, y)| Vec3::new(x * half.x, y * half.y, face * 0.005));
        let top = half - SLOPE;
        let high = corners.map(|(x, y)| Vec3::new(x * top.x, y * top.y, face * 0.014));
        let mut quad = |q: [Vec3; 4]| {
            let normal = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Z) * face;
            let base = mesh.vertices.len() as u16;
            for at in q {
                (mesh.vertices).push(Vertex::new(at.to_array(), normal.to_array(), [0.0; 2]));
            }
            // From behind it is wound the other way round.
            let order = if face > 0.0 {
                [0, 1, 2, 0, 2, 3]
            } else {
                [0, 2, 1, 0, 3, 2]
            };
            mesh.indices.extend(order.map(|k| base + k));
        };
        quad(high);
        for k in 0..4 {
            let next = (k + 1) % 4;
            quad([low[k], low[next], high[next], high[k]]);
        }
    }
    mesh
}

/// The knobs, with a rose under each.
pub(super) fn knobs() -> MeshData {
    let mut parts = Parts::new();
    for face in [-1.0_f32, 1.0] {
        let out = Quat::from_rotation_x(face * PI * 0.5);
        let from = KNOB + Vec3::Z * face * LEAF * 0.5;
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
    }
    parts.mesh()
}

/// Where the knobs are, in the middle of the leaf.
const KNOB: Vec3 = Vec3::new(OPENING.x - 0.063, 0.98, 0.0);

/// The rest of its brass: the keyhole and three hinges.
pub(super) fn hinges() -> MeshData {
    let mut parts = Parts::new();
    for face in [-1.0_f32, 1.0] {
        let from = KNOB + Vec3::Z * face * LEAF * 0.5;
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
            // They sit deep in the post, or the round of their backs would show beside it.
            let z = face * (DEEP * 0.5 + 0.001);
            let at = Vec3::new(side * (half + JAMB * 0.62), high * 0.5, z);
            parts.block(Vec3::new(0.075, high + 0.1, 0.030), 0.012, at, still);
            let foot = Vec3::new(side * (half + JAMB * 0.6), 0.05, z + face * 0.005);
            parts.block(Vec3::new(0.09, 0.34, 0.040), 0.004, foot, still);
        }
        // What the leaf shuts against; on the side of the hinges there is no light through the crack.
        let deep = if side < 0.0 { 0.062 } else { 0.03 };
        let stop = Vec3::new(side * (half - 0.006), high * 0.5, deep * 0.5 - 0.027);
        parts.block(Vec3::new(0.012, high, deep), 0.002, stop, still);
    }
    let across = OPENING.x + JAMB * 2.0;
    let head = Vec3::Y * (high + JAMB * 0.5);
    parts.block(Vec3::new(across, JAMB, DEEP), 0.004, head, still);
    for (wide, tall, deep, y, round) in [
        (across + 0.012, 0.085, DEEP + 0.032, JAMB * 0.55, 0.012),
        (across + 0.034, 0.016, DEEP + 0.056, JAMB * 1.02, 0.005),
    ] {
        let at = Vec3::Y * (high + y);
        parts.block(Vec3::new(wide, tall, deep), round, at, still);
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
            let clean = smooth((off - 0.002) / 0.026);
            // It lies thickest right round where something has stood.
            let rim = 0.08 * (-((off - 0.022) / 0.012).powi(2)).exp();
            let edge = (Vec2::new(TOP.x, TOP.z) * 0.5 - at.abs()).min_element();
            // Finer and coarser patches, as it falls.
            let speck = |size: u32, seed: u32| {
                let cell =
                    (x / size).wrapping_mul(0x9e37_79b1) ^ (y / size).wrapping_mul(0x85eb_ca77);
                let mixed = (cell ^ seed).wrapping_mul(0xc2b2_ae3d);
                ((mixed ^ (mixed >> 15)) % 1024) as f32 / 1024.0
            };
            // And where it has been blown about.
            let drift = 0.06
                * ((at.x * 31.0 + 1.9 * (at.y * 23.0).sin()).sin()
                    + (at.y * 43.0 - 1.4 * (at.x * 37.0 + 0.7).sin()).sin())
                * 0.5;
            let fine = 0.09 * speck(1, 3) + 0.05 * speck(2, 5) + 0.03 * speck(5, 7);
            let cover = 0.13 + drift + fine + rim;
            let alpha = cover * clean * (0.20 + 0.80 * smooth(edge / 0.13)) * smooth(edge / 0.03);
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
            // The grain of the table goes on in it.
            let uv = (Vec2::from_angle(-0.3).rotate(at) + Vec2::new(TOP.x, TOP.z) * 0.5).to_array();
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
        hang(
            scene,
            hinges(),
            brass_stuff,
            "door-hinges",
            Vec3::ZERO,
            turns,
        );
        // Only its knobs are outlined, or there would be a bright line all round the leaf.
        uses.leaf = vec![hang(
            scene,
            knobs(),
            brass_stuff,
            "door-knobs",
            Vec3::ZERO,
            turns,
        )];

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
        let diamond = Diamond::new(scene);
        // The evening of the other room falls out over the water.
        // It is as narrow as the doorway, for there is no wall beside that.
        let from = DOOR + Vec3::new(0.0, 1.6, -1.0);
        let to = DOOR + Vec3::new(0.0, 0.0, 1.6);
        let light = SpotLight::new(from, (to - from).normalize(), 0xff_b4_68, 0.0, 16.0, 0.4)
            // Soft over most of its width, or its edge stands on the post.
            .with_angles(0.10, 0.42)
            .with_cast_shadow(true);
        let light = scene.add_spot_light(light);

        let [warm, white, lamp] = [
            (DOOR + Vec3::new(0.0, 1.15, -0.30), 0xff_a0_50, 1.7),
            (DOOR + Vec3::new(-1.6, 2.4, 2.7), 0xd6_de_ff, 6.0),
            (TABLE + Vec3::new(-0.16, 0.6, 0.10), 0xff_e0_c4, 1.6),
        ]
        .map(|(at, hex, far)| scene.add_point_light(PointLight::new(at, hex, 0.0, far)));
        Ok((
            Self {
                whole,
                leaf: turns,
                dust: film,
                goggles,
                screen,
                diamond,
                light,
                warm,
                white,
                lamp,
            },
            uses,
        ))
    }

    /// Takes all of it to where the door is to stand, once and for all.
    pub fn stand(&self, scene: &mut Scene, at: &Pose3) {
        if let Some(whole) = scene.transform_mut(self.whole) {
            (whole.position, whole.rotation) = (at.position, at.rotation);
        }
        if let Some(light) = scene.spot_lights_mut().get_mut(self.light) {
            light.position = at.position + at.rotation * light.position;
            light.direction = at.rotation * light.direction;
        }
        for light in [self.warm, self.white, self.lamp] {
            if let Some(light) = scene.point_lights_mut().get_mut(light) {
                light.position = at.position + at.rotation * light.position;
            }
        }
    }

    /// Leaves out what is too fine for whoever stays far away: there the top of the table is no deeper than a pixel, and
    /// its dust would only twinkle.
    pub fn stay_afar(&self, scene: &mut Scene) {
        scene.set_visible(self.dust, false);
    }

    /// How bright its own light is, as a share of what it is there.
    pub fn dim(&self, scene: &mut Scene, share: f32) {
        if let Some(light) = scene.spot_lights_mut().get_mut(self.light) {
            light.intensity = share * BY_DAY;
        }
        if let Some(light) = scene.point_lights_mut().get_mut(self.warm) {
            light.intensity = share * WARM;
        }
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
            let calm = BY_DAY + 17.0 * night + 9.0 * door.stirs();
            light.intensity = door.lights() * (calm + 40.0 * door.flood());
        }
        let (night, lamps) = (door.night(), door.lamps());
        for (light, bright) in [
            (self.warm, WARM * door.lights() * door.glare()),
            // The edge of the leaf comes very near it as that swings open.
            (
                self.white,
                2.1 * lamps * (1.0 - 0.7 * smooth((door.leaf() - 0.44) / 0.22)),
            ),
            (self.lamp, 1.2 * lamps),
        ] {
            if let Some(light) = scene.point_lights_mut().get_mut(light) {
                light.intensity = bright;
            }
        }
        // Without its diamond there is nothing on.
        if let Some(tube) = self.screen.and_then(|screen| scene.shader_mut(screen)) {
            tube.uniforms[0][0] = laid.map_or(0.0, |t| ((t - 2.2) / 0.9).clamp(0.0, 1.0));
        }
        self.diamond.draw(scene, laid, night, time)
    }
}
