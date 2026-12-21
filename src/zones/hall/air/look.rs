//! How the surface in the air is drawn, from above and from below, and the light that comes
//! through it.

use std::fmt::Write as _;

use relic::core::color::{hex_rgb, srgb_to_linear};

use super::{RINGS, TUBES, WIDE};
use crate::zones::hall::ceiling::{self, HALF_BATTEN};
use crate::zones::hall::{fittings, lost, paint, panes, sun};
use relic::prelude::Vec3;

/// The tubes, and with them the three warm lamps that always burn: over the lost property, over
/// the board and over the staff door.
pub(super) const LAMPS: usize = TUBES + 3;
pub(super) const WARM: f32 = 0.42;

/// What every shader here shares, with the places of the lamps and the colours of the room written
/// into it: the room of today, or with `then` that of 1988, where every lamp burns evenly.
pub(super) fn with_lamps(body: &str, then: bool) -> String {
    let tubes: Vec<Vec3> = if then {
        let all = ceiling::battens().into_iter();
        all.map(|(at, _)| Vec3::new(at.x, 3.2, at.y)).collect()
    } else {
        ceiling::burning().collect()
    };
    let warm = [
        lost::LAMP - Vec3::Z * 0.2,
        fittings::BOARD_LAMP - Vec3::Z * 0.2,
        fittings::DOOR_LAMP + Vec3::X * 0.3,
    ];
    let (count, lamps) = (tubes.len(), tubes.len() + warm.len());
    let mut places = String::new();
    for at in tubes.into_iter().chain(warm) {
        let _ = write!(places, "vec3<f32>({:?}, {:?}, {:?}), ", at.x, at.y, at.z);
    }
    let (slides, skins, level) = if then {
        (paint::FRESH, AUGUST, EVEN)
    } else {
        (paint::FADED, TODAY, EACH)
    };
    let glass = if then {
        let [r, g, b, _] = sun::hour(0, false, true).glass();
        format!("fn panes_light() -> vec3<f32> {{ return vec3<f32>({r:?}, {g:?}, {b:?}); }}\n")
    } else {
        "fn panes_light() -> vec3<f32> { return model.custom[RINGS + 2].rgb; }\n".to_owned()
    };
    let (from, to) = panes::span(0);
    let (wide, many, pitch) = (to - from, panes::COUNT - 1, panes::PITCH);
    let (sill, head) = (panes::SILL + 0.06, panes::HEAD);
    let mut tints = String::new();
    for hex in slides {
        let [r, g, b] = srgb_to_linear(hex_rgb(hex));
        let _ = write!(tints, "vec3<f32>({r:?}, {g:?}, {b:?}), ");
    }
    let mouths = slides.len();
    format!(
        "const HALF_TUBE: f32 = {HALF_BATTEN:?};\n\
         const PLACES = array<vec3<f32>, {lamps}>({places});\n\
         const TINTS = array<vec3<f32>, {mouths}>({tints});\n\
         const RINGS = {RINGS};\nconst WIDE: f32 = {WIDE:?};\n\
         const LAMPS = {lamps};\nconst TUBES = {count};\n\
         const PANES = vec4<f32>({from:?}, {pitch:?}, {wide:?}, {many}.0);\n\
         const EDGES = vec2<f32>({sill:?}, {head:?});\n{skins}{level}{glass}{WAVE}{body}"
    )
}

/// What the walls, the paint on them and the ceiling throw back.
const TODAY: &str = "const WALL = vec3<f32>(0.34, 0.35, 0.32);
const DADO = vec3<f32>(0.2, 0.33, 0.36);
const CEILING = vec3<f32>(0.5, 0.6, 0.64);
";
const AUGUST: &str = "const WALL = vec3<f32>(0.6, 0.62, 0.55);
const DADO = vec3<f32>(0.07, 0.32, 0.38);
const CEILING = vec3<f32>(0.62, 0.64, 0.62);
";

/// How bright lamp `k` is.
const EACH: &str = "fn lamp_level(k: i32) -> f32 {
    return model.custom[RINGS + k / 4][k % 4];
}
";
const EVEN: &str = "fn lamp_level(k: i32) -> f32 {
    return select(0.42, 0.6, k < TUBES);
}
";

