//! One more visitor: when the counter by the staff door has counted somebody, wet footprints come
//! in from that door, one after the other, and the surface of the air gives way before them. They
//! go past the counter to the basin, and in, and through it to the tenth slide. It takes their
//! weight, and swings. They do not come out again.

use relic::prelude::*;

use super::air::{self, Air, Shine, Wake};
use super::geo::{Point, Sheets, smooth};
use super::tenth;
use super::wet::lay;
use crate::zones::{Footfall, Tread};

/// From the door, past whoever stands at the counter, to the edge of the basin.
const WAY: [Vec3; 7] = [
    Vec3::new(-13.5, 0.0, 4.9),
    Vec3::new(-10.2, 0.0, 5.2),
    Vec3::new(-7.0, 0.0, 5.75),
    Vec3::new(-4.0, 0.0, 5.65),
    Vec3::new(-0.6, 0.0, 4.75),
    Vec3::new(2.6, 0.0, 3.3),
    Vec3::new(5.15, 0.0, 2.1),
];
/// Metres and seconds from one step to the next: nobody is in a hurry.
const STRIDE: f32 = 0.64;
const STEP: f32 = 0.6;
/// Steps taken in the basin, and the seconds until the last print has dried.
const WET: usize = 4;
const DRIES: f32 = 50.0;
/// How far before the lip of the tenth slide they stand at last, and the seconds from there until
/// it has them.
const BEFORE: f32 = 0.5;
const CLIMBS: f32 = 1.1;
/// The seconds from one push of the shins on the water of the basin to the next.
const PUSH: f32 = 0.12;
/// Half the size of the patch a print is drawn on: there are splashes about it.
pub(super) const PATCH: Vec2 = Vec2::new(0.13, 0.22);
/// How high the surface stands up behind their shins, in metres.
const WAKE: f32 = 0.038;

/// Seconds from the counter to the first step: time to look up.
const LOOKS: f32 = 2.6;

/// The places of the steps on dry ground, with one more to turn to at the end.
fn way() -> Vec<Vec3> {
    let line = CatmullRomCurve::new(WAY.to_vec());
    let long: f32 = line
        .spaced_points(80)
        .windows(2)
        .map(|p| p[0].distance(p[1]))
        .sum();
    line.spaced_points((long / STRIDE) as u32)
}

/// The steps through the basin, from `last` on dry ground to the lip of the tenth slide.
fn wading(last: Vec3) -> [Vec3; WET] {
    let (lip, way) = tenth::lip();
    let stands = (lip + way * BEFORE).with_y(0.0);
    std::array::from_fn(|k| {
        let along = (stands - last).normalize_or(Vec3::X);
        let side = along.cross(Vec3::Y) * if k % 2 == 0 { 0.09 } else { -0.09 };
        last.lerp(stands, (k + 1) as f32 / WET as f32) + side
    })
}

/// Every step, for who listens, and what the tenth slide says to the last of them.
pub fn footfalls() -> Vec<Footfall> {
    let walk = way();
    let dry = walk.len() - 1;
    let wet = wading(walk[dry - 1]);
    let after = |k: usize| LOOKS + k as f32 * STEP;
    let step = |k: usize, at: Vec3, on: Tread| Footfall {
        after: after(k),
        at,
        on,
    };
    let mut all: Vec<Footfall> = (0..dry).map(|k| step(k, walk[k], Tread::Floor)).collect();
    all.extend((0..WET).map(|k| step(dry + k, wet[k], Tread::Water)));
    all.push(Footfall {
        after: after(dry + WET - 1) + CLIMBS,
        at: tenth::lip().0,
        on: Tread::Slide,
    });
    all
}

/// Lays print `k` of a trail at `at`, the left foot if `k` is odd; `ahead` is half its patch long.
pub(super) fn tread(sheet: &mut Sheets, k: usize, at: Vec3, ahead: Vec3) {
    patch(sheet, k, (at, ahead), 0.0);
}

/// Lays the drops that fall after print `k` of a trail.
pub(super) fn drips(sheet: &mut Sheets, k: usize, at: Vec3, ahead: Vec3) {
    patch(sheet, k, (at, ahead), 10.0);
}

