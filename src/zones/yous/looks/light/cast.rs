//! Pictures of light: what the sun leaves of the round windows, what the ball of water gathers of that, and what
//! polished things reflect.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::water::{INDEX, swells};
use super::{hour, sun};
use crate::zones::yous::plan::{self, ARCH, BALL, HALF, LIGHTS, Side};

/// Texels to a side of the picture that lets the sun through the windows only.
const SIDE: u32 = 512;
/// The same of the gathered sun, half the angle it is thrown at, in radians, and how many rays to a side it takes.
const FINE: usize = 256;
pub const GATHERED: f32 = 0.26;
const RAYS: usize = 420;

/// What is to be seen from the sun of `side`: six round windows with their bars, and nothing else.
pub fn windows(side: Side) -> Texture2D {
    let lamp = sun(side);
    let back = lamp.projection_matrix(1.0).inverse();
    let mut texels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let to = |k: u32| (k as f32 + 0.5) / SIDE as f32 * 2.0 - 1.0;
            let far = back.project_point3(Vec3::new(to(x), -to(y), 0.9));
            let (from, to) = (side.room(lamp.position), side.room(far));
            let way = to - from;
            let at = from + way * ((HALF.x + 0.2 - from.x) / way.x);
            let light = (LIGHTS.iter())
                .map(|window| {
                    let off = Vec2::new(at.y - window.y, at.z - window.z);
                    let r = off.length();
                    let edge = ((plan::LIGHT - r) / 0.10).clamp(0.0, 1.0);
                    // Eight bars from the inner ring out.
                    let eighth = off.y.atan2(off.x) / (FRAC_PI_2 * 0.5);
                    let bar = (eighth - eighth.round()).abs() * FRAC_PI_2 * 0.5 * r;
                    let bars = if r > 0.55 {
                        ((bar - 0.02) / 0.05).clamp(0.12, 1.0)
                    } else {
                        1.0
                    };
                    let ring = (((r - 0.55).abs() - 0.02) / 0.05).clamp(0.12, 1.0);
                    edge * bars * ring
                })
                .fold(0.0, f32::max);
            let byte = (light.powf(1.0 / 2.2) * 255.0) as u8;
            texels.extend([byte, byte, byte, 255]);
        }
    }
    Texture2D::from_rgba8(SIDE, SIDE, texels)
}

/// How far along `way` the ball's surface is from `from`: the last crossing if one is inside.
fn meets(from: Vec3, way: Vec3, inside: bool) -> Option<Vec3> {
    let mut radius = BALL;
    let mut at = from;
    // It is nearly round: a few steps are enough.
    for _ in 0..4 {
        let along = from.dot(way);
        let root = along * along - from.length_squared() + radius * radius;
        if root < 0.0 {
            return None;
        }
        let far = if inside {
            -along + root.sqrt()
        } else {
            -along - root.sqrt()
        };
        at = from + way * far;
        radius = BALL * swells(at.normalize_or(Vec3::Y));
    }
    Some(at)
}

/// The way out of the ball's surface at `at`.
fn outwards(at: Vec3) -> Vec3 {
    let way = at.normalize_or(Vec3::Y);
    let (a, b) = way.any_orthonormal_pair();
    let e = 0.01;
    let on = |way: Vec3| {
        let way = way.normalize_or(Vec3::Y);
        way * swells(way)
    };
    let normal = (on(way + a * e) - on(way - a * e)).cross(on(way + b * e) - on(way - b * e));
    let normal = normal.normalize_or(way);
    if normal.dot(way) < 0.0 {
        -normal
    } else {
        normal
    }
}

fn refracts(way: Vec3, normal: Vec3, ratio: f32) -> Option<Vec3> {
    let cos = -way.dot(normal);
    let k = 1.0 - ratio * ratio * (1.0 - cos * cos);
    (k >= 0.0).then(|| way * ratio + normal * (ratio * cos - k.sqrt()))
}

