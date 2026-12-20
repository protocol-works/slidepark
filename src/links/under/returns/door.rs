//! An ordinary office door in the wall of a slide, as tall as a door is, and so bent round the
//! bore to fit. There is a light on behind it.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::stretch::{
    Finish, PLACE_WGSL, Stretch, THROUGH_THE_WALL_WGSL, fixture, put, sliced, whereabouts,
};
use super::{cut, office};
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// The leaf: how wide and tall, and where its glass is: middle and half size. Metres.
const LEAF: Vec2 = Vec2::new(0.80, 1.86);
const PANE: (Vec2, Vec2) = (Vec2::new(-0.10, 1.31), Vec2::new(0.135, 0.36));
/// The side its hinges are on: the far one for whoever comes along the slide.
const HINGES: f32 = 1.0;
/// How far the last one stands open.
const AJAR: f32 = 1.45;
/// How much of the lean of the slide it loses on the way: some, as the room is nearly level.
const RIGHTED: f32 = 0.5;
/// Its foot is this far round from the bottom of the tube, clear of the stream, in radians.
pub(super) const FOOT: f32 = 0.68;
/// The radius of the tube it is in.
const RADIUS: f32 = 0.85;
/// The colour of the light inside, and of the tube's own lamps.
const INSIDE: [f32; 3] = [0.92, 1.0, 0.90];
const LAMPS: [f32; 4] = [0.95, 1.0, 0.72, 0.0];
/// The part of the hall's signs that says who may come in.
const SIGN: [f32; 4] = [0.0025, 0.7650, 0.2925, 0.8365];

/// What the leaf is made of, open or shut: its wood, its metal, and the dark of its keyhole.
pub(super) const MADE_OF: [(u32, Finish); 3] = [
    (0x8e6e44, Finish::Veneer),
    (0x6c6d67, Finish::Steel(0.0)),
    (0x0c0c0b, Finish::Paint(0.1)),
];

/// The light that comes through it on the rest of the tube. Uniform 0 = its colour, `w` = how
/// much; 5 = where it comes from; 6 = the way it shines.
const SPILL_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let here = place(in.world_pos);
    let way = model.custom[5].xyz - in.world_pos;
    let far = dot(way, way);
    let l = way / sqrt(far);
    let falls = max(dot(here.inward, l), 0.0) * pow(max(dot(-l, model.custom[6].xyz), 0.0), 1.3) / (far + 0.22);
    let stain = 0.75 + 0.35 * noise2(vec2<f32>(here.s * 9.0, here.phi * 5.0));
    let edge = smoothstep(3.0, 1.6, abs(here.s));
    return vec4<f32>(model.custom[0].rgb * falls * model.custom[0].w * stain * edge, 1.0);
}
"#;

/// `mesh` with its first two axes exchanged.
fn turned(mut mesh: MeshData) -> MeshData {
    for v in &mut mesh.vertices {
        v.pos.swap(0, 1);
        v.normal.swap(0, 1);
    }
    mesh
}

/// Bends what is modelled flat, right, up and towards the room, on to the wall of the tube along
/// `rail`, as a door whose middle is at `s` on the `side` given: `1.0` for the right.
pub(super) fn bent(mesh: &MeshData, rail: &Rail, s: f32, side: f32) -> MeshData {
    // Cut up the way it bends round the bore, and the way it bends along it.
    let mut mesh = turned(sliced(&turned(sliced(mesh, 0.055)), 0.09));
    let curve = rail.turn(s).abs();
    for v in &mut mesh.vertices {
        let [x, y, z] = v.pos;
        let phi = side * (FOOT + y / RADIUS);
        // The wall is longer than the middle of the tube on the outside of the bend.
        let longer = 1.0 + curve * RADIUS * phi.sin().abs();
        let here = Stretch::about(rail, s - side * x / longer);
        let right = -here.along * side;
        let inward = -here.out(phi);
        let climb = inward.cross(right);
        v.pos = here.spot(0.0, phi, RADIUS - z).to_array();
        let n = Vec3::from(v.normal);
        v.normal = (right * n.x + climb * n.y + inward * n.z)
            .normalize_or(inward)
            .to_array();
    }
    mesh
}

