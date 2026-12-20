//! What the boatman's bell does to the hall. Every stroke sets a ring running over the ceiling's
//! water, out from the bell and away down the aisles; each lamp it passes dips and comes back
//! brighter, the dead ones too, and the dust on the floor and the piers lets go and sifts up into
//! the light.

use std::f32::consts::FRAC_PI_2;

use relic::core::Vertex;
use relic::prelude::*;

use super::fittings::{Bulb, Burns};
use super::fx::{HEAD_WGSL, quad, reach};
use super::geo::{self, between, hash};
use super::wet::LAMP;
use super::{BELL, EAST, HIGH, NORTH, PITCH, SOUTH, SPRAY, SPRING, WEST};

/// Seconds between two strokes, how many there are, and how much weaker each is than the last.
pub(super) const BEAT: f32 = 0.46;
const STROKES: u8 = 5;
const WEAKER: f32 = 0.2;
/// Metres a second the toll runs.
const SPEED: f32 = 7.0;
/// Seconds until the last of it has gone.
pub(super) const LASTS: f32 = 9.0;
/// The lamps its shader knows, the nearest to the bell.
const LAMPS: usize = 14;
/// The first of their uniforms.
const SLOT: usize = 2;

/// How far a lamp `away` from the bell has dipped, and how far it flares, `since` seconds after
/// the first stroke.
pub(super) fn passes(since: f32, away: f32) -> (f32, f32) {
    let (mut dip, mut flare) = (0.0_f32, 0.0_f32);
    for k in 0..STROKES {
        let (after, loud) = (BEAT * f32::from(k), 1.0 - WEAKER * f32::from(k));
        let late = since - after - away / SPEED;
        if late < 0.0 {
            continue;
        }
        let fall = (late / 0.07).min(1.0) * (1.0 - ((late - 0.16) / 0.16).clamp(0.0, 1.0));
        dip = dip.max(loud * fall);
        let back = ((late - 0.17) / 0.12).clamp(0.0, 1.0);
        flare = flare.max(loud * back * (-1.9 * (late - 0.17).max(0.0)).exp());
    }
    (dip.min(1.0), flare)
}

