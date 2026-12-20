//! Water that does not keep to the floor: it leaves it up one wall, runs along the crown, and
//! comes down the other, and drops fall up to it off the bricks below.

use std::f32::consts::PI;

use relic::core::Vertex;
use relic::prelude::*;

use super::bore::CAGED;
use super::stretch::{PLACE_WGSL, Stretch, WALL_LAMPS_WGSL, clear, put};
use crate::links::meshkit::{Batch, hash1, smooth};
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;

/// Half the width of the stream and of the wet film either side of it, in radians round the bore.
const STREAM: f32 = 0.4;
const FILM: f32 = 0.95;
/// How many drops are on their way up.
const DROPS: u32 = 300;

/// Where the stream runs: metres along the stretch between which it climbs to the crown, and
/// between which it comes back down.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stream {
    pub up: (f32, f32),
    pub down: (f32, f32),
}

/// The same for shaders, from uniforms 6 and 7: how far round `phi` is from the stream.
pub(super) const PATH_WGSL: &str = r#"
fn stream_phi(s: f32) -> f32 {
    let p = model.custom[6];
    return 3.14159265 * (smoothstep(p.x, p.y, s) + smoothstep(p.z, p.w, s));
}
fn from_stream(s: f32, phi: f32) -> f32 {
    let d = phi - stream_phi(s);
    return d - 6.2831853 * round(d / 6.2831853);
}
"#;

impl Stream {
    /// How far round from the floor it is, `s` metres along.
    pub(super) fn phi(&self, s: f32) -> f32 {
        PI * (smooth(self.up.0, self.up.1, s) + smooth(self.down.0, self.down.1, s))
    }

    pub(super) fn uniforms(&self) -> [[f32; 4]; 2] {
        [
            [self.up.0, self.up.1, self.down.0, self.down.1],
            [STREAM, FILM, 0.0, 0.0],
        ]
    }

    /// The surface of the water: flat across the stream, then up the wall as a film.
    fn surface(&self, stretch: &Stretch, from: f32, to: f32) -> MeshData {
        const ACROSS: u16 = 14;
        let rings = ((to - from) / 0.16).ceil() as u16;
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        for i in 0..=rings {
            let s = from + (to - from) * f32::from(i) / f32::from(rings);
            let turn = self.phi(s);
            for k in 0..=ACROSS {
                let off = (f32::from(k) / f32::from(ACROSS) * 2.0 - 1.0) * FILM;
                let out = stretch.out(turn + off);
                let lift = 0.007 + (off.cos() - STREAM.cos()).max(0.0) * stretch.radius * 0.8;
                let n = if off.abs() < STREAM {
                    -stretch.out(turn)
                } else {
                    -out
                };
                mesh.vertices.push(Vertex::new(
                    (stretch.at(s, 0.0, 0.0) + out * (stretch.radius - lift)).to_array(),
                    n.to_array(),
                    [off * stretch.radius, stretch.from + s],
                ));
            }
        }
        let stride = ACROSS + 1;
        for i in 0..rings {
            for k in 0..ACROSS {
                let a = i * stride + k;
                let c = a + stride;
                mesh.indices.extend([a, c, a + 1, a + 1, c, c + 1]);
            }
        }
        mesh
    }
}

/// A drop gathers on the bricks, lets go and falls up. `pos` is where it leaves the floor; `uv`
/// the corner of its quad; `normal` holds its phase and its size.
const DROP_WGSL: &str = r#"
const TURN = 0.55;
fn risen(f: f32) -> f32 {
    let k = clamp((f - 0.30) / 0.42, 0.0, 1.0);
    return k * k;
}
"#;

