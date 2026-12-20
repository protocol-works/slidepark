//! The culvert: brick walls with blind arches, a low vault on ribs, the trestles the trough
//! stands on and the lamps. Heights are counted from the water, which hangs under the vault.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::ironwork::{fittings, trestles};
use super::stretch::{Stretch, empty, moved, patch, skin};
use crate::assets::uv::rounded_box_m;
use crate::assets::{TexKind, detail::Surface, register};
use crate::links::meshkit::{Batch, hash1};
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// Half the width of the culvert, and how deep its blind arches go into the wall.
pub(super) const WIDE: f32 = 2.9;
const DEEP: f32 = 0.24;
/// Distance between piers; every other one has a lamp.
pub(super) const BAY: f32 = 3.0;
/// Half the width of a blind arch, and where it springs.
const ARCH: f32 = 1.06;
const ARCH_SPRING: f32 = -2.25;
/// Where the vault springs, how high it rises, and the floor.
pub(super) const SPRING: f32 = -0.9;
pub(super) const RISE: f32 = 1.5;
pub(super) const FLOOR: f32 = -5.0;
/// One repeat of the brickwork.
const BOND: Vec2 = Vec2::new(2.7, 2.4);
/// How far in from the ends of the straight the end walls stand, and the holes in them.
pub(super) const ENDS: f32 = 0.9;
const HOLE: f32 = 1.08;
/// Height of the lamps, and what they burn at.
pub(super) const LAMP: f32 = -1.48;
const WARM: u32 = 0xffb367;
/// What the far end is lost in.
pub(super) const DARK: u32 = 0x1a2524;

/// Laid over the brick: what corners keep the light from, what has run down it, and the light the
/// water throws. Uniforms: 0 = (origin of the straight x, level of the water, origin z, the
/// first lamp); 1 = (its direction x, z, the two eyes in the vault).
const SKIN_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let o = model.custom[0];
    let way = model.custom[1].xy;
    let d = in.world_pos.xz - o.xz;
    let x = dot(d, way);
    let z = abs(dot(d, vec2<f32>(-way.y, way.x)));
    let y = in.world_pos.y - o.y;
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let bay = x - o.w;
    let off = abs(fract(bay / 3.0) - 0.5) * 3.0;      // from the middle of an arch
    let lamp = (fract(bay / 6.0 + 0.5) - 0.5) * 6.0;  // from the nearest pair of lamps

    // Corners.
    var dark = 0.0;
    let deep = smoothstep(2.93, 3.1, z);
    let high = max(y + 2.25, 0.0);
    let edge = 1.06 - length(vec2<f32>(off, high));
    dark = max(dark, deep * (0.28 + 0.6 * exp(-max(edge, 0.0) / 0.16)));
    dark = max(dark, 0.62 * exp(-max(-0.97 - y, 0.0) / 0.1) * step(y, -0.97) * (1.0 - deep));
    dark = max(dark, 0.5 * exp(-(y + 5.0) / 0.5));
    let rib = abs(1.5 - off);
    dark = max(dark, step(-0.9, y) * 0.55 * exp(-abs(rib - 0.23) / 0.12) * step(0.22, rib));

    // What has run down it, and the weed along the water.
    let run = noise2(vec2<f32>(in.uv.x * 5.3, y * 0.35)) * 0.6 + noise2(vec2<f32>(in.uv.x * 17.0, y * 0.9 + 4.0)) * 0.4;
    let streak = smoothstep(0.56, 0.8, run) * exp(-max(-0.95 - y, 0.0) / 0.9) * step(y, -0.9);
    let soot = smoothstep(0.35, 0.75, noise2(in.uv * 0.55 + 3.0) * 0.65 + noise2(in.uv * 2.3) * 0.35);
    let wander = 0.16 * (noise2(vec2<f32>(x * 1.3, z)) - 0.5) + 0.07 * (noise2(vec2<f32>(x * 6.0, 2.0)) - 0.5);
    let weed = smoothstep(-0.42, -0.06, y + wander) * (0.55 + 0.45 * noise2(in.uv * 7.0));
    let damp = smoothstep(-3.3, -4.6, y + wander * 3.0) * (0.4 + 0.6 * noise2(in.uv * 3.1 + 9.0));
    let keep = (1.0 - dark) * (1.0 - 0.42 * streak) * (1.0 - 0.32 * soot) * (1.0 - 0.72 * weed) * (1.0 - 0.6 * damp);
    let lime = smoothstep(0.035, 0.0, abs(y + 0.5 + wander * 1.2)) * smoothstep(0.4, 0.7, noise2(vec2<f32>(x * 3.7, 11.0)));

    // The light off the water, gathered into lines: cold under the eyes, warm by the lamps.
    let below = max(-y, 0.0);
    let cold = 0.16 + exp(-pow((x - model.custom[1].z) / 2.6, 2.0)) + exp(-pow((x - model.custom[1].w) / 2.6, 2.0));
    let warm = exp(-pow(lamp / 1.7, 2.0));
    let lines = 0.6 * (net(in.uv / 0.37 + 5.0, t * 0.85) + net(in.uv.yx / 0.29 - 9.0, t * 0.97))
        * (0.25 + 1.1 * noise2(in.uv * 0.9 + t * vec2<f32>(0.13, 0.06)));
    let soft = mix(lines, 0.18, smoothstep(7.0, 24.0, far)) + 0.05;
    let fall = exp(-below / 1.35) * smoothstep(0.5, -0.1, y) * smoothstep(0.0, 0.12, below + 0.1);
    let brick = textureSample(tex0, tex_sampler, in.uv / vec2<f32>(2.7, 2.4)).rgb;
    let tint = vec3<f32>(0.55, 1.0, 0.98) * cold * 0.95 + vec3<f32>(1.0, 0.62, 0.3) * warm * 0.95;
    let haze = clamp((far - scene.fog_params.x) / max(scene.fog_params.y - scene.fog_params.x, 0.1), 0.0, 1.0);
    let green = vec3<f32>(0.012, 0.02, 0.006) * (weed + damp) + vec3<f32>(0.10, 0.10, 0.085) * lime * (0.3 + warm);
    let light = (brick * tint * soft * fall * (1.0 - dark) * 1.75 + green) * (1.0 - haze);
    let a = max((1.0 - keep) * (1.0 - haze), 0.02);
    return vec4<f32>(light / a, a);
}
"#;

