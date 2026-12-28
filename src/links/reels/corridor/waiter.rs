//! A waiter: tails, a white shirt front, gloves and a tray, and nobody in them. He stands in the
//! middle of the runner until somebody comes, and steps aside. The first then lifts his tray over
//! the rider's head; the second, who hangs from what was the floor, pours wine, upwards.
//!
//! He is modelled on his feet at the origin, facing back along the ride, so his front is at `-X`
//! and his left at `+Z`.
//!
//! Today there is even less of him: the tray steps aside by itself, and the decanter pours.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::line::Line;
use super::{GROUND, turned, twist};
use crate::film::Filmed;
use crate::interact::kit::{Parts, plain};
use crate::interact::things::Stuff;
use crate::links::meshkit::smooth;

/// How far to the side he stands to let somebody by.
const ASIDE: f32 = 1.06;
/// From how far off he starts to move, and by when he has.
const NOTICED: (f32, f32) = (8.6, 3.0);
/// How far he lifts the tray arm, in radians, and from how far off until when.
const LIFTS: f32 = -1.3;
const LIFTED: (f32, f32) = (5.0, 1.4);

/// What a waiter has to do besides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Task {
    /// He lifts his tray out of the way.
    Lifts,
    /// He fills a glass.
    Pours,
}

/// The waiter at one place in the corridor.
pub(super) struct Waiter {
    node: Group,
    x: f32,
    /// Which side he steps to, on the runner as he knows it.
    side: f32,
    /// What there is of him in 1936 only.
    him: Vec<NodeId>,
    /// The arm with the tray, and what is on it, if he lifts it.
    arm: Vec<NodeId>,
    tray: Vec<NodeId>,
    napkin: Option<NodeId>,
}

impl Waiter {
    pub(super) fn new(
        scene: &mut Scene,
        stuff: &Stuff,
        line: &Line,
        (x, side): (f32, f32),
        task: Task,
    ) -> Self {
        let node = scene.add_group("waiter", line.transform(Vec3::X * x));
        // The tray is on the side he does not step to.
        let hand = -side;
        let (silver, wine) = on_the_tray(hand, task);
        let (mut him, mut arm, mut tray) = (Vec::new(), Vec::new(), Vec::new());
        let mut cloth_over = None;
        for (parts, material, name) in [
            (cloth(hand, task), stuff.matt(0x1d1b20), "waiter-tails"),
            (linen(hand, task), stuff.matt(0xe8e4da), "waiter-linen"),
            (arm_cloth(hand), stuff.matt(0x1d1b20), "waiter-arm"),
            (arm_linen(hand), stuff.matt(0xe8e4da), "waiter-arm"),
            (napkin(hand), stuff.matt(0xe8e4da), "waiter-napkin"),
            (shoes(), plain(0x100e0d, 0.25, 0.0), "waiter-shoes"),
            (silver, plain(0xc9c7c0, 0.24, 0.25), "waiter-tray"),
            (wine, stuff.paint(0x7c1f1c), "waiter-wine"),
        ] {
            let part = scene.add_mesh_to(
                node,
                Mesh::new(
                    Geometry::custom(parts.mesh()),
                    material.with_double_sided(true),
                )
                .with_name(name)
                .with_cast_shadow(false),
            );
            if !matches!(name, "waiter-tray" | "waiter-wine" | "waiter-napkin") {
                him.push(part);
            }
            match name {
                "waiter-napkin" if task == Task::Pours => {
                    scene.set_visible(part, false);
                }
                _ if task == Task::Pours => {}
                "waiter-napkin" => cloth_over = Some(part),
                "waiter-arm" => arm.push(part),
                "waiter-tray" | "waiter-wine" => tray.push(part),
                _ => {}
            }
        }
        for (dx, up) in [(-1.3, 1.9), (0.9, 1.6)] {
            let lamp = twist(Vec3::new(x + dx, GROUND + up, 0.2 * side));
            scene.add_point_light(PointLight::new(
                line.transform(lamp).position,
                0xffcf96,
                1.6,
                4.0,
            ));
        }
        Self {
            node,
            x,
            side,
            him,
            arm,
            tray,
            napkin: cloth_over,
        }
    }

