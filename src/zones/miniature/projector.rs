//! The projector and the picture it throws on the wall: a way out, ring behind ring, in black and
//! white. It stands still until the projector has a reel, takes colour from the can only when it
//! runs, and gives way to the real one from the middle outwards.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::loft::BORE;
use super::paints::{BEAM, Paints};
use super::reel::{LEADER, Reel};
use super::small::{Small, woven};
use super::state::{MOUTH, Stage};
use super::tubes;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::zone::Collider;
use crate::zones::cinema::hash;

const LEVEL: Quat = Quat::IDENTITY;

/// Where the projector stands, and how far it is turned to face the mouth.
pub const FOOT: Vec3 = Vec3::new(1.95, 0.0, 2.85);
pub const YAW: f32 = -0.4048;
/// Its lens and the peg for the reel, in its own frame, in which it faces along `-Z`.
const LENS: Vec3 = Vec3::new(0.0, 1.10, -0.36);
const PEG: Vec3 = Vec3::new(-0.13, 1.51, -0.02);
/// [`PEG`] in the loft.
pub const SPINDLE: Vec3 = Vec3::new(1.8384, 1.51, 2.7804);

/// A point of the projector's own frame in the loft.
pub fn stood(p: Vec3) -> Vec3 {
    FOOT + Quat::from_rotation_y(YAW) * p
}

/// How the reel sits on its peg.
pub fn on_spindle() -> Pose3 {
    let across = Quat::from_rotation_y(YAW + std::f32::consts::FRAC_PI_2);
    Pose3::new(SPINDLE, across)
}

/// What one cannot walk through.
pub fn solid() -> Collider {
    Collider::Box {
        center: stood(Vec3::new(0.0, 0.66, 0.03)),
        half_extents: Vec3::new(0.15, 0.66, 0.32),
        rotation: Quat::from_rotation_y(YAW),
    }
}

/// The radius of the picture, how much smaller every ring of the tunnel is than the one before,
/// the point they shrink to, and how many there are.
const WIDE: f32 = BORE * 1.035;
const SHRINK: f32 = 0.70;
const VANISHES: Vec2 = Vec2::new(0.16 * BORE, -0.34 * BORE);
const RINGS: f32 = 9.0;
/// Where the light is that it throws back into the room.
pub const GLOWS: Vec3 = Vec3::new(MOUTH.x - 1.15, MOUTH.y + 0.1, MOUTH.z + 0.1);
/// Pictures a second, few enough to be seen.
const FRAMES: f32 = 13.0;
/// In how many steps it gives way.
const STAGES: usize = 14;

/// The nodes of it.
#[derive(Clone, Copy, Debug)]
pub struct Picture {
    /// The round of white paint on the wall it is thrown on.
    screen: NodeId,
    /// The picture, whole and with a hole of growing size in it.
    stages: [NodeId; STAGES],
    /// The dark at the end of it.
    dark: NodeId,
    beam: NodeId,
    lens: NodeId,
    /// The start of the film: a pale round with a cross on it, the hand that goes round on it, and the
    /// numbers that are counted down.
    leader: [NodeId; 2],
    hand: NodeId,
    numbers: [NodeId; 3],
    /// Scratches on the film, and the hair in the gate.
    scratches: [NodeId; 3],
    /// The ring round the real one.
    rim: NodeId,
}

/// The tunnel as far as `deep` rings in; each knot's texture runs once round and once per ring.
fn tunnel(deep: f32) -> MeshData {
    let fine = (deep * 4.0).ceil().max(1.0) as u16;
    woven(64, fine, |i, j| {
        let (u, t) = (f32::from(i) / 64.0, deep * f32::from(j) / f32::from(fine));
        let near = SHRINK.powf(t);
        let p = VANISHES * (1.0 - near) + Vec2::from_angle(-u * TAU) * WIDE * near;
        (Vec3::new(-0.012, p.y, p.x), [u, t])
    })
}

