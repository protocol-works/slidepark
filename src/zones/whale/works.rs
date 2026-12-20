//! What the trades left half done on the walls: the opening over the way out with polythene over it
//! and daylight behind, the duct and the cable tray, and the tower the painter worked from.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::kit::{self, Batch, Rng, sheet};
use super::shell::towards;
use super::{Set, WALL_X, WALL_Z};
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// The opening in the back wall: from, to along it and from, to up it.
pub const OPENING: [f32; 4] = [-5.75, -1.35, 3.62, 6.10];
/// The tower: the middle of its foot, its size, and the height of its boards.
pub const TOWER: (Vec3, Vec2, f32) = (Vec3::new(14.12, 0.0, 2.12), Vec2::new(1.02, 1.86), 2.30);

/// Builds all of it.
pub fn build(set: &mut Set<'_, '_>) {
    opening(set);
    services(set);
    tower(set);
}

/// The polythene breathes a little; what is behind it is far enough off to be only light.
const SHEET_WGSL: &str = r#"
fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
// How far the sheet stands out at `p`, metres from its top left corner: it hangs in long folds from
// the batten at its top, is drawn tight at its foot, and fills a little and falls back.
fn stands(p: vec2<f32>, t: f32) -> f32 {
    let down = p.y / 2.48;
    let breath = 0.5 + 0.5 * sin(t * 0.42 + p.x * 0.35);
    let sway = p.x + 0.10 * down * sin(p.y * 1.3 + p.x * 0.8) + 0.02 * sin(t * 0.6 + p.y * 2.0);
    let fold = noise2(vec2<f32>(sway * 3.1, p.y * 0.22)) * 0.55
        + noise2(vec2<f32>(sway * 8.3 + 4.0, p.y * 0.5)) * 0.27
        + noise2(vec2<f32>(sway * 21.0, p.y * 1.4)) * 0.08 * (1.0 - 0.6 * down);
    let crease = noise2(p * vec2<f32>(5.0, 7.0) + 3.0) * 0.10;
    return (fold + crease) * (0.65 + 0.35 * sin(down * 3.14159)) * (0.8 + 0.4 * breath * sin(down * 3.14159));
}
// The light behind it at `p`: an open gable, a long way off.
fn behind(p: vec2<f32>) -> vec3<f32> {
    let soft = vec2<f32>(0.75, 0.6);
    let d = (p - vec2<f32>(2.55, 0.85)) / vec2<f32>(1.55, 0.95);
    let pane = exp(-dot(d * d, d * d) * 0.55);
    let fall = 1.0 - 0.45 * smoothstep(0.4, 2.5, p.y);
    var c = vec3<f32>(0.075, 0.098, 0.104) * fall;
    c += vec3<f32>(0.50, 0.63, 0.64) * pane;
    // The studs somebody put up in there.
    for (var k = 0; k < 4; k++) {
        let x = 0.62 + 1.16 * f32(k) + 0.03 * p.y * (f32(k) - 1.5);
        c *= 1.0 - 0.42 * exp(-pow((p.x - x) / 0.085, 2.0));
    }
    return c * (1.0 - 0.35 * exp(-pow((p.y - 1.52) / 0.07, 2.0)));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let size = model.custom[0].xy;
    let p = in.uv * size;
    let h = 0.012;
    let here = stands(p, t);
    let tilt = vec2<f32>(stands(p + vec2<f32>(h, 0.0), t) - here, stands(p + vec2<f32>(0.0, h), t) - here) / h * 0.10;
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let normal = normalize(vec3<f32>(-tilt.x, tilt.y, 1.0));
    // Light goes through where the sheet lies square to it and is lost where it folds double.
    let slope = length(tilt);
    var c = behind(p + tilt * 0.55) * (1.08 - 0.62 * smoothstep(0.10, 0.75, slope));
    c *= 0.86 + 0.20 * noise2(p * vec2<f32>(2.3, 1.1) + 9.0);
    // Two widths taped together.
    let seam = abs(p.x - 2.02 - 0.012 * sin(p.y * 2.1));
    c *= 1.0 - 0.20 * smoothstep(0.032, 0.026, seam);
    // The hall's own light on it: the skylights along the folds, the lamps low down.
    let up = normalize(view + vec3<f32>(0.25, 0.85, 0.45));
    let shine = pow(max(dot(normal, up), 0.0), 60.0);
    c += vec3<f32>(0.40, 0.47, 0.48) * shine * 0.55;
    c += vec3<f32>(0.022, 0.021, 0.019) * (1.0 + 2.0 * max(normal.y, 0.0));
    // Dust lies in its foot.
    c = mix(c, c * vec3<f32>(0.62, 0.57, 0.49), smoothstep(size.y - 0.5, size.y, p.y + 0.25 * noise2(p * 3.0)));
    return vec4<f32>(c, 1.0);
}
"#;

