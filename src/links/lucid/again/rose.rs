//! The sun at the end of the river: a rose of five hundred petals of leaded glass, two hundred metres
//! across. It is there from the first moment, low over the valley, and gets larger all through the ride.
//! Its rings turn against each other, a minute or two for a turn. Its innermost petals fold away before
//! the river, and in its heart lies still water.
//!
//! All of it is two meshes, its inner rings and its outer ones: which petal a point belongs to is in its
//! texture coordinates, and the vertex shader puts every petal where it is.

mod loose;

use std::f32::consts::TAU;

use relic::prelude::*;

use super::course::Way;
use crate::assets::register;
use crate::links::meshkit::{smooth, tint};
use crate::sea::MODULE_WGSL;
use crate::vision::petal;
use loose::Loose;

const FOLDS: usize = 50;
const RINGS: usize = 10;
/// How far out its petals reach, and the innermost of them at their outer ends.
pub const WIDE: f32 = 100.0;
const HEART: f32 = 17.0;
/// How far its middle is over the water that runs into it.
const OVER: f32 = 6.0;
/// How far each ring folds away, in radians, from the innermost one outwards.
const FOLD: [f32; 4] = [1.75, 0.62, 0.30, 0.12];
/// Metres before the rose where they begin to, and where they have.
const OPENS: (f32, f32) = (150.0, 45.0);

/// Its glass, from the heart to the rim.
pub const HUES: [u32; 6] = [0xfff0c4, 0xffcc62, 0xff9246, 0xff5a68, 0xe23c98, 0x7c46d2];

/// Uniforms: 0 = (seconds, how bright, how far one is from it, how much of the haze lies over it); 1 = how
/// far the inner four rings are folded; 2 to 7 = the glass.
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
    var fold = 0.10;
    if (ring < 3.5) { fold += model.custom[1][u32(ring)]; }
    let odd = fract(ring * 0.5) * 2.0;
    // Every ring goes the other way than the next, and none as fast as another.
    let spin = t * TURN / (64.0 + 6.0 * ring) * (1.0 - 2.0 * odd);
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
    let t = model.custom[0].x;
    let r = in.own.y;
    let pot = hue(pow(clamp(r, 0.0, 1.0), 0.80));
    // Brighter towards the heart, and a slow swell of light runs outwards through it.
    let swell = 1.0 + 0.13 * sin(r * 9.0 - t * 0.7);
    let shine = (0.95 + 2.3 * pow(1.0 - clamp(r, 0.0, 1.0), 2.4)) * swell * model.custom[0].y;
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
    let far = distance(scene.camera_pos.xyz, in.world_pos);
    let veil = clamp((far - 180.0) / 1500.0, 0.0, 1.0) * model.custom[0].w;
    return vec4<f32>(mix(color, vec3<f32>(1.0, 0.62, 0.42), veil), 1.0);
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

/// The picture that the rose throws: its rows of petals, each a patch of its colour with soft edges.
fn thrown() -> Texture2D {
    const SIZE: u32 = 256;
    let hues = HUES.map(|hex| Vec3::from(tint(hex, 1.0)));
    let mut texels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / (0.5 * SIZE as f32) - Vec2::ONE;
            let r = p.length();
            let row = r * 6.0;
            let odd = 0.5 * (row.floor() % 2.0);
            let turn = p.y.atan2(p.x) / TAU * 18.0 + odd;
            let (u, v) = (turn.fract().abs() * 2.0 - 1.0, row.fract() * 2.0 - 1.0);
            let within = 1.0 - (u.abs() + v * v);
            let nth = turn.floor() * 7.0 + row.floor() * 31.0;
            let at = (crate::links::meshkit::hash1(nth.abs() as u32, 77) * 4.99).min(4.99);
            let hue = hues[at as usize].lerp(hues[at as usize + 1], at.fract());
            let light = (0.10 + 0.90 * smooth(-0.05, 0.45, within)) * smooth(1.0, 0.8, r);
            for c in (hue * light).to_array() {
                texels.push((c.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
            }
            texels.push(255);
        }
    }
    Texture2D::from_rgba8(SIZE, SIZE, texels)
}

/// See the head of the file.
pub struct Rose {
    glass: [NodeId; 2],
    loose: Loose,
    /// The light it throws on whoever is near, by its place in the scene.
    thrown: usize,
    /// Where its middle is.
    pub at: Vec3,
}

