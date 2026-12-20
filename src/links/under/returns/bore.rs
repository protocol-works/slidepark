//! Stretches of tube that are lined with something a tube is not: the Cistern's brick, the Deep
//! End's white tiles; and the lamps on their walls.

use relic::prelude::*;

use super::stream::Stream;
use super::stretch::{Finish, PLACE_WGSL, Stretch, WALL_LAMPS_WGSL, clear, fixture, put, reline};
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// The lamps of the brick bore, behind wire, and of the tiled one, as pools have them: their
/// colour and the metres between two.
pub(super) const CAGED: [f32; 4] = [1.12, 0.78, 0.42, 5.4];
pub(super) const ROUND: [f32; 4] = [1.78, 1.90, 1.76, 5.4];
/// Where the first of them is, and how far round from the bottom; as in the shader.
const FIRST_LAMP: f32 = 2.4;
const LAMP_PHI: f32 = 2.15;

/// Glossy things mirror the lamps, as far as their roughness lets them.
pub(super) const GLINTS_WGSL: &str = r#"
fn glints(at: vec3<f32>, n: vec3<f32>, to_eye: vec3<f32>, sharp: f32) -> vec3<f32> {
    let s = dot(at - model.custom[1].xyz, model.custom[2].xyz);
    let near = floor((s - FIRST_LAMP) / model.custom[4].w + 0.5);
    var sum = 0.0;
    for (var i = -1; i <= 2; i++) {
        let k = near + f32(i);
        if (k < 0.0 || k >= lamp_count()) { continue; }
        let way = lamp(k) - at;
        let h = normalize(normalize(way) + to_eye);
        sum += pow(max(dot(n, h), 0.0), sharp) / (1.0 + dot(way, way) * 0.35);
    }
    return model.custom[4].rgb * sum;
}
// The relief of a picture as a tilt, in the tube's own directions.
fn tilted(inward: vec3<f32>, slope: vec2<f32>) -> vec3<f32> {
    let a = model.custom[2].xyz;
    return normalize(inward - a * slope.x - cross(inward, a) * slope.y);
}
"#;

/// Wet engineering brick, its courses running along the bore. Textures 0, 1 = its colour and
/// height; uniforms 6, 7 = the [`Stream`] over it.
const BRICK_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let here = place(in.world_pos);
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let around = here.phi / 6.2831853;
    let uv = vec2<f32>(here.s / 2.67, around * 2.0);
    let e = 0.0011;
    let h = textureSample(tex1, tex_sampler, uv).r;
    let slope = vec2<f32>(textureSample(tex1, tex_sampler, uv + vec2<f32>(e, 0.0)).r - h,
                          textureSample(tex1, tex_sampler, uv + vec2<f32>(0.0, e)).r - h) * 1.5;
    var albedo = textureSample(tex0, tex_sampler, uv).rgb;
    // Redder than in the dark of the Cistern, and each stretch of it a little different.
    let turned = vec2<f32>(here.s + 1.3 * sin(here.phi), 1.3 * cos(here.phi));
    let patches = noise2(turned * 0.9 + 3.0) * 0.55 + noise2(turned.yx * 2.7 + here.phi) * 0.45;
    albedo = albedo * mix(vec3<f32>(1.55, 1.45, 1.35), vec3<f32>(2.35, 1.80, 1.50), smoothstep(0.32, 0.62, patches)) * (0.74 + 0.5 * patches);
    // Lime out of the joints, weed by the water, and where it is wet.
    let lime = smoothstep(0.58, 0.78, noise2(turned * 1.7 + 11.0) * 0.6 + noise2(vec2<f32>(here.s * 15.0, here.phi * 13.0)) * 0.4);
    albedo = mix(albedo, vec3<f32>(0.46, 0.43, 0.36), lime * (0.20 + 0.50 * smoothstep(0.55, 0.25, h)));
    let off = abs(from_stream(here.s, here.phi));
    let ragged = 0.42 + 0.22 * noise2(vec2<f32>(here.s * 1.7, 4.0)) + 0.10 * noise2(vec2<f32>(here.s * 13.0, here.phi * 9.0));
    let wet = smoothstep(ragged + 0.10, ragged - 0.04, off);
    let weed = smoothstep(ragged + 0.42, ragged, off) * smoothstep(0.40, 0.62, noise2(vec2<f32>(here.s * 6.0, here.phi * 8.0)));
    albedo = mix(albedo, vec3<f32>(0.055, 0.095, 0.030), weed * 0.55);
    albedo *= mix(1.0, 0.42, wet);
    let n = tilted(here.inward, slope * mix(5.5, 2.6, wet));
    albedo = mix(vec3<f32>(dot(albedo, vec3<f32>(0.3, 0.6, 0.1))), albedo, 0.84);
    var color = albedo * light_at(in.world_pos, n) * 1.25;
    color += glints(in.world_pos, n, to_eye, mix(9.0, 70.0, wet)) * mix(0.025, 0.42, wet);
    let edge = pow(1.0 - max(dot(n, to_eye), 0.0), 4.0);
    color += light_at(in.world_pos, reflect(-to_eye, n)) * edge * mix(0.06, 0.42, wet);
    return vec4<f32>(color, 1.0);
}
"#;

