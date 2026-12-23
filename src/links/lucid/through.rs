//! The ride back, through the whale. Behind her mouth the trough runs on along her inside: gilded ribs
//! stand over it like the arches of a church, her sides are glass with the galaxy in them, and her heart
//! hangs beside the way, a lantern as large as a room. All the light there is comes and goes with it,
//! slowly. Then the ribs close in, and she blows: up through the blowhole on a fountain of stars, over
//! the cloud, and down into the dark of Terminus.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::smooth;
use super::super::rail::Rail;
use super::kit::{Metals, RIDER, add_glass, glass, horn, round};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zone::{Animator, BuildCtx, BuildResult};
use crate::zones::deep_sky::looks::sparks::quads;
use crate::zones::deep_sky::looks::whale::skins::WITHIN_WGSL;
use crate::zones::deep_sky::looks::{hash, puffs, sky, unseen};
use crate::zones::deep_sky::plan::Puff;

/// Where the trough has no roof, as fractions of the ride, and how far along that she goes.
pub const OPEN: (f32, f32) = (0.20, 0.82);
const HER: f32 = 0.655;
/// Where her heart hangs.
const HEART: f32 = 0.43;
/// Between two ribs, and how long one beat of her heart takes.
const APART: f32 = 1.75;
const BEAT: f32 = 6.5;

/// Her inside at `s` metres along the ride: half its width, and how high it is over the ride and under
/// it. It is narrow at her throat, widest at her heart, and closes in to the blowhole.
fn vault(share: f32) -> (f32, f32, f32) {
    let k = ((share - OPEN.0) / (HER - OPEN.0)).clamp(0.0, 1.0);
    let full = (k * PI).sin().max(0.0).powf(0.55);
    let wide = 1.75 + 4.1 * full;
    (wide, 1.9 + 4.9 * full, 1.45 + 1.7 * full)
}

/// A place on her inside, `a` round from straight up.
fn inside(rail: &Rail, s: f32, a: f32, off: f32) -> Vec3 {
    let (at, right, up) = round(rail, s, 0.0);
    let (wide, high, low) = vault(s / rail.length());
    let tall = if a.cos() > 0.0 { high } else { low };
    // Pointed a little at the top, as arches are.
    let point = 1.0 + 0.10 * a.cos().max(0.0).powi(6);
    at + right * (a.sin() * (wide + off)) + up * (a.cos() * (tall + off) * point)
}

/// Her sides from within. `uv` = metres along the ride and turns round from the top. Uniform 0 = (how
/// strongly the heart beats now, where it is, how far along she goes, seconds), 1 = her heart.
const GLASS_WGSL: &str = r#"
const LONG: f32 = 16.0;
@vertex
fn vs_main(v: VertIn) -> VertOut { return shown(v.pos, unpacked(v.normal_oct), v.uv); }
fn point_stars(p: vec2<f32>, few: f32) -> f32 {
    let i = floor(p);
    let h = hash22(i + 0.5);
    let r = length(fract(p) - 0.25 - 0.5 * h);
    let own = hash21(i + 3.3);
    return smoothstep(0.10 * own + 0.02, 0.0, r) * step(few, own);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = in.world_pos - scene.camera_pos.xyz;
    let far = length(away);
    let v = away / max(far, 0.01);
    let n = normalize(in.world_normal);
    let t = model.custom[0].w;
    let beat = model.custom[0].x;
    let s = in.uv.x;
    let a = in.uv.y;
    // The galaxy, some way behind the glass.
    let p = vec3<f32>(a * 9.0, sin(a * 6.283) * 1.5, (s - 34.0) * 0.36);
    let sinks = vec3<f32>(dot(v, normalize(cross(n, vec3<f32>(0.0, 1.0, 0.0)) + 1e-3)), v.y, dot(v, n));
    var c = cosmos(p, sinks, t) * 0.62;
    let q = vec2<f32>(s * 2.6, a * 34.0);
    c += vec3<f32>(0.75, 0.86, 1.0) * point_stars(q + sinks.xy * 0.8, 0.55) * 1.5;
    c += vec3<f32>(1.0, 0.80, 0.55) * point_stars(q * 0.47 + sinks.xy * 1.7 + 9.0, 0.72) * 2.6;
    // Folds of her flesh in the glass, with veins of light that the beat goes along.
    let fold = 0.5 + 0.5 * sin(s * 1.9 + 1.4 * noise2(vec2<f32>(s * 0.7, a * 9.0)) * 3.0);
    let vein = pow(1.0 - abs(noise2(vec2<f32>(s * 0.55 + 3.0, a * 13.0)) * 2.0 - 1.0), 14.0);
    let comes = 0.5 + 0.5 * sin(t * 0.9666 - abs(s - model.custom[0].y) * 0.20);
    c += vec3<f32>(1.0, 0.30, 0.22) * vein * (0.10 + 0.55 * comes * comes);
    c *= 0.72 + 0.28 * fold;
    // The light of her heart, and of the air that is in her.
    let to = model.custom[1].xyz - in.world_pos;
    let d2 = dot(to, to);
    let falls = max(dot(-n * sign(dot(n, v)), to / sqrt(d2)), 0.0) * 0.8 + 0.2;
    c += vec3<f32>(1.0, 0.36, 0.20) * (0.55 + 1.0 * beat) * falls * 9.0 / (14.0 + d2) * (0.35 + 0.65 * fold);
    let rim = pow(1.0 - abs(dot(n, v)), 3.0);
    c += vec3<f32>(0.16, 0.24, 0.55) * rim * 0.55;
    // At the blowhole the glass ends, torn thin.
    let left = model.custom[0].z - s;
    let edge = left - 0.9 * noise2(vec2<f32>(a * 26.0, 2.0)) - 0.2;
    if (edge < 0.0) { discard; }
    c += vec3<f32>(0.45, 0.70, 1.0) * exp(-edge * 5.0) * 0.8;
    return vec4<f32>(c, 1.0);
}
"#;

