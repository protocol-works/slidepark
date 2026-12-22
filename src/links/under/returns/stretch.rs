//! A stretch of tube that is not like the rest: where it is, taking out what the tube has there,
//! and lighting what is put in instead.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::style;
use crate::interact::kit::Parts;
use crate::links::rail::Rail;
use crate::links::tube::sections;
use crate::sea::COMMON_WGSL;

/// A stretch between two joints, as a straight line: all of it, or as much of a bend as one
/// thing on the wall takes up.
#[derive(Clone, Copy, Debug)]
pub(in crate::links::under) struct Stretch {
    /// Metres along the ride where it starts, and how long it is.
    pub from: f32,
    pub length: f32,
    /// The middle of the tube there, and the unit ways on and up.
    pub origin: Vec3,
    pub along: Vec3,
    pub up: Vec3,
    pub radius: f32,
}

impl Stretch {
    /// The sections of `rail` whose middles are within `part` of its length.
    pub(in crate::links::under) fn of(rail: &Rail, part: (f32, f32)) -> Self {
        let (count, step) = sections(rail, &style());
        let inside = |i: &usize| {
            let at = (*i as f32 + 0.5) / count as f32;
            (part.0..part.1).contains(&at)
        };
        let first = (0..count).find(inside).unwrap_or_default();
        let many = (0..count).filter(inside).count();
        let (from, length) = (first as f32 * step, many as f32 * step);
        let (a, b) = (rail.position(from), rail.position(from + length));
        let along = (b - a).normalize_or(Vec3::X);
        let up = rail.frame(from + length * 0.5).2;
        Self {
            from,
            length,
            origin: a,
            along,
            up: (up - along * up.dot(along)).normalize_or(Vec3::Y),
            radius: style().radius,
        }
    }

    /// The tube about the point `s` metres along `rail`.
    pub(super) fn about(rail: &Rail, s: f32) -> Self {
        Self {
            from: s,
            length: 0.0,
            origin: rail.position(s),
            along: rail.tangent(s),
            up: rail.frame(s).2,
            radius: style().radius,
        }
    }

    /// To the right of someone riding through.
    pub(super) fn right(&self) -> Vec3 {
        self.along.cross(self.up)
    }

    /// Turns what is modelled right, up and towards the rider to stand in it.
    pub(super) fn turn(&self) -> Quat {
        let ahead = Quat::from_rotation_arc(Vec3::NEG_Z, self.along);
        let lean = ahead * Vec3::Y;
        Quat::from_rotation_arc(lean, self.up) * ahead
    }

    /// The way out from the middle at `phi` radians round from the bottom, right first.
    pub(super) fn out(&self, phi: f32) -> Vec3 {
        self.right() * phi.sin() - self.up * phi.cos()
    }

    /// The place `s` metres on, `phi` round and `r` from the middle.
    pub(super) fn spot(&self, s: f32, phi: f32, r: f32) -> Vec3 {
        self.origin + self.along * s + self.out(phi) * r
    }

    /// The place `s` metres on, `x` to the right of the middle and `y` over it.
    pub(super) fn at(&self, s: f32, x: f32, y: f32) -> Vec3 {
        self.origin + self.along * s + self.right() * x + self.up * y
    }

    /// `material` told where the stretch is.
    pub(super) fn tell(&self, material: ShaderMaterial) -> ShaderMaterial {
        let (o, a, u) = (self.origin, self.along, self.up);
        material
            .with_uniform(1, [o.x, o.y, o.z, self.from])
            .with_uniform(2, [a.x, a.y, a.z, self.length])
            .with_uniform(3, [u.x, u.y, u.z, self.radius])
    }
}

