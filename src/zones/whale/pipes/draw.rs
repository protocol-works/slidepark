//! Drawing a length home by hand. On the run's flange beside every gap sits a draw clamp, as the
//! fitters left it: a band round the pipe, a gearbox with a small hand wheel, and a claw on a
//! screw that takes hold of the length's flange. The length hangs in its slings a little low and
//! askew; with the wheel it comes up into line, the bolts follow and the gasket squeezes out.
//!
//! No gap goes quite like the one before. This says how each goes, as pure state, and shows what
//! goes with it: the drip that is the last, the air that had been in there for years, the knock of
//! the water behind the valve.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::body::Skinned;
use super::super::kit::{Batch, eased, sheet, smooth};
use super::fit::HOME;
use super::length::Cell;
use super::{HALF, PIPE, RUN, on, whole};
use crate::interact::kit::Parts;
use crate::interact::wheel::Wheel;

/// Times the wheel goes round until a length is home, clockwise.
pub const TURNS: f32 = 1.5;
/// How far in front of the axis of the run the screw is, and how far outside the gap the band.
const SCREW: f32 = 0.213;
const BAND: f32 = HALF + 0.118;
/// Where the hand goes, off the middle of the gap.
const HUB: Vec3 = Vec3::new(BAND, 0.0, SCREW + 0.098);
/// Radius of the wheel's rim.
const RIM: f32 = 0.112;
/// How far the claw is pushed out of the way, and how far it is turned up, while the gap is empty.
const ASIDE: f32 = 0.078;
const UP: f32 = 1.75;
/// How far the screw runs before the claw bites, and then with the length.
const SLACK: f32 = 0.010;

/// What is particular about a gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Temper {
    /// The water stands behind the valve and knocks as the run closes up.
    Knocks,
    /// It sits in paint and rust, and comes in jerks.
    Stiff,
    /// Air that has been in the pipe for years comes out with its dust.
    Breathes,
}

/// That of every gap, from the valve to the slide.
pub const TEMPER: [Temper; 3] = [Temper::Knocks, Temper::Stiff, Temper::Breathes];

/// The wheel of gap `k`, and how long the key alone takes for it.
pub const fn wheel(k: usize) -> (Wheel, f32) {
    let (teeth, hold) = match TEMPER[k] {
        Temper::Knocks => (12, 2.7),
        Temper::Stiff => (8, 4.4),
        Temper::Breathes => (12, 2.4),
    };
    (Wheel::pawled(-TURNS * TAU, teeth), hold)
}

/// Where the hand takes hold at the gap at `x`.
pub fn hub(x: f32) -> Vec3 {
    on(x) + HUB
}

/// The fitting's own clock stands at [`HANGS`] until the hand goes on, and at [`DONE`] when the
/// length is home.
pub const HANGS: f32 = HOME + 0.15;
pub const DONE: f32 = 2.95;

/// How far a gap has got.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    /// Seconds since the length was let go.
    pub clock: f32,
    /// The fitting's own time, which the hand takes over.
    pub t: f32,
    /// How far the wheel has been turned, `0.0..=1.0`.
    pub hand: f32,
}

impl Way {
    /// That of gap `k`, `clock` seconds after its length was let go, with its wheel `hand` round.
    pub fn new(k: usize, clock: f32, hand: f32) -> Self {
        // The bolts wait until their holes are in line.
        let run = match TEMPER[k] {
            Temper::Stiff => jerks(hand),
            _ => hand,
        };
        let run = ((run - 0.24) / 0.76).clamp(0.0, 1.0);
        Self {
            clock,
            t: clock.min(HANGS) + (DONE - HANGS) * run,
            hand,
        }
    }
}

/// Stuck, and then a piece further at once: five times.
fn jerks(hand: f32) -> f32 {
    let f = hand * 5.0;
    (f.floor() + smooth(0.62, 0.95, f.fract())) / 5.0
}

/// How many bones a clamp has: its wheel and its claw.
pub const BONES: usize = 2;

/// Where they are when the claw has a length's flange at the gap at `x`.
pub fn seat(x: f32, bone: usize) -> Vec3 {
    match bone {
        0 => hub(x),
        _ => on(x) + Vec3::new(HALF - 0.052, 0.0, SCREW),
    }
}