    /// Puts him where he should be with the rider at `rider` metres along the straight.
    pub(super) fn step(&self, scene: &mut Scene, line: &Line, rider: f32) {
        let film = scene.in_film();
        for node in &self.him {
            scene.set_visible(*node, film);
        }
        let gone = 1.0 - smooth(NOTICED.1, NOTICED.0, self.x - rider);
        let way = |gone: f32| twist(Vec3::new(self.x, GROUND, self.side * ASIDE * gone));
        // Two steps, a turn towards whoever goes by, and the least of bows.
        let step = 0.012 * (gone * TAU).sin().abs();
        let lean = 0.10 * (gone * std::f32::consts::PI).sin() * self.side;
        let own = Quat::from_rotation_y(-self.side * 0.9 * gone)
            * Quat::from_rotation_x(lean)
            * Quat::from_rotation_z(0.12 * smooth(0.6, 1.0, gone));
        let turn = Quat::from_rotation_x(turned(self.x));
        // About the shoulder; the tray itself stays level.
        let lifted = LIFTS * (1.0 - smooth(LIFTED.1, LIFTED.0, self.x - rider));
        let swing = Quat::from_rotation_z(lifted);
        let (shoulder, elbow, palm) = arm(-self.side);
        for node in &self.arm {
            if let Some(transform) = scene.transform_mut(*node) {
                transform.position = shoulder - swing * shoulder;
                transform.rotation = swing;
            }
        }
        let over = elbow.lerp(palm, 0.42);
        let level = (self.tray.iter().map(|node| (node, palm)))
            .chain(self.napkin.iter().map(|node| (node, over)));
        for (node, held) in level {
            if let Some(transform) = scene.transform_mut(*node) {
                transform.position = shoulder + swing * (held - shoulder) - held;
            }
        }
        if let Some(transform) = scene.transform_mut(self.node) {
            let at = line.transform(way(gone) + turn * Vec3::Y * step);
            transform.position = at.position;
            transform.rotation = at.rotation * turn * own;
        }
    }
}

/// A tube of cloth from `a` to `b`, a little creased.
fn sleeve(to: &mut Parts, a: Vec3, b: Vec3, (ra, rb): (f32, f32)) {
    let way = (b - a).normalize_or(Vec3::NEG_Y);
    let side = way.any_orthonormal_vector();
    let up = side.cross(way);
    let long = a.distance(b);
    to.egg(Vec3::splat(ra * 0.99), a, Quat::IDENTITY);
    to.sheet(16, 12, |u, v| {
        let turn = u * TAU;
        let crease = 0.004 * (v * 19.0 + (turn * 2.0).sin() * 1.5).sin();
        let r = ra + (rb - ra) * v + crease;
        (
            a + way * (long * v) + (side * turn.cos() + up * turn.sin()) * r,
            [turn * ra, v * long],
        )
    });
}

/// Height, half the width and half the depth of the coat, from the waist up to the collar.
const RINGS: [(f32, f32, f32); 7] = [
    (0.98, 0.178, 0.122),
    (1.10, 0.180, 0.124),
    (1.22, 0.200, 0.132),
    (1.33, 0.222, 0.128),
    (1.41, 0.205, 0.108),
    (1.455, 0.125, 0.088),
    (1.485, 0.074, 0.074),
];

/// A point of the trunk: `a` radians round from the front, `v` from the waist to the neck.
fn trunk(a: f32, v: f32, over: f32) -> Vec3 {
    let at = v * (RINGS.len() - 1) as f32;
    let i = (at as usize).min(RINGS.len() - 2);
    let (k, p, q) = (at - i as f32, RINGS[i], RINGS[i + 1]);
    let mix = |a: f32, b: f32| a + (b - a) * k;
    let (sin, cos) = a.sin_cos();
    let square = |x: f32| x.signum() * x.abs().powf(0.84);
    Vec3::new(
        -(mix(p.2, q.2) + over) * square(cos),
        mix(p.0, q.0),
        (mix(p.1, q.1) + over) * square(sin),
    )
}

