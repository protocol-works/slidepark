//! The loose things as they are today: gone soft and chalky where the sun gets at them, with a
//! line where they lay in the water, dirt in their seams and half their print rubbed off. They
//! take the place of those of 1988, part by part, and share one painted sheet.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::Mats;
use super::duck::{self, Colours, duck};
use super::gear;
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Item, Pose3, Trigger};

/// The sheet is this many pixels square.
const SHEET: f32 = 2048.0;
/// A patch that closes on itself goes on for another twelfth of a turn.
const TURN: f32 = 12.0 / 13.0;

/// A patch of the sheet: its left upper corner and its size, in pixels.
#[derive(Clone, Copy)]
pub(super) struct Patch(f32, f32, f32, f32);

const TORPEDO: Patch = Patch(0.0, 0.0, 1024.0, 256.0);
const FIN: Patch = Patch(0.0, 256.0, 512.0, 256.0);
const LAYERS: Patch = Patch(512.0, 256.0, 512.0, 256.0);
const POLO: Patch = Patch(1024.0, 0.0, 1024.0, 512.0);
const RING: Patch = Patch(0.0, 512.0, 2048.0, 256.0);
const BUOY: Patch = Patch(0.0, 768.0, 2048.0, 256.0);
const TUBE: Patch = Patch(0.0, 1024.0, 2048.0, 192.0);
const PLAYBALL: Patch = Patch(0.0, 1216.0, 640.0, 320.0);
const LABEL: Patch = Patch(640.0, 1216.0, 512.0, 160.0);
const BED: Patch = Patch(0.0, 1536.0, 1024.0, 512.0);
const BOARDS: [Patch; 2] = [
    Patch(1024.0, 1632.0, 288.0, 416.0),
    Patch(1312.0, 1632.0, 288.0, 416.0),
];
const FLOAT: Patch = Patch(1600.0, 1632.0, 256.0, 256.0);

/// Places of one colour, the old one beside the clean.
const WHITE: Patch = Patch(1928.0, 1644.0, 52.0, 52.0);
const BLACK: Patch = Patch(1928.0, 1708.0, 52.0, 52.0);
const YELLOW: Patch = Patch(1864.0, 1836.0, 52.0, 52.0);
const PINK: Patch = Patch(1928.0, 1836.0, 52.0, 52.0);
const RUBBER: Patch = Patch(1864.0, 1900.0, 52.0, 52.0);
const ORANGE: Patch = Patch(1928.0, 1772.0, 52.0, 52.0);
const TIN: Patch = Patch(706.0, 1262.0, 14.0, 30.0);

/// The colours of a duck today, in 1988, and of one out of the mosaic.
pub(super) const DUCK_NOW: Colours = Colours {
    skin: Patch(1152.0, 1216.0, 416.0, 416.0),
    beak: ORANGE,
    white: WHITE,
    black: BLACK,
};
pub(super) const DUCK_THEN: Colours = Colours {
    skin: Patch(1568.0, 1216.0, 416.0, 416.0),
    beak: Patch(1864.0, 1772.0, 52.0, 52.0),
    white: Patch(1864.0, 1644.0, 52.0, 52.0),
    black: Patch(1864.0, 1708.0, 52.0, 52.0),
};
pub(super) const DUCK_STONE: Colours = Colours {
    beak: ORANGE,
    ..DUCK_THEN
};

impl Patch {
    /// The texture coordinates at `(u, v)` of it, both from 0 to 1.
    pub(super) fn at(self, u: f32, v: f32) -> [f32; 2] {
        // Not up to its edge, where the next one shows.
        let inside = |k: f32, long: f32| (k * long).clamp(1.0, long - 1.0);
        [
            (self.0 + inside(u, self.2)) / SHEET,
            (self.1 + inside(v, self.3)) / SHEET,
        ]
    }
}

/// `parts` with texture coordinates from where each vertex is.
fn mapped(parts: Parts, place: impl Fn(Vec3) -> [f32; 2]) -> MeshData {
    let mut mesh = parts.mesh();
    for vertex in &mut mesh.vertices {
        vertex.uv = place(Vec3::from(vertex.pos));
    }
    mesh
}

