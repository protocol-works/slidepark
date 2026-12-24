//! What shuts the ways nobody is to take: the lid of a film can on the second mouth on every night but its own,
//! with lengths of film drawn across it, and the lid of the slide everybody comes out of, which is shut before
//! anybody has, then lies back on its tube until the great clock is there and falls shut again.

use std::f32::consts::PI;

use relic::prelude::*;

use super::plan::{self, OPENING, PIER, THROUGH, arch};
use super::rig::place;
use super::set::{Set, Stick};
use super::state::Terminus;
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::zone::{BuildCtx, BuildResult, yaw_forward};

/// How far the lid lies back over the tube, and how large it is.
const BACK: f32 = 1.80;
const WIDE: f32 = 0.99;
/// Seconds it takes to fall, and to come to rest after that.
pub const FALLS: f32 = 0.95;

/// How large the lid of the film can is, and how far before the mouth its back is and the film on it: in front of the
/// lip. What is behind that is taken away when the rides are joined on, and one would see it all go.
const TIN: f32 = 1.06;
const BEFORE: (f32, f32) = (0.02, 0.150);
/// How far it leans over when it stands beside its mouth.
const LEANS: f32 = 0.30;

/// What of it moves.
pub struct Shut {
    lid: [NodeId; 2],
    tin: NodeId,
    strips: [NodeId; 3],
}

/// Where the lid of the film can is on visit `lit`, and which way it looks: on the mouth, or on its own night on the
/// ground, against the pier.
fn tin(lit: u8) -> (Vec3, Vec3) {
    let out = -THROUGH[1];
    if lit != 1 {
        return (plan::exits()[1].mouth + out * BEFORE.0, out);
    }
    let pier = arch(1) + THROUGH[1].cross(Vec3::Y) * (OPENING + PIER * 0.5);
    let off = PIER * 0.5 + 0.10 + TIN * LEANS.sin();
    (
        pier + out * off + Vec3::Y * TIN * LEANS.cos(),
        out * LEANS.cos() + Vec3::Y * LEANS.sin(),
    )
}

/// How far from the mouth it is on visit `lit`: what keeps everybody off it goes with it.
pub fn aside(lit: u8) -> Vec3 {
    tin(lit).0 - tin(0).0
}

/// The hinge of the lid, over the lip of the slide, and which way that looks.
pub fn hinge() -> (Vec3, Vec3) {
    let come = plan::arrival();
    let ahead = yaw_forward(come.yaw);
    let lip = come.position - ahead * 1.2 + Vec3::Y;
    (lip + Vec3::Y * (WIDE + 0.04) + ahead * 0.10, ahead)
}

/// How far the lid is up `since` seconds after it was let go: it knocks twice.
pub fn lid(since: Option<f32>) -> f32 {
    let Some(t) = since else {
        return BACK;
    };
    let k = t / FALLS;
    if k < 1.0 {
        return BACK * (1.0 - k * k * k);
    }
    let after = t - FALLS;
    0.16 * (-after * 3.6).exp() * (after * 7.0).sin().abs()
}

