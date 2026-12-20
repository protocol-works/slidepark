//! The whale's shape: sixteen metres of moulded fibreglass, worked out as a surface that everything
//! stuck to it can ask for a place on.
//!
//! In its own space the whale swims along `-Z` with its back to `+Y`. `s` runs from the tip of
//! its jaw (`0`) to the notch of its flukes (`1`), and `a` is the angle round it from the middle
//! of its back (`0`) over its right side to the middle of its belly (half a turn).

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::kit::{Rng, fix_winding, sheet, smooth};

/// Length in metres from jaw to fluke notch.
pub const LENGTH: f32 = 16.0;
/// The length it is drawn at here: every size in this file is of a whale of nine metres.
const DRAWN: f32 = 9.0;
/// How much bigger it was built.
pub const GROWN: f32 = LENGTH / DRAWN;
/// Where the body's skin ends and only the flukes go on.
pub const STUMP: f32 = 0.965;
/// Share of the texture's height the body takes; the fins have the rest.
pub const BODY_V: f32 = 0.75;

/// Back, belly and half width in metres at stations along the body.
const PROFILE: [(f32, f32, f32, f32); 17] = [
    (0.000, 0.015, -0.085, 0.060),
    (0.012, 0.075, -0.190, 0.200),
    (0.030, 0.125, -0.300, 0.325),
    (0.060, 0.180, -0.440, 0.455),
    (0.100, 0.245, -0.610, 0.585),
    (0.150, 0.345, -0.790, 0.705),
    (0.200, 0.475, -0.930, 0.800),
    (0.280, 0.640, -1.050, 0.905),
    (0.360, 0.735, -1.070, 0.950),
    (0.450, 0.755, -0.990, 0.920),
    (0.550, 0.700, -0.820, 0.800),
    (0.650, 0.590, -0.610, 0.620),
    (0.750, 0.445, -0.410, 0.420),
    (0.840, 0.315, -0.265, 0.245),
    (0.900, 0.225, -0.180, 0.165),
    (0.940, 0.130, -0.105, 0.205),
    (0.965, 0.050, -0.040, 0.290),
];

/// Back, belly and half width at `s`, as a smooth curve through [`PROFILE`].
fn profile(s: f32) -> (f32, f32, f32) {
    let last = PROFILE.len() - 1;
    let s = s.clamp(0.0, PROFILE[last].0);
    let i = PROFILE
        .iter()
        .rposition(|p| p.0 <= s)
        .unwrap_or(0)
        .min(last - 1);
    let (a, b) = (PROFILE[i], PROFILE[i + 1]);
    let (before, after) = (PROFILE[i.saturating_sub(1)], PROFILE[(i + 2).min(last)]);
    let h = b.0 - a.0;
    let t = (s - a.0) / h;
    let curve = |p0: f32, p1: f32, p2: f32, p3: f32| {
        // Cubic Hermite with slopes measured over the uneven stations.
        let m1 = (p2 - p0) / (b.0 - before.0).max(1e-4) * h;
        let m2 = (p3 - p1) / (after.0 - a.0).max(1e-4) * h;
        let (t2, t3) = (t * t, t * t * t);
        (2.0 * t3 - 3.0 * t2 + 1.0) * p1
            + (t3 - 2.0 * t2 + t) * m1
            + (3.0 * t2 - 2.0 * t3) * p2
            + (t3 - t2) * m2
    };
    // The blunt tip is an ellipse, not a cone.
    let tip = if i == 0 {
        (t * (2.0 - t)).sqrt().max(0.0)
    } else {
        1.0
    };
    let round = |p: f32, q: f32| p + (q - p) * tip;
    if i == 0 {
        (round(a.1, b.1), round(a.2, b.2), round(a.3, b.3))
    } else {
        (
            curve(before.1, a.1, b.1, after.1),
            curve(before.2, a.2, b.2, after.2),
            curve(before.3, a.3, b.3, after.3),
        )
    }
}

/// The angle of the line of the mouth at `s`: from the tip, gently up, then down to the corner
/// under the eye.
pub fn mouth(s: f32) -> f32 {
    let t = (s / CORNER).clamp(0.0, 1.0);
    1.62 - 0.30 * (t * PI * 0.80).sin() + 0.50 * smooth(0.62, 1.0, t)
}