/// White glazed tiles a hand wide, with a lane line down the bottom and a band at either end,
/// under moving light. Nothing is read from a picture: the bond, the glaze and its cracks are
/// laid out round the bore so that it closes.
const TILES_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let here = place(in.world_pos);
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let size = 6.2831853 * model.custom[3].w / 52.0;
    // Counted from the lane line, whose middle tile is under the rider.
    let q = vec2<f32>(here.s / size, here.phi / 6.2831853 * 52.0 + 0.5);
    var cell = floor(q);
    cell.y -= 52.0 * floor((cell.y + 26.0) / 52.0);
    let f = fract(q) - 0.5;
    let own = hash22(cell + 50.0);
    let d = 0.5 - max(abs(f.x), abs(f.y));
    let pixel = max(fwidth(q.x), fwidth(q.y));
    let grout = 1.0 - smoothstep(0.010, 0.018 + pixel, d);
    let across = min(abs(cell.y), 52.0 - abs(cell.y));
    let from_end = min(here.s, model.custom[2].w - here.s) / size;
    let lane = step(across, 1.5) * step(6.0, from_end);
    let band = step(2.0, from_end) * step(from_end, 4.0) + lane;
    let white = vec3<f32>(0.75, 0.79, 0.73) * (0.91 + 0.13 * own.x);
    var albedo = mix(white, vec3<f32>(0.014, 0.050, 0.115) * (0.7 + 0.7 * own.y), min(band, 1.0));
    // The glaze has crazed, and here and there a tile has been replaced by the wrong white.
    let craze = cells(q * 5.3 + own * 3.0, 0.0);
    albedo *= 1.0 - 0.10 * smoothstep(0.06, 0.0, craze) * (1.0 - min(band, 1.0)) * smoothstep(0.02, 0.005, pixel * 0.2);
    albedo = mix(albedo, albedo * vec3<f32>(1.06, 0.98, 0.80), step(0.965, own.y));
    let lost = step(0.996, own.x) * (1.0 - min(band, 1.0));
    let dirt = smoothstep(0.45, 0.8, noise2(q * vec2<f32>(0.23, 0.31)) * 0.65 + noise2(q * 1.7) * 0.35);
    let floor_side = smoothstep(1.2, 0.5, abs(here.phi));
    albedo *= 1.0 - 0.20 * dirt - 0.08 * floor_side;
    let mortar = vec3<f32>(0.33, 0.33, 0.28) * (0.7 + 0.5 * noise2(q * 9.0));
    albedo = mix(albedo, mortar, max(grout, lost * 0.9));
    // Each tile sits a little out of true, pillowed at its edges.
    let pillow = smoothstep(0.09, 0.0, d) * (1.0 - grout);
    let lean = (own - 0.5) * 0.045 + sign(f) * step(vec2<f32>(0.5 - d - 0.001), abs(f)) * pillow * 0.42;
    let n = tilted(here.inward, -lean * (1.0 - max(grout, lost)));
    let glazed = 1.0 - max(grout, lost);
    var color = albedo * light_at(in.world_pos, n);
    // The stream throws the light back up the walls.
    let thrown = cos(here.phi) * 0.4 + 0.6;
    let threads = net(vec2<f32>(here.s * 1.5 + t * 0.35, here.phi * 1.4 + t * 0.12), t * 1.1);
    color += albedo * model.custom[4].rgb * threads * 0.20 * thrown;
    color += glints(in.world_pos, n, to_eye, 160.0) * 0.55 * glazed + glints(in.world_pos, n, to_eye, 14.0) * 0.035;
    // What is over there shows in it: the wall across, its lamps, the dark line.
    let r = reflect(-to_eye, n);
    let edge = pow(1.0 - max(dot(n, to_eye), 0.0), 5.0);
    color += light_at(in.world_pos, r) * (0.02 + 0.40 * edge) * glazed * (1.0 - 0.5 * dirt);
    return vec4<f32>(color, 1.0);
}
"#;

