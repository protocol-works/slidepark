//! A Sunday in August 1988, five minutes after everybody has gone to see something else: the hall
//! as the goggles show it. Gloss paint, a whole ceiling, a floor of wet tiles that mirrors every
//! lamp, towels over the rails, a row of sandals, bags, prints of wet feet, and an ice lolly
//! somebody has let go of. None of it stands nearer to one slide than to the next.

mod towels;

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::air;
use super::geo::{Cut, Sheets, hash};
use super::junk::flip_flop;
use super::paint::{Fresh, Paint};
use super::shell::BASIN;
use super::trough;
use super::visitor::{self, PATCH};
use super::wet::lay;
use super::{BACK, HALF_X, NEAR};
use crate::interact::kit::{self, Parts, plain};
use crate::interact::spec::{Effect, EffectKind, Pose3, Trigger};
use crate::interact::things::{self, Stuff};
use crate::route::MOUTHS;

const STILL: Pose3 = Pose3 {
    position: Vec3::ZERO,
    rotation: Quat::IDENTITY,
};
/// Where the sandals stand: behind the painted boxes, toes to the slides.
const ROW: f32 = -0.42;
/// Where the lolly has been dropped.
const LOLLY: Vec3 = Vec3::new(1.32, 0.0, 0.62);

/// Everything small, by what it is made of.
#[derive(Default)]
struct Things {
    blue: Parts,
    red: Parts,
    yellow: Parts,
    white: Parts,
    wood: Parts,
    canvas: [Parts; 3],
}

impl Things {
    /// Something bright, by number.
    fn bright(&mut self, k: usize) -> &mut Parts {
        match k % 4 {
            0 => &mut self.blue,
            1 => &mut self.red,
            2 => &mut self.yellow,
            _ => &mut self.white,
        }
    }

    /// The sandals of everybody who is in the queue, or was.
    fn sandals(&mut self) {
        let mut x = -7.1;
        for k in 0..19 {
            let r = |salt: u32| hash(k, 5, 880 + salt);
            let size = 0.84 + 0.36 * r(0);
            let yaw = FRAC_PI_2 + (r(1) - 0.5) * 0.35;
            let z = ROW + (r(2) - 0.5) * 0.16;
            let mut pair = Parts::new();
            for side in [1.0, -1.0] {
                let slip = 0.05 * (hash(k, side as i32, 91) - 0.5);
                let at = Vec3::new(slip, 0.002, side * -0.062);
                flip_flop(&mut pair, at, (hash(k, side as i32, 92) - 0.5) * 0.3, side);
            }
            let world = Mat4::from_scale_rotation_translation(
                Vec3::new(size, size * 1.5, size),
                Quat::from_rotation_y(yaw),
                Vec3::new(x, 0.001, z),
            );
            self.bright((r(3) * 3.0) as usize).add(&pair.mesh(), world);
            x += 0.36 + 0.5 * r(4) + if k % 6 == 5 { 0.7 } else { 0.0 };
        }
    }

