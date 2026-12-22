//! Surfaces that will not keep still: the patterns of the fourth lap. The meshes are those that are
//! there anyway and nothing is baked again. A [`Dream`] either takes the place of a surface's
//! material, and then its own picture swims, or lies over it as a thin skin.
//!
//! All of it hangs on one dial, [`Dream::depth`]: at `0.0` a surface looks as it always did, at
//! `1.0` there is little left of it. Nothing flashes: the patterns drift, their colours wander
//! round the wheel over half a minute and more, and brightness follows the light of the room.
//!
//! The shapes are those people see when they close their eyes: lattices, webs, tunnels, spirals.

use relic::prelude::*;

use crate::sea::COMMON_WGSL;

/// What every one of these shaders shares. Uniforms: 0 = (depth, clock, metres per figure, relief),
/// 1 = (what the centred figures are centred on, hue), 2 = (kind, kept of the own picture's colour,
/// glow, opacity), 3 = (tint, repeats of the picture per unit of UV).
pub(crate) const DREAM_WGSL: &str = r#"
struct Figure { high: f32, hue: f32, line: f32 };
// A flat pair of coordinates in metres for whatever way a surface faces.
fn lying(p: vec3<f32>, n: vec3<f32>) -> vec2<f32> {
    let a = abs(n);
    let wall = select(p.xy, vec2<f32>(p.z, p.y), a.x > a.z);
    return select(wall, p.xz, a.y > max(a.x, a.z));
}
// The lap's own colours, one running into the next round a wheel: plum, crimson, amber, cream,
// jade and indigo, as on a fairground organ. Linear light.
fn hue(h: f32) -> vec3<f32> {
    let k = fract(h) * 6.0;
    let f = smoothstep(0.12, 0.88, fract(k));
    var a = vec3<f32>(0.13, 0.02, 0.17);
    var b = vec3<f32>(0.55, 0.035, 0.09);
    if (k >= 5.0) { a = vec3<f32>(0.03, 0.06, 0.32); b = vec3<f32>(0.13, 0.02, 0.17); }
    else if (k >= 4.0) { a = vec3<f32>(0.02, 0.36, 0.30); b = vec3<f32>(0.03, 0.06, 0.32); }
    else if (k >= 3.0) { a = vec3<f32>(0.86, 0.68, 0.42); b = vec3<f32>(0.02, 0.36, 0.30); }
    else if (k >= 2.0) { a = vec3<f32>(0.90, 0.30, 0.04); b = vec3<f32>(0.86, 0.68, 0.42); }
    else if (k >= 1.0) { a = vec3<f32>(0.55, 0.035, 0.09); b = vec3<f32>(0.90, 0.30, 0.04); }
    return mix(a, b, f);
}
fn swirl(p: vec2<f32>, t: f32) -> vec2<f32> {
    let a = vec2<f32>(noise2(p + vec2<f32>(0.0, t * 0.11)), noise2(p + vec2<f32>(5.2, 1.3 - t * 0.09))) - 0.5;
    let q = p + 1.9 * a;
    return p + 2.3 * (vec2<f32>(noise2(q * 1.3 + vec2<f32>(1.7, 9.2 + t * 0.07)), noise2(q * 1.3 + vec2<f32>(8.3 - t * 0.06, 2.8))) - 0.5);
}
// Currents: bands that run beside each other like the rings of a tree, and never cross.
fn currents(p: vec2<f32>, t: f32) -> Figure {
    let q = swirl(p, t);
    let f = noise2(q * 0.9) * 0.7 + noise2(q * 2.1 + 3.0) * 0.3;
    let bands = f * 13.0 - t * 0.16;
    let w = abs(fract(bands) - 0.5) * 2.0;
    // Every band has a braid of its own down the middle, finer than itself.
    let along = dot(q, vec2<f32>(0.8, -0.6)) * 5.0;
    let braid = abs(sin(along * 3.1416 + floor(bands) * 1.7)) * 0.42;
    let thread = smoothstep(0.12, 0.02, abs(w - braid));
    return Figure(1.0 - w * w + 0.35 * thread, floor(bands) * 0.171 + f * 0.5 + 0.06 * w, smoothstep(0.84, 0.96, w) * 0.8 + 0.6 * thread);
}
// A honeycomb, each cell of which opens and closes in its own time.
fn comb(p: vec2<f32>, t: f32) -> Figure {
    let s = vec2<f32>(1.0, 1.7320508);
    let q = p + 0.16 * (swirl(p * 0.6, t) - p * 0.6);
    let a = q - s * floor(q / s + 0.5);
    let b = q + s * 0.5 - s * floor((q + s * 0.5) / s + 0.5);
    let near = dot(a, a) < dot(b, b);
    let c = select(b, a, near);
    let id = q - c;
    let r = abs(c);
    let edge = max(dot(r, s * 0.5), r.x) * 2.0;
    let open = 0.5 + 0.32 * sin(t * 0.5 + 6.2831 * hash21(floor(id * 4.0 + 0.5)));
    let rings = abs(fract(edge * 3.0 - t * 0.12) - 0.5) * 2.0;
    let wall = smoothstep(open, open + 0.16, edge);
    return Figure(mix(rings * 0.35, 1.0, wall), hash21(floor(id * 4.0 + 1.5)) * 0.4 + edge * 0.35, smoothstep(0.9, 0.98, edge) + (1.0 - wall) * smoothstep(0.75, 1.0, rings) * 0.6);
}
// A rose: petals within petals round one centre, and all of it slowly turning and opening.
fn rose(p: vec2<f32>, t: f32) -> Figure {
    let r = length(p) + 1e-4;
    let turn = atan2(p.y, p.x);
    // The logarithm makes every ring a larger copy of the one within it, without end.
    let k = log(r) * 2.4 - t * 0.12;
    let ring = floor(k);
    let f = fract(k);
    let petals = 12.0;
    let lean = turn * petals / 6.2831 + ring * 0.5 + t * 0.05 * select(-1.0, 1.0, fract(ring * 0.5) < 0.25);
    let g = abs(fract(lean) - 0.5) * 2.0;
    let leaf = f + g * g * 0.42;
    let e = abs(leaf - 0.72);
    let eye = length(vec2<f32>((fract(lean) - 0.5) * 1.6, f - 0.34));
    return Figure(1.0 - smoothstep(0.0, 0.5, e) + 0.6 * smoothstep(0.2, 0.05, eye), ring * 0.17 + leaf * 0.25, smoothstep(0.09, 0.03, e) + smoothstep(0.03, 0.0, abs(eye - 0.17)));
}
// Oil on water between two glasses with a lamp behind them.
fn oil(p: vec2<f32>, t: f32) -> Figure {
    let q = p + 0.5 * (swirl(p * 0.7, t) - p * 0.7);
    let a = cells(q * 1.1, t * 0.5);
    let b = cells(q * 2.7 + 7.0, t * 0.6);
    let skin = smoothstep(0.02, 0.2, a);
    return Figure(skin * (0.6 + 0.4 * smoothstep(0.0, 0.3, b)), noise2(q * 0.8 + t * 0.04) * 1.6 + b * 0.25, (1.0 - skin) * 0.8 + 0.35 * (1.0 - smoothstep(0.02, 0.09, b)));
}
fn figure(kind: f32, p: vec2<f32>, t: f32) -> Figure {
    if (kind < 0.5) { return currents(p, t); }
    if (kind < 1.5) { return comb(p, t); }
    if (kind < 2.5) { return rose(p, t); }
    return oil(p, t);
}
"#;