/// Uniforms: 0 = (seconds since the bell was struck, level of the water, speed, how far down the
/// beam of daylight stands z); 1 = the light in the water; 2 to 15 = the lamps (where, how bright).
const TOLL_WGSL: &str = r#"
const WARM: vec3<f32> = vec3<f32>(1.0, 0.56, 0.27);
const BELL: vec2<f32> = vec2<f32>(BELL_X, BELL_Z);
fn stroke(k: i32) -> vec2<f32> { return vec2<f32>(BEAT * f32(k), 1.0 - WEAKER * f32(k)); }
// The light in the water comes down the shaft, and is gone a few bays on.
fn cold(p: vec3<f32>) -> vec3<f32> {
    let d = p.xz - vec2<f32>(0.0, model.custom[0].w);
    return model.custom[1].rgb * (0.08 + 0.92 / (1.0 + 0.15 * dot(d, d)));
}
// What the lamps throw on loose stuff at `p`.
fn lamplight(p: vec3<f32>) -> f32 {
    var sum = 0.0;
    for (var k = 2; k < 16; k++) {
        let l = model.custom[k];
        let d = l.xyz - p;
        sum += l.w / (0.3 + dot(d, d));
    }
    return sum;
}
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let age = model.custom[0].x;
    let level = model.custom[0].y;
    let corner = vec2<f32>(select(-1.0, 1.0, fract(v.uv.x) > 0.25), select(-1.0, 1.0, fract(v.uv.x * 0.5) > 0.45));
    var out: VertOut;
    out.at = corner;
    if (v.uv.x < 2.0) {
        // The water, just under its face.
        out.world_pos = vec3<f32>(v.pos.x, level - 0.016, v.pos.z);
        out.look = vec4<f32>(0.0, 0.0, 0.0, 0.0);
    } else if (v.uv.x < 4.0) {
        // The wall behind a lamp: as much darker as the lamp has dipped.
        out.world_pos = v.pos;
        let lamp = model.custom[2 + i32(v.uv.y)];
        out.look = vec4<f32>(clamp(1.0 - lamp.w / LAMP_FULL, 0.0, 1.0), distance(v.pos, lamp.xyz), 0.0, 1.0);
        out.at = vec2<f32>(length(v.pos.xz - lamp.xz) * sign(corner.x), v.pos.y - lamp.y);
    } else {
        // Dust off the floor, that falls up.
        let seed = v.uv.y;
        let loud = 1.0 - 0.75 * fract(seed * 5.7);
        let t = max(age - distance(v.pos.xz, BELL) / model.custom[0].z - 0.25 * fract(seed * 3.3), 0.0);
        let big = step(0.72, fract(seed * 11.9));
        let fast = mix(0.5 + 1.1 * fract(seed * 7.1), 0.34 + 0.3 * fract(seed * 7.1), big);
        let y = fast * (t - 0.35 * (1.0 - exp(-t / 0.35)));
        let sway = vec2<f32>(sin(t * 1.7 + seed * 63.0), cos(t * 1.3 + seed * 51.0)) * (0.05 + 0.09 * big) * t;
        let c = v.pos + vec3<f32>(sway.x, y, sway.y);
        // Never so small in the picture that it is lost between two pixels.
        let fine = max(0.0022 + 0.0026 * fract(seed * 17.0), 0.0008 * distance(c, scene.camera_pos.xyz));
        let r = mix(fine, 0.12 + 0.13 * t, big);
        out.world_pos = drop(c, vec3<f32>(0.0, 1e-4, 0.0), r, corner);
        let there = smoothstep(0.0, 0.12, t) * smoothstep(5.0, 2.0, t) * smoothstep(level, level - 0.4, c.y);
        let beam = exp(-pow(length(c.xz - vec2<f32>(0.0, model.custom[0].w)) / 0.95, 4.0));
        let light = WARM * lamplight(c) * mix(0.75, 0.2, big) + model.custom[1].rgb * (0.04 + 0.8 * beam) * mix(1.0, 0.2, big);
        out.look = vec4<f32>(light * there * loud, 2.0 + big);
    }
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let see = scene.camera_pos.xyz - p;
    let far = length(see);
    let haze = clamp((far - scene.fog_params.x) / max(scene.fog_params.y, 0.1), 0.0, 1.0);
    if (in.look.w > 2.5) {
        let d = dot(in.at, in.at);
        let a = 0.2 * exp(-3.0 * d) * step(d, 1.0) * (1.0 - haze);
        return vec4<f32>(in.look.rgb * 1.6, clamp(a * smoothstep(0.0, 0.05, in.look.g), 0.0, 1.0));
    }
    if (in.look.w > 1.5) {
        let a = exp(-3.0 * dot(in.at, in.at)) * step(dot(in.at, in.at), 1.0) * (1.0 - haze);
        return vec4<f32>(in.look.rgb * 3.4, a * smoothstep(0.0, 0.03, in.look.g));
    }
    if (in.look.w > 0.5) {
        let d = vec2<f32>(in.at.x / 0.75, (in.at.y + 0.1) / 1.0);
        return vec4<f32>(0.0, 0.0, 0.0, 0.8 * in.look.x * exp(-1.1 * dot(d, d)) * smoothstep(1.25, 0.7, abs(in.at.y)));
    }
    let way = p.xz - BELL;
    let r = length(way);
    let out_way = way / max(r, 1e-3);
    // Each ring is a steep wave with two or three weaker ones behind it.
    let bent = r + 0.012 * sin(atan2(way.y, way.x) * 5.0 + r * 0.8) + 0.008 * sin(p.x * 5.0 + p.z * 3.7);
    var slope = 0.0;
    var crest = 0.0;
    for (var k = 0; k < STROKES; k++) {
        let s = stroke(k);
        let x = bent - (model.custom[0].x - s.x) * model.custom[0].z;
        // It trails behind its front.
        let body = exp(-select(-x / 0.24, x * x / 0.005, x > 0.0)) * s.y * step(0.0, model.custom[0].x - s.x);
        // Steep in front and long behind, as waves are that run fast.
        slope += body * (sin(x * 21.0) + 0.35 * sin(x * 42.0 + 0.8));
        crest += body * pow(0.5 + 0.5 * cos(x * 21.0), 5.0);
    }
    let weak = 1.0 / (1.0 + 0.035 * r);
    slope *= 0.5 * weak;
    crest *= weak;
    let n = normalize(vec3<f32>(-slope * out_way.x, -1.0, -slope * out_way.y));
    let eye = see / far;
    let back = reflect(-eye, n);
    var shine = cold(p) * 0.2 * smoothstep(-0.9, 0.1, back.y);
    for (var k = 2; k < 16; k++) {
        let l = model.custom[k];
        let d = l.xyz - p;
        let away = length(d);
        let at = max(dot(back, d / away), 0.0);
        shine += WARM * l.w * (0.9 * pow(at, 90.0) + 0.16 * pow(at, 10.0)) / (1.0 + 0.05 * away * away);
    }
    // Light does not lie on a crest like paint: it runs along it in glints.
    let round = atan2(way.y, way.x) * (3.0 + r * 4.0);
    let glints = 0.35 + 1.3 * noise1(round + r * 2.0) * noise1(round * 2.7 - r * 5.0 + 40.0) + 0.3 * noise1(round * 9.0);
    let lit = WARM * lamplight(p) * 0.8 + cold(p) * 0.3;
    let seen = (shine * min(abs(slope) * 5.0, 1.0) * 1.5 + lit * crest * 0.5) * glints;
    let body = clamp(1.1 * max(seen.r, max(seen.g, seen.b)) + 0.75 * min(abs(slope) * 2.0, 0.8), 0.0, 0.94);
    return vec4<f32>(mix(seen / max(body, 1e-3), scene.fog_color.rgb, haze), body * (1.0 - haze * haze));
}
"#;