/// The frame it hangs in: jambs, head, stop and a worn threshold.
fn frame() -> (Parts, Parts) {
    let (mut paint, mut metal) = (Parts::new(), Parts::new());
    let half = LEAF.x * 0.5;
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    for side in [-1.0_f32, 1.0] {
        let x = side * (half + 0.034);
        paint.block(
            Vec3::new(0.062, LEAF.y + 0.07, 0.062),
            0.006,
            at(x, LEAF.y * 0.5 + 0.034, 0.026),
            Quat::IDENTITY,
        );
        // The architrave, flat on the wall outside it.
        paint.block(
            Vec3::new(0.060, LEAF.y + 0.13, 0.020),
            0.005,
            at(x + side * 0.055, LEAF.y * 0.5 + 0.06, 0.008),
            Quat::IDENTITY,
        );
    }
    paint.block(
        Vec3::new(LEAF.x + 0.13, 0.062, 0.062),
        0.006,
        at(0.0, LEAF.y + 0.034, 0.026),
        Quat::IDENTITY,
    );
    paint.block(
        Vec3::new(LEAF.x + 0.24, 0.060, 0.020),
        0.005,
        at(0.0, LEAF.y + 0.089, 0.008),
        Quat::IDENTITY,
    );
    metal.block(
        Vec3::new(LEAF.x + 0.02, 0.07, 0.016),
        0.005,
        at(0.0, -0.036, 0.008),
        Quat::IDENTITY,
    );
    for y in [0.22, 0.96, 1.66] {
        let x = HINGES * (half + 0.003);
        metal.rod(at(x, y - 0.05, 0.046), at(x, y + 0.05, 0.046), 0.0075, 10);
        metal.egg(Vec3::splat(0.0085), at(x, y + 0.053, 0.046), Quat::IDENTITY);
    }
    (paint, metal)
}

/// The leaf with what is screwed to it: wood, then metal, then the rubber and the paint.
fn leaf() -> (Parts, Parts, Parts) {
    let (mut wood, mut metal, mut dark) = (Parts::new(), Parts::new(), Parts::new());
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    // In four pieces, round the glass.
    let (middle, half) = PANE;
    let (left, right) = (-LEAF.x * 0.5 + 0.003, LEAF.x * 0.5 - 0.003);
    let (foot, head) = (0.004, LEAF.y - 0.004);
    let mut board = |low: Vec2, high: Vec2| {
        let (size, at) = (high - low, (low + high) * 0.5);
        let thick = Vec3::new(size.x, size.y, 0.036);
        wood.cuboid(thick, at.extend(0.012), Quat::IDENTITY);
    };
    let (low, high) = (middle - half, middle + half);
    board(Vec2::new(left, foot), Vec2::new(right, low.y));
    board(Vec2::new(left, high.y), Vec2::new(right, head));
    board(Vec2::new(left, low.y), Vec2::new(low.x, high.y));
    board(Vec2::new(high.x, low.y), Vec2::new(right, high.y));
    // A moulding planted on it below, and a raised field within.
    let (wide, low, high) = (0.29, 0.335, 0.845);
    for side in [-1.0_f32, 1.0] {
        let x = side * wide;
        wood.block(
            Vec3::new(0.026, high - low + 0.026, 0.016),
            0.006,
            at(x, (low + high) * 0.5, 0.034),
            Quat::IDENTITY,
        );
        let y = if side < 0.0 { low } else { high };
        wood.block(
            Vec3::new(wide * 2.0, 0.026, 0.016),
            0.006,
            at(0.0, y, 0.034),
            Quat::IDENTITY,
        );
    }
    wood.block(
        Vec3::new(wide * 2.0 - 0.11, high - low - 0.11, 0.012),
        0.005,
        at(0.0, (low + high) * 0.5, 0.031),
        Quat::IDENTITY,
    );
    // Beads round the glass.
    for side in [-1.0_f32, 1.0] {
        wood.block(
            Vec3::new(0.018, half.y * 2.0 + 0.036, 0.014),
            0.005,
            at(middle.x + side * (half.x + 0.009), middle.y, 0.035),
            Quat::IDENTITY,
        );
        wood.block(
            Vec3::new(half.x * 2.0, 0.018, 0.014),
            0.005,
            at(middle.x, middle.y + side * (half.y + 0.009), 0.035),
            Quat::IDENTITY,
        );
    }
    // The kicking plate and its screws.
    metal.block(
        Vec3::new(LEAF.x - 0.10, 0.20, 0.003),
        0.001,
        at(0.0, 0.16, 0.031),
        Quat::IDENTITY,
    );
    for x in [-0.33, -0.11, 0.11, 0.33] {
        for y in [0.08, 0.24] {
            metal.egg(
                Vec3::new(0.005, 0.005, 0.002),
                at(x, y, 0.0335),
                Quat::IDENTITY,
            );
        }
    }
    // A lever on a plate, the lock under it.
    let grip = at(-HINGES * (LEAF.x * 0.5 - 0.065), 0.96, 0.030);
    metal.block(
        Vec3::new(0.042, 0.19, 0.007),
        0.003,
        grip + at(0.0, -0.03, 0.002),
        Quat::IDENTITY,
    );
    metal.bent(
        &[
            grip + at(0.0, 0.02, 0.0),
            grip + at(0.0, 0.02, 0.034),
            grip + at(HINGES * 0.012, 0.02, 0.050),
            grip + at(HINGES * 0.060, 0.018, 0.053),
            grip + at(HINGES * 0.118, 0.014, 0.050),
        ],
        0.0095,
        12,
    );
    metal.egg(
        Vec3::splat(0.0098),
        grip + at(HINGES * 0.118, 0.014, 0.050),
        Quat::IDENTITY,
    );
    metal.turned(
        &[(0.0, 0.0), (0.011, 0.0), (0.011, 0.006), (0.0, 0.007)],
        16,
        grip + at(0.0, -0.085, 0.004),
        Quat::from_rotation_x(FRAC_PI_2),
    );
    dark.block(
        Vec3::new(0.002, 0.010, 0.002),
        0.0005,
        grip + at(0.0, -0.085, 0.011),
        Quat::IDENTITY,
    );
    // The closer at the top, and its arm.
    metal.block(
        Vec3::new(0.23, 0.052, 0.042),
        0.008,
        at(HINGES * 0.20, LEAF.y - 0.075, 0.051),
        Quat::IDENTITY,
    );
    metal.strap(
        &[
            at(HINGES * 0.14, LEAF.y - 0.045, 0.078),
            at(HINGES * -0.06, LEAF.y - 0.03, 0.084),
            at(HINGES * -0.02, LEAF.y + 0.03, 0.064),
        ],
        Vec3::Z,
        0.005,
        0.016,
    );
    (wood, metal, dark)
}