/// Where the hand with the tray is, and the elbow of that arm. The other lies on his back.
fn arm(hand: f32) -> (Vec3, Vec3, Vec3) {
    (
        Vec3::new(0.0, 1.37, hand * 0.19),
        Vec3::new(-0.04, 1.10, hand * 0.28),
        Vec3::new(-0.30, 1.16, hand * 0.22),
    )
}

/// The sleeve of the arm with the tray.
fn arm_cloth(hand: f32) -> Parts {
    let mut coat = Parts::new();
    let (shoulder, elbow, palm) = arm(hand);
    sleeve(&mut coat, shoulder, elbow, (0.070, 0.056));
    sleeve(&mut coat, elbow, elbow.lerp(palm, 0.72), (0.056, 0.046));
    coat
}

/// Where the hand is that pours, and its elbow.
fn pouring(hand: f32) -> (Vec3, Vec3) {
    (
        Vec3::new(-0.15, 1.20, -hand * 0.30),
        Vec3::new(-0.38, 1.50, -hand * 0.02),
    )
}

fn cloth(hand: f32, task: Task) -> Parts {
    let mut coat = Parts::new();
    // Open in front, wide over the shirt and nearly closed at the waist.
    coat.sheet(40, 22, |u, v| {
        let open = 0.12 + 0.62 * smooth(0.05, 0.75, v);
        let a = open + (TAU - 2.0 * open) * u;
        (trunk(a, v, 0.0), [a * 0.2, v * 0.5])
    });
    // Lapels, lying on it.
    for side in [-1.0_f32, 1.0] {
        coat.sheet(4, 16, |u, v| {
            let v = 0.10 + 0.86 * v;
            let open = 0.12 + 0.62 * smooth(0.05, 0.75, v);
            let wide = 0.34 * (1.0 - (2.0 * v - 1.05).powi(2)).max(0.12);
            (
                trunk(side * (open - 0.02 + wide * u), v, 0.011),
                [u * 0.1, v * 0.4],
            )
        });
        // The two tails behind, down to the knees.
        coat.sheet(8, 14, |u, v| {
            let a = std::f32::consts::PI + side * (0.03 + 1.05 * u * (1.0 - 0.55 * v));
            let top = trunk(a, 0.02, 0.004);
            let fold = 0.008 * (u * 9.0).sin() * v;
            (
                Vec3::new(
                    top.x + 0.045 * v + fold,
                    top.y - 0.50 * v,
                    top.z * (1.0 - 0.12 * v),
                ),
                [u * 0.2, v * 0.5],
            )
        });
    }
    // Trousers.
    for side in [-1.0_f32, 1.0] {
        let z = side * 0.092;
        sleeve(
            &mut coat,
            Vec3::new(0.0, 0.94, z),
            Vec3::new(-0.01, 0.50, z),
            (0.094, 0.072),
        );
        sleeve(
            &mut coat,
            Vec3::new(-0.01, 0.50, z),
            Vec3::new(0.012, 0.075, z),
            (0.072, 0.066),
        );
    }
    // The other lies on his back, or pours.
    let shoulder = arm(hand).0 * Vec3::new(1.0, 1.0, -1.0);
    let (elbow, wrist) = match task {
        Task::Lifts => (
            Vec3::new(0.06, 1.10, -hand * 0.29),
            Vec3::new(0.17, 1.04, -hand * 0.10),
        ),
        Task::Pours => {
            let (elbow, palm) = pouring(hand);
            (elbow, elbow.lerp(palm, 0.78))
        }
    };
    sleeve(&mut coat, shoulder, elbow, (0.070, 0.056));
    sleeve(&mut coat, elbow, wrist, (0.056, 0.046));
    // A bow tie, on a collar with nothing in it.
    for side in [-1.0_f32, 1.0] {
        coat.cone(
            Vec3::new(-0.088, 1.462, side * 0.006),
            Vec3::new(-0.086, 1.464, side * 0.058),
            0.008,
            0.024,
            10,
        );
    }
    coat
}