/// The rings at a point of the surface.
///
/// Uniforms `0` to `9` = (middle along X and Z, radius, height); `10` to `12` = the levels of the
/// lamps and the light in the windows; `13` = (height of the surface, how far it is over the player's head, whether it is there
/// at all, whether it has been higher); `14` = (where somebody wades along X and Z, the way they go); `15` = (the height of
/// their wake, the way to the sun).
const WAVE: &str = r#"
// Height, how it rises along X and Z, and how it is bent.
fn wave(p: vec2<f32>) -> vec4<f32> {
    var sum = vec4<f32>(0.0);
    for (var k = 0; k < RINGS; k++) {
        let ring = model.custom[k];
        if (ring.w <= 1e-4) { continue; }
        let d = p - ring.xy;
        let r = max(length(d), 1e-3);
        let w = ring.z * WIDE;
        let u = (r - ring.z * (0.97 + 0.06 * noise(d / r * 1.3 + ring.xy))) / w;
        if (u > 2.6 || u < -5.0) { continue; }
        let v = (u + 1.7) / 1.3;
        let a = ring.w * exp(-u * u);
        let b = ring.w * 0.55 * exp(-v * v);
        let rise = (-2.0 * u * a + 1.54 * v * b) / w;
        let bend = ((4.0 * u * u - 2.0) * a - (2.37 * v * v - 1.18) * b) / (w * w);
        sum += vec4<f32>(a - b, d / r * rise, bend);
    }
    let high = model.custom[15].x;
    if (high > 1e-4) {
        let walker = model.custom[14];
        let d = p - walker.xy;
        let s = -dot(d, walker.zw);
        let side = vec2<f32>(-walker.w, walker.z);
        let t = dot(d, side);
        if (s > -0.3 && s < 2.6 && abs(t) < 1.6) {
            let back = max(s, 0.0);
            let along = high * smoothstep(-0.16, 0.06, s) * exp(-back / 0.95);
            let w = 0.15 + 0.13 * back;
            let q = (abs(t) - 0.13 - 0.42 * back) / w;
            let a = along * exp(-q * q);
            sum += vec4<f32>(a, side * sign(t) * (-2.0 * q * a / w), (4.0 * q * q - 2.0) * a / (w * w));
        }
    }
    return sum;
}

// How the rings bend what falls through them, as lamps as long as these show it: soft.
fn gathers(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    for (var k = 0; k < RINGS; k++) {
        let ring = model.custom[k];
        if (ring.w <= 1e-4) { continue; }
        let sharp = ring.z * WIDE;
        let w = sharp + 0.17;
        let u = (length(p - ring.xy) - ring.z) / w;
        if (u > 2.6 || u < -4.0) { continue; }
        let v = (u + 1.5) / 1.3;
        // No ring is as strong all the way round.
        sum += ring.w * (0.3 + 1.2 * noise(p * 2.7 + ring.xy)) * sharp / (w * w * w) * ((4.0 * u * u - 2.0) * exp(-u * u) - 0.6 * (2.37 * v * v - 1.18) * exp(-v * v));
    }
    let high = model.custom[15].x;
    if (high > 1e-4) {
        let walker = model.custom[14];
        let d = p - walker.xy;
        let s = -dot(d, walker.zw);
        let t = abs(dot(d, vec2<f32>(-walker.w, walker.z)));
        let back = max(s, 0.0);
        let w = 0.2 + 0.13 * back;
        let q = (t - 0.13 - 0.42 * back) / w;
        sum += high * smoothstep(-0.2, 0.1, s) * exp(-back / 0.95) * (4.0 * q * q - 2.0) * exp(-q * q) / (w * w);
    }
    return sum;
}

// What is behind, `by` times as bright, and `more` light on top of it; `behind` is about how bright
// it is. A surface can only cover what it lies on or add to it, so a gain is added as more of the same.
fn over(by: f32, more: vec3<f32>, behind: vec3<f32>) -> vec4<f32> {
    let cover = clamp(1.0 - by, 0.02, 0.9);
    let add = more + behind * max(by - 1.0 + cover, 0.0);
    return vec4<f32>(add / cover, cover);
}