const SURFACE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let dial = model.custom[0];
    let how = model.custom[2];
    let depth = dial.x;
    let t = dial.y;
    var n = normalize(in.world_normal);
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    if (dot(n, to_eye) < 0.0) { n = -n; }
    let centred = select(vec3<f32>(0.0), model.custom[1].xyz, how.x > 1.5 && how.x < 2.5);
    let p = lying(in.world_pos - centred, n) / dial.z;
    let f = figure(how.x, p, t);
    // The picture that was there: it swims along with the figure, by a hand's breadth at most.
    let drift = (vec2<f32>(noise2(p * 0.7 + t * 0.08), noise2(p * 0.7 + 4.7 - t * 0.07)) - 0.5) * 0.35 * depth;
    let own = textureSample(tex0, tex_sampler, (in.uv + drift) * model.custom[3].w).rgb * model.custom[3].rgb;
    let grey = dot(own, vec3<f32>(0.3, 0.55, 0.15));
    // Coarse figures are far away smaller than a pixel: there only their mean colour is left.
    let fine = clamp(1.4 - length(fwidth(p)) * 5.0, 0.0, 1.0);
    let colour = hue(f.hue + model.custom[1].w + t * 0.018);
    // Painted into the surface: its grain and joints stay, or this would be a carpet of light.
    let grain = clamp(0.35 + grey * 2.6, 0.35, 1.5);
    let gilt = vec3<f32>(0.95, 0.72, 0.36);
    let inked = mix(colour * mix(0.55, 1.15, f.high), gilt, clamp(f.line, 0.0, 1.0) * 0.8 * fine) * grain;
    let share = smoothstep(0.0, 1.0, depth * 1.5 - 0.5 * noise2(p * 0.8 + 11.0));
    // Relief: the figure stands out of the wall and the light rakes over it.
    let dx = dpdx(in.world_pos);
    let dy = dpdy(in.world_pos);
    let hx = dpdx(f.high);
    let hy = dpdy(f.high);
    let r1 = cross(dy, n);
    let r2 = cross(n, dx);
    let det = dot(dx, r1);
    let grad = sign(det) * (hx * r1 + hy * r2);
    let paint = mix(own, inked, share * (1.0 - how.y * 0.5));
    let bent = normalize(abs(det) * n - grad * dial.w * share * fine);
    let light = relic_probe_light(in.world_pos + n * 0.05, bent);
    var shown = paint * light;
    shown += mix(colour, gilt, 0.5) * f.line * fine * share * how.z * (0.05 + relic_probe_ambient(in.world_pos));
    let far = length(to_eye);
    let fog = 1.0 - exp(-max(far - scene.fog_params.x, 0.0) / max(scene.fog_params.y, 1.0));
    shown = mix(shown, relic_fog_color(in.world_pos), clamp(fog, 0.0, 1.0) * 0.6);
    // A skin lets the lit surface under it through; whatever takes a surface's place does not.
    let cover = select(1.0, share * how.w * mix(0.8, 1.0, clamp(f.line, 0.0, 1.0)), how.w < 1.0);
    return vec4<f32>(shown, cover);
}
"#;

