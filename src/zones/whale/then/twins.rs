//! What every loose thing was in 1988. Each lies where today's lies and goes where it goes: it is
//! more parts of the same item, shown by turns with the others.

mod tools;

use super::*;
use crate::interact::things::Stuff;
use crate::zones::whale::tins;

/// One mesh of a thing: what it is, what it is made of and what it is called.
type Part = (MeshData, StandardMaterial, &'static str);

/// The straw in `opening.jpg`, the ruler and the band of stars.
const STRAW: [f32; 4] = [0.004, 0.818, 0.246, 0.996];
const LEVEL: [f32; 4] = [0.252, 0.814, 0.498, 0.873];
const STARS: [f32; 4] = [0.252, 0.877, 0.498, 0.998];

fn inside(cell: [f32; 4], u: f32, v: f32) -> [f32; 2] {
    [
        cell[0] + (cell[2] - cell[0]) * u,
        cell[1] + (cell[3] - cell[1]) * v,
    ]
}

/// What the things of the building site go by in 1988.
pub const CALLED: &[(&str, &str)] = &[
    ("length of pipe", "weight"),
    ("hard hat", "sun hat"),
    ("foam block", "toy brick"),
    ("offcut", "float"),
    ("bucket", "pail"),
    ("cone", "ice cream"),
    ("hammer", "squeaky hammer"),
    ("trowel", "spade"),
    ("plane", "glider"),
    ("brush", "hairbrush"),
    ("level", "height gauge"),
    ("mixer", "prize drum"),
    (tins::TIN, "tin can"),
    ("ladder", "reaching pole"),
];

/// Gives every item in `items` that belongs to the building site its other self.
pub(super) fn dress(past: &mut Past<'_>, props: &Props, items: &mut [Item]) {
    let stuff = &props.stuff;
    let opening = props.green.opening;
    let mut seen = [0_usize; 4];
    let mut count = |k: usize| {
        seen[k] += 1;
        seen[k] - 1
    };
    for item in items {
        let parts: Vec<Part> = match item.name {
            "length of pipe" => {
                let k = LENGTHS.get(count(0)).copied().unwrap_or_default();
                weight(stuff, COLOURS[k])
            }
            "hard hat" => sunhat(stuff, opening, count(1)),
            "foam block" => {
                let k = count(2);
                brick(stuff, [0xd2503a, 0xe3ad35, 0x2f7fa6][k % 3])
            }
            "offcut" => board(stuff, item.half),
            "bucket" => pail(stuff, opening),
            "cone" => cornet(stuff),
            "hammer" => tools::squeaker(stuff),
            "trowel" => tools::spade(stuff),
            "plane" => tools::glider(props),
            "brush" => tools::hairbrush(stuff),
            "level" => tools::gauge(stuff, opening),
            tins::TIN => vec![(tins::can(count(3)), props.tins, "then-can")],
            // A ball is a ball and a chair a chair.
            _ => continue,
        };
        for node in &item.parts {
            past.effects
                .push(Effect::new(Trigger::Now, 0.0, EffectKind::Show(*node)));
        }
        for (k, (mesh, look, name)) in parts.into_iter().enumerate() {
            let node = past.scene.add(
                Mesh::new(Geometry::custom(mesh), look)
                    .with_name(name)
                    .with_position(item.home.position)
                    .with_rotation(item.home.rotation)
                    .with_cast_shadow(k == 0),
            );
            past.show(node);
            item.parts.push(node);
        }
    }
}

/// For gymnastics in the water: two discs of foam on a bar. Not a hair thicker than the pipe it is
/// today, so that none of it shows where that has been fitted.
fn weight(stuff: &Stuff, colour: u32) -> Vec<Part> {
    let (mut foam, mut pale) = (Parts::new(), Parts::new());
    let along = Quat::from_rotation_z(-FRAC_PI_2);
    for side in [-1.0_f32, 1.0] {
        let at = Vec3::X * (side * (HALF_LONG - 0.026));
        foam.add(
            &kit::lathe(
                &[
                    (0.0, -0.0095),
                    (0.172, -0.0095),
                    (0.180, -0.004),
                    (0.180, 0.004),
                    (0.172, 0.0095),
                    (0.0, 0.0095),
                ],
                28,
            ),
            Mat4::from_rotation_translation(along, at),
        );
        for (r, from, long) in [(0.103_f32, 0.016_f32, 0.052_f32), (0.076, 0.072, 0.040)] {
            let mid = at - Vec3::X * (side * (from + long * 0.5));
            let h = long * 0.5;
            let part = if r > 0.09 { &mut pale } else { &mut foam };
            part.add(
                &kit::lathe(
                    &[
                        (0.0, -h),
                        (r - 0.010, -h),
                        (r, -h + 0.010),
                        (r, h - 0.010),
                        (r - 0.010, h),
                        (0.0, h),
                    ],
                    24,
                ),
                Mat4::from_rotation_translation(along, mid),
            );
        }
    }
    pale.rod(
        Vec3::X * -(HALF_LONG - 0.13),
        Vec3::X * (HALF_LONG - 0.13),
        0.030,
        20,
    );
    // The grip is ribbed.
    let ribs: Vec<(f32, f32)> = (0..=36)
        .map(|k| {
            let bump = [0.0, 0.0050, 0.0066, 0.0050][k % 4];
            (0.0295 + bump, (k as f32 - 18.0) * 0.0105)
        })
        .collect();
    foam.add(&kit::lathe(&ribs, 12), Mat4::from_quat(along));
    vec![
        (foam.mesh(), stuff.matt(colour), "then-weight"),
        (pale.mesh(), stuff.matt(0xefe9da), "then-weight-bar"),
    ]
}

/// Half the length of a length of pipe.
const HALF_LONG: f32 = pipes::HALF;

/// A straw sun hat with a ribbon.
fn sunhat(stuff: &Stuff, opening: StandardMaterial, k: usize) -> Vec<Part> {
    let brim = |u: f32, v: f32| {
        // From the middle of the crown out over its edge and to the end of the brim.
        let a = u * TAU;
        let (r, y) = if v < 0.55 {
            let b = v / 0.55 * FRAC_PI_2 * 1.04;
            (
                0.104 * b.sin().powf(0.62),
                0.070 - 0.125 * (1.0 - b.cos()).powf(1.7),
            )
        } else {
            let b = (v - 0.55) / 0.45;
            let wave = 0.010 * b * b * ((a * 3.0).sin() + 0.5 * (a * 5.0 + 1.0).sin());
            (0.104 + 0.098 * b, -0.055 - 0.012 * b * b + wave)
        };
        let p = Vec3::new(a.cos() * r * 0.92, y, a.sin() * r * 1.06);
        (p, inside(STRAW, (u * 4.0).fract(), v))
    };
    const ROUND: usize = 44;
    const OUT: usize = 15;
    let mut crown = sheet(ROUND as u32, OUT as u32, brim);
    // The picture begins again four times round it: no cell may run back across it.
    for cell in 0..OUT {
        for k in 1..4 {
            let i = cell * (ROUND + 1) + k * ROUND / 4;
            crown.vertices[i].uv[0] = STRAW[2];
        }
    }
    let crown = towards(crown, Vec3::Y);
    let mut ribbon = Parts::new();
    let band: Vec<Vec3> = (0..=32)
        .map(|k| {
            let a = k as f32 / 32.0 * TAU;
            Vec3::new(a.cos() * 0.104 * 0.94, -0.036, a.sin() * 0.104 * 1.08)
        })
        .collect();
    ribbon.strap(&band, Vec3::Y, 0.030, 0.003);
    for (dx, dz) in [(0.030_f32, 0.052_f32), (0.034, 0.018)] {
        ribbon.strap(
            &[
                Vec3::new(0.094, -0.036, 0.036),
                Vec3::new(0.104 + dx, -0.048, 0.036 + dz),
                Vec3::new(0.112 + dx * 1.4, -0.060, 0.036 + dz * 1.9),
            ],
            Vec3::new(0.2, 1.0, 0.0).normalize(),
            0.022,
            0.0016,
        );
    }
    let colour = [0xc8503a, 0x2f6c94][k % 2];
    vec![
        (
            crown,
            opening
                .with_double_sided(true)
                .with_roughness(0.85)
                .with_clearcoat(0.0, 0.5),
            "then-sunhat",
        ),
        (ribbon.mesh(), stuff.matt(colour), "then-sunhat-ribbon"),
    ]
}

/// A building block for small children, in foam: studs on top, welted edges.
fn brick(stuff: &Stuff, colour: u32) -> Vec<Part> {
    let mut body = Parts::new();
    body.block(
        Vec3::new(0.62, 0.245, 0.42),
        0.030,
        Vec3::Y * -0.0275,
        Quat::IDENTITY,
    );
    for x in [-0.155_f32, 0.155] {
        body.add(
            &kit::lathe(
                &[(0.105, 0.0), (0.105, 0.048), (0.096, 0.055), (0.0, 0.055)],
                32,
            ),
            Mat4::from_translation(Vec3::new(x, 0.095, 0.0)),
        );
    }
    let mut welt = Parts::new();
    for y in [0.090_f32, -0.145] {
        let (x, z, r) = (0.306, 0.206, 0.022);
        let corner = |sx: f32, sz: f32, a: f32| {
            Vec3::new(sx * (x - r) + a.cos() * r, y, sz * (z - r) + a.sin() * r)
        };
        let mut path = Vec::new();
        for (k, (sx, sz)) in [(1.0_f32, 1.0_f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .into_iter()
            .enumerate()
        {
            for j in 0..=3 {
                path.push(corner(sx, sz, (k as f32 + j as f32 / 3.0) * FRAC_PI_2));
            }
        }
        path.push(path[0]);
        welt.add(&kit::wire(&path, 0.006, 6), Mat4::IDENTITY);
    }
    vec![
        (body.mesh(), stuff.plastic(colour), "then-brick"),
        (welt.mesh(), stuff.matt(0xefe9da), "then-brick-welt"),
    ]
}

/// A swimming board as long and as wide as the end of a plank.
fn board(stuff: &Stuff, half: Vec3) -> Vec<Part> {
    let nose = half.z - 0.002;
    let outline: Vec<(f32, f32)> = (0..=18)
        .map(|k| {
            let a = -FRAC_PI_2 + k as f32 / 18.0 * PI;
            (half.x - nose + a.cos() * nose, a.sin() * nose)
        })
        .chain([(-half.x + 0.012, nose), (-half.x, nose - 0.012)])
        .chain([(-half.x, -nose + 0.012), (-half.x + 0.012, -nose)])
        .collect();
    let flat = Quat::from_rotation_x(-FRAC_PI_2);
    let slab = |thick: f32, inset: f32| {
        let outline: Vec<(f32, f32)> = outline
            .iter()
            .map(|(x, y)| (x * (1.0 - inset), y * (1.0 - inset)))
            .collect();
        let mut part = Parts::new();
        part.add(&kit::extrude(&outline, thick, true), Mat4::from_quat(flat));
        part
    };
    let mut pale = slab(0.026, 0.0);
    pale.add(&slab(0.036, 0.035).mesh(), Mat4::IDENTITY);
    let mut lines = Parts::new();
    for z in [-0.052_f32, 0.0, 0.052] {
        lines.cuboid(
            Vec3::new(half.x * 1.55, 0.0385, 0.020),
            Vec3::new(-half.x * 0.10, 0.0, z),
            Quat::IDENTITY,
        );
    }
    vec![
        (pale.mesh(), stuff.matt(0xe9c14a), "then-board"),
        (lines.mesh(), stuff.matt(0x2f6c94), "then-board-lines"),
    ]
}

/// A child's bucket with stars round it.
fn pail(stuff: &Stuff, opening: StandardMaterial) -> Vec<Part> {
    let h = 0.13;
    let wall = |u: f32, v: f32| {
        let a = u * TAU;
        let r = 0.100 + 0.040 * (1.0 - v);
        (
            Vec3::new(a.cos() * r, h - 2.0 * h * v, a.sin() * r),
            inside(STARS, (u * 2.0).fract(), v),
        )
    };
    let mut side = sheet(48, 1, wall);
    for row in 0..2_usize {
        side.vertices[row * 49 + 24].uv[0] = STARS[2];
    }
    for v in &mut side.vertices {
        let n = Vec3::from(v.pos).with_y(0.0).normalize_or(Vec3::X) + Vec3::Y * -0.15;
        v.normal = n.normalize().to_array();
    }
    kit::fix_winding(&mut side);
    let mut inner = Parts::new();
    inner.add(
        &kit::lathe(
            &[
                (0.145, h - 0.006),
                (0.147, h),
                (0.136, h + 0.001),
                (0.0965, -h + 0.006),
                (0.0, -h + 0.006),
            ],
            40,
        ),
        Mat4::IDENTITY,
    );
    inner.add(&kit::lathe(&[(0.0, -h), (0.1, -h)], 32), Mat4::IDENTITY);
    let swing: Vec<Vec3> = (0..=14)
        .map(|i| {
            let a = i as f32 / 14.0 * PI;
            Vec3::new(0.146 * a.cos(), h - 0.02 - 0.03 * a.sin(), 0.15 * a.sin())
        })
        .collect();
    inner.bent(&swing, 0.0055, 8);
    vec![
        (side, opening.with_roughness(0.4), "then-pail"),
        (
            inner.mesh(),
            stuff.plastic(0xf0e6cf).with_double_sided(true),
            "then-pail-inside",
        ),
    ]
}

/// The cone that stood outside the ice cream counter, in glass fibre.
fn cornet(stuff: &Stuff) -> Vec<Part> {
    let mut wafer = Parts::new();
    wafer.add(
        &kit::lathe(
            &[
                (0.0, -0.239),
                (0.135, -0.239),
                (0.138, -0.226),
                (0.120, -0.214),
                (0.040, -0.205),
                (0.046, -0.185),
                (0.104, 0.030),
                (0.112, 0.034),
                (0.112, 0.060),
                (0.100, 0.064),
                (0.0, 0.064),
            ],
            36,
        ),
        Mat4::IDENTITY,
    );
    // The waffle: two sets of ridges wound against each other.
    for way in [-1.0_f32, 1.0] {
        for k in 0..12 {
            let path: Vec<Vec3> = (0..=8)
                .map(|j| {
                    let s = j as f32 / 8.0;
                    let a = (k as f32 / 12.0 + way * 0.24 * s) * TAU;
                    let r = 0.046 + 0.058 * s + 0.0008;
                    Vec3::new(a.cos() * r, -0.185 + 0.215 * s, a.sin() * r)
                })
                .collect();
            wafer.add(&kit::wire(&path, 0.0034, 5), Mat4::IDENTITY);
        }
    }
    // Two scoops, the upper one running down over the lower.
    let scoop = |r: f32, y: f32, skirt: f32| {
        move |u: f32, v: f32| {
            let (a, b) = (u * TAU, v * PI * 0.80);
            let run = 1.0
                + 0.045 * ((a * 7.0).sin() * smooth(0.55, 0.95, v))
                + 0.020 * (a * 4.0 + v * 9.0).sin();
            let wide = r * b.sin().max(0.0).powf(0.85) * run * (1.0 + skirt * smooth(0.7, 1.0, v));
            (
                Vec3::new(a.cos() * wide, y + r * b.cos() * 0.96, a.sin() * wide),
                [u * 0.6, v * 0.3],
            )
        }
    };
    let mut pink = Parts::new();
    pink.add(
        &towards(sheet(56, 18, scoop(0.112, 0.092, 0.10)), Vec3::Y),
        Mat4::IDENTITY,
    );
    let mut cream = Parts::new();
    cream.add(
        &towards(sheet(48, 18, scoop(0.078, 0.163, 0.16)), Vec3::Y),
        Mat4::IDENTITY,
    );
    let mut flake = Parts::new();
    let lean = Vec3::new(0.40, 0.80, 0.22).normalize();
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let d = (lean.cross(Vec3::Y).normalize_or(Vec3::X) * a.cos()
            + lean.cross(lean.cross(Vec3::Y)).normalize_or(Vec3::Z) * a.sin())
            * 0.0085;
        let foot = Vec3::new(0.018, 0.175, 0.010) + d;
        flake.rod(foot, foot + lean * 0.10, 0.0072, 7);
    }
    vec![
        (wafer.mesh(), stuff.matt(0xcf9448), "then-cornet"),
        (
            pink.mesh(),
            stuff.paint(0xe58b8d).with_double_sided(true),
            "then-cornet-pink",
        ),
        (
            cream.mesh(),
            stuff.paint(0xf6ecd2).with_double_sided(true),
            "then-cornet-cream",
        ),
        (flake.mesh(), stuff.matt(0x4a2a1a), "then-cornet-flake"),
    ]
}
