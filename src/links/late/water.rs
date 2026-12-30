//! What the car turns into: shallow water over the floor, and kelp for straps.
//!
//! Both are things in a car that stays as solid as it was. The water mirrors what is over it, so
//! that whatever glows outside or in the car is in it as well.

use relic::prelude::*;

use super::line::along;
use super::rings::Rings;
use super::train::{Drawn, LENGTH, LENGTHS, WINDOWS, lamplight};
use crate::assets::register;
use crate::links::tram::car::{BAY, BULKHEAD, FLOOR, HALF_WIDTH, RISE, SPRING};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};

/// How high the water stands over the floor, metres: under the seats, and gone before the platform.
pub(super) const WATER: [(f32, f32); 4] =
    [(58.5, -0.03), (65.0, 0.17), (76.0, 0.17), (81.0, -0.03)];
/// How long the kelp is that has grown out of the straps.
const KELP: [(f32, f32); 4] = [(59.0, 0.0), (66.0, 1.0), (75.0, 1.0), (80.5, 0.0)];

/// The lamps of the car and the rings of the bell cord, for both shaders. Uniforms: 0 = (seconds,
/// height of the water over the floor, metres ahead of this car's middle that this length is), 1 =
/// (lamplight, how bright the lamps are), 2 to 4 = a ring each: (its light, metres ahead).
const SHARED_WGSL: &str = r#"
// Metres to the next lamp along the car: they are as far apart all through the train.
fn lamp_off(z: f32) -> f32 { return (fract(z / 2.6 + 0.5) - 0.5) * 2.6; }
fn rings(z: f32) -> vec3<f32> {
    var out = vec3<f32>(0.0);
    for (var k = 2; k < 5; k++) {
        let r = model.custom[k];
        let d = (abs(z) - r.w) / 1.1;
        out += r.rgb * exp(-d * d);
    }
    return out;
}
"#;