/// `s` of the corner of the mouth.
pub const CORNER: f32 = 0.218;
/// Where the eyes are.
pub const EYE: (f32, f32) = (0.213, 1.62);
/// Where the blowholes are, on the middle of the head.
pub const BLOWHOLE: f32 = 0.188;
/// Where the flippers leave the body.
pub const SHOULDER: (f32, f32) = (0.302, 2.02);

/// The point of the skin at `(s, a)`.
pub fn skin(s: f32, a: f32) -> Vec3 {
    shape(s, a) * GROWN
}

/// Half the opening of the mouth at `s`, as an angle, and how much of its depth is open there.
fn gape(s: f32) -> (f32, f32) {
    let open = smooth(0.012, 0.085, s) * (1.0 - smooth(CORNER - 0.055, CORNER - 0.006, s));
    (0.010 + 0.085 * open, open)
}

/// The skin as it is drawn.
fn shape(s: f32, a: f32) -> Vec3 {
    let (top, bottom, wide) = profile(s);
    let a = a.rem_euclid(TAU);
    // Both sides are the same: `side` is how far round from the back, `0..=PI`.
    let (side, mirror) = if a > PI { (TAU - a, -1.0) } else { (a, 1.0) };
    let (sin, cos) = side.sin_cos();
    let keel = smooth(0.55, 0.9, s);
    let head = 1.0 - smooth(0.10, 0.26, s);
    let px = 0.88 + 0.10 * keel - 0.10 * head;
    let py = 0.92 + 0.34 * keel + 0.10 * head;
    let mut x = wide * sin.max(0.0).powf(px);
    let up = cos.abs().powf(py);
    let mut y = if cos >= 0.0 { top * up } else { bottom * up };

    // The grooves of the throat, from the chin back to the navel, deepest under the jaw.
    let groove = {
        let from = mouth(s) + 0.17 + 0.28 * smooth(0.2, 0.5, s);
        let reach = smooth(from, from + 0.12, side);
        let long =
            smooth(0.018, 0.07, s) * (1.0 - smooth(0.50, 0.585, s + 0.028 * (side * 11.0).sin()));
        let wave = 0.5 + 0.5 * (side * GROOVES).cos();
        // The middle groove of a pair of mould halves is the seam: left out.
        wave.powi(3) * reach * long * smooth(0.0, 0.06, PI - side)
    };
    // The lower jaw stands out beyond the upper all along the mouth.
    let lip = {
        let long = (1.0 - smooth(CORNER - 0.018, CORNER + 0.012, s)) * smooth(0.0, 0.03, s);
        let d = side - mouth(s);
        let lower = smooth(-0.015, 0.05, d) * (-(d * 1.75).powi(2)).exp();
        let upper = smooth(0.05, -0.02, d) * (-(d * 2.4).powi(2)).exp();
        let line = (-(d / 0.030).powi(2)).exp();
        // Its mouth hangs a little open: a slot with the baleen in it.
        let (wide, open) = gape(s);
        let slot = 0.135 * open * smooth(wide, wide * 0.62, d.abs());
        (0.064 * lower - 0.030 * upper - 0.034 * line * (1.0 - open)) * long - slot
    };
    // The brow over the eye, the splash guard before the blowholes, a ridge down the snout.
    let bump = |s0: f32, a0: f32, ws: f32, wa: f32| {
        (-((s - s0) / ws).powi(2) - ((side - a0) / wa).powi(2)).exp()
    };
    let brow = 0.042 * bump(EYE.0 - 0.002, EYE.1 - 0.13, 0.020, 0.10)
        - 0.030 * bump(EYE.0, EYE.1 + 0.03, 0.013, 0.07);
    let guard = 0.060 * bump(BLOWHOLE - 0.008, 0.0, 0.020, 0.20)
        + 0.022 * bump(BLOWHOLE + 0.018, 0.0, 0.016, 0.24);
    let ridge = 0.024 * (-(side / 0.11).powi(2)).exp() * head * smooth(0.02, 0.06, s);
    // The shoulder swells where the flipper is bolted on.
    let shoulder = 0.055 * bump(SHOULDER.0, SHOULDER.1, 0.040, 0.30);
    // Knuckles of the spine down the tail, and the hump the back fin stands on.
    let spine = (-(side / 0.16).powi(2)).exp();
    let knuckles = 0.022
        * spine
        * smooth(0.72, 0.77, s)
        * (1.0 - smooth(0.90, 0.93, s))
        * (0.5 + 0.5 * (s * 330.0).cos());
    let hump = 0.075 * (-((s - 0.645) / 0.050).powi(2) - (side / 0.30).powi(2)).exp();

    let out = Vec2::new(x / wide.max(0.02), y / top.max(-bottom).max(0.02)).normalize_or(Vec2::Y);
    let push = lip + brow + guard + ridge + shoulder + knuckles + hump - 0.026 * groove;
    x += out.x * push;
    y += out.y * push;
    Vec3::new(x.max(0.0) * mirror, y, (s - 0.5) * DRAWN)
}

