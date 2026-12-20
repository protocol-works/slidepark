//! The long straight half way down a ride, and what a place built round it is drawn with.
//!
//! Such a place is laid out in its own axes: `x` along the straight, `y` up and `z` to the
//! rider's right. Its meshes are put into the scene where they stand, so that what is checked
//! against the rider's line is what is drawn.

use relic::core::Vertex;
use relic::prelude::*;

use crate::links::rail::Rail;
use crate::zone::BuildResult;

/// Where the rail runs straight, and the axes of what is built round it.
#[derive(Clone, Copy, Debug)]
pub(in crate::links::under) struct Stretch {
    /// Where it starts and ends, as distances along the rail.
    pub(in crate::links::under) from: f32,
    pub(in crate::links::under) to: f32,
    /// The trough's centre where it starts.
    pub(in crate::links::under) origin: Vec3,
    /// The level direction it runs in.
    pub(in crate::links::under) along: Vec3,
    /// How far it falls per metre along it.
    pub(in crate::links::under) fall: f32,
}

impl Stretch {
    /// The longest stretch of `rail` that keeps its heading.
    pub(in crate::links::under) fn find(rail: &Rail) -> BuildResult<Self> {
        const STEP: f32 = 0.25;
        let heading = |s: f32| rail.tangent(s).with_y(0.0).normalize_or(Vec3::X);
        let count = (rail.length() / STEP) as u32;
        let (mut best, mut start) = ((0.0, 0.0), 0.0);
        for i in 1..=count {
            let s = i as f32 * STEP;
            if heading(s).dot(heading(start + 1.0)) < 0.999_98 {
                start = s;
            } else if s - start > best.1 - best.0 {
                best = (start, s);
            }
        }
        let (from, to) = best;
        let (a, b) = (rail.position(from), rail.position(to));
        let run = (b - a).with_y(0.0);
        if run.length() < 20.0 {
            return Err(format!("a ride has no straight to build round, only {from}..{to}").into());
        }
        Ok(Self {
            from,
            to,
            origin: a,
            along: run.normalize(),
            fall: (a.y - b.y) / run.length(),
        })
    }

    pub(in crate::links::under) fn length(&self) -> f32 {
        self.to - self.from
    }

    /// How far along the straight `p` is.
    pub(in crate::links::under) fn along(&self, p: Vec3) -> f32 {
        (p - self.origin).dot(self.along)
    }

    /// From the place's axes to the scene's. Height is counted from `level`, a height in the
    /// scene.
    pub(in crate::links::under) fn place(&self, level: f32) -> Mat4 {
        Mat4::from_cols(
            self.along.extend(0.0),
            Vec3::Y.extend(0.0),
            self.along.cross(Vec3::Y).extend(0.0),
            self.origin.with_y(level).extend(1.0),
        )
    }
}

/// An empty mesh.
pub(in crate::links::under) fn empty() -> MeshData {
    MeshData::new(Vec::new(), Vec::new())
}

/// A grid of `cells` patches: `point` gives the place, the way it faces and the texture
/// coordinates at `(a, b)`, both from 0 to 1. The winding follows the way it faces.
pub(in crate::links::under) fn patch(
    mesh: &mut MeshData,
    cells: (u16, u16),
    point: impl Fn(f32, f32) -> (Vec3, Vec3, [f32; 2]),
) {
    let base = mesh.vertices.len() as u16;
    let (across, along) = cells;
    for j in 0..=along {
        for i in 0..=across {
            let (p, n, uv) = point(
                f32::from(i) / f32::from(across),
                f32::from(j) / f32::from(along),
            );
            mesh.vertices.push(Vertex::new(
                p.to_array(),
                n.normalize_or(Vec3::Y).to_array(),
                uv,
            ));
        }
    }
    for j in 0..along {
        for i in 0..across {
            let a = base + j * (across + 1) + i;
            let (b, c, d) = (a + 1, a + across + 1, a + across + 2);
            for tri in [[a, b, d], [a, d, c]] {
                let at = |k: u16| Vec3::from(mesh.vertices[usize::from(k)].pos);
                let facing = (at(tri[1]) - at(tri[0])).cross(at(tri[2]) - at(tri[0]));
                let n = Vec3::from(mesh.vertices[usize::from(tri[0])].normal)
                    + Vec3::from(mesh.vertices[usize::from(tri[1])].normal);
                if facing.dot(n) >= 0.0 {
                    mesh.indices.extend(tri);
                } else {
                    mesh.indices.extend([tri[0], tri[2], tri[1]]);
                }
            }
        }
    }
}