/// Hangs the door `s` metres along `rail` on `side`, and glazes the wall before it, for the `k`th
/// time; `open` leaves its leaf out, which then stands in the office (see [`ajar`]).
pub(super) fn hang(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    (s, side): (f32, f32),
    (k, open): (usize, bool),
) -> BuildResult<()> {
    let stretch = Stretch::about(rail, s);
    office::glaze(scene, rail, s, side, LAMPS, k);
    let light = (THROUGH_THE_WALL_WGSL, LAMPS);
    let signs = register(
        scene,
        &ctx.assets.texture("hall/signs.jpg", TexKind::Color)?,
    );

    let mut add = |parts: Parts, material: ShaderMaterial, name: &str| {
        put(scene, bent(&parts.mesh(), rail, s, side), material, name);
    };
    let (paint, metal) = frame();
    let plain = |hex, finish| fixture(&stretch, light, hex, finish);
    add(paint, plain(0x66746a, Finish::Paint(0.35)), "door-frame");
    add(metal, plain(0x6a6b65, Finish::Steel(0.5)), "door-frame");
    if !open {
        let (wood, metal, dark) = leaf();
        for (parts, (hex, finish)) in [wood, metal, dark].into_iter().zip(MADE_OF) {
            add(parts, plain(hex, finish), "door-leaf");
        }
        let mut sign = Parts::new();
        sign.card(
            Vec3::new(HINGES * 0.205, 1.50, 0.0325),
            Vec3::X * 0.25,
            Vec3::Y * 0.0625,
            SIGN,
        );
        let height = Finish::Picture((signs, signs), 1.0, 0.0);
        add(sign, plain(0xffffff, height), "door-sign");
    }

    // The wall is gone behind the glass, or in the whole opening.
    let (middle, half) = if open {
        (Vec2::new(0.0, LEAF.y * 0.5), LEAF * 0.5)
    } else {
        PANE
    };
    let z = 0.012;
    if !open {
        let mut glass = Parts::new();
        glass.sheet(1, 1, |u, v| {
            let p = middle + half * Vec2::new(2.0 * u - 1.0, 2.0 * v - 1.0);
            (p.extend(z), p.to_array())
        });
        let glass = bent(&glass.mesh(), rail, s, side);
        let wired = office::pane(&stretch, LAMPS, PANE, true);
        put(scene, glass, wired, "door-pane");
    }

    let phi = side * (FOOT + middle.y / stretch.radius);
    let from = stretch.spot(-side * middle.x, phi, stretch.radius - z);
    let shines = -stretch.out(phi);
    let [r, g, b] = INSIDE;
    let strength = if open { 0.62 } else { 4.4 * half.x * half.y };
    let spill = stretch
        .tell(ShaderMaterial::from_fragment(format!(
            "{COMMON_WGSL}{PLACE_WGSL}{SPILL_WGSL}"
        )))
        .with_uniform(0, [r * 0.60, g * 0.54, b * 0.20, strength])
        .with_uniform(5, [from.x, from.y, from.z, 0.0])
        .with_uniform(6, [shines.x, shines.y, shines.z, 0.0])
        .additive()
        .with_double_sided(true);
    put(scene, skin(rail, s, 3.0), spill, "door-spill");
    cut::open(scene, rail, s, side, (middle - half, middle + half));
    Ok(())
}