/// `parts` all in the colour of `patch`.
fn dyed(parts: Parts, patch: Patch) -> MeshData {
    mapped(parts, |p| {
        let k = (p.x * 31.0 + p.y * 17.0).sin() * 0.5 + 0.5;
        patch.at(k, (p.z * 29.0 + p.y * 23.0).sin() * 0.5 + 0.5)
    })
}

/// A number from 0 to 1 that rises smoothly from `a` to `b`.
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// A ball whose skin is `radius` times `shape` away from its middle, under a patch that has its
/// longitudes across and its latitudes down.
fn ball(
    radius: f32,
    (across, down): (u32, u32),
    patch: Patch,
    shape: impl Fn(Vec3, f32) -> f32,
) -> Parts {
    let mut parts = Parts::new();
    parts.sheet(across, down, |u, v| {
        let (a, b) = (u * TAU, (0.003 + 0.994 * v) * PI);
        let n = Vec3::new(b.sin() * a.cos(), b.cos(), b.sin() * a.sin());
        // Seen from outside the longitudes run from right to left.
        (n * radius * shape(n, u), patch.at((1.0 - u) * TURN, v))
    });
    parts
}

/// A ring lying flat, `radius` to the middle of a tube of `tube` times `shape`, under a patch that
/// runs round it and has the inside of the ring at its upper and lower edge.
fn hoop(
    radius: f32,
    tube: f32,
    around: u32,
    patch: Patch,
    shape: impl Fn(f32, f32) -> f32,
) -> Parts {
    let mut parts = Parts::new();
    parts.sheet(around, 18, |u, v| {
        let (a, b) = (u * TAU, PI * (1.0 - 2.0 * v));
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let n = out * b.cos() + Vec3::Y * b.sin();
        (
            out * radius + n * tube * shape(a, b),
            patch.at(u * TURN, (1.0 - v) * TURN),
        )
    });
    parts
}

/// A valve with its stopper, standing at `at`.
fn valve(at: Vec3, turn: Quat) -> Parts {
    let mut parts = Parts::new();
    parts.turned(
        &[
            (0.0, 0.0),
            (0.013, 0.0),
            (0.012, 0.0025),
            (0.0075, 0.004),
            (0.006, 0.013),
            (0.0075, 0.0145),
            (0.0065, 0.018),
            (0.0, 0.0185),
        ],
        12,
        at,
        turn,
    );
    parts
}

/// The swimming ring: slack, with a fold or two where it buckles, and puckers along its weld.
pub(super) fn swim_ring() -> Parts {
    let (radius, tube) = (0.34, 0.115);
    let mut parts = hoop(radius, tube, 110, RING, |a, b| {
        let inner = smooth(0.2, -1.0, b.cos());
        let pucker = 1.0 - 0.055 * inner * (a * 23.0 + 0.7 * (a * 5.0).sin()).sin().powi(2);
        let slack = 1.0 - 0.06 * smooth(0.0, 1.0, (a - 0.9).cos()) * smooth(0.2, 1.0, b.sin());
        let buckle: f32 = [1.1_f32, 3.9]
            .iter()
            .map(|at| {
                let off = (a - at) * radius / 0.018;
                0.085 * (-off * off).exp() * smooth(-0.6, 0.6, b.sin() - 0.4 * b.cos())
            })
            .sum();
        pucker * slack - buckle
    });
    let mut weld = Parts::new();
    weld.ring(Vec3::ZERO, Vec3::Y, radius - tube + 0.004, 0.004);
    parts.add(&dyed(weld, WHITE), Mat4::IDENTITY);
    let plug = valve(Vec3::new(radius, tube * 0.955, 0.0), Quat::IDENTITY);
    parts.add(&dyed(plug, WHITE), Mat4::IDENTITY);
    parts
}

