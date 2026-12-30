//! On the way out of the culvert: windows like a ship's on both sides, and black water behind
//! them, as far as the lamps of the slide shine out. On the outside of the bend somebody very
//! large goes the same way, slowly, and in no hurry to be overtaken.

use std::f32::consts::{FRAC_PI_4, PI, TAU};

use relic::prelude::*;

use super::super::super::style;
use super::trolley::CULVERT;
use super::{Lamp, Make, STILL_WGSL, Standing, lay, spot};
use crate::links::rail::Rail;
use crate::links::tube::sections;
use crate::zone::{BuildCtx, BuildResult};

/// How far round from the bottom the windows are, on either side, and the radius of their glass.
const HIGH: f32 = 1.885;
const GLASS: f32 = 0.235;
/// How long the fish is, how far ahead of the start of the iron its tail is when the rider comes
/// to that, and how much of the rider's way it goes in the same time.
const LONG: f32 = 6.4;
const TAIL: f32 = 2.6;
const PACE: f32 = 0.64;

/// The windows and what is behind them. Uniforms: `z` and `w` of 2 = how far round they are and
/// how large; `z` of 14 = which side of the slide the fish is on; `w` = how long it is.
const PORTS_WGSL: &str = r#"
// What is seen of the fish at `x` metres from its tail fin and `z` over the middle of it: how far
// its side is from the glass, its slope, and whether there is any.
struct Side { off: f32, slope: vec2<f32>, there: f32, u: f32, high: f32 };
fn fish(x: f32, z: f32, t: f32) -> Side {
    let long = model.custom[14].w;
    let u = x / long;
    // The root of the tail, the back and the belly, and a blunt head.
    let body = 0.16 + 0.56 * smoothstep(0.10, 0.52, u) * (1.0 - 0.42 * smoothstep(0.62, 1.0, u));
    let end = sqrt(clamp((1.0 - u) / 0.11, 0.0, 1.0));
    var high = body * end;
    // The tail: a fan that opens backwards, with a notch in it.
    let fan = smoothstep(0.125, 0.0, u);
    high += fan * 0.62;
    let middle = 0.06 + 0.08 * sin(x * 0.9 - t * 0.9) * (1.0 - u);
    let q = (z - middle) / max(high, 0.02);
    let bulge = sqrt(max(1.0 - q * q, 0.0));
    let sway = 0.17 * sin(u * 5.5 - t * 1.15) * (1.0 - 0.75 * u);
    let off = 0.72 + 0.30 * (1.0 - bulge) + sway;
    let notch = smoothstep(0.0, 0.05, u - 0.05 * (1.0 - abs(q)));
    return Side(off, vec2<f32>(-0.17 * 5.5 / long * cos(u * 5.5 - t * 1.15) * (1.0 - 0.75 * u), q * 0.75), step(abs(q), 1.0) * step(0.0, u) * step(u, 1.0) * max(notch, step(0.12, u)), u, q);
}
// The light that gets out to it through the windows, `x` along and `z` up from their row.
fn out_there(x: f32, z: f32, off: f32) -> f32 {
    let pitch = model.custom[5].w * 0.5;
    let ox = (fract(x / pitch) - 0.5) * pitch;
    return 0.46 / (ox * ox * 1.1 + z * z + off * off * 0.55 + 0.06);
}
fn scales(p: vec2<f32>) -> vec4<f32> {
    // Every other column half a scale on; each lies over the ones behind it, towards the tail.
    let r = 0.062;
    let pitch = vec2<f32>(r * 0.86, r * 1.72);
    let first = floor((p.x + r) / pitch.x);
    for (var i = 0; i < 4; i++) {
        let col = first - f32(i);
        let shift = 0.5 * fract(col * 0.5) * 2.0;
        let row = floor(p.y / pitch.y - shift + 0.5);
        let d = (p - vec2<f32>(col * pitch.x, (row + shift) * pitch.y)) / r;
        let out = length(d);
        if (out < 1.0) { return vec4<f32>(d, out, hash21(vec2<f32>(col, row) + 13.0)); }
    }
    return vec4<f32>(0.0, 0.0, 0.5, 0.5);
}
// What is seen from `p` along `d`, in metres on, to the right and up from the middle of the slide.
fn water(p: vec3<f32>, d: vec3<f32>, t: f32) -> vec3<f32> {
    let side = sign(p.y);
    let row = -cos(model.custom[2].z) * model.custom[4].w;
    let wall = model.custom[4].w;
    let deep = mix(vec3<f32>(0.0010, 0.0055, 0.0068), vec3<f32>(0.0040, 0.0270, 0.0290), smoothstep(-0.35, 0.65, d.z));
    var color = deep;
    let out = max(d.y * side, 0.05);
    if (side == model.custom[14].z) {
        let tail = model.custom[3].x + TAIL + (model.custom[14].x - model.custom[3].x) * PACE;
        var off = 0.7;
        var it = fish(p.x - tail, p.z, t);
        for (var i = 0; i < 4; i++) {
            let q = p + d * (off - (abs(p.y) - wall)) / out;
            it = fish(q.x - tail, q.z, t);
            off = mix(off, it.off, 0.8);
        }
        let q = p + d * (off - (abs(p.y) - wall)) / out;
        if (it.there > 0.5) {
            let x = q.x - tail;
            let scale = scales(vec2<f32>(x, (q.z - 0.1) * 1.0));
            let head = smoothstep(0.785, 0.800, it.u + 0.035 * it.high * it.high);
            let fin = smoothstep(0.125, 0.10, it.u);
            let smooth_skin = max(head, fin);
            var n = vec3<f32>(it.slope.x, -side, it.slope.y * 1.1);
            n += vec3<f32>(scale.x * 0.30, 0.0, scale.y * 0.30) * (1.0 - smooth_skin);
            // White, with orange laid over it in large clouds, deep at their edges.
            let cloud = noise2(vec2<f32>(x * 0.85 + 2.2, it.high * 1.1 + 3.0)) * 0.72 + noise2(vec2<f32>(x * 2.6, it.high * 2.6 + 9.0)) * 0.28;
            let orange = smoothstep(0.43, 0.47, cloud + 0.02 * (scale.w - 0.5));
            var skin = mix(vec3<f32>(0.62, 0.55, 0.45), vec3<f32>(0.72, 0.135, 0.012), orange);
            let black = smoothstep(0.66, 0.69, noise2(vec2<f32>(x * 1.6 + 31.0, it.high * 1.9)) + 0.02 * scale.w);
            skin = mix(skin, vec3<f32>(0.020, 0.020, 0.024), black * 0.9);
            skin *= 0.80 + 0.35 * scale.w * (1.0 - smooth_skin);
            skin *= 1.0 - (0.62 * smoothstep(0.62, 1.0, scale.z) + 0.20 * smoothstep(0.2, -0.9, scale.x)) * (1.0 - smooth_skin);
            // Rays in the fin, and the edge of the gill.
            skin *= 1.0 - fin * (0.35 + 0.35 * sin(it.high * 60.0));
            skin *= 1.0 - 0.75 * exp(-pow((it.u + 0.035 * it.high * it.high - 0.792) / 0.0035, 2.0));
            // The eye: gold, and looking in.
            let eye = length(vec2<f32>((it.u - 0.905) * model.custom[14].w, (it.high - 0.16) * 0.62));
            let iris = smoothstep(0.094, 0.088, eye);
            skin = mix(skin, mix(vec3<f32>(0.62, 0.36, 0.055) * (0.7 + 0.6 * noise2(vec2<f32>(atan2(it.high - 0.16, it.u - 0.905) * 9.0, eye * 45.0))), vec3<f32>(0.002), smoothstep(0.054, 0.048, eye)), iris);
            skin *= 1.0 - 0.6 * smoothstep(0.018, 0.0, abs(eye - 0.095));
            n = normalize(mix(n, vec3<f32>(0.0, -side, 0.0), iris * 0.7));
            let light = out_there(q.x, q.z - row, off);
            // It comes from the windows, so it is brightest where the side faces them.
            let toward = normalize(vec3<f32>(0.0, -side * (off + 0.1), row - q.z));
            let h = normalize(toward - d);
            let sheen = pow(max(dot(n, h), 0.0), mix(26.0, 160.0, iris)) * mix(0.30, 1.6, iris);
            let far = length(q - p);
            let lost = exp(-vec3<f32>(0.85, 0.30, 0.34) * (off * 0.8 + far * 0.6));
            color = mix(deep, (skin * (max(dot(n, toward), 0.0) * 0.85 + 0.10) + sheen) * light * model.custom[1].rgb * lost * 1.05 + deep * 0.5, smoothstep(0.0, 0.05, 1.0 - abs(it.high)));
        }
    }
    // Dust, near and far, in the light of the windows.
    for (var i = 0; i < 4; i++) {
        let off = 0.10 + 0.15 * f32(i);
        let q = p + d * off / out;
        let size = 0.085 + 0.03 * f32(i);
        let g = (vec2<f32>(q.x, q.z) + vec2<f32>(0.05 * t, 0.022 * t) * (1.0 + 0.4 * f32(i)) + f32(i) * 3.3) / size;
        let cell = floor(g);
        let own = hash22(cell + f32(i) * 19.0);
        let r = length(fract(g) - 0.25 - 0.5 * own) * size;
        let mote = step(0.70, hash21(cell + 41.0)) * smoothstep(0.0020 + 0.0045 * own.x, 0.0, r) * (0.15 + own.y * own.y);
        color += model.custom[1].rgb * vec3<f32>(0.55, 0.85, 0.80) * mote * out_there(q.x, q.z - row, off) * 0.055;
    }
    return color;
}
fn own(it: Plate, v: vec3<f32>, uv: vec2<f32>, pixel: f32) -> Plate {
    let radius = model.custom[4].w;
    let pitch = model.custom[5].w * 0.5;
    let size = model.custom[2].w;
    let phi = abs(uv.y) * ROUND;
    let side = sign(uv.y);
    let o = vec2<f32>((fract(uv.x / pitch) - 0.5) * pitch, (phi - model.custom[2].z) * radius);
    let r = length(o);
    var out = it;
    // The plate round it is doubled, and sweats rust under it.
    let collar = smoothstep(size + 0.118, size + 0.112, r);
    out.albedo = mix(out.albedo, model.custom[0].rgb * 0.9, collar * 0.7);
    out.metal *= 1.0 - collar;
    out.slope = mix(out.slope, vec2<f32>(0.0), collar);
    out.slope += o / max(r, 0.01) * vec2<f32>(1.0, side) * exp(-pow((r - size - 0.115) / 0.004, 2.0)) * 1.1;
    out.albedo *= 1.0 - 0.55 * exp(-max(r - size - 0.118, 0.0) / 0.02) * step(size + 0.118, r);
    let glass = smoothstep(size + pixel, size - pixel, r);
    if (glass > 0.0) {
        let ax = model.custom[5].xyz;
        let ar = model.custom[6].xyz;
        let au = model.custom[7].xyz;
        // On, right and up, as a tube that does not bend; the glass takes some of the angle away.
        let p = vec3<f32>(uv.x, sin(phi) * side * radius, -cos(phi) * radius);
        var d = -v;
        d = normalize(vec3<f32>(dot(d, ax), dot(d, ar), dot(d, au)) + vec3<f32>(0.0, side * 0.33, 0.0));
        var seen = water(p, d, scene.time.x);
        // Weed and lime have crept in from the rim.
        let turn = atan2(o.y, o.x);
        let creep = 0.030 + 0.050 * noise2(vec2<f32>(turn * 2.0 + floor(uv.x / pitch) * 5.0, 2.0)) + 0.02 * noise2(vec2<f32>(turn * 9.0, 7.0));
        let film = smoothstep(size - creep, size, r + 0.012 * noise2(o * 90.0));
        seen *= 1.0 - 0.80 * film;
        out.albedo = mix(out.albedo, vec3<f32>(0.020, 0.030, 0.010) * film + 0.0015, glass);
        out.slope = mix(out.slope, o * vec2<f32>(0.30, 0.30 * side) + (noise2(o * 130.0) - 0.5) * 0.015, glass);
        out.rough = mix(out.rough, 0.06 + 0.5 * film, glass);
        out.metal = mix(out.metal, 0.0, glass);
        out.glow += seen * glass;
    }
    return out;
}
"#;