/// The rim of a lamp and what else is of metal, its glass, and its cage, about the middle of its
/// foot, standing along `+Y`.
fn lamp(caged: bool) -> (Parts, Parts) {
    let (mut metal, mut glass) = (Parts::new(), Parts::new());
    let way = Quat::IDENTITY;
    if caged {
        metal.turned(
            &[
                (0.0, 0.0),
                (0.098, 0.0),
                (0.100, 0.012),
                (0.092, 0.024),
                (0.072, 0.028),
                (0.070, 0.016),
            ],
            28,
            Vec3::ZERO,
            way,
        );
        glass.turned(
            &[
                (0.064, 0.014),
                (0.064, 0.045),
                (0.054, 0.070),
                (0.032, 0.085),
                (0.0, 0.090),
            ],
            24,
            Vec3::ZERO,
            way,
        );
        for k in 0..4 {
            let turn = Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_4);
            let points = [
                (0.080, 0.026),
                (0.078, 0.060),
                (0.058, 0.090),
                (0.0, 0.102),
                (-0.058, 0.090),
                (-0.078, 0.060),
                (-0.080, 0.026),
            ]
            .map(|(x, y)| turn * Vec3::new(x, y, 0.0));
            metal.bent(&points, 0.0028, 6);
        }
        metal.ring(Vec3::Y * 0.062, Vec3::Y, 0.078, 0.0028);
    } else {
        metal.turned(
            &[
                (0.112, 0.0),
                (0.150, 0.0),
                (0.152, 0.008),
                (0.146, 0.018),
                (0.132, 0.022),
                (0.118, 0.018),
                (0.112, 0.006),
            ],
            40,
            Vec3::ZERO,
            way,
        );
        for k in 0..6 {
            let turn = Quat::from_rotation_y(k as f32 * std::f32::consts::FRAC_PI_3);
            metal.egg(
                Vec3::new(0.008, 0.004, 0.008),
                turn * Vec3::new(0.134, 0.021, 0.0),
                way,
            );
        }
        glass.turned(
            &[(0.114, 0.006), (0.090, 0.016), (0.050, 0.022), (0.0, 0.024)],
            32,
            Vec3::ZERO,
            way,
        );
    }
    (metal, glass)
}