/// Grooves per radian round the throat.
pub const GROOVES: f32 = 33.0;

/// The skin's outward normal at `(s, a)`.
pub fn normal(s: f32, a: f32) -> Vec3 {
    let (ds, da) = (0.0025, 0.012);
    let along = skin((s + ds).min(STUMP), a) - skin((s - ds).max(0.0), a);
    let round = skin(s, a + da) - skin(s, a - da);
    let n = along.cross(round).normalize_or(Vec3::Y);
    // Outward: away from the body's axis.
    let p = skin(s, a);
    if n.dot(Vec3::new(p.x, p.y, 0.0)) < 0.0 {
        -n
    } else {
        n
    }
}

/// The place of `(s, a)` in the whale's texture.
pub fn texel(s: f32, a: f32) -> [f32; 2] {
    [s / STUMP, a / TAU * BODY_V]
}

/// A mesh with the place along the body that every vertex follows.
#[derive(Default)]
pub struct Skinned {
    /// The mesh in the whale's own space.
    pub mesh: Option<MeshData>,
    /// Which bones each vertex follows and how closely.
    pub bones: Vec<[u16; 4]>,
    /// The weight of each of them.
    pub weights: Vec<[f32; 4]>,
}

impl Skinned {
    /// Adds `mesh`, each vertex bound as `bind` says of its position.
    pub fn add(&mut self, mesh: MeshData, bind: impl Fn(Vec3) -> ([u16; 4], [f32; 4])) {
        for v in &mesh.vertices {
            let (bones, weights) = bind(Vec3::from(v.pos));
            self.bones.push(bones);
            self.weights.push(weights);
        }
        match &mut self.mesh {
            None => self.mesh = Some(mesh),
            Some(own) => {
                let base = own.vertices.len() as u16;
                own.vertices.extend(mesh.vertices);
                own.indices.extend(mesh.indices.iter().map(|i| base + i));
            }
        }
    }
}

/// The angle of line `i` of the mesh at `s`. The lines keep to the mouth, so that its edge is
/// one of them, and crowd together there and round the eye.
fn line(i: u32, count: u32, s: f32) -> f32 {
    let half = count / 2;
    let (k, left) = if i > half {
        (count - i, true)
    } else {
        (i, false)
    };
    let lip = mouth(s);
    let t = k as f32 / half as f32;
    // Up to the mouth, across it and on from there.
    const ACROSS: (f32, f32) = (0.36, 0.52);
    const NEAR: f32 = 0.115;
    let a = if t < ACROSS.0 {
        (lip - NEAR) * (t / ACROSS.0)
    } else if t < ACROSS.1 {
        lip + NEAR * (2.0 * (t - ACROSS.0) / (ACROSS.1 - ACROSS.0) - 1.0)
    } else {
        lip + NEAR + (PI - lip - NEAR) * (t - ACROSS.1) / (1.0 - ACROSS.1)
    };
    if left { TAU - a } else { a }
}

