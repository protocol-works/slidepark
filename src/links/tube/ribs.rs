//! What stands out of the tube's wall on the inside: the moulded ribs at the joints, the gaskets
//! in them, the couplings where two tubes meet that were never one, and the side seams.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::{Batch, smooth};

/// What a moulding is made of, told to the shader by which stretch of `uv.y` it is in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// The material's own colour: moulded plastic, or whatever it was asked for.
    Own = 0,
    /// Black rubber, chalked by thirty years of chlorine.
    Rubber = 1,
    /// A zinc-plated band, rusting from its edges.
    Band = 2,
    /// The head of a bolt.
    Bolt = 3,
}

/// How far apart the parts are in `uv.y`: more metres than there are round any tube.
const PART: f32 = 40.0;

/// The lamplight of a tube underground on what is not the wall itself: the light of the wall all
/// round, brighter under each lamp, with a little more from above. No scene down there has a
/// light of its own to speak of, so this stands in for it, in step with the wall's own shader.
///
/// `uv.x` is metres along the tube, over what stands out of it, and `uv.y` metres round it, plus [`PART`] for each [`Part`].
/// Uniforms: 0 = colour, `w` = half way round the tube in metres; 1 = direction to the lamps; 2 = lamplight; 3 = a stretch lit by the sea
/// instead, in metres along (none if its end is `0.0`).
const LAMPLIT_WGSL: &str = r#"
fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

// Where it is worn or stained, `along` the tube and `around` it, about a half.
fn blots(along: f32, around: f32) -> f32 {
    return noise(vec2<f32>(along * 9.0 + 3.0, around * 1.7)) * 0.5
        + noise(vec2<f32>(along * 55.0, around * 23.0 + 9.0)) * 0.3
        + noise(vec2<f32>(along * 160.0, around * 61.0 + 2.0)) * 0.2;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let part = floor(in.uv.y / 40.0 + 0.5);
    let around = in.uv.y - part * 40.0;
    let n = normalize(in.world_normal);
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let lamp = normalize(model.custom[1].xyz);
    let light = model.custom[2].rgb;
    let off = (fract(in.uv.x / 6.0) - 0.5) * 6.0;
    let pool = 0.07 + 0.93 * exp(-off * off * 0.55);
    let sunk = step(model.custom[3].x, in.uv.x) * step(in.uv.x, model.custom[3].y);

    let grain = noise(vec2<f32>(in.uv.x * 310.0, around * 130.0));
    var blot = blots(in.uv.x, around);
    // A ring closes at the crown: on the way there each end of the pattern turns into the other,
    // and the mixture is as blotchy as either.
    let crown_at = model.custom[0].w;
    let near = smoothstep(crown_at - 0.6, crown_at, abs(around)) * 0.5;
    if (near > 0.0 && part < 2.5) {
        let other = blots(in.uv.x, around - sign(around) * 2.0 * crown_at);
        blot = 0.5 + ((blot - 0.5) * (1.0 - near) + (other - 0.5) * near) / sqrt(near * near + (1.0 - near) * (1.0 - near));
    }
    var albedo = model.custom[0].rgb * (0.82 + 0.18 * grain) * mix(1.0, 0.62, smoothstep(0.56, 0.8, blot));
    var metal = 0.0;
    var gloss = 0.10;
    if (part == 1.0) {
        albedo = mix(vec3<f32>(0.026, 0.027, 0.025), vec3<f32>(0.14, 0.14, 0.11), smoothstep(0.48, 0.86, blot) * 0.65) * (0.7 + 0.6 * grain);
        gloss = 0.05;
    } else if (part == 2.0) {
        // Brushed the way it was rolled, along its own length.
        let brushed = noise(vec2<f32>(in.uv.x * 900.0, around * 9.0));
        let rust = smoothstep(0.52, 0.66, blot);
        albedo = mix(vec3<f32>(0.25, 0.255, 0.235) * (0.7 + 0.5 * brushed), vec3<f32>(0.135, 0.060, 0.029) * (0.6 + 0.8 * grain), rust);
        metal = 0.75 * (1.0 - rust);
        gloss = 0.35 * (1.0 - 0.8 * rust) * (0.6 + 0.6 * brushed);
    } else if (part == 3.0) {
        let rust = smoothstep(0.42, 0.62, hash(floor(vec2<f32>(in.uv.x * 2.0, around * 5.0))) * 0.5 + 0.5 * blot);
        albedo = mix(vec3<f32>(0.33, 0.33, 0.30), vec3<f32>(0.120, 0.053, 0.026), rust) * (0.75 + 0.4 * grain);
        metal = 0.6 * (1.0 - rust);
        gloss = 0.35 * (1.0 - 0.7 * rust);
    }

    let above = 0.5 + 0.5 * dot(n, lamp);
    let ndv = max(dot(n, to_eye), 0.0);
    let r = reflect(-to_eye, n);
    // What a smooth face mirrors: the lit crown, dark wall under it.
    let crown = smoothstep(-0.25, 0.85, dot(r, lamp));
    let fresnel = pow(1.0 - ndv, 4.0);
    var lit = light * (0.16 + pool * (0.34 + 0.3 * above));
    var mirrored = light * (0.10 + pool * crown * 1.15);
    if (sunk > 0.5) {
        let sea = vec3<f32>(0.22, 0.68, 0.68);
        lit = sea * (0.14 + 0.62 * above * above);
        mirrored = sea * (0.10 + 1.0 * crown);
    }
    let color = albedo * lit * (1.0 - metal) + albedo * mirrored * metal * 1.7
        + mirrored * (gloss * (0.22 + 0.9 * fresnel) + 0.06 * fresnel);
    return vec4<f32>(color, 1.0);
}
"#;