    /// A round holdall with two handles, full of somebody's things.
    fn bag(&mut self, colour: usize, at: Vec3, yaw: f32, size: f32) {
        let mut body = Parts::new();
        let profile = [
            (0.0, 0.0),
            (0.09, 0.002),
            (0.128, 0.014),
            (0.142, 0.05),
            (0.15, 0.14),
            (0.153, 0.25),
            (0.15, 0.36),
            (0.142, 0.45),
            (0.128, 0.486),
            (0.09, 0.498),
            (0.0, 0.5),
        ];
        let lying = Quat::from_rotation_z(-FRAC_PI_2);
        body.turned(&profile, 26, Vec3::new(-0.25, 0.14, 0.0), lying);
        let mut trim = Parts::new();
        for x in [-0.11, 0.11] {
            let band: Vec<Vec3> = (0..=18)
                .map(|k| {
                    let a = -0.35 + (PI + 0.7) * k as f32 / 18.0;
                    Vec3::new(x, 0.14 + a.sin() * 0.156, a.cos() * 0.156)
                })
                .collect();
            trim.strap(&band, Vec3::X, 0.034, 0.004);
        }
        for side in [-1.0_f32, 1.0] {
            let handle: Vec<Vec3> = (0..=10)
                .map(|k| {
                    let t = k as f32 / 10.0;
                    let up = (t * PI).sin();
                    Vec3::new(
                        -0.11 + 0.22 * t,
                        0.262 + 0.13 * up - 0.06 * up * up * side.max(0.0),
                        side * (0.09 + 0.07 * up),
                    )
                })
                .collect();
            trim.strap(&handle, Vec3::Z, 0.03, 0.005);
        }
        trim.rod(
            Vec3::new(-0.2, 0.294, 0.0),
            Vec3::new(0.2, 0.294, 0.0),
            0.005,
            6,
        );
        // It sags a little under its own weight.
        let world = Mat4::from_scale_rotation_translation(
            Vec3::new(size, size * 0.92, size * 1.06),
            Quat::from_rotation_y(yaw),
            at,
        );
        self.canvas[colour % 3].add(&body.mesh(), world);
        self.white.add(&trim.mesh(), world);
    }

    /// A cool box with its lid on askew and two bottles of squash beside it.
    fn picnic(&mut self, at: Vec3, yaw: f32) {
        let turn = Quat::from_rotation_y(yaw);
        let put = |p: Vec3| at + turn * p;
        self.blue.block(
            Vec3::new(0.42, 0.25, 0.27),
            0.025,
            put(Vec3::Y * 0.125),
            turn,
        );
        let lid = turn * Quat::from_rotation_y(0.07);
        self.white.block(
            Vec3::new(0.45, 0.055, 0.3),
            0.022,
            put(Vec3::Y * 0.275),
            lid,
        );
        let grip = [
            Vec3::new(-0.22, 0.2, 0.15),
            Vec3::new(-0.21, 0.06, 0.168),
            Vec3::new(0.21, 0.06, 0.168),
            Vec3::new(0.22, 0.2, 0.15),
        ];
        self.white.bent(&grip.map(put), 0.009, 8);
        for (k, off) in [Vec3::new(0.32, 0.0, 0.05), Vec3::new(0.41, 0.0, -0.04)]
            .into_iter()
            .enumerate()
        {
            let bottle = [
                (0.0, 0.0),
                (0.031, 0.0),
                (0.034, 0.006),
                (0.034, 0.13),
                (0.028, 0.158),
                (0.013, 0.18),
                (0.0125, 0.2),
            ];
            let parts = if k == 0 {
                &mut self.red
            } else {
                &mut self.yellow
            };
            parts.turned(&bottle, 18, put(off), Quat::IDENTITY);
            let cap = [(0.0, 0.2), (0.0145, 0.2), (0.0145, 0.216), (0.0, 0.218)];
            self.white.turned(&cap, 14, put(off), Quat::IDENTITY);
        }
    }

