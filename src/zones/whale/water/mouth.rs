//! The slide coming to life. The ring over its mouth coughs air and rust, then every nozzle throws
//! a fan of clear water across the mouth: a thin sheet with thick edges that tears into strands and
//! the strands into drops. The bore runs with it, spray drifts out over the floor, and what falls
//! short of the lip makes a pool in which the mouth stands again, upside down.

use std::f32::consts::FRAC_PI_2;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::kit::sheet;
use super::super::shell::towards;
use super::super::{TUBE, WALL_Z, lamps, pipes, slides};
use super::ARRIVES;
use super::leaks::THREAD_WGSL;
use wgsl::{BREATH_WGSL, FAN_WGSL, PRESS_WGSL};

pub(super) mod wgsl;

/// How fast the water leaves the ring at full pressure, and how wide the fan of every nozzle opens
/// to either side: no two are cut alike.
pub(super) const JET: f32 = 3.5;
const OPENS: [f32; 7] = [0.50, 0.66, 0.42, 0.70, 0.56, 0.36, 0.60];
/// Rays across a fan and places along it.
const RAYS: usize = 12;
const STEPS: usize = 26;
/// The ring speaks up this long before the water is there: the first of its coughs.
pub(super) const EARLY: f32 = 1.35;
/// The light in the mouth, and how much of the lamp over it its water catches.
const ROOM: Vec3 = Vec3::new(0.19, 0.195, 0.17);
const LAMP: f32 = 3.4;
/// Cards for what is coughed up, one at every nozzle, and for the spray that drifts.
const COUGHS: usize = 7;
const DRIFTS: usize = 6;

/// How long water that leaves `at` in the direction `way` is in the air before it meets the bore.
pub(super) fn lands(at: Vec3, way: Vec3) -> f32 {
    let met = |t: &f32| {
        let p = super::fly(at, way, *t) - pipes::lip();
        let v = way * JET - Vec3::Y * (9.8 * t);
        *t > 0.06 && p.x.hypot(p.y) > TUBE - 0.02 && p.x * v.x + p.y * v.y > 0.0
    };
    (1..160).map(|k| k as f32 * 0.005).find(met).unwrap_or(0.8)
}

/// The fans: the place is the nozzle, the normal the way of that ray, `u` says which fan and which
/// ray of it, `v` how many seconds it has been in the air.
pub(super) fn fans() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (k, (at, way)) in pipes::jets().enumerate() {
        let aside = way.cross(Vec3::Z).normalize_or(Vec3::X).cross(way);
        let aside = way.cross(aside).normalize_or(Vec3::X);
        let base = mesh.vertices.len() as u16;
        for ray in 0..=RAYS {
            let a = (ray as f32 / RAYS as f32 * 2.0 - 1.0) * OPENS[k % OPENS.len()];
            let own = (way * a.cos() + aside * a.sin()).normalize();
            let long = lands(at, own);
            for step in 0..=STEPS {
                mesh.vertices.push(Vertex::new(
                    at.to_array(),
                    own.to_array(),
                    [
                        (k * 32 + ray) as f32,
                        long * (step as f32 / STEPS as f32).powf(1.2),
                    ],
                ));
            }
        }
        let down = STEPS as u16 + 1;
        for ray in 0..RAYS as u16 {
            for step in 0..STEPS as u16 {
                let j = base + ray * down + step;
                mesh.indices
                    .extend([j, j + 1, j + down, j + down, j + 1, j + down + 1]);
            }
        }
    }
    mesh
}

/// What they look like.
pub(super) fn fans_look() -> ShaderMaterial {
    let [a, b, c, d, e, f, g] = OPENS.map(f32::sin);
    clear(format!("{THREAD_WGSL}{PRESS_WGSL}{FAN_WGSL}"))
        .with_uniform(5, [RAYS as f32, 0.0, 0.0, 0.0])
        .with_uniform(6, [a, b, c, d])
        .with_uniform(7, [e, f, g, 0.0])
}

/// Cards that turn to whoever looks: the place is their middle, the normal the way of the nozzle,
/// `u` counts them and their corners.
pub(super) fn breath() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let lip = pipes::lip();
    let drift = (0..DRIFTS).map(|k| {
        let k = k as f32;
        let at = lip + Vec3::new(0.62 * (k * 2.4).sin(), -0.80 + 0.05 * k, 0.24 + 0.24 * k);
        (at, Vec3::Z)
    });
    for (k, (at, way)) in pipes::jets().take(COUGHS).chain(drift).enumerate() {
        let base = mesh.vertices.len() as u16;
        for corner in 0..4 {
            mesh.vertices.push(Vertex::new(
                at.to_array(),
                way.to_array(),
                [(k * 4 + corner) as f32, 0.0],
            ));
        }
        mesh.indices.extend([0, 1, 2, 2, 1, 3].map(|i| base + i));
    }
    mesh
}

/// What they look like.
pub(super) fn breath_look() -> ShaderMaterial {
    clear(format!("{THREAD_WGSL}{BREATH_WGSL}"))
        .with_uniform(5, [COUGHS as f32, DRIFTS as f32, 0.0, 0.0])
}