/// The leaf as it stands open in the office: wood, metal and the dark parts, in the park.
/// `plumb` is upright there.
pub(super) fn ajar(rail: &Rail, s: f32, side: f32, plumb: Vec3) -> [MeshData; 3] {
    // Its hinges are in line where its edge is farthest out, so that it clears the tube.
    let shut = |x: f32, y: f32, r: f32| {
        let phi = side * (FOOT + y / RADIUS);
        let longer = 1.0 + rail.turn(s).abs() * RADIUS * phi.sin().abs();
        Stretch::about(rail, s - side * HINGES * x / longer).spot(0.0, phi, r)
    };
    let edge = |y: f32| shut(LEAF.x * 0.5, y, RADIUS);
    let hinge = edge(LEAF.y * 0.5);
    let leans = (edge(LEAF.y) - edge(0.0)).normalize_or(plumb);
    let rights = Quat::IDENTITY.slerp(Quat::from_rotation_arc(leans, plumb), RIGHTED);
    let upright = rights * leans;
    let turn = Quat::from_axis_angle(upright, -HINGES * AJAR) * rights;
    let (wood, metal, dark) = leaf();
    let mut leaf = [wood, metal, dark].map(|parts| {
        let mut mesh = bent(&parts.mesh(), rail, s, side);
        for v in &mut mesh.vertices {
            v.pos = (hinge + turn * (Vec3::from(v.pos) - hinge)).to_array();
            v.normal = (turn * Vec3::from(v.normal)).to_array();
        }
        mesh
    });
    // Upright, its foot would come back into the bore: it stands off by as much as that takes.
    let out = Stretch::about(rail, s).out(side * FRAC_PI_2);
    let mut stands_off = Vec3::ZERO;
    for _ in 0..4 {
        let least = (leaf.iter().flat_map(|mesh| &mesh.vertices))
            .map(|v| {
                let p = Vec3::from(v.pos);
                p.distance(rail.position(whereabouts(rail, p).0))
            })
            .fold(f32::MAX, f32::min);
        let off = out * (RADIUS + 0.06 - least).max(0.0);
        for v in leaf.iter_mut().flat_map(|mesh| &mut mesh.vertices) {
            v.pos = (Vec3::from(v.pos) + off).to_array();
        }
        stands_off += off;
    }
    // It hangs by two long straps from the outside of the frame.
    let open = |x: f32, y: f32| hinge + turn * (shut(x, y, RADIUS + 0.012) - hinge) + stands_off;
    let mut straps = Parts::new();
    for y in [0.30, 0.70].map(|part| LEAF.y * part) {
        let half = LEAF.x * 0.5;
        let way = [
            shut(half + 0.11, y, RADIUS + 0.075),
            shut(half + 0.04, y, RADIUS + 0.075),
            open(half + 0.01, y),
            open(half - 0.26, y),
        ];
        straps.strap(&way, upright, 0.045, 0.006);
    }
    let straps = straps.mesh();
    let base = leaf[1].vertices.len() as u16;
    leaf[1].vertices.extend(straps.vertices);
    leaf[1]
        .indices
        .extend(straps.indices.iter().map(|i| i + base));
    leaf
}

/// The wall of the tube `half` metres either way of `s`, a hair inside it.
pub(super) fn skin(rail: &Rail, s: f32, half: f32) -> MeshData {
    const ROUND: u16 = 48;
    let rings = (half * 2.0 / 0.3) as u16;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=rings {
        let at = s - half + 2.0 * half * f32::from(i) / f32::from(rings);
        let here = Stretch::about(rail, at);
        for k in 0..=ROUND {
            let turns = f32::from(k) / f32::from(ROUND) - 0.5;
            let phi = turns * TAU;
            mesh.vertices.push(Vertex::new(
                here.spot(0.0, phi, here.radius - 0.009).to_array(),
                (-here.out(phi)).to_array(),
                [at, turns],
            ));
        }
    }
    let stride = ROUND + 1;
    for i in 0..rings {
        for k in 0..ROUND {
            let a = i * stride + k;
            mesh.indices
                .extend([a, a + 1, a + stride, a + 1, a + stride + 1, a + stride]);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It stands out of the stream and fits under the crown, bent but not squashed.
    #[test]
    fn the_door_fits_the_bore() {
        let radius = super::super::super::style().radius;
        let top = FOOT + (LEAF.y + 0.12) / radius;
        assert_eq!(radius, RADIUS);
        assert!(FOOT - 0.07 / radius > 0.5, "its foot is in the stream");
        assert!(top < std::f32::consts::PI, "{top}");
    }
}