    /// Swimming rings, stacked for whoever is next.
    fn rings(&mut self, at: Vec3) {
        for k in 0..5 {
            let off = Vec3::new(
                0.05 * (hash(k, 1, 89) - 0.5),
                0.105 + 0.185 * k as f32,
                0.05 * (hash(k, 2, 89) - 0.5),
            );
            let ring = relic::core::torus_mesh(0.34, 0.112, 20, 44);
            let lying = Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), at + off);
            self.bright([1, 0, 2, 3, 1][k as usize]).add(&ring, lying);
        }
    }

    /// The lolly, face down in what has melted off it.
    fn lolly(&mut self) {
        let turn = Quat::from_rotation_y(0.7);
        let put = |p: Vec3| LOLLY + turn * p;
        for (parts, x, long) in [
            (&mut self.red, 0.028, 0.056),
            (&mut self.yellow, -0.018, 0.042),
        ] {
            let body = Vec3::new(long, 0.017, 0.046);
            parts.block(body, 0.008, put(Vec3::new(x, 0.0095, 0.0)), turn);
        }
        let stick = Vec3::new(0.052, 0.0024, 0.0095);
        let at = put(Vec3::new(-0.062, 0.0085, 0.0));
        self.wood.block(stick, 0.001, at, turn);
    }

    fn spawn(self, scene: &mut Scene, stuff: &Stuff) -> Vec<NodeId> {
        let [navy, rust, sand] = self.canvas;
        [
            (navy, stuff.matt(0x2a4a7c), "sunday-canvas"),
            (rust, stuff.matt(0xb4402c), "sunday-canvas"),
            (sand, stuff.matt(0xc79a3c), "sunday-canvas"),
            (self.blue, stuff.plastic(0x1f6fb4), "sunday-blue"),
            (self.red, stuff.plastic(0xd63a2c), "sunday-red"),
            (self.yellow, stuff.plastic(0xf0b822), "sunday-yellow"),
            (self.white, stuff.plastic(0xeeece2), "sunday-white"),
            (self.wood, plain(0xd9bc8c, 0.7, 0.0), "sunday-wood"),
        ]
        .into_iter()
        .map(|(parts, material, name)| {
            let node = parts.spawn(scene, material, name, STILL);
            things::unshadowed(scene, node)
        })
        .collect()
    }
}

/// The ways bare feet have gone in the last few minutes: from the water, along the row, up to the
/// slides and back to the towels; each with the length of a step and the size of the foot.
fn trails() -> Sheets {
    let mut sheet = Sheets::new();
    let mut k = 0;
    let ways: [(&[[f32; 2]], f32, f32); 6] = [
        (
            &[[5.2, 3.4], [3.2, 2.6], [1.9, 1.0], [0.9, -0.1]],
            0.5,
            0.78,
        ),
        (
            &[[5.1, 1.5], [3.4, 0.6], [3.1, -0.9], [3.0, -2.3]],
            0.56,
            0.9,
        ),
        (
            &[[-0.2, 3.1], [-1.2, 1.6], [-2.6, 0.3], [-3.0, -2.3]],
            0.62,
            1.0,
        ),
        (
            &[[-9.2, 3.0], [-7.2, 1.2], [-6.2, -0.6], [-6.0, -2.3]],
            0.52,
            0.8,
        ),
        (
            &[[5.2, 4.8], [2.4, 4.4], [-1.0, 4.9], [-3.6, 6.3]],
            0.6,
            0.96,
        ),
        (
            &[[0.4, -2.3], [1.4, -0.6], [4.4, -0.9], [6.0, -2.3]],
            0.5,
            0.74,
        ),
    ];
    for (way, stride, size) in ways {
        let points = way.iter().map(|[x, z]| Vec3::new(*x, 0.0, *z)).collect();
        let line = CatmullRomCurve::new(points);
        let rough = line.spaced_points(60);
        let long: f32 = rough.windows(2).map(|p| p[0].distance(p[1])).sum();
        let steps = line.spaced_points((long / stride) as u32);
        for pair in steps.windows(2) {
            let along = (pair[1] - pair[0]).normalize_or(Vec3::X);
            let side = along.cross(Vec3::Y) * if k % 2 == 0 { 1.0 } else { -1.0 };
            let at = pair[0] + side * 0.08 * size + Vec3::Y * 0.0105;
            let ahead = (along + side * 0.16).normalize_or(along);
            visitor::tread(&mut sheet, k, at, ahead * PATCH.y * size);
            k += 1;
        }
    }
    sheet
}

