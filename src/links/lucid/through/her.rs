//! Her from within: where she lies about the ride, her sides, her ribs and spine, and the rim of her
//! blowhole. She has the shape of the whale of the Deep Sky, only larger: seventy-five metres.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::super::meshkit::{Batch, noise, smooth};
use super::super::super::rail::Rail;
use crate::interact::kit::Parts;
use crate::zones::deep_sky::looks::hash;
use crate::zones::deep_sky::looks::whale::gullet;
use crate::zones::whale::body;

/// How many times as large as the one of the second lap she is.
pub const SIZE: f32 = 4.7;
const LONG: f32 = body::LENGTH * SIZE;
/// Where the tip of her jaw is, on the straight the ride starts with, and how high her middle lies.
const NOSE: f32 = 9.0;
const HIGH: f32 = -2.0;
/// The first pair of ribs, how far apart they are, and how many, along her.
pub const FIRST: f32 = 0.235;
pub const APART: f32 = 0.0285;
pub const PAIRS: u32 = 17;
/// From where to where her throat opens, in metres along the straight the ride starts with. From
/// inside her it is higher than her brow is, which nobody sees.
const OPENS: (f32, f32) = (11.0, 17.5);
/// Half the length of the blowhole and half its width, in metres.
pub const HOLE: (f32, f32) = (2.35, 1.7);

/// Where she lies.
#[derive(Clone, Copy, Debug)]
pub struct Her {
    middle: Vec3,
    /// How far along the ride the blowhole is, and how far along her.
    pub out: f32,
    pub hole: f32,
}

impl Her {
    /// Round `rail`, whose turns about her heart have their middle at `heart`.
    pub fn round(rail: &Rail, heart: Vec3) -> Self {
        let middle = Vec3::new(NOSE + 0.5 * LONG, HIGH, heart.z);
        let mut her = Self {
            middle,
            out: 0.0,
            hole: 0.0,
        };
        // The ride leaves her where it comes through her back.
        let last = rail.length();
        let mut s = 0.40 * last;
        while s < 0.6 * last {
            let at = rail.position(s);
            let k = her.share(at.x);
            if at.y > her.skin(k, 0.0, 0.0).y {
                (her.out, her.hole) = (s, k);
                break;
            }
            s += 0.05;
        }
        her
    }

    /// Her place in the scene: she swims along `-X`.
    pub fn place(&self) -> Transform {
        Transform::from_translation(self.middle)
            .with_rotation(Quat::from_rotation_y(PI * 0.5))
            .with_scale(Vec3::splat(SIZE))
    }

    /// Her middle, for a shader.
    pub fn middle(&self) -> [f32; 4] {
        self.middle.extend(SIZE).to_array()
    }

    /// How far along her `x` is.
    pub fn share(&self, x: f32) -> f32 {
        (x - NOSE) / LONG
    }

    fn turned(own: Vec3) -> Vec3 {
        Vec3::new(own.z, own.y, -own.x)
    }

    /// A place on her side `a` round from her back, `deep` metres within her skin.
    pub fn skin(&self, s: f32, a: f32, deep: f32) -> Vec3 {
        let own = body::skin(s, a) * SIZE - body::normal(s, a) * deep;
        self.middle + Self::turned(own)
    }

    /// The hole as her shaders know it: how far along her, and half its length and width in lengths of
    /// her and in turns.
    pub fn way_out(&self) -> [f32; 3] {
        let across = (self.skin(self.hole, 0.2, 0.0) - self.skin(self.hole, 0.0, 0.0))
            .with_y(0.0)
            .length()
            / 0.2;
        [self.hole, HOLE.0 / LONG, HOLE.1 / across / TAU]
    }

    /// The middle of the hole.
    pub fn blows(&self) -> Vec3 {
        self.skin(self.hole, 0.0, 0.0)
    }

    /// What lies on her brow, `much` of the way up from within her, where nobody sees it.
    pub fn lies(&self, much: f32) -> Transform {
        let by = Vec3::new(0.98 + 0.02 * much, 0.90 + 0.10 * much, 0.90 + 0.10 * much);
        Transform::from_translation(self.middle - self.middle * by).with_scale(by)
    }

