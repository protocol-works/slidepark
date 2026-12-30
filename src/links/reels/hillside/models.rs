//! What is built on the land: houses, the four buildings of the park as somebody remembers them, a
//! tram, and the hardware of the flume. Whatever it is made of gets its colour from one shader.

use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::{Made, clues, flume, look, put, size};
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::links::meshkit::hash1;
use crate::zone::{BuildCtx, BuildResult};

/// What a part is made of; the shader knows them by number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Kind {
    Collar = 0,
    Brass = 1,
    Slot = 2,
    Steel = 3,
    Wood = 4,
    Cream = 5,
    Roof = 6,
    Stone = 7,
    Window = 8,
    Dome = 9,
    Teal = 10,
    Red = 11,
    Black = 12,
    Brick = 13,
    Paper = 14,
    Yellow = 15,
    Sponge = 16,
}

/// Parts by what they are made of and how large the world is where they stand.
#[derive(Default)]
pub(super) struct Models {
    parts: BTreeMap<(Kind, u32), Parts>,
}

impl Models {
    /// Where to add something made of `kind` that stands `x` metres along the ride.
    pub(super) fn parts(&mut self, kind: Kind, x: f32) -> &mut Parts {
        self.parts
            .entry((kind, (x.max(0.0) / 6.0) as u32))
            .or_default()
    }

    /// As few meshes as their indices allow. Their texture coordinates are the size of the world
    /// and what they are made of.
    pub(super) fn meshes(self) -> Vec<MeshData> {
        let mut all = vec![MeshData::new(Vec::new(), Vec::new())];
        for ((kind, bucket), parts) in self.parts {
            let mesh = parts.mesh();
            let last = all.len() - 1;
            if all[last].vertices.len() + mesh.vertices.len() > 65_000 {
                all.push(MeshData::new(Vec::new(), Vec::new()));
            }
            let last = all.len() - 1;
            let to = &mut all[last];
            let base = to.vertices.len() as u16;
            let s = size(bucket as f32 * 6.0 + 3.0);
            to.vertices.extend(mesh.vertices.into_iter().map(|mut v| {
                v.uv = [s, kind as u32 as f32];
                v
            }));
            to.indices.extend(mesh.indices.iter().map(|i| base + i));
        }
        all
    }
}

/// Something that stands on the land, in metres as large as life, with `-Z` to its front.
struct Site<'a> {
    models: &'a mut Models,
    x: f32,
    foot: Vec3,
    turn: Quat,
    scale: f32,
}

