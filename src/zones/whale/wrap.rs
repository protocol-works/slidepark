//! What the whale was delivered in: torn film, webbing straps with their ratchets, the pallet
//! they were lashed to, foam, stickers, lifting eyes and the cut ends of the cables.

mod pallet;
mod stickers;

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::body::{self, Skinned, normal, skin};
use super::kit::{Batch, Eased, Rng, extrude, fix_winding, sheet, smooth};
use super::swim::{self, LINKS, LOOSE, PALLET};
use crate::interact::kit::Parts;

use pallet::{PALLET_HIGH, on_pallet, pallet_edge};
pub use pallet::{card, foam, pallet};
pub use stickers::stickers;

/// Where the film starts and ends.
const FILM: (f32, f32) = (0.325, 0.628);
/// Where the straps go round: the two that hold the pallet, and one more.
const PALLET_STRAPS: [f32; 2] = [0.374, 0.476];
const BELLY_STRAP: f32 = 0.572;

type Bound = ([u16; 4], [f32; 4]);

/// Binds a point to the spine at its own place along the body.
fn by_place(p: Vec3) -> Bound {
    swim::along(p.z / body::LENGTH + 0.5)
}

/// How far round her one groove of the throat goes.
const GROOVE: f32 = TAU / body::GROOVES;

/// The skin without its grooves, as something taut lies on it, and the way that faces. Both are
/// measured over just one groove: what follows the way the skin itself faces leans to and fro from
/// one groove to the next, and a sheet that does folds back over itself.
fn taut(s: f32, a: f32) -> (Vec3, Vec3) {
    const PLACES: usize = 6;
    let all: [Vec3; PLACES] =
        std::array::from_fn(|k| skin(s, a + ((k as f32 + 0.5) / PLACES as f32 - 0.5) * GROOVE));
    let mean = all.into_iter().sum::<Vec3>() / PLACES as f32;
    let along = skin((s + 0.0025).min(body::STUMP), a) - skin(s - 0.0025, a);
    let round = skin(s, a + GROOVE * 0.5) - skin(s, a - GROOVE * 0.5);
    let n = along.cross(round).normalize_or(Vec3::Y);
    let n = if n.dot(mean.with_z(0.0)) < 0.0 { -n } else { n };
    let proud = all
        .into_iter()
        .map(|p| (p - mean).dot(n))
        .fold(0.0, f32::max);
    (mean + n * (proud * 0.8), n)
}

/// The wrapping still on it: a sleeve of film round its middle, slack and creased. Where it is
/// torn away its texture says.
pub fn film() -> Skinned {
    let mut out = Skinned::default();
    let point = |u: f32, v: f32| {
        let (s, a) = (FILM.0 + (FILM.1 - FILM.0) * u, v * TAU);
        // Creases spiral round it; under the belly it sags.
        let crease = (a * 5.0 + u * 23.0).sin() * 0.5 + (a * 9.0 - u * 31.0).sin() * 0.3;
        let sag = 0.035 * smooth(2.2, PI, if a > PI { TAU - a } else { a });
        let (on, n) = taut(s, a);
        (on + n * (0.030 + 0.007 * crease + sag), [u, v])
    };
    out.add(sheet(90, 84, point), by_place);
    out
}

/// A strip of film or webbing that hangs from bones of its own: modelled along `+Z` from its
/// root, `width` wide, its bones starting at `first`.
fn strip(
    width: f32,
    link: f32,
    first: u16,
    rect: [f32; 4],
    ragged: f32,
    thick: f32,
) -> (MeshData, Vec<Bound>) {
    let length = link * LINKS as f32;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut bones = Vec::new();
    const ACROSS: u32 = 6;
    const ALONG: u32 = 30;
    let sides: &[f32] = if thick > 0.0 { &[1.0, -1.0] } else { &[1.0] };
    for side in sides {
        let base = mesh.vertices.len() as u16;
        for j in 0..=ALONG {
            let v = j as f32 / ALONG as f32;
            let narrow = 1.0 - ragged * (0.35 * v + 0.12 * (v * 17.0).sin() * v);
            for i in 0..=ACROSS {
                let u = i as f32 / ACROSS as f32;
                let x = (u - 0.5) * width * narrow + ragged * 0.10 * (v * 5.0).sin() * v;
                let curl = ragged * 0.06 * ((u - 0.5) * 2.0).powi(2) * (0.3 + v);
                let z = v * length;
                let p = Vec3::new(x, curl + side * thick * 0.5, z);
                let n = Vec3::new(-curl * 3.0 * (u - 0.5), *side, 0.0).normalize();
                let uv = [
                    rect[0] + (rect[2] - rect[0]) * v,
                    rect[1] + (rect[3] - rect[1]) * u,
                ];
                mesh.vertices
                    .push(Vertex::new(p.to_array(), n.to_array(), uv));
                bones.push(link_bones(z, link, first));
            }
        }
        for j in 0..ALONG as u16 {
            for i in 0..ACROSS as u16 {
                let a = base + j * (ACROSS as u16 + 1) + i;
                let (b, c, d) = (a + 1, a + ACROSS as u16 + 1, a + ACROSS as u16 + 2);
                mesh.indices.extend([a, b, c, b, d, c]);
            }
        }
    }
    fix_winding(&mut mesh);
    (mesh, bones)
}