/// The clamp of the gap at `x`, its moving parts on the bones from `first` on.
pub fn clamp(skin: &mut Skinned, first: u16, x: f32) {
    let rigid = |bone: u16| move |_: Vec3| ([bone, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]);
    let at = on(x) + Vec3::X * BAND;
    // The band, its two halves bolted together over and under the pipe.
    let mut steel = Parts::new();
    steel.turned(
        &[
            (PIPE + 0.001, -0.024),
            (PIPE + 0.012, -0.024),
            (PIPE + 0.012, 0.024),
            (PIPE + 0.001, 0.024),
        ],
        20,
        at,
        Quat::from_rotation_arc(Vec3::Y, Vec3::X),
    );
    for s in [-1.0_f32, 1.0] {
        let ear = at + Vec3::Y * (s * (PIPE + 0.027));
        steel.add(
            &eased(Vec3::new(0.044, 0.034, 0.030), 0.004),
            Mat4::from_rotation_translation(Quat::IDENTITY, ear),
        );
        steel.rod(ear - Vec3::Z * 0.027, ear + Vec3::Z * 0.027, 0.0085, 6);
    }
    skin.add(Cell::Steel.dye(steel.mesh()), rigid(0));
    // The gearbox on its two cheeks.
    let mut body = Parts::new();
    body.add(
        &eased(Vec3::new(0.088, 0.078, 0.076), 0.012),
        Mat4::from_rotation_translation(Quat::IDENTITY, at + Vec3::Z * SCREW),
    )
    .turned(
        &[
            (0.0, 0.0),
            (0.033, 0.0),
            (0.033, 0.010),
            (0.021, 0.020),
            (0.019, 0.034),
            (0.0, 0.034),
        ],
        20,
        at + Vec3::Z * (SCREW + 0.036),
        Quat::from_rotation_arc(Vec3::Y, Vec3::Z),
    );
    for s in [-1.0_f32, 1.0] {
        body.add(
            &eased(Vec3::new(0.050, 0.012, SCREW - PIPE), 0.003),
            Mat4::from_rotation_translation(
                Quat::IDENTITY,
                at + Vec3::new(0.0, s * 0.028, (SCREW + PIPE) * 0.5),
            ),
        );
    }
    skin.add(Cell::Enamel.dye(body.mesh()), rigid(0));

    // The wheel: a rim on three spokes, and the grip that one swings it round by.
    let hub = seat(x, 0);
    let mut wheel = Parts::new();
    wheel.ring(hub, Vec3::Z, RIM, 0.0085).rod(
        hub - Vec3::Z * 0.030,
        hub + Vec3::Z * 0.014,
        0.020,
        14,
    );
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + 0.5;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        wheel.rod(hub + out * 0.015, hub + out * RIM, 0.0062, 8);
    }
    skin.add(Cell::Enamel.dye(wheel.mesh()), rigid(first));
    let out = Vec3::new(0.5_f32.cos(), 0.5_f32.sin(), 0.0) * RIM;
    let mut grip = Parts::new();
    grip.turned(
        &[
            (0.0, 0.004),
            (0.011, 0.006),
            (0.0145, 0.026),
            (0.0125, 0.058),
            (0.0, 0.064),
        ],
        14,
        hub + out,
        Quat::from_rotation_arc(Vec3::Y, Vec3::Z),
    );
    skin.add(Cell::Rubber.dye(grip.mesh()), rigid(first));

    // The screw and the claw on its end, which reaches in between two bolts.
    let claw = seat(x, 1);
    let mut bright = Parts::new();
    bright.rod(claw, claw + Vec3::X * 0.265, 0.0105, 12);
    for k in 0..12 {
        let p = claw + Vec3::X * (0.030 + 0.0194 * k as f32);
        bright.rod(p, p + Vec3::X * 0.0075, 0.0124, 7);
    }
    skin.add(Cell::Bright.dye(bright.mesh()), rigid(first + 1));
    let mut steel = Parts::new();
    steel
        .rod(claw - Vec3::X * 0.014, claw + Vec3::X * 0.012, 0.020, 16)
        .add(
            &eased(Vec3::new(0.013, 0.036, 0.072), 0.003),
            Mat4::from_rotation_translation(Quat::IDENTITY, claw - Vec3::Z * 0.036),
        );
    skin.add(Cell::Steel.dye(steel.mesh()), rigid(first + 1));
}