/// The body's skin, denser where the head has detail.
///
/// `core` gives a plain one a little inside it, which throws the shadow: the light cannot tell.
pub fn hull(core: bool) -> MeshData {
    let (around, length, inset) = if core {
        (44, 40, 0.035)
    } else {
        (164, 100, 0.0)
    };
    let station = |t: f32| STUMP * (0.46 * t + 0.54 * t * t).min(1.0);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=length {
        let s = station((j as f32 / length as f32).powf(0.94));
        for i in 0..=around {
            let a = line(i, around, s);
            let n = if j == 0 {
                Vec3::NEG_Z
            } else {
                normal(s.max(0.0016), a)
            };
            mesh.vertices.push(Vertex::new(
                (skin(s, a) - n * inset).to_array(),
                n.to_array(),
                texel(s, a),
            ));
        }
    }
    let stride = around + 1;
    for j in 0..length {
        for i in 0..around {
            let a = j * stride + i;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            mesh.indices.extend([a, b, c, b, d, c].map(|k| k as u16));
        }
    }
    if !core {
        // The first ring is the blunt end of her snout: it is closed from its middle.
        let middle = mesh.vertices.len() as u16;
        mesh.vertices.push(Vertex::new(
            ((skin(0.0, 0.0) + skin(0.0, PI)) * 0.5).to_array(),
            Vec3::NEG_Z.to_array(),
            texel(0.006, PI),
        ));
        for i in 0..around as u16 {
            mesh.indices.extend([i, i + 1, middle]);
        }
    }
    fix_winding(&mut mesh);
    mesh
}

/// The baleen: a comb of plates that hangs from the upper jaw inside the open mouth, on both
/// sides. Its texture runs along it in metres and down it once.
pub fn baleen() -> Vec<MeshData> {
    let side = |sign: f32| {
        let point = |u: f32, v: f32| {
            let s = 0.020 + (CORNER - 0.032) * u;
            let (wide, _) = gape(s);
            let edge = |d: f32| shape(s, mouth(s) + d);
            let (top, bottom) = (edge(-wide * 1.05), edge(wide * 1.05));
            let out = Vec3::new(1.0, -0.1, 0.0);
            // Rooted behind the upper lip, the fringe tucked in behind the lower.
            let p = top.lerp(bottom, v * 1.06 - 0.03) - out * (0.036 + 0.040 * v);
            let p = p * GROWN;
            (p.with_x(p.x * sign), [u * 3.2, v])
        };
        super::shell::towards(sheet(72, 3, point), Vec3::X * sign)
    };
    vec![side(-1.0), side(1.0)]
}

/// One cut through a fin: its middle, half the chord and half the thickness, as vectors.
struct Cut {
    middle: Vec3,
    chord: Vec3,
    thick: Vec3,
}

/// A fin through `cut(t)`, `t` from root to tip, showing the `[u0, v0, u1, v1]` part of the
/// texture on its upper side and `under` on its lower.
fn fin(
    steps: u32,
    core: bool,
    cut: impl Fn(f32) -> Cut,
    upper: [f32; 4],
    under: [f32; 4],
) -> MeshData {
    let (around, steps) = if core { (12, steps / 3) } else { (26, steps) };
    let point = |u: f32, v: f32| {
        let mut c = cut(v);
        if core {
            (c.chord, c.thick) = (c.chord * 0.94, c.thick * 0.55);
        }
        // Round from the trailing edge over the top to the leading edge and back below.
        let a = u * TAU;
        let x = a.cos();
        // Fullest a third of the way back, sharp at the trailing edge.
        let full = (a.sin().abs()).powf(0.9) * (1.0 - 0.42 * x) * 0.92;
        let y = if a < PI { full } else { -full };
        let p = c.middle + c.chord * x + c.thick * y;
        let rect = if a < PI { upper } else { under };
        let k = x * 0.5 + 0.5;
        let uv = [
            rect[0] + (rect[2] - rect[0]) * v,
            rect[1] + (rect[3] - rect[1]) * k,
        ];
        (p * GROWN, uv)
    };
    let mut mesh = sheet(around, steps, point);
    // Out of the fin, not into it.
    let (c, probe) = (cut(0.5), (steps / 2 * (around + 1) + around / 4) as usize);
    let into = mesh
        .vertices
        .get(probe)
        .is_some_and(|v| Vec3::from(v.normal).dot(c.thick) < 0.0);
    if into {
        for v in &mut mesh.vertices {
            v.normal = v.normal.map(|n| -n);
        }
        fix_winding(&mut mesh);
    }
    mesh
}

