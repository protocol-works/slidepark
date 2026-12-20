//! What lies about on the floor and goes up in the air with every stir of it: the chips the whale
//! was packed in, and the office's letters.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::current::{shout, whirl};
use super::kit::{self, Rng};
use super::shell::{BED, HALF, river};
use super::way::{MIDDLE, ROUND};
use super::{WALL_X, WALL_Z, deck, mixer, roof, site};
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;

/// How many packing chips the whale has in it, how many more were spilt round the mixer, and how
/// many sheets of paper have come off the table.
const CHIPS: usize = 130;
const SPILT: usize = 150;
const PAPERS: usize = 16;

/// A packing chip or a sheet of paper.
#[derive(Clone, Copy)]
struct Chip {
    at: Vec3,
    speed: Vec3,
    turn: Quat,
    spin: Vec3,
    resting: bool,
    /// How it lies on the floor: how high, and which way round.
    lies: (f32, f32),
}

/// All of it, and what draws it.
#[derive(Default)]
pub struct Litter {
    chips: Vec<Chip>,
    flakes: Option<NodeId>,
    papers: Vec<Chip>,
    sheets: Option<NodeId>,
    /// How many chips the whale has blown out of itself this time.
    sent: usize,
}

/// What stirs it in a frame.
pub struct Stir {
    /// The time now, in how many steps it is reached and how long one is.
    pub time: f32,
    pub steps: usize,
    pub h: f32,
    /// How hard the mixer turns, `0.0..=1.0`.
    pub whirl: f32,
    /// Seconds since the hooter went off, before the frame and after it.
    pub shout: Option<(f32, f32)>,
}

/// Scatters it. `paper` is the atlas of drawings.
pub fn build(scene: &mut Scene, stuff: &Stuff, paper: StandardMaterial) -> Litter {
    let mut litter = Litter::default();
    // The chips lie about under the whale's rounds until it blows them out again, the others where
    // the mixer's last turn has left them.
    let mut rng = Rng::new(77);
    let lying = |rng: &mut Rng, p: Vec3, high: f32, flat: bool| {
        let yaw = rng.range(0.0, TAU);
        let roll = if flat { 0.0 } else { rng.range(0.0, TAU) };
        Chip {
            at: p.with_y(ground(p) + high),
            speed: Vec3::ZERO,
            turn: Quat::from_rotation_y(yaw) * Quat::from_rotation_x(roll),
            spin: Vec3::ZERO,
            resting: true,
            lies: (high, yaw),
        }
    };
    for _ in 0..CHIPS {
        let a = rng.range(0.0, TAU);
        let out = rng.range(0.82, 1.16);
        let p =
            MIDDLE.with_y(0.0) + Vec3::new(ROUND.0 * out * a.cos(), 0.0, ROUND.1 * out * a.sin());
        let p = Vec3::new(p.x.clamp(-9.6, 14.0), 0.0, p.z.clamp(-11.0, 11.0));
        litter.chips.push(lying(&mut rng, p, 0.011, false));
    }
    let foot = mixer::centre().with_y(0.0);
    let round = |rng: &mut Rng, from: f32, to: f32| {
        let a = rng.range(0.0, TAU);
        foot + Vec3::new(a.cos(), 0.0, a.sin()) * rng.range(from, to)
    };
    for _ in 0..SPILT {
        let p = round(&mut rng, 0.7, 2.9);
        litter.chips.push(lying(&mut rng, p, 0.011, false));
    }
    while litter.papers.len() < PAPERS {
        let p = round(&mut rng, 0.9, 3.0);
        // None under the table, where nobody would see it go.
        if (p.x - site::TABLE.x).abs() > 1.0 || (p.z - site::TABLE.z).abs() > 0.5 {
            let high = 0.013 + 0.0007 * litter.papers.len() as f32;
            litter.papers.push(lying(&mut rng, p, high, true));
        }
    }
    let mut chip = Parts::new();
    // A figure of eight in polystyrene, as it came out of the box.
    let curve: Vec<Vec3> = (0..=4)
        .map(|k| {
            let t = k as f32 / 4.0;
            Vec3::new((t - 0.5) * 0.046, 0.0, 0.010 * (t * TAU).sin())
        })
        .collect();
    // There are many: a few flats each, and no shadows, which nobody could make out.
    chip.add(&kit::wire(&curve, 0.0095, 4), Mat4::IDENTITY);
    for end in [curve[0], curve[4]] {
        chip.add(&sphere_mesh(0.0095, 2, 3), Mat4::from_translation(end));
    }
    let place = litter
        .chips
        .iter()
        .map(|c| Mat4::from_rotation_translation(c.turn, c.at));
    let mesh =
        InstancedMesh::from_matrices(Geometry::custom(chip.mesh()), stuff.matt(0xe4ebdc), place);
    litter.flakes = Some(scene.add_instanced_mesh(mesh.with_name("chips").with_cast_shadow(false)));
    // The letter off the table's atlas of drawings: the office wrote a good many of them.
    let letter = [
        1034.0 / 2048.0,
        522.0 / 1024.0,
        1370.0 / 2048.0,
        998.0 / 1024.0,
    ];
    let place = litter
        .papers
        .iter()
        .map(|c| Mat4::from_rotation_translation(c.turn, c.at));
    let mesh = InstancedMesh::from_matrices(Geometry::custom(page(letter)), paper, place);
    litter.sheets =
        Some(scene.add_instanced_mesh(mesh.with_name("papers").with_cast_shadow(false)));
    litter
}