fn opening(set: &mut Set<'_, '_>) {
    let [x0, x1, y0, y1] = OPENING;
    let (wide, high) = (x1 - x0, y1 - y0);
    let on = |x: f32, y: f32, off: f32| Vec3::new(x, y, off - WALL_Z);
    let face = |u: f32, v: f32| (on(x0 + wide * u, y1 - high * v, 0.022), [u, v]);
    let look = ShaderMaterial::from_fragment(SHEET_WGSL).with_uniform(0, [wide, high, 0.0, 0.0]);
    let mesh = towards(sheet(1, 1, face), Vec3::Z);
    let node = set.scene.add(
        Mesh::from_shader(Geometry::custom(mesh), look)
            .with_name("sheeting")
            .with_cast_shadow(false),
    );
    set.probe_lit.push(node);
    // What comes through it.
    for x in [x0 + wide * 0.34, x0 + wide * 0.68] {
        set.baked
            .points
            .push(PointLight::new(on(x, y1 - 0.9, 0.85), 0xbfe0e2, 2.6, 8.0));
    }
    // Laths over its edges, nailed through it, the lintel over it and the sill it ends on.
    let mut wood = Batch::new();
    let mut rng = Rng::new(17);
    for (y, n) in [(y1 - 0.02, 3), (y0 + 0.02, 2)] {
        for k in 0..n {
            let long = wide / n as f32;
            let at = on(x0 + long * (k as f32 + 0.5), y + rng.jitter(0.006), 0.034);
            wood.block(
                Vec3::new(long - 0.012, 0.046, 0.024),
                0.003,
                at,
                Quat::from_rotation_z(rng.jitter(0.008)),
            );
        }
    }
    for x in [x0 + 0.02, x1 - 0.02] {
        wood.block(
            Vec3::new(high - 0.06, 0.046, 0.024),
            0.003,
            on(x, (y0 + y1) * 0.5, 0.036),
            Quat::from_rotation_z(FRAC_PI_2 + rng.jitter(0.004)),
        );
    }
    set.detail(wood, set.mats.timber, "sheeting-laths");
    let mut cast = Batch::new();
    cast.block(
        Vec3::new(wide + 0.50, 0.21, 0.05),
        0.008,
        on((x0 + x1) * 0.5, y1 + 0.105, 0.012),
        Quat::IDENTITY,
    );
    cast.block(
        Vec3::new(wide + 0.16, 0.07, 0.15),
        0.010,
        on((x0 + x1) * 0.5, y0 - 0.035, 0.05),
        Quat::IDENTITY,
    );
    set.detail(cast, set.mats.formed, "sheeting-lintel");
}