/// The water, a sheet of it in every length of the train. It shows what is over it: that is worked
/// out, not drawn a second time. Uniform 5 = the
/// dusk outside the windows; 6 = the other light; 7 =
/// where the ball last touched it, and seconds since; 8 and 9 = the neon outside, left and right.
const WATER_WGSL: &str = r#"
fn ripple(p: vec2<f32>, t: f32) -> f32 {
    let a = noise2(p * 2.1 + vec2<f32>(t * 0.21, -t * 0.13));
    let b = noise2(p * 4.6 + vec2<f32>(-t * 0.25, t * 0.31) + 7.0);
    return a * 0.65 + b * 0.35;
}
// What is seen from `p` along `d`: a lamp, a window, or boards.
fn room(p: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let lamp = model.custom[1].rgb * model.custom[1].w;
    let dark = model.custom[6].rgb;
    let side = (HALF - p.x * sign(d.x)) / max(abs(d.x), 1e-3);
    let up = (CROWN - 0.12 - p.y) / max(d.y, 1e-3);
    let far = min(side, up);
    let q = p + d * far;
    let off = lamp_off(-q.z);
    let fade = exp(-far * 0.05);
    if (side < up) {
        let post = smoothstep(0.045, 0.075, abs(fract((q.z + 3.9) / 1.3 + 0.5) - 0.5) * 1.3);
        let pane = smoothstep(SILL, SILL + 0.05, q.y) * smoothstep(HEAD, HEAD - 0.05, q.y) * post;
        let wood = vec3<f32>(0.26, 0.13, 0.06) * (lamp * (0.25 + 0.6 * exp(-off * off)) + dark);
        // Tubes of the tunnel go by outside, one after the other.
        let tube = pow(0.5 + 0.5 * sin(q.z * 1.6 + q.y * 1.1 * sign(d.x) - model.custom[0].x * 0.7), 14.0);
        let neon = select(model.custom[8].rgb, model.custom[9].rgb, d.x > 0.0) * (0.10 + 1.6 * tube);
        return mix(wood, model.custom[5].rgb + neon, pane) * fade;
    }
    let near = off * off + q.x * q.x;
    let board = vec3<f32>(0.62, 0.52, 0.36) * (lamp * (0.18 + 1.1 * exp(-near * 1.6)) + dark);
    return (board + lamp * 6.0 * smoothstep(0.075, 0.015, near)) * fade;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = model.custom[0].x;
    // The car's own axes, without the length this sheet is drawn out to.
    let ax = normalize(model.world[0].xyz);
    let az = normalize(model.world[2].xyz);
    let rel = in.world_pos - model.world[3].xyz;
    let p = vec3<f32>(dot(rel, ax), FLOOR + model.custom[0].y, dot(rel, az) - model.custom[0].z);
    let eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(eye);
    let world_view = eye / max(far, 0.01);
    let v = vec3<f32>(dot(world_view, ax), world_view.y, dot(world_view, az));
    let e = 0.03 + far * 0.004;
    let h = ripple(p.xz, t);
    var slope = vec2<f32>(ripple(p.xz + vec2<f32>(e, 0.0), t) - h, ripple(p.xz + vec2<f32>(0.0, e), t) - h) / e * 0.075;
    // Rings from where the ball came down.
    let drop = model.custom[7];
    let away = p.xz - drop.xy;
    let r = length(away) + 1e-3;
    let wave = sin(r * 17.0 - drop.z * 7.5) * exp(-r * 1.1) * smoothstep(0.0, 0.3, drop.z) * exp(-drop.z * 0.9) * smoothstep(drop.z * 0.75 + 0.15, drop.z * 0.75, r);
    slope += away / r * wave * 0.16;
    slope *= 1.0 / (1.0 + far * 0.10);
    let n = normalize(vec3<f32>(-slope.x, 1.0, -slope.y));
    let mirrored = reflect(-v, n);
    let d = normalize(vec3<f32>(mirrored.x, max(mirrored.y, 0.02), mirrored.z));
    let fresnel = 0.09 + 0.91 * pow(1.0 - max(dot(n, v), 0.0), 3.4);
    let lamp = model.custom[1].rgb * model.custom[1].w;
    let off = lamp_off(-p.z);
    let light = lamp * (0.35 + 0.55 * exp(-off * off * 0.8)) + model.custom[6].rgb;
    let threads = net(p.xz * 1.9, t * 0.45) * clamp(1.4 - far * 0.13, 0.0, 1.0);
    let body = vec3<f32>(0.030, 0.150, 0.150) * light * 1.7 + vec3<f32>(0.35, 0.75, 0.66) * threads * light * 0.55;
    let ring = rings(-p.z);
    let back = room(p, d);
    // Shallow: straight down the floor shows, along it only what it mirrors.
    let alpha = clamp(0.34 + 0.66 * fresnel + threads * 0.25, 0.0, 0.97) * smoothstep(-0.004, 0.02, model.custom[0].y);
    let color = mix(body, back, clamp(fresnel * 1.15 / max(alpha, 0.05), 0.0, 1.0)) + ring * (0.10 + 0.5 * threads);
    return vec4<f32>(color, alpha);
}
"#;