/// The rims of the windows, with their dogs.
fn fittings(to: &mut Standing<'_>) {
    let radius = style().radius;
    let rail = to.rail;
    let pitch = (to.to - to.from) * 0.5;
    for k in 0..2 {
        let s = to.from + pitch * (k as f32 + 0.5);
        for side in [-1.0_f32, 1.0] {
            // Bent with the wall, as the plate under it is.
            let on = |turn: f32, r: f32, up: f32| {
                let (x, y) = (r * turn.cos(), r * turn.sin());
                spot(rail, s + x, side * (HIGH + y / radius), radius - up)
            };
            for (r, up, thick) in [(GLASS + 0.012, 0.016, 0.016), (GLASS + 0.052, 0.010, 0.012)] {
                // Round the window, and round the rod as far as it stands off the plate.
                to.brass.sheet(7, 44, |u, v| {
                    let b = PI * (1.3 * u - 0.15);
                    let at = on(TAU * v, r + thick * b.cos(), up + thick * b.sin());
                    (at.0, [u, v])
                });
            }
            for k in 0..8 {
                let a = FRAC_PI_4 * (k as f32 + 0.5);
                let (at, _, out) = on(a, GLASS + 0.088, 0.0);
                super::head(&mut to.iron, 0.0125, at, -out);
            }
            // Cast-brass hinge barrel on the aft rim and two swing-bolt butterfly dogs fore.
            let (hinge_a, _, _) = on(PI - 0.14, GLASS + 0.056, 0.022);
            let (hinge_b, _, _) = on(PI + 0.14, GLASS + 0.056, 0.022);
            to.brass.rod(hinge_a, hinge_b, 0.013, 10);
            for dog in [-0.52_f32, 0.52] {
                let (root, along, out) = on(dog, GLASS + 0.064, 0.012);
                let (tip, _, _) = on(dog, GLASS + 0.018, 0.032);
                let across = out.cross(along).normalize_or(Vec3::Y);
                to.brass.rod(root, tip, 0.009, 8);
                let nut = tip - out * 0.012;
                to.brass.rod(nut - across * 0.028, nut + across * 0.028, 0.007, 8);
                to.brass.rod(tip, tip - out * 0.022, 0.006, 8);
            }
        }
    }
}

