//! The sun over the sea: a rose of five hundred petals of leaded glass. It turns as slowly as nothing one
//! sees turn. All the way down it gets lower and smaller, and in the end it is the plain sun of a pale dawn.
//!
//! It is as far away as the sky, and goes with the rider. All of it is two meshes, its inner rings and its
//! outer ones: which petal a point belongs to is in its texture coordinates, and the vertex shader puts
//! every petal where it is.

use std::f32::consts::TAU;

use relic::prelude::*;

use crate::links::meshkit::smooth;
use crate::sea::MODULE_WGSL;
use crate::vision::petal;

const FOLDS: usize = 50;
const RINGS: usize = 10;
/// How far out its petals reach, and the innermost of them at their outer ends.
const WIDE: f32 = 100.0;
const HEART: f32 = 17.0;
/// How far away it is, and how large it looks at first and at last: the tangent of its half.
const AWAY: f32 = 760.0;
const LARGE: (f32, f32) = (0.125, 0.045);
/// Where it stands at first.
const FIRST: Vec3 = Vec3::new(0.0, 0.17, 0.985);

/// Its glass, from the heart to the rim.
pub const HUES: [u32; 6] = [0xfff0c4, 0xffcc62, 0xff9246, 0xff5a68, 0xe23c98, 0x7c46d2];

/// Uniforms: 0 = (seconds, how bright, -, -); 1 = (how pale, -, -, -); 2 to 7 = the glass.
const TURNS_WGSL: &str = r#"
fn about(p: vec2<f32>, a: f32) -> vec2<f32> {
    let c = cos(a);
    let s = sin(a);
    return vec2<f32>(p.x * c - p.y * s, p.x * s + p.y * c);
}
@vertex
fn vs_main(v: VertIn) -> Glass {
    let t = model.custom[0].x;
    let id = floor(v.uv.x);
    let ring = floor(id / FOLDS);
    let nth = id - ring * FOLDS;
    let far = HEART * pow(GROWS, ring);
    var long = 0.30 * far;
    var wide = far * TURN / FOLDS * 1.7;
    if (ring < 0.5) {
        long = HEART + 0.4;
        wide = far * TURN / FOLDS * 1.15;
    }
    let fold = 0.10;
    let odd = fract(ring * 0.5) * 2.0;
    // All of it goes round as one, too slowly for anybody to see.
    let spin = t * TURN / 400.0;
    var p = v.pos * vec3<f32>(wide, long, wide) - vec3<f32>(0.0, 0.5 * long, 0.0);
    var n = unpacked(v.normal_oct) / vec3<f32>(wide, long, wide);
    let bent = about(p.yz, fold);
    p = vec3<f32>(p.x, bent.x + far, bent.y);
    let leant = about(n.yz, fold);
    n = vec3<f32>(n.x, leant.x, leant.y);
    let a = (nth + 0.5 * odd) / FOLDS * TURN + spin;
    p = vec3<f32>(about(p.xy, a), p.z);
    n = vec3<f32>(about(n.xy, a), n.z);
    let at = (model.world * vec4<f32>(p, 1.0)).xyz;
    var out: Glass;
    out.clip_pos = scene.view_proj * vec4<f32>(at, 1.0);
    out.world_pos = at;
    out.world_normal = normalize((model.world * vec4<f32>(n, 0.0)).xyz);
    out.uv = vec2<f32>(v.pos.x + 0.5, v.uv.y);
    out.own = vec3<f32>(id, length(p.xy) / RIM, wide);
    return out;
}
"#;

