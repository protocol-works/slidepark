//! The bore: walls of white tiles with a band of dark ones every few metres and round windows of brass, its
//! horn, the cradle of glass and brass that bears the rider through it and what that stands on. All of it can be seen from
//! outside, where the ride goes on in the open.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::super::rail::Rail;
use super::streams::{MANY, MIDST, WATER, angle, noisy};
use super::{MOUTH, OVER, RIM, SHUT, WIDE, axis, on_wall, wide};
use crate::assets::normal::normal_from_height;
use crate::assets::register;
use crate::interact::kit::{Parts, plain};
use crate::links::meshkit::{hash2, smooth};

/// How thick the wall is.
const THICK: f32 = 0.22;
/// Metres of wall that one picture of tiles is, and how often it goes round.
const TILES: f32 = 1.2;
const ROUND: f32 = 24.0;
/// A band and a window every so many metres.
const BAY: f32 = 6.0;
/// The cradle: the radius of its glass and of the brass round it, how far up its sides go, in radians from the
/// bottom, and a hoop every so many metres.
const GUTTER: (f32, f32) = (0.85, 0.88);
const SIDES: f32 = 0.80;
const HOOPS: f32 = 3.0;
/// Where columns stand under it, in metres along the ride, and how far down they go.
const COLUMNS: [f32; 4] = [36.0, 62.0, 88.0, SHUT + 5.0];
const DEEP: f32 = 75.0;

/// White tiles with grey joints, one of them now and then a little darker, and how high they are.
fn tiles() -> (Texture2D, Texture2D) {
    const SIZE: u32 = 512;
    let many = (SIZE * SIZE * 4) as usize;
    let (mut colors, mut heights) = (Vec::with_capacity(many), Vec::with_capacity(many));
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (u, v) = (x as f32 / SIZE as f32 * 8.0, y as f32 / SIZE as f32 * 4.0);
            let row = u.floor();
            let v = v + 0.5 * (row % 2.0);
            let col = v.rem_euclid(4.0).floor() as i32;
            let own = hash2(row as i32, col, 77);
            let warmth = hash2(row as i32, col, 131);
            let edge = (0.5 - (u.fract() - 0.5).abs()) * 0.15;
            let edge = edge.min((0.5 - (v.fract() - 0.5).abs()) * 0.30);
            // Gently pillowed ceramic glaze profile for richer specular catchlights along the bore.
            let pillow = smooth(0.003, 0.012, edge) * (0.86 + 0.14 * smooth(0.012, 0.055, edge));
            let glaze_tint = Vec3::new(0.92 + 0.03 * warmth, 0.95, 0.95 - 0.02 * warmth);
            let glaze = glaze_tint * (0.90 + 0.10 * own) * (0.97 + 0.03 * smooth(0.008, 0.045, edge));
            let color = Vec3::new(0.56, 0.60, 0.59).lerp(glaze, smooth(0.003, 0.006, edge));
            for c in color.to_array() {
                colors.push((c.clamp(0.0, 1.0) * 255.0) as u8);
            }
            colors.push(255);
            heights.extend([
                (pillow * 255.0) as u8,
                (pillow * 255.0) as u8,
                (pillow * 255.0) as u8,
                255,
            ]);
        }
    }
    (
        Texture2D::from_rgba8(SIZE, SIZE, colors),
        Texture2D::from_rgba8(SIZE, SIZE, heights),
    )
}

/// The wall from `from` to `to`, `off` metres into the bore, and seen from `inside` or from out there.
fn wall(rail: &Rail, (from, to): (f32, f32), off: f32, inside: bool, round: u32) -> Parts {
    let rows = ((to - from) / 0.5).ceil() as u32;
    let start = (from / TILES).floor() * TILES;
    let mut parts = Parts::new();
    parts.sheet(round, rows, |u, v| {
        let turn = if inside { 1.0 - u } else { u };
        let s = from + (to - from) * v;
        let (at, _) = on_wall(rail, s, turn * TAU, off);
        (at, [turn * ROUND, (s - start) / TILES])
    });
    parts
}

fn add(scene: &mut Scene, parts: Parts, look: StandardMaterial, name: &str) {
    scene.add(
        Mesh::new(Geometry::custom(parts.mesh()), look)
            .with_name(name)
            .with_cast_shadow(false)
            .with_pickable(false),
    );
}

