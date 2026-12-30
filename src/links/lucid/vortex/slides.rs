//! The three hundred slides that wind round the ride, the light behind each of them, and the film that
//! winds the other way behind them all.
//!
//! Where the vortex is as wide as a hall they have come loose of what they hang on and drift, some of them as
//! large as a house.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::super::meshkit::{Batch, hash1, smooth};
use super::super::film::{CELLS, Film};
use super::super::strike::STRUCK_WGSL;
use super::{Axis, LONG};
use crate::zones::deep_sky::looks::sparks::quads;
use crate::zones::deep_sky::looks::unseen;

/// How far ahead a hand reaches at most, metres.
pub const FURTHEST: f32 = 17.0;
/// How many slides there are, how many of them go round once, and how many metres apart they are along
/// the ride.
pub const SLIDES: usize = 300;
pub const ROUND: f32 = 18.0;
pub const APART: f32 = FAR / SLIDES as f32;
/// How far they go on, past the picture one slides into and round the tube behind it.
const FAR: f32 = LONG + 24.0;
/// How wide a slide is, for how far out it hangs.
const WIDE: f32 = 0.34;
/// How high one is for how wide.
const HIGH: f32 = 0.935;
/// The pairs of pictures on the sheet that are places, in the order one has been there; after them comes
/// the pair with somebody on this very slide.
const PLACES: f32 = 13.0;
/// The last so many metres show that one.
const LAST: f32 = 15.0;

/// Where they are loose: from where they come off to where they hang again, and there each is so many times as
/// far out and as large as it was, from and to.
pub const LOOSE: (f32, f32, f32, f32) = (75.0, 82.0, 98.0, 106.0);
const LOOSE_OUT: (f32, f32) = (0.62, 1.35);
const LOOSE_SIZE: (f32, f32) = (0.55, 1.15);
/// Those as large as a house: how far along, at what angle, and which pair of pictures. Half of their width.
const GIANTS: [(f32, f32, f32); 4] = [
    (84.0, 0.4, 3.0),
    (89.0, 2.2, 5.0),
    (94.0, 4.0, 1.0),
    (99.0, 1.2, 7.0),
];
const GIANT: f32 = 3.3;
const GIANT_OUT: f32 = 0.80;

/// How far out they hang, and how far along the vortex that is.
const KEYS: [(f32, f32); 9] = [
    (-6.0, 7.6),
    (22.0, 6.6),
    (46.0, 3.3),
    (62.0, 3.3),
    (78.0, 11.0),
    (100.0, 11.0),
    (120.0, 5.0),
    (LONG, 4.2),
    (FAR, 7.5),
];

/// How far out the slides hang `x` metres along the vortex: wide where one comes in, close about the
/// rider, then as wide as a hall, and in the end a funnel.
pub fn out(x: f32) -> f32 {
    let mut wide = KEYS[0].1;
    for pair in KEYS.windows(2) {
        let ((a, from), (b, to)) = (pair[0], pair[1]);
        if x > a {
            wide = from + (to - from) * smooth(a, b, x);
        }
    }
    wide
}

/// One slide.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slide {
    /// How far along the vortex, how far out and at what angle it hangs before the vortex has turned.
    pub x: f32,
    pub out: f32,
    pub angle: f32,
    /// Which pair of pictures it shows, and of which sheet: no two of a pair that hang side by side are of one.
    pub pair: f32,
    pub sheet: usize,
}

impl Slide {
    /// Number `k`.
    pub fn new(k: usize) -> Self {
        let x = (k as f32 + 0.5) * APART;
        let place = if x > LONG - LAST {
            // The last of them, and all that are behind the picture.
            PLACES
        } else {
            // Mostly where one was by then, and a little of before and after.
            let there = x / (LONG - LAST) * PLACES;
            (there + 3.4 * (hash1(k as u32, 7) - 0.5)).clamp(0.0, PLACES - 0.01)
        };
        Self {
            x,
            out: out(x),
            angle: k as f32 / ROUND * TAU,
            pair: place.floor(),
            sheet: (k + k / ROUND as usize) % 3,
        }
    }