/// The right flipper, as long as a third of the whale: `(mesh, shoulder, direction)`.
pub fn flipper(core: bool) -> MeshData {
    let root = shape(SHOULDER.0, SHOULDER.1);
    let out = flipper_way();
    let back = (Vec3::Z - out * out.z).normalize();
    let flat = back.cross(out).normalize();
    let up = if flat.y < 0.0 { -flat } else { flat };
    let cut = move |t: f32| {
        let t = t.clamp(0.0, 1.0);
        let tip = (1.0 - ((t - 0.90) / 0.10).clamp(0.0, 1.0).powi(2))
            .max(0.0)
            .sqrt();
        let chord = (0.205 + 0.115 * smooth(0.0, 0.22, t) - 0.205 * smooth(0.22, 1.0, t))
            * (0.06 + 0.94 * tip);
        // Knobs along the leading edge, large by the wrist.
        let beat = (t * 10.4 - 0.4).fract() - 0.5;
        let knob =
            (-(beat / 0.19).powi(2)).exp() * 0.040 * smooth(0.10, 0.22, t) * (1.0 - 0.45 * t);
        // A fairing where it meets the shoulder.
        let flare = (-(t / 0.085).powi(2)).exp();
        let chord = chord + 0.085 * flare;
        // It sweeps back in a long curve.
        let sweep = 0.06 + 0.42 * t * t - 0.10 * t;
        let lead = chord + knob;
        let middle =
            root - out * 0.22 + out * (REACH + 0.22) * t + back * (sweep + (chord - lead) * 0.5);
        Cut {
            middle: middle - up * (0.10 * t * t),
            chord: back * ((chord + lead) * 0.5),
            thick: up
                * (0.098 * (1.0 - 0.80 * t) * (0.25 + 0.75 * tip) + knob * 0.30 + 0.050 * flare),
        }
    };
    fin(60, core, cut, FLIPPER_TOP, FLIPPER_UNDER)
}

/// How far the flippers reach, metres.
pub const FLIPPER: f32 = REACH * GROWN;
const REACH: f32 = 2.45;
/// Which way the right one points.
pub fn flipper_way() -> Vec3 {
    Vec3::new(0.72, -0.36, 0.60).normalize()
}

/// Parts of the texture for the fins.
const FLIPPER_TOP: [f32; 4] = [0.0, 0.755, 0.5, 0.87];
const FLIPPER_UNDER: [f32; 4] = [0.0, 0.88, 0.5, 0.995];
const FLUKE_TOP: [f32; 4] = [0.51, 0.755, 0.80, 0.87];
const FLUKE_UNDER: [f32; 4] = [0.51, 0.88, 0.80, 0.995];
const BACK_FIN: [f32; 4] = [0.81, 0.755, 0.995, 0.87];
/// A pale patch for barnacles and the cut ends of things.
pub const SHELL: [f32; 4] = [0.82, 0.89, 0.98, 0.985];

/// The right half of the tail's flukes.
pub fn fluke(core: bool) -> MeshData {
    let cut = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        let x = -0.03 + 1.53 * t;
        // Leading edge: a long swept curve; trailing edge: an S with the notch at the middle.
        let lead = 3.80 + 0.13 * t + 0.72 * t * t + 0.10 * t.powi(5);
        let wave = 0.012 * (t * 46.0).sin() * smooth(0.10, 0.3, t) * (1.0 - t);
        let trail =
            4.50 + 0.20 * smooth(0.0, 0.28, t) - 0.10 * (t * PI).sin() * t + 0.05 * t * t + wave;
        let trail = trail.max(lead + 0.012);
        let droop = -0.05 * t * t + 0.02 * t;
        let tip = 1.0 - smooth(0.86, 1.0, t);
        Cut {
            middle: Vec3::new(x, 0.005 + droop, (lead + trail) * 0.5),
            chord: Vec3::Z * ((trail - lead) * 0.5),
            thick: Vec3::Y * (0.085 * (1.0 - t).powf(0.8) + 0.010 + 0.004 * tip),
        }
    };
    fin(40, core, cut, FLUKE_TOP, FLUKE_UNDER)
}

