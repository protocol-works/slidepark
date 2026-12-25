//! The passage: how the last tram gets out of the night of the depot into the evening over the valley.
//!
//! The end wall of the shed is open and something has grown out of it: a tunnel of the arched windows of
//! the shed, eight of them round and one row behind the other, leaded with coloured glass, with leaves of
//! glass between them and neon in their arches. All of it turns. In the clear panes there are stars. The
//! car hangs in the middle of it, as high as it hung in the shed, and the tunnel goes by, slower than the
//! car seems to go. At its far end the glass gets warmer, the night frays, and there is the last sun.
//!
//! The night is a sleeve round the tunnel ([`NIGHT_WGSL`]). What is on it goes by the way one looks and
//! not by where it is, so it is as far off as stars are; and it hides the valley until the car is out.

use std::f32::consts::TAU;

use relic::glam::Vec4;
use relic::prelude::*;

use super::line::{self, CRUISE};
use super::sky::Now;
use crate::assets::register;
use crate::links::meshkit::{Batch, hash1, noise, smooth};
use crate::neon::{Neon, Shape, Turns};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::vision::{Stuff, chance, pane_colour, petals};
use crate::zone::{BuildCtx, BuildResult};

/// How far the panes are from the middle, how many windows stand round it, how many rows there are, and
/// how far from one to the next.
const ROUND: f32 = 6.0;
const FOLDS: usize = 8;
const ROWS: usize = 7;
const APART: f32 = 5.6;
/// The middle of it over the rails, about where the eye of the passenger is.
pub(super) const OVER: f32 = 1.9;
/// How far the first row is behind the mouth.
const LIP: f32 = 3.2;
/// Seconds for once round.
const TURNS: f32 = 84.0;

/// A window, in metres: half as wide as it is, and half as high; the arch is half round.
const HALF: Vec2 = Vec2::new(2.10, 2.60);
const SPRING: f32 = HALF.y - HALF.x;

/// When the car comes out of the mouth.
pub(super) const OUT: f32 = 11.5;
/// How fast the tunnel goes by, metres a second, and in how many seconds it gets there. It has the pace of
/// the car, and so stands still over the valley, only once that is out.
pub(super) const PACE: f32 = 2.2;
const STARTS: f32 = 3.5;
const STAYS: (f32, f32) = (10.0, 4.0);

/// How wide the sleeve of night is, how far it goes on before the mouth, and how long it is.
const SLEEVE: f32 = 12.0;
const CAP: f32 = 6.5;
const LONG: f32 = 52.0;
/// When the night begins to fray at the mouth, when it is open, and when all of it has gone.
const FRAYS: (f32, f32) = (5.6, 10.4);
const GOES: (f32, f32) = (12.2, 17.5);
/// Until when the tunnel is seen behind, and glows.
const SEEN: (f32, f32) = (17.0, 21.0);

/// How bright the lamp of each row is: enough for a shimmer on the ceiling of the car.
const LIGHTS: f32 = 15.0;
/// The colours of the neon, row by row from the mouth on: amber, and then further and further into the
/// night. Numbers round the wheel of [`crate::neon::hue`].
const HUES: [f32; ROWS] = [0.41, 0.47, 0.60, 0.76, 0.93, 1.02, 0.84];
/// How warm the glass is, row by row.
const WARM: [f32; ROWS] = [1.0, 0.62, 0.26, 0.05, 0.0, 0.0, 0.0];

/// How many leaves of glass there are round each arch.
const LEAVES: usize = 22;
/// And round the mouth.
const GARLAND: usize = 84;

/// How far the tunnel has gone by after `ride` seconds, in metres.
fn gone_by(ride: f32) -> f32 {
    let eased = |t: f32, takes: f32| {
        let t = t.max(0.0);
        if t < takes {
            t * t / (2.0 * takes)
        } else {
            t - takes * 0.5
        }
    };
    PACE * eased(ride, STARTS) + (CRUISE - PACE) * eased(ride - STAYS.0, STAYS.1)
}

/// How far ahead of the middle of the car the mouth is.
fn mouth(ride: f32) -> f32 {
    gone_by(OUT) - gone_by(ride)
}

