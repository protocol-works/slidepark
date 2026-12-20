//! The end of the ride from Phase Two: the last of the tube has no lamps yet, and whoever fitted
//! it has left theirs hanging there. It has not stopped swinging.

use relic::prelude::*;

use super::super::super::first::BINDINGS_WGSL;
use super::super::stretch::{PLACE_WGSL, Stretch, put};
use super::unlit::{Light, SOURCE_WGSL, put_out};
use super::{DOWN_WGSL, aloft, beyond, inside, put_down};
use crate::interact::kit::Parts;
use crate::links::meshkit::Batch;
use crate::links::rail::Rail;
use crate::links::seam::SLEEVE;
use crate::sea::COMMON_WGSL;
use crate::zone::BuildResult;

/// Where it hangs: metres into the unlit length, how far round from the bottom, to the right, and
/// how much of the radius out.
const HOOK: (f32, f32, f32) = (4.7, 2.30, 0.88);
/// Metres of flex it hangs by, down to the middle of its bulb.
const FLEX: f32 = 0.40;
/// A clear bulb in a handlamp: its colour and how strong it is.
const BULB: [f32; 4] = [1.30, 0.74, 0.34, 0.62];

/// Where the lamp is. Uniform 6 = the hook, `w` = metres of flex down to the bulb.
const SWING_WGSL: &str = r#"
struct Hung { at: vec3<f32>, x: vec3<f32>, y: vec3<f32>, z: vec3<f32> };
fn hung() -> Hung {
    let t = scene.time.x;
    let a = model.custom[2].xyz;
    let side = normalize(cross(a, vec3<f32>(0.0, 1.0, 0.0)));
    // It swings along the slide, as it was knocked, and a little across; and is pushed on by
    // whoever comes by.
    let by = dot(scene.camera_pos.xyz - model.custom[6].xyz, a);
    let pushed = 0.16 * exp(-by * by * 0.35);
    let y = normalize(vec3<f32>(0.0, 1.0, 0.0) - a * ((0.46 + pushed) * sin(t * 4.95)) + side * (0.10 + 0.10 * sin(t * 4.31 + 0.8)));
    let x = normalize(cross(y, a));
    return Hung(model.custom[6].xyz - y * model.custom[6].w, x, y, cross(x, y));
}
"#;

/// Its light, and what its cage keeps from the wall: six wires down the sides, two hoops, and
/// above it the handle.
const SOURCE: &str = r#"
fn source(at: vec3<f32>) -> Source {
    let me = hung();
    let way = me.at - at;
    let d = -way / max(length(way), 1e-4);
    let high = dot(d, me.y);
    let round = atan2(dot(d, me.x), dot(d, me.z)) / 6.2831853 * 6.0;
    let wire = abs(fract(round + 0.5) - 0.5) * 1.0472 * sqrt(max(1.0 - high * high, 0.0));
    var seen = 0.14 + 0.86 * smoothstep(0.020, 0.062, wire);
    seen *= 0.16 + 0.84 * smoothstep(0.018, 0.058, abs(high + 0.10));
    seen *= 0.20 + 0.80 * smoothstep(0.018, 0.058, abs(high + 0.66));
    seen *= smoothstep(0.86, 0.70, high);
    return Source(way, seen);
}
"#;

/// The lamp itself. `uv.x` = what it is made of: rubber, wire or glass.
const LAMP_WGSL: &str = r#"
struct LampOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) spot: vec3<f32>,
};
@vertex
fn vs_main(v: VertIn) -> LampOut {
    let me = hung();
    let n = unpacked(v.normal_oct);
    let p = v.pos;
    // Round the middle of the bulb.
    let at = me.at + me.x * p.x + me.y * p.y + me.z * p.z;
    let flat = shown(at, me.x * n.x + me.y * n.y + me.z * n.z, v.uv);
    return LampOut(flat.clip_pos, flat.world_pos, flat.world_normal, v.uv, p);
}
@fragment
fn fs_main(in: LampOut) -> @location(0) vec4<f32> {
    let part = i32(in.uv.x + 0.5);
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let n = normalize(in.world_normal);
    let colour = model.custom[4].rgb;
    if (part == 2) {
        // Clear glass, all glare, and the coil in the middle of it.
        let facing = max(dot(n, v), 0.0);
        return vec4<f32>(colour * (2.4 + 9.0 * pow(facing, 3.0)), 1.0);
    }
    // What is in the cage is lit from inside it, what is over it hardly at all.
    let to = -in.spot;
    let far = dot(to, to);
    let me = hung();
    let l = normalize(me.x * to.x + me.y * to.y + me.z * to.z);
    let lit = max(dot(n, l), 0.0) * 0.010 / (far + 0.0012);
    var albedo = vec3<f32>(0.018, 0.017, 0.016);
    if (part == 1) { albedo = vec3<f32>(0.34, 0.32, 0.28); }
    let rim = pow(1.0 - max(dot(n, v), 0.0), 3.0);
    let color = albedo * (colour * lit + 0.05) + model.custom[0].rgb * rim * 0.05;
    return vec4<f32>(color, 1.0);
}
"#;