/// Kelp: long blades out of the hoops of the straps. Uniform 5 = how far it has grown; 6 = the other
/// light.
const KELP_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = model.custom[0].x;
    let grown = model.custom[5].x;
    // Where the hoop is that this blade comes out of.
    let root = vec3<f32>(sign(v.pos.x) * 0.52, 2.30, 3.575 - 0.65 * round((3.575 - v.pos.z) / 0.65));
    let own = v.pos - root;
    let k = v.uv.y;
    // Those by the front begin, and it runs down the car.
    let mine = clamp(grown * 1.7 - (root.z + 3.6) / 7.2 * 0.7, 0.0, 1.0);
    let ease = mine * mine * (3.0 - 2.0 * mine);
    var p = root + own * vec3<f32>(0.25 + 0.75 * ease, ease, 0.25 + 0.75 * ease);
    let sway = k * k * ease;
    let beat = root.z * 1.3 + root.x * 2.0;
    p.x += 0.055 * sway * sin(t * 0.62 + beat - k * 2.0);
    p.z += 0.085 * sway * sin(t * 0.47 + beat * 0.7 - k * 2.4);
    let at = (model.world * vec4<f32>(p, 1.0)).xyz;
    var out = shown(at, (model.world * vec4<f32>(unpacked(v.normal_oct), 0.0)).xyz, v.uv);
    if (mine < 0.002) { out.clip_pos = vec4<f32>(0.0, 0.0, -2.0, 1.0); }
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let picture = textureSample(tex0, tex_sampler, vec2<f32>(in.uv.x / 3.0, in.uv.y));
    if (picture.a < 0.45) { discard; }
    let rel = in.world_pos - model.world[3].xyz;
    let aside = dot(rel, normalize(model.world[0].xyz));
    // Fresher than what lies on the beach: brown where it holds on, greener down to its thin end, and no
    // two blades of one green.
    let own = fract(sin(floor(in.uv.x) * 7.1 + round((3.575 + dot(rel, normalize(model.world[2].xyz))) / 0.65) * 3.7 + sign(aside)) * 91.7);
    let leaf = picture.rgb * mix(vec3<f32>(0.13, 0.16, 0.10), vec3<f32>(0.12, 0.40, 0.21), smoothstep(0.0, 0.7, in.uv.y)) * (0.60 + 0.55 * own);
    let z = -dot(rel, normalize(model.world[2].xyz));
    let off = lamp_off(z);
    let lamp = model.custom[1].rgb * model.custom[1].w;
    let n = normalize(in.world_normal);
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let up = abs(n.y) * 0.3 + 0.7;
    var light = lamp * (0.42 + 0.75 * exp(-off * off * 0.9)) * up + model.custom[6].rgb * 1.3;
    // The lamps come through it.
    let ax = normalize(model.world[0].xyz);
    let to_lamp = normalize(ax * -dot(rel, ax) + vec3<f32>(0.0, CROWN - 0.2 - rel.y, 0.0) + normalize(model.world[2].xyz) * off);
    let against = pow(max(dot(-view, to_lamp), 0.0), 2.5);
    // Thin at its edges, and the rib down its middle is dark.
    let blade = fract(in.uv.x) * 2.0 - 1.0;
    let thin = 0.45 + 0.55 * smoothstep(0.05, 0.45, abs(blade));
    let through = picture.rgb * vec3<f32>(0.10, 0.40, 0.16) * thin * (lamp * (0.10 + 2.4 * against) * (1.0 - in.uv.y * 0.3) + model.custom[6].rgb * 0.45);
    let shine = pow(1.0 - abs(dot(n, view)), 3.0) * 0.10;
    let ring = rings(z);
    // What glows outside the windows goes through it as well, on its own side of the car.
    let neon = mix(model.custom[8].rgb, model.custom[9].rgb, smoothstep(-0.7, 0.7, aside));
    let dyed = neon * (0.10 + 0.30 * thin) * (picture.rgb * vec3<f32>(0.8, 1.1, 0.9) + 0.05);
    return vec4<f32>(leaf * light * (0.45 + 0.75 * thin) + through + dyed + light * shine + ring * leaf * 1.2, 1.0);
}
"#;

/// The constants of the car for the shaders.
fn measures() -> String {
    format!(
        "const HALF: f32 = {HALF_WIDTH:.3};
const FLOOR: f32 = {FLOOR:.3};
const CROWN: f32 = {:.3};
const SILL: f32 = {:.3};
const HEAD: f32 = {:.3};
",
        SPRING + RISE,
        WINDOWS.0,
        WINDOWS.1
    )
}