/// A sheet of writing paper, bowed as one is that has flown about, with `part` of a picture on it.
fn page(part: [f32; 4]) -> MeshData {
    let point = |u: f32, v: f32| {
        let (x, z) = (u - 0.5, v - 0.5);
        let bow = 0.030 * (2.0 * x + 1.2 * z).powi(2) + 0.004 * (z * 9.0).sin();
        (
            Vec3::new(x * 0.21, bow, z * 0.297),
            [
                part[0] + (part[2] - part[0]) * u,
                part[1] + (part[3] - part[1]) * v,
            ],
        )
    };
    super::shell::towards(kit::sheet(5, 6, point), Vec3::Y)
}

/// Height of what something dropped at `p` comes to lie on.
fn ground(p: Vec3) -> f32 {
    let (z, slope) = river(p.x);
    let off = (p.z - z).abs() / slope.hypot(1.0);
    if p.x < deck::EDGE && p.z < 6.0 && p.y > deck::TOP - 0.2 {
        deck::TOP
    } else if off < HALF - 0.2 {
        BED
    } else if off < HALF + 0.27 {
        0.15
    } else {
        0.0
    }
}

impl Litter {
    /// Blows chips out of the whale: a share `gone` of them so far, from `spout`, at `speed` with
    /// `turn` for its way up.
    pub fn blow(&mut self, rng: &mut Rng, gone: f32, spout: Vec3, speed: Vec3, turn: Quat) {
        let want = (gone * CHIPS as f32) as usize;
        if want < self.sent {
            self.sent = want;
        }
        for chip in self.chips.iter_mut().take(want).skip(self.sent) {
            let side = Vec3::new(rng.jitter(0.8), rng.range(2.1, 3.7), rng.jitter(0.8));
            *chip = Chip {
                at: spout,
                speed: speed + turn * side,
                turn: Quat::from_rotation_y(rng.range(0.0, TAU)),
                spin: Vec3::new(rng.jitter(5.0), rng.jitter(5.0), rng.jitter(5.0)),
                resting: false,
                lies: chip.lies,
            };
        }
        self.sent = want.max(self.sent);
    }

    /// Moves whatever is in the air, and picks up what a stir of it reaches.
    pub fn step(&mut self, scene: &mut Scene, stir: &Stir) {
        for (node, things, sheets) in [
            (self.flakes, &mut self.chips, false),
            (self.sheets, &mut self.papers, true),
        ] {
            let Some(mesh) = node.and_then(|n| scene.instanced_mesh_mut(n)) else {
                continue;
            };
            for (k, chip) in things.iter_mut().enumerate() {
                if chip.drift(k, stir, sheets) {
                    mesh.set_matrix_at(k, Mat4::from_rotation_translation(chip.turn, chip.at));
                }
            }
        }
    }
}

