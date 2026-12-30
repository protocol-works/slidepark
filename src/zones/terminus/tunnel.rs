//! The heart of the hall on the last visit: a way up to the other Terminus, of five rings of leaded glass
//! in iron, one over the other and each smaller than the last. Every one turns against its neighbours, in a
//! minute or two, with a lamp in every gap and a neon line round its rim. When the hall has closed they
//! come down out of its waist, one out of the other, like a telescope.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::plan::MIDDLE;
use super::set::{Set, bar, stud};
use super::state::ease;
use super::vault::GROWS;
use crate::interact::kit::Parts;
use crate::neon::{Neon, Shape, Turns};

/// A ring: how high it hangs, how far out it reaches, how many panes it has, and in how many seconds it
/// turns round once, the other way if there are fewer than none.
struct Ring {
    high: f32,
    out: f32,
    panes: usize,
    turns: f32,
}

const fn ring(high: f32, out: f32, panes: usize, turns: f32) -> Ring {
    Ring {
        high,
        out,
        panes,
        turns,
    }
}

const RINGS: [Ring; 5] = [
    ring(14.6, 5.2, 14, 118.0),
    ring(17.8, 3.8, 12, -102.0),
    ring(21.2, 2.78, 10, 88.0),
    ring(24.7, 2.0, 9, -76.0),
    ring(28.0, 1.42, 8, 66.0),
];
/// How far in the glass of a ring reaches, and by how much that edge is higher, in parts of its size.
const INNER: f32 = 0.72;
const RISE: f32 = 0.16;
/// When the first of them comes, seconds from one to the next, and how long each takes.
const FROM: f32 = GROWS - 1.0;
const NEXT: f32 = 0.7;
const TAKES: f32 = 3.4;

/// A place on the glass of a ring of size `out`: `turn` round it, and `k` of the way out.
fn on(out: f32, turn: f32, k: f32) -> Vec3 {
    let r = out * (INNER + (1.0 - INNER) * k);
    Vec3::new(turn.cos() * r, out * RISE * (1.0 - k), turn.sin() * r)
}

/// How far ring `k` has come `since` seconds after the last visit began.
fn there(k: usize, since: f32) -> f32 {
    let late = (RINGS.len() - 1 - k) as f32 * NEXT;
    ease((since - FROM - late) / TAKES)
}

/// All five.
pub struct Tunnel {
    neon: Neon,
    hung: [NodeId; RINGS.len()],
}

impl Tunnel {
    pub fn new(set: &mut Set<'_>) -> Self {
        let mut neon = Neon::default();
        let hung = std::array::from_fn(|k| hang(set, &mut neon, k));
        Self { neon, hung }
    }

    pub fn show(&mut self, scene: &mut Scene, lit: u8, since: f32, time: f32) {
        let come = |k: usize| if lit > 2 { there(k, since) } else { 0.0 };
        // The glass has a light of its own, as that of the hall has; the tubes come up with it.
        self.neon.run(scene, time, come(0));
        let above = RINGS[RINGS.len() - 1].high;
        for (k, node) in self.hung.into_iter().enumerate() {
            let come = come(k);
            scene.set_visible(node, come > 0.0);
            if let Some(place) = scene.transform_mut(node) {
                let high = above + (RINGS[k].high - above) * come;
                place.position = MIDDLE + Vec3::Y * high;
                place.scale = Vec3::splat((0.12 + 0.88 * come).max(1e-3));
            }
        }
    }
}