/// Moves the clamp of the gap at `x`, jolted by `jolt`.
pub fn work(scene: &mut Scene, bones: &[NodeId], x: f32, way: Way, jolt: Vec3) {
    for (b, node) in bones.iter().enumerate() {
        let (at, turn) = if b == 0 {
            (Vec3::ZERO, Quat::from_rotation_z(-TURNS * TAU * way.hand))
        } else {
            // It is run out and swung over the flange once the length hangs there.
            let out = 1.0 - smooth(HOME - 0.02, HOME + 0.22, way.clock);
            let up = UP * (1.0 - smooth(HOME + 0.16, HOME + 0.42, way.clock));
            let bites = SLACK * (1.0 - smooth(0.0, 0.16, way.hand));
            let goes = super::fit::sag(way.hand).x;
            (
                Vec3::X * (ASIDE * out - bites + goes),
                Quat::from_rotation_x(up),
            )
        };
        if let Some(t) = scene.transform_mut(*node) {
            (t.position, t.rotation) = (seat(x, b) + at + jolt, turn);
        }
    }
}

/// A drop at the lowest point of the joint that is being drawn up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Drip {
    #[default]
    Dry,
    /// Gathers, this far of `1.0`.
    Gathers(f32),
    /// Falls, for so many seconds.
    Falls(f32),
    /// Has landed, so many seconds ago.
    Lies(f32),
}

/// Height it falls from, off the axis of the run.
const LIP: f32 = -0.190;
/// How long the rings of one that has landed are seen.
const LIES: f32 = 0.5;

impl Drip {
    /// `dt` seconds later, with the wheel `hand` round: the further home the length is, the slower
    /// they come, and the one that hangs there at the end is the last.
    fn step(self, hand: f32, dt: f32) -> Self {
        let fall = (2.0 * (RUN.0 + LIP) / 9.8).sqrt();
        match self {
            Self::Dry if hand < 1.0 => Self::Gathers(0.0),
            Self::Dry => Self::Dry,
            Self::Gathers(f) if f >= 1.0 => Self::Falls(0.0),
            Self::Gathers(f) => Self::Gathers(f + dt / (0.22 + 1.3 * hand * hand)),
            Self::Falls(t) if t >= fall => Self::Lies(0.0),
            Self::Falls(t) => Self::Falls(t + dt),
            Self::Lies(t) if t >= LIES || (hand < 1.0 && t > 0.1) => Self::Dry,
            Self::Lies(t) => Self::Lies(t + dt),
        }
    }
}

/// What was left in the run, and comes out of the joint while it is drawn up: a thread of water
/// first, drops when it is nearly home, one last one, and what they leave on the floor.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Leak {
    /// How strong the thread is, `0.0..=1.0`.
    flow: f32,
    drip: Drip,
    /// How wet the floor under it is.
    wet: f32,
}

impl Leak {
    pub fn step(self, hand: f32, dt: f32) -> Self {
        let runs = smooth(0.02, 0.10, hand) * (1.0 - smooth(0.50, 0.80, hand));
        let flow = self.flow + (runs - self.flow) * (1.0 - (-5.0 * dt).exp());
        let flow = if runs == 0.0 && flow < 0.04 {
            0.0
        } else {
            flow
        };
        // The drops take over where the thread breaks off.
        let drip = if flow > 0.12 || (self.drip == Drip::Dry && hand < 0.5) {
            Drip::Dry
        } else {
            self.drip.step(hand, dt)
        };
        let lands = flow * 0.45 * dt + f32::from(matches!(drip, Drip::Lies(0.0))) * 0.05;
        Self {
            flow,
            drip,
            wet: (self.wet + lands - dt / 26.0).clamp(0.0, 1.0),
        }
    }