const DROP_VS_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let own = unpacked(v.normal_oct);
    let f = fract(scene.time.x * TURN + own.x * 7.31 + v.pos.x * 1.7 + v.pos.z * 2.3);
    let up = model.custom[3].xyz;
    let here = place(v.pos);
    let q = v.pos - model.custom[1].xyz;
    let x = dot(q, cross(model.custom[2].xyz, up));
    let radius = model.custom[3].w;
    let high = 2.0 * sqrt(max(radius * radius - x * x, 0.0)) - 0.03;
    let k = risen(f);
    let at = v.pos + up * (high * k);
    let eye = scene.camera_pos.xyz - at;
    let side = normalize(cross(up, eye));
    // Far off it is as big as it must be to be seen; close by it is a thin streak.
    let far = smoothstep(0.6, 4.0, length(eye));
    // It swells, stretches as it lets go, and is gone into the stream.
    let size = (0.0055 + 0.0055 * abs(own.z)) * mix(0.45, 1.0, far) * smoothstep(0.0, 0.28, f) * step(f, 0.72);
    let long = 1.0 + mix(5.0, 2.4, far) * sqrt(k) * step(0.30, f);
    return shown(at + side * v.uv.x * size + up * v.uv.y * size * long, normalize(eye), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    if (r > 1.0) { discard; }
    // Like any drop it shows the room upside down: bright at the bottom, with a glint.
    let lit = light_at(in.world_pos, normalize(in.world_normal));
    let bend = 0.5 - 0.5 * in.uv.y;
    let rim = smoothstep(0.55, 1.0, r);
    let glint = smoothstep(0.35, 0.0, length(in.uv - vec2<f32>(-0.3, 0.45)));
    let color = lit * (0.16 + 1.1 * bend * bend) * (1.0 - 0.45 * rim) + model.custom[4].rgb * glint * 1.8;
    // Right before the eye it is gone too soon to be seen at all.
    let seen = smoothstep(0.7, 1.8, distance(in.world_pos, scene.camera_pos.xyz));
    return vec4<f32>(color, clamp(0.35 + 0.35 * rim + 0.6 * glint + 0.3 * bend, 0.0, 1.0) * seen);
}
"#;

/// Where a drop arrives a ring runs out over the stream.
const RING_VS_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let own = unpacked(v.normal_oct);
    let f = fract(scene.time.x * TURN + own.x * 7.31 + v.pos.x * 1.7 + v.pos.z * 2.3);
    let up = model.custom[3].xyz;
    let a = model.custom[2].xyz;
    let side = cross(a, up);
    let x = dot(v.pos - model.custom[1].xyz, side);
    let radius = model.custom[3].w;
    let high = radius + cos(0.4) * radius * 0.985 - 0.012 - (radius - sqrt(max(radius * radius - x * x, 0.0)));
    let age = clamp((f - 0.72) / 0.28, 0.0, 1.0);
    // It is carried along with the water.
    let at = v.pos + up * high + a * age * 0.55;
    let size = 0.015 + 0.14 * age;
    // The normal is not needed and carries the ring's age.
    return shown(at + (side * v.uv.x + a * v.uv.y) * size * step(0.72, f), vec3<f32>(age, 1.0, 0.0), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    let ring = smoothstep(0.16, 0.0, abs(r - 0.82)) + 0.5 * smoothstep(0.12, 0.0, abs(r - 0.5));
    let age = in.world_normal.x / max(in.world_normal.y, 0.01);
    let lit = light_at(in.world_pos, vec3<f32>(0.0, -1.0, 0.0));
    // A ripple: light on the side it leans to, dark on the other.
    let lean = 0.5 + 0.5 * in.uv.x / max(r, 0.01) * sign(0.82 - r);
    return vec4<f32>(lit * mix(0.10, 1.25, lean), ring * (1.0 - age) * 0.42);
}
"#;