/// A round in the wall's plane, `out` before it, with one texture over all of it.
fn round(radius: f32, out: f32) -> MeshData {
    let mut mesh = woven(64, 1, |i, j| {
        let way = Vec2::from_angle(-f32::from(i) / 64.0 * TAU) * (1.0 - f32::from(j));
        let p = way * radius;
        (
            Vec3::new(-out, p.y, p.x),
            [0.5 + way.x * 0.5, 0.5 - way.y * 0.5],
        )
    });
    for v in &mut mesh.vertices {
        v.normal = Vec3::NEG_X.to_array();
    }
    mesh
}

/// The white round on the wall, and how it ran.
fn screen() -> MeshData {
    let mut white = Parts::new();
    white.add(&round(WIDE * 1.03, 0.006), Mat4::IDENTITY);
    for k in 0..9 {
        let a = -2.55 + k as f32 * 0.24 + 0.05 * (k as f32 * 2.7).sin();
        let long = 0.05 + 0.055 * (1.0 + (k as f32 * 4.1).sin());
        let wide = 0.012 + 0.004 * (k as f32 * 1.9).cos();
        let foot = Vec2::from_angle(a) * WIDE * 1.02;
        white.sheet(1, 5, |u, v| {
            let taper = if v > 0.8 { 1.25 } else { 0.7 + 0.3 * (1.0 - v) };
            let z = foot.x + (u - 0.5) * wide * taper;
            (
                Vec3::new(-0.005, foot.y + 0.01 - long * v, z),
                [u * 0.02, v * 0.1],
            )
        });
    }
    white.mesh()
}

/// Sheets of light in the beam.
const SHEETS: usize = 11;

/// The light on its way: cones in cones, so that it is thickest in the middle.
fn beam() -> MeshData {
    let mut light = Parts::new();
    let from = stood(LENS);
    for k in 0..SHEETS {
        let part = 1.0 - k as f32 / SHEETS as f32;
        light.add(
            &woven(40, 6, |i, j| {
                let way = Vec2::from_angle(f32::from(i) / 40.0 * TAU) * part;
                let near = from + Vec3::new(0.0, way.y, way.x) * 0.03;
                let far = MOUTH + Vec3::new(-0.02, way.y * WIDE, way.x * WIDE);
                let j = f32::from(j) / 6.0;
                let u = f32::from(i) / 40.0 + k as f32 * 0.37;
                (near.lerp(far, j), [u, j])
            }),
            Mat4::IDENTITY,
        );
    }
    light.mesh()
}