/// Everything built in the culvert's own axes, by what it is made of.
#[derive(Default)]
pub(super) struct Masonry {
    pub(super) brick: Vec<MeshData>,
    pub(super) vault: Vec<MeshData>,
    pub(super) stone: Batch,
    pub(super) floor: Vec<MeshData>,
    pub(super) iron: Batch,
    pub(super) rust: Batch,
    pub(super) glass: Batch,
    pub(super) eyes: Batch,
}

/// Where the culvert's things are along it.
#[derive(Clone, Copy)]
pub(super) struct Plan {
    pub(super) length: f32,
    /// The first pier with lamps; there is another every two bays.
    pub(super) lamp: f32,
    /// The two grated eyes in the vault.
    pub(super) eyes: [f32; 2],
    /// Height of the trough's centre where the straight starts, under the water.
    pub(super) start: f32,
    pub(super) fall: f32,
    pub(super) boat: f32,
    pub(super) lanterns: [f32; 4],
}

impl Plan {
    /// Height of the trough's centre at `x`.
    pub(super) fn trough(&self, x: f32) -> f32 {
        -self.start - self.fall * x
    }

    pub(super) fn piers(&self) -> impl Iterator<Item = (f32, bool)> + use<> {
        let (first, length) = (self.lamp, self.length);
        (-2_i32..40)
            .map(move |k| (first + k as f32 * BAY, k.rem_euclid(2) == 0))
            .filter(move |(x, _)| *x > ENDS - BAY && *x < length - ENDS + BAY)
    }

    pub(super) fn lamps(&self) -> impl Iterator<Item = f32> + use<> {
        let length = self.length;
        self.piers()
            .filter(move |(x, lit)| *lit && *x > ENDS + 0.5 && *x < length - ENDS - 0.5)
            .map(|(x, _)| x)
    }
}

/// The half angle of the vault's arc, its radius and the height of its centre.
fn arc() -> (f32, f32, f32) {
    let radius = (WIDE * WIDE + RISE * RISE) / (2.0 * RISE);
    ((WIDE / radius).asin(), radius, SPRING + RISE - radius)
}

/// A point of the vault `off` inside it, at `t` from the left springing (0) to the right (1), and
/// the way it faces.
fn over(t: f32, off: f32) -> (f32, f32, Vec3) {
    let (half, radius, centre) = arc();
    let (sin, cos) = (half * (2.0 * t - 1.0)).sin_cos();
    let r = radius - off;
    (r * sin, centre + r * cos, Vec3::new(0.0, -cos, -sin))
}

