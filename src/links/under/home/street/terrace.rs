//! The houses along the front: three storeys of painted stucco with bays, sashes and a parapet,
//! and somebody at home in some of them.

use relic::prelude::*;

use super::super::Passage;
use super::super::evening::put;
use super::{FRONTS, KERB, road, solid, street};
use crate::links::meshkit::{Batch, hash1};
use crate::links::rail::Rail;

/// The breadth of a house and the height of its parapet.
pub(super) const HOUSE: (f32, f32) = (5.6, 9.3);
/// Where the first house is and how many there are to a side: the sun is seen past the last.
pub(super) const FIRST: f32 = -21.0;
pub(super) const HOUSES: u32 = 10;

/// Painted stucco, one colour to a house. Uniform 6 = how many times its texture goes into a metre.
const STUCCO_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = in.world_pos;
    let n = normalize(in.world_normal);
    let up = at.y - model.custom[4].w;
    let s = ridden(at);
    let coat = coat_of(floor((s - FIRST_HOUSE) / HOUSE_WIDE) + 20.0 * step(0.0, aside(at)));
    let map = textureSample(tex0, tex_sampler, in.uv * model.custom[6].x).rgb;
    var albedo = coat * (0.45 + 1.25 * dot(map, vec3<f32>(0.33)));
    // The ground floor is cut into courses.
    let course = fract(up / 0.36);
    let cut = smoothstep(0.035, 0.010, min(course, 1.0 - course) * 0.36) * step(up, 2.95);
    albedo *= 1.0 - 0.6 * cut;
    // Damp, weed, and what has run down from the sills.
    let stain = noise2(vec2<f32>(s * 2.1, up * 0.35)) * 0.6 + noise2(vec2<f32>(s * 8.0, up * 0.9)) * 0.4;
    albedo *= 1.0 - 0.45 * smoothstep(0.45, 0.8, stain);
    albedo = mix(albedo, vec3<f32>(0.035, 0.050, 0.016), smoothstep(0.42, 0.72, noise2(vec2<f32>(s, up) * 1.7) * 0.5 + noise2(vec2<f32>(s, up) * 7.0) * 0.3 + 0.40 - up * 0.085) * 0.85);
    let over = dry(at.y);
    albedo *= 1.0 - 0.45 * over * exp(-max(at.y - level(), 0.0) * 0.45);
    // Shade under the cornice, the bays and the string course, and in the corners of the bays.
    let x = fract((s - FIRST_HOUSE) / HOUSE_WIDE) * HOUSE_WIDE;
    let shade = exp(-max(8.55 - up, 0.0) * 2.6) * step(up, 8.56) + 0.6 * exp(-max(3.30 - up, 0.0) * 5.0) * step(up, 3.31);
    albedo *= (1.0 - 0.55 * shade) * (0.80 + 0.20 * smoothstep(0.0, 0.35, min(x, HOUSE_WIDE - x)));
    return vec4<f32>(seen(albedo * light(at, n), at), 1.0);
}
"#;

/// A window: `uv` is its place from 0 to 1 plus ten times its number across.
const PANE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = in.world_pos;
    let number = floor(in.uv.x / 10.0);
    let p = vec2<f32>(in.uv.x - number * 10.0, in.uv.y);
    let h = hash22(vec2<f32>(number, 9.0));
    let to_eye = normalize(scene.camera_pos.xyz - at);
    let n = normalize(in.world_normal);
    // Somebody is in, behind the curtains: the lamp in the room stands lower than the window.
    let home = step(h.x, 0.52);
    let inwards = p + to_eye.xz * 0.16 * vec2<f32>(1.0, 0.0);
    let drawn = 0.16 + 0.17 * h.y;
    let folds = 0.62 + 0.38 * sin(p.x * 90.0 + 3.0 * sin(p.y * 4.0));
    let curtain = 1.0 - smoothstep(drawn, drawn + 0.02, min(p.x, 1.0 - p.x) + 0.10 * (1.0 - p.y));
    let lamp = exp(-dot((inwards - vec2<f32>(0.35 + 0.3 * h.y, 0.30)) * vec2<f32>(1.0, 1.4), (inwards - vec2<f32>(0.35 + 0.3 * h.y, 0.30)) * vec2<f32>(1.0, 1.4)) * 7.0);
    let hue = mix(vec3<f32>(1.0, 0.48, 0.16), vec3<f32>(1.0, 0.62, 0.30), h.y);
    var room = hue * (0.16 + 1.5 * lamp) * home;
    room = mix(room, hue * vec3<f32>(0.95, 0.55, 0.42) * folds * (0.10 + 0.75 * home * (0.35 + lamp)), curtain);
    let r = reflect(-to_eye, n);
    let edge = 0.05 + 0.95 * pow(1.0 - max(dot(n, to_eye), 0.0), 5.0);
    let over = dry(at.y);
    let shone = mix(depths(r), min(sky(vec3<f32>(r.x, abs(r.y), r.z), 0.05), vec3<f32>(4.0)), over);
    return vec4<f32>(seen(room + shone * edge + light(at, n) * 0.012, at), 1.0);
}
"#;