/// Where the windows are: metres along the ride, and round the bore; as far as can be from all water.
fn windows() -> impl Iterator<Item = (f32, f32)> {
    (0..13).map(|k| {
        let s = MOUTH + 4.0 + BAY * k as f32;
        let clear = |a: f32| {
            (0..MANY)
                .map(|n| {
                    let off = (angle(n, s) - a).rem_euclid(TAU);
                    off.min(TAU - off)
                })
                .fold(a.min(TAU - a) + 0.35, f32::min)
        };
        let best = (6..67)
            .map(|n| n as f32 / 72.0 * TAU)
            .max_by(|a, b| clear(*a).total_cmp(&clear(*b)));
        (s, best.unwrap_or(2.0))
    })
}

/// A place on the cradle, `a` radians to the right of its bottom and `r` from the ride.
fn on_cradle(rail: &Rail, s: f32, a: f32, r: f32) -> Vec3 {
    let (_, right, up) = rail.level_frame(s);
    rail.position(s) + (right * a.sin() - up * a.cos()) * r
}

/// The brass of the cradle: a rail along either edge, and the hoops between them.
fn cradle(rail: &Rail) -> Parts {
    let (from, to) = (MOUTH - 0.1, SHUT + 0.1);
    let mut brass = Parts::new();
    for side in [-1.0_f32, 1.0] {
        brass.sheet(8, ((to - from) / 0.45) as u32, |u, v| {
            let s = from + (to - from) * v;
            let (_, right, up) = rail.level_frame(s);
            let a = -u * TAU;
            let r = (right * a.cos() + up * a.sin()) * 0.030;
            (on_cradle(rail, s, side * SIDES, GUTTER.0) + r, [u, v])
        });
    }
    for k in 0..=((to - from) / HOOPS) as u32 {
        let s = from + 0.3 + HOOPS * k as f32;
        brass.sheet(12, 6, |u, v| {
            let (a, b) = (SIDES * (2.0 * u - 1.0), v * TAU);
            let on = rail.tangent(s);
            let at = on_cradle(rail, s, a, GUTTER.1 + 0.016 * b.cos());
            (at + on * (0.016 * b.sin()), [u, v])
        });
    }
    brass
}

/// Clear glass with a thin sheet of water running down the middle of it. `uv` = (metres from the bottom, metres
/// along). Uniform 0 = (seconds, how much sky there is).
const GLASS_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let sky = model.custom[0].y;
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let round = abs(dot(normalize(in.world_normal), away / max(far, 0.01)));
    let x = in.uv.x;
    let y = in.uv.y - model.custom[0].x * 5.6;
    let edge = 0.15 * pow(1.0 - round, 3.0) + 0.10 * smoothstep(0.60, 0.68, abs(x));
    let wide = 0.25 + 0.09 * noise2(vec2<f32>(y * 0.8, 3.0 + sign(x) * 4.0));
    let inside = wide - abs(x);
    let streaks = noise2(vec2<f32>(x * 19.0, y * 0.5)) * 0.6 + noise2(vec2<f32>(x * 41.0, y * 1.1)) * 0.4;
    let near = smoothstep(30.0, 4.0, far);
    let lace = smoothstep(0.07, 0.0, inside) * smoothstep(0.25, 0.60, noise2(vec2<f32>(x * 26.0, y * 2.6)));
    let foam = max(lace * 0.75, smoothstep(0.60, 0.82, streaks) * 0.45 * near);
    let water = step(0.0, inside) * (0.10 + 0.16 * pow(1.0 - round, 2.0) + foam);
    let color = mix(vec3<f32>(0.42, 0.66, 0.68), vec3<f32>(0.93, 0.97, 0.96), clamp(foam * 1.6, 0.0, 1.0));
    let dusk = mix(vec3<f32>(1.0), vec3<f32>(0.62, 0.50, 0.62), sky);
    return vec4<f32>(color * dusk, clamp(max(edge, water), 0.0, 0.85));
}
";