/// The small hooked fin on the back.
pub fn back_fin(core: bool) -> MeshData {
    let cut = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        let s = 0.655 + 0.006;
        let foot = shape(s, 0.0).y - 0.09;
        let chord = (0.36 * (1.0 - t).powf(0.62) + 0.03 * (1.0 - t)).max(0.004);
        Cut {
            middle: Vec3::new(0.0, foot + 0.36 * t, (s - 0.5) * DRAWN + 0.26 * t.powf(1.4)),
            chord: Vec3::Z * chord,
            thick: Vec3::X * (0.075 * (1.0 - t).powf(0.7) + 0.004),
        }
    };
    fin(16, core, cut, BACK_FIN, BACK_FIN)
}

/// A low dome that sits on a surface at `at`, `radius` wide and `height` high, pointing along
/// `out`, all of it in one spot of the texture.
fn dome(at: Vec3, out: Vec3, radius: f32, height: f32, uv: [f32; 2], spread: f32) -> MeshData {
    let turn = Quat::from_rotation_arc(Vec3::Y, out);
    let point = |u: f32, v: f32| {
        let (a, r) = (u * TAU, 1.0 - v);
        let y = height * (1.0 - r * r) - 0.2 * height;
        let p = Vec3::new(a.cos() * r * radius, y, -a.sin() * r * radius);
        (
            at + turn * p,
            [uv[0] + a.cos() * r * spread, uv[1] + a.sin() * r * spread],
        )
    };
    sheet(10, 4, point)
}