/// Its glass. `own` is which petal it is, how far out in the rose, and how wide.
const GLASS_WGSL: &str = r#"
struct Glass {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) own: vec3<f32>,
};
fn roll(n: f32) -> f32 { return fract(sin(n * 12.9898) * 43758.547); }
fn hue(r: f32) -> vec3<f32> {
    let k = clamp(r, 0.0, 0.999) * 5.0;
    let i = u32(k);
    return mix(model.custom[2u + i].rgb, model.custom[3u + i].rgb, smoothstep(0.0, 1.0, fract(k)));
}
@fragment
fn fs_main(in: Glass) -> @location(0) vec4<f32> {
    let r = in.own.y;
    let pot = hue(pow(clamp(r, 0.0, 1.0), 0.80));
    // Brighter towards the heart.
    let shine = (0.95 + 2.3 * pow(1.0 - clamp(r, 0.0, 1.0), 2.4)) * model.custom[0].y;
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let n = normalize(in.world_normal);
    var color: vec3<f32>;
    {
        // Each petal is leaded: a rib down its middle, and veins from it to the edge.
        let x = in.uv.x * 2.0 - 1.0;
        let y = in.uv.y;
        let half = max(1.0 - (y * 2.0 - 1.0) * (y * 2.0 - 1.0), 0.02);
        let across = clamp(x / half, -1.0, 1.0);
        let along = (y - 0.17 * abs(x)) * 5.0 + 0.35;
        let nth = floor(along);
        let vein = 0.5 - abs(fract(along) - 0.5);
        let cell = in.own.x * 13.0 + nth * 3.0 + select(0.0, 1.0, x > 0.0);
        let e = max(fwidth(along), 0.001);
        let ex = max(fwidth(x), 0.001);
        // Where a lead is thinner than a point of the picture it only takes some light away.
        let veins = mix(1.0, smoothstep(0.045, 0.045 + e, vein), smoothstep(0.35, 0.10, e));
        let rib = mix(1.0, smoothstep(0.035, 0.035 + ex, abs(x)), smoothstep(0.35, 0.10, ex));
        // Hot in the middle of every pane, and deeper towards its lead.
        let mid = vec2<f32>((abs(across) - 0.5) * 2.0, (fract(along) - 0.5) * 2.0);
        let hot = exp(-dot(mid, mid) * 1.1);
        let own = 0.62 + 0.62 * roll(cell);
        let shift = (roll(cell + 7.0) - 0.5) * 0.16;
        let stained = mix(pot, hue(clamp(pow(r, 0.80) + shift, 0.0, 1.0)), 0.8);
        let streak = 0.90 + 0.10 * sin(x * 19.0 + 2.6 * sin(y * 9.0 + cell) + cell);
        color = stained * own * streak * (0.42 + 0.95 * hot) + pot * hot * hot * 0.35;
        color = mix(color, vec3<f32>(1.0, 0.95, 0.84) * dot(color, vec3<f32>(0.35, 0.5, 0.15)) * 1.5, hot * hot * 0.22);
        // The lead all round it, as broad as a hand and a little broader on the large ones.
        let edge = (1.0 - abs(across)) * half * 0.5 * in.own.z;
        let broad = 0.10 + 0.012 * in.own.z;
        let eb = max(fwidth(edge), 0.001);
        let round = mix(1.0, smoothstep(broad, broad + eb, edge), smoothstep(1.6, 0.35, eb / broad * 0.5));
        color *= shine * mix(0.08, 1.0, veins * rib * round);
        // The evening on its bulge.
        color += vec3<f32>(1.0, 0.66, 0.46) * pow(1.0 - abs(dot(n, view)), 4.0) * 0.12;
    }
    // The paler the evening, the more it is only light.
    let pale = model.custom[1].x;
    let plain = vec3<f32>(1.25, 0.92, 0.66) + vec3<f32>(2.6, 1.9, 1.2) * exp(-5.0 * r * r) * smoothstep(0.30, 0.70, pale);
    color = mix(color, plain, min(0.75 * pale + 0.7 * smoothstep(0.45, 0.72, pale), 1.0));
    // It goes from its rim inwards, slowly and without an edge, and the plain sun is what is left of it.
    let left = mix(1.4, -0.05, smoothstep(0.36, 0.90, pale));
    return vec4<f32>(color, 1.0 - smoothstep(left - 0.40, left, r));
}
"#;

/// Each ring's petals are so much longer than those of the one within it.
fn grows() -> f32 {
    (WIDE / HEART).powf(1.0 / (RINGS - 1) as f32)
}