/// The water: a hand deep in the middle and clear. It runs in crossing ripples, down to ones a
/// finger wide where the eye is close; they bend the look to the brick under it, gather the light
/// on that, and mirror the bore across, lamps and all. Texture 0 = the brick's colour.
const WATER_WGSL: &str = r#"
// Noise (x) and how it changes across and along (yz).
fn sloped(p: vec2<f32>) -> vec3<f32> {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let du = 30.0 * f * f * (f * (f - 2.0) + 1.0);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0)) - a;
    let c = hash21(i + vec2<f32>(0.0, 1.0)) - a;
    let d = hash21(i + vec2<f32>(1.0, 1.0)) - a - b - c;
    return vec3<f32>(a + b * u.x + c * u.y + d * u.x * u.y, du * (vec2<f32>(b, c) + d * u.yx));
}
// One train of ripples: `q` is across and along, `turn` how far it runs aslant, `size` its
// ripples to the metre either way. They have sharp backs and flat bellies, as water has.
fn train(q: vec2<f32>, turn: f32, size: vec2<f32>, high: f32, pixel: f32) -> vec3<f32> {
    let k = vec2<f32>(cos(turn), sin(turn));
    let w = sloped(vec2<f32>(q.x * k.x - q.y * k.y, q.x * k.y + q.y * k.x) * size);
    let v = w.x * 2.0 - 1.0;
    let g = sqrt(v * v + 0.035);
    let d = -2.0 * v / g * w.yz * size;
    let seen = clamp(1.3 - pixel * max(size.x, size.y) * 1.1, 0.0, 1.0);
    return vec3<f32>(1.0 - g, d.x * k.x + d.y * k.y, d.y * k.x - d.x * k.y) * high * seen;
}
// Its height and slopes, in metres.
fn ripples(x: f32, s: f32, t: f32, pixel: f32) -> vec3<f32> {
    let sway = noise2(vec2<f32>(x * 3.0 + 9.0, s * 0.8 - t * 1.1)) - 0.5;
    let q = vec2<f32>(x + sway * 0.10, s);
    var h = train(q - vec2<f32>(0.0, t * 1.7), 0.12, vec2<f32>(6.5, 1.7), 0.0095, pixel);
    h += train(q - vec2<f32>(0.0, t * 2.3), 0.55, vec2<f32>(13.0, 5.0), 0.0060, pixel);
    h += train(q - vec2<f32>(3.1, t * 2.0), -0.62, vec2<f32>(21.0, 8.0), 0.0040, pixel);
    h += train(q - vec2<f32>(1.7, t * 2.6), 0.95, vec2<f32>(47.0, 19.0), 0.0017, pixel);
    h += train(q - vec2<f32>(8.3, t * 1.8), -0.85, vec2<f32>(90.0, 41.0), 0.0008, pixel);
    return h;
}
fn brick(here: Place, lod: f32) -> vec3<f32> {
    let uv = vec2<f32>(here.s / 2.67, here.phi / 3.14159265);
    return textureSampleLevel(tex0, tex_sampler, uv, lod).rgb;
}
// What is seen from `at` along `way`: the wall across the bore, or the lamps on it.
fn across(at: vec3<f32>, way: vec3<f32>, blur: f32) -> vec3<f32> {
    let a = model.custom[2].xyz;
    let q = at - model.custom[1].xyz;
    let p = q - a * dot(q, a);
    let r = way - a * dot(way, a);
    let rr = max(dot(r, r), 1e-4);
    let b = dot(p, r);
    let far = (sqrt(max(b * b - rr * (dot(p, p) - model.custom[3].w * model.custom[3].w), 0.0)) - b) / rr;
    let here = place(at + way * min(far, 30.0));
    var seen = brick(here, 2.0) * vec3<f32>(1.9, 1.6, 1.35) * light_at(at + way * min(far, 30.0), here.inward);
    let k0 = floor((here.s - FIRST_LAMP) / model.custom[4].w + 0.5);
    for (var i = -2; i <= 1; i++) {
        let k = k0 + f32(i);
        if (k < 0.0 || k >= lamp_count()) { continue; }
        let d = lamp(k) - at;
        let along = dot(d, way);
        if (along < 0.0) { continue; }
        let off = d - way * along;
        let size = 0.0042 + blur * blur * along * along;
        seen += model.custom[4].rgb * (30.0 * 0.0042 / size * exp(-dot(off, off) / size) + 0.5 * exp(-dot(off, off) * 9.0));
    }
    return seen;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let here = place(in.world_pos);
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let x = in.uv.x;
    let s = here.s;
    let pixel = max(fwidth(x), fwidth(s) * 0.4);
    let radius = model.custom[3].w;
    let half = model.custom[7].x * radius * 0.97;
    // Either bank laps at the brick in its own way.
    let side = sign(x) * 7.0;
    let lap = noise2(vec2<f32>(s * 2.9 - t * 1.3, side)) * 0.13 + noise2(vec2<f32>(s * 11.0 - t * 3.0, side + 3.0)) * 0.05
        + noise2(vec2<f32>(s * 37.0 - t * 4.0, side + 5.0)) * 0.015;
    let bank = half * (0.82 + 0.20 * noise2(vec2<f32>(s * 1.1, side)) + lap);
    let inside = smoothstep(bank, bank - 0.004 - pixel, abs(x));
    if (inside <= 0.0) { discard; }
    let brim = smoothstep(0.035, 0.0, bank - abs(x));
    var h = ripples(x, s, t, pixel);
    // It thins out to its banks, and stands up in a lip there.
    h = h * (1.0 - 0.7 * brim) + vec3<f32>(0.0, -sign(x) * brim * brim * 0.9, 0.0);
    let flat_n = normalize(in.world_normal);
    let a = model.custom[2].xyz;
    let n = normalize(flat_n - cross(a, flat_n) * h.y - a * h.z);

    let deep = 0.006 + max(cos(x / radius) - cos(model.custom[7].x), 0.0) * radius * 0.8 * (1.0 - brim) + h.x;
    let into = refract(-to_eye, n, 0.752);
    let path = max(deep, 0.003) / max(dot(into, -flat_n), 0.3);
    let bed = place(in.world_pos + into * path);
    let x_bed = x + (bed.phi - here.phi - 6.2831853 * round((bed.phi - here.phi) / 6.2831853)) * radius;
    // Light gathers on the bed under the backs of the ripples.
    let close = clamp(1.4 - pixel * 70.0, 0.0, 1.0);
    let threads = net(vec2<f32>(x_bed * 13.0, (bed.s - t * 1.9) * 6.5), t * 4.0);
    var color = brick(bed, 0.0) * vec3<f32>(1.55, 1.36, 1.12) * light_at(in.world_pos, bed.inward);
    color *= 0.62 + mix(0.45, 1.5 * threads, close) * smoothstep(0.0, 0.03, deep);
    color *= exp(-path * vec3<f32>(3.4, 1.7, 2.6));
    // What is in the water scatters a little of the lamplight back.
    color += light_at(in.world_pos, flat_n) * vec3<f32>(0.040, 0.050, 0.036) * (1.0 - exp(-path * 14.0));

    let edge = 0.02 + 0.98 * pow(1.0 - clamp(dot(n, to_eye), 0.0, 1.0), 5.0);
    var r = reflect(-to_eye, n);
    r = normalize(r + flat_n * max(0.04 - dot(r, flat_n), 0.0));
    color = color * (1.0 - edge) + min(across(in.world_pos, r, 0.032 + min(pixel * 7.0, 0.25)) * edge, vec3<f32>(2.4));

    // Foam: lace in streaks, where the water is thrown together and along its banks.
    let ride = s - t * 2.1;
    let patches = noise2(vec2<f32>(x * 9.0, ride * 0.9)) * 0.55 + noise2(vec2<f32>(x * 26.0, ride * 3.4 + 5.0)) * 0.45 + 0.20 * brim;
    let there = smoothstep(0.64, 0.92, patches);
    let warp = vec2<f32>(noise2(vec2<f32>(x * 34.0, ride * 12.0)), noise2(vec2<f32>(x * 34.0 + 7.0, ride * 12.0))) * 1.6;
    let torn = smoothstep(0.30, 0.62, noise2(vec2<f32>(x * 70.0, ride * 19.0) + 40.0));
    let lace = torn * smoothstep(0.13, 0.0, cells(vec2<f32>(x * 78.0, ride * 22.0) + warp, t * 1.6))
        + smoothstep(0.22, 0.0, cells(vec2<f32>(x * 210.0, ride * 90.0) - warp * 2.0, t * 2.1)) * (0.25 + 0.75 * torn * there);
    let foam = there * mix(0.26, min(lace, 1.0), close);
    color = mix(color, light_at(in.world_pos, n) * vec3<f32>(0.80, 0.78, 0.71), foam * 0.55);
    return vec4<f32>(color, inside);
}
"#;