/// What the houses are gathered into.
#[derive(Default)]
struct Gathered {
    wall: Batch,
    trim: Batch,
    dark: Batch,
    panes: Batch,
    windows: u32,
}

/// One house in its own space: `x` along the street from its corner, `y` up from the pavement and
/// `z` out over it.
struct House<'a> {
    corner: Vec3,
    turn: Quat,
    to: &'a mut Gathered,
}

impl House<'_> {
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.corner + self.turn * Vec3::new(x, y, z)
    }

    /// A flat of the wall between two corners in plan and two heights.
    fn flat(&mut self, a: (f32, f32), b: (f32, f32), up: (f32, f32)) {
        let p = [
            self.at(a.0, up.0, a.1),
            self.at(b.0, up.0, b.1),
            self.at(b.0, up.1, b.1),
            self.at(a.0, up.1, a.1),
        ];
        let wide = (b.0 - a.0).hypot(b.1 - a.1);
        let out = self.turn * Vec3::new(a.1 - b.1, 0.0, b.0 - a.0).normalize_or(Vec3::Z);
        let uv = [
            [a.0, -up.0],
            [a.0 + wide, -up.0],
            [a.0 + wide, -up.1],
            [a.0, -up.1],
        ];
        self.to.wall.quad(p, uv, out);
    }

    /// A moulding along the same, standing `deep` out from it.
    fn band(&mut self, a: (f32, f32), b: (f32, f32), up: (f32, f32), deep: f32) {
        let (from, to) = (Vec2::new(a.0, a.1), Vec2::new(b.0, b.1));
        let way = to - from;
        let mid = (from + to) * 0.5;
        let turn = self.turn * Quat::from_rotation_y(-way.y.atan2(way.x));
        let at = self.at(mid.x, (up.0 + up.1) * 0.5, mid.y);
        self.to.trim.cuboid(
            at,
            Vec3::new(way.length() * 0.5 + deep * 0.4, (up.1 - up.0) * 0.5, deep),
            turn,
        );
    }

    /// A sash window in the flat from `a` to `b`, `wide` by the two heights, in the middle of it.
    fn sash(&mut self, a: (f32, f32), b: (f32, f32), wide: f32, up: (f32, f32)) {
        let (from, to) = (Vec2::new(a.0, a.1), Vec2::new(b.0, b.1));
        let way = (to - from).normalize_or(Vec2::X);
        let mid = (from + to) * 0.5;
        let out = Vec2::new(-way.y, way.x);
        let turn = self.turn * Quat::from_rotation_y(-way.y.atan2(way.x));
        let spot = |x: f32, y: f32, z: f32| {
            let p = mid + way * x + out * z;
            self.corner + self.turn * Vec3::new(p.x, y, p.y)
        };
        let half = wide * 0.5;
        let number = self.to.windows as f32 * 10.0;
        self.to.windows += 1;
        self.to.panes.quad(
            [
                spot(-half, up.0, 0.012),
                spot(half, up.0, 0.012),
                spot(half, up.1, 0.012),
                spot(-half, up.1, 0.012),
            ],
            [
                [number, 0.0],
                [number + 1.0, 0.0],
                [number + 1.0, 1.0],
                [number, 1.0],
            ],
            turn * Vec3::Z,
        );
        let (tall, middle) = (up.1 - up.0, (up.0 + up.1) * 0.5);
        for side in [-1.0_f32, 1.0] {
            // The surround, and the sash in it.
            let at = spot(side * (half + 0.055), middle, 0.06);
            self.to
                .trim
                .cuboid(at, Vec3::new(0.065, tall * 0.5 + 0.05, 0.065), turn);
            let at = spot(side * (half - 0.02), middle, 0.025);
            self.to
                .trim
                .cuboid(at, Vec3::new(0.024, tall * 0.5, 0.022), turn);
        }
        for (y, half_tall, deep) in [
            (up.1 + 0.075, 0.085, 0.095),
            (up.0 - 0.045, 0.045, 0.130),
            (middle, 0.026, 0.034),
        ] {
            let at = spot(0.0, y, deep * 0.5);
            self.to.trim.cuboid(
                at,
                Vec3::new(half + 0.14, half_tall, deep * 0.5 + 0.02),
                turn,
            );
        }
        let at = spot(0.0, middle, 0.022);
        self.to
            .trim
            .cuboid(at, Vec3::new(0.011, tall * 0.5, 0.012), turn);
    }

    fn build(&mut self, roll: u32) {
        let (wide, tall) = HOUSE;
        let mirror = hash1(roll, 321) < 0.5;
        let x = |v: f32| if mirror { wide - v } else { v };
        self.flat((0.0, 0.0), (wide, 0.0), (-0.4, tall));
        // The bay goes up two floors.
        let bay = [(2.35, 0.0), (2.95, 0.80), (4.45, 0.80), (5.05, 0.0)];
        let mut bay: Vec<(f32, f32)> = bay.iter().map(|&(a, z)| (x(a), z)).collect();
        if mirror {
            bay.reverse();
        }
        for pair in bay.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let flat = (b.0 - a.0).hypot(b.1 - a.1);
            self.flat(a, b, (-0.4, 6.15));
            for (low, high) in [(0.85, 2.60), (3.75, 5.55)] {
                self.sash(a, b, flat - 0.36, (low, high));
            }
            self.band(a, b, (3.02, 3.22), 0.09);
            self.band(a, b, (5.95, 6.20), 0.13);
        }
        // Its roof.
        for k in 0..2 {
            let y = 6.20 + 0.10 * k as f32;
            let shrink = 0.12 * k as f32;
            self.to.dark.cuboid(
                self.corner + self.turn * Vec3::new(x(3.7), y + 0.03, 0.36 - shrink * 0.5),
                Vec3::new(1.10 - shrink, 0.06, 0.42 - shrink * 0.5),
                self.turn,
            );
        }
        // The door, up two steps, with a light over it and a hood.
        for (k, y) in [(0, 0.08), (1, 0.24)] {
            let at = self.at(x(1.2), y, 0.40 - 0.18 * k as f32);
            let half = Vec3::new(0.85, 0.085, 0.42 - 0.18 * k as f32);
            self.to.trim.cuboid(at, half, self.turn);
        }
        let at = self.at(x(1.2), 1.36, 0.02);
        self.to
            .dark
            .cuboid(at, Vec3::new(0.47, 1.04, 0.03), self.turn);
        for (dx, dy) in [(-0.21, 0.55), (0.21, 0.55), (-0.21, -0.45), (0.21, -0.45)] {
            let at = self.at(x(1.2) + dx, 1.36 + dy, 0.055);
            self.to
                .dark
                .cuboid(at, Vec3::new(0.15, 0.34, 0.012), self.turn);
        }
        for side in [-1.0_f32, 1.0] {
            let at = self.at(x(1.2) + side * 0.60, 1.62, 0.10);
            self.to
                .trim
                .cuboid(at, Vec3::new(0.11, 1.32, 0.11), self.turn);
        }
        let at = self.at(x(1.2), 3.02, 0.22);
        self.to
            .trim
            .cuboid(at, Vec3::new(0.84, 0.09, 0.25), self.turn);
        let door = (x(1.2) - 0.45, x(1.2) + 0.45);
        self.sash((door.0, 0.0), (door.1, 0.0), 0.86, (2.50, 2.82));
        self.sash((x(1.2) - 0.6, 0.0), (x(1.2) + 0.6, 0.0), 0.98, (3.85, 5.60));
        // The top floor.
        for at in [1.2, 3.7] {
            let wide = if at > 2.0 { 1.25 } else { 0.98 };
            self.sash((x(at) - 0.7, 0.0), (x(at) + 0.7, 0.0), wide, (6.95, 8.25));
        }
        self.band((0.0, 0.0), (wide, 0.0), (8.55, 8.80), 0.20);
        self.band((0.0, 0.0), (wide, 0.0), (8.80, 8.90), 0.28);
        self.band((0.0, 0.0), (wide, 0.0), (tall - 0.10, tall + 0.04), 0.12);
        self.band((0.0, 0.0), (wide, 0.0), (3.30, 3.42), 0.06);
        // A pipe between it and the next one, and the chimneys.
        let (a, b) = (self.at(0.10, 0.0, 0.09), self.at(0.10, 8.5, 0.09));
        self.to.dark.rod(a, b, 0.045, 8);
        let at = self.at(0.4, tall + 0.75, -1.6);
        self.to
            .dark
            .cuboid(at, Vec3::new(0.36, 1.3, 0.85), self.turn);
        for k in 0..4 {
            let (a, b) = (
                self.at(0.4, tall + 2.0, -2.2 + 0.4 * k as f32),
                self.at(0.4, tall + 2.45, -2.2 + 0.4 * k as f32),
            );
            self.to.dark.rod(a, b, 0.10, 8);
        }
    }
}