/// The slope of running water at `q`, in metres on with it and across: waves that ride on it and
/// cross each other, with calm between them, and none that are finer than a `pixel`.
pub(in crate::links::under) const RIPPLES_WGSL: &str = r#"
fn ripples(q: vec2<f32>, t: f32, pixel: f32) -> vec2<f32> {
    let p = q + 0.05 * vec2<f32>(noise2(q * 2.7 + 3.0), noise2(q * 2.7 + 17.0));
    var slope = vec2<f32>(0.0);
    var k = 16.0;
    for (var i = 0; i < 6; i++) {
        let n = f32(i);
        let side = select(-1.0, 1.0, i % 2 == 0);
        let way = vec2<f32>(cos(0.30 + 0.17 * n), side * sin(0.30 + 0.17 * n));
        let rough = smoothstep(0.25, 0.85, noise2(q * vec2<f32>(1.9, 4.7) * (1.0 + 0.35 * n) + n * 7.3)) * 1.25;
        let bends = 5.0 * noise2(p * k * vec2<f32>(0.10, 0.19) + n * 3.1);
        slope += way * cos(dot(p, way) * k + side * t * sqrt(k) * 1.1 + bends) * rough * smoothstep(1.3, 0.35, k * pixel);
        k *= 1.55;
    }
    return slope * 0.16;
}
"#;

/// Places, told by the first uniforms of every material here: 1 = the middle of the tube where
/// the stretch starts, `w` = how far along the ride that is; 2 = the way on, `w` = its length;
/// 3 = up, `w` = the radius.
pub(super) const PLACE_WGSL: &str = r#"
struct Place { s: f32, phi: f32, inward: vec3<f32> };
fn spot(s: f32, phi: f32, r: f32) -> vec3<f32> {
    let a = model.custom[2].xyz;
    let u = model.custom[3].xyz;
    return model.custom[1].xyz + a * s + (cross(a, u) * sin(phi) - u * cos(phi)) * r;
}
fn place(at: vec3<f32>) -> Place {
    let a = model.custom[2].xyz;
    let u = model.custom[3].xyz;
    let q = at - model.custom[1].xyz;
    let s = dot(q, a);
    let out = normalize(q - a * s);
    return Place(s, atan2(dot(out, cross(a, u)), -dot(out, u)), -out);
}
"#;

/// What falls on a surface facing `d`, or is seen in the direction `d`: here, the tube's own
/// lamps shining through its wall. Uniform 4 = their colour.
pub(super) const THROUGH_THE_WALL_WGSL: &str = r#"
fn light_at(at: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let s = model.custom[1].w + dot(at - model.custom[1].xyz, model.custom[2].xyz);
    let off = (fract(s / 6.0) - 0.5) * 6.0;
    let pool = 0.07 + 0.93 * exp(-off * off * 0.55);
    let above = 0.5 + 0.5 * dot(d, model.custom[3].xyz);
    return model.custom[4].rgb * (0.16 + pool * (0.30 + 0.42 * above));
}
"#;

/// The same for lamps on the wall inside, one every `w` of uniform 4 metres on alternate sides.
pub(super) const WALL_LAMPS_WGSL: &str = r#"
const LAMP_PHI = 2.15;
const FIRST_LAMP = 2.4;
fn lamp_count() -> f32 {
    return floor((model.custom[2].w - FIRST_LAMP) / model.custom[4].w) + 1.0;
}
fn lamp(k: f32) -> vec3<f32> {
    let side = select(-1.0, 1.0, fract(k * 0.5) < 0.25);
    return spot(FIRST_LAMP + k * model.custom[4].w, side * LAMP_PHI, model.custom[3].w - 0.10);
}
fn light_at(at: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let s = dot(at - model.custom[1].xyz, model.custom[2].xyz);
    let near = floor((s - FIRST_LAMP) / model.custom[4].w + 0.5);
    var sum = 0.05;
    for (var i = -1; i <= 1; i++) {
        let k = near + f32(i);
        if (k < 0.0 || k >= lamp_count()) { continue; }
        let way = lamp(k) - at;
        let far = dot(way, way);
        // Straight from the lamp, and once round the bore.
        sum += max(dot(d, way / sqrt(far)) * 0.9 + 0.1, 0.0) * 0.42 / (far + 0.16) + 0.12 * exp(-far * 0.16);
    }
    return model.custom[4].rgb * min(sum, 1.9);
}
"#;