/// How far ahead of the middle of the car row `row` of its windows is.
pub(super) fn row(row: usize, ride: f32) -> f32 {
    mouth(ride) - LIP - APART * row as f32
}

/// How much of the night is round the car: all of it at first, and nothing once it is out.
pub(super) fn inside(ride: f32) -> f32 {
    1.0 - smooth(FRAYS.0, OUT - 0.4, ride)
}

/// Whether anything of the hill can be seen yet.
pub(super) fn opens(ride: f32) -> bool {
    ride > FRAYS.0
}

/// The night: a sleeve along the way of the car, closed at both ends. Uniform 0 = (seconds, how far it has
/// frayed from the mouth on, in lengths of its front end); 1 to 8 = points on its middle, from its rear end on.
const NIGHT_WGSL: &str = r#"
struct Night {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) out: vec3<f32>,
    @location(2) uv: vec2<f32>,
};
fn road(v: f32) -> vec3<f32> {
    let x = clamp(v, 0.0, 1.0) * 7.0;
    let i = min(i32(x), 6);
    let f = x - f32(i);
    let a = model.custom[1 + max(i - 1, 0)].xyz;
    let b = model.custom[1 + i].xyz;
    let c = model.custom[2 + i].xyz;
    let d = model.custom[1 + min(i + 2, 7)].xyz;
    return b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a)));
}
@vertex
fn vs_main(v: VertIn) -> Night {
    let k = v.uv.y;
    let way = normalize(road(min(k + 0.01, 1.0)) - road(max(k - 0.01, 0.0)));
    let right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, way);
    let a = v.uv.x * 6.2831853;
    let ends = clamp(min(k * LONG / CAP, (1.0 - k) * LONG / CAP), 0.0, 1.0);
    let round = sqrt(max(1.0 - (1.0 - ends) * (1.0 - ends), 0.0));
    let wide = SLEEVE * round;
    var out: Night;
    let aside = right * cos(a) + up * sin(a);
    out.out = aside * round + way * sign(k - 0.5) * (1.0 - ends);
    out.world_pos = road(k) + aside * wide;
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    out.uv = v.uv;
    return out;
}
fn star(p: vec2<f32>, size: f32) -> f32 {
    let i = floor(p);
    let h = hash22(i + 0.5);
    let bright = hash21(i + 9.7);
    let r = length(fract(p) - 0.2 - 0.6 * h);
    return smoothstep(size * (0.4 + 0.6 * bright), 0.0, r) * pow(bright, 5.0);
}
@fragment
fn fs_main(in: Night) -> @location(0) vec4<f32> {
    let time = model.custom[0].x;
    let to = in.world_pos - scene.camera_pos.xyz;
    // From outside there is nothing.
    if (dot(to, in.out) < 0.0) { discard; }
    let dir = normalize(to);
    let high = dir.y;
    let around = atan2(dir.x, -dir.z);
    let q = dir.xz * 2.3 + vec2<f32>(high * 1.7, -high * 1.2);
    let dust = noise2(q * 2.1 + 3.0) * 0.6 + noise2(q * 6.3 + time * 0.004) * 0.4;
    let band = exp(-pow((high - 0.12 - 0.35 * dir.x) * 2.9, 2.0));
    var night = mix(vec3<f32>(0.020, 0.012, 0.048), vec3<f32>(0.004, 0.006, 0.028), smoothstep(-0.3, 0.6, high));
    night += vec3<f32>(0.075, 0.030, 0.115) * band * smoothstep(0.32, 0.82, dust);
    night += vec3<f32>(0.006, 0.034, 0.060) * smoothstep(0.42, 0.85, noise2(q * 3.4 - 5.0));
    let white = vec3<f32>(0.92, 0.89, 1.0);
    let s = vec2<f32>(around, high * 1.15);
    night += white * (star(s * 17.0, 0.038) * 6.8 + star(s * 41.0 + 31.0, 0.055) * 3.4 + star(s * 83.0 - 7.0, 0.085) * (0.6 + 1.8 * band));
    // From the mouth on it frays, in wisps, and the last of the sun catches in them.
    let along = (1.0 - in.uv.y) * LONG / CAP;
    let round = clamp(1.0 - along, 0.0, 1.0);
    // As far from the middle of its front end as one would walk, and where that is.
    let far = sqrt(1.0 - round * round) + max(along - 1.0, 0.0);
    let a = in.uv.x * 6.2831853;
    let at = vec2<f32>(cos(a), sin(a)) * far;
    let torn = noise2(at * 1.7 + 11.0 + time * 0.02) * 0.55 + noise2(at * 4.3 - time * 0.03) * 0.30 + noise2(at * 11.0) * 0.15;
    let edge = model.custom[0].y * 2.1 - 1.0 + (torn - 0.5) * 1.3;
    let there = smoothstep(edge, edge + 0.75, far);
    let rim = there * (1.0 - there) * 4.0;
    night += vec3<f32>(0.95, 0.42, 0.18) * rim * 0.30;
    return vec4<f32>(night * (1.0 - model.custom[15].w), there);
}
"#;