impl Site<'_> {
    fn at(&self, p: Vec3) -> Vec3 {
        self.foot + self.turn * p * self.scale
    }

    fn block(&mut self, kind: Kind, size: Vec3, at: Vec3) {
        self.tilted(kind, size, at, Quat::IDENTITY);
    }

    fn tilted(&mut self, kind: Kind, size: Vec3, at: Vec3, turn: Quat) {
        let (p, turn) = (self.at(at), self.turn * turn);
        let s = size * self.scale;
        self.models
            .parts(kind, self.x)
            .block(s, s.min_element() * 0.03, p, turn);
    }

    fn rod(&mut self, kind: Kind, a: Vec3, b: Vec3, radius: f32) {
        let (a, b) = (self.at(a), self.at(b));
        self.models
            .parts(kind, self.x)
            .rod(a, b, radius * self.scale, 8);
    }

    fn bent(&mut self, kind: Kind, points: &[Vec3], radius: f32) {
        let points: Vec<Vec3> = points.iter().map(|p| self.at(*p)).collect();
        self.models
            .parts(kind, self.x)
            .bent(&points, radius * self.scale, 10);
    }

    fn turned(&mut self, kind: Kind, profile: &[(f32, f32)], sides: u32, at: Vec3) {
        let own: Vec<(f32, f32)> = (profile.iter())
            .map(|(r, y)| (r * self.scale, y * self.scale))
            .collect();
        let (p, turn) = (self.at(at), self.turn);
        self.models.parts(kind, self.x).turned(&own, sides, p, turn);
    }

    /// Four walls under a roof with two slopes; its ridge runs along `X`.
    fn house(&mut self, wall: Kind, roof: Kind, (w, h, d): (f32, f32, f32)) {
        let v = Vec3::new;
        self.block(wall, v(w, h, d), v(0.0, h * 0.5, 0.0));
        // It stands on a slope: the cellar shows below.
        self.block(Kind::Stone, v(w * 1.02, 4.0, d * 1.02), v(0.0, -1.9, 0.0));
        let rise = d * 0.36;
        let slope = rise.atan2(d * 0.5);
        for side in [-1.0_f32, 1.0] {
            self.tilted(
                roof,
                v(w * 1.12, 0.16, d * 0.5 / slope.cos() + 0.35),
                v(0.0, h + rise * 0.5 + 0.03, side * d * 0.25),
                Quat::from_rotation_x(side * slope),
            );
        }
        // The gables, in steps thin enough to pass for a slope.
        for k in 0..6_u8 {
            let t = (f32::from(k) + 0.5) / 6.0;
            self.block(
                wall,
                v(w * 0.985, rise / 6.0 + 0.02, d * (1.0 - t)),
                v(0.0, h + rise * t - 0.05, 0.0),
            );
        }
        self.block(
            Kind::Brick,
            v(0.6, 1.7, 0.6),
            v(w * 0.28, h + rise * 0.95, d * 0.12),
        );
        self.block(Kind::Wood, v(1.0, 2.0, 0.1), v(-w * 0.2, 1.0, -d * 0.5));
        for x in [w * 0.12, w * 0.36] {
            for side in [-1.0, 1.0] {
                self.block(
                    Kind::Window,
                    v(0.9, 1.0, 0.08),
                    v(x, h * 0.56, side * d * 0.5),
                );
            }
        }
    }

    fn observatory(&mut self) {
        let v = Vec3::new;
        self.turned(
            Kind::Stone,
            &[
                (6.6, -1.5),
                (6.6, 0.5),
                (6.0, 0.6),
                (6.0, 5.0),
                (6.5, 5.1),
                (6.5, 5.6),
                (0.0, 5.6),
            ],
            36,
            Vec3::ZERO,
        );
        let dome: Vec<(f32, f32)> = (0..=10)
            .map(|i| {
                let a = f32::from(i as u8) / 10.0 * FRAC_PI_2;
                (6.0 * a.cos(), 5.6 + 6.0 * a.sin())
            })
            .collect();
        self.turned(Kind::Dome, &dome, 36, Vec3::ZERO);
        // The slit it looks out of, and the telescope in it.
        for i in 0..7_u8 {
            let a = (f32::from(i) + 1.0) / 8.0 * FRAC_PI_2;
            self.tilted(
                Kind::Black,
                v(1.5, 1.45, 0.16),
                v(0.0, 5.6 + 6.0 * a.sin(), -6.0 * a.cos()),
                Quat::from_rotation_x(a),
            );
        }
        self.rod(Kind::Brass, v(0.0, 8.5, -3.0), v(0.0, 11.0, -7.2), 0.5);
        self.block(Kind::Wood, v(1.8, 2.8, 0.2), v(0.0, 1.4, -6.0));
    }

    fn greenhouse(&mut self) {
        let v = Vec3::new;
        let (long, half) = (18.0, 4.5);
        self.block(Kind::Brick, v(long, 1.0, half * 2.0), v(0.0, 0.5, 0.0));
        let arc = |x: f32, r: f32| -> Vec<Vec3> {
            (0..=8)
                .map(|i| {
                    let a = f32::from(i as u8) / 8.0 * PI;
                    v(x, 1.0 + 5.2 * a.sin() * r, half * a.cos() * r)
                })
                .collect()
        };
        for i in 0..=9_u8 {
            let x = (f32::from(i) / 9.0 - 0.5) * long;
            self.bent(Kind::Cream, &arc(x, 1.0), 0.13);
        }
        let glass = arc(0.0, 0.985);
        for pair in glass.windows(2) {
            let middle = (pair[0] + pair[1]) * 0.5;
            let d = pair[1] - pair[0];
            self.tilted(
                Kind::Window,
                v(long * 0.99, 0.05, d.length()),
                middle,
                Quat::from_rotation_x(-d.y.atan2(d.z)),
            );
        }
        for k in 1..8 {
            let p = arc(0.0, 1.0)[k];
            self.rod(
                Kind::Cream,
                p - Vec3::X * long * 0.5,
                p + Vec3::X * long * 0.5,
                0.09,
            );
        }
    }

    fn cinema(&mut self) {
        let v = Vec3::new;
        self.block(Kind::Cream, v(12.0, 8.0, 17.0), v(0.0, 4.0, 5.0));
        self.block(Kind::Cream, v(14.0, 10.0, 3.0), v(0.0, 5.0, -4.0));
        self.block(Kind::Red, v(1.2, 15.0, 2.4), v(0.0, 7.5, -5.6));
        // Stepped Art Deco vertical fins on the blade-sign tower and marquee cornice trim.
        for side in [-1.0_f32, 1.0] {
            self.block(Kind::Brass, v(0.18, 13.6, 0.35), v(side * 0.66, 7.2, -5.8));
            self.block(Kind::Stone, v(0.45, 10.6, 3.2), v(side * 7.1, 5.3, -4.0));
        }
        self.block(Kind::Red, v(11.0, 0.8, 3.2), v(0.0, 3.6, -6.6));
        self.block(Kind::Brass, v(11.3, 0.16, 3.4), v(0.0, 4.05, -6.6));
        self.block(Kind::Window, v(10.4, 0.5, 0.2), v(0.0, 3.6, -8.25));
        // Its long sides: piers, a band under the eaves, doors out, a flat roof with a hatch.
        for side in [-1.0, 1.0] {
            for k in 0..5_u8 {
                let z = f32::from(k) * 3.6 - 1.4;
                self.block(Kind::Stone, v(0.5, 7.6, 0.9), v(side * 6.1, 3.8, z));
            }
            self.block(Kind::Red, v(0.3, 0.5, 16.8), v(side * 6.05, 7.2, 5.0));
            self.block(Kind::Stone, v(0.55, 0.45, 17.4), v(side * 6.0, 8.15, 5.0));
            self.block(Kind::Teal, v(0.3, 2.4, 1.7), v(side * 6.0, 1.2, 11.2));
        }
        self.block(Kind::Stone, v(12.6, 0.45, 0.55), v(0.0, 8.15, 13.5));
        self.block(Kind::Black, v(11.4, 0.2, 16.4), v(0.0, 8.05, 5.0));
        self.block(Kind::Stone, v(2.4, 1.2, 2.0), v(2.0, 8.6, 9.0));
        for x in [-4.0, -2.4, 2.4, 4.0] {
            self.block(Kind::Window, v(1.2, 2.4, 0.2), v(x, 1.4, -5.5));
            self.block(Kind::Window, v(0.5, 4.2, 0.2), v(x, 7.0, -5.5));
        }
    }

    fn tram(&mut self) {
        let v = Vec3::new;
        self.block(Kind::Red, v(9.0, 1.3, 2.3), v(0.0, 1.35, 0.0));
        self.block(Kind::Cream, v(8.8, 1.2, 2.2), v(0.0, 2.55, 0.0));
        self.block(Kind::Steel, v(9.3, 0.22, 2.5), v(0.0, 3.25, 0.0));
        self.block(Kind::Black, v(6.0, 0.5, 1.8), v(0.0, 0.5, 0.0));
        for i in 0..6_u8 {
            let x = (f32::from(i) - 2.5) * 1.35;
            self.block(Kind::Window, v(1.0, 0.85, 2.3), v(x, 2.55, 0.0));
        }
        for z in [-0.6, 0.6] {
            self.rod(Kind::Steel, v(-26.0, 0.12, z), v(26.0, 0.12, z), 0.08);
        }
        for i in 0..36_u8 {
            let x = (f32::from(i) - 17.5) * 1.45;
            self.block(Kind::Wood, v(0.3, 0.14, 2.4), v(x, 0.0, 0.0));
        }
        self.rod(Kind::Steel, v(0.0, 3.3, 0.0), v(2.6, 5.2, 0.0), 0.05);
    }
}

