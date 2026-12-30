//! A length of tube that is not finished: the lower half, the ribs its upper half would be laid
//! up on, the scaffold round it and the sheeting round that, with daylight behind. Whatever it
//! is that passes between the sheeting and the light is going the rider's way.

use std::f32::consts::PI;

use relic::prelude::*;

use super::sheeting::{DAY, SHADOW_WGSL, SHEET_WGSL, STRING, TENT_LIGHT_WGSL, sheeting};
use super::stretch::{Finish, PLACE_WGSL, Stretch, clear, fixture, put, unbolt};
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::links::meshkit::{Batch, hash1, hoop};
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// Where the lower half of the tube ends, radians round from the bottom.
const RIM: f32 = 1.66;
/// Metres between scaffold poles along the stretch, and how far they are to either side.
pub(super) const BAY: f32 = 2.4;
const POLE: f32 = 2.35;
/// Heights of the rails along it and the boards on the lowest.
const RAILS: [f32; 3] = [-0.42, 0.95, 2.30];
/// The wall plate the ribs' legs stand on, over the short poles that carry the trough: how far it
/// is to either side, and how high its upper side is.
const PLATE: (f32, f32) = (1.035, -0.286);
/// Steel tube and the clamps that hold it.
fn scaffold(stretch: &Stretch) -> Parts {
    const R: f32 = 0.0242;
    let mut steel = Parts::new();
    let at = |s: f32, x: f32, y: f32| stretch.at(s, x, y);
    let turn = stretch.turn();
    let clamp = |steel: &mut Parts, p: Vec3, k: u32| {
        let twist = turn * Quat::from_rotation_z((hash1(k, 5) - 0.5) * 0.3);
        steel.block(Vec3::new(0.072, 0.058, 0.064), 0.010, p, twist);
        steel.rod(
            p + twist * Vec3::new(0.030, 0.0, 0.034),
            p + twist * Vec3::new(0.030, 0.0, 0.066),
            0.008,
            6,
        );
        steel.rod(
            p + twist * Vec3::new(0.030, 0.0, 0.046),
            p + twist * Vec3::new(0.030, 0.0, 0.058),
            0.014,
            6,
        );
    };
    let bays = (stretch.length / BAY).round() as u32;
    let bay = stretch.length / bays as f32;
    let end = stretch.length - 0.12;
    for side in [-1.0_f32, 1.0] {
        for (k, y) in RAILS.into_iter().enumerate() {
            let x = side * (POLE - 0.05);
            steel.rod(at(0.12, x, y), at(end, x, y), R, 10);
            for b in 0..=bays {
                let s = (b as f32 * bay).clamp(0.2, end - 0.1);
                clamp(&mut steel, at(s, side * (POLE - 0.02), y), b * 8 + k as u32);
            }
        }
        for b in 0..=bays {
            let s = (b as f32 * bay).clamp(0.2, end - 0.1);
            let lean = (hash1(b, 9) - 0.5) * 0.03;
            steel.rod(
                at(s, side * POLE, -1.7),
                at(s, side * (POLE + lean), 2.66 + 0.06 * hash1(b, 4)),
                R,
                10,
            );
            // Braces, in pairs of bays.
            if b % 3 == 0 && b < bays {
                let up = if b % 2 == 0 { 1.0 } else { -1.0 };
                steel.rod(
                    at(s + 0.1, side * (POLE + 0.05), 0.25 - 0.75 * up),
                    at(s + bay - 0.1, side * (POLE + 0.05), 0.25 + 0.75 * up),
                    R,
                    10,
                );
            }
        }
    }
    for b in 0..=bays {
        let s = (b as f32 * bay).clamp(0.2, end - 0.1) + 0.06;
        steel.rod(at(s, -2.62, 2.36), at(s, 2.62, 2.36), R, 10);
        // Short ones carry the trough.
        for side in [-1.0, 1.0] {
            steel.rod(at(s, side * 0.96, -0.36), at(s, side * 2.62, -0.36), R, 10);
        }
    }
    steel
}

