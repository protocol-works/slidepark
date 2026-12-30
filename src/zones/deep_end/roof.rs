//! What lets the sea in: the glass vault over the bath hall on its painted iron, and the square
//! skylights of the other rooms.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::kit::{Frame, Panel, Sheet, arc, sweep, vault};
use super::{Baths, HALL_Z, ROOM_A, ROOM_C, SPRING, VAULT, sea_over, silt};
use crate::interact::kit::Parts;
use crate::sea;
use crate::zone::Collider;

/// Spacing of the arched ribs; each bay has three panes across it.
const BAY: f32 = 1.755;
/// Daylight that has come through the sea and old glass.
const LIGHT: u32 = 0xdce8ee;
/// Faces of the glass round the vault.
const FACES: u32 = 36;

/// A skylight on a tiled kerb over a flat ceiling.
pub(super) struct Lantern {
    x: (f32, f32),
    z: (f32, f32),
    ceiling: f32,
}

/// Panes of a lantern along `x` and `z`; the shaders know them too.
const PANES: (u32, u32) = (3, 4);

/// The first is as near the hall as it can be: the sun comes from over there, and so lies on the
/// pool and the deck before whoever arrives. The other lights the far and the left wall of its room.
pub(super) const LIGHT_A: Lantern = Lantern {
    x: (-1.6, 2.6),
    z: (6.45, 11.45),
    ceiling: ROOM_A.2,
};
pub(super) const LIGHT_C: Lantern = Lantern {
    x: (-3.05, 0.25),
    z: (-19.1, -14.6),
    ceiling: ROOM_C.2,
};

/// Height of a lantern's kerb.
const KERB: f32 = 0.42;

impl Lantern {
    pub(super) const fn hole(&self) -> ((f32, f32), (f32, f32)) {
        (
            (self.x.0 - 0.03, self.x.1 + 0.03),
            (self.z.0 - 0.03, self.z.1 + 0.03),
        )
    }

    /// Height of its glass.
    pub(super) fn glass(&self) -> f32 {
        self.ceiling + KERB
    }

    pub(super) fn middle(&self) -> Vec3 {
        Vec3::new(
            (self.x.0 + self.x.1) * 0.5,
            self.ceiling,
            (self.z.0 + self.z.1) * 0.5,
        )
    }
}

/// The vault's section as points round its arc, `out` metres outside the glass.
fn arch(out: f32, steps: u32) -> Vec<Vec3> {
    let (half, rise) = VAULT;
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let centre = SPRING + rise - radius;
    let open = (half / radius).asin();
    (0..=steps)
        .map(|k| {
            let a = -open + 2.0 * open * k as f32 / steps as f32;
            Vec3::new(a.sin(), a.cos(), 0.0) * (radius + out) + Vec3::Y * centre
        })
        .collect()
}

/// A square bar `wide` across and `deep`, hanging below the glass, with eased edges.
fn bar(wide: f32, deep: f32) -> Vec<(f32, f32)> {
    let (w, e) = (wide * 0.5, (wide * 0.16).min(0.006));
    vec![
        (0.0, w),
        (deep - e, w),
        (deep, w - e),
        (deep, -w + e),
        (deep - e, -w),
        (0.0, -w),
    ]
}

pub(super) fn build(baths: &mut Baths<'_, '_>) {
    glass(baths);
    silt::build(baths);
    iron(baths);
    for lantern in [&LIGHT_A, &LIGHT_C] {
        skylight(baths, lantern);
    }
    let (z0, z1) = HALL_Z;
    // What comes down through the glass besides the sun, as soft light for the bake: least at the
    // deep end, where the sand lies, and on the side away from the sun.
    let long = (z1 - z0 - 0.4) / 3.0;
    for (x, tilt, side) in [(-2.1_f32, 0.35_f32, 1.0), (2.1, -0.35, 0.6)] {
        let y = vault(VAULT.0, SPRING, VAULT.1, x) - 0.25;
        for (k, strength) in [0.75_f32, 1.5, 2.5].into_iter().enumerate() {
            let at = Vec3::new(x, y, z0 + 0.2 + long * (k as f32 + 0.5));
            baths.baked.rects.push(RectAreaLight::look_at(
                at,
                at + Vec3::new(tilt, -1.0, 0.0),
                LIGHT,
                strength * side,
                3.6,
                long,
            ));
        }
    }
    for (lantern, strength) in [(&LIGHT_A, 6.5), (&LIGHT_C, 4.0)] {
        let at = lantern.middle() + Vec3::Y * (KERB - 0.12);
        baths.baked.rects.push(RectAreaLight::look_at(
            at,
            at - Vec3::Y,
            LIGHT,
            strength,
            lantern.x.1 - lantern.x.0 - 0.1,
            lantern.z.1 - lantern.z.0 - 0.1,
        ));
    }
}