/// Lays the glass of the cradle.
fn glass(scene: &mut Scene, rail: &Rail) {
    let look = noisy(GLASS_WGSL).transparent().with_double_sided(true);
    const PIECE: f32 = 12.0;
    let pieces = ((SHUT - MOUTH) / PIECE).ceil();
    for k in 0..pieces as u32 {
        let at = |k: f32| MOUTH + (SHUT - MOUTH) * k / pieces;
        let (from, to) = (at(k as f32), at(k as f32 + 1.0));
        let mut pane = Parts::new();
        pane.sheet(14, 26, |u, v| {
            let a = SIDES * (1.0 - 2.0 * u);
            let s = from + (to - from) * v;
            (on_cradle(rail, s, a, GUTTER.0), [a * GUTTER.0, s - MIDST])
        });
        scene.add(
            Mesh::from_shader(Geometry::custom(pane.mesh()), look.clone())
                .with_name(WATER)
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false),
        );
    }
}

/// Where the gutter stands on the floor of the bore: metres along the ride, and which leg. None stands in the
/// way of anybody.
fn legs() -> impl Iterator<Item = (f32, f32)> {
    (0..32)
        .map(|k| MOUTH + 0.2 + HOOPS * (k + 1) as f32)
        .filter(|s| *s < RIM)
        .flat_map(|s| [-0.42_f32, 0.42].map(|a| (s, a)))
        .filter(|(s, a)| {
            (0..MANY).all(|n| {
                let off = (angle(n, *s) - a).rem_euclid(TAU);
                off.min(TAU - off) > 0.42
            })
        })
}

/// Builds all of it.
pub fn build(scene: &mut Scene, rail: &Rail) {
    let (color, high) = tiles();
    let normal = normal_from_height(&high, 0.6);
    let tile = StandardMaterial::new([1.0; 3], 0.0, 0.16)
        .with_albedo_map(register(scene, &color))
        .with_normal_map(register(scene, &normal))
        .with_uv_scale(1.0, 1.0);
    let teal = plain(0x1f5a50, 0.18, 0.0);
    let brass = plain(0xc79a4c, 0.30, 1.0);
    let white = plain(0xece8dc, 0.14, 0.0).with_double_sided(true);
    // In pieces, so that only what is in view is drawn.
    const PIECE: f32 = 12.0;
    let pieces = ((RIM - MOUTH) / PIECE).ceil();
    for k in 0..pieces as u32 {
        let at = |k: f32| MOUTH + (RIM - MOUTH) * k / pieces;
        let part = (at(k as f32), at(k as f32 + 1.0));
        add(scene, wall(rail, part, 0.0, true, 64), tile, "spiral-wall");
        add(
            scene,
            wall(rail, part, -THICK, false, 48),
            tile,
            "spiral-shell",
        );
        let mut bands = Parts::new();
        for n in 0..17 {
            let s = MOUTH + 1.0 + BAY * n as f32;
            if (part.0..part.1).contains(&s) {
                for (off, inside) in [(0.004, true), (-THICK - 0.004, false)] {
                    let band = wall(rail, (s - 0.15, s + 0.15), off, inside, 64);
                    bands.add(&band.mesh(), Mat4::IDENTITY);
                }
            }
        }
        add(scene, bands, teal, "spiral-bands");
    }
    // The end wall, with the mouth of the tube in it, and the rim of the horn.
    let (middle, on, right, up) = axis(rail, MOUTH);
    for (inside, r) in [(true, WIDE), (false, WIDE + THICK)] {
        let mut end = Parts::new();
        end.sheet(64, 6, |u, v| {
            let a = if inside { u } else { 1.0 - u } * TAU;
            let out = right * a.sin() - up * a.cos();
            let at = (-up * OVER + out * 0.9).lerp(out * r, v);
            let at = middle + at - if inside { Vec3::ZERO } else { on * THICK };
            let flat = at - middle;
            (at, [flat.dot(up) / TILES, flat.dot(right) / TILES])
        });
        add(scene, end, tile, "spiral-end");
    }
    let (middle, on, right, up) = axis(rail, RIM);
    let mut metal = Parts::new();
    metal.sheet(96, 10, |u, v| {
        let (a, b) = (u * TAU, v * TAU);
        let out = right * a.sin() - up * a.cos();
        let r = wide(RIM) + 0.5 * THICK + 0.17 * b.cos();
        (middle + out * r + on * (0.17 * b.sin()), [u, v])
    });
    let mut panes = Parts::new();
    for (s, a) in windows() {
        for (off, side) in [(0.02, 1.0_f32), (-THICK - 0.02, -1.0)] {
            let (at, inwards) = on_wall(rail, s, a, off);
            let (_, on, ..) = axis(rail, s);
            let across = on.cross(inwards);
            metal.ring(at, inwards, 0.45, 0.055);
            panes.dial(
                at,
                across * (0.44 * side),
                on * 0.44,
                0.0,
                [0.0, 0.0, 1.0, 1.0],
            );
        }
    }
    for (s, a) in legs() {
        let (_, right, up) = rail.level_frame(s);
        let (foot, inwards) = on_wall(rail, s, a, 0.0);
        let head = rail.position(s) + (-right * a.sin() - up * a.cos()) * GUTTER.1;
        let along = (head - foot).normalize_or(Vec3::Y);
        metal.rod(foot, head, 0.035, 8);
        // Flanged brass wall footplate and upper cradle saddle collar.
        metal.ring(foot + inwards * 0.015, inwards, 0.068, 0.022);
        metal.ring(head - along * 0.022, along, 0.052, 0.018);
    }
    add(scene, metal, brass, "spiral-brass");
    let glow = plain(0xe6f1fb, 0.4, 0.0)
        .with_emissive(1.1)
        .with_double_sided(true);
    add(scene, panes, glow, "spiral-panes");
    add(scene, cradle(rail), brass, "spiral-cradle");
    glass(scene, rail);
    let mut columns = Parts::new();
    for s in COLUMNS {
        let (r, top) = if s < RIM {
            (0.55, axis(rail, s).0 - Vec3::Y * (WIDE + THICK - 0.1))
        } else {
            (0.16, rail.position(s) - Vec3::Y * 0.86)
        };
        columns.rod(top - Vec3::Y * DEEP, top, r, 24);
    }
    add(scene, columns, white, "spiral-columns");
}