/// One bay of one wall, from pier to pier, the first pier centred on `x`.
fn bay(out: &mut Masonry, x: f32, side: f32) {
    let mut mesh = empty();
    let inward = Vec3::NEG_Z * side;
    let shift = (hash1((x * 4.0 + 80.0) as u32, 31 + (side > 0.0) as u32) * 12.0).floor() * 0.225;
    let uv = |x: f32, y: f32| [x + shift, SPRING - y];
    let pier = BAY * 0.5 - ARCH;
    let middle = x + BAY * 0.5;
    for (from, to) in [(x, x + pier), (x + BAY - pier, x + BAY)] {
        patch(&mut mesh, (1, 1), |a, b| {
            let (px, y) = (from + (to - from) * a, FLOOR + (SPRING - FLOOR) * b);
            (Vec3::new(px, y, side * WIDE), inward, uv(px, y))
        });
    }
    // Over the arch, in front; then its soffit and jambs, and the back of it.
    patch(&mut mesh, (20, 1), |a, b| {
        let angle = PI * (1.0 - a);
        let (px, low) = (
            middle + ARCH * angle.cos(),
            ARCH_SPRING + ARCH * angle.sin(),
        );
        let y = low + (SPRING - low) * b;
        (Vec3::new(px, y, side * WIDE), inward, uv(px, y))
    });
    patch(&mut mesh, (20, 1), |a, b| {
        let angle = PI * a;
        let n = Vec3::new(-angle.cos(), -angle.sin(), 0.0);
        let p = Vec3::new(middle, ARCH_SPRING, 0.0) - n * ARCH;
        let z = side * (WIDE - 0.014 + (DEEP + 0.014) * b);
        (p.with_z(z), n, [b * DEEP + 0.04, angle * ARCH])
    });
    for way in [-1.0, 1.0] {
        patch(&mut mesh, (1, 1), |a, b| {
            let y = FLOOR + (ARCH_SPRING - FLOOR) * a;
            let p = Vec3::new(middle + way * ARCH, y, side * (WIDE + DEEP * b));
            (p, Vec3::X * -way, [b * DEEP + 0.06, SPRING - y])
        });
    }
    patch(&mut mesh, (1, 1), |a, b| {
        let px = middle + ARCH * (a * 2.0 - 1.0);
        let y = FLOOR + (ARCH_SPRING + ARCH - FLOOR) * b;
        (
            Vec3::new(px, y, side * (WIDE + DEEP)),
            inward,
            uv(px + 1.35, y + 0.3),
        )
    });
    // Two rings of headers turned round the arch, a finger proud.
    let (near, far) = (ARCH, ARCH + 0.235);
    patch(&mut mesh, (24, 1), |a, b| {
        let angle = PI * a;
        let r = near + (far - near) * b;
        let p = Vec3::new(
            middle + r * angle.cos(),
            ARCH_SPRING + r * angle.sin(),
            side * (WIDE - 0.014),
        );
        (p, inward, [(r - near) + 0.112, angle * 1.18])
    });
    patch(&mut mesh, (24, 1), |a, b| {
        let angle = PI * a;
        let n = Vec3::new(angle.cos(), angle.sin(), 0.0);
        let p = Vec3::new(middle, ARCH_SPRING, 0.0) + n * far;
        let z = side * (WIDE - 0.014 * (1.0 - b));
        (p.with_z(z), n, [b * 0.014, angle * 1.18])
    });
    out.brick.push(mesh);
    // The string course the vault stands on, and the caps the arches do.
    for k in 0..2 {
        let at = Vec3::new(x + 0.75 + 1.5 * k as f32, SPRING, side * (WIDE - 0.02));
        let jut = hash1((at.x * 7.0 + 100.0) as u32, 32) * 0.008;
        out.stone.append(
            &rounded_box_m(Vec3::new(1.492, 0.13, 0.2), 0.016, 2),
            Mat4::from_translation(at - Vec3::Z * (side * jut)),
        );
    }
    out.stone.append(
        &rounded_box_m(Vec3::new(2.0 * pier + 0.07, 0.11, 0.16), 0.014, 2),
        Mat4::from_translation(Vec3::new(x, ARCH_SPRING - 0.02, side * (WIDE + 0.03))),
    );
}