impl Chip {
    /// Moves it by a frame, the `k`th of its kind. Returns whether it moved.
    fn drift(&mut self, k: usize, stir: &Stir, sheet: bool) -> bool {
        let own = k as f32;
        let (_, hold) = whirl(self.at, stir.whirl);
        // Some sooner than others, as the air gets under them.
        let caught = hold > 0.10 + 0.45 * (own * 0.618).fract();
        let push = stir.shout.and_then(|(a, b)| shout(self.at, a, b));
        if let Some(push) = push {
            let high = 1.5 + 0.9 * (own * 0.382).fract();
            self.speed += push * 1.1 + Vec3::Y * (high * push.length());
        }
        if self.resting {
            if !caught && push.is_none() {
                return false;
            }
            self.resting = false;
            let toss = |n: f32| ((own * n).sin() * 43.7).fract();
            self.spin = Vec3::new(toss(1.3), toss(2.1), toss(3.7)) * if sheet { 3.0 } else { 6.0 };
        }
        let h = stir.h;
        // A sheet of paper falls in wide swings, a chip nearly straight.
        let (sways, falls, drag) = if sheet {
            (1.5, 1.0, 1.7)
        } else {
            (0.5, 1.25, 1.5)
        };
        for _ in 0..stir.steps {
            let sway = Vec3::new(
                (stir.time * 2.1 + own).sin(),
                0.0,
                (stir.time * 1.7 + 2.0 * own).cos(),
            ) * sways;
            let (way, hold) = whirl(self.at, stir.whirl);
            self.speed += (sway - Vec3::Y * falls - self.speed * drag
                + (way - self.speed) * (5.0 * hold))
                * h;
            self.at += self.speed * h;
        }
        let high = roof::lining(self.at.x) - 0.1;
        self.at = self.at.clamp(
            Vec3::new(-WALL_X + 0.1, BED, -WALL_Z + 0.1),
            Vec3::new(WALL_X - 0.1, high, WALL_Z - 0.1),
        );
        let spin = self.spin.length().max(1e-3);
        let turned = spin * h * stir.steps as f32;
        self.turn = (Quat::from_axis_angle(self.spin / spin, turned) * self.turn).normalize();
        let floor = ground(self.at) + self.lies.0;
        if self.at.y <= floor {
            self.at.y = floor;
            // Held there by the whirl it slides in along the floor, else it comes to lie flat.
            if hold < 0.05 && self.speed.y <= 0.0 {
                self.resting = true;
                self.speed = Vec3::ZERO;
                self.turn = Quat::from_rotation_y(self.lies.1);
            } else {
                self.speed.y = self.speed.y.max(0.0);
            }
        }
        true
    }
}

#[cfg(test)]
mod check {
    use super::*;

    /// What lies round the mixer goes up when it is spun, and all of it comes down again.
    #[test]
    fn the_mixer_lifts_the_litter_and_lets_it_go() {
        let mut rng = Rng::new(3);
        let foot = mixer::centre().with_y(0.0);
        for k in 0..40 {
            let a = rng.range(0.0, TAU);
            let at = foot + Vec3::new(a.cos(), 0.0, a.sin()) * rng.range(0.8, 1.6);
            let mut chip = Chip {
                at: at.with_y(ground(at) + 0.011),
                speed: Vec3::ZERO,
                turn: Quat::IDENTITY,
                spin: Vec3::ZERO,
                resting: true,
                lies: (0.011, 0.0),
            };
            let mut highest = 0.0_f32;
            for frame in 0..1800 {
                let time = frame as f32 / 60.0;
                let stir = Stir {
                    time,
                    steps: 1,
                    h: 1.0 / 60.0,
                    whirl: if time < 6.0 { 1.0 } else { 0.0 },
                    shout: None,
                };
                chip.drift(k, &stir, k % 2 == 0);
                highest = highest.max(chip.at.y);
                assert!(chip.at.is_finite());
            }
            assert!(highest > 1.5, "chip {k} only got to {highest}");
            assert!(chip.resting, "chip {k} is still up at {}", chip.at);
        }
    }
}