/// The material of something of linear `color` inside a tube of `radius` lit by lamps, whose light
/// comes from `sun` and has the colour `light`.
pub(super) fn lamplit(color: [f32; 3], radius: f32, sun: Vec3, light: [f32; 3]) -> ShaderMaterial {
    let crown = std::f32::consts::PI * radius;
    ShaderMaterial::from_fragment(LAMPLIT_WGSL)
        .with_uniform(0, [color[0], color[1], color[2], crown])
        .with_uniform(1, [sun.x, sun.y, sun.z, 0.0])
        .with_uniform(2, [light[0], light[1], light[2], 0.0])
}

/// Adds a gathered batch of it to the scene.
pub(super) fn add_lamplit(scene: &mut Scene, batch: Batch, material: &ShaderMaterial, name: &str) {
    for mesh in batch.finish() {
        scene.add(
            Mesh::new(Geometry::custom(mesh), StandardMaterial::default())
                .with_shader(material.clone())
                .with_name(name)
                .with_cast_shadow(false),
        );
    }
}

/// The cross-section of a moulding on the wall: metres along the tube and metres in from the
/// wall, one way across.
type Section = [(f32, f32)];

/// The bolts round a coupling, and how far they stand from its middle along the tube.
const COUPLING_BOLTS: (u32, f32) = (26, 0.027);

/// How much of its height a moulding keeps under the stream: it goes right round, as a low band
/// that the water runs over.
const UNDER_WATER: f32 = 0.18;

/// A moulding bent round the inside of the tube, its cross-section growing to its full height
/// above the waterline (`|phi| < 0.64`), so that nothing stands up out of the flat sheet of water.
#[allow(
    clippy::too_many_arguments,
    reason = "a ring in a frame has this many dimensions"
)]
fn moulding(
    batch: &mut Batch,
    section: &Section,
    part: Part,
    center: Vec3,
    (tangent, right, up): (Vec3, Vec3, Vec3),
    wall_radius: f32,
    half_arc: f32,
    segments: u32,
    along: f32,
) {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    // Measured over the moulding, so that wear does not run in stripes down its steep sides.
    let wide = |pair: &Section| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1);
    let mut over = along - section.windows(2).map(wide).sum::<f32>() * 0.5;
    for pair in section.windows(2) {
        let ((a0, d0), (a1, d1)) = (pair[0], pair[1]);
        let next = over + wide(pair);
        let face = Vec2::new(d0 - d1, a1 - a0).normalize_or(Vec2::Y);
        let base = mesh.vertices.len() as u16;
        for k in 0..=segments {
            let phi = -half_arc + 2.0 * half_arc * k as f32 / segments as f32;
            let out = -up * phi.cos() + right * phi.sin();
            let keep = UNDER_WATER + (1.0 - UNDER_WATER) * smooth(0.38, 0.66, phi.abs());
            let n = tangent * face.x - out * face.y;
            for (a, d, s) in [(a0, d0, over), (a1, d1, next)] {
                let p = center + out * (wall_radius - d * keep) + tangent * a;
                let uv = [s, phi * wall_radius + PART * part as u8 as f32];
                mesh.vertices
                    .push(Vertex::new(p.to_array(), n.to_array(), uv));
            }
        }
        for k in 0..segments as u16 {
            let i = base + k * 2;
            let corner = |j: u16| Vec3::from(mesh.vertices[usize::from(j)].pos);
            let n = Vec3::from(mesh.vertices[usize::from(i)].normal);
            let facing = (corner(i + 1) - corner(i)).cross(corner(i + 2) - corner(i));
            if facing.dot(n) > 0.0 {
                mesh.indices.extend([i, i + 1, i + 2, i + 2, i + 1, i + 3]);
            } else {
                mesh.indices.extend([i, i + 2, i + 1, i + 2, i + 3, i + 1]);
            }
        }
        over = next;
    }
    batch.append(&mesh, Mat4::IDENTITY);
}