/// What everybody has dripped on the tiles.
fn sheen() -> Sheets {
    let mut sheet = Sheets::new();
    let (lo, hi) = BASIN;
    let mut piece = |x0: f32, z0: f32, x1: f32, z1: f32| {
        sheet.flat(
            Vec3::new(x0, 0.009, z1),
            Vec3::X * (x1 - x0),
            Vec3::Z * (z0 - z1),
            Vec2::ZERO,
        );
    };
    piece(-HALF_X, BACK, HALF_X, lo.y - 0.3);
    piece(-HALF_X, lo.y - 0.3, lo.x - 0.3, hi.y + 0.3);
    piece(hi.x + 0.3, lo.y - 0.3, HALF_X, hi.y + 0.3);
    piece(-HALF_X, hi.y + 0.3, HALF_X, NEAR);
    sheet
}

/// The flags, the banner and the board before the tenth slide, which was to open the year after.
fn flags(scene: &mut Scene, paint: &Paint, stuff: &Stuff) -> Vec<NodeId> {
    let corner = |x: f32, z: f32| Vec3::new(x, 2.98, z);
    let strings = [
        (corner(-13.95, 0.6), corner(-4.72, -1.2), 0.22),
        (corner(4.72, -1.2), corner(13.95, 0.6), 0.22),
        (corner(-4.28, 3.6), corner(4.28, 3.6), 0.2),
        (corner(-4.72, 3.6), corner(-13.95, 5.4), 0.24),
    ];
    let mut nodes = things::buntings(scene, stuff, &strings);
    let mut words = Sheets::new();
    const BANNER: Cut = Cut::new(0.0, 1720.0, 2048.0, 320.0);
    let at = Vec3::new(7.5, 2.62, -1.2);
    let size = Vec2::new(4.6, 0.72);
    words.picture(BANNER, at, Vec3::Z, size).picture(
        BANNER,
        at - Vec3::Z * 0.004,
        Vec3::NEG_Z,
        size,
    );
    const SOON: Cut = Cut::new(604.0, 1566.0, 296.0, 150.0);
    words.picture(
        SOON,
        Vec3::new(6.2, 2.1, 3.0),
        Vec3::new(-0.94, 0.0, 0.34),
        Vec2::new(0.9, 0.456),
    );
    nodes.extend(words.spawn(scene, paint.signs.with_double_sided(true), "banner"));
    let mut cords = Parts::new();
    for x in [5.2, 9.8] {
        cords.rod(Vec3::new(x, 2.98, -1.2), Vec3::new(x, 3.3, -1.2), 0.003, 6);
    }
    for z in [-0.14, 0.14] {
        let top = Vec3::new(6.2 + z, 2.3, 3.0 + z * 2.6);
        cords.rod(top, top + Vec3::Y * 1.0, 0.003, 6);
    }
    nodes.push(cords.spawn(scene, paint.steel, "banner-cords", STILL));
    nodes
}