/// The bones of a loose end that a point `z` metres down it follows.
fn link_bones(z: f32, link: f32, first: u16) -> Bound {
    let f = (z / link - 0.5).clamp(0.0, (LINKS - 1) as f32);
    let i = (f as usize).min(LINKS - 2);
    let t = f - i as f32;
    let t = t * t * (3.0 - 2.0 * t);
    (
        [first + i as u16, first + i as u16 + 1, 0, 0],
        [1.0 - t, t, 0.0, 0.0],
    )
}

fn append(out: &mut Skinned, mesh: MeshData, bound: Vec<Bound>) {
    let mut next = bound.into_iter();
    let order = std::cell::RefCell::new(&mut next);
    out.add(mesh, |_| {
        order
            .borrow_mut()
            .next()
            .unwrap_or(([0; 4], [1.0, 0.0, 0.0, 0.0]))
    });
}

/// How many of the loose ends are film; then come the strap tails, then the cables.
const FILM_ENDS: usize = 7;
const STRAP_ENDS: usize = 3;

/// The torn strips of film that stream behind it.
pub fn streamers() -> Skinned {
    let mut out = Skinned::default();
    let mut rng = Rng::new(5);
    for (k, end) in LOOSE.iter().enumerate().take(FILM_ENDS) {
        let width = rng.range(0.34, 0.72);
        let v = 0.1 + 0.11 * k as f32;
        let rect = [0.30, v, 0.97, v + 0.10];
        let (mesh, bound) = strip(width, end.link, (k * LINKS) as u16, rect, 1.0, 0.0);
        append(&mut out, mesh, bound);
    }
    out
}

/// The loose tails of the straps.
pub fn tails() -> Skinned {
    let mut out = Skinned::default();
    for (k, end) in LOOSE.iter().enumerate().skip(FILM_ENDS).take(STRAP_ENDS) {
        let length = end.link * LINKS as f32;
        let first = (k * LINKS) as u16;
        let (mesh, bound) = strip(
            WEB,
            end.link,
            first,
            [0.0, 0.0, length / WEB_REPEAT, 1.0],
            0.0,
            0.004,
        );
        append(&mut out, mesh, bound);
    }
    out
}

/// The cut ends of the cables it once hung from, frayed where the cutter went through.
pub fn cables() -> Skinned {
    let mut out = Skinned::default();
    let mut rng = Rng::new(23);
    for (k, end) in LOOSE.iter().enumerate().skip(FILM_ENDS + STRAP_ENDS) {
        let length = end.link * LINKS as f32;
        let mut rope = Parts::new();
        let cuts = 12;
        let points: Vec<Vec3> = (0..=cuts)
            .map(|i| Vec3::Z * (length * i as f32 / cuts as f32))
            .collect();
        rope.bent(&points, 0.0085, 8);
        // Pressed sleeve by the shackle.
        rope.rod(Vec3::Z * 0.05, Vec3::Z * 0.13, 0.016, 10);
        for _ in 0..9 {
            let a = rng.range(0.0, TAU);
            let spread = rng.range(0.01, 0.035);
            let tip = Vec3::new(
                a.cos() * spread,
                a.sin() * spread,
                length + rng.range(0.03, 0.075),
            );
            rope.rod(
                Vec3::new(a.cos() * 0.004, a.sin() * 0.004, length - 0.02),
                tip,
                0.0016,
                4,
            );
        }
        let first = (k * LINKS) as u16;
        let link = end.link;
        out.add(rope.mesh(), |p| link_bones(p.z.max(0.0), link, first));
    }
    out
}

