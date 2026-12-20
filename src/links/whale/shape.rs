//! The living whale's shape. Her body is the surface the whale of Phase Two was moulded from
//! (`crate::zones::whale::body`); the fins are her own: lofted, with a wing's section, and grown
//! out of the flank instead of stuck on to it.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::smooth;
use crate::zones::whale::body::{self, GROWN, LENGTH, STUMP};

/// Places in her picture, `[u0, v0, u1, v1]`: along a fin from root to tip, and across it from
/// the leading edge to the trailing one.
const FLIPPER: [[f32; 4]; 2] = [[0.0, 0.757, 0.5, 0.869], [0.0, 0.882, 0.5, 0.994]];
const FLUKE: [[f32; 4]; 2] = [[0.51, 0.757, 0.80, 0.869], [0.51, 0.882, 0.80, 0.994]];
const BACK_FIN: [f32; 4] = [0.81, 0.757, 0.995, 0.869];

/// How finely she is modelled.
#[derive(Clone, Copy, Debug)]
pub struct Weave {
    /// Rows along her body, and cells round half of it.
    pub body: (u32, u32),
    /// Share of those cells above her mouth: few for who only ever sees her from below.
    pub over: f32,
    /// Rows along a flipper and half the flukes, and cells across one side of either.
    pub fins: (u32, u32),
}

/// The angle of line `k` of `half` on one side at `s`. The lines keep to the mouth and crowd
/// together there.
fn line(k: u32, half: u32, over: f32, s: f32) -> f32 {
    const NEAR: f32 = 0.115;
    let lip = body::mouth(s);
    let across = over + 0.16;
    let t = k as f32 / half as f32;
    if t < over {
        (lip - NEAR) * (t / over)
    } else if t < across {
        lip + NEAR * (2.0 * (t - over) / (across - over) - 1.0)
    } else {
        lip + NEAR + (PI - lip - NEAR) * (t - across) / (1.0 - across)
    }
}

/// What is pressed into her or stands out at `(s, a)`, metres: `bites` are the places of straps.
fn pressed(s: f32, a: f32, bites: &[f32]) -> f32 {
    let side = if a > PI { TAU - a } else { a };
    let bump = |s0: f32, a0: f32, ws: f32, wa: f32| {
        (-((s - s0) / ws).powi(2) - ((side - a0) / wa).powi(2)).exp()
    };
    // Muscle over the shoulder, the fold the flipper lies back into, navel and slit.
    let flesh = 0.050 * bump(0.300, 1.62, 0.050, 0.30) - 0.045 * bump(0.348, 2.12, 0.012, 0.22)
        + 0.028 * bump(0.366, 2.10, 0.012, 0.26)
        - 0.060 * bump(0.585, PI, 0.0065, 0.055)
        + 0.022 * bump(0.585, PI, 0.015, 0.13)
        - 0.040 * bump(0.668, PI, 0.022, 0.035);
    // Under a strap she gives, and swells on either side of it.
    let strap: f32 = (bites.iter())
        .map(|at| {
            let d = (s - at) * LENGTH;
            0.045 * (-((d.abs() - 0.21) / 0.13).powi(2)).exp() - 0.050 * (-(d / 0.11).powi(4)).exp()
        })
        .sum();
    flesh + strap
}

/// A point of her skin with everything that is pressed into it: `s` along her from the jaw to the
/// notch of the flukes, `a` round her from the middle of her back over her right side.
pub(super) fn flesh(s: f32, a: f32, bites: &[f32]) -> Vec3 {
    body::skin(s, a) + body::normal(s.max(0.0016), a) * pressed(s, a, bites)
}

