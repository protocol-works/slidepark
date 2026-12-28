//! What is left of the sky today: the painted cloth, torn, its bare back, and the corners that hang out
//! of it.

use relic::prelude::*;

use super::{HALL, HORIZON, LINE, TOP, hangs, picture, v};
use crate::assets::TexKind;
use crate::interact::kit::{Parts, plain};
use crate::interact::things::unshadowed;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::pier::plan::{CLOTH, FLOOR};
use crate::zones::pier::shell::Set;

/// Corners torn out of it, in the pixels of the picture: a slit across, from the left, and one down
/// from its end, how long each is.
const CORNERS: [(f32, f32, f32, f32); 7] = [
    (166.0, 186.0, 74.0, 60.0),
    (566.0, 84.0, 46.0, 84.0),
    (836.0, 214.0, 84.0, 92.0),
    (300.0, 18.0, 52.0, 50.0),
    (948.0, 126.0, 50.0, 40.0),
    (700.0, 300.0, 42.0, 52.0),
    (462.0, 196.0, 34.0, 44.0),
];

/// The point of the canvas at a pixel of the picture.
fn point(x: f32, y: f32) -> Vec2 {
    let (u, w) = (x / 1024.0, y / 576.0);
    let up = if w < LINE {
        HORIZON + (1.0 - w / LINE) * (TOP - HORIZON)
    } else {
        HORIZON - (w - LINE) / (1.0 - LINE) * (HORIZON - FLOOR)
    };
    Vec2::new(-HALL + 2.0 * HALL * u, up)
}

/// It has hung there for eighty-nine years, and hangs in bellies by now.
fn sags(x: f32, y: f32) -> f32 {
    let low = ((TOP - y) / 9.0).clamp(0.0, 1.0);
    hangs(x, y) + low * (0.10 * (x * 1.3 + 0.6).sin() + 0.05 * (x * 3.1 + y * 0.8).sin())
}

/// Hangs it.
pub fn build(
    set: &mut Set<'_>,
    ctx: &mut BuildCtx<'_>,
    pieces: [((f32, f32), (f32, f32)); 4],
) -> BuildResult<()> {
    let mut skin = |name: &str| -> BuildResult<StandardMaterial> {
        let map = ctx.texture(set.scene, name, TexKind::Color)?;
        Ok(plain(0xffffff, 0.95, 0.0)
            .with_albedo_map(map)
            .with_alpha_cutoff(0.5))
    };
    // The raw side is a little larger than the painted one, so that every tear shows the threads.
    let (paint, raw) = (
        skin("rag_albedo.png")?,
        skin("rag_back.png")?.with_double_sided(true),
    );
    for (skin, z) in [(paint, CLOTH - 0.04), (raw, CLOTH - 0.062)] {
        for ((x0, y0), (x1, y1)) in pieces {
            let mut parts = Parts::new();
            // Never across the horizon, where the picture has a kink.
            let bend = HORIZON.clamp(y0, y1);
            for (y0, y1) in [(y0, bend), (bend, y1)] {
                if y1 - y0 < 0.001 {
                    continue;
                }
                let across = ((x1 - x0) * 3.0).ceil() as u32;
                let along = ((y1 - y0) * 2.0).ceil() as u32;
                parts.sheet(across, along, |a, b| {
                    let (x, y) = (x0 + (x1 - x0) * a, y0 + (y1 - y0) * b);
                    (v(x, y, z + sags(x, y)), picture(x, y))
                });
            }
            let node = set.trim(parts, skin, "today-sky");
            unshadowed(set.scene, node);
        }
    }
    let mut flaps = Parts::new();
    for (x, y, w, h) in CORNERS {
        // It has folded over the line between the ends of the two slits, and shows its back.
        let (a, b, tip) = (point(x, y), point(x + w * 0.93, y + h), point(x + w, y));
        let hinge = (b - a).normalize_or(Vec2::NEG_Y);
        let foot = a + hinge * (tip - a).dot(hinge);
        let over = foot - (tip - foot);
        flaps.sheet(8, 8, |i, j| {
            // `j` from the hinge out to the tip, and narrower on the way there.
            let on = a.lerp(b, i);
            let p = on.lerp(over, j);
            // Its weight pulls the tip down.
            let p = p - Vec2::Y * (0.10 * j * j);
            let curl = 0.015 + 0.16 * (j * 2.6).sin().max(0.0) + 0.05 * j * (i * 7.0).sin();
            (
                v(p.x, p.y, CLOTH - 0.03 + sags(on.x, on.y) + curl),
                [p.x, p.y],
            )
        });
    }
    let raw = (set.skins.canvas)
        .with_color_hex(0xb9aa8e)
        .with_double_sided(true);
    let node = set.trim(flaps, raw, "today-flaps");
    unshadowed(set.scene, node);
    Ok(())
}