    /// The way out of the hole.
    pub fn up_there(&self) -> Vec3 {
        Self::turned(body::normal(self.hole, 0.0))
    }

    /// What lies on her brow: from close by her skin there is too smooth and too near to be anybody's. A little under it,
    /// for her skin thins out over it ([`BREATH_WGSL`](crate::zones::deep_sky::looks::whale::skins::BREATH_WGSL)). `uv` = how
    /// far from the middle of the hole along her and round her, in half lengths and half widths of that.
    pub fn brow(&self) -> MeshData {
        let [hole, long, wide] = self.way_out();
        let mut parts = Parts::new();
        parts.sheet(72, 64, |u, v| {
            let s = 0.004 + 0.222 * u;
            let a = (v * 2.0 - 1.0) * 2.2;
            // In heaps, but not where the water runs, nor at the hole.
            let at = self.skin(s, a, 0.0);
            let off = [(s - hole) / long, a / TAU / wide];
            let beside = smooth(1.4, 3.2, (at.z - self.middle.z).abs())
                * smooth(1.5, 2.8, Vec2::from(off).length());
            let heaps = 0.6 * noise(at.x * 0.45, at.z * 0.45, 951)
                + 0.3 * noise(at.x * 1.1 + 5.0, at.z * 1.1, 952);
            let deep = 0.06 - 0.8 * beside * heaps + 1.6 * smooth(0.192, 0.226, s);
            (self.skin(s, a, deep), off)
        });
        parts.mesh()
    }

    /// Her sides: skin that bellies out between the ribs, in folds. The ride begins in her throat, which goes
    /// along with it for some metres ([`gullet::ring`]) and opens there. `uv` = how far along her, and turns round from
    /// her back.
    pub fn sides(&self, rail: &Rail) -> Vec<MeshData> {
        const ROUND: u16 = 176;
        const ALONG: u16 = 340;
        const PIECES: u16 = 4;
        let start = self.share(0.0);
        let [_, long, wide] = self.way_out();
        let at = |s: f32, a: f32| {
            let s = s.clamp(start, 0.945);
            let bay = ((s - FIRST) / APART * PI).sin().powi(2) * smooth(0.19, 0.25, s);
            let (sin, cos) = a.sin_cos();
            // Folds along her below, as in the throat of a whale, and slack ones everywhere.
            let low = smooth(-0.1, -0.7, cos);
            let pleat = (a * 9.0 + 0.9 * noise(s * 22.0, a * 1.4, 5)).sin().powi(2);
            let slack = noise(s * 62.0 + 3.0 * sin, 4.0 * cos + 3.0 * sin + 9.0, 7)
                + 0.4 * noise(s * 95.0 + 5.0 * cos, 8.0 * sin - 6.0 * cos + 30.0, 8);
            let deep = 0.10 - 0.34 * bay + 0.24 * low * pleat + 0.26 * (slack - 0.75);
            // Taut round the hole, where its rim holds it.
            let turn = a.rem_euclid(TAU).min((-a).rem_euclid(TAU)) / TAU;
            let near = Vec2::new((s - self.hole) / long, turn / wide).length();
            let deep = deep * smooth(1.4, 4.8, near);
            // Without the creases of her lips, where her throat goes over into it.
            let soft = 0.13 * smooth(25.0, 19.0, NOSE + s * LONG);
            let own = if soft > 0.0 {
                (-2..=2)
                    .map(|k| self.skin(s.max(0.05), a + soft * k as f32, deep))
                    .sum::<Vec3>()
                    / 5.0
            } else {
                self.skin(s, a, deep)
            };
            // Her throat is close about the ride, and lets the hole be.
            let x = NOSE + s * LONG;
            let close = smooth(OPENS.1, OPENS.0, x) * smooth(1.05, 2.0, near);
            let own = if s < 0.05 { own.with_x(x) } else { own };
            let ring = gullet::ring(x, a);
            let ring = rail.position(x.max(0.0)).with_x(x) + Vec3::new(0.0, ring.x, ring.y);
            let shut = own.lerp(ring, close);
            // And far down her it closes.
            let middle = (self.skin(s, 0.0, 0.0) + self.skin(s, PI, 0.0)) * 0.5;
            shut.lerp(middle, smooth(0.86, 0.945, s))
        };
        // In lengths, each a mesh.
        (0..PIECES)
            .map(|half| {
                let mut mesh = MeshData::new(Vec::new(), Vec::new());
                let steps = ALONG / PIECES;
                for i in 0..=steps {
                    // Closer rows where she is near.
                    let k = f32::from(i + half * steps) / f32::from(ALONG);
                    let s = start + (0.945 - start) * k.powf(1.25);
                    for j in 0..=ROUND {
                        let turn = f32::from(j) / f32::from(ROUND);
                        let a = turn * TAU;
                        let along = at(s + 0.0012, a) - at(s - 0.0012, a);
                        let round = at(s, a + 0.012) - at(s, a - 0.012);
                        let n = along.cross(round).normalize_or(Vec3::Y).to_array();
                        (mesh.vertices).push(Vertex::new(at(s, a).to_array(), n, [s, turn]));
                    }
                }
                let across = ROUND + 1;
                for i in 0..steps {
                    for j in 0..ROUND {
                        let a = i * across + j;
                        let (b, c, d) = (a + 1, a + across, a + across + 1);
                        mesh.indices.extend([a, b, c, b, d, c]);
                    }
                }
                mesh
            })
            .collect()
    }