/// The sun of `side` as it leaves the ball: every ray through the windows, bent twice, to where it hits the wall.
pub fn gathered(side: Side) -> Texture2D {
    let way = -hour(side).sun.normalize_or(Vec3::X);
    let lamp = SpotLight::new(Vec3::ZERO, way, 0xff_ff_ff, 1.0, 24.0, GATHERED);
    let onto = lamp.projection_matrix(1.0);
    let mut hits = vec![0.0_f32; FINE * FINE];
    let (across, up) = way.any_orthonormal_pair();
    for i in 0..RAYS * RAYS {
        let to = |k: usize| ((k as f32 + 0.5) / RAYS as f32 * 2.0 - 1.0) * BALL;
        let from = across * to(i % RAYS) + up * to(i / RAYS) - way * 6.0;
        // Only what comes through a window.
        let pane = from + way * ((HALF.x - from.x) / way.x);
        let through = LIGHTS
            .iter()
            .any(|at| (pane - *at).with_x(0.0).length() < plan::LIGHT);
        let bent = through
            .then(|| meets(from, way, false))
            .flatten()
            .and_then(|a| Some((a, refracts(way, outwards(a), 1.0 / INDEX)?)))
            .and_then(|(a, inner)| {
                let b = meets(a + inner * 0.02, inner, true)?;
                Some((b, refracts(inner, -outwards(b), INDEX)?))
            });
        let Some((b, out)) = bent.filter(|(_, out)| out.x < -0.1) else {
            continue;
        };
        let wall = b + out * ((-HALF.x - b.x) / out.x);
        let seen = onto.project_point3(wall);
        let cell = |k: f32| ((k * 0.5 + 0.5) * FINE as f32).floor();
        let (x, y) = (cell(seen.x), cell(-seen.y));
        let all = 0.0..FINE as f32;
        if all.contains(&x) && all.contains(&y) {
            hits[y as usize * FINE + x as usize] += 1.0;
        }
    }
    // A little softer than the rays are, for the sun is no point.
    for step in [1, FINE] {
        for _ in 0..3 {
            let was = hits.clone();
            for i in step..hits.len() - step {
                hits[i] = was[i] * 0.5 + (was[i - step] + was[i + step]) * 0.25;
            }
        }
    }
    let most = hits.iter().copied().fold(1e-3, f32::max);
    let texels = hits
        .iter()
        .flat_map(|hit| {
            let light = (hit / most * 1.6).min(1.0);
            let byte = (light.powf(1.0 / 2.2) * 255.0) as u8;
            [byte, byte, byte, 255]
        })
        .collect::<Vec<u8>>();
    Texture2D::from_rgba8(FINE as u32, FINE as u32, texels)
}

/// What brass and glaze reflect: the bath from its middle, with the round windows to either side and above, wherever
/// one of the three has them.
pub fn bath() -> EnvironmentMap {
    const W: u32 = 256;
    const H: u32 = 128;
    let mut pixels = Vec::with_capacity((W * H) as usize);
    for j in 0..H {
        let polar = (j as f32 + 0.5) / H as f32 * PI;
        for i in 0..W {
            let turn = (i as f32 + 0.5) / W as f32 * TAU;
            let way = Vec3::new(
                polar.sin() * turn.cos(),
                polar.cos(),
                polar.sin() * turn.sin(),
            );
            pixels.push(seen(way).to_array());
        }
    }
    EnvironmentMap::from_rgb_f32(W, H, pixels)
}

/// What is there along `way` from the middle of the bath.
fn seen(way: Vec3) -> Vec3 {
    let tile = Vec3::new(0.40, 0.43, 0.42);
    let teal = Vec3::new(0.02, 0.09, 0.09);
    let to = HALF / way.abs().max(Vec3::splat(1e-4));
    let far = to.min_element();
    let at = way * far;
    // On which wall, and where on it: along the room, and across.
    let (flat, half) = if far == to.z {
        (Vec2::new(at.x, at.y), Vec2::new(HALF.x, HALF.y))
    } else if far == to.x {
        (Vec2::new(at.z, at.y), Vec2::new(HALF.z, HALF.y))
    } else {
        (Vec2::new(at.z, at.x), Vec2::new(HALF.z, HALF.x))
    };
    if (half - flat.abs()).min_element() < 0.5 {
        return teal;
    }
    if far == to.z {
        // The haze behind the arches.
        return if flat.length() < ARCH {
            Vec3::new(0.62, 0.66, 0.70)
        } else {
            tile
        };
    }
    if far == to.y && way.y < 0.0 {
        return tile * 0.55;
    }
    let near = (LIGHTS.iter())
        .map(|light| (flat - Vec2::new(light.z, light.y)).length())
        .fold(f32::MAX, f32::min);
    if near < plan::LIGHT {
        Vec3::new(9.0, 8.8, 8.4)
    } else if near < plan::LIGHT + 0.12 {
        teal
    } else {
        tile
    }
}
