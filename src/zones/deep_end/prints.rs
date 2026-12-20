//! August 1988: somebody has climbed out of the long pool, left a pair of sandals standing there,
//! walked over the deck and up the wall, and got into the pool in it. Their feet were wet.

use relic::prelude::*;

use super::kit::Frame;
use super::skin::NOISE_WGSL;
use super::wrong::Upright;
use super::{HALL_X, POOL_X, WATER_Y, sun_dir};
use crate::interact::kit::Parts;

/// Half the size of the card a print is on, and how far it is off the tiles.
const CARD: Vec2 = Vec2::new(0.098, 0.288);
const OFF: f32 = 0.007;

// Wet tiles where a bare foot has been. `uv.x` is the number of the print and how far across its
// card, from a quarter to three quarters; the last number is the wet patch by the pool. Uniform 0
// is the sun, 1 the number of prints on the deck, of those on the wall and half a card's size.
const PRINT_WGSL: &str = r#"
fn egg(p: vec2<f32>, at: vec2<f32>, r: vec2<f32>) -> f32 {
    let q = (p - at) / r;
    return (length(q) - 1.0) * min(r.x, r.y);
}
fn both(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}
fn foot(p: vec2<f32>) -> f32 {
    var d = egg(p, vec2<f32>(0.002, -0.092), vec2<f32>(0.027, 0.033));
    let along = clamp((p.y + 0.085) / 0.125, 0.0, 1.0);
    d = both(d, length(p - vec2<f32>(0.015 + 0.006 * along, -0.085 + 0.125 * along)) - 0.015, 0.018);
    d = both(d, egg(p, vec2<f32>(0.002, 0.046), vec2<f32>(0.043, 0.031)), 0.020);
    d = min(d, egg(p, vec2<f32>(-0.027, 0.101), vec2<f32>(0.0145, 0.018)));
    d = min(d, egg(p, vec2<f32>(-0.004, 0.107), vec2<f32>(0.0095, 0.013)));
    d = min(d, egg(p, vec2<f32>(0.014, 0.101), vec2<f32>(0.0090, 0.012)));
    d = min(d, egg(p, vec2<f32>(0.028, 0.091), vec2<f32>(0.0085, 0.011)));
    return min(d, egg(p, vec2<f32>(0.039, 0.078), vec2<f32>(0.0080, 0.010)));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let which = floor(in.uv.x);
    let size = model.custom[1].zw;
    let deck = model.custom[1].x;
    let count = deck + model.custom[1].y;
    let w = in.world_pos;
    let n = normalize(in.world_normal);
    let grain = noise(w.xz * 60.0 + w.y * 43.0) - 0.5;
    let px = max(length(fwidth(w)), 0.0003);
    var d = 0.0;
    if (which >= count) {
        // Where they stood and dripped.
        let p = (vec2<f32>(fract(in.uv.x), in.uv.y) - 0.5) * 2.0;
        let uneven = 0.55 * noise(w.xz * 5.0) + 0.30 * noise(w.xz * 13.0) + 0.15 * noise(w.xz * 31.0);
        d = (length(p) - 0.10 - 0.95 * uneven) * 0.25;
    } else {
        var p = vec2<f32>((fract(in.uv.x) - 0.5) * 4.0, in.uv.y * 2.0 - 1.0) * size;
        // Left and right by turns, set a little differently each time.
        if (which % 2.0 > 0.5) { p.x = -p.x; }
        p = p / 1.15 - vec2<f32>(0.0, 0.075);
        d = foot(p) + 0.004 * grain + 0.0012 * which * smoothstep(0.3, 0.7, noise(w.xz * 21.0 + w.y * 17.0));
        if (which >= deck) {
            // On the wall it runs.
            for (var i = 0; i < 3; i++) {
                let h = vec2<f32>(hash(vec2<f32>(which, f32(i))), hash(vec2<f32>(f32(i) + 7.0, which)));
                let at = vec2<f32>(-0.022 + 0.024 * f32(i) + 0.008 * h.x, -0.10);
                let long = 0.05 + 0.13 * h.y;
                let down = clamp((at.y - p.y) / long, 0.0, 1.0);
                let run = length(p - vec2<f32>(at.x + 0.002 * sin(p.y * 90.0), at.y - long * down)) - 0.0016 - 0.0022 * down * down;
                d = min(d, run);
            }
        } else {
            // And a few drops beside it.
            let cell = floor(w.xz * 22.0);
            let h = vec2<f32>(hash(cell + 3.0), hash(cell + 17.0));
            let drop = length(w.xz * 22.0 - cell - 0.3 - 0.4 * h) / 22.0 - 0.0075 * h.y;
            d = min(d, drop + 0.02 * step(h.x, 0.62));
        }
    }
    let wet = 1.0 - smoothstep(-0.001 - px * 0.5, 0.0015 + px * 0.5, d);
    if (wet <= 0.0) { discard; }
    // Thick at the edge, where the tiles hold it.
    let rim = exp(-pow((d + 0.003) / 0.0025, 2.0)) * min(1.0, 0.004 / px);
    let eye = normalize(scene.camera_pos.xyz - w);
    let m = normalize(n + 0.03 * vec3<f32>(grain, 0.0, noise(w.zx * 47.0) - 0.5));
    let back = reflect(-eye, m);
    let sheen = 0.06 + 0.94 * pow(1.0 - max(dot(m, eye), 0.0), 4.0);
    let sun = normalize(model.custom[0].xyz);
    let glint = pow(max(dot(back, sun), 0.0), 260.0) * 5.0 + pow(max(dot(back, sun), 0.0), 24.0) * 0.4;
    // On dark bricks it shows by its edge, which catches the light of the roof.
    let film = vec3<f32>(0.016, 0.026, 0.027) + (vec3<f32>(0.42, 0.52, 0.52) * rim + 0.05) * (1.0 - n.y);
    let a = (0.84 + 0.10 * rim) * wet;
    return vec4<f32>(film + vec3<f32>(0.62, 0.74, 0.84) * sheen * 0.55 + vec3<f32>(1.0, 0.94, 0.80) * glint, a);
}
"#;