pub(super) fn build(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    made: &Made<'_>,
    nodes: &mut Vec<NodeId>,
) -> BuildResult<()> {
    let mut models = Models::default();
    flume::hardware(made, &mut models);
    clues::build(&mut models, made.open, made.land);
    let long = made.open.length();
    // `out` metres to the right of the ride, turned to face it and then by `turn`.
    let mut site = |x: f32, out: f32, turn: f32, scale: f32, what: &dyn Fn(&mut Site<'_>)| {
        let (_, right, _) = made.open.rail.level_frame(x);
        let p = made.open.rail.position(x) + right * out;
        let facing = right * out.signum();
        let foot = p.with_y(made.land.ground(p.x, p.z) - 0.06 * scale);
        what(&mut Site {
            models: &mut models,
            x,
            foot,
            turn: Quat::from_rotation_y(facing.x.atan2(facing.z) + turn),
            scale,
        });
    };
    let walls = [Kind::Cream, Kind::Stone, Kind::Brick, Kind::Teal];
    for (i, (x, out)) in HOUSES.into_iter().enumerate() {
        let k = i as u32;
        let shape = (
            6.0 + 3.0 * hash1(k, 1),
            3.0 + 1.6 * hash1(k, 2),
            5.0 + hash1(k, 3),
        );
        let roof = if k % 3 == 1 { Kind::Dome } else { Kind::Roof };
        site(x, out, hash1(k, 4) - 0.5, size(x), &|s| {
            s.house(walls[i % walls.len()], roof, shape);
        });
    }
    let s = size(long) * 1.12;
    site(63.0, 2.35, 0.3, s, &|s| s.observatory());
    site(66.0, -2.1, 0.25, s, &|s| s.greenhouse());
    site(69.0, 2.15, -0.2, s, &|s| s.cinema());
    site(50.5, 3.1, 0.1, size(50.5), &|s| s.tram());
    let edge = made.land.edge;
    let table = |p: Vec3| p.with_y(made.land.ground(p.x, p.z) + 0.01);
    let side = made.land.over.cross(Vec3::Y);
    pots(
        &mut models,
        long - 6.0,
        table(edge - made.land.over * 0.30 - side * 1.25),
        side,
    );

    let boards = look::picture(scene, ctx, "wood_planks_albedo.jpg", TexKind::Color)?;
    let look = (made.shared)(MODEL_WGSL)
        .with_texture(0, made.brush)
        .with_texture(1, boards)
        .with_double_sided(true);
    for mesh in models.meshes() {
        nodes.push(put(scene, mesh, look.clone(), "models"));
    }
    Ok(())
}