fn slab(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    return textureSampleGrad(tex0, tex_sampler, p / 4.0, dx / 4.0, dy / 4.0).rgb * vec3<f32>(0.58, 0.56, 0.49);
}

// How far along `r` from `p` the nearest of the four walls is.
fn to_wall(p: vec3<f32>, r: vec3<f32>) -> f32 {
    var wall = 1e4;
    if (r.z < -1e-3) { wall = min(wall, (-8.9 - p.z) / r.z); }
    if (r.z > 1e-3) { wall = min(wall, (8.0 - p.z) / r.z); }
    if (abs(r.x) > 1e-3) { wall = min(wall, (sign(r.x) * 14.0 - p.x) / r.x); }
    return wall;
}

fn inside(q: vec3<f32>) -> vec3<f32> {
    return clamp(q, vec3<f32>(-13.4, 0.5, -7.6), vec3<f32>(13.4, 2.7, 7.4));
}

// How much of the point `q` of the west wall is window.
fn a_pane(q: vec3<f32>, soft: f32) -> f32 {
    let b = 0.02 + soft * 0.6;
    let k = clamp(round((q.z - PANES.x - PANES.z * 0.5) / PANES.y), 0.0, PANES.w);
    let off = abs(q.z - PANES.x - PANES.z * 0.5 - k * PANES.y);
    let bar = abs(fract((off + PANES.z * 0.125) / (PANES.z * 0.25)) - 0.5) * 2.0;
    let steel = 1.0 - 0.55 * smoothstep(0.82 - soft, 0.97, bar) / (1.0 + 8.0 * soft);
    return smoothstep(PANES.z * 0.5 + b, PANES.z * 0.5 - b, off)
        * smoothstep(EDGES.x - b, EDGES.x + b, q.y) * smoothstep(EDGES.y + b, EDGES.y - b, q.y) * steel;
}

// A wall at `q`, its paint up to the hip, and on the far one the lit mouths.
fn a_wall(q: vec3<f32>, soft: f32) -> vec3<f32> {
    // In a floor that is only wet the edges run: a round one with a hard rim is a thing lying there.
    let blur = max(soft - 0.04, 0.0) * 2.5;
    let light = relic_probe_ambient(inside(q));
    var colour = light * mix(WALL, DADO, smoothstep(0.84, 0.76, q.y));
    // The marks of the boards it was cast in, and what has run down it.
    let along = select(q.x, q.z, abs(q.x) > 13.5);
    let runs = noise(vec2<f32>(along * 3.1, q.y * 0.35));
    colour *= (0.72 + 0.3 * noise(vec2<f32>(along * 0.8, q.y * 6.5)) + 0.22 * runs) * mix(0.8, 1.0, smoothstep(0.0, 0.5, q.y));
    if (q.z < -8.5) {
        let at = vec2<f32>(q.x - round(q.x / 3.0) * 3.0, q.y - 1.25);
        let hole = length(at);
        let on = step(abs(q.x), 13.4);
        let k = clamp(i32(round(q.x / 3.0)) + 4, 0, 8);
        // The collar in the slide's own colour, lit from above, then its rolled lip, and the bore
        // that goes away into its own light: brightest on its floor, with a dark joint in it.
        let over = at.y / max(hole, 1e-3);
        let collar = TINTS[k] * light * (0.62 + 0.3 * over + 0.5 * smoothstep(0.05 + blur, 0.0, abs(hole - 0.87)) / (1.0 + 9.0 * blur));
        let deep = smoothstep(0.84, 0.2, hole);
        let lit = light * vec3<f32>(0.6, 0.42, 0.16) + vec3<f32>(0.05, 0.035, 0.015);
        let bore = lit * (0.34 + 0.75 * deep * deep - 0.34 * over * (1.0 - deep))
            * (1.0 - 0.55 * smoothstep(0.035 + blur, 0.0, abs(hole - 0.6)) / (1.0 + 12.0 * blur));
        let front = mix(collar, bore, smoothstep(0.85 + blur, 0.82 - blur, hole));
        // It stands proud of the wall, and throws a shadow under itself.
        colour *= 1.0 - 0.5 * smoothstep(1.3, 0.98, length(at + vec2<f32>(0.0, 0.1))) * on;
        colour = mix(colour, front, smoothstep(1.02 + blur, 0.98 - blur, hole) * on);
    }
    if (q.x < -13.5) { colour = mix(colour, panes_light() * 0.75, a_pane(q, soft)); }
    return colour;
}