/// Anything solid that is put in. Uniform 0 = colour, `w` = how much it gives light itself; 5 =
/// the [`Finish`]: which, how glossy, metres to one repeat of its picture, and how deep that is.
const FIXTURE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    var n = normalize(in.world_normal);
    if (dot(n, to_eye) < 0.0) { n = -n; }
    let finish = model.custom[5];
    let q = in.uv;
    var albedo = model.custom[0].rgb;
    var gloss = finish.y;
    var metal = 0.0;
    let grain = noise2(q * 420.0 + 3.0);
    let blot = noise2(q * vec2<f32>(5.0, 4.3)) * 0.5 + noise2(q * 21.0 + 8.0) * 0.3 + noise2(q * 77.0) * 0.2;
    if (finish.x < 0.5) {
        // Paint or plastic, handled.
        albedo *= (0.86 + 0.14 * grain) * mix(1.0, 0.6, smoothstep(0.55, 0.78, blot));
        gloss *= mix(1.1, 0.5, smoothstep(0.4, 0.7, blot));
    } else if (finish.x < 1.5) {
        let uv = q / finish.z;
        let h = textureSample(tex1, tex_sampler, uv).r;
        let dpx = dpdx(in.world_pos);
        let dpy = dpdy(in.world_pos);
        let lean = cross(dpy, n) * dpdx(h) + cross(n, dpx) * dpdy(h);
        let area = dot(dpx, cross(dpy, n));
        n = normalize(n * abs(area) - lean * sign(area) * finish.w);
        albedo *= textureSample(tex0, tex_sampler, uv).rgb;
    } else if (finish.x < 2.5) {
        // Galvanised or brushed steel, rusting.
        let brushed = noise2(q * vec2<f32>(40.0, 700.0));
        let rust = smoothstep(0.60, 0.70, blot + 0.08 * grain) * finish.w;
        albedo = mix(albedo * (0.75 + 0.45 * brushed), vec3<f32>(0.17, 0.065, 0.026) * (0.6 + 0.7 * grain), rust);
        metal = 0.75 * (1.0 - rust);
        gloss *= 1.0 - 0.8 * rust;
    } else {
        // Veneer: long grain with a heart to it, under old varnish.
        let sway = noise2(vec2<f32>(q.x * 3.0, q.y * 0.8)) * 0.16;
        let heart = fract((abs(q.x + sway - 0.05) + q.y * q.y * 0.045) * 31.0 + noise2(q * vec2<f32>(9.0, 1.4)) * 1.3);
        let fine = noise2(vec2<f32>(q.x * 620.0, q.y * 8.0));
        let pore = smoothstep(0.62, 0.80, noise2(vec2<f32>(q.x * 900.0, q.y * 34.0)));
        albedo *= (0.84 + 0.20 * smoothstep(0.0, 0.75, heart) * smoothstep(1.0, 0.85, heart)) * (0.78 + 0.32 * fine) * (1.0 - 0.30 * pore);
        albedo *= mix(1.0, 0.7, smoothstep(0.6, 0.8, blot));
    }
    let r = reflect(-to_eye, n);
    let edge = pow(1.0 - max(dot(n, to_eye), 0.0), 4.0);
    let seen = light_at(in.world_pos, r);
    let color = albedo * light_at(in.world_pos, n) * (1.0 - metal) + albedo * seen * metal * 1.9
        + seen * gloss * (0.10 + 0.8 * edge) + model.custom[0].rgb * model.custom[0].w;
    return vec4<f32>(color, 1.0);
}
"#;