/// A sheet along the vault, `gap` metres under its glass.
pub(super) fn inside_glass(gap: f32) -> Sheet {
    along_vault(0.035 - gap)
}

/// A sheet along the vault, `out` metres outside the line its ribs are built to.
fn along_vault(out: f32) -> Sheet {
    let points = arch(out, FACES);
    let mut sheet = Sheet::new();
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let n = -(b - a).cross(Vec3::NEG_Z).normalize_or(Vec3::Y);
        let corners =
            [(a, HALL_Z.0), (b, HALL_Z.0), (b, HALL_Z.1), (a, HALL_Z.1)].map(|(p, z)| p.with_z(z));
        sheet.quad(corners, n, corners.map(|p| Vec2::new(p.x, p.z)));
    }
    sheet
}

fn glass(baths: &mut Baths<'_, '_>) {
    let sheet = along_vault(0.035);
    baths.skin("sky", sheet.lifted(0.0), &super::then::sky());
    baths.skin("sea", sheet, &sea::overhead(&sea_over(SPRING)));
    // Solid a little inside the panes, in flats.
    for pair in arch(0.12, 6).windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let turn = Quat::from_rotation_z((b.y - a.y).atan2(b.x - a.x));
        baths.colliders.push(Collider::Box {
            center: (a + b) * 0.5 + turn * Vec3::Y * 0.1 + Vec3::Z * (HALL_Z.0 + HALL_Z.1) * 0.5,
            half_extents: Vec3::new(
                (b - a).length() * 0.5 + 0.03,
                0.1,
                (HALL_Z.1 - HALL_Z.0) * 0.5,
            ),
            rotation: turn,
        });
    }
}

fn iron(baths: &mut Baths<'_, '_>) {
    let mut ribs = Sheet::new();
    let (z0, z1) = HALL_Z;
    let bays = ((z1 - z0) / BAY).round() as u32;
    let points = arch(0.03, FACES);
    // Seen along `+Z` the arch runs from right to left, so its inside is on the left.
    let path = |z: f32| -> Vec<Vec3> { points.iter().rev().map(|p| p.with_z(z)).collect() };
    for k in 0..=bays {
        let z = z0 + (z1 - z0) * k as f32 / bays as f32;
        // A tee: a deep web with a flange on its lower edge.
        sweep(&mut ribs, &path(z), false, Vec3::Z, &bar(0.05, 0.15));
        let flange: Vec<(f32, f32)> = bar(0.11, 0.018)
            .iter()
            .map(|(a, b)| (a + 0.145, *b))
            .collect();
        sweep(&mut ribs, &path(z), false, Vec3::Z, &flange);
        if k < bays {
            for j in 1..3 {
                let z = z + BAY * j as f32 / 3.0;
                sweep(&mut ribs, &path(z), false, Vec3::Z, &bar(0.026, 0.05));
            }
        }
    }
    // Purlins along the vault, the ridge the heaviest.
    let mut along = Parts::new();
    for (k, p) in arch(-0.03, 6).iter().enumerate() {
        let (wide, deep) = if k == 3 { (0.07, 0.13) } else { (0.05, 0.09) };
        let edge = k == 0 || k == 6;
        let radius = (VAULT.0 * VAULT.0 + VAULT.1 * VAULT.1) / (2.0 * VAULT.1);
        let centre = Vec3::Y * (SPRING + VAULT.1 - radius);
        let out = (*p - centre).normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_arc(Vec3::Y, out);
        let size = if edge {
            Vec3::new(0.1, 0.12, z1 - z0)
        } else {
            Vec3::new(wide, deep, z1 - z0)
        };
        let at = p.with_z((z0 + z1) * 0.5);
        along.block(size, 0.008, at, turn);
        // A gusset with four bolts where a rib crosses, or a kerb shoe bracket at the vault edges.
        for j in 0..=bays {
            let z = z0 + (z1 - z0) * j as f32 / bays as f32;
            if j == 0 || j == bays {
                continue;
            }
            if edge {
                // Cast-iron shoe bracket anchoring each arched rib to the tiled kerb.
                let side = if k == 0 { -1.0_f32 } else { 1.0 };
                let shoe = Vec3::new(side * (VAULT.0 - 0.055), SPRING - 0.065, z);
                along.cuboid(Vec3::new(0.11, 0.15, 0.13), shoe, Quat::IDENTITY);
                along.cuboid(
                    Vec3::new(0.15, 0.022, 0.18),
                    Vec3::new(side * (VAULT.0 - 0.075), SPRING - 0.145, z),
                    Quat::IDENTITY,
                );
                let bolt_turn = Quat::from_rotation_z(side * FRAC_PI_2);
                for dz in [-0.052_f32, 0.052] {
                    along.turned(
                        &[(0.011, 0.0), (0.011, 0.009), (0.0, 0.011)],
                        6,
                        Vec3::new(side * (VAULT.0 - 0.11), SPRING - 0.075, z + dz),
                        bolt_turn,
                    );
                }
                continue;
            }
            let at = p.with_z(z) - out * 0.085;
            along.cuboid(Vec3::new(0.2, 0.012, 0.16), at, turn);
            for (dx, dz) in [
                (-0.075, -0.055),
                (0.075, -0.055),
                (-0.075, 0.055),
                (0.075, 0.055),
            ] {
                let at = at + turn * Vec3::new(dx, -0.008, dz);
                along.turned(
                    &[(0.0, -0.012), (0.012, -0.01), (0.014, 0.004), (0.0, 0.004)],
                    6,
                    at,
                    turn,
                );
            }
        }
    }
    let paint = iron_paint(baths);
    for mesh in ribs.finish() {
        baths.fitting("ribs", mesh, paint);
    }
    baths.fitting("purlins", along.mesh(), paint);
}