/// The arch of a window and its two sides, from the foot on the left over the top to the foot on the right,
/// `off` metres outside its edge.
fn arch(off: f32, steps: u32) -> Vec<Vec2> {
    let wide = HALF.x + off;
    let mut points = vec![Vec2::new(-wide, -HALF.y)];
    for k in 0..=steps {
        let a = std::f32::consts::PI * (1.0 - k as f32 / steps as f32);
        points.push(Vec2::new(wide * a.cos(), SPRING + wide * a.sin()));
    }
    points.push(Vec2::new(wide, -HALF.y));
    points
}

/// The iron of a window and of the bay it stands in.
fn iron() -> Batch {
    let mut iron = Batch::new();
    let round = |iron: &mut Batch, off: f32, z: f32, thick: f32| {
        for pair in arch(off, 24).windows(2) {
            iron.rod(pair[0].extend(z), pair[1].extend(z), thick, 7);
        }
    };
    round(&mut iron, 0.05, 0.0, 0.085);
    round(&mut iron, -0.05, 0.06, 0.035);
    let foot = -HALF.y;
    iron.rod(
        Vec3::new(-HALF.x - 0.1, foot, 0.0),
        Vec3::new(HALF.x + 0.1, foot, 0.0),
        0.085,
        7,
    );
    // Bars, and in the arch the spokes of a fan.
    for x in [-0.70_f32, 0.70] {
        iron.rod(Vec3::new(x, foot, 0.0), Vec3::new(x, SPRING, 0.0), 0.032, 6);
    }
    for y in [-1.57_f32, -0.53, SPRING] {
        iron.rod(
            Vec3::new(-HALF.x, y, 0.0),
            Vec3::new(HALF.x, y, 0.0),
            0.032,
            6,
        );
    }
    let hub = Vec2::new(0.0, SPRING);
    for k in 1..6 {
        let way = Vec2::from_angle(std::f32::consts::PI * k as f32 / 6.0);
        let (a, b) = (hub + way * 0.62, hub + way * HALF.x);
        iron.rod(a.extend(0.0), b.extend(0.0), 0.028, 6);
    }
    for k in 0..12 {
        let at = |k: u32| hub + Vec2::from_angle(std::f32::consts::PI * k as f32 / 12.0) * 0.62;
        iron.rod(at(k).extend(0.0), at(k + 1).extend(0.0), 0.032, 6);
    }
    // The bay: a rib at either side of it, and one across.
    let half = std::f32::consts::PI / FOLDS as f32;
    let side = ROUND * half.tan();
    for x in [-side, side] {
        iron.rod(
            Vec3::new(x, -APART * 0.5, -0.05),
            // To the middle of the next bay, which is nearer the car than its corners.
            Vec3::new(
                x * half.cos(),
                // And into it, for in a bend the rows stand a little further apart on the outside.
                APART * 0.5 + 0.22,
                ROUND * (1.0 - half.cos()) - 0.05,
            ),
            0.055,
            6,
        );
    }
    iron.rod(
        Vec3::new(-side, -APART * 0.5, -0.05),
        Vec3::new(side, -APART * 0.5, -0.05),
        0.10,
        8,
    );
    iron
}

/// The colours of the glass of a window, linear.
const POTS: [[f32; 3]; 6] = [
    [0.86, 0.10, 0.13],
    [0.95, 0.46, 0.07],
    [0.06, 0.58, 0.48],
    [0.13, 0.25, 0.92],
    [0.52, 0.12, 0.78],
    [0.92, 0.22, 0.52],
];