/// The houses: metres along the ride, and to its right.
const HOUSES: [(f32, f32); 15] = [
    (13.0, 13.0),
    (21.0, -10.0),
    (24.5, 6.2),
    (29.0, 5.4),
    (31.5, -5.0),
    (36.0, -3.6),
    (38.5, 4.4),
    (41.5, -3.0),
    (44.0, 2.9),
    (46.5, -2.7),
    (48.0, 2.3),
    (54.5, -2.2),
    (56.5, 2.0),
    (58.0, -1.9),
    (60.0, 1.75),
];

/// What was left at the edge of the table, as large as life: two pots of paint, brushes in a jar.
fn pots(models: &mut Models, x: f32, at: Vec3, side: Vec3) {
    let up = Quat::IDENTITY;
    for (i, (d, kind)) in [(0.0, Kind::Red), (0.17, Kind::Teal)]
        .into_iter()
        .enumerate()
    {
        let p = at + side * d;
        let tin: &[(f32, f32)] = &[
            (0.0, 0.0),
            (0.052, 0.0),
            (0.052, 0.112),
            (0.055, 0.118),
            (0.049, 0.118),
            (0.048, 0.092),
        ];
        models.parts(Kind::Steel, x).turned(tin, 26, p, up);
        let paint: &[(f32, f32)] = &[(0.049, 0.094), (0.0, 0.095)];
        models.parts(kind, x).turned(paint, 26, p, up);
        let band: &[(f32, f32)] = &[(0.0528, 0.02), (0.0528, 0.09)];
        let label = if i == 0 { Kind::Paper } else { Kind::Cream };
        models.parts(label, x).turned(band, 26, p, up);
    }
    let jar = at - side * 0.19;
    let glass: &[(f32, f32)] = &[(0.0, 0.0), (0.045, 0.0), (0.047, 0.13), (0.043, 0.13)];
    models.parts(Kind::Dome, x).turned(glass, 24, jar, up);
    for i in 0..5_u32 {
        let lean = Vec3::new(hash1(i, 61) - 0.5, 0.0, hash1(i, 62) - 0.5) * 0.16;
        let foot = jar + Vec3::Y * 0.02 - lean * 0.2;
        let top = jar + Vec3::Y * (0.24 + 0.05 * hash1(i, 63)) + lean;
        let way = (top - foot).normalize_or(Vec3::Y);
        models
            .parts(Kind::Wood, x)
            .cone(foot, top, 0.004, 0.0055, 8);
        models
            .parts(Kind::Brass, x)
            .cone(top, top + way * 0.026, 0.0062, 0.0075, 10);
        models
            .parts(Kind::Black, x)
            .cone(top + way * 0.026, top + way * 0.07, 0.0082, 0.002, 10);
    }
    // A brass scale ruler laid beside the paint pots on the table edge.
    let rule = at + side * 0.34;
    let tilt = Quat::from_rotation_y(0.32);
    models.parts(Kind::Brass, x).block(
        Vec3::new(0.32, 0.004, 0.028),
        0.001,
        rule + Vec3::Y * 0.003,
        tilt,
    );
}