/// The vault over one bay, and the rib at its first pier on its two corbels.
fn vault(out: &mut Masonry, x: f32) {
    let (half, radius, _) = arc();
    let mut mesh = empty();
    let round = 2.0 * half * radius;
    patch(&mut mesh, (2, 28), |a, b| {
        let (z, y, n) = over(b, 0.0);
        (Vec3::new(x + BAY * a, y, z), n, [x + BAY * a, b * round])
    });
    const PROUD: f32 = 0.13;
    const HALF: f32 = 0.23;
    patch(&mut mesh, (2, 28), |a, b| {
        let (z, y, n) = over(b, PROUD);
        let off = HALF * (a * 2.0 - 1.0);
        (Vec3::new(x + off, y, z), n, [off + 0.9, b * round + 0.04])
    });
    for way in [-1.0, 1.0] {
        patch(&mut mesh, (1, 28), |a, b| {
            let (z, y, _) = over(b, PROUD * a);
            (
                Vec3::new(x + way * HALF, y, z),
                Vec3::X * way,
                [a * PROUD + 0.2, b * round + 0.04],
            )
        });
    }
    out.vault.push(mesh);
    for side in [-1.0, 1.0] {
        out.stone.append(
            &rounded_box_m(Vec3::new(0.54, 0.2, 0.24), 0.02, 2),
            Mat4::from_translation(Vec3::new(x, SPRING + 0.02, side * (WIDE - 0.07))),
        );
        out.stone.append(
            &rounded_box_m(Vec3::new(0.4, 0.14, 0.16), 0.03, 2),
            Mat4::from_translation(Vec3::new(x, SPRING - 0.13, side * (WIDE - 0.04))),
        );
    }
}

/// The wall the tube comes out of or goes into, at `x`, seen from the side `way`.
fn end_wall(out: &mut Masonry, plan: &Plan, x: f32, way: f32) {
    let centre = Vec3::new(x, plan.trough(x), 0.0);
    let round = |angle: f32, r: f32| Vec3::new(0.0, r * angle.sin(), r * angle.cos());
    let mut mesh = empty();
    patch(&mut mesh, (48, 4), |a, b| {
        let p = centre + round(a * TAU, HOLE + (6.5 - HOLE) * b * b);
        (p, Vec3::X * way, [p.z + 0.3, SPRING - p.y])
    });
    patch(&mut mesh, (48, 1), |a, b| {
        let n = round(a * TAU, 1.0);
        let p = centre + n * HOLE - Vec3::X * (way * 0.5 * b);
        (p, -n, [b * 0.5, a * TAU * HOLE])
    });
    out.brick.push(mesh);
    const BLOCKS: u32 = 22;
    for k in 0..BLOCKS {
        let (a0, a1) = (
            k as f32 / BLOCKS as f32 * TAU,
            (k + 1) as f32 / BLOCKS as f32 * TAU,
        );
        let gap = 0.004;
        let face = 0.05 + 0.012 * hash1(k, 33);
        let rim = HOLE + 0.3 + 0.01 * hash1(k, 34);
        let mut block = empty();
        let spot = |a: f32, r: f32| round(a0 + gap + (a1 - a0 - 2.0 * gap) * a, r);
        patch(&mut block, (4, 1), |a, b| {
            let p =
                centre + spot(a, HOLE + 0.012 + (rim - HOLE - 0.024) * b) + Vec3::X * (way * face);
            (p, Vec3::X * way, [p.z + k as f32 * 0.31, p.y])
        });
        for (from, to) in [
            ((HOLE, face - 0.014), (HOLE + 0.012, face)),
            ((rim - 0.012, face), (rim, face - 0.014)),
            ((HOLE, -0.02), (HOLE, face - 0.014)),
            ((rim, face - 0.014), (rim, -0.02)),
        ] {
            patch(&mut block, (4, 1), |a, b| {
                let (r, h) = (from.0 + (to.0 - from.0) * b, from.1 + (to.1 - from.1) * b);
                let outward = spot(a, 1.0).normalize_or(Vec3::Y);
                let lean = if to.0 > from.0 || from.1 < to.1 {
                    -1.0
                } else {
                    1.0
                };
                let face_on = if from.0 == to.0 { 0.0 } else { way };
                (
                    centre + spot(a, r) + Vec3::X * (way * h),
                    outward * lean + Vec3::X * face_on,
                    [a * 0.3 + k as f32 * 0.31, b * 0.05],
                )
            });
        }
        for (a, turn) in [(0.0, -1.0), (1.0, 1.0)] {
            patch(&mut block, (1, 1), |u, v| {
                let p = centre + spot(a, HOLE + (rim - HOLE) * u) + Vec3::X * (way * face * v);
                let along = spot(a, 1.0).cross(Vec3::X) * -turn;
                (p, along, [u * 0.3, v * face])
            });
        }
        out.stone.append(&block, Mat4::IDENTITY);
    }
}