    /// Rib number `k`, on both sides: round, thick where it hangs from her spine and thin where
    /// it ends, no two of them quite the same. `feet` get a bead of light.
    pub fn rib(&self, gilt: &mut Batch, feet: &mut Parts, k: u32) {
        const PIECES: u16 = 44;
        const SIDES: u16 = 14;
        let share = k as f32 / (PAIRS - 1) as f32;
        let roll = |j: u32| hash(k, 700 + j) - 0.5;
        let s = FIRST + APART * (k as f32 + 0.12 * roll(0));
        let reach = 2.58 - 0.55 * share * share + 0.10 * roll(1);
        let stout = 0.215 * (1.0 - 0.35 * share) * (1.0 + 0.22 * roll(2));
        // By her blowhole they grow out of her beside it.
        let [_, long, wide] = self.way_out();
        let by = smooth(2.3, 1.2, (s - self.hole).abs() / long);
        let from = 0.035 + by * wide * TAU * 1.45;
        // And where her spine goes up into her back they go with it.
        let sunk = Self::sunk((2 * k + 1) as f32);
        for side in [-1.0_f32, 1.0] {
            let at = |t: f32| {
                let a = from + (reach - from) * t;
                // It lifts off her side as it comes down.
                let deep = 0.52 - 0.16 * smooth(0.0, 0.12, t) + 0.12 * t * t
                    - (1.05 * by + sunk) * smooth(0.22, 0.0, t);
                self.skin(s + 0.009 * (t * 2.0).sin(), a * side, deep)
            };
            let mut mesh = MeshData::new(Vec::new(), Vec::new());
            for i in 0..=PIECES {
                let t = f32::from(i) / f32::from(PIECES);
                let way = (at((t + 0.01).min(1.0)) - at((t - 0.01).max(0.0))).normalize_or(Vec3::Y);
                let broad = (Vec3::X - way * way.x).normalize_or(Vec3::Z);
                let flat = way.cross(broad);
                let thick = stout
                    * (1.0 - 0.66 * t.powf(1.7))
                    * (1.0 + 0.55 * (-t * 26.0).exp())
                    * (1.0 + 0.30 * smooth(0.93, 0.985, t) - 0.95 * smooth(0.985, 1.0, t))
                    // Beside the hole they begin in a point, not in a cut.
                    * (1.0 - 0.96 * by * smooth(0.16, 0.0, t));
                let (w, d) = (thick * 1.05, thick * 0.95);
                for j in 0..=SIDES {
                    let turn = f32::from(j) / f32::from(SIDES);
                    let (sin, cos) = (turn * TAU).sin_cos();
                    let p = at(t) + broad * (cos * w) + flat * (sin * d);
                    let n = (broad * (cos / w) + flat * (sin / d)).normalize_or(flat);
                    let uv = [turn, 2.0 * k as f32 + t];
                    mesh.vertices
                        .push(Vertex::new(p.to_array(), n.to_array(), uv));
                }
            }
            let across = SIDES + 1;
            for i in 0..PIECES {
                for j in 0..SIDES {
                    let a = i * across + j;
                    let (b, c, d) = (a + 1, a + across, a + across + 1);
                    mesh.indices.extend([a, b, c, b, d, c]);
                }
            }
            gilt.append(&mesh, Mat4::IDENTITY);
            let foot =
                at(0.975) + (self.middle - at(0.975)).with_x(0.0).normalize_or(Vec3::Y) * 0.16;
            feet.egg(Vec3::new(0.055, 0.085, 0.055), foot, Quat::IDENTITY);
        }
    }