/// Her body's skin.
pub fn hull(weave: &Weave, bites: &[f32]) -> MeshData {
    let (rows, half) = weave.body;
    let round = 2 * half;
    let mut stations: Vec<f32> = (0..=rows)
        .map(|j| {
            let t = (j as f32 / rows as f32).powf(0.94);
            STUMP * (0.46 * t + 0.54 * t * t).min(1.0)
        })
        .collect();
    for at in bites {
        stations.extend([-0.026_f32, -0.015, -0.007, 0.0, 0.007, 0.015, 0.026].map(|d| at + d));
    }
    stations.sort_by(f32::total_cmp);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (j, &s) in stations.iter().enumerate() {
        for i in 0..=round {
            let (k, left) = if i > half {
                (round - i, true)
            } else {
                (i, false)
            };
            let a = line(k, half, weave.over, s);
            let a = if left { TAU - a } else { a };
            let n = if j == 0 {
                Vec3::NEG_Z
            } else {
                let (ds, da) = (0.0025, 0.012);
                let back =
                    flesh((s + ds).min(STUMP), a, bites) - flesh((s - ds).max(0.0), a, bites);
                let over = flesh(s, a + da, bites) - flesh(s, a - da, bites);
                let n = back.cross(over).normalize_or(Vec3::Y);
                if n.dot(body::normal(s.max(0.0016), a)) < 0.0 {
                    -n
                } else {
                    n
                }
            };
            mesh.vertices.push(Vertex::new(
                flesh(s, a, bites).to_array(),
                n.to_array(),
                body::texel(s, a),
            ));
        }
    }
    let stride = round + 1;
    for j in 0..stations.len() as u32 - 1 {
        for i in 0..round {
            let a = j * stride + i;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            mesh.indices.extend([a, b, c, b, d, c].map(|k| k as u16));
        }
    }
    facing_out(&mut mesh);
    mesh
}

/// Turns every triangle to face the way its vertices do.
pub(super) fn facing_out(mesh: &mut MeshData) {
    let vertices = &mesh.vertices;
    for tri in mesh.indices.as_chunks_mut::<3>().0 {
        let p = |i: u16| Vec3::from(vertices[usize::from(i)].pos);
        let n = |i: u16| Vec3::from(vertices[usize::from(i)].normal);
        let face = (p(tri[1]) - p(tri[0])).cross(p(tri[2]) - p(tri[0]));
        if face.dot(n(tri[0]) + n(tri[1]) + n(tri[2])) < 0.0 {
            tri.swap(1, 2);
        }
    }
}

/// One cut through a fin.
#[derive(Clone, Copy)]
struct Cut {
    middle: Vec3,
    /// Half of it from front to back, and half its thickness.
    chord: Vec3,
    thick: Vec3,
}

impl Cut {
    /// The place `turn` radians round it: from the trailing edge over the top to the leading edge
    /// and back below. Blunt in front, fullest a third of the way back and thin behind.
    fn at(&self, turn: f32) -> Vec3 {
        let (sin, cos) = turn.sin_cos();
        let c = (cos + 1.0) * 0.5;
        let full = 2.969 * c.max(0.0).sqrt() - 1.260 * c - 3.516 * c * c + 2.843 * c.powi(3)
            - 0.936 * c.powi(4);
        self.middle + self.chord * cos + self.thick * (full.max(0.0) * sin.signum())
    }
}