impl Rose {
    pub fn new(scene: &mut Scene, way: &Way) -> Self {
        let (water, on, _) = way.water(way.stops.rose);
        let at = water + Vec3::Y * OVER;
        let consts = format!(
            "const FOLDS = {FOLDS}.0; const HEART = {HEART:.3}; const GROWS = {:.6}; const TURN = {TAU:.6}; const RIM = {WIDE:.1};",
            grows()
        );
        let mut look =
            ShaderMaterial::new(format!("{MODULE_WGSL}{consts}{GLASS_WGSL}{TURNS_WGSL}"))
                .with_uniform(0, [0.0, 1.0, 0.0, 0.55])
                .with_double_sided(true);
        for (k, hex) in HUES.into_iter().enumerate() {
            look = look.with_uniform_color_hex(2 + k, hex, 1.0);
        }
        // Its face is towards whoever comes.
        let glass = [0..RINGS / 2, RINGS / 2..RINGS].map(|rings| {
            scene.add(
                Mesh::from_shader(petals(rings), look.clone())
                    .with_name("again-rose")
                    .with_position(at)
                    .with_rotation(Quat::from_rotation_y((-on.x).atan2(-on.z)))
                    .with_cast_shadow(false)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            )
        });
        let picture = register(scene, &thrown());
        let light = SpotLight::new(at, -on, 0xffffff, 0.0, 120.0, 0.42).with_gobo(picture);
        Self {
            glass,
            loose: Loose::new(scene, (&consts, GLASS_WGSL), HUES),
            thrown: scene.add_spot_light(light),
            at,
        }
    }

    /// Moves it on to `time` for a rider at `s`.
    pub fn show(&mut self, scene: &mut Scene, way: &Way, s: f32, time: f32) {
        let left = way.stops.rose - s;
        for node in self.glass {
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0][0] = time;
                shader.uniforms[1] = folds(left);
            }
        }
        self.loose.show(scene, way, (s, time), self.at);
        // Its panes throw their colours over whoever is near: they go with one, and turn slowly.
        let (at, ..) = way.water(s);
        let to = (self.at - at).normalize_or(Vec3::Z);
        let from = at + (to.with_y(0.0).normalize_or(Vec3::Z) * 30.0) + Vec3::Y * 15.0;
        let sways = Vec3::new((time * 0.11).sin() * 5.0, 0.0, (time * 0.083).sin() * 4.0);
        if let Some(light) = scene.spot_lights_mut().get_mut(self.thrown) {
            light.position = from + sways;
            light.direction = (at + to * 4.0 - light.position).normalize_or(Vec3::NEG_Y);
            light.intensity = 900.0
                * (0.35 + 0.65 * smooth(way.stops.lift - 40.0, way.stops.lift + 60.0, s))
                * smooth(way.stops.hall.1 + 10.0, way.stops.wide, s)
                * smooth(-2.0, 25.0, left);
        }
    }
}

/// How far the rings are folded for somebody who has `left` metres to go: the innermost first.
fn folds(left: f32) -> [f32; 4] {
    std::array::from_fn(|ring| {
        let later = ring as f32 * 10.0;
        FOLD[ring] * smooth(OPENS.0 - later, OPENS.1 - later * 0.5, left)
    })
}

#[cfg(test)]
mod tests {
    use super::super::course::way;
    use super::*;

    /// Petal `n` as the shader puts it, before it has turned: a point one of its tips or its middle.
    fn point(n: usize, y: f32, folds: [f32; 4]) -> Vec3 {
        let ring = n / FOLDS;
        let out = HEART * grows().powi(ring as i32);
        let long = if ring == 0 { HEART + 0.4 } else { 0.30 * out };
        let fold = 0.10 + folds.get(ring).copied().unwrap_or(0.0);
        let (sin, cos) = fold.sin_cos();
        let y = (y - 0.5) * long;
        Vec3::new(0.0, out + y * cos, y * sin)
    }

    /// Closed it has no hole in it that one could see the river go through, and open there is room for
    /// the river and its banks.
    #[test]
    fn it_opens_for_the_river() {
        let near = |left: f32| {
            (0..RINGS)
                .flat_map(|ring| [-0.5, 0.0, 0.5].map(|y| point(ring * FOLDS, y, folds(left))))
                .filter(|p| p.z.abs() < 3.0)
                .map(|p| p.truncate().length())
                .fold(f32::MAX, f32::min)
        };
        assert!(near(400.0) < 1.0, "{}", near(400.0));
        let half = way().half(way().stops.rose);
        assert!(near(20.0) > half + 3.0, "{}", near(20.0));
        // As slowly as something that large can.
        let way = way();
        let takes = way.when(way.stops.rose - OPENS.1) - way.when(way.stops.rose - OPENS.0);
        assert!(takes > 6.0, "{takes} s");
    }

    #[test]
    fn it_fits_into_two_meshes() {
        for rings in [0..RINGS / 2, RINGS / 2..RINGS] {
            let mesh = petals(rings.clone()).to_mesh_data();
            assert!(mesh.vertices.len() < 65_000, "{}", mesh.vertices.len());
            assert!(mesh.triangle_count() < 50_000, "{}", mesh.triangle_count());
            // Every point knows whose it is.
            let last = mesh.vertices.iter().map(|v| v.uv[0].floor() as usize).max();
            assert_eq!(last, Some(FOLDS * rings.end - 1));
        }
    }
}