/// The petals of `rings`, each one metre long and wide about its own middle.
fn petals(rings: std::ops::Range<usize>) -> Geometry {
    let mut all = MeshData::new(Vec::new(), Vec::new());
    let own = petal(false, 12);
    for id in FOLDS * rings.start..FOLDS * rings.end {
        let first = all.vertices.len() as u16;
        // Texture coordinates are kept with eleven bits: a part of a whole would be lost in them.
        all.vertices.extend(own.vertices.iter().map(|v| {
            let mut v = *v;
            v.uv[0] = id as f32 + 0.5;
            v
        }));
        all.indices.extend(own.indices.iter().map(|i| first + i));
    }
    Geometry::custom(all)
}

/// See the head of the file.
pub struct Rose {
    glass: [NodeId; 2],
}

/// Which way it is, and how large it looks, when everything is so far `pale` and the sun of the dawn is
/// towards `dawn`.
pub fn stands(dawn: Vec3, pale: f32) -> (Vec3, f32) {
    let t = smooth(0.0, 1.0, pale);
    (
        FIRST.lerp(dawn, t).normalize_or(Vec3::Z),
        LARGE.0 + (LARGE.1 - LARGE.0) * t,
    )
}

impl Rose {
    pub fn new(scene: &mut Scene) -> Self {
        let consts = format!(
            "const FOLDS = {FOLDS}.0; const HEART = {HEART:.3}; const GROWS = {:.6}; const TURN = {TAU:.6}; const RIM = {WIDE:.1};",
            grows()
        );
        let mut look =
            ShaderMaterial::new(format!("{MODULE_WGSL}{consts}{GLASS_WGSL}{TURNS_WGSL}"))
                .with_uniform(0, [0.0, 1.0, 0.0, 0.0])
                .with_uniform(1, [0.0; 4])
                .transparent()
                .with_depth_write(true)
                .with_double_sided(true);
        for (k, hex) in HUES.into_iter().enumerate() {
            look = look.with_uniform_color_hex(2 + k, hex, 1.0);
        }
        let glass = [0..RINGS / 2, RINGS / 2..RINGS].map(|rings| {
            scene.add(
                Mesh::from_shader(petals(rings), look.clone())
                    .with_name("again-rose")
                    .with_cast_shadow(false)
                    .with_receive_shadow(false)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            )
        });
        Self { glass }
    }

    /// Moves it on to `time` for a rider whose eye is `at`.
    pub fn show(
        &self,
        scene: &mut Scene,
        at: Vec3,
        (to, large): (Vec3, f32),
        pale: f32,
        time: f32,
    ) {
        // Its face is towards whoever looks.
        let turn = Quat::from_rotation_y((-to.x).atan2(-to.z));
        for node in self.glass {
            if let Some(transform) = scene.transform_mut(node) {
                transform.visible = pale < 0.92;
                transform.position = at + to * AWAY;
                transform.rotation = turn;
                transform.scale = Vec3::splat(AWAY * large / WIDE);
            }
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0][0] = time;
                shader.uniforms[1][0] = pale;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_fits_into_two_meshes() {
        for rings in [0..RINGS / 2, RINGS / 2..RINGS] {
            let mesh = petals(rings.clone()).to_mesh_data();
            assert!(mesh.vertices.len() < 65_000, "{}", mesh.vertices.len());
            // Every point knows whose it is.
            let last = mesh.vertices.iter().map(|v| v.uv[0].floor() as usize).max();
            assert_eq!(last, Some(FOLDS * rings.end - 1));
        }
    }

    /// It only ever gets lower and smaller, and ends where the sun of the last door is.
    #[test]
    fn it_sinks_into_the_dawn() {
        let dawn = super::super::course::way().dawn();
        let (mut high, mut large) = (1.0_f32, 1.0_f32);
        for k in 0..=20 {
            let (to, size) = stands(dawn, k as f32 / 20.0);
            assert!(to.y <= high + 1e-4 && size <= large);
            (high, large) = (to.y, size);
        }
        assert!(stands(dawn, 1.0).0.dot(dawn) > 0.9999);
        assert!(dawn.y > 0.0);
    }
}