/// A fin as two sheets that meet at its edges, `point(turn, t)` for `t` from 0 to 1, each in its
/// own part of the picture; `share` is where in that part `t` lies.
fn fin(
    (along, across): (u32, u32),
    parts: [[f32; 4]; 2],
    share: impl Fn(f32) -> f32,
    point: impl Fn(f32, f32) -> Vec3,
) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let (du, dv) = (0.3 * PI / across as f32, 0.3 / along as f32);
    let mut outward = 0.0;
    for (side, part) in parts.into_iter().enumerate() {
        let base = mesh.vertices.len() as u32;
        for j in 0..=along {
            let t = j as f32 / along as f32;
            for i in 0..=across {
                let turn = PI * (i as f32 / across as f32 + side as f32);
                let p = point(turn, t);
                let a = point(turn + du, t) - point(turn - du, t);
                let b = point(turn, (t + dv).min(1.0)) - point(turn, (t - dv).max(0.0));
                let n = a.cross(b).normalize_or(Vec3::Y);
                let across_it = p - (point(0.0, t) + point(PI, t)) * 0.5;
                outward += n.dot(across_it).signum();
                let k = turn.cos() * 0.5 + 0.5;
                mesh.vertices.push(Vertex::new(
                    p.to_array(),
                    n.to_array(),
                    [
                        part[0] + (part[2] - part[0]) * share(t),
                        part[1] + (part[3] - part[1]) * k,
                    ],
                ));
            }
        }
        for j in 0..along {
            for i in 0..across {
                let a = base + j * (across + 1) + i;
                let (b, c, d) = (a + 1, a + across + 1, a + across + 2);
                mesh.indices.extend([a, b, c, b, d, c].map(|k| k as u16));
            }
        }
    }
    if outward < 0.0 {
        for v in &mut mesh.vertices {
            v.normal = v.normal.map(|n| -n);
        }
    }
    facing_out(&mut mesh);
    mesh
}

/// How far a flipper reaches, metres.
pub const REACH: f32 = 4.7;
/// Where its root lies on her skin: half its length along her, and half its height round her.
const ROOT: (f32, f32) = (0.042, 0.25);
/// The share of its span in which the skin of the flank becomes the skin of the flipper.
const GROWS: f32 = 0.21;

/// How a flipper is held, radians: up from where Phase Two's is bolted on, and laid back along
/// her.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub up: f32,
    pub back: f32,
}

/// The way the right flipper points, its chord and its upper side.
pub fn flipper_axes(held: Held) -> (Vec3, Vec3, Vec3) {
    let spin = Quat::from_rotation_z(held.up);
    let out = spin * Vec3::new(0.72, -0.36, 0.60).normalize();
    let aft = (Vec3::Z - out * out.z).normalize();
    let out = out * held.back.cos() + aft * held.back.sin();
    let back = (Vec3::Z - out * out.z).normalize();
    let flat = back.cross(out).normalize();
    // Above is the side that is turned to her back when she holds it out level.
    let up = if (spin.inverse() * flat).y < 0.0 {
        -flat
    } else {
        flat
    };
    (out, back, up)
}

/// The right flipper, as it is `held`.
pub fn flipper(weave: &Weave, held: Held) -> MeshData {
    let (s0, a0) = body::SHOULDER;
    let root = body::skin(s0, a0);
    let (out, back, up) = flipper_axes(held);
    let cut = move |t: f32| {
        // A rounded tip.
        let tip = (1.0 - ((t - 0.88) / 0.12).clamp(0.0, 1.0).powi(2))
            .max(0.0)
            .sqrt();
        let chord = 0.40 + 0.13 * smooth(0.05, 0.28, t) - 0.31 * smooth(0.26, 1.0, t);
        // Knuckles along the leading edge, big at the wrist and the elbow, small towards the tip.
        let beat = (t * 10.4 - 0.4).fract() - 0.5;
        let which = (t * 10.4 - 0.4).floor();
        let size = 1.0 + 0.45 * (which * 2.4).sin() + if which == 2.0 { 0.7 } else { 0.0 };
        let knuckle = (-(beat / 0.21).powi(2)).exp()
            * 0.052
            * size
            * smooth(0.12, 0.22, t)
            * (1.0 - 0.45 * t);
        // Nicks and slack in the trailing edge.
        let slack = 0.018 * (t * 31.0).sin() + 0.012 * (t * 71.0 + 1.0).sin();
        let lead = (chord + knuckle) * (0.07 + 0.93 * tip);
        let trail = (chord + slack * smooth(0.15, 0.3, t)) * (0.07 + 0.93 * tip);
        let sweep = 0.06 + 0.10 * t + 0.62 * t * t;
        let middle =
            root + out * (REACH * t) + back * (sweep + (trail - lead) * 0.5) - up * (0.26 * t * t);
        // It is twisted a little along its length, as any wing is.
        let twist = Quat::from_axis_angle(out, 0.10 - 0.26 * t);
        Cut {
            middle,
            chord: twist * back * ((lead + trail) * 0.5),
            thick: twist
                * up
                * ((0.165 * (1.0 - 0.74 * t)
                    + 0.10 * (-(t / 0.26).powi(2)).exp()
                    + knuckle * 0.42)
                    * (0.20 + 0.80 * tip)),
        }
    };
    let rest = cut(GROWS);
    let on = cut(GROWS + 0.01);
    let hub = body::skin(s0, a0);
    fin(
        weave.fins,
        FLIPPER,
        |t| t,
        move |turn, t| {
            if t >= GROWS {
                return cut(t).at(turn);
            }
            // From a ring on her skin, along the skin at first, up into the first cut.
            let (sin, cos) = turn.sin_cos();
            let (s, a) = (s0 + 0.004 + ROOT.0 * cos, a0 - ROOT.1 * sin);
            let n = body::normal(s, a);
            let from = body::skin(s, a) - n * 0.012;
            let to = rest.at(turn);
            let away = (on.at(turn) - to) * (GROWS / 0.01);
            let start = (hub - from) * 1.10 + n * 0.22;
            let k = t / GROWS;
            let (k2, k3) = (k * k, k * k * k);
            from * (2.0 * k3 - 3.0 * k2 + 1.0)
                + start * (k3 - 2.0 * k2 + k)
                + to * (3.0 * k2 - 2.0 * k3)
                + away * (k3 - k2)
        },
    )
}