    /// Half of its width.
    #[cfg(test)]
    pub fn half(&self) -> f32 {
        0.5 * WIDE * self.out
    }

    /// Where its middle is once the vortex has turned by `spin`.
    pub fn at(&self, axis: &Axis, spin: f32) -> Vec3 {
        axis.at(self.x, self.out, self.angle + spin)
    }
}

/// How far the wave has come that turns everything over ([`super::Wave`]), and what the dark is like where it
/// has been. Needs the axis; uniform 1 = (from where, to where).
pub const SWEPT_WGSL: &str = r#"
fn swept(x: f32) -> f32 {
    return smoothstep(model.custom[1].y, model.custom[1].y - 7.0, x) * smoothstep(model.custom[1].x, model.custom[1].x + 3.0, x);
}
fn dusk(x: f32) -> vec3<f32> { return mix(vec3<f32>(0.0045, 0.0052, 0.0105), vec3<f32>(0.011, 0.018, 0.058), swept(x)); }
"#;

/// Where a slide is, for the slides and for the light behind them. A vertex is (how far along, how far
/// out, at what angle) and (across the slide and 4 for every pair of pictures, up and 4 for a giant).
///
/// Uniform 0 = (how far the vortex has turned, how far along the rider is, how bright), 1 = (from where to
/// where all of it is as it was then), 2 to 7 = (where a hand has turned them over, how far about it), 8 to 14 = what glows
/// ([`STRUCK_WGSL`]).
const HUNG_WGSL: &str = r#"
struct Hung {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) q: vec2<f32>,
    @location(1) @interpolate(flat) cell: f32,
    @location(2) glow: f32,
    @location(3) world_pos: vec3<f32>,
    @location(4) slant: f32,
    @location(5) then: f32,
};
fn turned_over(base: vec3<f32>, x: f32) -> f32 {
    var k = swept(x);
    for (var i = 2; i < 8; i++) {
        let place = model.custom[i];
        if (place.w > 0.01) { k = max(k, smoothstep(place.w, place.w - 1.6, distance(base, place.xyz))); }
    }
    return k;
}
fn hang(v: VertIn, grown: f32, back: f32) -> Hung {
    let x = v.pos.x;
    let far_out = v.pos.y;
    let pair = floor((v.uv.x + 2.0) / 4.0);
    let giant = floor((v.uv.y + 2.0) / 4.0);
    let q = vec2<f32>(v.uv.x - 4.0 * pair, v.uv.y - 4.0 * giant);
    let h = hash22(vec2<f32>(x * 3.1, v.pos.z));
    let base = ORIGIN + ON * x + (RIGHT * cos(v.pos.z) + UP * sin(v.pos.z)) * far_out;
    let t = scene.time.x;
    // Loose, each goes a way of its own, slowly, about where it hung.
    let loose = smoothstep(LOOSE.x, LOOSE.y, x) * smoothstep(LOOSE.w, LOOSE.z, x) * (1.0 - giant);
    let own = hash22(vec2<f32>(v.pos.z * 5.3, x * 1.9));
    let a = v.pos.z + model.custom[0].x + loose * ((own.x - 0.5) * 0.35 + 0.06 * sin(t * 0.31 + own.y * 40.0));
    let outward = RIGHT * cos(a) + UP * sin(a);
    let far_off = far_out * mix(mix(1.0, mix(LOOSE_OUT.x, LOOSE_OUT.y, h.y), loose), GIANT_OUT, giant);
    let on = x + loose * ((own.y - 0.5) * 1.6 + 0.25 * sin(t * 0.43 + own.x * 40.0));
    // Hung like the cabins of a wheel: always upright. From afar they look at whoever comes, and they turn as
    // one goes past.
    let ahead = x - model.custom[0].y;
    let look = mix(1.36, 0.42, smoothstep(1.0, 13.0, ahead)) + (0.05 + 0.30 * loose + 0.12 * giant) * sin(t * mix(0.7, 0.23, max(loose, giant)) + h.x * 6.28);
    let n0 = normalize(-ON * cos(look) - outward * sin(look));
    var side = normalize(cross(UP, n0));
    let over = cross(n0, side);
    // What a hand has touched turns over once about itself, and has the other picture on its back.
    let k = turned_over(base, x);
    var turn = 3.14159265 * k;
    if (k > 0.5) { turn -= 3.14159265; }
    let n = n0 * cos(turn) + side * sin(turn);
    side = side * cos(turn) - n0 * sin(turn);
    let half = mix(0.5 * WIDE * far_out * mix(1.0, mix(LOOSE_SIZE.x, LOOSE_SIZE.y, own.y), loose), GIANT, giant);
    // The lamp is flat, and wholly behind it.
    let curl = select(0.10 * half * (q.x * q.x - 0.4) * (0.4 + h.y), 0.0, back > 0.0);
    let p = ORIGIN + ON * on + outward * far_off + (side * q.x + over * q.y * HIGH) * half * grown + n * (curl - back * half);
    var out: Hung;
    out.clip_pos = scene.view_proj * vec4<f32>(p, 1.0);
    out.q = q * grown;
    // Fifteen pairs to a sheet, and two pictures to a pair.
    out.cell = pair * 2.0 + step(0.5, k);
    out.glow = struck(base) + 0.9 * sin(3.14159265 * k);
    out.then = smoothstep(0.45, 1.0, k);
    out.world_pos = p;
    out.slant = abs(cos(turn));
    return out;
}
"#;