/// The ribs the upper half would be laid up on, each on two legs, and as many of the laths over
/// them as were up when everybody went home.
fn formwork(stretch: &Stretch) -> (Batch, Batch) {
    let (mut ply, mut lath) = (Batch::new(), Batch::new());
    let gap = 1.2;
    let count = (stretch.length / gap).round() as u32;
    for k in 0..=count {
        let s = (stretch.length * k as f32 / count as f32).clamp(0.16, stretch.length - 0.16);
        // They had not got to the middle.
        if (0.27..0.74).contains(&(s / stretch.length)) {
            continue;
        }
        let mut rib = Batch::new();
        for plate in [-0.011_f32, 0.011] {
            // The hoop helper starts at the bottom: upside down it is an arch.
            hoop(
                &mut rib,
                stretch.at(s + plate, 0.0, 0.0),
                stretch.along,
                stretch.right(),
                -stretch.up,
                (0.955, 1.115 + plate),
                0.009,
                PI - RIM - 0.06,
                30,
            );
        }
        // Each is sawn out of another part of a flat sheet, and every other one turned over.
        let (along, across) = (hash1(k, 71) * 1.2, hash1(k, 72) * 1.2);
        let turned = if k % 2 == 0 { 1.0 } else { -1.0 };
        let middle = stretch.at(s, 0.0, 0.0);
        for mut mesh in rib.finish() {
            for v in &mut mesh.vertices {
                let p = Vec3::from(v.pos) - middle;
                let (x, y) = (p.dot(stretch.right()), p.dot(stretch.up));
                v.uv = [x * turned + along, y + across];
            }
            ply.append(&mesh, Mat4::IDENTITY);
        }
        // The legs are screwed to its face, a hand's length up from where it ends.
        for side in [-1.0_f32, 1.0] {
            let lean = (hash1(k * 2 + u32::from(side > 0.0), 73) - 0.5) * 0.02;
            let tall = 0.36 + 0.05 * hash1(k * 2 + u32::from(side > 0.0), 74);
            let foot = stretch.at(s - 0.043, side * PLATE.0, PLATE.1);
            let head = stretch.at(s - 0.043, side * (PLATE.0 - 0.012) + lean, tall);
            timber(
                &mut lath,
                (foot, head),
                stretch.along,
                (0.045, 0.095),
                k as f32 * 0.37 + 0.61 * side,
            );
        }
    }
    // What they stand on runs through, in lengths.
    for side in [-1.0_f32, 1.0] {
        let mut from = 0.1;
        let mut k = 0;
        while from < stretch.length - 0.2 {
            let to = (from + 4.75).min(stretch.length - 0.1);
            let at = |s: f32| stretch.at(s, side * PLATE.0, PLATE.1 - 0.0235);
            let row = 0.21 + 0.43 * k as f32 + 0.1 * side;
            timber(
                &mut lath,
                (at(from), at(to)),
                stretch.up,
                (0.047, 0.125),
                row,
            );
            from = to + 0.006;
            k += 1;
        }
    }
    // A collar of it closes the sheeting round the tube at either end.
    for s in [0.07, stretch.length - 0.07] {
        hoop(
            &mut ply,
            stretch.at(s, 0.0, 0.0),
            stretch.along,
            stretch.right(),
            -stretch.up,
            (0.875, 1.06),
            0.009,
            PI,
            48,
        );
    }
    let part = stretch.length / 4.0;
    for i in 0..15 {
        let phi = PI + (i as f32 - 7.0) * 0.19;
        // More of them are up at either end than in the middle.
        for (a, b) in [
            (0.1, part * (0.35 + 0.75 * hash1(i, 31))),
            (
                stretch.length - part * (0.35 + 0.72 * hash1(i, 32)),
                stretch.length - 0.1,
            ),
        ] {
            let (mut from, mut k) = (a, 0);
            while from < b - 0.4 {
                let to = (from + 1.9 + 0.9 * hash1(i * 7 + k, 33)).min(b);
                let wild = (hash1(i * 9 + k, 34) - 0.5) * 0.02;
                let p = |s: f32, r: f32, w: f32| stretch.spot(s, phi + wild + w, r);
                let (inner, outer, half) = (1.118, 1.138, 0.022);
                for (r0, w0, r1, w1) in [
                    (inner, -half, inner, half),
                    (inner, half, outer, half),
                    (outer, half, outer, -half),
                    (outer, -half, inner, -half),
                ] {
                    let quad = [
                        p(from, r0, w0),
                        p(to, r0, w0),
                        p(to, r1, w1),
                        p(from, r1, w1),
                    ];
                    let facing = (quad[0] + quad[2]) * 0.5 - p((from + to) * 0.5, 1.128, 0.0);
                    let wide = (quad[3] - quad[0]).length();
                    let row = (i * 3 + k) as f32 * 0.151;
                    batch_uv(&mut lath, quad, facing, (from, to, wide, row));
                }
                from = to + 0.012;
                k += 1;
            }
        }
    }
    (ply, lath)
}