/// The flukes from tip to tip, one wing that grows out of the tail stock.
pub fn flukes(weave: &Weave) -> MeshData {
    const SPAN: f32 = 1.52;
    let cut = |t: f32| {
        let x = (t * 2.0 - 1.0).clamp(-1.0, 1.0);
        // More cuts in the middle and at the tips.
        let x = x * (0.72 + 0.28 * x.abs());
        let t = x.abs();
        let middle = (-(t / 0.105).powi(2)).exp();
        let lead = 3.82 + 0.10 * t + 0.80 * t * t + 0.12 * t.powi(6) - 0.36 * middle;
        // The notch, two full lobes beside it, and an edge that hollows towards the tips.
        let lobe = 0.245 * (1.0 - (-(t / 0.085).powf(1.4)).exp()) - 0.135 * smooth(0.22, 0.80, t)
            + 0.31 * t.powi(3);
        let torn =
            (0.011 * (x * 43.0).sin() + 0.008 * (x * 97.0 + 2.0).sin()) * smooth(0.06, 0.2, t);
        // Somebody's screw, long ago.
        let bite = 0.045 * (-((x - 0.61) / 0.022).powi(2)).exp()
            + 0.028 * (-((x + 0.34) / 0.016).powi(2)).exp();
        let trail = (4.465 + lobe + torn - bite).max(lead + 0.010);
        Cut {
            middle: Vec3::new(x * SPAN, 0.012 - 0.06 * t * t, (lead + trail) * 0.5) * GROWN,
            chord: Vec3::Z * ((trail - lead) * 0.5 * GROWN),
            thick: Vec3::Y * ((0.074 * (1.0 - t).powf(0.75) + 0.008 + 0.050 * middle) * GROWN),
        }
    };
    let (along, across) = weave.fins;
    fin(
        (along * 2, across),
        FLUKE,
        |t| {
            let x = (t * 2.0 - 1.0).abs();
            x * (0.72 + 0.28 * x)
        },
        |turn, t| cut(t).at(turn),
    )
}

