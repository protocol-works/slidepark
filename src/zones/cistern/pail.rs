//! The tipping bucket: water runs up out of a standpipe into a bucket hung mouth down over it,
//! until the bucket is full, rolls over and throws the lot at the ceiling.

pub(super) mod spill;

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::liquid::spill::POURS;
use super::{Set, fx, geo};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zone::Collider;
use spill::{Spill, WASHES};

/// The trunnions the bucket turns on.
pub(super) const PIVOT: Vec3 = Vec3::new(-1.25, 2.02, 2.25);
/// The tap's cross handle.
pub(super) const TAP: Vec3 = Vec3::new(-1.035, 0.86, 2.25);
/// Top of the spout, and how fast the water leaves it.
pub(super) const SPOUT: f32 = 1.2;
/// Depth and mouth of the bucket.
const DEEP: f32 = 0.46;
const MOUTH: f32 = 0.27;
/// Seconds it takes to fill, to roll over, to stay and to come back.
const FILL: f32 = 3.4;
const ROLL: f32 = 0.46;
const STAY: f32 = 1.0;
const BACK: f32 = 1.6;
/// How far it hangs over when it is full, and how far over it goes.
const HANGS: f32 = 0.36;
const OVER: f32 = 2.45;
/// How far into its roll it starts to pour.
const POURS_AT: f32 = ROLL * 0.62;

/// Ripples for the water in the bucket, two tiles across: a few waves, each its own way.
fn ripples() -> Texture2D {
    const SIZE: u32 = 256;
    // Whole waves along `u` and `v`, so that it tiles; how steep they are; where they start.
    const WAVES: [(Vec2, f32, f32); 5] = [
        (Vec2::new(1.0, 0.0), 0.11, 0.3),
        (Vec2::new(-1.0, 1.0), 0.1, 1.9),
        (Vec2::new(1.0, 2.0), 0.07, 4.0),
        (Vec2::new(2.0, -1.0), 0.05, 2.6),
        (Vec2::new(-1.0, -3.0), 0.03, 5.2),
    ];
    let mut texels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for k in 0..SIZE * SIZE {
        let at = Vec2::new((k % SIZE) as f32, (k / SIZE) as f32) / SIZE as f32;
        let slope: Vec2 = WAVES
            .iter()
            .map(|&(waves, steep, start)| {
                waves.normalize() * (steep * (TAU * waves.dot(at) + start).cos())
            })
            .sum();
        let n = slope.extend(1.0).normalize() * 0.5 + 0.5;
        texels.extend(n.to_array().map(|v| (v * 255.0).round() as u8));
        texels.push(255);
    }
    Texture2D::from_linear_rgba8(SIZE, SIZE, texels)
}

/// What the bucket is doing.
#[derive(Clone, Copy, Debug)]
enum Doing {
    /// Filling: how full it is, and the seconds it would take from empty.
    Fills(f32, f32),
    /// Rolling over and back: seconds since it went.
    Tips(f32),
}

/// The bucket and its water.
pub(super) struct Pail {
    shell: [NodeId; 2],
    /// The water in it.
    pub(super) inside: NodeId,
    pub(super) stream: NodeId,
    /// What stands for the spill in the baked hall, and the spill.
    slop: NodeId,
    spill: Option<Spill>,
    pub(super) handle: NodeId,
    doing: Doing,
    /// How far its stream was open a frame ago.
    was_open: f32,
    /// No two spills are the same.
    seed: f32,
    /// Where the last one got to the ceiling, and the seconds since.
    washed: (Vec2, f32),
}

/// Radius of the bucket `y` above its trunnions; its mouth is at the bottom.
fn wide(y: f32) -> f32 {
    let k = (y + DEEP * 0.5) / DEEP;
    MOUTH + (0.19 - MOUTH) * k
}