/// What something solid is made of.
#[derive(Clone, Copy, Debug)]
pub(super) enum Finish {
    /// Paint or plastic, so glossy.
    Paint(f32),
    /// Albedo and height pictures, metres to one repeat, depth of the relief in metres.
    Picture((TextureId, TextureId), f32, f32),
    /// Steel, and how much of it has begun to rust.
    Steel(f32),
    /// Varnished wood.
    Veneer,
    /// A lamp's glass, so bright.
    Glowing(f32),
}

/// The material of something of the sRGB colour `hex` in `stretch`, in the light of `light`, one
/// of the shaders above, of colour `lamp`.
pub(super) fn fixture(
    stretch: &Stretch,
    (light, lamp): (&str, [f32; 4]),
    hex: u32,
    finish: Finish,
) -> ShaderMaterial {
    let text = format!("{COMMON_WGSL}{PLACE_WGSL}{light}{FIXTURE_WGSL}");
    let mut material = stretch
        .tell(ShaderMaterial::from_fragment(text))
        .with_uniform(4, lamp)
        .with_double_sided(true);
    let (glow, told) = match finish {
        Finish::Paint(gloss) => (0.0, [0.0, gloss, 1.0, 0.0]),
        Finish::Picture((albedo, height), metres, deep) => {
            material = material.with_texture(0, albedo).with_texture(1, height);
            (0.0, [1.0, 0.12, metres, deep])
        }
        Finish::Steel(rust) => (0.0, [2.0, 0.5, 1.0, rust]),
        Finish::Veneer => (0.0, [3.0, 0.42, 1.0, 0.0]),
        Finish::Glowing(by) => (by, [0.0, 0.1, 1.0, 0.0]),
    };
    material
        .with_uniform_color_hex(0, hex, glow)
        .with_uniform(5, told)
}

/// Adds `mesh`, which nothing throws a shadow on and which throws none.
pub(in crate::links::under) fn put(
    scene: &mut Scene,
    mesh: MeshData,
    material: ShaderMaterial,
    name: &str,
) -> NodeId {
    scene.add(
        Mesh::from_shader(Geometry::custom(mesh), material)
            .with_name(name)
            .with_pickable(false)
            .with_cast_shadow(false),
    )
}

/// A small round head at `at`, whose top is towards `up`.
pub(in crate::links::under) fn head(parts: &mut Parts, radius: f32, at: Vec3, up: Vec3) {
    let dome = [(1.0, 0.0), (0.86, 0.50), (0.50, 0.86), (0.0, 1.0)];
    let turn = Quat::from_rotation_arc(Vec3::Y, up.normalize_or(Vec3::Y));
    parts.turned(&dome.map(|(r, y)| (r * radius, y * radius)), 9, at, turn);
}

/// Where `p` is in the tube along `rail`: metres along it, and radians round from the bottom.
pub(in crate::links::under) fn whereabouts(rail: &Rail, p: Vec3) -> (f32, f32) {
    let points = rail.points();
    let nearest = (points.iter().enumerate())
        .min_by(|(_, a), (_, b)| a.distance_squared(p).total_cmp(&b.distance_squared(p)))
        .map_or(0, |(i, _)| i);
    let s = rail.length() * nearest as f32 / (points.len() - 1).max(1) as f32;
    let s = s + (p - rail.position(s)).dot(rail.tangent(s));
    let (_, right, up) = rail.frame(s);
    let d = p - rail.position(s);
    (s, d.dot(right).atan2(-d.dot(up)))
}

/// The materials of what [`clear`] took away.
#[derive(Default)]
pub(in crate::links::under) struct Cleared {
    pub lining: Option<ShaderMaterial>,
    pub water: Option<ShaderMaterial>,
}