/// A duct that comes through the near wall, as far as they got with it, and a tray with cables on
/// the back one.
fn services(set: &mut Set<'_, '_>) {
    const R: f32 = 0.21;
    const HIGH: f32 = 8.45;
    const BEND: f32 = 0.42;
    let wide = WALL_X - 0.34;
    let at = |z: f32| Vec3::new(wide, HIGH, z);
    // Where it turns down, and how far down it goes there.
    let (turns, mouth) = (7.55_f32, 7.42_f32);
    let (from, to) = (WALL_Z, turns + BEND);
    let mut zinc = Parts::new();
    zinc.rod(at(from), at(to), R, 28);
    // Two flanges and the gasket between them at every joint.
    for z in [from - 0.02, 10.6, 9.1, to] {
        for side in [-1.0_f32, 1.0] {
            let face = z + side * 0.010;
            zinc.rod(at(face), at(face + side * 0.012), R + 0.030, 28);
        }
    }
    let round = |k: usize| {
        let a = k as f32 / 5.0 * FRAC_PI_2;
        at(to - BEND * a.sin()) - Vec3::Y * (BEND * (1.0 - a.cos()))
    };
    for k in 0..5 {
        let (a, b) = (round(k), round(k + 1));
        let over = (b - a) * 0.06;
        zinc.rod(a - over, b + over, R, 28);
        zinc.rod(b - over * 0.6, b + over * 0.6, R + 0.008, 28);
    }
    let end = at(turns).with_y(mouth);
    zinc.rod(round(5), end, R, 28);
    zinc.cone(end, end - Vec3::Y * 0.17, R, R + 0.085, 28);
    // Wound from a strip: its seam goes round and round.
    let seam: Vec<Vec3> = (0..=300)
        .map(|k| {
            let t = k as f32 / 300.0;
            let a = t * (from - to) / 0.31 * std::f32::consts::TAU;
            at(from + (to - from) * t) + Vec3::new(a.cos(), a.sin(), 0.0) * (R + 0.001)
        })
        .collect();
    // It lies on arms from the wall, under a strap.
    for z in [11.3, 9.75, 8.35] {
        let under = HIGH - R - 0.02;
        zinc.rod(at(z - 0.022), at(z + 0.022), R + 0.007, 28);
        zinc.block(
            Vec3::new(0.64, 0.036, 0.036),
            0.002,
            Vec3::new(WALL_X - 0.32, under, z),
            Quat::IDENTITY,
        );
        zinc.rod(
            Vec3::new(WALL_X - 0.58, under - 0.01, z),
            Vec3::new(WALL_X - 0.01, under - 0.52, z),
            0.015,
            8,
        );
        zinc.block(
            Vec3::new(0.012, 0.66, 0.07),
            0.002,
            Vec3::new(WALL_X - 0.006, under - 0.26, z),
            Quat::IDENTITY,
        );
    }
    let mut steel = Batch::new();
    steel.parts(zinc);
    steel.add(&kit::wire(&seam, 0.005, 3), Mat4::IDENTITY);
    // The tray stands on the upper tie beam.
    let (y, z) = (6.625, -WALL_Z + 0.16);
    for side in [-1.0_f32, 1.0] {
        steel.cuboid(
            Vec3::new(24.2, 0.050, 0.002),
            Vec3::new(2.7, y + 0.025, z + side * 0.10),
            Quat::IDENTITY,
        );
    }
    for k in 0..61 {
        let x = -9.3 + 0.4 * k as f32;
        steel.cuboid(
            Vec3::new(0.05, 0.003, 0.20),
            Vec3::new(x, y, z),
            Quat::IDENTITY,
        );
    }
    // All of it is above the lamps: what shadow it has is baked.
    set.trim(steel, set.mats.galv, "services");
    // The cables on it, pulled in as far as the trunk of them goes, their ends coiled and taped.
    let mut rng = Rng::new(29);
    let mut black = Batch::new();
    black.rod(end - Vec3::Y * 0.169, end - Vec3::Y * 0.1715, R + 0.079, 28);
    for k in 0..5 {
        let off = (k as f32 - 2.0) * 0.032;
        let end = -3.2 - 1.15 * k as f32;
        let mut run: Vec<Vec3> = (0..=34)
            .map(|j| {
                let x = 14.6 + (end - 14.6) * j as f32 / 34.0;
                let up = 0.016 + 0.010 * rng.unit();
                Vec3::new(x, y + up, z + off + rng.jitter(0.010))
            })
            .collect();
        // It comes over the edge and hangs there.
        for (dx, dy, dz) in [
            (0.05, 0.030, 0.10),
            (0.09, -0.05, 0.17),
            (0.10, -0.34, 0.18),
        ] {
            run.push(Vec3::new(
                end - dx,
                y + dy - 0.10 * (k % 3) as f32 * f32::from(dy < -0.1),
                z + dz,
            ));
        }
        black.add(&kit::wire(&run, 0.009, 6), Mat4::IDENTITY);
    }
    set.trim(black, set.stuff.matt(0x24262a), "services-cables");
}