const SLIDE_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> Hung { return hang(v, 1.0, 0.0); }
@fragment
fn fs_main(in: Hung) -> @location(0) vec4<f32> {
    let q = vec2<f32>(in.q.x, in.q.y * HIGH) * 0.5;
    let pixel = max(fwidth(q.x) + abs(dpdy(q.x)), fwidth(q.y)) * 0.7;
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    var c = frame(q, in.cell, pixel, 0.0, in.then) * model.custom[0].z * (1.0 + 0.9 * in.glow);
    // The room at the end shines on whatever hangs near it, and most on its edges.
    let x = dot(in.world_pos - ORIGIN, ON);
    let edge = max(abs(in.q.x), abs(in.q.y));
    c += vec3<f32>(1.0, 0.52, 0.26) * smoothstep(LONG - 34.0, LONG, x) * (0.05 + 0.40 * pow(edge, 10.0));
    c = mix(c, dusk(x), 1.0 - exp(-far * 0.006));
    return vec4<f32>(c, 1.0);
}
"#;

/// The lamp behind a slide, seen round it: of the colour that its picture has on the whole.
const BEHIND_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> Hung { return hang(v, 2.1, 0.10); }
@fragment
fn fs_main(in: Hung) -> @location(0) vec4<f32> {
    let q = vec2<f32>(in.q.x, in.q.y * HIGH) * 0.5;
    let off = max(rounded(q, vec2<f32>(0.47, 0.43), 0.06), 0.0);
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    let much = (exp(-off * 11.0) * 0.55 + exp(-off * 60.0) * 0.5) * smoothstep(0.56, 0.0, off);
    let tint = mix(vec3<f32>(0.13, 0.15, 0.22), colour_of(in.cell) * 0.9, in.then);
    // With all of them lit, those far away would add up to a fog.
    let dims = mix(0.012, 0.045, in.then);
    return vec4<f32>(tint * much * in.slant * model.custom[0].z * (1.0 + 1.2 * in.glow) * exp(-far * dims) * smoothstep(1.2, 3.5, far), 1.0);
}
"#;

/// Steel with all that light round it.
const ROD_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let n = normalize(in.world_normal);
    let off = in.world_pos - ORIGIN;
    // Where the slides are loose, there is nothing that they hung on.
    let x = dot(off, ON);
    if (x > LOOSE.x + 3.0 && x < LOOSE.w - 3.0) { discard; }
    let inward = -normalize(off - ON * dot(off, ON));
    let r = reflect(-away / max(far, 0.01), n);
    // Lit from the middle, where all the pictures look, and with one bright line along it.
    let lit = 0.10 + 0.42 * pow(0.5 + 0.5 * dot(n, inward), 2.0);
    let line = pow(max(dot(r, normalize(inward - ON * 0.4)), 0.0), 14.0);
    let c = vec3<f32>(0.16, 0.17, 0.24) * lit + vec3<f32>(0.80, 0.84, 1.0) * line * 0.45;
    return vec4<f32>(c * exp(-far * 0.012), 1.0);
}
"#;