/// Width of the webbing, and the length one repeat of its weave covers.
const WEB: f32 = 0.072;
const WEB_REPEAT: f32 = 0.29;

/// A flat band through `points`, each with the way it faces, `width` wide and `thick` through.
fn band(points: &[(Vec3, Vec3)], width: f32, thick: f32, repeat: f32) -> MeshData {
    let last = points.len() - 1;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut gone = 0.0;
    for (i, (p, n)) in points.iter().enumerate() {
        if i > 0 {
            gone += (*p - points[i - 1].0).length();
        }
        let way = points[(i + 1).min(last)].0 - points[i.saturating_sub(1)].0;
        let side = way.cross(*n).normalize_or(Vec3::Z);
        let u = gone / repeat;
        let (half, t) = (side * (width * 0.5), *n * (thick * 0.5));
        for (q, normal, v) in [
            (*p - half + t, *n, 0.0),
            (*p + half + t, *n, 1.0),
            (*p - half - t, -*n, 0.0),
            (*p + half - t, -*n, 1.0),
            (*p - half + t, -side, 0.0),
            (*p - half - t, -side, 0.04),
            (*p + half + t, side, 1.0),
            (*p + half - t, side, 0.96),
        ] {
            mesh.vertices
                .push(Vertex::new(q.to_array(), normal.to_array(), [u, v]));
        }
    }
    for i in 0..last as u16 {
        for pair in 0..4 {
            let a = i * 8 + pair * 2;
            mesh.indices.extend([a, a + 1, a + 8, a + 8, a + 1, a + 9]);
        }
    }
    fix_winding(&mut mesh);
    mesh
}

/// Round the body at `s` from `from` to `to`, `off` proud of it.
fn round(s: f32, from: f32, to: f32, steps: u32, off: f32) -> Vec<(Vec3, Vec3)> {
    (0..=steps)
        .map(|k| {
            let a = from + (to - from) * k as f32 / steps as f32;
            let (on, n) = taut(s, a);
            (on + n * off, n)
        })
        .collect()
}

/// Where a pallet strap lets go of the body.
const FREE: f32 = 2.20;

/// What a strap round her at `s` follows, `t` of the way from her to the pallet. All across it is
/// bound alike: webbing does not get narrower where her skin does as she bends.
fn held(s: f32, t: f32) -> Bound {
    let (bones, weights) = swim::along(s);
    let mut weights = weights.map(|w| w * (1.0 - t));
    weights[3] = t;
    ([bones[0], bones[1], bones[2], PALLET as u16], weights)
}

/// The straps: two over the back and down under the pallet, one right round.
pub fn straps() -> Skinned {
    let mut out = Skinned::default();
    let lay = |out: &mut Skinned, way: &[((Vec3, Vec3), Bound)]| {
        let points: Vec<_> = way.iter().map(|(point, _)| *point).collect();
        // A band has eight corners at every point of its way.
        let bound = way.iter().flat_map(|(_, b)| std::iter::repeat_n(*b, 8));
        append(out, band(&points, WEB, 0.004, WEB_REPEAT), bound.collect());
    };
    let belly: Vec<_> = round(BELLY_STRAP, 0.0, TAU, 104, 0.046)
        .into_iter()
        .map(|point| (point, held(BELLY_STRAP, 0.0)))
        .collect();
    lay(&mut out, &belly);
    for s in PALLET_STRAPS {
        // In one piece from one edge of the pallet over her back to the other.
        let down = |side: f32| {
            let (on, n) = taut(s, FREE * side);
            let (top, edge) = (on + n * 0.046, pallet_edge(s, side));
            (1..=10).map(move |k| {
                let t = k as f32 / 10.0;
                // It blows out a little between its ends, and twists flat to the pallet.
                let bow = Vec3::X * (side * 0.035 * (t * PI).sin());
                let faces = n.lerp(Vec3::X * side, t).normalize();
                ((top.lerp(edge, t) + bow, faces), held(s, t))
            })
        };
        let mut way: Vec<_> = down(-1.0).collect();
        way.reverse();
        let over = round(s, -FREE, FREE, 80, 0.046);
        way.extend(over.into_iter().map(|point| (point, held(s, 0.0))));
        way.extend(down(1.0));
        lay(&mut out, &way);
        // Round the pallet's edges and under it.
        let (a, b) = (pallet_edge(s, -1.0), pallet_edge(s, 1.0));
        let low = -Vec3::Y * (PALLET_HIGH + 0.012);
        let under = [
            (a, Vec3::NEG_X),
            (a + low * 0.5, Vec3::NEG_X),
            (
                a + low + Vec3::new(0.004, 0.0, 0.0),
                Vec3::new(-0.7, -0.7, 0.0),
            ),
            (a.lerp(b, 0.1) + low, Vec3::NEG_Y),
            (a.lerp(b, 0.9) + low, Vec3::NEG_Y),
            (
                b + low - Vec3::new(0.004, 0.0, 0.0),
                Vec3::new(0.7, -0.7, 0.0),
            ),
            (b + low * 0.5, Vec3::X),
            (b, Vec3::X),
        ];
        out.add(band(&under, WEB, 0.004, WEB_REPEAT), on_pallet);
    }
    out
}

