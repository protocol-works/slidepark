//! Shapes the buildings are put together from: photograph cards, domes, vaults, the walls
//! under them, arched doorways and hanging ivy.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::{Batch, hash1};

/// A photograph on an upright card `width` by `height`, its bottom centre at `at`, facing
/// `normal`.
pub(super) fn card(batch: &mut Batch, at: Vec3, normal: Vec3, width: f32, height: f32) {
    let right = Vec3::Y.cross(normal).normalize_or(Vec3::X) * (width * 0.5);
    let up = Vec3::Y * height;
    batch.quad(
        [at - right, at + right, at + right + up, at - right + up],
        [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        normal,
    );
}

/// A dome cap of `radius` from `from` to `to` radians of elevation, UVs in metres.
pub(super) fn dome(radius: f32, from: f32, to: f32) -> MeshData {
    const SEGMENTS: u32 = 48;
    const RINGS: u32 = 14;
    let mut data = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=RINGS {
        let elevation = from + (to - from) * ring as f32 / RINGS as f32;
        for seg in 0..=SEGMENTS {
            let a = seg as f32 / SEGMENTS as f32 * TAU;
            let n = Vec3::new(
                elevation.cos() * a.cos(),
                elevation.sin(),
                elevation.cos() * a.sin(),
            );
            data.vertices.push(Vertex::new(
                (n * radius).to_array(),
                n.to_array(),
                [a * radius, (FRAC_PI_2 - elevation) * radius],
            ));
        }
    }
    let stride = (SEGMENTS + 1) as u16;
    for ring in 0..RINGS as u16 {
        for seg in 0..SEGMENTS as u16 {
            let a = ring * stride + seg;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            data.indices.extend([a, c, b, b, c, d]);
        }
    }
    data
}

/// A barrel vault along X: `length` long, spanning `half_span` either side, rising `rise` above
/// its springing line at `y = 0`. With `inward` it is seen from below.
pub(super) fn vault(length: f32, half_span: f32, rise: f32, inward: bool) -> MeshData {
    const ARC: u32 = 20;
    let mut data = MeshData::new(Vec::new(), Vec::new());
    let mut run = 0.0;
    let mut previous = Vec3::new(0.0, 0.0, -half_span);
    for i in 0..=ARC {
        let t = i as f32 / ARC as f32 * PI;
        let p = Vec3::new(0.0, t.sin() * rise, -t.cos() * half_span);
        run += (p - previous).length();
        previous = p;
        let mut n = Vec3::new(0.0, t.sin() * half_span, -t.cos() * rise).normalize();
        if inward {
            n = -n;
        }
        for (x, u) in [(-length * 0.5, 0.0), (length * 0.5, length)] {
            data.vertices
                .push(Vertex::new([x, p.y, p.z], n.to_array(), [u, run]));
        }
    }
    for i in 0..ARC as u16 {
        let (a, b, c, d) = (i * 2, i * 2 + 1, i * 2 + 2, i * 2 + 3);
        if inward {
            data.indices.extend([a, c, b, b, c, d]);
        } else {
            data.indices.extend([a, b, c, b, d, c]);
        }
    }
    data
}

/// The end wall under a vault: a half ellipse `half_span` wide and `rise` tall standing on
/// `y = 0` in the plane `x = 0`, facing `+X` or `-X`, with an optional arched doorway.
pub(super) fn lunette(
    batch: &mut Batch,
    at: Vec3,
    half_span: f32,
    rise: f32,
    facing: f32,
    door: (f32, f32),
) {
    const STRIPS: u32 = 14;
    let normal = Vec3::X * facing;
    let half_at = |y: f32| half_span * (1.0 - (y / rise).powi(2)).max(0.0).sqrt();
    // Half-width of the doorway at height `y`: straight jambs and a round head.
    let (door_half, door_spring) = door;
    let door_at = |y: f32| {
        if door_half <= 0.0 || y >= door_spring + door_half {
            0.0
        } else if y <= door_spring {
            door_half
        } else {
            (door_half * door_half - (y - door_spring).powi(2))
                .max(0.0)
                .sqrt()
        }
    };
    for i in 0..STRIPS {
        let (y0, y1) = (
            rise * i as f32 / STRIPS as f32,
            rise * (i + 1) as f32 / STRIPS as f32 * 0.999,
        );
        for side in [-1.0_f32, 1.0] {
            let p = |y: f32, half: f32| at + Vec3::new(0.0, y, side * half);
            let uv = |y: f32, half: f32| [half_span + side * half, rise - y];
            let (o0, o1, i0, i1) = (half_at(y0), half_at(y1), door_at(y0), door_at(y1));
            batch.quad(
                [p(y0, i0), p(y0, o0), p(y1, o1), p(y1, i1)],
                [uv(y0, i0), uv(y0, o0), uv(y1, o1), uv(y1, i1)],
                normal,
            );
        }
    }
}

/// A wall in the plane through `at` spanned by `right` (unit) and up, `width` by `height`, with
/// a round-headed doorway `door = (centre offset, half width, springing height)`. Both faces
/// and the reveal are built; the wall is `thick` deep behind the face `normal` points out of.
#[allow(clippy::too_many_arguments, reason = "a wall has this many dimensions")]
pub(super) fn arched_wall(
    batch: &mut Batch,
    at: Vec3,
    right: Vec3,
    normal: Vec3,
    width: f32,
    height: f32,
    door: (f32, f32, f32),
    thick: f32,
) {
    const STEPS: u32 = 10;
    let (centre, half, spring) = door;
    let top_of_door = |x: f32| {
        let d = (x - centre).abs();
        if d >= half {
            0.0
        } else {
            spring + (half * half - d * d).sqrt()
        }
    };
    for (offset, n) in [(Vec3::ZERO, normal), (-normal * thick, -normal)] {
        let p = |x: f32, y: f32| at + offset + right * x + Vec3::Y * y;
        let mut strip = |x0: f32, x1: f32| {
            let (b0, b1) = (top_of_door(x0), top_of_door(x1));
            batch.quad(
                [p(x0, b0), p(x1, b1), p(x1, height), p(x0, height)],
                [[x0, height - b0], [x1, height - b1], [x1, 0.0], [x0, 0.0]],
                n,
            );
        };
        strip(-width * 0.5, centre - half);
        strip(centre + half, width * 0.5);
        for i in 0..STEPS * 2 {
            let x = |j: u32| centre - half + 2.0 * half * j as f32 / (STEPS * 2) as f32;
            strip(x(i), x(i + 1));
        }
    }
    // The reveal: jambs and the soffit of the arch.
    let p = |x: f32, y: f32, depth: f32| at + right * x + Vec3::Y * y - normal * depth;
    for side in [-1.0_f32, 1.0] {
        let x = centre + side * half;
        batch.quad(
            [
                p(x, 0.0, 0.0),
                p(x, 0.0, thick),
                p(x, spring, thick),
                p(x, spring, 0.0),
            ],
            [[0.0, spring], [thick, spring], [thick, 0.0], [0.0, 0.0]],
            -right * side,
        );
    }
    for i in 0..STEPS * 2 {
        let a = |j: u32| PI * j as f32 / (STEPS * 2) as f32;
        let q = |j: u32, depth: f32| {
            p(
                centre - a(j).cos() * half,
                spring + a(j).sin() * half,
                depth,
            )
        };
        let down = -(Vec3::Y * a(i).sin() - right * a(i).cos());
        batch.quad(
            [q(i, 0.0), q(i + 1, 0.0), q(i + 1, thick), q(i, thick)],
            [[0.0, 0.0], [0.3, 0.0], [0.3, thick], [0.0, thick]],
            down,
        );
    }
}

/// Curtains of ivy hung on a wall: cards facing `normal` along the line from `a` to `b`.
pub(super) fn ivy_run(batch: &mut Batch, a: Vec3, b: Vec3, normal: Vec3, count: u32, seed: u32) {
    for i in 0..count {
        let t = (i as f32 + hash1(i, seed)) / count as f32;
        let size = 2.2 + 2.4 * hash1(i, seed + 1);
        let top = a.lerp(b, t) + normal * (0.06 + 0.05 * hash1(i, seed + 2));
        card(batch, top - Vec3::Y * size, normal, size * 1.06, size);
    }
}

/// A round-headed opening in a wall: `centre` is its offset along the wall, `half` half its
/// width (and the radius of its arch), `sill` and `spring` the heights of its foot and of the
/// springing of the arch.
#[derive(Clone, Copy, Debug)]
pub(super) struct Opening {
    pub centre: f32,
    pub half: f32,
    pub sill: f32,
    pub spring: f32,
}

/// A wall like [`arched_wall`] whose opening may start above the ground, with the face
/// `normal` points out of and the reveal in `outer` and the far face in `inner`, so the two
/// sides of a building's wall can be different materials.
#[allow(clippy::too_many_arguments, reason = "a wall has this many dimensions")]
pub(super) fn arched_opening(
    outer: &mut Batch,
    inner: &mut Batch,
    at: Vec3,
    right: Vec3,
    normal: Vec3,
    (width, height): (f32, f32),
    o: Opening,
    thick: f32,
) {
    const STEPS: u32 = 16;
    let top = |x: f32| {
        let d = (x - o.centre).abs();
        if d >= o.half {
            o.sill
        } else {
            o.spring + (o.half * o.half - d * d).sqrt()
        }
    };
    let x_at = |j: u32| o.centre - o.half + 2.0 * o.half * j as f32 / STEPS as f32;
    for (offset, n, far) in [
        (Vec3::ZERO, normal, false),
        (-normal * thick, -normal, true),
    ] {
        let batch = if far { &mut *inner } else { &mut *outer };
        let p = |x: f32, y: f32| at + offset + right * x + Vec3::Y * y;
        let mut panel = |x0: f32, x1: f32, y0: (f32, f32), y1: (f32, f32)| {
            batch.quad(
                [p(x0, y0.0), p(x1, y0.1), p(x1, y1.1), p(x0, y1.0)],
                [
                    [x0, height - y0.0],
                    [x1, height - y0.1],
                    [x1, height - y1.1],
                    [x0, height - y1.0],
                ],
                n,
            );
        };
        panel(
            -width * 0.5,
            o.centre - o.half,
            (0.0, 0.0),
            (height, height),
        );
        panel(o.centre + o.half, width * 0.5, (0.0, 0.0), (height, height));
        for i in 0..STEPS {
            let (x0, x1) = (x_at(i), x_at(i + 1));
            panel(
                x0,
                x1,
                (top(x0).max(o.spring), top(x1).max(o.spring)),
                (height, height),
            );
        }
        if o.sill > 0.0 {
            panel(
                o.centre - o.half,
                o.centre + o.half,
                (0.0, 0.0),
                (o.sill, o.sill),
            );
        }
    }
    // The reveal: jambs, the soffit of the arch and the sill.
    let p = |x: f32, y: f32, depth: f32| at + right * x + Vec3::Y * y - normal * depth;
    for side in [-1.0_f32, 1.0] {
        let x = o.centre + side * o.half;
        outer.quad(
            [
                p(x, o.sill, 0.0),
                p(x, o.sill, thick),
                p(x, o.spring, thick),
                p(x, o.spring, 0.0),
            ],
            [
                [0.0, o.spring - o.sill],
                [thick, o.spring - o.sill],
                [thick, 0.0],
                [0.0, 0.0],
            ],
            -right * side,
        );
    }
    for i in 0..STEPS {
        let a = |j: u32| PI * j as f32 / STEPS as f32;
        let q = |j: u32, depth: f32| {
            p(
                o.centre - a(j).cos() * o.half,
                o.spring + a(j).sin() * o.half,
                depth,
            )
        };
        let mid = (a(i) + a(i + 1)) * 0.5;
        let down = right * mid.cos() - Vec3::Y * mid.sin();
        outer.quad(
            [q(i, 0.0), q(i + 1, 0.0), q(i + 1, thick), q(i, thick)],
            [[0.0, 0.0], [0.3, 0.0], [0.3, thick], [0.0, thick]],
            down,
        );
    }
    if o.sill > 0.0 {
        outer.quad(
            [
                p(o.centre - o.half, o.sill, 0.0),
                p(o.centre + o.half, o.sill, 0.0),
                p(o.centre + o.half, o.sill, thick),
                p(o.centre - o.half, o.sill, thick),
            ],
            [
                [0.0, 0.0],
                [2.0 * o.half, 0.0],
                [2.0 * o.half, thick],
                [0.0, thick],
            ],
            Vec3::Y,
        );
    }
}

/// `material` as it looks indoors: only `level` of the sky's light reaches it.
pub(super) fn indoors(
    scene: &mut Scene,
    material: StandardMaterial,
    level: f32,
) -> StandardMaterial {
    let v = (level.clamp(0.0, 1.0) * 255.0) as u8;
    let shade = Texture2D::from_linear_rgba8(2, 2, [v, v, v, 255].repeat(4));
    material
        .with_ao_map(crate::assets::register(scene, &shade))
        .with_ao_intensity(1.0)
}