/// Moves the stream of `stretch` off the floor, and sets the drops going. `bed` is the picture of
/// the brick under it.
pub(super) fn run(
    scene: &mut Scene,
    rail: &Rail,
    stretch: &Stretch,
    stream: &Stream,
    bed: TextureId,
) {
    clear(scene, rail, stretch, &["tube-water"], |_| false);
    let [a, b] = stream.uniforms();
    let text = format!("{COMMON_WGSL}{PLACE_WGSL}{WALL_LAMPS_WGSL}{WATER_WGSL}");
    let water = stretch
        .tell(ShaderMaterial::from_fragment(text))
        .with_uniform(4, CAGED)
        .with_uniform(6, a)
        .with_uniform(7, b)
        .with_texture(0, bed)
        .with_double_sided(true)
        .with_depth_write(false)
        .transparent();
    const PIECES: u32 = 3;
    for i in 0..PIECES {
        let end = |k: u32| stretch.length * k as f32 / PIECES as f32;
        let mesh = stream.surface(stretch, end(i), end(i + 1));
        put(scene, mesh, water.clone(), "ceiling-stream");
    }

    let (mut drops, mut rings) = (Batch::new(), Batch::new());
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0_f32]];
    let (from, to) = (stream.up.1 - 0.5, stream.down.0 + 0.5);
    for k in 0..DROPS {
        let s = from + (to - from) * (k as f32 + hash1(k, 71)) / DROPS as f32;
        let phi = (hash1(k, 72) - 0.5) * 2.0 * STREAM * 0.92;
        let at = stretch.spot(s, phi, stretch.radius - 0.004);
        let own = Vec3::new(hash1(k, 73) - 0.5, 0.2, hash1(k, 74) - 0.5).normalize_or(Vec3::Y);
        drops.quad_n([at; 4], corners, [own; 4], own);
        rings.quad_n([at; 4], corners, [own; 4], own);
    }
    for (batch, shader, name) in [
        (rings, RING_VS_WGSL, "ceiling-rings"),
        (drops, DROP_VS_WGSL, "ceiling-drops"),
    ] {
        let text = format!(
            "{}{COMMON_WGSL}{PLACE_WGSL}{WALL_LAMPS_WGSL}{DROP_WGSL}{shader}",
            super::super::first::BINDINGS_WGSL
        );
        let material = stretch
            .tell(ShaderMaterial::new(text))
            .with_uniform(4, CAGED)
            .with_double_sided(true)
            .with_depth_write(false)
            .transparent();
        for mesh in batch.finish() {
            scene.add(
                Mesh::from_shader(Geometry::custom(mesh), material.clone())
                    .with_name(name)
                    .with_pickable(false)
                    .with_frustum_culled(false)
                    .with_cast_shadow(false),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn the_stream_goes_all_the_way_round_and_is_back_on_the_floor_at_both_ends() {
        let stream = super::super::CEILING_STREAM;
        assert_eq!(stream.phi(0.0), 0.0);
        assert!((stream.phi(100.0) - TAU).abs() < 1e-5);
        let crown = (stream.up.1 + stream.down.0) * 0.5;
        assert!((stream.phi(crown) - PI).abs() < 1e-5);
        assert!(stream.down.0 - stream.up.1 > 6.0, "seen well at speed");
    }
}