/// Her ribs and her spine: gilt that shows her heart and the galaxy round it. Uniform 0 = (where her
/// heart is, how strongly it beats), 1 = (the blowhole, how much of the night comes in there).
const GILT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let n = normalize(in.world_normal);
    let r = reflect(-view, n);
    let gold = vec3<f32>(1.0, 0.56, 0.20);
    let worn = 0.72 + 0.28 * noise2(vec2<f32>(in.uv.x * 23.0, in.uv.y * 9.0)) - 0.12 * noise2(in.uv * 61.0);
    let heart = model.custom[0].xyz - in.world_pos;
    let d2 = dot(heart, heart);
    let way = heart / sqrt(d2);
    let much = (0.55 + 0.75 * model.custom[0].w) * 16.0 / (10.0 + d2);
    // What stands round it in the metal: violet above, embers below, and bands of light between.
    let bands = 0.5 + 0.5 * sin(r.y * 7.0 + in.uv.y * 1.3);
    var round = mix(vec3<f32>(0.34, 0.12, 0.10), vec3<f32>(0.30, 0.22, 0.62), smoothstep(-0.6, 0.7, r.y));
    round += vec3<f32>(0.75, 0.42, 0.30) * bands * bands * 0.45;
    var c = gold * round * 0.75;
    c += gold * vec3<f32>(1.0, 0.62, 0.42) * max(dot(n, way), 0.0) * much;
    c += vec3<f32>(1.0, 0.66, 0.40) * pow(max(dot(r, way), 0.0), 22.0) * much * 2.4;
    let out = model.custom[1].xyz - in.world_pos;
    let o2 = dot(out, out);
    c += vec3<f32>(0.55, 0.70, 1.0) * max(dot(n, out / sqrt(o2)), 0.0) * 6.0 / (8.0 + o2);
    c += gold * pow(1.0 - max(dot(n, view), 0.0), 4.0) * 0.30;
    return vec4<f32>(c * worn, 1.0);
}
"#;