/// White paint on wrought iron, coming away in rust.
fn iron_paint(baths: &mut Baths<'_, '_>) -> StandardMaterial {
    let mut paint = baths.mats.paint;
    paint = paint.with_color_hex(0xc3cfc6);
    paint
}

fn skylight(baths: &mut Baths<'_, '_>, lantern: &Lantern) {
    let (x, z, y) = (lantern.x, lantern.z, lantern.ceiling);
    let top = y + KERB;
    let mut kerb = Sheet::new();
    for (frame, u) in [
        (Frame::wall_x(x.0, 1.0), (-z.1, -z.0)),
        (Frame::wall_x(x.1, -1.0), z),
        (Frame::wall_z(z.0, 1.0), x),
        (Frame::wall_z(z.1, -1.0), (-x.1, -x.0)),
    ] {
        Panel {
            frame,
            u,
            v: (y + 0.1, top),
            holes: &[],
            vault: None,
        }
        .add_to(&mut kerb);
    }
    baths.tiled("kerb", kerb, baths.mats.wall);
    // The bullnose round its lower edge; from below, the ceiling is on the left.
    let mut trim = Sheet::new();
    let corners = [(x.0, z.0), (x.0, z.1), (x.1, z.1), (x.1, z.0)].map(|(x, z)| Vec3::new(x, y, z));
    let mut section = vec![(0.0, -0.11), (0.0, -0.03)];
    section.extend(arc((0.03, -0.026), 0.03, PI, FRAC_PI_2, 6));
    section.extend([(0.147, 0.004), (0.15, -0.002)]);
    sweep(&mut trim, &corners, true, Vec3::NEG_Y, &section);
    baths.tiled("kerb-trim", trim, baths.mats.trim);

    let mut pane = Sheet::new();
    let c = [(x.0, z.0), (x.1, z.0), (x.1, z.1), (x.0, z.1)].map(|(x, z)| Vec3::new(x, top, z));
    pane.quad(c, Vec3::NEG_Y, c.map(|p| Vec2::new(p.x, p.z)));
    baths.skin("sky", pane.lifted(0.0), &super::then::sky());
    baths.skin("sea", pane, &sea::overhead(&sea_over(top)));

    let mut bars = Parts::new();
    let middle = lantern.middle().with_y(top - 0.03);
    let (w, d) = (x.1 - x.0, z.1 - z.0);
    for k in 0..=PANES.0 {
        let edge = k == 0 || k == PANES.0;
        let at = middle.with_x(x.0 + w * k as f32 / PANES.0 as f32);
        let wide = if edge { 0.09 } else { 0.045 };
        bars.block(Vec3::new(wide, 0.06, d), 0.006, at, Quat::IDENTITY);
    }
    for k in 0..=PANES.1 {
        let edge = k == 0 || k == PANES.1;
        let at = middle.with_z(z.0 + d * k as f32 / PANES.1 as f32);
        let wide = if edge { 0.09 } else { 0.045 };
        bars.block(Vec3::new(w, 0.056, wide), 0.006, at, Quat::IDENTITY);
    }
    let paint = iron_paint(baths);
    baths.fitting("bars", bars.mesh(), paint);
    baths.solid(Vec3::new(x.0, top, z.0), Vec3::new(x.1, top + 0.3, z.1));
}