/// The blades of kelp, in the car's coordinates and full grown. `v` runs down each.
fn kelp() -> MeshData {
    use crate::links::meshkit::hash1;
    use relic::core::Vertex;
    const ALONG: u16 = 9;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for side in [-1.0_f32, 1.0] {
        for strap in 0..12_u32 {
            let z = -3.575 + 0.65 * strap as f32;
            for blade in 0..3_u32 {
                let seed = strap * 7 + blade + if side > 0.0 { 200 } else { 0 };
                let roll = |k: u32| hash1(seed, 900 + k);
                // None hangs before the passenger's face, nor between them and their window.
                let near = side > 0.0 && z.abs() < 1.5;
                let long = if near { 0.10 } else { 0.46 + 0.56 * roll(1) };
                let wide = if near { 0.016 } else { 0.021 + 0.015 * roll(2) };
                let face = Quat::from_rotation_y(roll(3) * std::f32::consts::TAU);
                let lean = face * Vec3::new(0.0, 0.0, 0.10 + 0.12 * roll(4));
                let cell = (roll(5) * 2.999).floor();
                let base = mesh.vertices.len() as u16;
                for j in 0..=ALONG {
                    let k = f32::from(j) / f32::from(ALONG);
                    let twist = Quat::from_rotation_y((roll(6) - 0.5) * 2.2 * k);
                    let across = face * twist * Vec3::X;
                    let middle = Vec3::new(side * 0.52, 2.30 - long * k, z)
                        + lean * (k * (2.0 - k)) * long * 1.4;
                    let normal = across.cross(Vec3::Y);
                    for u in [-1.0_f32, 0.0, 1.0] {
                        let cup = normal * (0.10 * wide * u * u);
                        let ruffle = normal * (0.12 * wide * u * (k * 19.0 + roll(7) * 6.0).sin());
                        let p = middle + across * (u * wide) + cup + ruffle;
                        mesh.vertices.push(Vertex::new(
                            p.to_array(),
                            (normal - across * (u * 0.4)).normalize().to_array(),
                            [cell + (u * 0.5 + 0.5).clamp(0.01, 0.99), k],
                        ));
                    }
                }
                for j in 0..ALONG {
                    for u in 0..2 {
                        let a = base + j * 3 + u;
                        mesh.indices.extend([a, a + 1, a + 3, a + 1, a + 4, a + 3]);
                    }
                }
            }
        }
    }
    mesh
}

/// How far the wet climbs up trousers and wood over the water, metres, and how long it lasts there.
const CLIMBS: f32 = 0.09;
const WET: [(f32, f32); 4] = [(59.5, 0.0), (63.0, 0.62), (81.0, 0.62), (90.0, 0.0)];

/// What the wet looks like from the side: full at the foot, and up to an uneven edge.
fn tidemark() -> Texture2D {
    const WIDE: u32 = 256;
    const HIGH: u32 = 64;
    let mut texels = Vec::with_capacity((WIDE * HIGH * 4) as usize);
    for y in 0..HIGH {
        for x in 0..WIDE {
            let u = x as f32 / WIDE as f32 * std::f32::consts::TAU;
            let high = 1.0 - (y as f32 + 0.5) / HIGH as f32;
            let edge = 0.80
                + 0.07 * (u * 11.0 + (u * 5.0).sin()).sin()
                + 0.05 * (u * 29.0 + 1.3 * (u * 13.0).sin()).sin()
                + 0.03 * (u * 67.0).sin();
            let wet = 1.0 - crate::links::meshkit::smooth(edge - 0.14, edge, high);
            texels.extend([255, 255, 255, (wet * 255.0) as u8]);
        }
    }
    Texture2D::from_rgba8(WIDE, HIGH, texels)
}

/// The water and the kelp.
pub(super) struct Water {
    sheets: [NodeId; LENGTHS + 1],
    kelp: NodeId,
    /// What the water has wetted: hems, shoes and the feet of the benches.
    wet: NodeId,
}

/// What light there is, for shaders that light themselves.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lit {
    /// How bright the lamps are.
    pub lamps: f32,
    /// Everything else that falls into the car, linear.
    pub air: [f32; 3],
    /// What is outside the windows.
    pub outside: [f32; 3],
    /// The light of the neon outside, by the left windows and by the right, and all over.
    pub neon: [Vec3; 2],
    pub thrown: Vec3,
}