pub(super) const MODEL_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let size = in.uv.x;
    let kind = i32(round(in.uv.y));
    let v = normalize(scene.camera_pos.xyz - p);
    var g = normalize(in.world_normal);
    if (dot(g, v) < 0.0) { g = -g; }
    let w = pow(abs(g), vec3<f32>(4.0));
    let k = w / (w.x + w.y + w.z);
    let t = p / 0.85;
    let stroke = textureSample(tex0, tex_sampler, t.zy).r * k.x + textureSample(tex0, tex_sampler, t.xz).r * k.y + textureSample(tex0, tex_sampler, t.xy).r * k.z;
    let b = p / 1.3;
    let board = textureSample(tex1, tex_sampler, b.zy).rgb * k.x + textureSample(tex1, tex_sampler, b.xz).rgb * k.y + textureSample(tex1, tex_sampler, b.xy).rgb * k.z;
    let paint = made(size);
    var c = vec3<f32>(0.30, 0.13, 0.08);
    var rough = 0.55;
    var metal = 0.0;
    var glow = 0.0;
    switch (kind) {
        case 0: { c = vec3<f32>(0.42, 0.15, 0.09); }
        case 1: { c = vec3<f32>(0.60, 0.36, 0.11); rough = 0.34; metal = 1.0; }
        case 2: { c = vec3<f32>(0.030, 0.020, 0.012); rough = 0.7; }
        case 3: { c = vec3<f32>(0.24, 0.23, 0.22); rough = 0.40; metal = 0.6; }
        case 4: { c = board * 1.1; rough = 0.6; }
        case 5: { c = vec3<f32>(0.62, 0.54, 0.40); }
        case 6: { c = vec3<f32>(0.34, 0.105, 0.060); }
        case 7: { c = vec3<f32>(0.40, 0.36, 0.30); }
        case 8: { c = vec3<f32>(0.10, 0.10, 0.10); rough = 0.15; glow = 1.0; }
        case 9: { c = vec3<f32>(0.20, 0.36, 0.30); rough = 0.4; }
        case 10: { c = vec3<f32>(0.10, 0.30, 0.29); }
        case 11: { c = vec3<f32>(0.46, 0.055, 0.035); rough = 0.35; }
        case 12: { c = vec3<f32>(0.030, 0.030, 0.034); rough = 0.45; }
        case 15: { c = vec3<f32>(0.52, 0.37, 0.075); rough = 0.4; }
        case 13: { c = vec3<f32>(0.36, 0.15, 0.09); }
        case 16: { c = vec3<f32>(0.105, 0.135, 0.045) * (0.55 + 0.9 * noise2(p.xz * 34.0 + p.y * 21.0)); rough = 0.95; }
        default: { c = vec3<f32>(0.70, 0.64, 0.50); rough = 0.8; }
    }
    // As long as the houses are houses they have a surface: boards that lap over each other, bricks,
    // rows of tiles. Further on whoever built them only painted it.
    let steep = sqrt(max(1.0 - g.y * g.y, 0.0));
    let round_ = dot(p, normalize(vec3<f32>(g.z, 0.0, -g.x) + vec3<f32>(1e-4, 0.0, 0.0)));
    let tiled = kind == 6 || kind == 9;
    let bricked = kind == 13 || kind == 7;
    let row = select(select(0.19, 0.105, bricked), 0.24, tiled) * size;
    let wide = select(select(3.4, 0.24, bricked), 0.30, tiled) * size;
    let high = p.y / max(steep, 0.3) / row;
    let course = floor(high);
    let lap = fract(high);
    let beside = round_ / wide + 0.5 * (course - 2.0 * floor(course * 0.5)) + select(0.0, 0.37 * course, !tiled && !bricked);
    let joint = abs(fract(beside) - 0.5) * wide;
    let one = noise2(vec2<f32>(floor(beside) * 7.7, course * 3.1));
    let fine = smoothstep(0.55, 0.16, max(fwidth(high), fwidth(round_) / max(wide, 1e-3)));
    let shadow = smoothstep(0.80, 1.0, lap) * 0.55 + smoothstep(0.10, 0.0, lap) * 0.25
        + smoothstep(0.013, 0.004, 0.5 * wide - joint) * select(0.20, 0.40, tiled || bricked);
    let built = (1.0 - paint) * f32(tiled || bricked || kind == 5 || kind == 10) * smoothstep(0.25, 0.45, steep);
    let weathered = noise2(vec2<f32>(round_ * 0.9, p.y * 0.35) / max(size, 0.05)) * 0.30;
    c *= mix(1.0, (0.80 + 0.42 * one - weathered) * (1.0 - min(shadow, 0.8) * fine), built);
    let n = dented(g, p, dpdx(stroke), dpdy(stroke), dpdx(p), dpdy(p), 0.020 * paint * (1.0 - metal));
    c *= mix(1.0, 0.50 + 1.05 * stroke, 0.30 + 0.70 * paint * (1.0 - metal));
    let light = daylight(n, 0.92);
    var lit = c * light * (1.0 - 0.55 * metal);
    let up = reflect(-v, n);
    let sky = mix(vec3<f32>(0.16, 0.10, 0.06), vec3<f32>(0.62, 0.42, 0.28), smoothstep(-0.25, 0.45, up.y));
    let fresnel = mix(0.04 + 0.96 * pow(1.0 - max(dot(n, v), 0.0), 5.0), 1.0, metal);
    lit += mix(vec3<f32>(1.0), c, metal) * (sky * 0.6 * fresnel * (1.0 - rough) + SUNLIGHT * 0.5 * shone(n, v, rough));
    lit += vec3<f32>(1.0, 0.62, 0.28) * glow * 0.85;
    return vec4<f32>(aired(lit, p, size), 1.0);
}
"#;