/// The steel on it: ratchets, lifting eyes with their shackles, the bolts of the flippers'
/// collars. `(steel, zinc-plated)`.
pub fn ironwork() -> Skinned {
    let mut out = Skinned::default();
    for (s, a) in [
        (BELLY_STRAP, 1.22),
        (PALLET_STRAPS[0], -1.32),
        (PALLET_STRAPS[1], 1.14),
    ] {
        let (on, n) = taut(s, a);
        let at = on + n * 0.062;
        let along = (skin(s, a + 0.05) - skin(s, a - 0.05)).normalize_or(Vec3::X);
        let turn = Quat::from_mat3(&relic::core::glam::Mat3::from_cols(
            along,
            n,
            along.cross(n),
        ));
        out.add(ratchet(at, turn).mesh(), by_place);
    }
    for k in [0, 1] {
        let s = LOOSE[FILM_ENDS + STRAP_ENDS + k].root.0;
        let foot = skin(s, 0.0) + Vec3::Y * 0.004;
        let mut eye = Parts::new();
        eye.eased(Vec3::new(0.15, 0.012, 0.19), 0.004, foot, Quat::IDENTITY);
        let plate = extrude(
            &[
                (-0.055, 0.0),
                (0.055, 0.0),
                (0.045, 0.05),
                (0.022, 0.085),
                (-0.022, 0.085),
                (-0.045, 0.05),
            ],
            0.012,
            true,
        );
        let quarter = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        eye.add(&plate, Mat4::from_rotation_translation(quarter, foot));
        for (x, z) in [
            (-0.055, -0.072),
            (0.055, -0.072),
            (-0.055, 0.072),
            (0.055, 0.072),
        ] {
            let bolt = foot + Vec3::new(x, 0.006, z);
            eye.rod(bolt, bolt + Vec3::Y * 0.012, 0.011, 6);
        }
        // The shackle: a bow and its pin.
        let pin = foot + Vec3::Y * 0.062;
        eye.rod(pin - Vec3::X * 0.034, pin + Vec3::X * 0.034, 0.009, 10);
        let bow: Vec<Vec3> = (0..=10)
            .map(|k| {
                let t = k as f32 / 10.0 * PI;
                pin + Vec3::new(-0.026 * t.cos(), 0.058 * t.sin(), 0.030 * t.sin())
            })
            .collect();
        eye.bent(&bow, 0.0075, 8);
        out.add(eye.mesh(), by_place);
    }
    out
}