// How far a point along X is from the middle of its slide, and which that is.
fn beside(x: f32) -> vec2<f32> {
    let k = clamp(round(x / 3.0), -4.0, 4.0);
    return vec2<f32>(x - k * 3.0, k);
}

// The slides as `r` meets them from `p`, low over the floor: their steps, and the sides of the
// troughs, which rise from there to the mouths and hide the lower half of them from anyone who looks
// along the wall. How much of one is in the way comes last; `soft` metres out of focus.
fn a_slide(p: vec3<f32>, r: vec3<f32>, soft: f32) -> vec4<f32> {
    if (r.z > -0.02) { return vec4<f32>(0.0); }
    var q = p;
    var front = 0.0;
    var colour = vec3<f32>(0.0);
    if (p.z > -3.0) {
        q = p + r * ((-3.0 - p.z) / r.z);
        if (q.y > 1.3 || abs(q.x) > 13.5) { return vec4<f32>(0.0); }
        let at = beside(q.x);
        let light = relic_probe_ambient(vec3<f32>(q.x, 0.6, -2.8));
        front = smoothstep(0.76 + soft, 0.68 - soft, abs(at.x)) * smoothstep(0.7 + soft, 0.62 - soft, q.y);
        colour = TINTS[i32(at.y) + 4] * light * mix(0.42, 0.8, smoothstep(0.0, 0.3, q.y));
    }
    // On from there to the next side, of this one from within or of its neighbour from without.
    let at = beside(q.x);
    let way = select(-1.0, 1.0, r.x > 0.0);
    let within = abs(at.x) < 0.72;
    let to = select(select(3.0 - 0.72, -0.72, at.x * way < 0.0), 0.72, within) - at.x * way;
    let hit = q + r * (to / max(abs(r.x), 1e-3));
    let k = clamp(round(hit.x / 3.0), -4.0, 4.0);
    let rim = mix(1.24, 0.66, smoothstep(-7.85, -5.0, hit.z));
    let blur = 0.05 + soft;
    let side = smoothstep(rim + blur, rim - blur, hit.y) * smoothstep(-8.2 - blur, -7.9, hit.z)
        * step(hit.z, -3.0) * step(abs(hit.x), 13.5);
    if (side > 0.0) {
        let light = relic_probe_ambient(vec3<f32>(hit.x - way * 0.4, max(hit.y, 0.5), max(hit.z, -7.6)));
        let skin = TINTS[i32(k) + 4] * light * mix(0.3, 0.75, smoothstep(0.0, 0.6, hit.y));
        colour = mix(skin, colour, front);
    }
    return vec4<f32>(colour, max(front, side));
}

// What is seen in a level thing at `p`: the tubes and the pale ceiling about them, the slides, and the
// walls; `soft` metres out of focus.
fn mirrored(p: vec3<f32>, r: vec3<f32>, soft: f32) -> vec3<f32> {
    let slide = a_slide(p, r, soft);
    if (slide.w > 0.99) { return slide.rgb; }
    let up = (3.22 - p.y) / max(r.y, 1e-3);
    let wall = to_wall(p, r);
    let q = p + r * min(up, wall);
    if (wall < up) { return mix(a_wall(q, soft), slide.rgb, slide.w); }
    var colour = relic_probe_ambient(inside(q)) * CEILING;
    for (var k = 0; k < TUBES; k++) {
        let on = lamp_level(k);
        if (on < 0.02) { continue; }
        let d = abs(q.xz - PLACES[k].xz);
        colour += vec3<f32>(0.86, 1.0, 0.93) * on * 2.4 * smoothstep(0.11 + soft, 0.0, d.x) * smoothstep(HALF_TUBE + 0.2 + soft, HALF_TUBE - 0.2 - soft, d.y) * 0.3 / (0.3 + soft);
    }
    return colour;
}