fn linen(hand: f32, task: Task) -> Parts {
    let mut linen = Parts::new();
    // Shirt front and white waistcoat.
    linen.sheet(14, 18, |u, v| {
        let a = (u * 2.0 - 1.0) * (0.22 + 0.68 * smooth(0.05, 0.75, v));
        (trunk(a, v * 0.985, -0.006), [u * 0.3, v * 0.5])
    });
    // The stiff collar stands up by itself.
    linen.sheet(28, 2, |u, v| {
        let a = 0.16 + (TAU - 0.32) * u;
        let r = 0.071 + 0.004 * v;
        (
            Vec3::new(-r * a.cos(), 1.468 + 0.052 * v, r * a.sin()),
            [a * 0.07, v * 0.05],
        )
    });
    match task {
        Task::Lifts => {
            linen.egg(
                Vec3::new(0.03, 0.05, 0.045),
                Vec3::new(0.165, 1.04, -hand * 0.05),
                Quat::IDENTITY,
            );
        }
        Task::Pours => {
            let (elbow, palm) = pouring(hand);
            linen.cone(
                elbow.lerp(palm, 0.76),
                elbow.lerp(palm, 0.88),
                0.039,
                0.036,
                16,
            );
            linen.egg(Vec3::new(0.046, 0.040, 0.044), palm, Quat::IDENTITY);
            for finger in 0..4_u8 {
                let off = Vec3::new(-0.030, 0.026 - 0.019 * f32::from(finger), 0.030 * hand);
                linen.egg(Vec3::new(0.034, 0.011, 0.014), palm + off, Quat::IDENTITY);
            }
        }
    }
    linen
}

/// The cuff and the glove of the arm with the tray.
fn arm_linen(hand: f32) -> Parts {
    let mut linen = Parts::new();
    let (_, elbow, palm) = arm(hand);
    let cuff = |to: &mut Parts, a: Vec3, b: Vec3| {
        to.cone(a.lerp(b, 0.72), a.lerp(b, 0.82), 0.039, 0.037, 16);
    };
    cuff(&mut linen, elbow, palm);
    // The glove lies flat under the tray.
    let flat = Quat::from_rotation_z(0.05);
    linen.cone(elbow.lerp(palm, 0.8), palm, 0.031, 0.036, 14);
    linen.egg(
        Vec3::new(0.058, 0.021, 0.044),
        palm + Vec3::new(-0.02, 0.012, 0.0),
        flat,
    );
    for finger in 0..4_u8 {
        let z = -0.033 + 0.022 * f32::from(finger);
        let spread = z * 0.6;
        linen.rod(
            palm + Vec3::new(-0.06, 0.017, z),
            palm + Vec3::new(-0.13, 0.024, z + spread),
            0.0105,
            10,
        );
    }
    linen.rod(
        palm + Vec3::new(-0.01, 0.014, -hand * 0.04),
        palm + Vec3::new(-0.05, 0.022, -hand * 0.095),
        0.012,
        10,
    );
    linen
}

/// A napkin over the arm with the tray. It hangs down however the arm is held.
fn napkin(hand: f32) -> Parts {
    let mut linen = Parts::new();
    let (_, elbow, palm) = arm(hand);
    let over = elbow.lerp(palm, 0.42);
    let way = (palm - elbow).with_y(0.0).normalize_or(Vec3::NEG_X);
    let across = way.cross(Vec3::Y);
    linen.sheet(18, 16, |u, v| {
        let a = v * 2.0 - 1.0;
        let round = a.abs().min(0.3) / 0.3;
        let side = a.signum() * (0.054 * (round * std::f32::consts::FRAC_PI_2).sin());
        let down = 0.058 * (round * std::f32::consts::FRAC_PI_2).cos()
            - 0.26 * (a.abs() - 0.3).max(0.0) / 0.7;
        let fold = 0.007 * (u * 15.0).sin() * (a.abs() - 0.2).max(0.0);
        (
            over + way * ((u - 0.5) * 0.17) + across * (side + a.signum() * fold) + Vec3::Y * down,
            [u * 0.17, v * 0.6],
        )
    });
    linen
}