/// The painter's tower, up against the wall by the bays he was doing.
fn tower(set: &mut Set<'_, '_>) {
    let (foot, size, top) = TOWER;
    let (mut tubes, mut joints) = (Parts::new(), Parts::new());
    let (hx, hz) = (size.x * 0.5 - 0.03, size.y * 0.5 - 0.03);
    let at = |x: f32, y: f32, z: f32| foot + Vec3::new(x * hx, y, z * hz);
    let rail = top + 0.98;
    for x in [-1.0_f32, 1.0] {
        for z in [-1.0_f32, 1.0] {
            tubes.rod(at(x, 0.14, z), at(x, rail, z), 0.024, 10);
            // Couplings.
            for y in [0.42, 1.30, top - 0.06, rail - 0.04] {
                joints.rod(at(x, y - 0.035, z), at(x, y + 0.035, z), 0.034, 10);
            }
        }
        // Along it, the rail and the knee rail on the open side, and a brace.
        for y in [0.42, top - 0.06, top + 0.50, rail - 0.04] {
            if x > 0.0 && y > top {
                continue;
            }
            tubes.rod(at(x, y, -1.0), at(x, y, 1.0), 0.021, 8);
        }
        tubes.rod(at(x, 0.46, -x), at(x, top - 0.12, x), 0.018, 8);
    }
    // The ends are ladders: rungs all the way up.
    for z in [-1.0_f32, 1.0] {
        let mut y = 0.42;
        while y < rail {
            tubes.rod(at(-1.0, y, z), at(1.0, y, z), 0.017, 6);
            y += 0.29;
        }
    }
    let mut steel = Batch::new();
    steel.parts(tubes);
    set.detail(steel, set.mats.galv, "tower");
    let mut steel = Batch::new();
    steel.parts(joints);
    set.trim(steel, set.mats.galv, "tower");
    let mut boards = Batch::new();
    let mut rng = Rng::new(37);
    for k in 0..4 {
        let x = (k as f32 - 1.5) * 0.232;
        boards.block(
            Vec3::new(size.y + 0.16, 0.036, 0.224),
            0.004,
            foot + Vec3::new(x, top - 0.018 + rng.jitter(0.003), rng.jitter(0.03)),
            Quat::from_rotation_y(FRAC_PI_2 + rng.jitter(0.006)),
        );
    }
    // A toe board on the open side.
    boards.block(
        Vec3::new(size.y, 0.15, 0.024),
        0.003,
        at(-1.0, top + 0.075, 0.0) + Vec3::X * 0.035,
        Quat::from_rotation_y(FRAC_PI_2),
    );
    set.detail(boards, set.mats.sawn, "tower-boards");
    // Castors, with their brakes on.
    let mut rubber = Parts::new();
    for x in [-1.0_f32, 1.0] {
        for z in [-1.0_f32, 1.0] {
            let p = at(x, 0.066, z);
            rubber.rod(p - Vec3::X * 0.02, p + Vec3::X * 0.02, 0.066, 18);
        }
    }
    set.trim(
        std::mem::take(Batch::new().parts(rubber)),
        set.stuff.matt(0x1c1c1d),
        "tower-castors",
    );
    set.colliders.push(Collider::cuboid(
        foot + Vec3::Y * (rail * 0.5),
        Vec3::new(size.x, rail, size.y),
    ));
}