/// The toll as the scene shows it: one mesh, hidden while the bell is still.
#[derive(Clone)]
pub(super) struct Toll {
    node: NodeId,
    /// Which lamps its uniforms are, by their place among the hall's.
    lamps: [usize; LAMPS],
}

/// Adds it. It is no part of the baked hall.
pub(super) fn build(scene: &mut Scene, bulbs: &[Bulb]) -> Toll {
    let mut order: Vec<usize> = (0..bulbs.len()).collect();
    order.sort_by(|a, b| {
        let far = |k: &usize| bulbs[*k].at.distance(BELL);
        far(a).total_cmp(&far(b))
    });
    let lamps: [usize; LAMPS] = std::array::from_fn(|k| order[k % order.len().max(1)]);

    let mut mesh = geo::empty();
    let mut sheet = |corners: [Vec3; 4], kind: f32, what: f32| {
        let base = mesh.vertices.len() as u16;
        for (k, p) in corners.into_iter().enumerate() {
            let code = [0.0, 0.5, 1.0, 1.5][k];
            mesh.vertices.push(Vertex::new(
                p.to_array(),
                [0.0, 1.0, 0.0],
                [kind + code, what],
            ));
        }
        mesh.indices
            .extend([0, 1, 2, 1, 3, 2].map(|i: u16| base + i));
    };
    let (x0, x1, z0, z1) = (WEST - 0.25, EAST + 13.5, NORTH - 24.0, SOUTH + 0.25);
    let at = |x: f32, z: f32| Vec3::new(x, HIGH, z);
    sheet([at(x0, z0), at(x1, z0), at(x0, z1), at(x1, z1)], 0.0, 0.0);
    for (k, lamp) in lamps.iter().enumerate() {
        let Some(bulb) = bulbs.get(*lamp).filter(|b| b.burns == Burns::Always) else {
            continue;
        };
        let side = Vec3::Y.cross(bulb.out) * 0.449;
        let mid = bulb.at + bulb.out * 0.011;
        let up = Vec3::Y * 1.2;
        sheet(
            [
                mid - side - up,
                mid + side - up,
                mid - side + up,
                mid + side + up,
            ],
            2.0,
            k as f32,
        );
    }
    for k in 0..820_u32 {
        let own = |n: u32| k * 6 + 8100 + n;
        let seed = hash(k + 17_900);
        if k % 5 < 2 {
            // Off the piers: from the ledges of their capitals, and down their faces.
            let pier = |n: u32, from: f32, many: f32| {
                from + (hash(own(n)) * many).floor().min(many - 1.0) * PITCH
            };
            let middle = Vec3::new(pier(0, WEST + PITCH, 2.0), 0.0, pier(1, NORTH + PITCH, 4.0));
            let out = Quat::from_rotation_y((hash(own(2)) * 4.0).floor() * FRAC_PI_2) * Vec3::X;
            let along = Vec3::Y.cross(out) * between(own(3), -0.55, 0.55);
            let ledge = hash(own(4)) < 0.7;
            let (off, y) = if ledge {
                (0.6, SPRING + 0.02)
            } else {
                (0.48, between(own(5), 1.0, 3.2))
            };
            dust(&mut mesh, middle + out * off + along + Vec3::Y * y, seed);
            continue;
        }
        // Most of the rest lies round the feet of the piers, where nobody walks.
        let at = Vec3::new(
            between(own(0), WEST + 0.1, EAST - 0.1),
            0.012,
            between(own(1), NORTH + 0.2, SOUTH - 0.2),
        );
        let near = |v: f32| ((v / PITCH).rem_euclid(1.0) - 0.5) * PITCH;
        let (dx, dz) = (near(at.x), near(at.z));
        if dx.abs() < 0.55 && dz.abs() < 0.55 {
            continue;
        }
        let pull = if hash(own(2)) < 0.6 { 0.45 } else { 0.0 };
        let at = at - Vec3::new(dx, 0.0, dz) * pull * ((dx.hypot(dz) - 0.8) / 2.4).clamp(0.0, 1.0);
        dust(&mut mesh, at, seed);
    }
    reach(&mut mesh, Vec3::new(40.0, 6.0, 40.0));
    let [r, g, b] = SPRAY;
    let full = format!("{LAMP:.3}");
    let source = TOLL_WGSL
        .replace("BELL_X", &format!("{:.4}", BELL.x))
        .replace("BELL_Z", &format!("{:.4}", BELL.z))
        .replace("LAMP_FULL", &full)
        .replace("BEAT", &format!("{BEAT:.3}"))
        .replace("WEAKER", &format!("{WEAKER:.3}"))
        .replace("STROKES", &STROKES.to_string());
    let shader = ShaderMaterial::new(format!("{HEAD_WGSL}{source}"))
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(1, [r, g, b, 1.0]);
    let node = scene.add(
        Mesh::from_shader(Geometry::custom(mesh), shader)
            .with_name("toll")
            .with_cast_shadow(false)
            .with_pickable(false),
    );
    scene.set_visible(node, false);
    Toll { node, lamps }
}