fn clear(source: String) -> ShaderMaterial {
    ShaderMaterial::new(source)
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(1, lamps::WAY.extend(LAMP).to_array())
        .with_uniform(2, ROOM.extend(0.0).to_array())
        .with_uniform(3, [ARRIVES, JET, 0.0, 0.0])
        .with_uniform(4, pipes::lip().extend(TUBE).to_array())
}

/// The inside of the bore from the lip down, as far up its sides as water comes at it.
pub(super) fn floor() -> MeshData {
    let point = |u: f32, v: f32| {
        let x = u * 2.0 - 1.0;
        let a = -FRAC_PI_2 + x * 1.75;
        let r = TUBE - 0.004 - 0.020 * (1.0 - x * x).max(0.0).powi(2);
        let deep = 3.1 * v.powf(1.3);
        (
            pipes::lip() + Vec3::new(a.cos() * r, a.sin() * r, -0.015 - deep),
            [x, deep],
        )
    };
    let mut mesh = sheet(36, 30, point);
    for v in &mut mesh.vertices {
        let p = Vec3::from(v.pos) - pipes::lip();
        v.normal = (-p.with_z(0.0)).normalize_or(Vec3::Y).to_array();
    }
    super::super::kit::fix_winding(&mut mesh);
    mesh
}

/// The concrete before the mouth, and the top of the step there, which `u` over ten marks.
pub(super) fn ground() -> MeshData {
    let mut batch = super::Batch::new();
    let lip = pipes::lip();
    let slab = |u: f32, v: f32| {
        let p = Vec3::new(lip.x - 2.1 + 4.4 * u, 0.0128, -WALL_Z + 0.02 + 4.1 * v);
        (p, [u, v])
    };
    batch.add(&towards(sheet(1, 1, slab), Vec3::Y), Mat4::IDENTITY);
    let step = slides::step();
    for k in 0..3 {
        let board = |u: f32, v: f32| {
            let p = Vec3::new(
                step.x + (u - 0.5) * 1.352,
                0.2016,
                step.z - 0.195 * (1.0 - k as f32) + (v - 0.5) * 0.184,
            );
            (p, [10.0 + u, v])
        };
        batch.add(&towards(sheet(1, 1, board), Vec3::Y), Mat4::IDENTITY);
    }
    pipes::whole(batch)
}

/// How far the sign can swing towards the netting before its lower edge lies against it, and how
/// much of its swing it comes back with from there.
const NETTED: f32 = 0.022;
const BOUNCE: f32 = 0.30;

/// How far the sign on the gate swings at `now`, about its upper edge: the gate takes it along and
/// then stops. The netting is on the side it goes to at first, and gives it back.
pub(super) fn sign(now: f32) -> f32 {
    let swing = |from: f32, far: f32, lasts: f32| {
        let t = now - from;
        if t <= 0.0 {
            return 0.0;
        }
        far * (t * 4.3).sin() * (-t / lasts).exp()
    };
    // Shaken by the ring first.
    let shaken = 0.018
        * (now * 39.0).sin()
        * super::super::kit::smooth(6.5, 6.7, now)
        * super::super::kit::smooth(7.4, 7.0, now);
    let free = shaken + swing(ARRIVES - 0.88, 0.13, 2.2) - swing(ARRIVES + 0.72, 0.24, 3.4);
    free.min(NETTED - (free - NETTED) * BOUNCE)
}

#[cfg(test)]
mod check {
    use super::*;

    /// Every ray of every fan crosses the mouth and comes down in the bore, not far from its lip.
    #[test]
    fn the_fans_cross_the_mouth() {
        let mesh = fans();
        assert!(mesh.vertices.len() == 7 * (RAYS + 1) * (STEPS + 1));
        for (at, way) in pipes::jets() {
            let end = super::super::fly(at, way, lands(at, way)) - pipes::lip();
            assert!(end.x.hypot(end.y) < TUBE + 0.05 && end.z < -0.2, "{end}");
            assert!((end.with_z(0.0) - (at - pipes::lip()).with_z(0.0)).length() > TUBE);
        }
        let long = mesh.vertices.iter().map(|v| v.uv[1]).fold(0.0, f32::max);
        assert!(long < 0.79, "a ray never comes down");
    }

    /// The sign is still before the water comes near, swings when the gate does and hangs again.
    #[test]
    fn the_sign_swings_and_hangs_still() {
        assert!((0..60).all(|k| sign(k as f32 * 0.1) == 0.0));
        let far = (70..110).map(|k| sign(k as f32 * 0.1).abs());
        assert!((0.10..0.35).contains(&far.fold(0.0, f32::max)));
        assert!(sign(40.0).abs() < 0.001);
    }

    /// It never goes through the netting, and leaves it as gently as a thing that hangs does.
    #[test]
    fn the_sign_stays_on_its_side_of_the_net() {
        let mut last = 0.0;
        for k in 0..4000 {
            let now = sign(k as f32 * 0.01);
            assert!(now <= NETTED + 1e-6, "{now}");
            assert!((now - last).abs() < 0.02, "{k}: from {last} to {now}");
            last = now;
        }
    }
}