/// The foam boards: bites out of the rim, dents, and their corners gone round. Their skins are a
/// sheet of their own, [`super::Mats::foam`].
pub(super) fn kickboard(which: usize) -> Parts {
    const AROUND: usize = 112;
    /// What one board's half of the sheet covers, in metres: its face and some of its side.
    const COVERS: Vec2 = Vec2::new(0.32, 0.47);
    /// The way over the rounded edge and down to the middle of the side.
    const SIDE: f32 = 0.023;
    const HALF: Vec3 = Vec3::new(0.145, 0.017, 0.22);
    // How far the rim is from the middle at the angle `a`: straight sides, a round head.
    let rim = |a: f32| {
        let way = Vec2::new(a.cos(), a.sin());
        let mut far = 0.0;
        for step in 1..=540 {
            let r = step as f32 * 0.0005;
            let p = way * r;
            let head = (p - Vec2::new(0.0, -0.075)).length() < 0.145;
            let round = (Vec2::new(p.x.abs(), p.y) - Vec2::new(0.117, 0.182)).max(Vec2::ZERO);
            let tail = p.y > -0.075 && p.x.abs() < 0.145 && p.y < 0.21 && round.length() < 0.028;
            if head || tail {
                far = r;
            }
        }
        let bite: f32 = [
            (0.75_f32, 0.014_f32, 0.10_f32),
            (2.6, 0.009, 0.08),
            (4.4, 0.007, 0.12),
            (5.9, 0.011, 0.075),
        ]
        .iter()
        .map(|(at, deep, wide)| deep * (-((a - at) / wide).powi(2)).exp())
        .sum();
        far - bite
    };
    let edge: Vec<f32> = (0..=AROUND)
        .map(|k| rim(TAU * k as f32 / AROUND as f32))
        .collect();
    let mut parts = Parts::new();
    parts.sheet(AROUND as u32, 10, |u, v| {
        let x = (u * AROUND as f32).min(AROUND as f32 - 0.001);
        let (i, f) = (x as usize, x.fract());
        let far = edge[i] + (edge[i + 1] - edge[i]) * f;
        // Over the top from the middle, round the rim and back below.
        let s = 1.0 - (2.0 * v - 1.0).abs();
        let up = if v < 0.5 { 1.0 } else { -1.0 };
        // Two steps over the flat of it and three over the edge.
        let s = (s * 1.8).min(0.72 + (s - 0.4).max(0.0) * 0.467);
        let flat = (s / 0.72).min(1.0);
        let over = smooth(0.72, 1.0, s);
        let r = (far - 0.012) * flat + 0.012 * (over * PI * 0.5).sin();
        let a = u * TAU;
        let p = Vec2::new(a.cos(), a.sin()) * r.max(0.0005);
        let dent = 0.0022 * (p.x * 41.0 + 1.0).sin() * (p.y * 33.0).sin() * (1.0 - over);
        let y = up * HALF.y * (over * PI * 0.5).cos().max(0.0) + dent;
        // The skin goes on over the edge and down the side.
        let on = Vec2::new(a.cos(), a.sin()) * ((far - 0.012) * flat + SIDE * over) / COVERS + 0.5;
        let half = if which.is_multiple_of(2) { 0.0 } else { 0.5 };
        (
            Vec3::new(p.x, y, p.y),
            [half + 0.5 * on.x.clamp(0.004, 0.996), on.y],
        )
    });
    parts
}