/// Takes the parts of the tube called `names` out of `stretch`, but for those round the bore
/// where `keep` says so. The rings at both its ends stay.
pub(in crate::links::under) fn clear(
    scene: &mut Scene,
    rail: &Rail,
    stretch: &Stretch,
    names: &[&str],
    keep: impl Fn(f32) -> bool,
) -> Cleared {
    let mut cleared = Cleared::default();
    let found: Vec<(NodeId, String)> = (scene.meshes().iter())
        .filter_map(|mesh| {
            let name = scene.graph().node(mesh.node)?.name.to_string();
            names.contains(&name.as_str()).then_some((mesh.node, name))
        })
        .collect();
    let (from, to) = (stretch.from, stretch.from + stretch.length);
    for (node, name) in found {
        // The wall and the stream end at a joint, rings stand on it.
        let margin = match name.as_str() {
            "tube-lining" | "tube-section" | "tube-water" => 0.0,
            _ => 0.06,
        };
        let Some(entry) = scene.mesh_mut(node) else {
            continue;
        };
        let mut mesh = entry.geometry.to_mesh_data();
        let before = mesh.indices.len();
        let mut left = Vec::with_capacity(before);
        for tri in mesh.indices.as_chunks::<3>().0 {
            let middle = (tri.iter())
                .map(|i| Vec3::from(mesh.vertices[usize::from(*i)].pos))
                .sum::<Vec3>()
                / 3.0;
            let (s, phi) = whereabouts(rail, middle);
            // A piece of a ring that would stand up past the edge of what is kept goes too.
            let whole = margin == 0.0
                || (tri.iter()).all(|i| {
                    let p = Vec3::from(mesh.vertices[usize::from(*i)].pos);
                    keep(whereabouts(rail, p).1)
                });
            if !(from + margin..to - margin).contains(&s) || (keep(phi) && whole) {
                left.extend_from_slice(tri);
            }
        }
        if left.len() == before {
            continue;
        }
        match name.as_str() {
            "tube-lining" => cleared.lining = entry.shader.clone(),
            "tube-water" => cleared.water = entry.shader.clone(),
            _ => {}
        }
        if left.is_empty() {
            scene.remove_node(node);
        } else {
            mesh.indices = left;
            entry.geometry = Geometry::custom(mesh);
        }
    }
    cleared
}

/// Takes the bolts on the outside of the couplings out of `stretch` in the same way.
pub(in crate::links::under) fn unbolt(
    scene: &mut Scene,
    rail: &Rail,
    stretch: &Stretch,
    keep: impl Fn(f32) -> bool,
) {
    let (from, to) = (stretch.from, stretch.from + stretch.length);
    let bolts: Vec<NodeId> = (scene.instanced_meshes().iter())
        .filter(|entry| entry.mesh.name == "tube-bolts")
        .map(|entry| entry.node)
        .collect();
    for node in bolts {
        let Some(mesh) = scene.instanced_mesh_mut(node) else {
            continue;
        };
        let left: Vec<Mat4> = (mesh.matrices().iter().copied())
            .filter(|m| {
                let (s, phi) = whereabouts(rail, m.w_axis.truncate());
                !(from - 0.1..to + 0.1).contains(&s) || keep(phi)
            })
            .collect();
        mesh.set_instance_count(left.len());
        mesh.update_matrices(|i, m| *m = left[i]);
    }
}

/// Gives the lining of `stretch` another material.
pub(super) fn reline(scene: &mut Scene, rail: &Rail, stretch: &Stretch, material: &ShaderMaterial) {
    let (from, to) = (stretch.from, stretch.from + stretch.length);
    let walls: Vec<NodeId> = (scene.meshes().iter())
        .filter(|mesh| {
            let named = scene.graph().node(mesh.node);
            if named.is_none_or(|n| n.name != "tube-lining") {
                return false;
            }
            let data = mesh.geometry.to_mesh_data();
            let count = data.vertices.len().max(1) as f32;
            let middle = (data.vertices.iter())
                .map(|v| Vec3::from(v.pos))
                .sum::<Vec3>()
                / count;
            (from..to).contains(&whereabouts(rail, middle).0)
        })
        .map(|mesh| mesh.node)
        .collect();
    for node in walls {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.shader = Some(material.clone());
        }
    }
}