/// The film behind them. A vertex is (how far along, how far out, at what angle) and (pictures along the
/// film, across it). Uniform 0 = (how far the vortex has turned, how far that takes it, how bright, how far
/// out of focus), 1 as for the slides.
const BAND_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let a = v.pos.z + model.custom[0].y * model.custom[0].x;
    let p = ORIGIN + ON * v.pos.x + (RIGHT * cos(a) + UP * sin(a)) * v.pos.y;
    return shown(p, -ON, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let i = floor(in.uv.x);
    let q = vec2<f32>(fract(in.uv.x) - 0.5, in.uv.y * 0.4675);
    let pixel = max(fwidth(in.uv.x), fwidth(q.y));
    let cell = any_cell(hash21(vec2<f32>(i, 4.0)));
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    let x = dot(in.world_pos - ORIGIN, ON);
    let then = swept(x);
    // A little out of focus, as what is behind is, and dim.
    var c = frame(q, cell, min(max(pixel, 0.004), 0.2), model.custom[0].w, then) * model.custom[0].z;
    c = mix(c, dusk(x), 1.0 - exp(-far * 0.010));
    return vec4<f32>(c, 1.0);
}
"#;

/// The slides.
pub struct Slides {
    all: Vec<Slide>,
    nodes: [NodeId; 2],
    bands: Vec<(NodeId, Layer)>,
    rails: Vec<NodeId>,
    axis: Axis,
}

/// How things are with them for one picture.
pub struct Now<'a> {
    pub spin: f32,
    /// How far along the rider is, and how bright it is.
    pub x: f32,
    pub bright: f32,
    /// From where to where they are all turned over.
    pub over: (f32, f32),
    /// Where a hand has turned them over, and how far about it.
    pub touched: &'a [[f32; 4]; 6],
    pub glows: &'a [[f32; 4]; 6],
    /// How closely it glows, see [`super::super::strike::glow`].
    pub close: (f32, f32),
}