    /// How far bone `k` of her spine has gone up into her back: at either end it does.
    fn sunk(k: f32) -> f32 {
        let last = (PAIRS * 2) as f32;
        1.1 * (smooth(4.0, 0.0, k) + smooth(last - 5.0, last, k))
    }

    /// Her spine: a bone to every half rib with a wing to either side, and what holds one to the next.
    pub fn spine(&self, gilt: &mut Batch) {
        let far = |k: f32| FIRST + APART * (0.5 * k - 0.5);
        let at = |k: f32| self.skin(far(k), 0.0, 0.62 - Self::sunk(k));
        let count = PAIRS * 2;
        // A number none of the ribs has.
        let none = |mut mesh: MeshData| {
            for vertex in &mut mesh.vertices {
                vertex.uv[1] = 2.0 * (PAIRS + 4) as f32;
            }
            mesh
        };
        for k in 0..count {
            let here = at(k as f32);
            let way = (at(k as f32 + 0.5) - at(k as f32 - 0.5)).normalize_or(Vec3::X);
            let turn = Quat::from_rotation_arc(Vec3::Y, way);
            let big = 1.0 - 0.35 * k as f32 / count as f32;
            let mut parts = Parts::new();
            let neck = [
                (0.0, -0.46),
                (0.13, -0.455),
                (0.22, -0.41),
                (0.235, -0.36),
                (0.17, -0.16),
                (0.165, 0.10),
                (0.235, 0.33),
                (0.22, 0.39),
                (0.13, 0.435),
                (0.0, 0.44),
            ]
            .map(|(r, y)| (r * big * 1.15, y));
            parts.turned(&neck, 20, here, turn);
            // The disc to the next, and the wings.
            if k + 1 < count {
                parts.rod(
                    here + way * 0.38,
                    at(k as f32 + 1.0) - way * 0.38,
                    0.13 * big,
                    12,
                );
            }
            for side in [-1.0_f32, 1.0] {
                let root = here + Vec3::Z * (side * 0.12);
                let knee = here + Vec3::new(0.10, 0.10, side * 0.52) * big;
                let tip = here + Vec3::new(0.26, 0.02, side * 0.98) * big;
                parts.cone(root, knee, 0.11 * big, 0.065 * big, 10);
                parts.cone(knee, tip, 0.065 * big, 0.018, 10);
            }
            let crest = here + Vec3::new(0.18, -0.46, 0.0) * big;
            parts.cone(here - Vec3::Y * 0.1, crest, 0.085 * big, 0.022, 10);
            gilt.append(&none(parts.mesh()), Mat4::IDENTITY);
        }
    }

    /// The rim of the hole: a lip as thick as an arm is long, folded where she shuts it.
    pub fn rim(&self) -> MeshData {
        let [hole, long, wide] = self.way_out();
        let mut parts = Parts::new();
        parts.sheet(120, 22, |u, v| {
            let turn = u * TAU;
            let (sin, cos) = turn.sin_cos();
            let on = |by: f32| self.skin(hole + cos * long * by, sin * wide * TAU * by, 0.0);
            let (edge, beyond) = (on(0.99), on(1.18));
            let out = (beyond - edge).normalize_or(Vec3::X);
            let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
            let round = v * TAU;
            let fold = 1.0
                + 0.07 * (turn * 17.0 + 1.6 * (turn * 3.0).sin()).sin()
                + 0.05 * (turn * 7.0 + 2.0).sin();
            let (across, tall) = (0.27 * fold, 0.29 * fold);
            let at = edge + out * (round.cos() * across + 0.04) + up * (round.sin() * tall - 0.04);
            (at, [u * 11.0, v * 2.4])
        });
        parts.mesh()
    }
}