/// The small hooked fin on her back, on a broad foot.
pub fn back_fin(weave: &Weave) -> MeshData {
    let foot = body::skin(0.661, 0.0).y - 0.20;
    let cut = |t: f32| {
        let tip = (1.0 - ((t - 0.80) / 0.20).clamp(0.0, 1.0).powi(2))
            .max(0.0)
            .sqrt();
        let flare = (-(t / 0.30).powi(2)).exp();
        let chord = (0.10 + 0.46 * (1.0 - t).powf(0.9) + 0.40 * flare) * (0.10 + 0.90 * tip);
        Cut {
            middle: Vec3::new(
                0.0,
                foot + 0.86 * t,
                0.161 * LENGTH + 0.08 + 0.52 * t.powf(1.5),
            ),
            chord: Vec3::Z * chord,
            thick: Vec3::X * ((0.030 + 0.065 * (1.0 - t) + 0.11 * flare) * (0.25 + 0.75 * tip)),
        }
    };
    let (along, across) = weave.fins;
    fin(
        ((along / 2).max(6), across),
        [BACK_FIN, BACK_FIN],
        |t| t,
        |turn, t| cut(t).at(turn),
    )
}

/// `mesh` on her other side.
pub fn mirrored(mesh: &MeshData) -> MeshData {
    let mut mesh = mesh.clone();
    for v in &mut mesh.vertices {
        v.pos[0] = -v.pos[0];
        v.normal[0] = -v.normal[0];
    }
    for tri in mesh.indices.as_chunks_mut::<3>().0 {
        tri.swap(1, 2);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    const WEAVE: Weave = Weave {
        body: (60, 48),
        over: 0.36,
        fins: (40, 10),
    };

    /// The root of a flipper lies in her skin all round, however it is held: nothing of its edge
    /// stands out from the flank.
    #[test]
    fn the_flippers_grow_out_of_the_flank() {
        for (up, back) in [(-0.7_f32, 0.6_f32), (-0.4, 0.2), (0.0, 0.0), (0.95, 0.1)] {
            let mesh = flipper(&WEAVE, Held { up, back });
            let stride = WEAVE.fins.1 as usize + 1;
            let sheet = mesh.vertices.len() / 2;
            for ring in [
                &mesh.vertices[..stride],
                &mesh.vertices[sheet..sheet + stride],
            ] {
                for v in ring {
                    let p = Vec3::from(v.pos);
                    let s = p.z / LENGTH + 0.5;
                    // The nearest of her skin at that station, and which way it faces.
                    let (near, n) = (0..400)
                        .map(|k| k as f32 / 400.0 * PI)
                        .map(|a| (body::skin(s, a), body::normal(s, a)))
                        .min_by(|x, y| x.0.distance(p).total_cmp(&y.0.distance(p)))
                        .expect("there is skin");
                    assert!((p - near).dot(n) < 0.005, "{up}: {p} over {near}");
                    assert!(p.distance(near) < 0.05);
                    assert!(Vec3::from(v.normal).dot(n) > 0.8, "a crease at {p}");
                }
            }
        }
    }

    /// Every fin is a closed thing with a thickness, faces outward, and fits her picture.
    #[test]
    fn the_fins_are_solid() {
        let held = Held {
            up: -0.6,
            back: 0.4,
        };
        for mesh in [flipper(&WEAVE, held), flukes(&WEAVE), back_fin(&WEAVE)] {
            let volume: f32 = (mesh.indices.as_chunks::<3>().0.iter())
                .map(|tri| {
                    let [a, b, c] = tri.map(|i| Vec3::from(mesh.vertices[usize::from(i)].pos));
                    a.dot(b.cross(c)) / 6.0
                })
                .sum();
            assert!(volume > 0.02, "{volume} cubic metres");
            for v in &mesh.vertices {
                assert!((0.0..=1.0).contains(&v.uv[0]) && (0.75..=1.0).contains(&v.uv[1]));
            }
        }
        // The notch is the place where the trailing edge is furthest forward, but for the tips.
        let flukes = flukes(&WEAVE);
        let back = |from: f32, to: f32| {
            (flukes.vertices.iter())
                .filter(|v| (from..to).contains(&v.pos[0].abs()))
                .map(|v| v.pos[2])
                .fold(f32::MIN, f32::max)
        };
        assert!(back(0.35, 0.8) - back(0.0, 0.05) > 0.25);
    }
}