/// How much of the beam somebody with their feet at `feet` sees: none from within, where its sheets
/// would lie across the whole room.
fn beside(feet: Vec3) -> f32 {
    let flat = |p: Vec3| Vec2::new(p.x, p.z);
    let (from, to) = (flat(stood(LENS)), flat(MOUTH));
    let way = to - from;
    let along = ((flat(feet) - from).dot(way) / way.length_squared()).clamp(0.0, 1.0);
    let away = flat(feet).distance(from + way * along) - WIDE * along;
    let k = ((away - 0.10) / 0.35).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The machine: a pillar, the head with its gate and lens, the lamp house with its chimney, and the
/// arm with the empty peg. Painted parts, and bright ones.
fn machine() -> [Small; 2] {
    let (mut body, mut brass) = (Small::new(), Small::new());
    let lie = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    body.turned(
        &[
            (0.001, 0.0),
            (0.21, 0.0),
            (0.21, 0.025),
            (0.07, 0.07),
            (0.045, 0.16),
            (0.040, 0.72),
            (0.065, 0.80),
            (0.08, 0.84),
        ],
        28,
        Vec3::ZERO,
        LEVEL,
    );
    body.block(
        Vec3::new(0.20, 0.035, 0.62),
        0.008,
        Vec3::new(0.0, 0.855, 0.06),
        LEVEL,
    );
    // The head.
    body.block(
        Vec3::new(0.15, 0.30, 0.24),
        0.02,
        Vec3::new(0.0, 1.03, -0.09),
        LEVEL,
    );
    body.block(
        Vec3::new(0.012, 0.22, 0.16),
        0.004,
        Vec3::new(-0.081, 1.04, -0.09),
        LEVEL,
    );
    // The lamp house, with slots for the heat, and its chimney.
    body.block(
        Vec3::new(0.21, 0.32, 0.25),
        0.018,
        Vec3::new(0.0, 1.035, 0.20),
        LEVEL,
    );
    for side in [-1.0, 1.0] {
        for k in 0..5 {
            body.block(
                Vec3::new(0.012, 0.012, 0.15),
                0.002,
                Vec3::new(side * 0.107, 0.93 + k as f32 * 0.03, 0.20),
                Quat::from_rotation_z(side * 0.5),
            );
        }
    }
    body.turned(
        &[
            (0.05, 1.19),
            (0.05, 1.30),
            (0.072, 1.31),
            (0.072, 1.325),
            (0.02, 1.36),
            (0.001, 1.36),
        ],
        20,
        Vec3::Z * 0.21,
        LEVEL,
    );
    // The arm for the reel.
    body.bent(
        &[
            Vec3::new(-0.05, 1.12, -0.06),
            Vec3::new(-0.055, 1.28, -0.05),
            Vec3::new(-0.055, 1.42, -0.03),
            Vec3::new(-0.055, 1.52, PEG.z),
        ],
        0.014,
        8,
    );
    // Lens, peg, crank, and the wheels the film would run over.
    brass.turned(
        &[
            (0.034, 0.20),
            (0.034, 0.25),
            (0.046, 0.255),
            (0.046, 0.30),
            (0.040, 0.305),
            (0.040, 0.345),
            (0.050, 0.35),
            (0.050, 0.362),
            (0.042, 0.362),
            (0.040, 0.352),
        ],
        28,
        Vec3::Y * LENS.y,
        lie,
    );
    let peg = PEG + Vec3::X * 0.075;
    brass.rod(peg, PEG - Vec3::X * 0.045, 0.0095, 12);
    brass.egg(Vec3::splat(0.016), PEG - Vec3::X * 0.05, LEVEL);
    for (y, z) in [(1.13, -0.13), (0.97, -0.13), (1.05, -0.04)] {
        let at = Vec3::new(-0.088, y, z);
        brass.rod(at, at - Vec3::X * 0.028, 0.017, 14);
    }
    let crank = Vec3::new(0.075, 1.02, -0.09);
    brass.rod(crank, crank + Vec3::X * 0.05, 0.007, 8);
    brass.rod(
        crank + Vec3::X * 0.05,
        crank + Vec3::new(0.05, -0.07, 0.02),
        0.006,
        8,
    );
    brass.rod(
        crank + Vec3::new(0.05, -0.07, 0.02),
        crank + Vec3::new(0.10, -0.07, 0.02),
        0.009,
        10,
    );
    // Brass lens focus knurl collar, film-gate latch, and lamp-house toggle switch.
    brass.ring(Vec3::new(0.0, LENS.y, -0.28), Vec3::Z, 0.048, 0.0045);
    brass.ring(Vec3::new(0.0, 0.80, 0.0), Vec3::Y, 0.068, 0.006);
    brass.block(Vec3::new(0.016, 0.028, 0.014), 0.002, Vec3::new(-0.088, 1.15, -0.02), LEVEL);
    brass.rod(Vec3::new(0.108, 0.90, 0.24), Vec3::new(0.132, 0.92, 0.24), 0.004, 6);
    [body, brass]
}

/// Puts up the projector and its picture.
pub fn build(scene: &mut Scene, paints: &Paints) -> Picture {
    let at = Pose3::new(FOOT, Quat::from_rotation_y(YAW));
    let [body, brass] = machine();
    body.spawn(
        scene,
        plain(0x6c766c, 0.34, 0.32).with_clearcoat(0.45, 0.22),
        "projector",
        at,
    );
    brass.spawn(scene, paints.stuff.metal(0xc99a45, 0.22), "projector", at);
    let mut hang = |mesh: MeshData, paint: StandardMaterial, name: &str, at: Vec3| {
        let mesh = Mesh::new(Geometry::custom(mesh), paint.with_double_sided(true));
        scene.add(
            mesh.with_name(name)
                .with_position(at)
                .with_cast_shadow(false),
        )
    };
    let glow = plain(0xfff6e2, 1.0, 0.0).with_emissive(9.0);
    let lens = hang(
        woven(20, 1, |i, j| {
            let way = Vec2::from_angle(f32::from(i) / 20.0 * TAU) * (1.0 - f32::from(j));
            let p = LENS + Vec3::new(way.x, way.y, 0.004) * Vec3::new(0.04, 0.04, 1.0);
            (stood(p), [0.0, 0.0])
        }),
        glow,
        "lens",
        Vec3::ZERO,
    );
    let beam = hang(beam(), paints.beam, "beam", Vec3::ZERO);
    let whitewash = paints.stuff.paint(0xe9e5da).with_normal_scale(0.4);
    let screen = hang(screen(), whitewash, "screen", MOUTH);
    let stages = std::array::from_fn(|k| {
        let deep = RINGS * (1.0 - k as f32 / STAGES as f32);
        hang(tunnel(deep), paints.tunnel, "picture", MOUTH)
    });
    let dark = hang(round(WIDE, 0.022), paints.tunnel_dark, "picture", MOUTH);
    let pale = plain(0xe8e2d4, 1.0, 0.0).with_emissive(0.8);
    let paper = hang(round(WIDE, 0.030), pale, "leader", MOUTH);
    let ink = plain(0x0a0a0a, 1.0, 0.0);
    let [lines, hand, three, two, one] =
        leader().map(|part| hang(part.mesh(), ink, "leader", MOUTH));
    let light = plain(0xfff6e2, 1.0, 0.0).with_emissive(1.3);
    let mut inks = [light, light, ink].into_iter();
    let scratches =
        scratches().map(|part| hang(part.mesh(), inks.next().unwrap_or(ink), "scratch", MOUTH));
    let rim = tubes::rim(Vec3::NEG_X).spawn(
        scene,
        paints.stuff.paint(0xe0a81c).with_double_sided(true),
        "mouth-rim",
        Pose3::new(MOUTH, LEVEL),
    );
    Picture {
        screen,
        stages,
        dark,
        beam,
        lens,
        leader: [paper, lines],
        hand,
        numbers: [three, two, one],
        scratches,
        rim,
    }
}

/// How bright the picture on the wall is; it does not burn evenly, and least of all when it runs.
pub fn burns(stage: &Stage) -> f32 {
    if !stage.film || stage.mouth >= 1.0 {
        return 0.0;
    }
    if !stage.threaded() {
        return 0.62 * (1.0 + 0.04 * (stage.time * 31.0).sin());
    }
    let frame = (stage.time * FRAMES) as u32;
    let uneven = 0.30 * (hash(frame, 45) - 0.5);
    let dips = if hash(frame, 46) > 0.95 { 0.30 } else { 0.0 };
    1.38 * (1.0 + uneven - dips)
}

impl Picture {
    /// What of it is before the way out, or round it, each with its place: the ride must leave it
    /// where it is, since the game takes it away.
    pub fn screens(&self) -> impl Iterator<Item = (NodeId, Vec3)> {
        let all = [self.screen, self.dark, self.rim, self.hand];
        (all.into_iter().chain(self.stages))
            .chain(self.leader)
            .chain(self.numbers)
            .chain(self.scratches)
            .map(|node| (node, MOUTH))
    }

    /// Draws `stage`.
    pub fn draw(&self, scene: &mut Scene, stage: &Stage) {
        let whole = stage.mouth <= 0.0;
        scene.set_visible(self.screen, whole);
        scene.set_visible(self.dark, whole && stage.film);
        // The lamp burns while there is a picture, not quite evenly.
        let round = ((stage.mouth - 0.6) / 0.4).clamp(0.0, 1.0);
        scene.set_visible(self.rim, round > 0.0);
        if let Some(rim) = scene.transform_mut(self.rim) {
            // It comes out of the wall round it.
            rim.scale.x = round.max(0.01);
        }
        let light = burns(stage);
        let burns = stage.film && stage.mouth < 1.0;
        scene.set_visible(self.lens, burns);
        scene.set_visible(self.beam, burns);
        if let Some(paint) = scene.material_mut(self.beam) {
            let clear = stage.player.map_or(1.0, |(feet, _)| beside(feet));
            paint.opacity = (BEAM * (0.45 + 0.9 * light)).min(1.0) * (1.0 - stage.mouth) * clear;
            // The dust in it drifts round.
            paint.uv_offset = [stage.time * 0.013, 0.0];
        }
        // While the film runs it is brighter, and does not quite stand still in the gate.
        let runs = stage.threaded();
        let frame = (stage.time * FRAMES) as u32;
        let weave = if runs {
            let off = |salt: u32| hash(frame, salt) - 0.5;
            let jumps = if hash(frame / 3, 77) > 0.90 {
                0.045
            } else {
                0.0
            };
            Vec3::new(0.0, 0.020 * off(41) + jumps, 0.012 * off(43))
        } else {
            Vec3::ZERO
        };
        self.count(scene, stage, light, weave);
        let shown = ((stage.mouth * STAGES as f32) as usize).min(STAGES);
        for (k, node) in self.stages.into_iter().enumerate() {
            let here = burns && k == shown;
            scene.set_visible(node, here);
            if !here {
                continue;
            }
            if let Some(place) = scene.transform_mut(node) {
                place.position = MOUTH + weave * (1.0 - stage.mouth);
            }
            if let Some(paint) = scene.material_mut(node) {
                paint.uv_offset = [0.0, -stage.runs];
                let mix = |to: f32| 1.0 + (to - 1.0) * stage.tint;
                // Yellow, as the slide behind it is.
                paint.color = [mix(0.86), mix(0.56), mix(0.05)];
                paint.emissive = light;
            }
        }
    }
}

impl Picture {
    /// The numbers before the film, and what is wrong with the film itself.
    fn count(&self, scene: &mut Scene, stage: &Stage, light: f32, weave: Vec3) {
        let at = match stage.reel {
            Reel::Threaded(t) if stage.film && t < LEADER && stage.mouth <= 0.0 => Some(t),
            _ => None,
        };
        for node in self.leader.into_iter().chain([self.hand]) {
            scene.set_visible(node, at.is_some());
        }
        for (k, node) in self.numbers.into_iter().enumerate() {
            scene.set_visible(node, at.is_some_and(|t| t as usize == k));
        }
        if let Some(t) = at {
            for node in (self.leader.into_iter().chain([self.hand])).chain(self.numbers) {
                if let Some(place) = scene.transform_mut(node) {
                    place.position = MOUTH + weave;
                }
            }
            if let Some(hand) = scene.transform_mut(self.hand) {
                hand.rotation = Quat::from_rotation_x(t.fract() * TAU);
            }
            if let Some(paint) = scene.material_mut(self.leader[0]) {
                paint.emissive = 0.72 * light;
            }
        }
        // They are somewhere else in every picture, and in most there are none.
        let frame = (stage.time * FRAMES) as u32;
        let runs = stage.film && stage.threaded() && stage.mouth <= 0.0;
        for (node, salt) in self.scratches.into_iter().zip([51, 61, 71]) {
            let there = runs && hash(frame, salt) > 0.45;
            scene.set_visible(node, there);
            if let (true, Some(place)) = (there, scene.transform_mut(node)) {
                // One wanders, the others jump.
                let to = if salt == 51 {
                    hash(frame / 9, salt + 1) - 0.5 + 0.03 * hash(frame, salt + 2)
                } else {
                    hash(frame, salt + 1) - 0.5
                };
                let up = 0.3 * (hash(frame, salt + 3) - 0.5);
                place.position = MOUTH + Vec3::new(0.0, up, 1.1 * to) + weave;
            }
        }
    }
}

/// The start of a film: the cross and the rings on its round, the hand, and the numbers in the order
/// they are counted.
fn leader() -> [Small; 5] {
    let flat = |p: Vec2, out: f32| Vec3::new(-out, p.y, p.x);
    let mut lines = Small::new();
    for (long, tall) in [(1.9, 0.010), (0.010, 1.9)] {
        let size = Vec3::new(0.002, tall * WIDE, long * WIDE);
        lines.cuboid(size, Vec3::X * -0.032, LEVEL);
    }
    for r in [0.62, 0.74] {
        lines.ring(Vec3::X * -0.033, Vec3::X, r * WIDE, 0.007);
    }
    let mut hand = Small::new();
    let long = 0.94 * WIDE;
    hand.cuboid(
        Vec3::new(0.002, long, 0.020),
        Vec3::new(-0.036, long * 0.5, 0.0),
        LEVEL,
    );
    let arc = |from: f32, to: f32, middle: Vec2, r: f32| {
        (0..=12).map(move |k| {
            let a = from + (to - from) * k as f32 / 12.0;
            middle + Vec2::new(a.cos(), a.sin()) * r
        })
    };
    let three: Vec<Vec2> = (arc(2.6, -1.35, Vec2::new(0.0, 0.17), 0.15))
        .chain(arc(1.35, -2.6, Vec2::new(0.0, -0.14), 0.18))
        .collect();
    let two: Vec<Vec2> = (arc(2.8, -0.75, Vec2::new(0.0, 0.16), 0.17))
        .chain([Vec2::new(-0.18, -0.31), Vec2::new(0.20, -0.31)])
        .collect();
    let one = vec![
        Vec2::new(-0.12, 0.20),
        Vec2::new(0.03, 0.33),
        Vec2::new(0.03, -0.32),
    ];
    let [three, two, one] = [three, two, one].map(|way| {
        let mut ink = Small::new();
        let way: Vec<Vec3> = way.into_iter().map(|p| flat(p, 0.034)).collect();
        ink.through(&way, 0.030, 6);
        ink
    });
    [lines, hand, three, two, one]
}

/// What is on the film besides the picture: two scratches and a hair.
fn scratches() -> [Small; 3] {
    let [mut long, mut short, mut hair] = [Small::new(), Small::new(), Small::new()];
    long.cuboid(Vec3::new(0.001, 0.92, 0.0045), Vec3::X * -0.027, LEVEL);
    short.cuboid(Vec3::new(0.001, 0.46, 0.0070), Vec3::X * -0.027, LEVEL);
    let way: Vec<Vec3> = (0..=10)
        .map(|k| {
            let a = k as f32 * 0.42;
            Vec3::new(-0.027, 0.10 * a.cos() + 0.02 * a, 0.075 * (a * 0.9).sin())
        })
        .collect();
    hair.through(&way, 0.0035, 4);
    [long, short, hair]
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIP_SIDE: Vec3 = Vec3::new(-1.5, 0.0, 2.6);

    #[test]
    fn from_within_the_beam_one_does_not_see_it() {
        let middle = stood(LENS).lerp(MOUTH, 0.5).with_y(0.0);
        assert_eq!(beside(middle), 0.0);
        // Where the script stands to look at it, and where one arrives.
        for feet in [Vec3::new(-0.6, 0.0, 2.3), LIP_SIDE] {
            assert_eq!(beside(feet), 1.0, "from {feet}");
        }
    }

    #[test]
    fn the_peg_is_where_the_reel_goes() {
        assert!(stood(PEG).distance(SPINDLE) < 2e-3, "{}", stood(PEG));
        let ahead = Quat::from_rotation_y(YAW) * Vec3::NEG_Z;
        let to = (MOUTH - FOOT).with_y(0.0).normalize();
        assert!(ahead.dot(to) > 0.9999, "it does not face the mouth");
    }
}