/// What the goggles show that is not there today, and hide that is.
pub(super) fn august(
    scene: &mut Scene,
    effects: &mut Vec<Effect>,
    (paint, fresh, stuff): (&Paint, &Fresh, &Stuff),
    swing: NodeId,
) {
    let both = (Trigger::Now, Trigger::Then);
    let mut repaint = |name: &str, new: StandardMaterial| {
        effects.extend(kit::swap(scene, name, both, |_| new));
    };
    repaint(
        "hall-wall",
        fresh
            .wall
            .with_color_hex(0xe2e3d3)
            .with_clearcoat(0.55, 0.3),
    );
    repaint(
        "hall-dado",
        fresh
            .wall
            .with_color_hex(0x2f95aa)
            .with_clearcoat(0.8, 0.18),
    );
    repaint("hall-floor", fresh.floor);
    repaint("hall-ceiling", fresh.ceiling);
    for name in ["hall-bore", "bore-bend"] {
        repaint(name, fresh.slide(paint.bore(), None));
    }
    let (mended, _) = trough::MENDED;
    for (name, worn) in trough::MENDED_NAMES
        .into_iter()
        .zip([paint.trough(mended), paint.gel(mended)])
    {
        repaint(name, fresh.slide(worn, Some(mended)));
    }
    repaint("hall-grating", paint.steel);
    repaint("junk-rust", stuff.paint(0x8fa09c));
    repaint(
        "hall-coping",
        paint.gel.with_color_hex(0xdfeef0).with_clearcoat(0.8, 0.12),
    );
    for index in 0..MOUTHS {
        repaint(
            trough::TROUGH_NAMES[index],
            fresh.slide(paint.trough(index), Some(index)),
        );
        repaint(
            trough::CASING_NAMES[index],
            fresh.slide(paint.gel(index), Some(index)),
        );
    }
    for (name, state) in [
        ("hall-ceiling-then", Trigger::Then),
        ("hall-bars", Trigger::Now),
        ("hall-stains", Trigger::Now),
        ("hall-puddle", Trigger::Now),
        ("hall-fallen", Trigger::Now),
        ("hall-hanging", Trigger::Now),
        ("hall-bent", Trigger::Now),
        ("hall-cable", Trigger::Now),
        ("ring-cord", Trigger::Then),
    ] {
        effects.extend(kit::only(scene, name, state));
    }
    // The missing tiles are back. The bake never saw them, so they bring their share of light, and
    // it has to show their bars: as bright as it was all over, it left a pale patch without any.
    let mut back = fresh.ceiling.with_emissive(0.094);
    back.emissive_map = fresh.ceiling.albedo_map;
    for node in kit::find(scene, "hall-ceiling-then") {
        if let Some(material) = scene.material_mut(node) {
            *material = back.with_color_hex(0xeff8e8);
        }
    }
    // The tenth slide was to open the year after.
    for (name, colour) in [("tenth-skin", 0xe8506a), ("tenth-lining", 0xf08a98)] {
        for node in kit::find(scene, name) {
            let own = scene.meshes().iter().find(|m| m.node == node);
            let Some((shape, worn)) = own.map(|m| (m.geometry.clone(), m.material)) else {
                continue;
            };
            let new = fresh.slide(worn, None).with_color_hex(colour);
            let mesh = Mesh::new(shape, new).with_name("tenth-new");
            let other = scene.add_mesh_to(swing, mesh);
            effects.push(Effect::new(Trigger::Now, 0.0, EffectKind::Show(node)));
            effects.push(Effect::new(Trigger::Then, 0.0, EffectKind::Show(other)));
        }
    }

    let mut there = flags(scene, paint, stuff);
    let cloth = paint.cloth.with_roughness(0.95).with_double_sided(true);
    there.extend(towels::all().spawn(scene, cloth, "sunday-towels"));
    let opened = trough::OPENED;
    let panel = fresh.slide(paint.gel(opened), Some(opened));
    there.extend(trough::panel().lay(scene, panel, "panel-then"));
    let mut things = Things::default();
    things.sandals();
    // Two heaps of bags, each against a column.
    things.bag(1, Vec3::new(-4.36, 0.0, -0.78), 0.2, 1.0);
    things.bag(0, Vec3::new(-4.86, 0.0, -0.72), -0.5, 0.86);
    things.bag(2, Vec3::new(-4.62, 0.0, -0.4), 0.9, 0.7);
    things.bag(2, Vec3::new(4.18, 0.0, -0.84), -0.25, 0.94);
    things.picnic(Vec3::new(4.7, 0.0, -0.72), 0.25);
    things.bag(0, Vec3::new(-3.0, 0.485, 7.64), 0.15, 0.9);
    things.bag(1, Vec3::new(-3.75, 0.0, 7.2), 0.5, 1.0);
    things.rings(Vec3::new(-4.5, 0.0, 4.2));
    things.lolly();
    there.extend(things.spawn(scene, stuff));
    let wet = air::mirroring_then(SHEEN)
        .with_uniform(0, [LOLLY.x, LOLLY.z, 0.0, 0.0])
        .transparent();
    there.push(lay(scene, sheen(), wet, "sunday-sheen", Vec3::ZERO));
    // All of them a few seconds old.
    let prints = air::mirroring_then(visitor::PRINTS)
        .with_uniform(0, [3.0, 0.0, 50.0, 0.0])
        .transparent();
    there.push(lay(scene, trails(), prints, "sunday-prints", Vec3::ZERO));
    for node in there {
        let show = EffectKind::Show(node);
        effects.push(Effect::new(Trigger::Then, 0.0, show));
    }
}