// The lamps alone in a wet thing at `p`, `soft` metres out of focus, and drawn out towards the eye as
// on any wet floor.
fn glints(p: vec3<f32>, r: vec3<f32>, soft: f32) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var k = 0; k < LAMPS; k++) {
        let on = lamp_level(k);
        if (on < 0.02) { continue; }
        var to = PLACES[k] - p;
        var tint = vec3<f32>(1.0, 0.74, 0.42);
        if (k < TUBES) {
            tint = vec3<f32>(0.86, 1.0, 0.93);
            to.z = clamp(r.z * to.y / max(r.y, 0.05), to.z - HALF_TUBE, to.z + HALF_TUBE);
        }
        let off = to - r * dot(to, r);
        let flat = length(off.xz);
        let d = flat * flat + 0.12 * off.y * off.y;
        sum += tint * on * exp(-d / (soft * soft));
    }
    return sum;
}
"#;

/// The surface: next to nothing while it is still, and a thin glint where it is not. From below it
/// is a mirror but for a round window overhead, as the surface of any water is.
pub(super) const SURFACE: &str = r#"
// And from below: the floor, the slides and the walls, upside down.
fn beneath(p: vec3<f32>, r: vec3<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    let down = 1.0 / max(-r.y, 1e-3);
    let wall = to_wall(p, r);
    let slide = p + r * ((p.y - 0.62) * down);
    let x = slide.x - round(slide.x / 3.0) * 3.0;
    let on = smoothstep(0.72, 0.64, abs(x)) * smoothstep(-3.0, -3.3, slide.z) * step(-8.8, slide.z) * step(abs(slide.x), 13.4);
    var colour = vec3<f32>(0.0);
    if (wall < p.y * down) {
        colour = a_wall(p + r * wall, 0.04);
    } else {
        let q = p + r * (p.y * down);
        colour = slab(q.xz, dx, dy) * relic_probe_light(vec3<f32>(q.x, 0.1, q.z), vec3<f32>(0.0, 1.0, 0.0));
    }
    let k = clamp(i32(round(slide.x / 3.0)) + 4, 0, 8);
    let lit = relic_probe_light(vec3<f32>(slide.x, 1.0, slide.z), vec3<f32>(0.0, 1.0, 0.0));
    return mix(colour, TINTS[k] * lit * (0.55 + 0.45 * smoothstep(0.62, 0.5, abs(x))), on);
}