/// A straight piece of sawn timber from one end to the other, `thick` metres the way `face` points
/// and `wide` metres across, cut from row `row` of the board's picture.
fn timber(
    batch: &mut Batch,
    (from, to): (Vec3, Vec3),
    face: Vec3,
    (thick, wide): (f32, f32),
    row: f32,
) {
    let way = (to - from).normalize_or(Vec3::Y);
    let deep = face.reject_from_normalized(way).normalize_or(Vec3::X) * (thick * 0.5);
    let side = way.cross(deep).normalize_or(Vec3::Z) * (wide * 0.5);
    let long = from.distance(to);
    for (k, (out, half, size)) in [
        (deep, side, wide),
        (-deep, side, wide),
        (side, deep, thick),
        (-side, deep, thick),
    ]
    .into_iter()
    .enumerate()
    {
        let quad = [
            from + out - half,
            to + out - half,
            to + out + half,
            from + out + half,
        ];
        batch_uv(
            batch,
            quad,
            out,
            (row, row + long, size, row + k as f32 * 0.13),
        );
    }
    for (end, out) in [(from, -way), (to, way)] {
        let quad = [
            end - deep - side,
            end + deep - side,
            end + deep + side,
            end - deep + side,
        ];
        batch_uv(batch, quad, out, (row, row + thick, wide, row));
    }
}

/// One face of a lath, cut from row `row` of the board's picture.
fn batch_uv(
    batch: &mut Batch,
    p: [Vec3; 4],
    facing: Vec3,
    (from, to, wide, row): (f32, f32, f32, f32),
) {
    let uv = [[from, row], [to, row], [to, row + wide], [from, row + wide]];
    batch.quad(p, uv, facing.normalize_or(Vec3::Y));
}

/// The boards either side and what was left on them.
fn platform(stretch: &Stretch) -> (Parts, Parts, Parts, Parts) {
    let (mut wood, mut tins, mut resin, mut lamps) =
        (Parts::new(), Parts::new(), Parts::new(), Parts::new());
    let turn = stretch.turn();
    let level = -0.315;
    for side in [-1.0_f32, 1.0] {
        for (row, x) in [1.30, 1.54, 1.78, 2.02].into_iter().enumerate() {
            let mut s = 0.1;
            let mut k = 0;
            while s < stretch.length - 0.5 {
                let long = 3.9_f32.min(stretch.length - s - 0.1);
                let roll = hash1(k + row as u32 * 5, 41 + side as i32 as u32 % 3);
                let mut board = Parts::new();
                board.block(
                    Vec3::new(0.225, 0.038, long),
                    0.004,
                    Vec3::ZERO,
                    Quat::IDENTITY,
                );
                wood.add(
                    &board.mesh(),
                    Mat4::from_rotation_translation(
                        turn * Quat::from_rotation_y((roll - 0.5) * 0.012),
                        stretch.at(s + long * 0.5, side * x, level + 0.006 * roll),
                    ),
                );
                s += long + 0.02;
                k += 1;
            }
        }
    }
    let stands = |parts: &mut Parts, profile: &[(f32, f32)], s: f32, x: f32, lean: f32| {
        let foot = stretch.at(s, x, level + 0.02);
        parts.turned(profile, 26, foot, turn * Quat::from_rotation_z(lean));
    };
    let bucket = [
        (0.0, 0.004),
        (0.118, 0.004),
        (0.145, 0.290),
        (0.152, 0.292),
        (0.152, 0.305),
        (0.140, 0.305),
        (0.114, 0.020),
        (0.0, 0.020),
    ];
    let drum = [
        (0.0, 0.0),
        (0.286, 0.0),
        (0.290, 0.02),
        (0.286, 0.28),
        (0.296, 0.295),
        (0.286, 0.31),
        (0.286, 0.57),
        (0.296, 0.585),
        (0.286, 0.60),
        (0.286, 0.86),
        (0.292, 0.88),
        (0.270, 0.87),
        (0.0, 0.865),
    ];
    let tin = [
        (0.0, 0.0),
        (0.084, 0.0),
        (0.086, 0.006),
        (0.084, 0.190),
        (0.088, 0.196),
        (0.070, 0.192),
        (0.0, 0.190),
    ];
    for (k, (s, x)) in [
        (5.2, -1.62),
        (5.65, -1.86),
        (13.1, 1.58),
        (17.8, -1.60),
        (22.4, 1.66),
    ]
    .into_iter()
    .enumerate()
    {
        stands(&mut tins, &bucket, s, x, 0.0);
        stands(&mut resin, &tin, s + 0.42, x * 0.96, 0.02 * k as f32);
        stands(&mut resin, &tin, s + 0.62, x * 1.04, 0.0);
    }
    for (s, x) in [(8.9, 1.76), (9.55, 1.84), (19.8, -1.80)] {
        stands(&mut resin, &drum, s, x, 0.0);
        // Twin steel bung caps on top of each resin drum.
        let top = stretch.at(s, x, level + 0.885);
        tins.rod(top + stretch.along * 0.14, top + stretch.along * 0.14 + stretch.up * 0.025, 0.028, 10);
        tins.rod(top - stretch.along * 0.14, top - stretch.along * 0.14 + stretch.up * 0.020, 0.016, 8);
    }
    // Rolls of glass mat, standing and fallen.
    for (s, x) in [(3.4, 1.7), (3.75, 1.85), (15.6, -1.75), (21.0, -1.7)] {
        let roll = [
            (0.0, 0.0),
            (0.115, 0.0),
            (0.118, 0.9),
            (0.045, 0.9),
            (0.04, 0.5),
            (0.0, 0.5),
        ];
        stands(&mut lamps, &roll, s, x, 0.05 * (s * 3.0).sin());
    }
    (wood, tins, resin, lamps)
}