/// Builds it on the pier west of the nave.
pub(super) fn build(set: &mut Set<'_, '_>, light: [f32; 3]) -> Pail {
    let face = Vec3::new(-1.8, PIVOT.y, PIVOT.z);
    let up = Quat::IDENTITY;
    let mut iron = Parts::new();
    // Two arms off a wall plate, each with a bearing at its end.
    iron.block(
        Vec3::new(0.024, 0.3, 0.86),
        0.008,
        face + Vec3::X * 0.012,
        up,
    );
    for s in [-1.0_f32, 1.0] {
        let arm = face + Vec3::Z * (s * 0.35);
        let end = PIVOT + Vec3::Z * (s * 0.35);
        iron.block(Vec3::new(0.57, 0.06, 0.016), 0.004, (arm + end) * 0.5, up)
            .block(
                Vec3::new(0.57, 0.012, 0.05),
                0.004,
                (arm + end) * 0.5 - Vec3::Y * 0.03,
                up,
            )
            .rod(
                arm + Vec3::Y * 0.22,
                end + Vec3::new(-0.08, 0.03, 0.0),
                0.011,
                10,
            )
            .turned(
                &[
                    (0.0, -0.028),
                    (0.052, -0.028),
                    (0.056, -0.02),
                    (0.056, 0.02),
                    (0.052, 0.028),
                    (0.0, 0.028),
                ],
                22,
                end,
                Quat::from_rotation_arc(Vec3::Y, Vec3::Z),
            );
        for y in [-0.11, 0.11] {
            iron.turned(
                &[
                    (0.0, 0.0),
                    (0.019, 0.0),
                    (0.019, 0.012),
                    (0.01, 0.014),
                    (0.01, 0.026),
                    (0.0, 0.028),
                ],
                6,
                arm + Vec3::new(0.024, y, s * 0.045),
                Quat::from_rotation_arc(Vec3::Y, Vec3::X),
            );
        }
    }
    // The standpipe under it.
    let foot = Vec3::new(PIVOT.x, 0.0, PIVOT.z);
    iron.turned(
        &[
            (0.0, 0.0),
            (0.15, 0.0),
            (0.15, 0.02),
            (0.08, 0.03),
            (0.062, 0.06),
            (0.056, 0.12),
            (0.056, 0.7),
            (0.075, 0.72),
            (0.085, 0.78),
            (0.09, 0.86),
            (0.085, 0.94),
            (0.075, 1.0),
            (0.056, 1.02),
            (0.05, 1.08),
            (0.064, SPOUT - 0.03),
            (0.066, SPOUT),
            (0.058, SPOUT + 0.003),
            (0.048, 1.1),
            (0.0, 1.07),
        ],
        32,
        foot,
        up,
    )
    .turned(
        &[
            (0.0, 0.07),
            (0.06, 0.07),
            (0.06, 0.11),
            (0.066, 0.115),
            (0.066, 0.13),
            (0.032, 0.138),
            (0.024, 0.17),
            (0.014, 0.175),
            (0.014, 0.22),
            (0.0, 0.22),
        ],
        24,
        foot + Vec3::Y * TAP.y,
        Quat::from_rotation_arc(Vec3::Y, Vec3::X),
    );
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        iron.turned(
            &[
                (0.0, 0.0),
                (0.012, 0.0),
                (0.012, 0.01),
                (0.007, 0.012),
                (0.007, 0.018),
                (0.0, 0.019),
            ],
            6,
            foot + Vec3::new(a.cos() * 0.12, 0.021, a.sin() * 0.12),
            up,
        );
    }
    set.detail(iron.mesh(), set.mats.iron, "pail-stand");
    stains(set, face, foot);
    set.colliders.push(Collider::cuboid(
        foot + Vec3::Y * 0.75,
        Vec3::new(0.24, 1.5, 0.24),
    ));
    set.colliders.push(Collider::cuboid(
        Vec3::new(-1.4, PIVOT.y + 0.05, PIVOT.z),
        Vec3::new(0.8, 0.5, 0.76),
    ));

    // The bucket, coopered out of sheet with two hoops and a rolled lip.
    let (low, high) = (-DEEP * 0.5, DEEP * 0.5);
    let mut shell = Parts::new();
    shell
        .turned(
            &[
                (wide(low) - 0.006, low),
                (wide(low) + 0.008, low - 0.006),
                (wide(low) + 0.015, low + 0.004),
                (wide(low) + 0.006, low + 0.014),
                (wide(-0.11) + 0.003, -0.115),
                (wide(-0.1) + 0.011, -0.11),
                (wide(-0.08) + 0.011, -0.085),
                (wide(-0.07) + 0.003, -0.08),
                (wide(0.1) + 0.003, 0.095),
                (wide(0.11) + 0.01, 0.1),
                (wide(0.13) + 0.01, 0.125),
                (wide(0.14) + 0.003, 0.13),
                (wide(high) + 0.003, high),
                (wide(high) - 0.01, high + 0.01),
                (0.0, high + 0.004),
            ],
            56,
            Vec3::ZERO,
            up,
        )
        .turned(
            &[
                (0.0, high - 0.004),
                (wide(high) - 0.005, high - 0.004),
                (wide(low) - 0.006, low),
            ],
            56,
            Vec3::ZERO,
            up,
        );
    for s in [-1.0, 1.0] {
        shell
            .rod(Vec3::Z * (s * 0.2), Vec3::Z * (s * 0.375), 0.02, 14)
            .block(
                Vec3::new(0.12, 0.12, 0.012),
                0.004,
                Vec3::Z * (s * (wide(0.0) + 0.008)),
                up,
            );
    }
    let shell = shell.mesh();
    let pose = Pose3::new(PIVOT, up);
    let worn = set.mats.red.with_double_sided(true);
    let new = set.mats.red_new.with_double_sided(true);
    let mut spawn = |material: StandardMaterial, name: &str, seen: bool| {
        let mut parts = Parts::new();
        parts.add(&shell, Mat4::IDENTITY);
        let node = parts.spawn(&mut set.scene, material, name, pose);
        set.probe_lit.push(node);
        set.scene.set_visible(node, seen);
        node
    };
    let shell = [
        spawn(worn, "now-pail", true),
        spawn(new, "then-pail", false),
    ];

    let mut disc = geo::empty();
    geo::patch(&mut disc, (30, 3), |a, b| {
        let a = a * TAU;
        (
            Vec3::new(a.cos() * b, 0.0, a.sin() * b),
            Vec3::NEG_Y,
            [a.cos() * b, a.sin() * b],
        )
    });
    let water = StandardMaterial::from_hex(0x0a1614)
        .with_roughness(0.12)
        .with_clearcoat(1.0, 0.02)
        .with_normal_map(set.scene.add_texture(ripples()))
        .with_double_sided(true);
    let inside = set.detail(disc, water, "pail-water");

    let mut cross = Parts::new();
    for k in 0..4 {
        let a = k as f32 * PI * 0.5 + 0.4;
        let way = Vec3::new(0.0, a.cos(), a.sin());
        cross
            .cone(way * 0.012, way * 0.062, 0.0085, 0.0075, 10)
            .egg(Vec3::splat(0.0125), way * 0.066, up);
    }
    cross.turned(
        &[
            (0.0, -0.012),
            (0.02, -0.012),
            (0.022, 0.0),
            (0.018, 0.012),
            (0.0, 0.014),
        ],
        16,
        Vec3::ZERO,
        Quat::from_rotation_arc(Vec3::Y, Vec3::X),
    );
    let handle = cross.spawn(&mut set.scene, set.mats.brass, "tap", Pose3::new(TAP, up));
    set.probe_lit.push(handle);

    let stream = fx::stream(set, foot + Vec3::Y * (SPOUT - 0.02), light);
    let slop = fx::stream(set, PIVOT, light);
    Pail {
        shell,
        inside,
        stream,
        slop,
        spill: None,
        handle,
        doing: Doing::Fills(0.82, FILL),
        was_open: 1.0,
        seed: 0.31,
        washed: (Vec2::ZERO, WASHES),
    }
}