/// `mesh` moved by `place`.
pub(in crate::links::under) fn moved(mesh: &MeshData, place: Mat4) -> MeshData {
    let mut out = mesh.clone();
    for v in &mut out.vertices {
        v.pos = place.transform_point3(Vec3::from(v.pos)).to_array();
        v.normal = (place.transform_vector3(Vec3::from(v.normal)))
            .normalize_or(Vec3::Y)
            .to_array();
    }
    out
}

/// A copy of `mesh` standing `off` proud of it.
pub(in crate::links::under) fn skin(mesh: &MeshData, off: f32) -> MeshData {
    let mut out = mesh.clone();
    for v in &mut out.vertices {
        for k in 0..3 {
            v.pos[k] += v.normal[k] * off;
        }
    }
    out
}

/// Adds one drop's square to `mesh`: its corners share `at` and are told apart by the whole
/// part of `u` (0 to 3); `seed` comes through as `v`.
pub(in crate::links::under) fn speck(mesh: &mut MeshData, at: Vec3, seed: f32) {
    let base = mesh.vertices.len() as u16;
    for k in 0..4_u8 {
        mesh.vertices.push(Vertex::new(
            at.to_array(),
            [0.0, 1.0, 0.0],
            [f32::from(k), seed],
        ));
    }
    mesh.indices
        .extend([0, 1, 2, 1, 3, 2].map(|i: u16| base + i));
}

/// What a shader with its own vertex stage starts with: the engine's bindings, a hash, and the
/// corner of a drop drawn out along its way.
pub(in crate::links::under) const HEAD_WGSL: &str = r#"
struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
struct VertIn { @location(0) pos: vec3<f32>, @location(1) normal_oct: vec2<f32>, @location(2) uv: vec2<f32> };
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) at: vec2<f32>,
    @location(2) look: vec4<f32>,
};
fn hash11(n: f32) -> f32 { return fract(sin(n * 91.3458) * 47453.5453); }
fn corner_of(u: f32) -> vec2<f32> {
    return vec2<f32>(select(-1.0, 1.0, fract(u * 0.5) > 0.25), select(-1.0, 1.0, u > 1.5));
}
fn drop(c: vec3<f32>, v: vec3<f32>, r: f32, corner: vec2<f32>) -> vec3<f32> {
    let see = normalize(c - scene.camera_pos.xyz);
    let way = normalize(v + vec3<f32>(0.0, 1e-4, 0.0));
    var side = cross(way, see);
    side = side / max(length(side), 1e-3);
    let up = normalize(cross(see, side));
    let long = r + 0.5 * length(v);
    return c + side * (corner.x * r) + mix(up, way, clamp(length(v) / r, 0.0, 1.0)) * (corner.y * long);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_straight_is_found_between_its_bends() {
        let mut points: Vec<Vec3> = (0..5)
            .map(|i| Vec3::new(i as f32 * 2.0, 10.0, 0.0))
            .collect();
        points.extend((1..=15).map(|i| Vec3::new(10.0, 10.0 - 0.1 * i as f32, 2.0 * i as f32)));
        let rail = Rail::from_curve(&CatmullRomCurve::new(points), 0.3);
        let stretch = Stretch::find(&rail).expect("it has one");
        assert!(stretch.length() > 24.0, "{stretch:?}");
        assert!(stretch.along.dot(Vec3::Z) > 0.999);
        assert!((stretch.fall - 0.05).abs() < 0.005, "{stretch:?}");
        let place = stretch.place(3.0);
        let p = place.transform_point3(Vec3::new(4.0, 0.0, 1.0));
        assert!((stretch.along(p) - 4.0).abs() < 1e-3 && (p.y - 3.0).abs() < 1e-5);
        // The rider's right, going down the hill, is to the west.
        assert!(p.x < stretch.origin.x - 0.9);
    }
}