    pub fn dry(&self) -> bool {
        *self == Self::default()
    }

    /// Shows it under the right-hand joint of the gap at `x`.
    pub fn show(self, scene: &mut Scene, node: NodeId, x: f32) {
        scene.set_visible(node, !self.dry());
        if self.dry() {
            return;
        }
        let (size, fallen, landed) = match self.drip {
            Drip::Dry => (0.0, 0.0, -1.0),
            Drip::Gathers(f) => (f.min(1.0), 0.0, -1.0),
            Drip::Falls(t) => (1.0, 4.9 * t * t, -1.0),
            Drip::Lies(t) => (0.0, 0.0, t),
        };
        if let Some(t) = scene.transform_mut(node) {
            t.position = on(x) + Vec3::X * (HALF - 0.004);
        }
        if let Some(look) = scene.shader_mut(node) {
            look.uniforms[0] = [size, fallen, landed, self.flow];
            look.uniforms[1] = [self.wet, 0.0, 0.0, 0.0];
        }
    }
}

/// Half as wide as the strip it falls in is, and as the place it lands on.
const STRIP: f32 = 0.018;
const SPOT: f32 = 0.26;

/// The strip of air it falls through and the place where it lands, told apart by the whole part of
/// `u`. The node is at the joint.
pub fn drops(scene: &mut Scene) -> NodeId {
    let mut batch = Batch::new();
    let tall = RUN.0 + LIP + 0.012;
    let strip = |u: f32, v: f32| {
        (
            Vec3::new((u * 2.0 - 1.0) * STRIP, LIP + 0.012 - tall * v, 0.022),
            [0.02 + 0.96 * u, v * tall],
        )
    };
    batch.add(&sheet(1, 1, strip), Mat4::IDENTITY);
    let spot = |u: f32, v: f32| {
        let p = Vec2::new(u * 2.0 - 1.0, v * 2.0 - 1.0) * SPOT;
        (
            Vec3::new(p.x, 0.009 - RUN.0, 0.022 + p.y),
            [1.02 + 0.96 * u, v],
        )
    };
    batch.add(&sheet(1, 1, spot), Mat4::IDENTITY);
    let node = scene.add(
        Mesh::from_shader(
            Geometry::custom(whole(batch)),
            ShaderMaterial::from_fragment(DROP_WGSL)
                .transparent()
                .with_depth_write(false)
                .with_double_sided(true),
        )
        .with_name("run-drip")
        .with_cast_shadow(false)
        .with_pickable(false),
    );
    scene.set_visible(node, false);
    node
}