/// Which figure a surface shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// Bands that run beside each other and never cross.
    #[default]
    Currents,
    /// Honeycomb whose cells open and close.
    Comb,
    /// Petals within petals round [`Dream::centre`].
    Rose,
    /// Oil and dye between two glasses.
    Oil,
}

/// How a surface dreams.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dream {
    pub kind: Kind,
    /// How far it has gone, `0.0..=1.0`.
    pub depth: f32,
    /// Metres per figure.
    pub size: f32,
    /// How far the figure stands out of the surface.
    pub relief: f32,
    /// Where on the wheel its colours begin.
    pub hue: f32,
    /// How much its lines glow by themselves.
    pub glow: f32,
    /// How much of its own colour a surface keeps.
    pub keeps: f32,
    /// What a [`Kind::Rose`] opens round.
    pub centre: Vec3,
}

impl Default for Dream {
    fn default() -> Self {
        Self {
            kind: Kind::Currents,
            depth: 1.0,
            size: 0.6,
            relief: 0.02,
            hue: 0.0,
            glow: 0.35,
            keeps: 0.25,
            centre: Vec3::ZERO,
        }
    }
}

impl Dream {
    /// The material that takes the place of `own`, whose picture it goes on showing.
    pub fn instead_of(&self, own: &StandardMaterial) -> ShaderMaterial {
        let [r, g, b] = own.color;
        let kind = f32::from(self.kind as u8);
        let mut shader =
            ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{DREAM_WGSL}{SURFACE_WGSL}"))
                .with_uniform(0, [self.depth, 0.0, self.size.max(0.05), self.relief])
                .with_uniform(1, self.centre.extend(self.hue).to_array())
                .with_uniform(2, [kind, self.keeps, self.glow, 1.0])
                .with_uniform(3, [r, g, b, 1.0])
                .with_double_sided(own.double_sided);
        shader.textures[0] = own.albedo_map;
        shader
    }

    /// The same as a thin skin over `own`, which goes on being lit and casting its shadow. It is drawn
    /// with the same mesh, and `opacity` of it hides what is below.
    pub fn over(&self, own: &StandardMaterial, opacity: f32) -> ShaderMaterial {
        let mut shader = self.instead_of(own).transparent();
        shader.uniforms[2][3] = opacity.clamp(0.0, 0.99);
        shader
    }
}

/// Tells `nodes` how deep the dream is and what its clock says.
pub fn tell(scene: &mut Scene, nodes: &[NodeId], depth: f32, clock: f32) {
    for node in nodes {
        if let Some(shader) = scene.shader_mut(*node) {
            shader.uniforms[0][0] = depth;
            shader.uniforms[0][1] = clock;
        }
    }
}