/// Lamps strung along the scaffold: the glass; the cages and holders; the cable.
fn string(stretch: &Stretch) -> (Parts, Parts, Parts) {
    let (mut glass, mut cages, mut cable) = (Parts::new(), Parts::new(), Parts::new());
    let [first, gap, x, y] = STRING;
    let count = ((stretch.length - gap) / gap) as u32 + 1;
    let hung = |k: u32| stretch.at(first + k as f32 * gap, x, y);
    for k in 0..count {
        let heart = hung(k);
        let up = stretch.up;
        glass.egg(
            Vec3::new(0.030, 0.040, 0.030),
            heart,
            Quat::from_rotation_arc(Vec3::Y, up),
        );
        cages.rod(heart + up * 0.040, heart + up * 0.105, 0.019, 12);
        cages.ring(heart + up * 0.036, up, 0.046, 0.0022);
        cages.ring(heart - up * 0.012, up, 0.054, 0.0022);
        for j in 0..6 {
            let a = j as f32 * PI / 3.0;
            let out = stretch.along * a.cos() + stretch.right() * a.sin();
            let wire = [
                (0.020, 0.052),
                (0.046, 0.036),
                (0.054, -0.012),
                (0.034, -0.052),
                (0.0, -0.064),
            ];
            cages.bent(&wire.map(|(r, h)| heart + out * r + up * h), 0.0016, 5);
        }
        if k + 1 < count {
            let next = hung(k + 1);
            let sag = [0.0_f32, 0.12, 0.3, 0.5, 0.7, 0.88, 1.0]
                .map(|t| heart.lerp(next, t) + up * (0.11 + 0.10 * (2.0 * t - 1.0).powi(2) - 0.10));
            cable.bent(&sag, 0.0055, 6);
        }
        // Tied to the pole overhead.
        cable.rod(
            heart + up * 0.10,
            stretch.at(first + k as f32 * gap, x, 2.36),
            0.003,
            5,
        );
    }
    (glass, cages, cable)
}