/// A patch for print `k`, with `uv.y` from `from - 1` to `from + 1`.
fn patch(sheet: &mut Sheets, k: usize, (at, ahead): (Vec3, Vec3), from: f32) {
    let right = ahead.cross(Vec3::Y) * (PATCH.x / PATCH.y);
    // Across `uv.x` runs from four times the step.
    let row = |t: f32| -> Vec<Point> {
        [-1.0, 1.0]
            .map(|s: f32| {
                let p = at + right * s + ahead * t;
                (p, Vec2::new(4.0 * k as f32 + 2.0 + s, from + t))
            })
            .to_vec()
    };
    sheet.whole(&[row(-1.0), row(1.0)], false);
}

/// Whoever it is.
pub(super) struct Visitor {
    /// What the counter moves each time it counts.
    counted: NodeId,
    heard: super::afloat::Edge,
    prints: NodeId,
    /// Where each foot goes, the last [`WET`] of them in the water.
    steps: Vec<Vec2>,
    /// Their way, a stride from one place to the next, as far as the edge of the basin.
    walk: Vec<Vec2>,
    at: Walk,
}

/// How far they have got.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Walk {
    /// Nobody is there.
    Away,
    /// So many seconds since the door, with so many steps behind them.
    In { since: f32, taken: usize },
}

impl Visitor {
    /// Lays the prints, none of which shows yet.
    pub fn build(scene: &mut Scene, counted: NodeId) -> Self {
        let walk = way();
        let mut sheet = Sheets::new();
        let mut steps = Vec::with_capacity(walk.len() + WET);
        for k in 0..walk.len() - 1 {
            let along = (walk[k + 1] - walk[k]).normalize_or(Vec3::X);
            let side = along.cross(Vec3::Y) * if k % 2 == 0 { 1.0 } else { -1.0 };
            let at = walk[k] + side * 0.09 + Vec3::Y * 0.0085;
            steps.push(Vec2::new(at.x, at.z));
            // The toes point a little outwards.
            let ahead = (along + side * 0.14).normalize_or(along);
            tread(&mut sheet, k, at, ahead * PATCH.y);
            // Between this one and the next, what drips off them.
            let half = walk[k].lerp(walk[k + 1], 0.5) + Vec3::Y * 0.0082;
            drips(&mut sheet, k, half, along * PATCH.y);
        }
        let wet = wading(walk[walk.len() - 2]);
        steps.extend(wet.map(|at| Vec2::new(at.x, at.z)));
        let prints = air::mirroring(PRINTS).transparent();
        let prints = lay(scene, sheet, prints, "visitor-prints", Vec3::ZERO);
        Self {
            counted,
            heard: super::afloat::Edge::default(),
            prints,
            steps,
            walk: walk.iter().map(|p| Vec2::new(p.x, p.z)).collect(),
            at: Walk::Away,
        }
    }

    /// Where each foot goes.
    #[cfg(test)]
    pub fn steps(&self) -> &[Vec2] {
        &self.steps
    }

    /// The mesh, which takes no part in the bake.
    pub fn node(&self) -> NodeId {
        self.prints
    }

    /// Where they are so many seconds after their first step, which way they go, and how deep in
    /// the surface they walk, `0..1`.
    fn wades(&self, since: f32) -> Option<Wake> {
        let far = since / STEP;
        let k = far.max(0.0) as usize;
        let (a, b) = (*self.walk.get(k)?, *self.walk.get(k + 1)?);
        let left = (self.walk.len() - 1) as f32 - far;
        let deep = smooth(-0.6, 1.2, far) * smooth(0.0, 1.0, left);
        // Nobody walks evenly.
        let t = far.fract() + 0.06 * (far * std::f32::consts::TAU).sin();
        (far > -0.6).then(|| Wake {
            at: a.lerp(b, if far < 0.0 { 0.0 } else { t }),
            way: (b - a).normalize_or(Vec2::X),
            high: WAKE * deep,
        })
    }

    /// The seconds since the tenth slide took their weight, once it has.
    pub fn climbed(&self) -> Option<f32> {
        let Walk::In { since, .. } = self.at else {
            return None;
        };
        let after = since - (self.steps.len() - 1) as f32 * STEP - CLIMBS;
        (after > 0.0).then_some(after)
    }