/// Lays it in the closed sections of `rail` within `part` of its length. Returns how it goes on
/// for a rider so many metres along the ride.
pub(in crate::links::under) fn look_out(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    part: (f32, f32),
) -> BuildResult<impl Fn(&mut Scene, f32) + use<>> {
    let length = super::Stretch::of(rail, part);
    let (_, step) = sections(rail, &style());
    let count = (length.length / step).round() as u32;
    // A lamp in every second section, so that it is dark between them.
    let lamps = (0..count)
        .filter(|k| k % 2 == 1)
        .map(|k| {
            let s = length.from + step * (k as f32 + 0.5);
            let at = rail.position(s) + rail.frame(s).2 * (style().radius - 0.05);
            Lamp {
                s,
                at,
                bright: 0.80,
            }
        })
        .collect();
    // On the outside of the bend, where the rider looks.
    let turns = rail.turn(length.from + length.length * 0.5);
    let side = if turns > 0.0 { -1.0 } else { 1.0 };
    let own = PORTS_WGSL
        .replace("TAIL", &format!("{TAIL:?}"))
        .replace("PACE", &format!("{PACE:?}"));
    let laid = lay(
        scene,
        ctx,
        rail,
        part,
        Make {
            paint: [0.070, 0.098, 0.084],
            rust: 0.55,
            light: [1.62, 1.10, 0.62, 0.0035],
            ends: [CULVERT, super::YELLOW],
            lamps,
            let_in: true,
            own: &format!("{STILL_WGSL}{own}"),
            told: [HIGH, GLASS, side, LONG],
            fittings: &fittings,
        },
    )?;
    Ok(move |scene: &mut Scene, on: f32| laid.tell(scene, on, |_, lamp| (lamp.at, lamp.bright)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rider comes by all of it, the eye last, before the Cistern's own lining.
    #[test]
    fn the_rider_overtakes_the_fish() {
        let long = 33.0;
        let passes = |part: f32| (TAIL + LONG * part) / (1.0 - PACE);
        assert!(passes(0.0) > 4.0, "there is water first");
        assert!(passes(0.905) + 2.0 < long, "its eye goes by in a window");
        assert!(HIGH + GLASS / style().radius < PI);
    }
}