impl Water {
    /// Hangs it in the car whose body is `body`. `leaves` is the picture of the kelp.
    pub(super) fn new(scene: &mut Scene, body: NodeId, leaves: TextureId) -> Self {
        let shared = format!("{COMMON_WGSL}{}{SHARED_WGSL}", measures());
        let mut plain = |mesh: Geometry, shader: ShaderMaterial, name: &str| {
            let node = scene.add_mesh_to(
                body,
                Mesh::from_shader(mesh, shader)
                    .with_name(name)
                    .with_cast_shadow(false)
                    .with_receive_shadow(false)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            );
            scene.set_visible(node, false);
            node
        };
        let mut sheet = crate::links::meshkit::Batch::new();
        let (x, z) = (HALF_WIDTH + 0.01, BULKHEAD);
        sheet.quad(
            [
                Vec3::new(-x, 0.0, -z),
                Vec3::new(x, 0.0, -z),
                Vec3::new(x, 0.0, z),
                Vec3::new(-x, 0.0, z),
            ],
            [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            Vec3::Y,
        );
        let sheet = Geometry::custom(sheet.finish().into_iter().next().unwrap_or_default());
        let surface = ShaderMaterial::from_fragment(format!("{shared}{WATER_WGSL}"))
            .transparent()
            .with_depth_write(false);
        let sheets = std::array::from_fn(|_| plain(sheet.clone(), surface.clone(), "late-water"));
        let kelp = plain(
            Geometry::custom(kelp()),
            ShaderMaterial::new(format!("{MODULE_WGSL}{shared}{KELP_WGSL}"))
                .with_texture(0, leaves)
                .with_double_sided(true),
            "late-kelp",
        );
        let wet = register(scene, &tidemark());
        let wet = scene.add_decal(
            Decal::new(wet)
                .with_name("late-wet")
                .with_color([0.004, 0.006, 0.008])
                .with_opacity(0.0)
                // Seen from the side, so that it has one height all round a leg.
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                .with_normal_fade(0.0)
                .with_visible(false),
        );
        scene.graph_mut().set_parent(wet, Some(body));
        Self { sheets, kelp, wet }
    }

    /// How high the water stands over the floor after `ride` seconds.
    pub(super) fn stands(ride: f32) -> f32 {
        along(&WATER, ride)
    }

    /// Moves them on. `ball` is where the ball last touched the water and how long ago.
    pub(super) fn show(
        &self,
        scene: &mut Scene,
        (ride, time): (f32, f32),
        drawn: &Drawn,
        rings: &Rings,
        lit: &Lit,
        ball: (Vec2, f32),
    ) {
        let water = Self::stands(ride);
        let [r, g, b] = lamplight();
        let mut tell = |node: NodeId, ahead: f32, rest: [[f32; 4]; 5]| {
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [time, water, ahead, 0.0];
                shader.uniforms[1] = [r, g, b, lit.lamps * 0.34];
                shader.uniforms[2..5].copy_from_slice(&rings.uniforms());
                shader.uniforms[5..10].copy_from_slice(&rest);
            }
        };
        let air = (Vec3::from(lit.air) + lit.thrown * 0.16)
            .extend(0.0)
            .to_array();
        let [left, right] = lit.neon.map(|light| light.extend(0.0).to_array());
        let [or, og, ob] = lit.outside;
        let drop = [ball.0.x, ball.0.y, ball.1, 0.0];
        for (k, node) in self.sheets.iter().enumerate() {
            tell(
                *node,
                k as f32 * LENGTH,
                [[or, og, ob, 1.0], air, drop, left, right],
            );
        }
        let grown = along(&KELP, ride);
        tell(
            self.kelp,
            0.0,
            [[grown, 0.0, 0.0, 0.0], air, [0.0; 4], left, right],
        );

        for (k, sheet) in self.sheets.iter().enumerate() {
            let place = match k.checked_sub(1).and_then(|k| drawn.berths.get(k)) {
                None => Some(Transform::default()),
                Some(berth) if berth.out > 0.0 => Some(Transform {
                    position: berth.at,
                    rotation: berth.turn,
                    scale: Vec3::new(1.0, 1.0, berth.out),
                    visible: true,
                }),
                Some(_) => None,
            };
            let out = place.is_some();
            let place = place.unwrap_or_default();
            if let Some(transform) = scene.transform_mut(*sheet) {
                *transform = place;
                transform.position.y = FLOOR + water;
                transform.visible = water > -0.02 && out;
            }
        }
        scene.set_visible(self.kelp, grown > 0.0);

        // Cloth stays wet as high as the water has been.
        let (deep, wet) = (Self::stands(ride.min(76.0)).max(0.0), along(&WET, ride));
        let high = (deep + CLIMBS) / 0.8;
        if let Some(decal) = scene.decal_mut(self.wet) {
            decal.opacity = wet;
        }
        if let Some(transform) = scene.transform_mut(self.wet) {
            transform.position = Vec3::Y * (FLOOR + 0.004 + high * 0.5);
            transform.scale = Vec3::new(BULKHEAD * 2.0, high, HALF_WIDTH * 2.6);
            transform.visible = wet > 0.0;
        }
    }
}

/// The posts stand a bay apart and the lamps two: what the shaders count on.
const _: () = assert!(BAY == 1.3 && LENGTH == 7.8);