/// Uniform 0 = (how big the drop has grown, how far it has fallen, seconds since it landed or
/// less than nothing, how strong the thread runs), uniform 1 = (how wet the floor is, -, -, -).
const DROP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let size = model.custom[0].x;
    let fallen = model.custom[0].y;
    let landed = model.custom[0].z;
    let flow = model.custom[0].w;
    let wet = model.custom[1].x;
    let now = scene.time.x;
    let light = relic_probe_light(in.world_pos + vec3<f32>(0.0, 0.1, 0.25), vec3<f32>(0.0, 0.5, 0.86));
    if (in.uv.x < 1.0) {
        let across = ((in.uv.x - 0.02) / 0.96 * 2.0 - 1.0) * 0.018;
        let down = in.uv.y - 0.012;
        if (flow > 0.0) {
            // Drawn thinner as it falls, and after a while into beads.
            let speed = sqrt(0.16 + 19.6 * max(down, 0.0));
            let along = down / speed * 9.0;
            let sway = 0.0012 * sin(along * 3.0 - now * 11.0) * smoothstep(0.0, 0.4, down);
            let bead = 0.5 + 0.5 * sin(now * 46.0 - along * 11.0);
            let broken = smoothstep(0.30 * flow + 0.06, 0.30 * flow + 0.50, down);
            let wide = (0.0016 + 0.0034 * sqrt(flow)) * mix(1.25, 0.8, smoothstep(0.0, 0.5, down))
                * mix(1.0, 1.35 * smoothstep(0.25, 0.8, bead), broken);
            let d = abs(across - sway) / max(wide, 0.0001);
            if (d > 1.0 || down < -0.004) { discard; }
            let rim = smoothstep(0.35, 1.0, d);
            let side = (across - sway) / max(wide, 0.0001);
            let glint = exp(-pow((side + 0.38) / 0.22, 2.0)) * (0.6 + 0.4 * sin(along * 7.0 - now * 23.0));
            let c = light * (vec3<f32>(0.22, 0.25, 0.25) * (1.0 - rim) + vec3<f32>(1.9) * glint
                + vec3<f32>(0.5, 0.56, 0.56) * smoothstep(0.1, 0.8, side) * (1.0 - rim));
            return vec4<f32>(c, 0.34 + 0.36 * rim + 0.5 * glint);
        }
        if (landed >= 0.0 || size <= 0.0) { discard; }
        let r = 0.0030 + 0.0040 * size;
        // It hangs by a neck, and is drawn out as it falls.
        let long = 1.0 + min(fallen * 9.0, 5.0);
        let middle = fallen + r * (0.2 + 1.1 * size);
        var d = length(vec2<f32>(across, (down - middle) / long)) / r;
        if (fallen <= 0.0 && down < middle) {
            let neck = r * mix(1.0, 0.55, size) * mix(1.5, 1.0, smoothstep(-0.004, middle, down));
            d = min(d, abs(across) / neck);
        }
        if (d > 1.0) { discard; }
        let rim = smoothstep(0.35, 1.0, d);
        let glint = exp(-pow(length(vec2<f32>(across + r * 0.35, (down - middle) / long + r * 0.35)) / (r * 0.34), 2.0));
        let foot = smoothstep(0.1, 0.9, (down - middle) / r) * (1.0 - rim);
        let c = light * (vec3<f32>(0.16, 0.18, 0.18) * (1.0 - rim) + vec3<f32>(2.2) * glint + vec3<f32>(0.55, 0.62, 0.62) * foot);
        return vec4<f32>(c, 0.42 + 0.45 * rim + 0.5 * glint);
    }
    // What lies there is dark, a little glossy, and dries from its edge.
    let q = (vec2<f32>((in.uv.x - 1.02) / 0.96, in.uv.y) * 2.0 - 1.0) * 0.26;
    let a = atan2(q.y, q.x);
    let r = length(q) * (1.0 + 0.16 * sin(a * 3.0 + 1.0) + 0.09 * sin(a * 7.0 + 2.0) + 0.05 * sin(a * 17.0));
    let wide = 0.045 + 0.16 * sqrt(wet);
    let pool = smoothstep(wide, wide * 0.82, r) * smoothstep(0.0, 0.16, wet);
    var ring = 0.0;
    if (flow > 0.0) {
        let age = fract(now * 5.0);
        ring = (exp(-pow((r - 0.010 - 0.075 * age) / 0.005, 2.0)) * (1.0 - age)
            + exp(-pow((r - 0.010 - 0.075 * fract(age + 0.5)) / 0.005, 2.0)) * (1.0 - fract(age + 0.5))) * sqrt(flow);
    } else if (landed >= 0.0) {
        ring = exp(-pow((r - 0.010 - landed * 0.24) / 0.005, 2.0)) * exp(-landed * 7.0);
    }
    let off = normalize(scene.camera_pos.xyz - in.world_pos);
    let sheen = pool * pow(1.0 - clamp(off.y, 0.0, 1.0), 3.0) * 0.35;
    let body = clamp(pool * 0.50 + ring * 0.6, 0.0, 0.95);
    if (body < 0.005) { discard; }
    let c = light * (vec3<f32>(0.05, 0.048, 0.044) * pool + vec3<f32>(0.85, 0.95, 0.95) * (ring * 0.6 + sheen));
    return vec4<f32>(c, body);
}
"#;

/// What happens once at a gap as its wheel goes round: when, and what it does to the tackle.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// Seconds since the last jolt, and how hard it was.
    jolt: (f32, f32),
    /// Seconds since dust or air last came out, how quickly it spreads, and how much there is.
    pub puff: (f32, f32),
    was: f32,
    pub leak: Leak,
}