/// The leaded glass of a window: a border of small panes, a fan in the arch, and below it lozenges, some of which are
/// clear, or long gone, so that the night looks in.
fn leaded() -> Texture2D {
    const WIDE: u32 = 640;
    const HIGH: u32 = 800;
    let mut texels = Vec::with_capacity((WIDE * HIGH * 4) as usize);
    let hub = Vec2::new(0.0, SPRING);
    for y in 0..HIGH {
        for x in 0..WIDE {
            let p = Vec2::new(
                ((x as f32 + 0.5) / WIDE as f32 * 2.0 - 1.0) * HALF.x,
                (1.0 - (y as f32 + 0.5) / HIGH as f32 * 2.0) * HALF.y,
            );
            // How far inside the edge it is, and how far round it.
            let (within, run) = if p.y > SPRING {
                let from = p - hub;
                (HALF.x - from.length(), from.y.atan2(from.x) * HALF.x)
            } else {
                let side = HALF.x - p.x.abs();
                let foot = p.y + HALF.y;
                if foot < side {
                    (foot, p.x + 20.0)
                } else {
                    (side, p.y * p.x.signum() + 40.0)
                }
            };
            // The nearest lead, in metres, the number of the pane, and its pot; none is a clear one.
            let line = |v: f32, every: f32| {
                let k = v / every;
                ((k - k.round()).abs() * every, k.floor())
            };
            let (lead, pane, pot) = if within < 0.0 {
                (0.0, 0.0, None)
            } else if within < 0.26 {
                let (cut, nth) = line(run, 0.38);
                let pot = if (nth as i32).rem_euclid(2) == 0 {
                    1
                } else {
                    0
                };
                (cut.min(0.26 - within).min(within), nth + 400.0, Some(pot))
            } else if p.y > SPRING {
                let from = p - hub;
                let (r, a) = (from.length(), from.y.atan2(from.x));
                let part = a / std::f32::consts::PI * 12.0;
                let cut = (part - part.round()).abs() / 12.0 * std::f32::consts::PI * r;
                let nth = part.floor();
                if r < 0.62 {
                    ((0.62 - r).min(cut + 0.02), nth + 900.0, Some(1))
                } else {
                    // Petals: a round end in each part.
                    let within_part = (part - nth) * 2.0 - 1.0;
                    let reach = 0.92 + 0.62 * (1.0 - within_part * within_part).max(0.0).sqrt();
                    let edge = (r - reach).abs() * 0.8;
                    let far = if r < reach { 0.0 } else { 40.0 };
                    let pot = if r < reach {
                        [5, 4, 0, 5, 3, 4][nth as usize % 6]
                    } else {
                        [3, 2][nth as usize % 2]
                    };
                    (cut.min(edge), nth + 500.0 + far, Some(pot))
                }
            } else {
                // Lozenges, 0.42 wide and 0.62 high.
                let (u, v) = (p.x / 0.42 + p.y / 0.62, p.x / 0.42 - p.y / 0.62);
                let ((a, i), (b, j)) = (line(u, 1.0), line(v, 1.0));
                let nth = i * 17.0 + j * 41.0 + 3000.0;
                let roll = hash1(nth as u32, 731);
                let pot = if roll < 0.46 {
                    None
                } else {
                    Some((hash1(nth as u32, 732) * 5.99) as usize)
                };
                let cut = a.min(b) * 0.35;
                (cut.min((within - 0.26).max(0.0)), nth, pot)
            };
            let roll = |salt: u32| hash1(pane.abs() as u32, 740 + salt);
            let leaded = smooth(0.020, 0.012, lead);
            let wave = noise(p.x * 7.0 + pane, p.y * 3.0, 750) * 0.6
                + noise(p.x * 21.0, p.y * 9.0 + pane, 751) * 0.4;
            let (glass, alpha) = match pot {
                Some(pot) => {
                    let own = 0.40 + 0.60 * roll(1);
                    let light =
                        own * (0.62 + 0.66 * wave) * (0.55 + 0.45 * smooth(0.0, 0.10, lead));
                    (POTS[pot].map(|c| (c + 0.10 * roll(2)) * light), 1.0)
                }
                None => ([0.015, 0.018, 0.045], 0.0),
            };
            let alpha: f32 = if within < 0.0 { 0.0 } else { leaded.max(alpha) };
            for c in glass {
                let value = (c * (1.0 - leaded) + 0.006 * leaded).clamp(0.0, 1.0);
                texels.push((value.powf(1.0 / 2.2) * 255.0) as u8);
            }
            texels.push((alpha * 255.0) as u8);
        }
    }
    Texture2D::from_rgba8(WIDE, HIGH, texels)
}