/// The lamps behind the windows: a few lights that go along with the rider. Each is dark when it moves.
pub struct Lamps {
    lights: [usize; 6],
    windows: Vec<(f32, Vec3)>,
}

impl Lamps {
    pub fn new(scene: &mut Scene, rail: &Rail) -> Self {
        let windows = windows()
            .map(|(s, a)| (s, on_wall(rail, s, a, 1.0).0))
            .collect();
        let lights = std::array::from_fn(|_| {
            scene.add_point_light(PointLight::new(Vec3::ZERO, 0xfff4e4, 0.0, 11.0))
        });
        Self { lights, windows }
    }

    pub fn show(&self, scene: &mut Scene, s: f32) {
        let first = (((s - MOUTH - 4.0) / BAY).floor() as i32 - 1).max(0) as usize;
        for k in 0..self.lights.len() {
            // Window `n` always has the same light.
            let n = first + (k + self.lights.len() - first % self.lights.len()) % self.lights.len();
            let Some(light) = scene.point_lights_mut().get_mut(self.lights[k]) else {
                continue;
            };
            light.intensity = 0.0;
            if let Some((along, at)) = self.windows.get(n) {
                let off = along - s;
                light.position = *at;
                light.intensity = 4.8 * smooth(-8.0, -4.0, off) * smooth(27.0, 17.0, off);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::HORN;
    use super::super::tests::rail;
    use super::*;

    #[test]
    fn nothing_stands_in_the_way() {
        let rail = rail();
        println!(
            "{} legs, windows {:?}",
            legs().count(),
            windows()
                .map(|w| w.1.to_degrees() as i32)
                .collect::<Vec<_>>()
        );
        assert!(legs().count() > 24);
        for column in COLUMNS {
            let foot = rail.position(column);
            for n in (MOUTH as i32)..=(SHUT as i32 + 9) {
                let s = n as f32;
                let at = rail.position(s);
                if at.y > foot.y - 0.5 {
                    continue;
                }
                let room = if s < HORN {
                    WIDE + 1.0
                } else if s < RIM {
                    8.6
                } else {
                    2.4
                };
                let far = (at - foot).with_y(0.0).length();
                assert!(
                    (s - column).abs() < 9.0 || far > room,
                    "the column at {column} is {far} from {s}"
                );
            }
        }
    }
}