    /// Where their shins are in the basin, so many seconds after their first step.
    fn shins(&self, since: f32) -> Option<Vec2> {
        let far = since / STEP;
        let first = self.steps.len() - WET;
        if far < first as f32 - 0.4 {
            return None;
        }
        let k = far as usize;
        let (a, b) = (*self.steps.get(k)?, *self.steps.get(k + 1)?);
        Some(a.lerp(b, far.fract()))
    }

    /// One frame, `dt` seconds long.
    pub fn step(&mut self, scene: &mut Scene, air: &mut Air, shine: &Shine, dt: f32) {
        let called = self
            .heard
            .set_out(super::motion::moved(scene, self.counted));
        air.wake = None;
        self.at = match self.at {
            Walk::Away if called => Walk::In {
                since: -LOOKS,
                taken: 0,
            },
            Walk::Away => Walk::Away,
            Walk::In { since, mut taken } => {
                let since = since + dt;
                if since >= taken as f32 * STEP
                    && let Some(at) = self.steps.get(taken)
                {
                    let into = (taken + WET).checked_sub(self.steps.len());
                    let force = match into {
                        None => 0.16,
                        Some(0) => 1.3,
                        Some(_) => 1.5,
                    };
                    air.stir(*at, force);
                    taken += 1;
                }
                air.wake = self.wades(since);
                // The water of the basin is real water, and parts before them.
                if ((since / PUSH) as i32) > (((since - dt) / PUSH) as i32)
                    && let Some(at) = self.shins(since)
                {
                    scene.push_water_ripple(WaterRippleImpulse::new(at.to_array(), 0.15, 0.5));
                }
                if since > self.steps.len() as f32 * STEP + DRIES {
                    Walk::Away
                } else {
                    Walk::In { since, taken }
                }
            }
        };
        let clock = match self.at {
            Walk::Away => -1.0,
            Walk::In { since, .. } => since,
        };
        if let Some(shader) = scene.shader_mut(self.prints) {
            shader.uniforms[0] = [clock, STEP, DRIES, 0.0];
            air::light_up(shader, shine);
        }
    }
}

/// Wet prints of bare feet. `uv.x - 4 k` and `uv.y` run across and along print `k`, and `uv.y - 10`
/// along the patch with the drops after it; uniform 0 =
/// (seconds since the first, seconds from one to the next, seconds until one is dry, 0).
pub(super) const PRINTS: &str = r#"
const PATCH = vec2<f32>(0.13, 0.22);

fn blob(p: vec2<f32>, at: vec2<f32>, size: vec2<f32>) -> f32 {
    let q = (p - at) / size;
    return (length(q) - 1.0) * min(size.x, size.y);
}