/// Opens the tube over `stretch` and builds the site round it.
pub(super) fn open_up(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    stretch: &Stretch,
) -> BuildResult<()> {
    let names = [
        "tube-lining",
        "tube-section",
        "tube-ribs",
        "tube-trim",
        "tube-flanges",
    ];
    clear(scene, rail, stretch, &names, |phi| phi.abs() < RIM);
    unbolt(scene, rail, stretch, |phi| phi.abs() < RIM - 0.1);

    let light = format!("{SHADOW_WGSL}{TENT_LIGHT_WGSL}");
    let light = (light.as_str(), DAY);
    let mut pictures = |name: &str| -> BuildResult<(TextureId, TextureId)> {
        let albedo = (ctx.assets).texture(&format!("{name}_albedo.jpg"), TexKind::Color)?;
        let height = (ctx.assets).texture(&format!("{name}_height.jpg"), TexKind::Data)?;
        Ok((register(scene, &albedo), register(scene, &height)))
    };
    let (ply, boards, resin) = (
        pictures("whale/ply")?,
        pictures("whale/sawn")?,
        pictures("links/plastic_grime")?,
    );
    let folds = (ctx.assets).texture("links/return_sheeting_height.jpg", TexKind::Data)?;
    let folds = register(scene, &folds);

    let text = format!("{COMMON_WGSL}{PLACE_WGSL}{SHADOW_WGSL}{TENT_LIGHT_WGSL}{SHEET_WGSL}");
    let sheet = stretch
        .tell(ShaderMaterial::from_fragment(text))
        .with_uniform(4, DAY)
        .with_texture(0, folds)
        .with_double_sided(true);
    for mesh in sheeting(stretch) {
        put(scene, mesh, sheet.clone(), "site-sheeting");
    }

    let made = |hex, finish| fixture(stretch, light, hex, finish);
    put(
        scene,
        scaffold(stretch).mesh(),
        made(0x8d918b, Finish::Steel(0.45)),
        "site-scaffold",
    );
    let (ribs, laths) = formwork(stretch);
    let plywood = made(0xffffff, Finish::Picture(ply, 1.2, 0.0015));
    let timber = made(0xffffff, Finish::Picture(boards, 1.4, 0.004));
    for mesh in ribs.finish() {
        put(scene, mesh, plywood.clone(), "site-ribs");
    }
    for mesh in laths.finish() {
        put(scene, mesh, timber.clone(), "site-laths");
    }
    let (wood, tins, drums, rolls) = platform(stretch);
    put(scene, wood.mesh(), timber, "site-boards");
    put(
        scene,
        tins.mesh(),
        made(0x1d1f1e, Finish::Paint(0.2)),
        "site-buckets",
    );
    put(
        scene,
        drums.mesh(),
        made(0x3f7d96, Finish::Picture(resin, 0.9, 0.001)),
        "site-drums",
    );
    put(
        scene,
        rolls.mesh(),
        made(0xdfe2d8, Finish::Paint(0.05)),
        "site-rolls",
    );

    let (glass, cages, cable) = string(stretch);
    put(
        scene,
        glass.mesh(),
        made(0xffdca6, Finish::Glowing(1.7)),
        "site-lamps",
    );
    put(
        scene,
        cages.mesh(),
        made(0x7d807a, Finish::Steel(0.5)),
        "site-lamps",
    );
    put(
        scene,
        cable.mesh(),
        made(0x161715, Finish::Paint(0.15)),
        "site-lamps",
    );

    // The cut edge of the tube: glass mat, a finger thick, never trimmed.
    let mut edge = Batch::new();
    let steps = (stretch.length / 0.055) as u32;
    for side in [-1.0_f32, 1.0] {
        let cut = |k: u32| {
            let s = stretch.length * k as f32 / steps as f32;
            let rag = 0.010 * hash1(k, 61) + 0.014 * hash1(k / 7, 62);
            let phi = side * (RIM + rag);
            [0.012, -0.016].map(|r| stretch.spot(s, phi, stretch.radius + r))
        };
        for k in 0..steps {
            let ([a, b], [d, c]) = (cut(k), cut(k + 1));
            let s = stretch.length * k as f32 / steps as f32;
            let uv = [[s, 0.0], [s, 0.03], [s + 0.055, 0.03], [s + 0.055, 0.0]]
                .map(|[u, v]| [u * 5.0, v * 9.0 + side]);
            batch_lip(&mut edge, [a, b, c, d], uv, stretch.up, side, stretch);
        }
    }
    let raw = made(0xa9a573, Finish::Paint(0.12));
    for mesh in edge.finish() {
        put(scene, mesh, raw.clone(), "site-edge");
    }
    Ok(())
}

/// A piece of the cut edge: its top, and its two sides down to where the wall is whole.
fn batch_lip(
    batch: &mut Batch,
    [a, b, c, d]: [Vec3; 4],
    uv: [[f32; 2]; 4],
    up: Vec3,
    side: f32,
    stretch: &Stretch,
) {
    let down = up * 0.06;
    let right = stretch.right() * side;
    batch.quad([a, b, c, d], uv, up);
    batch.quad([b, c, c - down, b - down], uv, -right);
    batch.quad([a, d, d - down, a - down], uv, right);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_on_the_site_is_where_the_rider_goes() {
        let stretch = Stretch {
            from: 0.0,
            length: 27.0,
            origin: Vec3::ZERO,
            along: Vec3::X,
            up: Vec3::Y,
            radius: 0.85,
        };
        let (ribs, laths) = formwork(&stretch);
        let (a, b, c, d) = platform(&stretch);
        let mut all: Vec<MeshData> = ribs.finish();
        all.extend(laths.finish());
        let (e, f, g) = string(&stretch);
        all.extend([scaffold(&stretch), a, b, c, d, e, f, g].map(Parts::mesh));
        for v in all.iter().flat_map(|mesh: &MeshData| &mesh.vertices) {
            let [_, y, z] = v.pos;
            assert!(y.hypot(z) > 0.87, "{:?}", v.pos);
        }
    }
}