/// The rust on the stand: the wall plate at `face`, the arms, and the pipe at `foot`.
fn stains(set: &mut Set<'_, '_>, face: Vec3, foot: Vec3) {
    let up = Quat::IDENTITY;
    let rust = &mut set.rust;
    rust.round(
        &[
            (0.15, 0.0),
            (0.15, 0.02),
            (0.08, 0.03),
            (0.062, 0.06),
            (0.056, 0.12),
            (0.056, 0.7),
        ],
        0.4,
        foot,
        up,
    )
    .round(
        &[
            (0.066, SPOUT),
            (0.064, SPOUT - 0.03),
            (0.05, 1.08),
            (0.056, 1.02),
        ],
        0.1,
        foot,
        up,
    )
    .round(
        &[(0.066, 0.115), (0.066, 0.13), (0.032, 0.138), (0.024, 0.17)],
        0.06,
        foot + Vec3::Y * TAP.y,
        Quat::from_rotation_arc(Vec3::Y, Vec3::X),
    );
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        rust.bolt(
            0.012,
            0.02,
            foot + Vec3::new(a.cos() * 0.12, 0.021, a.sin() * 0.12),
            up,
        );
    }
    let plate = face + Vec3::new(0.024, -0.149, 0.0);
    rust.edge(
        plate - Vec3::Z * 0.425,
        plate + Vec3::Z * 0.425,
        Vec3::Y * 0.13,
        Vec3::X,
    );
    for s in [-1.0_f32, 1.0] {
        let arm = face + Vec3::Z * (s * 0.35);
        for y in [-0.11, 0.11] {
            let at = arm + Vec3::new(0.0245, y, s * 0.045);
            rust.bolt(0.019, 0.028, at, Quat::from_rotation_arc(Vec3::Y, Vec3::X))
                .run(
                    at - Vec3::Y * 0.015,
                    Vec3::Z * 0.016,
                    Vec3::Y * -0.14,
                    Vec3::X,
                );
        }
        let low = arm + Vec3::new(0.03, -0.0235, s * 0.0085);
        rust.edge(low, low + Vec3::X * 0.54, Vec3::Y * 0.045, Vec3::Z * s);
    }
}