/// One grain's quad: the same corners as everywhere, further along `u`.
fn dust(mesh: &mut MeshData, at: Vec3, seed: f32) {
    let first = mesh.vertices.len();
    quad(mesh, [at; 2], seed);
    for (vertex, code) in mesh.vertices[first..].iter_mut().zip([0.0, 0.5, 1.0, 1.5]) {
        vertex.uv[0] = 4.0 + code;
    }
}

impl Toll {
    /// Shows it `since` seconds after the first stroke, with the water at `level`.
    pub(super) fn show(&self, scene: &mut Scene, since: f32, level: f32, lamps: &[[f32; 4]]) {
        let on = since < LASTS;
        if scene.graph().world_visible(self.node) != on {
            scene.set_visible(self.node, on);
        }
        if !on {
            return;
        }
        if let Some(shader) = scene.shader_mut(self.node) {
            shader.uniforms[0] = [since, level, SPEED, super::hall::OCULUS.y];
            for (slot, lamp) in self.lamps.iter().enumerate() {
                if let Some(lamp) = lamps.get(*lamp) {
                    shader.uniforms[SLOT + slot] = *lamp;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every lamp dips when the ring gets to it and not before, comes back brighter, and is as it
    /// was when the toll is over.
    #[test]
    fn the_lamps_dip_as_the_ring_passes() {
        for away in [1.0, 6.0, 14.0, 30.0] {
            let there = away / SPEED;
            assert_eq!(passes(there - 0.02, away), (0.0, 0.0));
            assert!(passes(there + 0.12, away).0 > 0.95);
            assert!(passes(there + 0.4, away).1 > 0.5);
            let (dip, flare) = passes(LASTS, away);
            assert!(dip == 0.0 && flare < 0.02, "{away} m away still {flare}");
        }
    }
}