/// Wet tiles: each lies a little askew, so a lamp in them steps from one to the next, and the
/// joints between them hardly shine. Uniform 0 = (where the lolly lies along X and Z, 0, 0).
const SHEEN: &str = r#"
const TILE: f32 = 0.15;

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos.xz;
    let lump = noise(p * 1.1 + 4.0) * 0.6 + noise(p * 3.3) * 0.3 + noise(p * 11.0) * 0.1;
    // Most of it stands where people come down, and along the edge of the basin.
    let side = abs(p.x - round(p.x / 3.0) * 3.0);
    let landing = smoothstep(1.3, 0.3, length(vec2<f32>(side, (p.y + 1.75) * 0.8)));
    let brim = smoothstep(1.5, 0.2, length(max(abs(p - vec2<f32>(9.3, 3.1)) - vec2<f32>(3.8, 2.4), vec2<f32>(0.0))));
    let much = 0.36 * max(landing, brim) + 0.07;
    let pool = smoothstep(0.64, 0.7, lump + much);
    let damp = smoothstep(0.36, 0.72, lump + much);

    let cell = floor(p / TILE);
    let q = abs(fract(p / TILE) - 0.5) * TILE;
    let wide = fwidth(p.x) + fwidth(p.y);
    let joint = smoothstep(0.069 - wide, 0.072 + wide, max(q.x, q.y)) * clamp(0.02 / max(wide, 1e-4), 0.0, 1.0);
    let askew = (vec2<f32>(hash(cell), hash(cell + 31.0)) - 0.5) * 0.026 * (1.0 - pool);
    let rough = (vec2<f32>(noise(p * 19.0), noise(p * 19.0 + 9.0)) - 0.5) * mix(0.02, 0.006, pool);
    let n = normalize(vec3<f32>(askew.x + rough.x, 1.0, askew.y + rough.y));
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let fresnel = 0.04 + 0.96 * pow(1.0 - clamp(dot(n, view), 0.0, 1.0), 4.6);
    let r = reflect(-view, n);
    let seen = mirrored(in.world_pos, r, mix(0.3, 0.03, pool)) * mix(1.0, 0.62, pool) + glints(in.world_pos, r, mix(0.45, 0.2, pool)) * 1.3;
    var share = fresnel * mix(0.3, 1.0, max(damp * 0.7, pool)) * (1.0 - 0.75 * joint * (1.0 - pool));
    var by = (1.0 - share) * mix(1.0, 0.86, damp) * mix(1.0, 0.9, pool);
    var more = seen * share;

    // What has melted.
    let to = p - model.custom[0].xy;
    let spot = length(to * vec2<f32>(1.0, 1.25)) + (noise(p * 14.0) - 0.5) * 0.05 + (noise(p * 37.0) - 0.5) * 0.014;
    let syrup = smoothstep(0.088, 0.08, spot);
    if (syrup > 0.0) {
        let light = relic_probe_light(in.world_pos, vec3<f32>(0.0, 1.0, 0.0));
        let thick = smoothstep(0.088, 0.03, spot);
        by = mix(by, 0.25, syrup);
        more = mix(more, light * mix(vec3<f32>(0.5, 0.13, 0.1), vec3<f32>(0.46, 0.05, 0.04), thick) + seen * fresnel * 1.4, syrup);
    }
    return over(by, more, vec3<f32>(0.0));
}
"#;