impl Default for Moment {
    fn default() -> Self {
        Self {
            jolt: (1e3, 0.0),
            puff: (1e3, 1.0),
            was: 0.0,
            leak: Leak::default(),
        }
    }
}

impl Moment {
    /// `dt` seconds later, at gap `k`, with its wheel `hand` round.
    pub fn step(&mut self, k: usize, hand: f32, dt: f32) {
        self.jolt.0 += dt;
        self.puff.0 += dt * self.puff.1;
        let was = std::mem::replace(&mut self.was, hand);
        let passed = |at: f32| was < at && hand >= at;
        // What jumps all the way was put there.
        if hand - was < 0.5 {
            match TEMPER[k] {
                Temper::Knocks => {
                    for (at, hard) in [
                        (0.46, 0.6),
                        (0.50, 0.35),
                        (0.72, 1.0),
                        (0.77, 0.5),
                        (0.92, 0.8),
                    ] {
                        if passed(at) {
                            self.jolt = (0.0, hard);
                            self.puff = (0.30, 1.1);
                        }
                    }
                }
                Temper::Stiff => {
                    for n in 0..5 {
                        if passed((n as f32 + 0.78) / 5.0) {
                            self.jolt = (0.0, 0.45);
                            self.puff = (0.34, 1.0);
                        }
                    }
                }
                Temper::Breathes => {
                    if passed(0.38) {
                        self.puff = (0.0, 0.42);
                    }
                }
            }
            if passed(1.0) {
                // Home, with a knock.
                self.jolt = (0.0, 0.8);
                self.puff = (0.0, 1.0);
            }
        }
        self.leak = self.leak.step(hand, dt);
    }

    /// How far the jolt throws the tackle now.
    pub fn thrown(&self) -> Vec3 {
        let (age, hard) = self.jolt;
        if age > 0.9 {
            return Vec3::ZERO;
        }
        let swing = (-age * 7.0).exp() * hard * 0.0065;
        Vec3::new(
            (age * 71.0).sin() * 0.6,
            (age * 58.0).cos(),
            (age * 83.0).sin() * 0.8,
        ) * swing
    }

    /// Whether anything of it is still to be seen moving.
    pub fn moves(&self) -> bool {
        self.jolt.0 < 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// However a gap goes, it starts where the slings have the length and ends with it home, and
    /// winding on never lets the bolts out again.
    #[test]
    fn every_gap_comes_home() {
        for k in 0..TEMPER.len() {
            assert_eq!(Way::new(k, 9.0, 0.0).t, HANGS);
            assert!((Way::new(k, 9.0, 1.0).t - DONE).abs() < 1e-5);
            let mut last = 0.0;
            for step in 0..=200 {
                let t = Way::new(k, 9.0, step as f32 / 200.0).t;
                assert!(t >= last - 1e-6, "gap {k} slips at {step}");
                last = t;
            }
            let (wheel, hold) = wheel(k);
            let teeth = wheel.travel.abs() / TAU * f32::from(wheel.teeth);
            assert!(teeth.fract() < 1e-4, "the last tooth holds it: {teeth}");
            assert!(hold < 5.0, "gap {k} is a chore");
        }
        let mut each: Vec<_> = TEMPER.iter().map(|t| format!("{t:?}")).collect();
        each.sort();
        each.dedup();
        assert_eq!(each.len(), TEMPER.len());
    }

    /// Water runs while the length is drawn up and stops when it is home: one drop after that at
    /// the most, and the floor dries.
    #[test]
    fn the_drip_stops() {
        let (mut leak, mut ran, mut after) = (Leak::default(), 0.0_f32, 0);
        for step in 0..120 * 60 {
            let hand = (step as f32 / 480.0).min(1.0);
            let next = leak.step(hand, 1.0 / 120.0);
            if matches!(next.drip, Drip::Falls(0.0)) && hand >= 1.0 {
                after += 1;
            }
            ran = ran.max(next.flow);
            leak = next;
        }
        assert!(ran > 0.8, "{ran}");
        assert!(after <= 1, "{after} drops after the last");
        assert!(leak.dry(), "{leak:?}");
    }
}