/// The glare round it in the damp. `pos` = the corner of its square.
const GLARE_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let me = hung();
    let see = normalize(scene.camera_pos.xyz - me.at);
    let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), see));
    let y = cross(see, x);
    return shown(me.at + see * 0.06 + (x * v.pos.x + y * v.pos.y) * 0.55, see, v.pos.xy);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    let fall = max(1.0 - r, 0.0);
    let glare = 0.20 * fall * fall * fall + 0.75 * exp(-r * r * 160.0);
    let near = smoothstep(0.25, 0.9, distance(in.world_pos, scene.camera_pos.xyz));
    return vec4<f32>(model.custom[4].rgb * glare * near, 1.0);
}
"#;

/// The lamp about the middle of its bulb, hanging down `-Y`.
fn lamp() -> MeshData {
    let mut all = Parts::new();
    let mut add = |number: f32, build: &dyn Fn(&mut Parts)| {
        let mut part = Parts::new();
        build(&mut part);
        let mut mesh = part.mesh();
        for v in &mut mesh.vertices {
            v.uv = [number, 0.0];
        }
        all.add(&mesh, Mat4::IDENTITY);
    };
    add(0.0, &|p| {
        p.rod(Vec3::Y * 0.20, Vec3::Y * FLEX, 0.0045, 8);
        p.turned(
            &[
                (0.0, 0.215),
                (0.009, 0.213),
                (0.013, 0.200),
                (0.016, 0.185),
                (0.015, 0.130),
                (0.018, 0.095),
                (0.020, 0.075),
                (0.027, 0.066),
                (0.028, 0.044),
                (0.0, 0.043),
            ],
            24,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    });
    add(1.0, &|p| {
        for k in 0..6 {
            let turn = Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_3);
            let line = [
                (0.026, 0.060),
                (0.045, 0.034),
                (0.052, 0.000),
                (0.049, -0.034),
                (0.036, -0.062),
                (0.014, -0.078),
                (0.0, -0.080),
            ]
            .map(|(r, y)| turn * Vec3::new(0.0, y, r));
            p.bent(&line, 0.0016, 6);
        }
        p.ring(Vec3::Y * -0.005, Vec3::Y, 0.052, 0.0016);
        p.ring(Vec3::Y * -0.052, Vec3::Y, 0.042, 0.0016);
        p.ring(Vec3::Y * 0.058, Vec3::Y, 0.027, 0.003);
    });
    add(2.0, &|p| {
        p.turned(
            &[
                (0.012, 0.045),
                (0.014, 0.030),
                (0.024, 0.010),
                (0.0265, -0.006),
                (0.022, -0.024),
                (0.011, -0.034),
                (0.0, -0.036),
            ],
            20,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    });
    all.mesh()
}

/// Its flex along the wall from the building site, tied up here and there, to the hook.
fn flex(stretch: &Stretch) -> MeshData {
    let mut parts = Parts::new();
    let (hook, phi, out) = HOOK;
    let r = stretch.radius * out + 0.012;
    let ties = 7;
    let mut line = Vec::new();
    for k in 0..ties {
        for j in 0..6 {
            let f = j as f32 / 6.0;
            let s = hook * (k as f32 + f) / ties as f32;
            let sag = 0.075 * (1.0 - (2.0 * f - 1.0).powi(2)) * (0.6 + 0.14 * k as f32);
            line.push(stretch.spot(s, phi - sag / r, r));
        }
        let tie = stretch.spot(hook * k as f32 / ties as f32, phi, r + 0.004);
        parts.ring(tie, stretch.along, 0.010, 0.0028);
    }
    let end = stretch.spot(hook, phi, stretch.radius * out);
    line.push(end);
    parts.bent(&line, 0.0045, 8);
    // The hook in the wall.
    parts.bent(
        &[
            stretch.spot(hook, phi + 0.02, stretch.radius),
            stretch.spot(hook, phi + 0.02, stretch.radius * out + 0.035),
            stretch.spot(hook, phi + 0.02, stretch.radius * out - 0.004),
            stretch.spot(hook, phi - 0.015, stretch.radius * out - 0.012),
            stretch.spot(hook, phi - 0.045, stretch.radius * out + 0.012),
        ],
        0.0032,
        8,
    );
    parts.mesh()
}

/// What of its light gets on into the lit tube, and swings there after the rider. `uv.x` = how far
/// on, from 0 to 1.
const SPILL_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    return shown(brought_down(v.pos), unpacked(v.normal_oct), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let light = source(in.world_pos);
    let far = dot(light.way, light.way);
    let facing = max(dot(normalize(in.world_normal), light.way / sqrt(max(far, 1e-4))), 0.0);
    let lit = facing / (far + 0.05) * light.seen * smoothstep(1.0, 0.6, in.uv.x);
    return vec4<f32>(model.custom[0].rgb * model.custom[4].rgb * model.custom[4].w * lit * 1.3, 1.0);
}
"#;

/// The wall from where the hall lines it, which is in the last of the unlit length, to the end of the
/// course: a hair inside that lining.
fn bore(rail: &Rail) -> MeshData {
    const CUTS: (u32, u32) = (10, 40);
    let mut batch = Batch::new();
    let (from, to) = (rail.length() - SLEEVE + 0.03, rail.length() + 0.4);
    let at = |i: u32, j: u32| {
        let f = i as f32 / CUTS.0 as f32;
        let s = from + (to - from) * f;
        let (middle, along, up) = beyond(rail, s);
        let phi = std::f32::consts::TAU * j as f32 / CUTS.1 as f32;
        let out = along.cross(up) * phi.sin() - up * phi.cos();
        (middle + out * (inside(rail, s) - 0.003), [f, 0.0], -out)
    };
    for i in 0..CUTS.0 {
        for j in 0..CUTS.1 {
            let c = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            batch.quad_n(c.map(|c| c.0), c.map(|c| c.1), c.map(|c| c.2), c[0].2);
        }
    }
    batch.finish().pop().unwrap_or_default()
}

/// Takes the lamps out of `stretch` and hangs that one in it.
pub(in crate::links::under::returns) fn hang(
    scene: &mut Scene,
    rail: &Rail,
    stretch: &Stretch,
) -> BuildResult<()> {
    let hook = stretch.spot(HOOK.0, HOOK.1, stretch.radius * HOOK.2);
    let source = format!("{SWING_WGSL}{SOURCE}");
    let light = Light {
        colour: BULB,
        ends: [0.10, 0.30, 0.010, 0.0],
        source: &source,
    };
    let tell = |m: ShaderMaterial| m.with_uniform(6, [hook.x, hook.y, hook.z, FLEX]);
    let coat = put_out(scene, rail, stretch, &light, tell)?;
    put(
        scene,
        flex(stretch),
        tell(light.on(stretch, [0.05, 0.048, 0.045, 1.0], FLEX_WGSL)),
        "lantern-flex",
    );
    let text = |own: &str| {
        format!("{BINDINGS_WGSL}{COMMON_WGSL}{PLACE_WGSL}{SOURCE_WGSL}{SWING_WGSL}{own}")
    };
    let own = |text: String| tell(light.told(stretch, coat, ShaderMaterial::new(text)));
    put_down(scene, lamp(), own(text(LAMP_WGSL)), "lantern");
    let mut square = Parts::new();
    square.card(
        Vec3::ZERO,
        Vec3::X * 2.0,
        Vec3::Y * 2.0,
        [0.0, 0.0, 1.0, 1.0],
    );
    let glare = own(text(GLARE_WGSL)).additive().with_depth_write(false);
    let spill = own(text(&format!("{SOURCE}{DOWN_WGSL}{SPILL_WGSL}")));
    let spill = spill.additive().with_depth_write(false);
    put_down(scene, aloft(bore(rail)), spill, "lantern-spill");
    put_down(scene, square.mesh(), glare, "lantern-glare");
    Ok(())
}

/// Black rubber in that light.
const FLEX_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let n = normalize(in.world_normal);
    return vec4<f32>(coat(in.world_pos, n, v, model.custom[0].rgb * 0.5, 0.42), 1.0);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    /// However far it swings, it stays a good hand from the middle, where the rider's head is, and
    /// off the wall.
    #[test]
    fn the_lantern_swings_past_the_rider_and_clear_of_the_wall() {
        let stretch = Stretch {
            from: 0.0,
            length: 5.9,
            origin: Vec3::ZERO,
            along: Vec3::X,
            up: Vec3::Y,
            radius: 0.85,
        };
        let hook = stretch.spot(HOOK.0, HOOK.1, stretch.radius * HOOK.2);
        let mesh = lamp();
        for t in (0..400).map(|k| k as f32 * 0.03) {
            let (a, side) = (stretch.along, stretch.right());
            let y = Vec3::Y - a * (0.62 * (t * 4.95).sin())
                + side * (0.10 + 0.10 * (t * 4.31 + 0.8).sin());
            let y = y.normalize();
            let x = y.cross(a).normalize();
            let z = x.cross(y);
            let at = hook - y * FLEX;
            for v in &mesh.vertices {
                let p = at + x * v.pos[0] + y * v.pos[1] + z * v.pos[2];
                let off = p.with_x(0.0);
                assert!(off.length() < 0.80, "{p} at {t}");
                assert!(off.distance(Vec3::new(0.0, 0.27, 0.0)) > 0.28, "{p} at {t}");
            }
        }
    }
}