/// Builds the culvert round `stretch` with the water at `level`, and lights it.
pub(super) fn build(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    stretch: &Stretch,
    plan: &Plan,
    level: f32,
) -> BuildResult<()> {
    let mut out = Masonry::default();
    for (x, _) in plan.piers() {
        for side in [-1.0, 1.0] {
            bay(&mut out, x, side);
        }
        vault(&mut out, x);
    }
    end_wall(&mut out, plan, ENDS, 1.0);
    end_wall(&mut out, plan, plan.length - ENDS, -1.0);
    let mut floor = empty();
    patch(&mut floor, (8, 1), |a, b| {
        let p = Vec3::new(
            ENDS - 0.5 + (plan.length - 2.0 * ENDS + 1.0) * a,
            FLOOR,
            (b * 2.0 - 1.0) * (WIDE + DEEP + 0.1),
        );
        (p, Vec3::Y, [p.x, p.z])
    });
    out.floor.push(floor);
    fittings(&mut out, plan);
    trestles(&mut out, plan, rail, stretch);

    let mut made = |name: &str, tile: f32, relief: f32| {
        let surface = Surface::NONE.with_relief(relief);
        ctx.assets
            .material_with(scene, "cistern", name, tile, surface)
    };
    let brick = made("brick", BOND.x, 0.005)?
        .with_uv_scale(1.0 / BOND.x, 1.0 / BOND.y)
        .with_wetness(0.22);
    let flags = made("floor", 2.4, 0.0)?.with_wetness(0.5);
    let stone = made("stone", 1.7, 0.0)?
        .with_normal_scale(0.28)
        .with_color_hex(0xa3a79f)
        .with_wetness(0.12);
    let iron = made("iron", 0.8, 0.0)?.with_normal_scale(0.5);
    let rust = ctx
        .assets
        .material(scene, "links", "rust_steel", 0.8)?
        .with_normal_scale(0.4)
        .with_metallic(0.2);
    let glass = StandardMaterial::from_hex(0xffc07a)
        .with_roughness(0.35)
        .with_emissive(2.4);
    let day = StandardMaterial::from_hex(0xc4eef0)
        .with_roughness(1.0)
        .with_emissive(3.2);
    let albedo = ctx
        .assets
        .texture("cistern/brick_albedo.jpg", TexKind::Color)?;
    let albedo = register(scene, &albedo);
    let over = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SKIN_WGSL}"))
        .with_uniform(0, [stretch.origin.x, level, stretch.origin.z, plan.lamp])
        .with_uniform(
            1,
            [stretch.along.x, stretch.along.z, plan.eyes[0], plan.eyes[1]],
        )
        .with_texture(0, albedo)
        .transparent();

    let place = stretch.place(level);
    let mut walls = Batch::new();
    for mesh in &out.brick {
        walls.append(mesh, place);
    }
    let mut roof = Batch::new();
    for mesh in &out.vault {
        roof.append(mesh, place);
    }
    for (batch, name) in [(walls, "outside-culvert"), (roof, "outside-vault")] {
        for mesh in batch.finish() {
            let laid = skin(&mesh, 0.004);
            scene.add(
                Mesh::new(Geometry::custom(mesh), brick)
                    .with_name(name)
                    .with_cast_shadow(false),
            );
            scene.add(
                Mesh::from_shader(Geometry::custom(laid), over.clone())
                    .with_name("outside-damp")
                    .with_cast_shadow(false)
                    .with_pickable(false),
            );
        }
    }
    let mut put = |meshes: Vec<MeshData>, material: StandardMaterial, name: &str| {
        for mesh in meshes {
            scene.add(
                Mesh::new(Geometry::custom(moved(&mesh, place)), material)
                    .with_name(name)
                    .with_cast_shadow(false),
            );
        }
    };
    put(out.floor, flags, "outside-floor");
    put(out.stone.finish(), stone, "outside-stone");
    put(out.iron.finish(), iron, "outside-iron");
    put(out.rust.finish(), rust, "outside-trestles");
    put(out.glass.finish(), glass, "outside-lamp-glass");
    put(out.eyes.finish(), day, "outside-daylight");

    for x in plan.lamps() {
        for side in [-1.0, 1.0] {
            let at = Vec3::new(x, LAMP, side * (WIDE - 0.5));
            scene.add_point_light(PointLight::new(place.transform_point3(at), WARM, 5.5, 7.5));
        }
    }
    for x in plan.eyes {
        let at = place.transform_point3(Vec3::new(x, SPRING + RISE - 0.1, 0.0));
        scene.add_spot_light(SpotLight::new(at, Vec3::NEG_Y, 0xb9ecec, 26.0, 8.0, 0.95));
    }
    scene.hemisphere_light = Some(HemisphereLight::new(0x6f9a98, 0x7a563a, 0.32));
    Ok(())
}