/// The domed head of a bolt and its washer, standing on the wall at `at` and pointing along
/// `out`, `along` metres down the tube.
pub(super) fn bolt_head(
    batch: &mut Batch,
    at: Vec3,
    out: Vec3,
    radius: f32,
    height: f32,
    along: f32,
) {
    const SIDES: u16 = 8;
    let turn = Quat::from_rotation_arc(Vec3::Y, out);
    // Radius and height, and how far the normal leans out, from the washer's rim to the crown.
    let rings = [
        (1.75, 0.0, 1.0),
        (1.65, 0.24, 0.25),
        (1.05, 0.24, 0.35),
        (1.0, 0.62, 0.9),
        (0.62, 0.96, 0.4),
        (0.0, 1.0, 0.0),
    ];
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (r, h, lean) in rings {
        for k in 0..=SIDES {
            let (sin, cos) = (f32::from(k) / f32::from(SIDES) * std::f32::consts::TAU).sin_cos();
            let p = at + turn * Vec3::new(cos * r * radius, h * height, sin * r * radius);
            let n = turn * Vec3::new(cos * lean, 1.0 - lean * 0.9, sin * lean).normalize();
            let uv = [
                along,
                PART * Part::Bolt as u8 as f32 + at.dot(Vec3::ONE).rem_euclid(9.0),
            ];
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), uv));
        }
    }
    for ring in 0..rings.len() as u16 - 1 {
        for k in 0..SIDES {
            let a = ring * (SIDES + 1) + k;
            let b = a + SIDES + 1;
            mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    batch.append(&mesh, Mat4::IDENTITY);
}

/// What covers the place where a length of tube `inset` narrower than `radius` starts, at `at`:
/// a coupling on the wide side of it, under which what runs along the wall there ends, and a
/// rubber face from that down over the rim of the narrow tube. `back` is the unit way from there
/// into the wide tube, whose `along`-th metre it is.
pub(in crate::links) fn end_collar(
    batch: &mut Batch,
    at: Vec3,
    back: Vec3,
    radius: f32,
    inset: f32,
    along: f32,
) {
    /// Half the length of the coupling.
    const HALF: f32 = 0.11;
    /// As many as the wall of the narrow tube has, so that the face meets it all round.
    const SIDES: u32 = 56;
    let right = back.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(back);
    let half_arc = std::f32::consts::PI;
    let middle = at + back * (HALF + 0.004);
    recessed_hoop(
        batch,
        middle,
        back,
        right,
        up,
        radius,
        0.0,
        0.052,
        HALF,
        half_arc,
        super::HOOP_SIDES,
        along,
    );
    // The face and its lip, which stands a little way into the narrow tube.
    let section: [(f32, f32); 6] = [
        (0.006, 0.0),
        (0.006, inset + 0.008),
        (0.002, inset + 0.011),
        (-0.010, inset + 0.011),
        (-0.014, inset + 0.008),
        (-0.014, inset - 0.004),
    ];
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut over = 0.0_f32;
    for pair in section.windows(2) {
        let ((a0, d0), (a1, d1)) = (pair[0], pair[1]);
        let next = over + (a1 - a0).hypot(d1 - d0);
        let base = mesh.vertices.len() as u16;
        for k in 0..=SIDES {
            let phi = half_arc * (2.0 * k as f32 / SIDES as f32 - 1.0);
            let out = -up * phi.cos() + right * phi.sin();
            let n = (back * (d1 - d0) + out * (a1 - a0)).normalize_or(back);
            for (a, d, s) in [(a0, d0, over), (a1, d1, next)] {
                let uv = [along + s, phi * radius + PART * Part::Rubber as u8 as f32];
                let p = at + back * a + out * (radius - d);
                mesh.vertices
                    .push(Vertex::new(p.to_array(), n.to_array(), uv));
            }
        }
        for k in 0..SIDES as u16 {
            let i = base + k * 2;
            mesh.indices.extend([i, i + 1, i + 2, i + 2, i + 1, i + 3]);
        }
        over = next;
    }
    facing_its_normals(&mut mesh);
    batch.append(&mesh, Mat4::IDENTITY);
}

/// Turns every triangle of `mesh` to face the way its first corner does.
fn facing_its_normals(mesh: &mut MeshData) {
    let vertices = &mesh.vertices;
    for tri in mesh.indices.as_chunks_mut::<3>().0 {
        let p = |i: u16| Vec3::from(vertices[usize::from(i)].pos);
        let n = Vec3::from(vertices[usize::from(tri[0])].normal);
        if (p(tri[1]) - p(tri[0])).cross(p(tri[2]) - p(tri[0])).dot(n) < 0.0 {
            tri.swap(1, 2);
        }
    }
}

/// What is round the inside of the tube at a joint, `along` metres down it: a moulded rib
/// `depth` deep and `half` wide either way, with rounded edges. One set into another
/// (`inset_outer` from the wall) is a rubber gasket, and one wide enough to bridge two tubes that
/// were never the same moulding is a coupling: a rubber sleeve under a bolted steel band.
#[allow(
    clippy::too_many_arguments,
    reason = "a ring in a frame has this many dimensions"
)]
pub(super) fn recessed_hoop(
    batch: &mut Batch,
    center: Vec3,
    tangent: Vec3,
    right: Vec3,
    up: Vec3,
    wall_radius: f32,
    inset_outer: f32,
    depth: f32,
    half: f32,
    half_arc: f32,
    segments: u32,
    along: f32,
) {
    let axes = (tangent, right, up);
    // The rider's head is a hand's breadth away: no corners, and more sides than the wall has.
    let segments = segments * 8 / 5;
    let mut ring = |section: &Section, part| {
        moulding(
            batch,
            section,
            part,
            center,
            axes,
            wall_radius,
            half_arc,
            segments,
            along,
        );
    };
    if half < 0.1 {
        let round = (depth * 0.3).min(half * 0.5);
        let (foot, top) = (inset_outer, inset_outer + depth);
        if foot > 0.0 {
            // Of one that is set into another only what stands out of that is there.
            let sunk = top - round * 1.4;
            let (edge, flat) = (half, half - round * 1.2);
            ring(
                &[(-edge, sunk), (-flat, top), (flat, top), (edge, sunk)],
                Part::Own,
            );
            return;
        }
        ring(
            &[
                (-half, foot),
                (-half, top - round),
                (-half + round * 0.4, top - round * 0.25),
                (-half + round * 1.2, top),
                (half - round * 1.2, top),
                (half - round * 0.4, top - round * 0.25),
                (half, top - round),
                (half, foot),
            ],
            Part::Own,
        );
        return;
    }
    let edge = half * 0.62;
    for side in [-1.0_f32, 1.0] {
        // Two soft lips of the sleeve show on either side of the band.
        let mut lips = [
            (edge * 0.96, 0.018),
            (edge * 1.10, 0.021),
            (edge * 1.20, 0.013),
            (edge * 1.30, 0.011),
            (edge * 1.42, 0.015),
            (half * 0.98, 0.012),
            (half, 0.004),
            (half + 0.002, 0.0),
        ]
        .map(|(a, d)| (a * side, d));
        if side < 0.0 {
            lips.reverse();
        }
        ring(&lips, Part::Rubber);
    }
    let (rim, flat) = (depth + 0.008, depth + 0.001);
    ring(
        &[
            (-edge, 0.012),
            (-edge, rim - 0.006),
            (-edge + 0.003, rim - 0.001),
            (-edge + 0.008, rim),
            (-edge + 0.013, rim - 0.002),
            (-edge + 0.017, flat),
            (edge - 0.017, flat),
            (edge - 0.013, rim - 0.002),
            (edge - 0.008, rim),
            (edge - 0.003, rim - 0.001),
            (edge, rim - 0.006),
            (edge, 0.012),
        ],
        Part::Band,
    );
    let (count, apart) = COUPLING_BOLTS;
    for k in 0..count {
        let phi = half_arc * (2.0 * (k as f32 + 0.5) / count as f32 - 1.0);
        if phi.abs() < 0.72 {
            continue;
        }
        let out = -up * phi.cos() + right * phi.sin();
        for side in [-1.0_f32, 1.0] {
            let at = center + out * (wall_radius - flat) + tangent * (side * apart);
            bolt_head(batch, at, -out, 0.0095, 0.011, along);
        }
    }
}