/// Hangs ring `k`: tubes, glass, iron and lamps, all of which turn together.
fn hang(set: &mut Set<'_>, neon: &mut Neon, k: usize) -> NodeId {
    let Ring {
        out,
        panes,
        turns: seconds,
        ..
    } = RINGS[k];
    let step = TAU / panes as f32;
    let hue = 0.12 + 0.21 * k as f32;
    let mut light = Shape::default();
    // Bows from lamp to lamp under the rim, and a circle round the way through.
    for j in 0..panes {
        let bow: Vec<Vec3> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0;
                let turn = (j as f32 + 0.5 + t) * step;
                on(out, turn, 1.0 + 0.13 * (t * TAU * 0.5).sin()) - Vec3::Y * 0.05
            })
            .collect();
        let tint = hue + 0.16 * (j as f32 / panes as f32 * TAU).sin();
        light.tube(&bow, tint, tint);
    }
    let eye: Vec<Vec3> = (0..=36)
        .map(|j| on(out, j as f32 / 36.0 * TAU, -0.06) - Vec3::Y * 0.05)
        .collect();
    light.tube(&eye, hue + 0.4, hue + 0.4);
    let node = neon.hang(
        set.scene,
        &light,
        0.030 + 0.006 * out,
        Transform::from_translation(MIDDLE + Vec3::Y * RINGS[k].high),
        Turns {
            round: Vec3::Y,
            seconds,
        },
    );

    let (mut glass, mut iron, mut bulbs) = (Parts::new(), Parts::new(), Parts::new());
    // A lozenge with one corner towards the middle and one on the rim.
    let pane = |j: usize, u: f32, v: f32| on(out, (j as f32 + (u - v) * 0.5) * step, (u + v) * 0.5);
    let thick = 0.012 + 0.006 * out;
    for j in 0..panes {
        let picture = (j + k) % 4;
        let (left, low) = ((picture % 2) as f32, (picture / 2) as f32);
        glass.sheet(4, 4, |u, v| {
            (pane(j, u, v), [(u + left) * 0.5, (v + low) * 0.5])
        });
        for side in [0.0, 1.0] {
            for along in [true, false] {
                let line: Vec<Vec3> = (0..=3)
                    .map(|i| {
                        let t = i as f32 / 3.0;
                        let (u, v) = if along { (t, side) } else { (side, t) };
                        pane(j, u, v) - Vec3::Y * 0.02
                    })
                    .collect();
                bar(&mut iron, &line, thick, 5);
            }
        }
        let gap = on(out, (j as f32 + 0.5) * step, 0.90) - Vec3::Y * 0.03;
        stud(&mut iron, gap, 0.05 + 0.014 * out);
        bulbs.bead(
            0.045 + 0.013 * out,
            gap - Vec3::Y * (0.05 + 0.012 * out),
            Quat::IDENTITY,
        );
    }
    for (at, heavy) in [(1.0, 1.6), (0.0, 1.1)] {
        let hoop: Vec<Vec3> = (0..=48)
            .map(|j| on(out, j as f32 / 48.0 * TAU, at))
            .collect();
        bar(&mut iron, &hoop, thick * heavy, 6);
    }
    let leaded = set.skins.leaded;
    let burns = StandardMaterial::from_hex(0xffc27a)
        .with_emissive(3.0)
        .with_rim(0.0);
    for (parts, skin, name) in [
        (glass, leaded, "tunnel-glass"),
        (iron, set.skins.iron, "tunnel-iron"),
        (bulbs, burns, "tunnel-lamps"),
    ] {
        let part = parts.spawn(set.scene, skin, name, super::set::still(Vec3::ZERO));
        set.shadowless(part);
        neon.dress(set.scene, part, 0.0);
    }
    node
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::neon::FASTEST;

    /// From the setts one looks through every ring at the one over it, and through the last at the sky's
    /// other station.
    #[test]
    fn every_ring_is_seen_through_the_one_below() {
        let seen = |ring: &Ring, r: f32, up: f32| r / (ring.high + up - 1.62);
        for pair in RINGS.windows(2) {
            let hole = seen(&pair[0], pair[0].out * INNER, pair[0].out * RISE);
            let rim = seen(&pair[1], pair[1].out, 0.0);
            assert!(rim < hole && rim > hole * 0.8, "{rim} in {hole}");
            assert!(pair[0].turns * pair[1].turns < 0.0, "they turn alike");
            assert!(pair[0].turns.abs() > FASTEST * 4.0);
        }
        assert!((there(0, 99.0) - 1.0).abs() < 1e-6 && there(4, FROM) == 0.0);
    }
}
