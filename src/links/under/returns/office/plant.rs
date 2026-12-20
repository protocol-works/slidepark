//! What has become of the spider plant in the office.

use relic::prelude::*;

use super::stock::{DEAD_LEAF, LEAF, Set, Stuff, Swatch};
use crate::interact::kit::Parts;
use crate::links::meshkit::hash1;

/// One arching leaf from `root`, `long` metres of it, setting out along `way` and falling with
/// `droop`.
fn blade(parts: &mut Parts, root: Vec3, way: Vec3, long: f32, droop: f32, dead: bool) {
    let [x0, y0, x1, y1] = if dead { DEAD_LEAF } else { LEAF };
    let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
    let wide = 0.011 + 0.004 * long;
    parts.sheet(2, 7, |u, v| {
        let s = long * v;
        let flat = Vec3::new(way.x, 0.0, way.z);
        let p =
            root + flat * (s * (1.0 - 0.28 * v * droop)) + Vec3::Y * (way.y * s - droop * s * s);
        let half = wide * (1.0 - v * v * v) * (0.55 + 1.6 * v).min(1.0);
        let keel = 0.35 * half * (1.0 - (u * 2.0 - 1.0).abs());
        let p = p + side * (half * (u * 2.0 - 1.0)) - Vec3::Y * keel;
        (p, [x0 + (x1 - x0) * u, y0 + (y1 - y0) * v])
    });
}

/// A spider plant that nobody has cut back since: runners with young ones on them hang from
/// `height` to the floor and have gone on along it.
pub(super) fn spider_plant(height: f32) -> Set {
    let mut set = Set::new();
    set.dab(Swatch::Clay, |p| {
        p.turned(
            &[
                (0.0, 0.0),
                (0.075, 0.0),
                (0.105, 0.14),
                (0.114, 0.14),
                (0.114, 0.17),
                (0.100, 0.17),
                (0.096, 0.145),
                (0.0, 0.145),
            ],
            24,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    });
    set.dab(Swatch::Umber, |p| {
        p.rod(Vec3::Y * 0.14, Vec3::Y * 0.152, 0.097, 18);
    });
    let tuft = |parts: &mut Parts, at: Vec3, many: u32, long: f32, seed: u32| {
        for k in 0..many {
            let r = |n: u32| hash1(k * 5 + n, seed);
            let a = k as f32 * 2.399 + 0.5 * r(0);
            let up = 0.35 + 1.15 * r(1);
            let way = Vec3::new(a.cos(), up, a.sin());
            let reach = long * (0.6 + 0.55 * r(2));
            blade(
                parts,
                at,
                way,
                reach,
                (1.5 + 1.7 * r(3)) * 0.42 / long.max(0.2),
                r(4) < 0.13,
            );
        }
    };
    tuft(set.of(Stuff::Props), Vec3::Y * 0.15, 54, 0.62, 90);
    for k in 0..9_u32 {
        let r = |n: u32| hash1(k * 5 + n, 95);
        // All of them towards the light of the slide or the window.
        let a = -0.25 + 2.5 * (k as f32 + 0.6 * r(0)) / 9.0;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let end = if k % 3 == 0 {
            -height + 0.03
        } else {
            -0.35 - (height - 0.5) * r(1)
        };
        let reach = 0.36 + 0.14 * r(2);
        let mut spots = vec![
            Vec3::Y * 0.16,
            out * (reach * 0.55) + Vec3::Y * (0.36 + 0.1 * r(3)),
            out * reach + Vec3::Y * 0.12,
            out * (reach + 0.04) + Vec3::Y * (end * 0.5),
            out * (reach + 0.03) + Vec3::Y * end,
        ];
        if k % 3 == 0 {
            spots.push(out * (reach + 0.32) + Vec3::Y * (end + 0.01));
        }
        let nodes: Vec<Vec3> = spots[2..].to_vec();
        set.dab(Swatch::Manila, |p| {
            p.bent(&spots, 0.0022, 4);
        });
        for (n, at) in nodes.into_iter().enumerate() {
            tuft(
                set.of(Stuff::Props),
                at,
                13,
                0.19 + 0.05 * r(4),
                100 + k * 8 + n as u32,
            );
        }
    }
    set
}