/// Where the feet came down: on the deck (`x` and how far along the wall) and up the wall.
const DECK: [(f32, f32); 6] = [
    (-3.52, 0.86),
    (-3.86, 1.24),
    (-4.34, 1.32),
    (-4.68, 1.70),
    (-5.18, 1.72),
    (-5.60, 2.02),
];
const WALL: [(f32, f32); 2] = [(1.90, 0.24), (2.08, 0.70)];

/// Seconds from one ring on the pool in the wall to the next.
const BETWEEN: f32 = 4.2;

/// How far the ring that is out at `time` has got, as the scale of the card it is on.
pub(super) fn ring(time: f32) -> f32 {
    (time / BETWEEN + 0.34).fract().max(0.001)
}

/// The prints, the sandals standing at the edge of the pool, and the rings on the pool in the wall,
/// which are the last of them and returned by themselves too, to be moved.
pub(super) fn build(
    scene: &mut Scene,
    shoes: StandardMaterial,
    tiles: Option<TextureId>,
) -> (Vec<NodeId>, NodeId) {
    let wall = Upright::frame();
    let mut cards = Parts::new();
    let mut count = 0.0_f32;
    let mut card = |at: Vec3, toes: Vec3, n: Vec3, half: Vec2, part: f32| {
        let side = toes.cross(n);
        let which = count;
        count += 1.0;
        cards.sheet(1, 1, |u, v| {
            (
                at + side * ((u * 2.0 - 1.0) * half.x) + toes * ((v * 2.0 - 1.0) * half.y),
                [which + 0.5 + (u - 0.5) * part, v],
            )
        });
    };
    let deck = DECK.map(|(x, u)| wall.at(u, 0.0, x + HALL_X));
    // They turn towards the wall on the way.
    let way = (deck[DECK.len() - 1] - deck[0]).normalize_or(Vec3::NEG_X);
    for (k, at) in deck.iter().enumerate() {
        let askew = 0.10 * if k % 2 == 0 { 1.0 } else { -1.0 };
        let toes = Quat::from_rotation_y(askew) * way;
        card(*at + Vec3::Y * OFF, toes, Vec3::Y, CARD, 0.5);
    }
    for (k, (u, v)) in WALL.into_iter().enumerate() {
        let askew = 0.09 * if k % 2 == 0 { -1.0 } else { 1.0 };
        let toes = Quat::from_axis_angle(wall.n, askew) * wall.v;
        card(wall.at(u, v, OFF), toes, wall.n, CARD, 0.5);
    }
    let edge = Frame::floor(OFF - 0.001).at(-POOL_X - 0.30, -wall.at(0.62, 0.0, 0.0).z, 0.0);
    card(edge, Vec3::NEG_Z, Vec3::Y, Vec2::new(0.27, 0.38), 0.98);

    let sun = sun_dir();
    let shader = ShaderMaterial::from_fragment([NOISE_WGSL, PRINT_WGSL].concat())
        .with_uniform(0, [sun.x, sun.y, sun.z, 0.0])
        .with_uniform(1, [DECK.len() as f32, WALL.len() as f32, CARD.x, CARD.y])
        .transparent();
    let prints = scene.add(
        Mesh::from_shader(Geometry::custom(cards.mesh()), shader)
            .with_name("prints-then")
            .with_cast_shadow(false),
    );
    let mut pair = Parts::new();
    let at = wall.at(1.18, 0.001, 0.0).with_x(-3.34);
    super::play::sandals(&mut pair, at, Quat::from_rotation_y(1.32), 0.06);
    let still = crate::interact::spec::Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let sandals = pair.spawn(scene, shoes, "sandals-then", still);
    // Whoever it was has only just gone in: the water up there has not come to rest yet.
    let (u, _) = WALL[WALL.len() - 1];
    let rings =
        super::targets::wall_rings(scene, tiles, &wall, wall.at(u + 0.10, 1.26, WATER_Y), true);
    (vec![prints, sandals, rings], rings)
}