// How far it is to what stands in it: the columns, and the rails beside the steps.
fn standing(p: vec2<f32>, level: f32) -> f32 {
    let x = abs(abs(p.x) - 7.5) - 3.0;
    let z = abs(p.y - 1.2) - 2.4;
    let d = abs(vec2<f32>(x, z)) - vec2<f32>(0.214);
    var far = length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0);
    if (level < 0.9) {
        let side = abs(abs(p.x - round(p.x / 3.0) * 3.0) - 0.82);
        let post = min(abs(p.y + 2.68), abs(p.y + 3.83));
        far = min(far, length(vec2<f32>(side, post)) - 0.02);
    }
    return far;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[13];
    if (how.z < 0.5) { discard; }
    let t = scene.time.x;
    let p = in.world_pos.xz;
    let away = distance(scene.camera_pos.xyz, in.world_pos);
    let ray = (in.world_pos - scene.camera_pos.xyz) / away;
    let ring = wave(p);
    // It never lies quite still.
    let slow = vec2<f32>(noise(p * 1.1 + vec2<f32>(t * 0.21, -t * 0.16)), noise(p * 1.2 + vec2<f32>(7.0 - t * 0.18, t * 0.2))) - 0.5;
    let fine = vec2<f32>(noise(p * 4.1 + vec2<f32>(-t * 0.4, t * 0.33)), noise(p * 3.8 + vec2<f32>(t * 0.36, 3.0 + t * 0.4))) - 0.5;
    let calm = slow * 0.05 + fine * 0.022;
    let rim = smoothstep(0.03, 0.004, standing(p, how.x)) * smoothstep(-0.02, 0.003, standing(p, how.x));

    // Seen from below. The slopes are steeper for an eye that looks along it. Where the floor is
    // read back is worked out for every pixel, from above too: how wide a pixel's share of it is
    // comes from its neighbours, and a browser will not compare them inside the branch below.
    let tilt = ring.yz * 1.4 + (slow * 0.16 + fine * 0.05) * mix(0.45, 1.0, smoothstep(1.0, 5.0, away));
    let under_n = normalize(vec3<f32>(tilt.x, -1.0, tilt.y));
    var under_r = reflect(ray, under_n);
    under_r.y = min(under_r.y, -0.03);
    let floor_at = (in.world_pos + under_r * (in.world_pos.y / -under_r.y)).xz;
    let floor_dx = dpdx(floor_at);
    let floor_dy = dpdy(floor_at);
    if (ray.y > 0.0) {
        let n = under_n;
        let c = clamp(dot(n, -ray), 0.0, 1.0);
        let mirror = smoothstep(0.7, 1.12, 1.77 * (1.0 - c * c));
        let r = under_r;
        let seen = beneath(in.world_pos, r, floor_dx, floor_dy);
        let share = (0.03 + 0.89 * mirror) * smoothstep(0.1, 0.5, away) * how.y;
        // Round the window the light of the room over it is drawn together.
        let edge = smoothstep(0.45, 0.8, 1.77 * (1.0 - c * c)) * (1.0 - mirror);
        let light = relic_probe_ambient(in.world_pos);
        let a = clamp(share + 0.5 * rim, 0.0, 1.0);
        let glow = light * (0.16 * edge + 0.35 * rim);
        return vec4<f32>((seen * share + glow) / max(a, 1e-3), a);
    }

    let n = normalize(vec3<f32>(-ring.y - calm.x, 1.0, -ring.z - calm.y));
    let ndv = clamp(abs(dot(n, ray)), 0.0, 1.0);
    let fresnel = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
    var r = reflect(ray, n);
    r.y = max(abs(r.y), 0.02);
    let seen = mirrored(in.world_pos, r, 0.04);
    let stir = clamp(length(ring.yz) * 7.0, 0.0, 1.0);
    // Right under the eyes it is not there at all.
    let near = smoothstep(0.7, 2.0, away);
    // A crest catches the lamps here and there, not all along it.
    let catches = 0.25 + 0.75 * smoothstep(0.4, 0.75, noise(p * 5.3 + vec2<f32>(t * 0.3, -t * 0.2)));
    let share = fresnel * mix(0.12, 0.7 * catches, stir) * near;
    let light = relic_probe_ambient(in.world_pos + vec3<f32>(0.0, 0.3, 0.0));
    let more = seen * share + light * 0.4 * rim * near;
    return over((1.0 - share) * (1.0 - 0.3 * rim * near), more, vec3<f32>(0.0));
}
"#;

/// The light of the lamps that has gone through the surface, or come back off it. A crest draws it
/// together and a trough spreads it, so under every ring a soft bright band runs beside a dark
/// one. While the hall is full the whole of it swims.
pub(super) const LIGHT: &str = r#"
// Soft bright bands that meet and part, as under deep water in a lit room; about `0` on average.
fn net(p: vec2<f32>, t: f32) -> f32 {
    var q = p;
    var bands = vec2<f32>(0.0);
    for (var i = 0; i < 2; i++) {
        let k = f32(i);
        q += vec2<f32>(sin(q.y * 1.7 + t * 0.5 + k), cos(q.x * 1.5 - t * 0.42 + k * 2.1)) * 0.42;
        let v = 1.0 - abs(noise(q * (1.3 + k * 0.5) + vec2<f32>(t * 0.1, k * 7.0)) - 0.5) * 2.0;
        bands[i] = pow(smoothstep(0.45, 1.0, v), 1.6);
    }
    // They are not as strong everywhere.
    let some = 0.35 + 1.1 * noise(p * 0.4 + vec2<f32>(-t * 0.06, t * 0.05));
    return (bands.x * 0.9 + bands.y * 0.4 + bands.x * bands.y * 2.2) * some - 0.42;
}