/// Builds both terraces.
pub(super) fn add(
    scene: &mut Scene,
    rail: &Rail,
    line: &Passage,
    (stucco, paint): (TextureId, TextureId),
) {
    let ahead = line.along.with_y(0.0).normalize_or(Vec3::X);
    let mut all = Gathered::default();
    for (index, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
        // `z` is over the pavement, towards the road, so `x` runs on along the street on the left
        // and back along it on the right.
        let turn = Quat::from_rotation_arc(Vec3::X, ahead)
            * Quat::from_rotation_y(if side > 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            });
        let y = road(line) + KERB.1;
        for k in 0..HOUSES {
            let s = FIRST + HOUSE.0 * (k as f32 + if side > 0.0 { 1.0 } else { 0.0 });
            let mut house = House {
                corner: line.at(s, side * FRONTS, y),
                turn,
                to: &mut all,
            };
            house.build(k + 40 * index as u32);
        }
        // The end of the last one.
        let s = FIRST + HOUSE.0 * HOUSES as f32;
        let p = |back: f32, up: f32| line.at(s, side * (FRONTS + back), y + up);
        all.wall.quad(
            [p(0.0, -0.4), p(9.0, -0.4), p(9.0, HOUSE.1), p(0.0, HOUSE.1)],
            [[0.0, 0.4], [9.0, 0.4], [9.0, -HOUSE.1], [0.0, -HOUSE.1]],
            ahead,
        );
    }
    let walls = street(line, rail, false, &[STUCCO_WGSL])
        .with_uniform(6, [0.42, 0.0, 0.0, 0.0])
        .with_texture(0, stucco)
        .with_double_sided(true);
    let panes = street(line, rail, false, &[PANE_WGSL]).with_double_sided(true);
    for (batch, material, name) in [
        (all.wall, walls, "street-houses"),
        (
            all.trim,
            solid(line, rail, paint, (0xe4ddca, 0.25, 0.9)),
            "street-trim",
        ),
        (
            all.dark,
            solid(line, rail, paint, (0x3d4f55, 0.5, 0.9)),
            "street-doors",
        ),
        (all.panes, panes, "street-windows"),
    ] {
        for mesh in batch.finish() {
            put(scene, mesh, material.clone(), name);
        }
    }
}