impl Slides {
    pub fn new(scene: &mut Scene, axis: Axis, film: &Film) -> Self {
        let all: Vec<Slide> = (0..SLIDES).map(Slide::new).collect();
        let consts = format!(
            "{}const WIDE = {WIDE:.4};\nconst HIGH = {HIGH:.4};\nconst LOOSE = vec4<f32>({:.1}, {:.1}, {:.1}, {:.1});\nconst LOOSE_OUT = vec2<f32>({:.3}, {:.3});\nconst LOOSE_SIZE = vec2<f32>({:.3}, {:.3});\nconst GIANT = {GIANT:.3};\nconst GIANT_OUT = {GIANT_OUT:.3};\n{SWEPT_WGSL}",
            axis.wgsl(),
            LOOSE.0,
            LOOSE.1,
            LOOSE.2,
            LOOSE.3,
            LOOSE_OUT.0,
            LOOSE_OUT.1,
            LOOSE_SIZE.0,
            LOOSE_SIZE.1
        );
        // Four strips to a slide, for the curl that film has.
        const STRIPS: usize = 4;
        const ALL: usize = SLIDES + GIANTS.len();
        let vertex = |k: usize, x: f32, y: f32| {
            let (at, pair, giant) = if let Some(slide) = all.get(k) {
                let pair = slide.pair + (slide.sheet * CELLS / 2) as f32;
                ([slide.x, slide.out, slide.angle], pair, 0.0)
            } else {
                let (x, angle, pair) = GIANTS[k - SLIDES];
                ([x, out(x), angle], pair, 1.0)
            };
            Vertex::new(at, [0.0, 1.0, 0.0], [x + 4.0 * pair, y + 4.0 * giant])
        };
        let mesh = quads(ALL * STRIPS, |k, [x, y]| {
            let across = ((k % STRIPS) as f32 + 0.5 + 0.5 * x) / STRIPS as f32 * 2.0 - 1.0;
            vertex(k / STRIPS, across, y)
        });
        let halo = quads(ALL, |k, [x, y]| vertex(k, x, y));
        let look = |own: &str| {
            film.look(&[&consts, STRUCK_WGSL, HUNG_WGSL, own])
                .with_double_sided(true)
        };
        let light = look(BEHIND_WGSL).additive().with_depth_write(false);
        let nodes = [
            scene.add(unseen(Geometry::custom(mesh), look(SLIDE_WGSL), "slides")),
            scene.add(unseen(Geometry::custom(halo), light, "slides-light")),
        ];
        let look = film.look(&[&consts, BAND_WGSL]).with_double_sided(true);
        let bands = (LAYERS.iter())
            .flat_map(|layer| [0.0, PI].map(|from| (layer, from)))
            .map(|(layer, from)| {
                let mesh = Geometry::custom(band(layer, from));
                (scene.add(unseen(mesh, look.clone(), "film-band")), *layer)
            })
            .collect();
        // What they all hang on: two rods that wind along behind them.
        const FINE: usize = 4;
        let mut rods = Batch::new();
        for off in [-0.10, 0.10] {
            let at = |k: usize| {
                let k = k as f32 / FINE as f32;
                let x = (k + 0.5) * APART;
                let wide = 1.05 * out(x);
                axis.across(k / ROUND * TAU) * wide + axis.on * (x + off * wide)
            };
            for k in 1..SLIDES * FINE {
                rods.rod(at(k - 1), at(k), 0.030, 6);
            }
        }
        let metal = ShaderMaterial::from_fragment(format!("{consts}{ROD_WGSL}"));
        let rails = (rods.finish().into_iter())
            .map(|mesh| {
                let mesh = unseen(Geometry::custom(mesh), metal.clone(), "slides-rail");
                scene.add(mesh.with_position(axis.origin))
            })
            .collect();
        Self {
            all,
            nodes,
            bands,
            rails,
            axis,
        }
    }

    /// The slide that a hand held out at `x` metres reaches when the vortex has turned by `spin`: where one
    /// looks, ahead and up, on the right and then on the left. Where it was before the vortex turned.
    pub fn reached(&self, x: f32, spin: f32, pull: u32) -> Vec3 {
        const HIGH: f32 = 0.80;
        let wanted = if pull.is_multiple_of(2) {
            HIGH
        } else {
            PI - HIGH
        };
        let ahead = x + (2.1 * out(x + 8.0)).clamp(8.0, FURTHEST);
        let off = |slide: &Slide| {
            let turned = (slide.angle + spin - wanted + PI).rem_euclid(TAU) - PI;
            (slide.x - ahead).abs() * 0.35 + turned.abs() * 3.0
        };
        (self.all.iter())
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .map_or(Vec3::ZERO, |slide| slide.at(&self.axis, 0.0))
    }

    pub fn show(&self, scene: &mut Scene, now: &Now<'_>) {
        for node in self.nodes {
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [now.spin, now.x, now.bright, 0.0];
                shader.uniforms[1] = [now.over.0, now.over.1, 0.0, 0.0];
                shader.uniforms[2..8].copy_from_slice(now.touched);
            }
            super::super::strike::glow(scene, node, now.glows, now.close);
        }
        for (node, layer) in &self.bands {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0] = [now.spin, layer.spins, now.bright * layer.bright, layer.soft];
                shader.uniforms[1] = [now.over.0, now.over.1, 0.0, 0.0];
            }
        }
        let turn = Quat::from_axis_angle(-self.axis.on, now.spin);
        for node in &self.rails {
            if let Some(transform) = scene.transform_mut(*node) {
                transform.rotation = turn;
            }
        }
    }
}

/// Film that winds round everything behind the slides, two lengths of it, half a turn apart.
#[derive(Clone, Copy, Debug)]
struct Layer {
    /// How far out it is for how far out the slides are: so much, and so many times as much.
    out: (f32, f32),
    /// How often it goes round, and how fast it turns for how fast the vortex does; less than nothing is the
    /// other way.
    turns: f32,
    spins: f32,
    /// How bright it is, and how far out of focus.
    bright: f32,
    soft: f32,
}