/// Where window `fold` stands in its row: its right is round the tunnel, its top is towards the mouth, and it
/// faces the car.
fn bay(row: usize, fold: usize) -> Mat4 {
    let turn = (fold as f32 + 0.5 * (row % 2) as f32) / FOLDS as f32 * TAU;
    Mat4::from_rotation_z(turn)
        * Mat4::from_cols(
            Vec4::Y,
            Vec4::NEG_Z,
            Vec4::NEG_X,
            Vec3::new(ROUND, 0.0, 0.0).extend(1.0),
        )
}

/// The leaves round a window: where each is, as wide and as long as it is.
fn leaves(seed: u32) -> impl Iterator<Item = Mat4> {
    let outline = arch(0.36, 24);
    let total: f32 = outline.windows(2).map(|p| p[0].distance(p[1])).sum();
    (0..LEAVES).map(move |k| {
        let roll = |salt: u32| chance(seed * 64 + k as u32 * 7 + salt) - 0.5;
        let mut left = total * (k as f32 + 0.5) / LEAVES as f32;
        let mut place = (outline[0], Vec2::Y);
        for pair in outline.windows(2) {
            let long = pair[0].distance(pair[1]);
            place = (
                pair[0].lerp(pair[1], (left / long).clamp(0.0, 1.0)),
                (pair[1] - pair[0]).normalize_or(Vec2::Y),
            );
            if left <= long {
                break;
            }
            left -= long;
        }
        let (at, way) = place;
        // One to the left and one to the right, as they grow on a stem.
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let grows = Vec2::from_angle(side * (0.62 + 0.3 * roll(1))).rotate(way);
        let long = 0.80 + 0.22 * roll(2);
        let up = grows.extend(0.30 * roll(3)).normalize();
        let across = up.cross(Vec3::Z).normalize_or(Vec3::X);
        let facing = across.cross(up);
        let wide = long * 0.56;
        Mat4::from_cols(
            (across * wide).extend(0.0),
            (up * long).extend(0.0),
            (facing * wide).extend(0.0),
            (at.extend(0.10) + up * (long * 0.42)).extend(1.0),
        )
    })
}

/// The hoop of the mouth stands so far before the middle of the first row.
const HOOP: f32 = APART * 0.5;

/// The leaves round the mouth, two and two, pointing outwards and on.
fn garland() -> impl Iterator<Item = Mat4> {
    (0..GARLAND).map(|k| {
        let roll = |salt: u32| chance(9000 + k as u32 * 5 + salt) - 0.5;
        let turn = (k as f32 + 0.3 * roll(0)) / GARLAND as f32 * TAU;
        let out = Vec2::from_angle(turn).extend(0.0);
        let round = Vec3::Z.cross(out);
        let side = if k % 2 == 0 { 0.75 } else { -0.35 };
        let up = (out * side + round * 0.8 - Vec3::Z * (0.25 + 0.3 * roll(1))).normalize();
        let long = 0.95 + 0.25 * roll(2);
        let across = up.cross(Vec3::Z).normalize_or(round);
        let wide = long * 0.56;
        Mat4::from_cols(
            (across * wide).extend(0.0),
            (up * long).extend(0.0),
            (across.cross(up) * wide).extend(0.0),
            (out * (ROUND + 0.2) - Vec3::Z * HOOP + up * long * 0.42).extend(1.0),
        )
    })
}

/// All of it.
pub(super) struct Passage {
    neon: Neon,
    /// The neon of each row.
    rows: Vec<NodeId>,
    /// The iron and the glass of the windows, and that of the leaves, with where each of them stands in its row.
    windows: [NodeId; 2],
    leaves: [NodeId; 2],
    bays: Vec<Mat4>,
    grown: Vec<Mat4>,
    hoop: NodeId,
    night: NodeId,
}