/// A ratchet buckle lying on a strap that runs along its own `X`.
fn ratchet(at: Vec3, turn: Quat) -> Parts {
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    let mut r = Parts::new();
    for z in [-0.043, 0.043] {
        r.cuboid(Vec3::new(0.145, 0.034, 0.003), p(0.0, 0.0, z), turn);
        r.cuboid(
            Vec3::new(0.115, 0.026, 0.003),
            p(0.045, 0.028, z * 1.12),
            turn * Quat::from_rotation_z(0.30),
        );
        for k in 0..12 {
            // The toothed wheels.
            let a = k as f32 / 12.0 * TAU;
            let tooth = p(-0.005 + 0.021 * a.cos(), 0.006 + 0.021 * a.sin(), z * 1.06);
            r.cuboid(
                Vec3::new(0.009, 0.009, 0.004),
                tooth,
                turn * Quat::from_rotation_z(a),
            );
        }
        r.rod(
            p(-0.005, 0.006, z * 1.00),
            p(-0.005, 0.006, z * 1.12),
            0.019,
            16,
        );
    }
    r.rod(p(-0.005, 0.006, -0.05), p(-0.005, 0.006, 0.05), 0.011, 12)
        .rod(p(-0.062, 0.0, -0.046), p(-0.062, 0.0, 0.046), 0.006, 8)
        .rod(p(0.098, 0.045, -0.052), p(0.098, 0.045, 0.052), 0.010, 10)
        .rod(p(0.062, 0.0, -0.046), p(0.062, 0.0, 0.046), 0.005, 8);
    // Webbing wound on the spindle.
    r.rod(p(-0.005, 0.006, -0.036), p(-0.005, 0.006, 0.036), 0.017, 14);
    r
}

/// The mould's bolted joints: a collar round each flipper's root and the flukes'.
pub fn collars() -> (Skinned, Skinned) {
    let (mut lip, mut bolts) = (Skinned::default(), Skinned::default());
    let centre = skin(body::SHOULDER.0, body::SHOULDER.1);
    let out = normal(body::SHOULDER.0, body::SHOULDER.1);
    for left in [false, true] {
        let flip = |p: Vec3| if left { p.with_x(-p.x) } else { p };
        let point = |u: f32, v: f32| {
            let (a, r) = (u * TAU, 0.80 + 0.30 * v);
            let s = body::SHOULDER.0 + 0.0345 * r * a.cos() + 0.004;
            let b = body::SHOULDER.1 + 0.165 * r * a.sin();
            let edge = (1.0 - (v * 2.0 - 1.0).powi(6)) * 0.016;
            (
                flip(taut(s, b).0 + normal(s, b) * (edge + 0.002)),
                body::texel(s + 0.02 * v, b),
            )
        };
        let mut mesh = sheet(64, 6, point);
        for v in &mut mesh.vertices {
            let n = Vec3::from(v.normal);
            if n.dot(flip(out)) < 0.0 {
                v.normal = (-n).to_array();
            }
        }
        fix_winding(&mut mesh);
        lip.add(mesh, by_place);
        let mut heads = Batch::new();
        for k in 0..16 {
            let a = (k as f32 + 0.5) / 16.0 * TAU;
            let (s, b) = (
                body::SHOULDER.0 + 0.0345 * 0.95 * a.cos() + 0.004,
                body::SHOULDER.1 + 0.165 * 0.95 * a.sin(),
            );
            let n = flip(normal(s, b));
            let at = flip(taut(s, b).0) + n * 0.016;
            heads.rod(at, at + n * 0.014, 0.019, 6);
        }
        for mesh in heads.finish() {
            bolts.add(mesh, by_place);
        }
    }
    debug_assert!(centre.x > 0.0);
    (lip, bolts)
}

#[cfg(test)]
mod check {
    use super::*;

    /// The film lies round her without folding back over itself anywhere, and out of her skin.
    #[test]
    fn the_film_is_not_folded() {
        let Some(mesh) = film().mesh else {
            panic!("there is none")
        };
        let at = |i: u16| Vec3::from(mesh.vertices[usize::from(i)].pos);
        for [a, b, c] in mesh.indices.as_chunks::<3>().0 {
            let (a, b, c) = (at(*a), at(*b), at(*c));
            let faces = (b - a).cross(c - a).normalize();
            let out = ((a + b + c) / 3.0).with_z(0.0).normalize();
            assert!(faces.dot(out) > 0.3, "turned over at {a}");
        }
    }

    /// A pallet strap is one band from edge to edge: no step in it, and bound alike all across.
    #[test]
    fn the_straps_are_in_one_piece() {
        let straps = straps();
        let Some(mesh) = &straps.mesh else {
            panic!("there are none")
        };
        for (k, points) in mesh.vertices.as_chunks::<8>().0.iter().enumerate() {
            let (a, b) = (Vec3::from(points[0].pos), Vec3::from(points[1].pos));
            assert!(((b - a).length() - WEB).abs() < 1e-4, "{k}: {a} {b}");
            let own = &straps.weights[k * 8..k * 8 + 8];
            assert!(own.iter().all(|w| *w == own[0]), "{k}: {own:?}");
        }
    }
}