/// What the bucket is throwing at the ceiling.
pub(super) struct Slop {
    /// Where it lands.
    pub(super) at: Vec2,
    /// Seconds since it got there.
    pub(super) since: f32,
}

impl Pail {
    /// Takes over what the hall was not baked with: the face of the water in it, and the spill.
    pub(super) fn take(&mut self, scene: &mut Scene, face: Option<NodeId>, spill: Option<Spill>) {
        self.inside = face.unwrap_or(self.inside);
        self.spill = spill;
        scene.set_visible(self.slop, false);
    }

    /// The water going into it, in it and out of it, and where each of them is lit.
    pub(super) fn water(&self) -> impl Iterator<Item = (NodeId, Vec3)> + use<> {
        let (at, _) = self.washed;
        let here = Vec3::new(at.x, PIVOT.y + 1.2, at.y);
        let spill = (self.spill.as_ref()).map(|spill| [spill.wash, spill.film.node]);
        [(self.inside, PIVOT)]
            .into_iter()
            .chain(spill.into_iter().flatten().map(move |node| (node, here)))
    }

    /// Whether it hangs on its side, with its iron in the way of its own stream.
    pub(super) fn tipped(&self) -> bool {
        self.stands().0.abs() > 0.7
    }

    /// How much the last spill still shakes the water, `0.0..=1.0`.
    pub(super) fn shakes(&self) -> f32 {
        let (_, since) = self.washed;
        (-1.1 * since).exp() * (1.0 - since / WASHES).max(0.0)
    }

    /// Moves it on by `dt`, however long that is; `open` is how far its stream is open.
    fn advance(&mut self, open: f32, dt: f32) {
        // The water that has been held back comes with a rush: however full the bucket was left,
        // it goes over as long after that as it takes to fill.
        if let Doing::Fills(full, _) = self.doing
            && self.was_open < 0.5
            && open >= 0.5
        {
            self.doing = Doing::Fills(full, FILL / (1.0 - full).max(0.05));
        }
        self.was_open = open;
        let mut left = dt;
        while left > 0.0 {
            let step = left.min(0.05);
            left -= step;
            self.doing = match self.doing {
                Doing::Fills(full, _) if full >= 1.0 => {
                    self.seed = (self.seed + 0.377).fract();
                    Doing::Tips(step)
                }
                Doing::Fills(full, takes) => {
                    Doing::Fills((full + open * step / takes).min(1.0), takes)
                }
                Doing::Tips(t) if t > ROLL + STAY + BACK => Doing::Fills(0.0, FILL),
                Doing::Tips(t) => Doing::Tips(t + step),
            };
        }
    }