impl Shut {
    pub fn new(set: &mut Set<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let strips = film(set, ctx)?;
        let tin = can(set);
        let (mut boards, mut iron) = (Parts::new(), Parts::new());
        // Boards side by side, each as long as the round is there. It hangs from the origin along `-Y` and
        // looks along `-Z`.
        const BOARDS: usize = 9;
        let middle = Vec3::NEG_Y * (WIDE + 0.04);
        for k in 0..BOARDS {
            let wide = 2.0 * WIDE / BOARDS as f32;
            let x = -WIDE + wide * (k as f32 + 0.5);
            let half = (WIDE * WIDE - x * x).max(0.02).sqrt();
            super::set::block(
                &mut boards,
                Vec3::new(wide - 0.008, half * 2.0, 0.040),
                0.005,
                middle + Vec3::X * x,
                Quat::IDENTITY,
            );
        }
        iron.ring(middle, Vec3::Z, WIDE + 0.015, 0.022);
        for y in [-0.45, 0.45] {
            let half = (WIDE * WIDE - y * y).sqrt();
            for z in [-0.028, 0.028] {
                super::set::block(
                    &mut iron,
                    Vec3::new(half * 2.0, 0.075, 0.012),
                    0.003,
                    middle + Vec3::new(0.0, y, z),
                    Quat::IDENTITY,
                );
            }
            for k in 0..5 {
                let x = (k as f32 - 2.0) * 0.38;
                super::set::stud(&mut iron, middle + Vec3::new(x, y, -0.036), 0.014);
            }
        }
        // The straps of the hinge, and a ring to lift it by.
        for x in [-0.26, 0.26] {
            super::set::block(
                &mut iron,
                Vec3::new(0.07, 0.34, 0.012),
                0.003,
                Vec3::new(x, -0.16, -0.028),
                Quat::IDENTITY,
            );
            iron.stick(
                Vec3::new(x - 0.06, 0.0, 0.0),
                Vec3::new(x + 0.06, 0.0, 0.0),
                0.028,
                10,
            );
        }
        iron.ring(
            middle - Vec3::Y * 0.72 - Vec3::Z * 0.045,
            Vec3::Z,
            0.07,
            0.011,
        );
        let (wood, black) = (set.skins.slats, set.skins.black);
        Ok(Self {
            lid: [
                set.put(boards, wood, "terminus-cap", 0),
                set.put(iron, black, "terminus-cap-iron", 0),
            ],
            tin,
            strips,
        })
    }

    pub fn show(&self, scene: &mut Scene, now: &Terminus) {
        let (at, ahead) = hinge();
        let turn =
            Quat::from_rotation_arc(Vec3::NEG_Z, ahead) * Quat::from_rotation_x(-lid(now.capped));
        for node in self.lid {
            place(scene, node, at, turn, Vec3::ONE);
        }
        let (at, out) = tin(now.lit);
        let turn = Quat::from_rotation_arc(Vec3::Y, out);
        place(scene, self.tin, at, turn, Vec3::ONE);
        for node in self.strips {
            scene.set_visible(node, now.lit != 1);
        }
    }
}