/// A barnacle: a small steep cone with a hole in the top.
fn barnacle(at: Vec3, out: Vec3, radius: f32, uv: [f32; 2], rng: &mut Rng) -> MeshData {
    let turn = Quat::from_rotation_arc(Vec3::Y, out) * Quat::from_rotation_y(rng.range(0.0, TAU));
    let lean = Vec3::new(rng.jitter(0.25), 0.0, rng.jitter(0.25));
    let height = radius * rng.range(0.75, 1.15);
    let rings = [
        (1.0, 0.0),
        (0.84, 0.42),
        (0.60, 0.92),
        (0.47, 1.0),
        (0.37, 0.84),
        (0.05, 0.40),
    ];
    let point = |u: f32, v: f32| {
        let f = v * 5.0;
        let i = (f as usize).min(4);
        let (a, b) = (rings[i], rings[i + 1]);
        let k = f - i as f32;
        let (r, y) = (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
        let turn_a = u * TAU;
        // Six plates with a crease between each, which twelve sides just catch.
        let plates = 0.93 + 0.13 * (turn_a * 3.0).sin().abs().powf(0.5);
        let up = y * height - 0.1 * height;
        let p = Vec3::new(turn_a.cos() * r * plates, 0.0, -turn_a.sin() * r * plates) * radius
            + (Vec3::Y + lean) * up;
        // Dark inside.
        let shade = if v > 0.75 {
            [SHELL[2] + 0.010, SHELL[3] + 0.010]
        } else {
            [uv[0] + 0.012 * turn_a.cos() * r, uv[1] + 0.02 * y]
        };
        (at + turn * p, shade)
    };
    sheet(12, 5, point)
}

/// The knobs on the head and the barnacles, all moulded on: they share the body's texture.
pub fn knobs() -> Vec<(f32, MeshData)> {
    let mut rng = Rng::new(17);
    let mut all = Vec::new();
    let knob = |s: f32, a: f32, r: f32, all: &mut Vec<(f32, MeshData)>| {
        for a in [a, TAU - a] {
            let r = r * GROWN;
            let mesh = dome(skin(s, a), normal(s, a), r, r * 0.62, texel(s, a), 0.004);
            all.push((s, mesh));
        }
    };
    // Three rows on the upper jaw: one along the ridge, one above the lip on each side.
    for k in 0..7 {
        let s = 0.030 + k as f32 * 0.0205;
        knob(s, 0.0, 0.034 + rng.jitter(0.004), &mut all);
        knob(
            s + 0.006,
            0.62 + rng.jitter(0.05),
            0.030 + rng.jitter(0.005),
            &mut all,
        );
        knob(
            s + 0.002,
            1.08 + rng.jitter(0.03),
            0.028 + rng.jitter(0.004),
            &mut all,
        );
    }
    // And a beard of them on the chin and along the lower lip.
    for k in 0..9 {
        let s = 0.022 + k as f32 * 0.019;
        knob(
            s,
            mouth(s) + 0.20 + rng.jitter(0.03),
            0.030 + rng.jitter(0.006),
            &mut all,
        );
        if k < 4 {
            knob(
                s * 0.8,
                2.55 + rng.jitter(0.1),
                0.028 + rng.jitter(0.004),
                &mut all,
            );
        }
    }
    // Barnacles in patches: chin, brow, behind the shoulder, on the tail.
    let patches = [
        (0.034, 2.75, 22, 0.016, 0.30),
        (0.075, 2.35, 12, 0.014, 0.16),
        (0.118, 0.34, 13, 0.016, 0.17),
        (0.150, 5.35, 16, 0.016, 0.18),
        (0.262, 1.95, 11, 0.014, 0.12),
        (0.345, 4.10, 12, 0.016, 0.13),
        (0.700, 0.95, 10, 0.014, 0.20),
        (0.900, 0.30, 12, 0.014, 0.50),
    ];
    for (s0, a0, count, ws, wa) in patches {
        for _ in 0..count {
            let spread = rng.unit().sqrt();
            let t = rng.range(0.0, TAU);
            let (s, a) = (s0 + ws * spread * t.cos(), a0 + wa * spread * t.sin());
            let s = s.clamp(0.012, 0.95);
            let r = rng.range(0.016, 0.046) * (1.15 - 0.5 * spread);
            let uv = [
                rng.range(SHELL[0] + 0.02, SHELL[2] - 0.02),
                rng.range(SHELL[1] + 0.005, SHELL[3] - 0.03),
            ];
            all.push((s, barnacle(skin(s, a), normal(s, a), r, uv, &mut rng)));
        }
    }
    all
}

/// The lids round an eye: they rise out of the skin all round it, share its paint, and dip to
/// the ball inside. `side` is `1.0` for the right.
pub fn lids(side: f32) -> MeshData {
    let point = |u: f32, v: f32| {
        let a = u * TAU;
        // An almond, heavier above, drawn down at its front corner.
        let (c, n) = (a.cos(), a.sin());
        let wide = 0.30 + 0.70 * v;
        let (x, y) = (
            0.190 * wide * c,
            (if n > 0.0 { 0.130 } else { 0.105 }) * wide * n,
        );
        let y = y - 0.10 * x;
        let rim = (-((v - 0.16) / 0.15).powi(2)).exp();
        let fold = (-((v - 0.60) / 0.09).powi(2)).exp() * (0.4 + 0.6 * n.max(0.0));
        let height = 0.030 * rim + 0.010 * fold - 0.050 * smooth(0.12, 0.0, v) + 0.0012;
        let s = EYE.0 + x / DRAWN;
        let round = EYE.1 - y / profile(s).2;
        let round = if side > 0.0 { round } else { TAU - round };
        (
            skin(s, round) + normal(s, round) * (height * GROWN),
            texel(s, round),
        )
    };
    let mut mesh = sheet(56, 16, point);
    let out = eye(side).1;
    for v in &mut mesh.vertices {
        if Vec3::from(v.normal).dot(out) < 0.0 {
            v.normal = v.normal.map(|n| -n);
        }
    }
    fix_winding(&mut mesh);
    mesh
}

/// Where an eye is and which way it looks. `side` is `1.0` for the right, `-1.0` for the left.
pub fn eye(side: f32) -> (Vec3, Vec3) {
    let a = if side > 0.0 { EYE.1 } else { TAU - EYE.1 };
    (skin(EYE.0, a), normal(EYE.0, a))
}