    /// How far it is turned about its trunnions, and how full it is.
    fn stands(&self) -> (f32, f32) {
        let ease = |k: f32| {
            let k = k.clamp(0.0, 1.0);
            k * k * (3.0 - 2.0 * k)
        };
        match self.doing {
            // The fuller it is the harder it hangs over, and the less it keeps still.
            Doing::Fills(full, _) => {
                let uneasy = 0.07 * full.powi(4) * (full * 31.0).sin();
                (HANGS * full.powf(1.7) + uneasy, full)
            }
            // It goes slowly for a moment and then all at once, and bounces where it stops.
            Doing::Tips(t) if t < ROLL + STAY => {
                let rebound = t - ROLL;
                let turn = if rebound < 0.0 {
                    HANGS + (OVER - HANGS) * (t / ROLL).powf(2.4)
                } else {
                    OVER - 0.30 * ((-5.5 * rebound).exp() * (rebound * 15.0).sin()).abs()
                };
                (turn, 1.0 - ease((t - POURS_AT) / POURS))
            }
            // It comes back with a wobble.
            Doing::Tips(t) => {
                let t = (t - ROLL - STAY) / BACK;
                let swing = (-4.5 * t).exp() * (t * 13.0).cos();
                (OVER * swing * (1.0 - t).max(0.0), 0.0)
            }
        }
    }

    /// Moves it on by `dt` and shows it. `level` is where the water lies. Returns the spill while
    /// it is hitting the water.
    pub(super) fn step(
        &mut self,
        scene: &mut Scene,
        open: f32,
        level: f32,
        dt: f32,
    ) -> Option<Slop> {
        self.advance(open, dt);
        let (turn, full) = self.stands();
        let turned = Quat::from_rotation_z(turn);
        for node in self.shell {
            if let Some(t) = scene.transform_mut(node) {
                t.rotation = turned;
            }
        }
        let y = DEEP * 0.5 - 0.02 - full * (DEEP - 0.07);
        if let Some(t) = scene.transform_mut(self.inside) {
            t.position = PIVOT + turned * (Vec3::Y * y);
            t.rotation = turned;
            t.scale =
                Vec3::splat(wide(y) - 0.008).with_y(1.0) * if full > 0.01 { 1.0 } else { 0.001 };
        }
        self.pour(scene, level, dt)
    }

    fn pour(&mut self, scene: &mut Scene, level: f32, dt: f32) -> Option<Slop> {
        let rise = (level - PIVOT.y).max(0.1);
        // How long the first of it is on its way, as the shader has it.
        let flight = ((0.2 + 19.62 * rise).sqrt() - 0.45) / 9.81;
        let run = match self.doing {
            Doing::Tips(t) => t - POURS_AT,
            Doing::Fills(..) => -1.0,
        };
        self.washed.1 += dt;
        if run >= flight && self.washed.1 > run {
            let at = Vec2::new(PIVOT.x + 0.22 + 0.72 * flight, PIVOT.z);
            self.washed = (at, run - flight);
        }
        let (at, since) = self.washed;
        let Spill { film, wash } = self.spill.as_ref()?;
        let wash = *wash;
        film.show(scene, run);
        scene.set_visible(wash, since < WASHES);
        if let Some(t) = scene.transform_mut(wash) {
            t.position = Vec3::new(at.x, level, at.y);
        }
        if let Some(shader) = scene.shader_mut(wash) {
            shader.uniforms[0] = [since, 1.0, self.seed, 0.0];
        }
        (since < POURS).then_some(Slop { at, since })
    }
}

#[cfg(test)]
mod tests;