/// The stars she blows. `pos` = three numbers of its own. Uniform 0 = (seconds, how high it goes, how
/// wide it is at the top, how large one is), 1 = where it comes from, 2 = the way up, 3 = to the side.
const SPOUT_WGSL: &str = r#"
struct Drop {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) look: vec2<f32>,
};
@vertex
fn vs_main(v: VertIn) -> Drop {
    let how = model.custom[0];
    let life = fract(how.x / 5.2 * (0.8 + 0.4 * v.pos.y) + v.pos.z);
    let a = v.pos.x * 6.2831853;
    // Up fast, slower and slower, then over and down again outside.
    let up = 1.0 - pow(1.0 - min(life * 1.5, 1.0), 2.0) - pow(max(life - 0.45, 0.0), 2.0) * 2.4;
    let wide = 1.45 + how.z * pow(life, 1.5) * (0.35 + 0.65 * v.pos.y);
    let side = model.custom[3].xyz;
    let over = normalize(cross(side, model.custom[2].xyz));
    let p = model.custom[1].xyz + model.custom[2].xyz * (up * how.y * (0.55 + 0.45 * v.pos.y)) + (side * cos(a) + over * sin(a)) * wide;
    let way = normalize(p - scene.camera_pos.xyz);
    let right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    let top = cross(right, way);
    let far = length(p - scene.camera_pos.xyz);
    let own = how.w * (0.3 + 1.4 * pow(fract(v.pos.y * 17.0 + v.pos.x * 5.0), 3.0));
    let size = max(own, far * 0.0035);
    let there = smoothstep(0.0, 0.05, life) * smoothstep(1.0, 0.62, life) * smoothstep(0.35, 1.3, far);
    var out: Drop;
    out.clip_pos = scene.view_proj * vec4<f32>(p + (right * v.uv.x + top * v.uv.y) * size, 1.0);
    out.at = v.uv;
    out.look = vec2<f32>(there * own / size, fract(v.pos.z * 7.7));
    return out;
}
@fragment
fn fs_main(in: Drop) -> @location(0) vec4<f32> {
    let r = length(in.at);
    let edge = max(1.0 - r, 0.0);
    let light = exp(-r * r * 60.0) * 3.2 + exp(-r * 5.0) * 0.5 * edge;
    return vec4<f32>(mix(vec3<f32>(0.45, 0.70, 1.0), vec3<f32>(1.0, 0.72, 0.36), in.look.y) * light * in.look.x, 1.0);
}
"#;