/// Puts lamps on the walls of `stretch`, where its light comes from.
fn light(scene: &mut Scene, stretch: &Stretch, colour: [f32; 4]) {
    let caged = colour == CAGED;
    let (metal, glass) = lamp(caged);
    let (metal, glass) = (metal.mesh(), glass.mesh());
    let (mut metals, mut glasses) = (Parts::new(), Parts::new());
    let count = ((stretch.length - FIRST_LAMP) / colour[3]).floor() as u32 + 1;
    for k in 0..count {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let phi = side * LAMP_PHI;
        let foot = stretch.spot(
            FIRST_LAMP + k as f32 * colour[3],
            phi,
            stretch.radius - 0.002,
        );
        let stands = Mat4::from_rotation_translation(
            Quat::from_rotation_arc(Vec3::Y, -stretch.out(phi)),
            foot,
        );
        metals.add(&metal, stands);
        glasses.add(&glass, stands);
        if caged {
            // Its conduit comes along the wall from the end of the stretch.
            let pipe = |s: f32| stretch.spot(s, phi + side * 0.16, stretch.radius - 0.014);
            let s = FIRST_LAMP + k as f32 * colour[3];
            metals.bent(
                &[
                    foot - stretch.out(phi) * 0.012,
                    stretch.spot(s, phi + side * 0.12, stretch.radius - 0.014),
                    pipe(s + 0.10),
                    pipe(s + 0.5),
                ],
                0.010,
                8,
            );
            metals.rod(pipe(s + 0.5), pipe(stretch.length - 0.15), 0.010, 8);
            let mut clip = s + 1.0;
            while clip < stretch.length - 0.4 {
                metals.ring(pipe(clip), stretch.along, 0.011, 0.004);
                clip += 1.0;
            }
        }
    }
    let lights = (WALL_LAMPS_WGSL, colour);
    let rim = if caged { 0x6f746a } else { 0xb9bcb4 };
    put(
        scene,
        metals.mesh(),
        fixture(
            stretch,
            lights,
            rim,
            Finish::Steel(if caged { 0.55 } else { 0.3 }),
        ),
        "bore-lamps",
    );
    let glow = if caged { 0xffd29a } else { 0xf2fff4 };
    put(
        scene,
        glasses.mesh(),
        fixture(
            stretch,
            lights,
            glow,
            Finish::Glowing(if caged { 1.5 } else { 1.25 }),
        ),
        "bore-lamps",
    );
}

/// Lines `stretch` with the Cistern's brick, wet along `stream`, and lights it. Returns the
/// picture of the brick.
pub(super) fn brick(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    stretch: &Stretch,
    stream: &Stream,
) -> BuildResult<TextureId> {
    let albedo = ctx
        .assets
        .texture("cistern/brick_albedo.jpg", TexKind::Color)?;
    let height = ctx
        .assets
        .texture("cistern/brick_height.jpg", TexKind::Data)?;
    let text = format!(
        "{COMMON_WGSL}{PLACE_WGSL}{WALL_LAMPS_WGSL}{GLINTS_WGSL}{}{BRICK_WGSL}",
        super::stream::PATH_WGSL
    );
    let [a, b] = stream.uniforms();
    let picture = register(scene, &albedo);
    let walls = stretch
        .tell(ShaderMaterial::from_fragment(text))
        .with_uniform(4, CAGED)
        .with_uniform(6, a)
        .with_uniform(7, b)
        .with_texture(0, picture)
        .with_texture(1, register(scene, &height))
        .with_double_sided(true);
    strip(scene, rail, stretch);
    reline(scene, rail, stretch, &walls);
    light(scene, stretch, CAGED);
    Ok(picture)
}

/// Lines `stretch` with white tiles and lights it.
pub(super) fn tiles(scene: &mut Scene, rail: &Rail, stretch: &Stretch) {
    let text = format!("{COMMON_WGSL}{PLACE_WGSL}{WALL_LAMPS_WGSL}{GLINTS_WGSL}{TILES_WGSL}");
    let walls = stretch
        .tell(ShaderMaterial::from_fragment(text))
        .with_uniform(4, ROUND)
        .with_double_sided(true);
    strip(scene, rail, stretch);
    reline(scene, rail, stretch, &walls);
    light(scene, stretch, ROUND);
}

/// Takes out the ribs, the seams and their bolts.
fn strip(scene: &mut Scene, rail: &Rail, stretch: &Stretch) {
    let fittings = ["tube-ribs", "tube-trim", "tube-heads"];
    clear(scene, rail, stretch, &fittings, |_| false);
}