/// Cuts `mesh` along the planes `y = k * step`, so that it can be bent about `x`.
pub(super) fn sliced(mesh: &MeshData, step: f32) -> MeshData {
    let between = |a: &Vertex, b: &Vertex, y: f32| {
        let t = (y - a.pos[1]) / (b.pos[1] - a.pos[1]);
        let mix = |p: f32, q: f32| p + (q - p) * t;
        let pos = [0, 1, 2].map(|i| mix(a.pos[i], b.pos[i]));
        let normal = Vec3::from(a.normal).lerp(Vec3::from(b.normal), t);
        Vertex::new(
            pos,
            normal.normalize_or(Vec3::Y).to_array(),
            [0, 1].map(|i| mix(a.uv[i], b.uv[i])),
        )
    };
    let mut out = MeshData::new(Vec::new(), Vec::new());
    let mut known = std::collections::HashMap::new();
    for tri in mesh.indices.as_chunks::<3>().0 {
        let mut rest: Vec<Vertex> = tri.map(|i| mesh.vertices[usize::from(i)]).to_vec();
        let low = rest.iter().fold(f32::MAX, |m, v| m.min(v.pos[1]));
        let high = rest.iter().fold(f32::MIN, |m, v| m.max(v.pos[1]));
        let mut fan = |shape: &[Vertex]| {
            // Neighbours share their corners, or a door panel has more than a mesh can hold.
            let mut corner = |vertex: &Vertex| {
                let [x, y, z] = vertex.pos;
                let [nx, ny, nz] = vertex.normal;
                let [u, v] = vertex.uv;
                *known
                    .entry([x, y, z, nx, ny, nz, u, v].map(f32::to_bits))
                    .or_insert_with(|| {
                        out.vertices.push(*vertex);
                        (out.vertices.len() - 1) as u16
                    })
            };
            let corners: Vec<u16> = shape.iter().map(&mut corner).collect();
            for k in 1..corners.len().saturating_sub(1) {
                (out.indices).extend([corners[0], corners[k], corners[k + 1]]);
            }
        };
        let mut y = ((low / step).floor() + 1.0) * step;
        while y < high - 1e-5 {
            // What is under the line is done, the rest goes on.
            let (mut under, mut over) = (Vec::new(), Vec::new());
            for k in 0..rest.len() {
                let (a, b) = (rest[k], rest[(k + 1) % rest.len()]);
                let (below, next) = (a.pos[1] <= y, b.pos[1] <= y);
                if below { &mut under } else { &mut over }.push(a);
                if below != next {
                    let cut = between(&a, &b, y);
                    under.push(cut);
                    over.push(cut);
                }
            }
            fan(&under);
            rest = over;
            y += step;
        }
        fan(&rest);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slicing_keeps_every_bit_of_a_mesh() {
        let mesh = crate::assets::uv::box_m(Vec3::new(0.8, 1.9, 0.04));
        let area = |m: &MeshData| {
            (m.indices.as_chunks::<3>().0.iter())
                .map(|t| {
                    let [a, b, c] = t.map(|i| Vec3::from(m.vertices[usize::from(i)].pos));
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum::<f32>()
        };
        let cut = sliced(&mesh, 0.06);
        assert!((area(&mesh) - area(&cut)).abs() < 1e-3);
        for t in cut.indices.as_chunks::<3>().0 {
            let y = t.map(|i| cut.vertices[usize::from(i)].pos[1]);
            let tall = y.iter().fold(f32::MIN, |m, v| m.max(*v))
                - y.iter().fold(f32::MAX, |m, v| m.min(*v));
            assert!(tall < 0.0601);
        }
    }
}