/// The row of number `index`, of which there are `each` in a row; what comes after the last belongs to the mouth.
fn row_of(index: usize, each: usize) -> usize {
    let row = index / each;
    if row < ROWS { row } else { 0 }
}

/// Where the middle of the tunnel is `s` metres along the way of the car, and how it is turned there: its −Z
/// goes on along it. Behind the start it is straight.
fn frame(s: f32) -> Mat4 {
    let rail = line::seat();
    let (at, way) = line::car(s.max(0.0) / rail.length());
    let at = at + way * s.min(0.0) + Vec3::Y * OVER;
    let right = way.cross(Vec3::Y);
    Mat4::from_cols(
        right.extend(0.0),
        Vec4::Y,
        (-way).extend(0.0),
        at.extend(1.0),
    )
}

impl Passage {
    /// Builds it. It is there from the first moment on.
    pub(super) fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let stuff = Stuff::new(ctx, scene)?;
        let quiet = |mesh: InstancedMesh, name: &str| {
            mesh.with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false)
        };
        let bays: Vec<Mat4> = (0..ROWS)
            .flat_map(|row| (0..FOLDS).map(move |fold| bay(row, fold)))
            .collect();
        let frames = iron().finish().into_iter().next().unwrap_or_default();
        let frames = InstancedMesh::from_matrices(
            Geometry::custom(frames),
            stuff.iron,
            bays.iter().copied(),
        );
        let frames = scene.add_instanced_mesh(quiet(frames, "late-windows"));
        let picture = register(scene, &leaded());
        let glass = StandardMaterial::new([0.30; 3], 0.0, 0.22)
            .with_albedo_map(picture)
            .with_emissive_map(picture)
            .with_alpha_cutoff(0.5)
            .with_cutout_mip_coverage(true)
            .with_double_sided(true)
            .with_rim(0.2);
        let mut pane = Batch::new();
        let (w, h) = (HALF.x, HALF.y);
        pane.quad(
            [
                Vec3::new(-w, -h, 0.0),
                Vec3::new(w, -h, 0.0),
                Vec3::new(w, h, 0.0),
                Vec3::new(-w, h, 0.0),
            ],
            [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            Vec3::Z,
        );
        let pane = pane.finish().into_iter().next().unwrap_or_default();
        let mut panes =
            InstancedMesh::from_matrices(Geometry::custom(pane), glass, bays.iter().copied());
        for index in 0..bays.len() {
            let warm = Vec3::ONE.lerp(Vec3::new(1.55, 0.86, 0.40), WARM[index / FOLDS]);
            let own = 0.70 + 0.45 * chance(index as u32 + 90);
            panes.set_color_at(index, (warm * own).to_array());
        }
        let panes = scene.add_instanced_mesh(quiet(panes, "late-panes"));

        let grown: Vec<Mat4> = (bays.iter().enumerate())
            .flat_map(|(index, bay)| leaves(index as u32).map(move |leaf| *bay * leaf))
            .chain(garland())
            .collect();
        let (iron, mut glass) = petals(&stuff, &grown);
        for index in 0..grown.len() {
            let row = row_of(index, FOLDS * LEAVES);
            // The colours of the leaves in the shed, and those of autumn by the mouth.
            let night = [0.16, 0.92, 0.72, 0.05][(chance(index as u32 + 7) * 3.99) as usize];
            let day = 0.30 + 0.16 * chance(index as u32 + 9);
            let hue = if chance(index as u32 + 11) < WARM[row] {
                day
            } else {
                night
            };
            glass.set_color_at(index, pane_colour(hue, 5000 + index as u32));
        }
        let iron = scene.add_instanced_mesh(quiet(iron, "vision-iron"));
        let glass = scene.add_instanced_mesh(quiet(glass, "vision-glass"));

        let mut hoop = Batch::new();
        const SIDES: u32 = 64;
        let on = |k: u32, round: f32, ahead: f32| {
            let turn = k as f32 / SIDES as f32 * TAU;
            (Vec2::from_angle(turn) * round).extend(-HOOP - ahead)
        };
        for k in 0..SIDES {
            hoop.rod(on(k, ROUND, 0.0), on(k + 1, ROUND, 0.0), 0.12, 8);
            hoop.rod(
                on(k, ROUND + 0.42, 0.12),
                on(k + 1, ROUND + 0.42, 0.12),
                0.05,
                6,
            );
            if k % 2 == 0 {
                hoop.rod(on(k, ROUND, 0.0), on(k + 1, ROUND + 0.42, 0.12), 0.035, 6);
                hoop.rod(
                    on(k + 1, ROUND + 0.42, 0.12),
                    on(k + 2, ROUND, 0.0),
                    0.035,
                    6,
                );
            }
        }
        let hoop = hoop.finish().into_iter().next().unwrap_or_default();
        let hoop = scene.add(
            Mesh::new(Geometry::custom(hoop), stuff.iron)
                .with_name("late-mouth")
                .with_cast_shadow(false)
                .with_pickable(false),
        );

        let mut neon = Neon::default();
        let rows = (0..ROWS)
            .map(|row| {
                let mut shape = Shape::default();
                for fold in (row % 2..FOLDS).step_by(2) {
                    let bay = bay(row, fold);
                    let points: Vec<Vec3> = (arch(0.17, 28).into_iter())
                        .map(|p| bay.transform_point3(p.extend(0.12)))
                        .collect();
                    shape.tube(&points, HUES[row], HUES[row] + 0.12);
                }
                if row == 0 {
                    let round: Vec<Vec3> = (0..=SIDES).map(|k| on(k, ROUND + 0.21, 0.22)).collect();
                    shape.tube(&round, HUES[0] - 0.04, HUES[0] + 0.14);
                }
                let still = Turns {
                    round: Vec3::Z,
                    seconds: f32::MAX,
                };
                let node = neon.hang(scene, &shape, 0.045, Transform::default(), still);
                neon.shine(scene, &shape, 1, LIGHTS, 14.0);
                if let Some(tubes) = scene.lines_mut(node) {
                    tubes.blend_mode = BlendMode::Additive;
                    tubes.depth_write = false;
                }
                node
            })
            .collect();

        const AROUND: u16 = 40;
        const ALONG: u16 = 52;
        let mut sleeve = MeshData::new(Vec::new(), Vec::new());
        for j in 0..=ALONG {
            for i in 0..=AROUND {
                let uv = [
                    f32::from(i) / f32::from(AROUND),
                    f32::from(j) / f32::from(ALONG),
                ];
                sleeve
                    .vertices
                    .push(relic::core::Vertex::new([0.0; 3], [0.0, 1.0, 0.0], uv));
            }
        }
        for j in 0..ALONG {
            for i in 0..AROUND {
                let a = j * (AROUND + 1) + i;
                let b = a + AROUND + 1;
                sleeve.indices.extend([a, a + 1, b, a + 1, b + 1, b]);
            }
        }
        let measures = format!(
            "const SLEEVE: f32 = {SLEEVE:.2};\nconst CAP: f32 = {CAP:.2};\nconst LONG: f32 = {LONG:.2};\n"
        );
        let shader =
            ShaderMaterial::new(format!("{MODULE_WGSL}{COMMON_WGSL}{measures}{NIGHT_WGSL}"))
                .transparent()
                .with_depth_write(true)
                .with_double_sided(true);
        let night = scene.add(
            Mesh::from_shader(Geometry::custom(sleeve), shader)
                .with_name("late-night")
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        Ok(Self {
            neon,
            rows,
            windows: [frames, panes],
            leaves: [iron, glass],
            bays,
            grown,
            hoop,
            night,
        })
    }

    /// Puts it where it is `now`.
    pub(super) fn show(&mut self, scene: &mut Scene, now: &Now) {
        let ride = now.ride;
        let mouth = mouth(ride);
        let there = ride < SEEN.1;
        for node in (self.windows.iter())
            .chain(&self.leaves)
            .chain(&self.rows)
            .chain([&self.hoop])
        {
            scene.set_visible(*node, there);
        }
        // It dims as it is left behind, and gets a little brighter just before that.
        let lit = 1.0 - smooth(SEEN.0, SEEN.1 - 0.2, ride);
        self.neon.run(scene, now.time, 0.85 * lit);
        if there {
            let turn = now.time * TAU / TURNS;
            let rows: [Mat4; ROWS] = std::array::from_fn(|row| {
                let ahead = self::row(row, ride);
                frame(now.s + ahead) * Mat4::from_rotation_z(turn)
            });
            let first = std::iter::once((&self.hoop, &rows[0]));
            for (node, place) in self.rows.iter().zip(&rows).chain(first) {
                if let Some(transform) = scene.transform_mut(*node) {
                    let (_, rotation, position) = place.to_scale_rotation_translation();
                    (transform.position, transform.rotation) = (position, rotation);
                }
            }
            for (nodes, own, each, glow) in [
                (&self.windows, &self.bays, FOLDS, 1.15),
                (&self.leaves, &self.grown, FOLDS * LEAVES, 0.80),
            ] {
                for node in nodes {
                    if let Some(mesh) = scene.instanced_mesh_mut(*node) {
                        mesh.refit_matrices(|index, matrix| {
                            if let (Some(row), Some(own)) =
                                (rows.get(row_of(index, each)), own.get(index))
                            {
                                *matrix = *row * *own;
                            }
                        });
                    }
                }
                if let Some(glass) = scene.instanced_mesh_mut(nodes[1]) {
                    glass.material.emissive = glow * lit;
                }
            }
        }
        self.neon.follow(scene);

        let dark = ride < GOES.1;
        scene.set_visible(self.night, dark);
        if !dark {
            return;
        }
        let begins = now.s + mouth + CAP - LONG;
        let on = |k: usize| frame(begins + LONG * k as f32 / 7.0).w_axis.truncate();
        // It is drawn before the panes of the car, which are nearer.
        if let Some(transform) = scene.transform_mut(self.night) {
            transform.position = on(6);
        }
        let frays = smooth(FRAYS.0, FRAYS.1, ride) + 6.2 * smooth(GOES.0, GOES.1, ride);
        if let Some(shader) = scene.shader_mut(self.night) {
            shader.uniforms[0] = [now.time, frays, 0.0, 0.0];
            for k in 0..8 {
                shader.uniforms[1 + k] = on(k).extend(0.0).to_array();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::hill;

    fn clock() -> line::Clock {
        line::Clock::of(line::seat(), &super::super::spec())
    }

    /// Its rows go by no faster than one in two seconds, but for the last of them, and it stands still over the
    /// valley once the car is out.
    #[test]
    fn nothing_of_it_hurries() {
        let pace = |t: f32| (gone_by(t + 0.05) - gone_by(t)) / 0.05;
        for tick in 0..100 {
            assert!(pace(tick as f32 * 0.1) < APART / 2.0);
        }
        for tick in 1..200 {
            let t = tick as f32 * 0.1;
            assert!((pace(t + 0.1) - pace(t)).abs() < 0.3, "a jerk at {t}");
        }
        assert!((pace(16.0) - CRUISE).abs() < 0.02);
        assert!(mouth(OUT).abs() < 1e-3 && mouth(0.0) > 18.0);
        const { assert!(TURNS >= 60.0) };
        // It reaches past the rear of the car as this starts.
        assert!(mouth(0.0) - LIP - APART * (ROWS as f32 - 0.5) < -10.0);
    }

    /// The car is clear of it, and the night round it of the hill.
    #[test]
    fn it_hangs_free_in_the_air() {
        const { assert!(ROUND - OVER > 2.6 && SLEEVE > ROUND + 3.0) };
        let clock = clock();
        let length = line::seat().length();
        for tick in 0..120 {
            let ride = tick as f32 * 0.1;
            let s = clock.progress(ride) * length;
            for step in 0..10 {
                let ahead = mouth(ride) + CAP - LONG * step as f32 / 9.0;
                let at = frame(s + ahead).w_axis.truncate();
                let ground = hill::ground(at.x, at.z);
                assert!(at.y - SLEEVE > ground + 0.5, "{at} over {ground} at {ride}");
            }
        }
    }

    /// By the time the car is out, all of the night is behind it.
    #[test]
    fn the_sun_comes_with_the_mouth() {
        assert!(inside(5.0) > 0.99 && inside(OUT) < 0.01);
        assert!(!opens(3.0) && opens(8.0));
    }
}