fn shoes() -> Parts {
    let mut shoes = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let turn = Quat::from_rotation_y(-side * 0.14);
        let at = Vec3::new(-0.055, 0.0, side * 0.096);
        shoes.egg(Vec3::new(0.14, 0.048, 0.047), at + Vec3::Y * 0.045, turn);
        shoes.cuboid(Vec3::new(0.26, 0.014, 0.08), at + Vec3::Y * 0.007, turn);
    }
    shoes
}

/// The profile of something turned on a lathe: radius and height.
type Turned = &'static [(f32, f32)];

const TRAY: Turned = &[
    (0.0, 0.0),
    (0.17, 0.0),
    (0.198, 0.017),
    (0.192, 0.019),
    (0.165, 0.006),
    (0.0, 0.006),
];
const STEM: Turned = &[(0.028, 0.0), (0.005, 0.006), (0.004, 0.055), (0.02, 0.07)];
const GLASS: Turned = &[(0.004, 0.06), (0.028, 0.08), (0.031, 0.112), (0.0, 0.113)];
const DECANTER: Turned = &[
    (0.0, 0.0),
    (0.046, 0.0),
    (0.056, 0.012),
    (0.060, 0.032),
    (0.058, 0.052),
    (0.049, 0.074),
    (0.034, 0.094),
    (0.021, 0.110),
    (0.0155, 0.128),
    (0.014, 0.160),
    (0.021, 0.178),
    (0.0, 0.178),
];
const STOPPER: Turned = &[
    (0.019, 0.178),
    (0.021, 0.187),
    (0.008, 0.193),
    (0.018, 0.212),
    (0.0, 0.23),
];

/// A silver tray with a decanter and two glasses, and what is in them.
fn on_the_tray(hand: f32, task: Task) -> (Parts, Parts) {
    let (mut silver, mut wine) = (Parts::new(), Parts::new());
    let up = Quat::IDENTITY;
    let tray = arm(hand).2 + Vec3::new(-0.05, 0.036, 0.0);
    silver.turned(TRAY, 36, tray, up);
    for (x, z) in [(-0.07, 0.055), (-0.08, -0.05)] {
        let at = tray + Vec3::new(x, 0.006, z);
        silver.turned(STEM, 14, at, up);
        wine.turned(GLASS, 14, at, up);
    }
    let at = tray + Vec3::new(0.055, 0.006, 0.0);
    match task {
        Task::Lifts => {
            wine.turned(DECANTER, 30, at, up);
            silver.turned(STOPPER, 14, at, up);
        }
        Task::Pours => {
            silver.turned(STOPPER, 14, at - Vec3::Y * 0.175, up);
            // Its neck over the first glass, and the wine on its way.
            let glass = tray + Vec3::new(-0.07, 0.0, 0.055);
            let mouth = glass + Vec3::Y * 0.27;
            let way = (pouring(hand).1 - mouth).normalize_or(Vec3::Y);
            wine.turned(
                DECANTER,
                30,
                mouth + way * 0.18,
                Quat::from_rotation_arc(Vec3::Y, -way),
            );
            wine.rod(mouth, glass + Vec3::Y * 0.10, 0.0045, 8);
        }
    }
    (silver, wine)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// He is out of the way before anybody gets to him, on whichever wall he walks.
    #[test]
    fn he_steps_aside() {
        for ((x, side), task) in super::super::WAITERS
            .into_iter()
            .zip([Task::Lifts, Task::Pours])
        {
            let mut near = f32::MAX;
            for parts in [
                cloth(-side, task),
                linen(-side, task),
                arm_cloth(-side),
                arm_linen(-side),
                on_the_tray(-side, task).0,
            ] {
                for v in parts.mesh().vertices {
                    let own = Quat::from_rotation_y(-side * 0.9) * Quat::from_rotation_z(0.12);
                    let p = own * Vec3::from(v.pos) + Vec3::new(x, GROUND, side * ASIDE);
                    let p = twist(p);
                    // From the line between the rider's head and the seat of the trolley.
                    let seat = p.y.clamp(-0.55, 0.27);
                    near = near.min(Vec2::new(p.y - seat, p.z).length());
                }
            }
            assert!(near > 0.33, "{near} m at {x}");
        }
    }
}