// How far `p` is from a border between cells that drift about: the lines light gathers along.
fn web(p: vec2<f32>, t: f32) -> f32 {
    let i = floor(p);
    var near = 9.0;
    var other = 9.0;
    for (var k = 0; k < 9; k++) {
        let c = i + vec2<f32>(f32(k % 3) - 1.0, f32(k / 3) - 1.0);
        let h = vec2<f32>(hash(c), hash(c + 71.7)) * 6.2831853;
        let d = length(p - c - 0.5 - 0.42 * sin(vec2<f32>(t, t * 1.1) + h));
        other = min(other, max(near, d));
        near = min(near, d);
    }
    return other - near;
}

// What is left of the sun at `q` once moving water has drawn it together, `0..1`: all of it where
// none falls. The windows themselves are too bright to show it.
fn gathered(q: vec3<f32>, n: vec3<f32>, t: f32) -> f32 {
    let way = model.custom[15].yzw;
    if (dot(n, way) <= 0.02 || q.x < -13.6) { return 1.0; }
    let at = q + way * ((q.x + 14.0) / max(-way.x, 0.1));
    let falls = a_pane(at, 0.08);
    if (falls < 0.01) { return 1.0; }
    // Across the rays, so that nothing it falls on stretches it.
    let side = normalize(vec3<f32>(way.z, 0.0, -way.x));
    let g = vec2<f32>(dot(q, side), dot(q, cross(way, side))) / 0.34;
    let s = g + 0.22 * sin(g.yx * vec2<f32>(1.9, 2.1) + vec2<f32>(t * 0.7, -t * 0.6));
    let wide = exp(-web(s, t * 0.8) * 6.0);
    let thin = exp(-web(s * 1.7 + vec2<f32>(5.2, -3.1), t * 1.05 + 2.0) * 5.0);
    return mix(1.0, clamp(0.2 + 0.75 * wide * (0.4 + 0.6 * thin) + 0.3 * thin * thin, 0.0, 1.0), falls);
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[13];
    if (how.z < 0.5) { discard; }
    let q = in.world_pos;
    let t = scene.time.x;
    let n = normalize(in.world_normal);
    // What it falls on, from the same pictures at the same places as the room's own.
    let on_floor = slab(q.xz, dpdx(q.xz), dpdy(q.xz));
    let side = select(vec2<f32>(q.x, -q.y), vec2<f32>(q.z, -q.y), abs(n.x) > 0.5);
    let bare = textureSample(tex1, tex_sampler, side / 3.0).rgb * vec3<f32>(0.55, 0.54, 0.49);
    let painted = textureSample(tex2, tex_sampler, side / 2.6).rgb * vec3<f32>(0.29, 0.46, 0.51);
    var skin = mix(bare, painted, step(q.y, 0.8));
    if (n.y > 0.5) { skin = on_floor; }
    if (n.y < -0.5) { skin = vec3<f32>(0.4, 0.43, 0.43); }
    if (in.uv.x > 50.0) { skin = TINTS[clamp(i32(round(q.x / 3.0)) + 4, 0, 8)] * 0.8; }
    let under = step(q.y, how.x);
    var all = 0.05;
    var change = 0.0;
    for (var k = 0; k < LAMPS; k++) {
        let on = lamp_level(k);
        if (on < 0.02) { continue; }
        // Above the surface the light comes from the lamp's picture in it.
        let high = PLACES[k].y;
        let lamp = vec3<f32>(PLACES[k].x, select(2.0 * how.x - high, high, under > 0.5), PLACES[k].z);
        let to = lamp - q;
        let far = length(to);
        let gap = abs(q.y - how.x);
        let path = length(vec3<f32>(to.x, gap + high - how.x, to.z));
        let reach = on * max(dot(n, to / far), 0.0) * abs(to.y) / far / (path * path);
        if (reach < 0.002) { continue; }
        // Where on its way it meets the surface.
        let p = mix(lamp.xz, q.xz, (high - how.x) / (high - how.x + gap));
        let drawn = 1.0 / clamp(1.0 + gathers(p) * 0.3 * min(gap, 0.9), 0.55, 2.0) - 1.0;
        all += reach;
        change += reach * drawn;
    }
    // What comes back off the surface is a small part of what goes through it.
    let slow = net(q.xz * 0.95 + q.yy * vec2<f32>(0.6, 0.4), t);
    let swims = slow * mix(0.07, 0.2, how.y) * mix(0.5, 1.0, under) * smoothstep(0.02, 0.5, abs(q.y - how.x));
    var by = 1.0 + change / all * mix(0.2, 0.9, under) + swims;
    if (how.y > 0.5) { by *= gathered(q, n, t); }
    let behind = skin * relic_probe_light(q + n * 0.05, n);
    if (how.w < 0.5) { return over(clamp(by, 0.12, 2.1), vec3<f32>(0.0), behind); }

    // It stood over the mouths, and not long ago: all that was in it is still wet, and the
    // highest mark is the clearest.
    if (n.y > 0.5) {
        // By the near wall the floor is higher, and has dried.
        let pools = noise(q.xz * 0.55) * 0.6 + noise(q.xz * 1.7 + 3.0) * 0.3 + noise(q.xz * 5.9) * 0.1;
        let near = mix(4.4, 1.7, smoothstep(-2.5, 2.5, q.x));
        let low = smoothstep(near, near - 2.0, q.z);
        let wet = smoothstep(0.4, 0.46, pools) * low;
        let view = normalize(scene.camera_pos.xyz - q);
        let tremble = (vec2<f32>(noise(q.xz * 3.0 + t * 0.3), noise(q.xz * 3.0 - t * 0.3 + 5.0)) - 0.5) * 0.008;
        let up = normalize(vec3<f32>(tremble.x, 1.0, tremble.y));
        let fresnel = 0.03 + 0.97 * pow(1.0 - clamp(dot(up, view), 0.0, 1.0), 4.0);
        // What stands on it shows the lamps as they are, and what is only damp a broad sheen.
        let r = reflect(-view, up);
        let seen = (mirrored(q, r, 0.12) * wet + glints(q, r, 1.0) * 0.4 * (1.0 - wet)) * fresnel * low;
        // What settled there has dried to a pale film.
        let silt = (1.0 - low) * (0.62 + 0.3 * noise(q.xz * 2.3) - 0.2 * noise(q.xz * 11.0)) * smoothstep(-0.2, 0.5, pools);
        let pale = vec3<f32>(0.31, 0.29, 0.235) * relic_probe_light(q, n) * silt * clamp(by, 0.5, 1.6);
        let left = mix(mix(1.0, 0.76, low), 0.5, wet) * (1.0 - fresnel * wet) * (1.0 - silt);
        return over(clamp(by, 0.5, 1.6) * left, seen + pale, behind);
    }
    if (n.y < -0.5) { return over(by, vec3<f32>(0.0), behind); }
    let along = select(q.x, q.z, abs(n.x) > 0.5);
    let edge = 2.32 + 0.035 * (noise(vec2<f32>(along * 2.1, 3.0)) - 0.5) + 0.012 * noise(vec2<f32>(along * 17.0, 9.0));
    let below = smoothstep(edge + 0.004, edge - 0.012, q.y);
    let runs = noise(vec2<f32>(along * 9.0, q.y * 0.7)) * 0.5 + noise(vec2<f32>(along * 31.0, q.y * 1.3)) * 0.5;
    var scum = smoothstep(0.05, 0.0, abs(q.y - edge + 0.02)) * (0.45 + 0.8 * noise(vec2<f32>(along * 13.0, q.y * 40.0)));
    for (var k = 1; k < 4; k++) {
        let line = edge - 0.37 * f32(k) - 0.06 * f32(k * k);
        scum += 0.35 * smoothstep(0.022, 0.0, abs(q.y - line)) * smoothstep(0.35, 0.7, noise(vec2<f32>(along * 1.3 + f32(k) * 5.0, 1.0)));
    }
    let dark = mix(1.0, mix(0.5, 0.78, runs), below);
    let chalk = relic_probe_light(q + n * 0.05, n) * vec3<f32>(0.5, 0.47, 0.36);
    return over(clamp(by, 0.6, 1.5) * dark * (1.0 - 0.6 * min(scum, 1.0)), chalk * 0.6 * min(scum, 1.0), behind);
}
"#;