/// The bottle's label, what is left of it, and its rusty cap.
fn label() -> Parts {
    const R: f32 = 0.0355;
    let mut parts = Parts::new();
    parts.sheet(32, 1, |u, v| {
        let a = u * TAU;
        (
            Vec3::new(a.cos() * R, -0.008 - 0.062 * v, a.sin() * R),
            LABEL.at((1.0 - u) * TURN, v),
        )
    });
    let mut cap = Parts::new();
    cap.turned(
        &[
            (0.0158, 0.1085),
            (0.0172, 0.109),
            (0.0166, 0.1195),
            (0.0145, 0.1225),
            (0.0, 0.1235),
        ],
        21,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    parts.add(&dyed(cap, TIN), Mat4::IDENTITY);
    parts
}

/// Puts today's things in the place of those of 1988 among `items`, and says when each is there.
pub(super) fn dress(scene: &mut Scene, mats: &Mats, items: &mut [Item]) -> Vec<Effect> {
    let mut effects = Vec::new();
    let (mut ducks, mut rings) = (0, 0);
    for item in items {
        // The new part, its colour, and how many of the old ones it stands in for.
        let (new, tint, name, old) = match item.name {
            "water polo ball" => {
                let round = ball(0.109, (40, 22), POLO, |_, _| 1.0);
                (round, 0xffffff, "polo-old", 2)
            }
            "playball" => {
                let round = ball(0.115, (36, 20), PLAYBALL, |_, _| 1.0);
                (round, 0xffffff, "playball-old", 1)
            }
            "pull buoy" => {
                let [outer, core] = gear::pull_buoy();
                let mut buoy = Parts::new();
                buoy.add(&laid(outer, LAYERS, Vec2::new(0.24, 0.24)), Mat4::IDENTITY);
                buoy.add(&dyed(core, WHITE), Mat4::IDENTITY);
                (buoy, 0xffffff, "pull-buoy-old", 2)
            }
            "torpedo buoy" => {
                let [shell, grips] = gear::torpedo();
                let mut buoy = Parts::new();
                let round = mapped(shell, |p| {
                    let a = p.y.atan2(p.x) / TAU + 0.5;
                    TORPEDO.at(p.z / 0.68 + 0.5, (a * 2.0).fract())
                });
                buoy.add(&round, Mat4::IDENTITY);
                buoy.add(&dyed(grips, WHITE), Mat4::IDENTITY);
                (buoy, 0xffffff, "torpedo-old", 2)
            }
            "flipper" => {
                let [blade, pocket] = gear::flipper();
                let mut fin = Parts::new();
                fin.add(&laid(blade, FIN, Vec2::new(0.52, 0.26)), Mat4::IDENTITY);
                fin.add(&dyed(pocket, RUBBER), Mat4::IDENTITY);
                (fin, 0xffffff, "flipper-old", 2)
            }
            "dive ring" => {
                rings += 1;
                let colour = if rings == 1 { YELLOW } else { PINK };
                let [ring, _] = gear::dive_ring();
                let mut one = Parts::new();
                one.add(&dyed(ring, colour), Mat4::IDENTITY);
                (one, 0xffffff, "dive-ring-old", 1)
            }
            "dive stick" => {
                let [stick, bands] = gear::dive_stick();
                let mut one = Parts::new();
                one.add(&dyed(stick, ORANGE), Mat4::IDENTITY);
                one.add(&dyed(bands, WHITE), Mat4::IDENTITY);
                (one, 0xffffff, "dive-stick-old", 2)
            }
            "lifebuoy" => {
                let hoop = hoop(0.28, 0.062, 72, BUOY, |a, b| {
                    // The canvas has sagged off the cork here and there.
                    1.0 + 0.012 * (a * 7.0 + 1.0).sin() * (b * 2.0).cos()
                });
                (hoop, 0xffffff, "buoy-old", 2)
            }
            "rubber duck" => {
                let tint = [0xfffaf0, 0xf2eee0, 0xffffff, 0xf7ead8, 0xeef0e6][ducks % 5];
                ducks += 1;
                let scale = item.half.z / duck::HALF.z;
                (duck(scale, ducks, DUCK_NOW), tint, "duck-old", 1)
            }
            "bottle" => (label(), 0xffffff, "label-old", 2),
            _ => continue,
        };
        // The glass of the bottle is the same in both years.
        let skip = usize::from(item.name == "bottle");
        for node in item.parts.iter().take(old).skip(skip) {
            effects.push(Effect::new(Trigger::Then, 0.0, EffectKind::Show(*node)));
        }
        let mut skin = tinted(mats.things, tint);
        if item.name == "rubber duck" {
            skin = vinyl(skin);
        }
        let node = new.spawn(scene, skin, name, item.home);
        effects.push(Effect::new(Trigger::Now, 0.0, EffectKind::Show(node)));
        item.parts.push(node);
    }
    effects
}

/// A sheet that lies over `parts` as it would over a table, `covers` metres along `z` and `x`.
fn laid(parts: Parts, patch: Patch, covers: Vec2) -> MeshData {
    mapped(parts, |p| {
        patch.at(p.z / covers.x + 0.5, p.x / covers.y + 0.5 + p.y * 0.4)
    })
}

/// The soft shine of a skin of vinyl.
pub(super) fn vinyl(skin: StandardMaterial) -> StandardMaterial {
    skin.with_roughness(0.40).with_clearcoat(0.45, 0.22)
}

/// `mesh` as parts again.
pub(super) fn of(mesh: MeshData) -> Parts {
    let mut parts = Parts::new();
    parts.add(&mesh, Mat4::IDENTITY);
    parts
}

fn tinted(skin: StandardMaterial, hex: u32) -> StandardMaterial {
    skin.with_color_hex(hex)
}

/// A duck nobody can pick up, where light comes from below it.
pub(super) fn lone_duck(scene: &mut Scene, mats: &Mats, scale: f32, at: Pose3) -> NodeId {
    let mut skin = vinyl(mats.things).with_emissive(0.22);
    if let Some(map) = skin.albedo_map {
        skin = skin.with_emissive_map(map);
    }
    let node = duck(scale, 7, DUCK_NOW).spawn(scene, skin, "duck-old", at);
    crate::interact::things::unshadowed(scene, node)
}

/// The air bed, `parts` being its tubes and its pillow: half flat, its head still up.
pub(super) fn air_bed(parts: [Parts; 2]) -> MeshData {
    let mut bed = Parts::new();
    for part in parts {
        bed.add(&part.mesh(), Mat4::IDENTITY);
    }
    let mut mesh = bed.mesh();
    for vertex in &mut mesh.vertices {
        let p = Vec3::from(vertex.pos);
        let patch = BED.at((p.z + 0.92) / 1.72, (0.315 - p.x) / 0.63);
        // It has lost most at the foot, and lies in waves.
        let slack = 0.62 + 0.38 * smooth(-0.9, 0.4, p.z);
        let wave = 0.010 * (p.z * 9.0 + p.x * 4.0).sin() * smooth(0.5, -0.6, p.z);
        let at = Vec3::new(p.x * (1.0 + 0.05 * (1.0 - slack)), p.y * slack + wave, p.z);
        *vertex = Vertex::new(at.to_array(), vertex.normal, patch);
    }
    mesh
}

/// The seats of the swan, whose middle is at `home`: cracked and bleached.
pub(super) fn seats(parts: Parts, home: Vec3) -> MeshData {
    // The lower half of a board, which has no print on it.
    let Patch(x, y, wide, high) = BOARDS[0];
    let patch = Patch(x, y + 0.5 * high, wide, 0.5 * high);
    mapped(parts, |p| {
        let q = p - home;
        patch.at(0.5 + q.x * 0.85, 0.5 + (q.y - 0.3 + q.z) * 0.8)
    })
}

/// The inner tube, `radius` to the middle of its rubber.
pub(super) fn inner_tube(radius: f32, tube: f32) -> Parts {
    hoop(radius, tube, 96, TUBE, |a, b| {
        // Flat where it was folded once, with a welt all round.
        let fold = 0.05 * (-((a - 2.2) / 0.05).powi(2)).exp();
        let welt = 0.022 * (-((b.abs() - 2.6) / 0.06).powi(2)).exp();
        1.0 - fold + welt + 0.006 * (a * 3.0).sin()
    })
}

/// One of the floats of the lane rope, with the rope's hole through it.
pub(super) fn lane_float(parts: Parts) -> MeshData {
    mapped(parts, |p| FLOAT.at(p.x / 0.108 + 0.5, p.z / 0.108 + 0.5))
}

/// The colours the floats had.
pub(super) const FLOATS: [u32; 3] = [0xc0604e, 0xe6dfcc, 0x4d7f9a];

/// The material of one of them.
pub(super) fn float_skin(mats: &Mats, hex: u32) -> StandardMaterial {
    tinted(mats.things, hex)
}