const LAYERS: [Layer; 2] = [
    Layer {
        out: (4.2, 1.18),
        turns: -6.5,
        spins: -0.6,
        bright: 0.24,
        soft: 1.1,
    },
    // Where there was nothing but the dark.
    Layer {
        out: (10.0, 2.1),
        turns: 5.0,
        spins: 0.35,
        bright: 0.21,
        soft: 1.8,
    },
];

/// One length of `layer` that begins at the angle `from`.
fn band(layer: &Layer, from: f32) -> MeshData {
    const STEPS: usize = 760;
    let turns = layer.turns;
    let point = |k: usize| {
        let share = k as f32 / STEPS as f32;
        let x = -4.0 + (FAR + 2.0) * share;
        (
            x,
            layer.out.0 + layer.out.1 * out(x),
            from + TAU * turns * share,
        )
    };
    // How many pictures there are from its start to each of the steps.
    let mut along = vec![0.0];
    for k in 1..=STEPS {
        let ((x0, r, a0), (x1, _, a1)) = (point(k - 1), point(k));
        let far = Vec2::new(x1 - x0, (a1 - a0) * r).length();
        along.push(along[k - 1] + far / (0.62 * r));
    }
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (k, along) in along.iter().enumerate() {
        let (x, r, angle) = point(k);
        for side in [-1.0f32, 1.0] {
            // Nearly across the way, as wide as its pictures ask for.
            let half = 0.5 * 0.62 * r * HIGH;
            let slope = -TAU * turns / (FAR + 2.0) * r;
            let long = (1.0 + slope * slope).sqrt();
            let at = [
                x + side * half * slope / long,
                r,
                angle + side * half / long / r,
            ];
            (mesh.vertices).push(Vertex::new(at, [0.0, 1.0, 0.0], [*along, side]));
        }
        if k > 0 {
            let a = (2 * k - 2) as u16;
            mesh.indices.extend([a, a + 1, a + 3, a, a + 3, a + 2]);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_loose_keeps_clear_too() {
        let corner = (1.0 + HIGH * HIGH).sqrt();
        for k in 0..60 {
            let x = LOOSE.0 + (LOOSE.3 - LOOSE.0) * k as f32 / 60.0;
            let much = smooth(LOOSE.0, LOOSE.1, x) * smooth(LOOSE.3, LOOSE.2, x);
            let far = out(x) * (1.0 + (LOOSE_OUT.0 - 1.0) * much);
            let half = 0.5 * WIDE * out(x) * (1.0 + (LOOSE_SIZE.1 - 1.0) * much);
            assert!(far - half * corner > 1.35, "at {x}");
        }
        for (x, ..) in GIANTS {
            assert!(
                out(x) * GIANT_OUT - GIANT * corner > 1.8,
                "the giant at {x}"
            );
        }
    }

    #[test]
    fn no_picture_hangs_beside_itself() {
        let all: Vec<Slide> = (0..SLIDES).map(Slide::new).collect();
        for (k, slide) in all.iter().enumerate() {
            for near in [k + 1, k + ROUND as usize]
                .iter()
                .filter_map(|k| all.get(*k))
            {
                assert!(
                    (near.pair, near.sheet) != (slide.pair, slide.sheet),
                    "slide {k}"
                );
            }
        }
    }

    #[test]
    fn the_slides_keep_clear_of_whoever_rides_and_show_every_place_in_order() {
        let mut seen = [0usize; PLACES as usize + 1];
        let mut last = 0.0f32;
        for k in 0..SLIDES {
            let slide = Slide::new(k);
            // Turned any way, its corner is over a metre from the middle of the way.
            let corner = slide.half() * (1.0 + HIGH * HIGH).sqrt();
            assert!(slide.out - corner > 1.35, "slide {k} is too near");
            assert!((0.0..=FAR).contains(&slide.x));
            seen[slide.pair as usize] += 1;
            assert!(slide.pair > last - 4.5, "slide {k} is out of order");
            last = last.max(slide.pair);
        }
        assert!(seen.iter().all(|many| *many >= 8), "{seen:?}");
    }
}