/// Her inside between her throat and the blowhole.
fn hull(rail: &Rail) -> MeshData {
    const ROUND: u16 = 56;
    let length = rail.length();
    let (from, to) = (OPEN.0 * length - 2.2, HER * length + 1.4);
    let steps = ((to - from) / 0.45) as u16;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=steps {
        let s = from + (to - from) * f32::from(i) / f32::from(steps);
        for k in 0..=ROUND {
            let turn = f32::from(k) / f32::from(ROUND);
            let at = |ds: f32, da: f32| inside(rail, s + ds, (turn + da) * TAU, 0.0);
            let out = (at(0.05, 0.0) - at(-0.05, 0.0)).cross(at(0.0, 0.004) - at(0.0, -0.004));
            let n = out.normalize_or(Vec3::Y).to_array();
            (mesh.vertices).push(Vertex::new(at(0.0, 0.0).to_array(), n, [s, turn]));
        }
    }
    let across = ROUND + 1;
    for i in 0..steps {
        for k in 0..ROUND {
            let a = i * across + k;
            let (b, c, d) = (a + 1, a + across, a + across + 1);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    mesh
}

/// One rib and its fellow on the other side, from the keel up to her spine: thick where it hangs, thin
/// where it ends, with a bead of light at its foot.
fn rib(gilt: &mut Parts, beads: &mut Parts, rail: &Rail, s: f32) {
    const PIECES: u32 = 48;
    let (wide, ..) = vault(s / rail.length());
    let stout = 0.060 + 0.022 * wide;
    for side in [-1.0, 1.0] {
        let at = |k: f32| {
            let a = 0.05 + (2.42 - 0.05) * k;
            // They lean back towards her tail as they come down.
            inside(rail, s - 0.55 * (k * 1.9).sin(), side * a, -0.16)
        };
        let line: Vec<Vec3> = (0..=PIECES).map(|i| at(i as f32 / PIECES as f32)).collect();
        // Swollen a little at every joint, like bamboo.
        let thick = |k: f32| {
            stout * (1.0 - 0.74 * k.powf(1.6)) * (1.0 + 0.10 * (k * 11.0 * TAU).cos().max(0.0))
        };
        gilt.add(&horn(&line, 12, thick), Mat4::IDENTITY);
        beads.egg(Vec3::new(0.06, 0.09, 0.06), at(1.0), Quat::IDENTITY);
    }
}

/// Her heart: a lantern of ribbed glass in an iron cage, hung from her spine.
fn heart(scene: &mut Scene, metals: &Metals, rail: &Rail) -> (NodeId, Vec3) {
    let s = HEART * rail.length();
    let (at, right, up) = round(rail, s, 0.0);
    let middle = at + right * 3.45 + up * 2.9;
    let hang = Transform::from_translation(middle).with_rotation(Quat::from_mat3(
        &relic::glam::Mat3::from_cols(right, up, right.cross(up)),
    ));
    // Two chambers that lean on each other, fluted like a pumpkin.
    let lobe = |turn: f32, v: f32, reach: f32| {
        let a = turn * TAU;
        let flute = 1.0 + 0.055 * (a * 9.0).cos().abs();
        let y = (v * PI).cos();
        let r = (v * PI).sin().powf(0.82) * reach * flute * (1.0 - 0.26 * (0.5 - 0.5 * y).powi(2));
        Vec3::new(a.sin() * r, y * reach * 1.22, a.cos() * r)
    };
    let mut lantern = Parts::new();
    for (off, reach) in [
        (Vec3::new(-0.24, 0.05, 0.3), 0.98),
        (Vec3::new(0.22, 0.12, -0.42), 0.80),
    ] {
        lantern.sheet(72, 28, |u, v| (off + lobe(u, v, reach), [u, v]));
    }
    let mut look = glass([1.0, 0.30, 0.14], 0.9).with_double_sided(true);
    look.uniforms[1] = [0.0; 4];
    let mut mesh = unseen(Geometry::custom(lantern.mesh()), look, "her-heart");
    mesh.transform = hang;
    let node = scene.add(mesh);
    let mut cage = Parts::new();
    for k in 0..9 {
        let turn = (k as f32 + 0.5) / 9.0;
        let bar: Vec<Vec3> = (0..=9)
            .map(|j| lobe(turn, 0.03 + 0.94 * j as f32 / 9.0, 1.36))
            .collect();
        cage.bent(&bar, 0.028, 8);
    }
    for (y, r) in [(1.62, 0.20), (0.0, 1.38), (-1.52, 0.18)] {
        cage.ring(Vec3::Y * y, Vec3::Y, r, 0.034);
    }
    // The great vessels, up to her spine and away along it.
    for (k, lean) in [-0.55_f32, 0.0, 0.6].into_iter().enumerate() {
        let k = k as f32;
        let way = [
            Vec3::new(0.0, 1.30, lean * 0.4),
            Vec3::new(-0.3 - 0.2 * k, 2.05, lean),
            Vec3::new(-1.1 - 0.3 * k, 2.75, lean * 2.4),
            Vec3::new(-1.6, 3.05, lean * 5.0),
        ];
        cage.bent(&way, 0.13 - 0.02 * k, 14);
    }
    let pose = Pose3::new(hang.position, hang.rotation);
    cage.spawn(scene, metals.gilt, "heart-cage", pose);
    (node, middle)
}

pub fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
) -> BuildResult<Option<Animator>> {
    let length = rail.length();
    let metals = Metals::new(scene, ctx)?;
    let ends = HER * length;
    let (heart, middle) = heart(scene, &metals, rail);
    let look = ShaderMaterial::new([MODULE_WGSL, COMMON_WGSL, WITHIN_WGSL, GLASS_WGSL].concat())
        .with_double_sided(true)
        .with_uniform(0, [0.0, HEART * length, ends, 0.0])
        .with_uniform(1, middle.extend(0.0).to_array());
    let sides = scene.add(unseen(Geometry::custom(hull(rail)), look, "her-inside"));

    let mut gilt = Parts::new();
    let mut beads = Parts::new();
    let from = OPEN.0 * length + 0.8;
    for i in 0..((ends - 0.6 - from) / APART) as u32 + 1 {
        rib(&mut gilt, &mut beads, rail, from + APART * i as f32);
    }
    // Her spine, over it all: a bone to every half rib, with a wing on either side.
    let mut spine = Parts::new();
    let bones = ((ends - from) / (APART * 0.5)) as u32;
    for i in 0..bones {
        let s = from + APART * 0.5 * i as f32;
        let at = inside(rail, s, 0.0, -0.10);
        let (_, right, up) = round(rail, s, 0.0);
        let turn = Quat::from_rotation_arc(Vec3::Y, rail.tangent(s));
        let neck = [
            (0.0, -0.33),
            (0.20, -0.33),
            (0.155, -0.14),
            (0.15, 0.10),
            (0.205, 0.30),
            (0.0, 0.30),
        ];
        spine.turned(&neck, 18, at, turn);
        for side in [-1.0, 1.0] {
            let tip = at + right * (side * 0.62) + up * 0.05;
            spine.cone(at + right * (side * 0.10), tip, 0.085, 0.030, 10);
        }
    }
    let look = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{GILT_WGSL}"))
        .with_uniform(0, middle.extend(0.0).to_array())
        .with_uniform(1, rail.position(ends).extend(0.0).to_array());
    let bones = [(gilt, "her-ribs"), (spine, "her-spine")]
        .map(|(parts, name)| scene.add(unseen(Geometry::custom(parts.mesh()), look.clone(), name)));
    let beads = add_glass(scene, beads, glass([1.0, 0.55, 0.22], 1.4), "rib-lights");

    // Outside, past the blowhole: the night, the cloud, and what she blows.
    let hole = rail.position(ends);
    let ahead = rail.tangent(ends);
    let past = move |at: Vec3| (at - hole).dot(ahead) > 0.0 && at.distance(hole) < 30.0;
    let mut heavens = {
        let cloud = rail.position(length).y - 4.5;
        sky::Heavens::new(scene, ctx, hole.with_y(cloud))?
    };
    // The tube goes on into a bank of cloud: small ones stand between its far end and the rider.
    let round_cloud = puffs::round();
    let from = rail.position(length * 0.70);
    for (k, (s, beyond, radius)) in [(0.985, 0.0, 2.5), (1.0, 3.6, 2.9), (0.94, 0.0, 1.7)]
        .into_iter()
        .enumerate()
    {
        let end = rail.position(length * s) + rail.tangent(length * s) * beyond;
        let near = (from - end).with_y(0.0).normalize_or(Vec3::X);
        let puff = Puff {
            at: end + near * (radius * 1.6 + 1.2) + Vec3::Y * (0.75 * radius - 0.9 * k as f32),
            radius,
        };
        let look = puffs::vapour(&puff, 40 + k as u32);
        let mut cloud = unseen(round_cloud.clone(), look, "bank");
        cloud.transform = Transform::from_translation(puff.at).with_scale(Vec3::splat(radius));
        scene.add(cloud);
    }
    let spray = quads(2600, |k, corner| {
        let k = k as u32;
        let at = [hash(k, 901), hash(k, 902), hash(k, 903)];
        Vertex::new(at, [0.0, 1.0, 0.0], corner)
    });
    let (_, right, _) = rail.level_frame(ends);
    let look = ShaderMaterial::new(format!("{MODULE_WGSL}{SPOUT_WGSL}"))
        .additive()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(
            1,
            (hole + rail.tangent(ends) * 4.2 - Vec3::Y * 1.6)
                .extend(0.0)
                .to_array(),
        )
        .with_uniform(2, [0.0, 1.0, 0.0, 0.0])
        .with_uniform(3, right.extend(0.0).to_array());
    let spout = scene.add(unseen(Geometry::custom(spray), look, "spout"));

    // Her heart is a light, too: the only one in there that moves, and that slowly.
    let shines = move |much: f32| PointLight::new(middle - Vec3::Y * 0.2, 0xff8a5a, much, 17.0);
    let lamp = scene.add_point_light(shines(9.0));
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        // Two soft swells, the second lower, and a rest.
        let k = (time / BEAT).fract() * TAU;
        let beat = (0.62 * (1.0 - k.cos()) * 0.5 + 0.38 * (1.0 - (2.0 * k - 0.9).cos()) * 0.5)
            .clamp(0.0, 1.0);
        if let Some(shader) = scene.shader_mut(sides) {
            shader.uniforms[0][0] = beat;
            shader.uniforms[0][3] = time;
        }
        if let Some(shader) = scene.shader_mut(heart) {
            shader.uniforms[1][0] = -0.35 + 0.85 * beat;
        }
        for node in bones {
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0][3] = beat;
            }
        }
        if let Some(place) = scene.transform_mut(heart) {
            place.scale = Vec3::splat(0.97 + 0.05 * beat);
        }
        if let Some(shader) = scene.shader_mut(beads) {
            shader.uniforms[1][0] = -0.25 + 0.5 * beat;
        }
        if let Some(light) = scene.point_lights_mut().get_mut(lamp) {
            *light = shines(9.0 + 14.0 * beat);
        }
        if let Some(shader) = scene.shader_mut(spout) {
            shader.uniforms[0] = [time, 9.5, 8.5, 0.12];
        }
        // In her there is only her own light; the moon is outside.
        let at = (scene.transform_mut(rider)).map_or(Vec3::ZERO, |t| t.position);
        let out = smooth(6.5, 1.0, at.distance(hole)).max(f32::from(u8::from(past(at))));
        heavens.light(scene, false);
        heavens.dim(scene, 0.10 + 0.90 * out);
    })))
}