fn join(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

// How far `p` is from the sole `k`, 27 cm long, whose big toe is on the side of `-X`. No foot comes
// down like the last: the toes push off and are drawn out, and some arches hardly touch.
fn sole(at: vec2<f32>, k: f32) -> f32 {
    let drag = 0.003 + 0.034 * hash(vec2<f32>(k, 3.1)) * hash(vec2<f32>(k, 8.7));
    let twist = (hash(vec2<f32>(k, 5.3)) - 0.5) * 0.5;
    let past = clamp((at.y - 0.1) / drag, 0.0, 1.0);
    let p = vec2<f32>(at.x - past * drag * twist, at.y - past * drag);
    var d = blob(p, vec2<f32>(0.0, -0.1), vec2<f32>(0.031, 0.037));
    // The arch leaves only its outer edge on the ground.
    let arch = mix(0.011, 0.024, hash(vec2<f32>(k, 1.9)));
    d = join(d, blob(p, vec2<f32>(0.018, -0.03), vec2<f32>(arch, 0.07)), 0.03);
    let tilt = vec2<f32>(p.x * 0.97 + p.y * 0.247, p.y * 0.97 - p.x * 0.247);
    d = join(d, blob(tilt, vec2<f32>(0.012, 0.044), vec2<f32>(0.046, 0.033)), 0.03);
    var toes = blob(p, vec2<f32>(-0.03, 0.106), vec2<f32>(0.0165, 0.021));
    toes = min(toes, blob(p, vec2<f32>(-0.0035, 0.1145), vec2<f32>(0.01, 0.0135)));
    toes = min(toes, blob(p, vec2<f32>(0.0165, 0.1075), vec2<f32>(0.0092, 0.0122)));
    toes = min(toes, blob(p, vec2<f32>(0.0345, 0.0965), vec2<f32>(0.0086, 0.011)));
    toes = min(toes, blob(p, vec2<f32>(0.0505, 0.081), vec2<f32>(0.008, 0.01)));
    // Where they are drawn out, the water runs together between them.
    return join(d, toes, 0.004 + 0.4 * drag);
}

// What has run off a leg on the way from print `k` to the next: how far `p` is from the nearest of
// a few drops, each burst where it fell.
fn dripped(p: vec2<f32>, k: f32) -> f32 {
    var near = 1.0;
    for (var i = 0; i < 7; i++) {
        let n = f32(i);
        let a = hash(vec2<f32>(k * 1.7 + 2.0, n + 0.3));
        let b = hash(vec2<f32>(k * 2.3 + 9.0, n + 4.1));
        let size = 0.003 + 0.011 * pow(hash(vec2<f32>(k + 31.0, n * 3.0)), 3.0);
        let off = p - vec2<f32>((a - 0.5) * 0.15, (b - 0.5) * 0.4);
        let way = atan2(off.y, off.x);
        near = min(near, length(off) - size * (1.0 + 0.09 * sin(way * 3.0 + a * 40.0) + 0.06 * sin(way * 7.0 + b * 40.0)));
    }
    return near;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let k = floor((in.uv.x + 0.5) / 4.0);
    let between = step(5.0, in.uv.y);
    let age = how.x - (k + 0.45 * between) * how.y;
    if (age < 0.0 || age > how.z) { discard; }
    let inner = select(-1.0, 1.0, k % 2.0 < 0.5);
    let p = vec2<f32>((in.uv.x - 4.0 * k - 2.0) * inner, in.uv.y - 10.0 * between) * PATCH;
    let q = in.world_pos.xz;
    let dry = age / how.z;
    // Concrete drinks: the edge is as ragged as its pores, and goes on creeping out along them.
    let pores = noise(q * 150.0) - 0.5;
    let grain = noise(q * 61.0 + 4.0) - 0.5;
    let lump = noise(q * 23.0) - 0.5;
    var d = 0.0;
    if (between > 0.5) { d = dripped(p, k); } else { d = sole(p, k); }
    let ragged = d + pores * 0.0026 + grain * 0.0034 + lump * 0.005;
    let rolled = max(between, smoothstep(0.012, -0.012, p.y - mix(-0.17, 0.2, age / 0.26)));
    let creep = (0.0105 * (1.0 - exp(-age * 0.22)) + 0.002) * (0.55 + 1.3 * noise(q * 31.0 + 7.0)) * (1.0 - 0.55 * between);
    let left = 0.05 * pow(dry, 1.6) + 0.03 * dry * lump;
    let damp = smoothstep(0.0045, -0.0035, ragged - creep + left) * rolled;
    // Right after the step water stands on it; it sinks in from the edge, and breaks into islands.
    let sunk = 1.0 - exp(-age * 0.16);
    let isles = noise(q * 37.0 + k) * 0.62 + noise(q * 83.0) * 0.38;
    let stands = smoothstep(0.0015, -0.004, ragged + 0.003 + 0.016 * sunk + left * 1.5) * rolled;
    let film = stands * smoothstep(0.1 + 0.52 * sunk, 0.26 + 0.52 * sunk, isles);

    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let rough = (vec2<f32>(noise(q * 41.0), noise(q * 41.0 + 9.0)) - 0.5) * 0.11
        + (vec2<f32>(noise(q * 13.0 + 3.0), noise(q * 13.0 + 17.0)) - 0.5) * 0.06;
    let n = normalize(vec3<f32>(rough.x, 1.0, rough.y));
    let fresnel = 0.025 + 0.975 * pow(1.0 - clamp(dot(n, view), 0.0, 1.0), 5.0);
    let r = reflect(-view, n);
    // It shines where a lamp stands in it, and nowhere else.
    let seen = mirrored(in.world_pos, r, 0.16) * 0.8 + glints(in.world_pos, r, 0.4) * 1.3;
    let shine = seen * fresnel * film;
    // Wet concrete is less than half as bright as dry.
    let dark = damp * mix(0.6, 0.72, stands) * smoothstep(1.0, 0.55, dry);
    let cover = clamp(dark, 0.02, 0.9) * step(0.001, damp);
    return vec4<f32>(shine / max(cover, 1e-3), cover);
}
"#;