/// The lid of a film can as large as the mouth, pressed out of tin: it lies on the origin and looks along `+Y`.
fn can(set: &mut Set<'_>) -> NodeId {
    let mut parts = Parts::new();
    parts.turned(
        &[
            (TIN - 0.025, 0.0),
            (TIN, 0.0),
            (TIN, 0.055),
            (TIN - 0.012, 0.072),
            (TIN - 0.05, 0.080),
            (TIN - 0.09, 0.076),
            (TIN - 0.13, 0.066),
            (0.62, 0.066),
            (0.60, 0.080),
            (0.55, 0.080),
            (0.53, 0.066),
            (0.24, 0.066),
            (0.22, 0.088),
            (0.0, 0.088),
        ],
        48,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    // The back of it, for whoever sees it from beside.
    parts.turned(
        &[(0.0, 0.060), (TIN - 0.03, 0.060)],
        48,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    // Pale: against a dark mouth one has to see by night that it is a lid.
    let tin = (set.skins.zinc)
        .with_color_hex(0xaab2b4)
        .with_roughness(0.46);
    set.put(parts, tin, "terminus-cap-tin", 0)
}

/// Three lengths of film across the second mouth, drawn tight, one over the other: the pictures, the edges of it
/// and the nails.
fn film(set: &mut Set<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<[NodeId; 3]> {
    let picture = ctx.assets.texture("house/reel.jpg", TexKind::Color)?;
    let picture = register(set.scene, &picture);
    let mut lit = StandardMaterial::new([0.7, 0.6, 0.5], 0.0, 0.3)
        .with_albedo_map(picture)
        .with_emissive_map(picture)
        .with_emissive(0.30)
        .with_rim(0.0);
    lit.double_sided = true;
    let (mut frames, mut edges, mut nails) = (Parts::new(), Parts::new(), Parts::new());
    let ahead = THROUGH[1];
    let mouth = plan::exits()[1].mouth - ahead * BEFORE.1;
    let across = ahead.cross(Vec3::Y);
    let strips = [(0.42, 0.10), (-0.30, -0.42), (-0.08, 0.60)];
    for (n, (high, lean)) in strips.into_iter().enumerate() {
        let way = (across + Vec3::Y * lean).normalize_or(across);
        let up = ahead.cross(way) * -1.0;
        let middle = mouth + Vec3::Y * high * 0.8 - ahead * 0.012 * n as f32;
        // Made fast a little outside the lip on either side.
        let off = (middle - mouth).dot(up);
        let along = (middle - mouth).dot(way);
        let half = (1.0 - off * off).max(0.1).sqrt();
        let (from, to) = (-half - along, half - along);
        let on = |t: f32, y: f32, out: f32| {
            // Drawn tight, and twisted a little on the way.
            let twist = 0.16 * ((t * 2.6 + n as f32) * 1.3).sin() * (t * PI).sin();
            middle + way * (from + (to - from) * t) + up * y + ahead * (y * twist + out)
        };
        const PICTURES: u32 = 7;
        for k in 0..PICTURES {
            let (col, row) = ((k + n as u32) % 3, (k + 2 * n as u32) % 5);
            frames.sheet(2, 1, |u, v| {
                let t = (k as f32 + 0.05 + 0.90 * u) / PICTURES as f32;
                let uv = [
                    (col as f32 + 0.02 + 0.96 * u) / 3.0,
                    (row as f32 + 0.98 - 0.96 * v) / 5.0,
                ];
                (on(t, 0.105 * (2.0 * v - 1.0), 0.0), uv)
            });
        }
        edges.sheet(14, 1, |u, v| {
            (on(u, 0.145 * (2.0 * v - 1.0), 0.004), [u * 9.0, v])
        });
        for t in [0.0, 1.0] {
            nails.stick(on(t, 0.155, -0.01), on(t, -0.155, -0.01), 0.013, 8);
        }
    }
    let mut celluloid = StandardMaterial::from_hex(0x1c120c)
        .with_roughness(0.25)
        .with_clearcoat(0.8, 0.1)
        .with_rim(0.0);
    celluloid.double_sided = true;
    let brass = set.skins.brass;
    Ok([
        set.lit(frames, lit, "terminus-cap-film", 0),
        set.lit(edges, celluloid, "terminus-cap-strip", 0),
        set.lit(nails, brass, "terminus-cap-nails", 0),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lid_falls_shut_and_stays_shut() {
        assert_eq!(lid(None), BACK);
        assert!(lid(Some(0.0)) > BACK - 1e-4);
        assert!(lid(Some(FALLS)) < 1e-3);
        assert!(lid(Some(6.0)) < 1e-3);
    }

    /// Open it lies over the tube and not in the way of whoever comes out.
    #[test]
    fn the_open_lid_is_behind_the_lip() {
        let (at, ahead) = hinge();
        let turn = Quat::from_rotation_arc(Vec3::NEG_Z, ahead) * Quat::from_rotation_x(-BACK);
        let end = at + turn * (Vec3::NEG_Y * WIDE * 2.0);
        assert!((end - at).dot(ahead) < 0.0 && end.y > at.y, "{end}");
    }

    /// On the first night both mouths one could walk into are shut, and the second is open on its own night only.
    #[test]
    fn every_mouth_is_shut_until_its_night() {
        let first = Terminus::default();
        assert!(lid(first.capped) < 1e-3, "nobody has come by slide yet");
        let mouth = plan::exits()[1].mouth;
        for lit in [0, 2, 3] {
            let (at, out) = tin(lit);
            let off = at - mouth;
            // All of it is on this side of the mouth, and the rays the rides are joined by go the other way.
            assert!(off.dot(THROUGH[1]) < 0.0, "visit {lit}: {off}");
            assert!(off.length() < 0.1 && out.dot(THROUGH[1]) < -0.99);
        }
        let (at, _) = tin(1);
        assert!(at.y < 1.1 && at.distance(mouth) > 2.6, "{at}");
    }
}
