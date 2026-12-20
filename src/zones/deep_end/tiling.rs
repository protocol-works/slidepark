//! Tiling a wall or a floor, and the mouldings that finish the edges of it.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::kit::{Frame, Hole, Panel, Sheet, arc, door_path, solid_wall, sweep};
use super::shell::{LANE_FLOOR, LANE_LAST};
use super::slide::{COLLAR, RING};
use super::{ARCH, Baths, ROOM_A, door, plant, wrong};

/// A strip of floor: its `x` and `z` ranges.
pub(super) type Strip = ((f32, f32), (f32, f32));

/// Top of the bottle-green dado.
pub(super) const DADO: f32 = 1.2;

/// A bullnose tile over an opening's edge: a flange on the wall and round into the reveal.
pub(super) fn bullnose() -> Vec<(f32, f32)> {
    let mut section = vec![(0.0, -0.11), (0.0, -0.03)];
    section.extend(arc((0.03, -0.026), 0.03, PI, FRAC_PI_2, 6));
    section.extend([(0.147, 0.004), (0.15, -0.002)]);
    section
}

/// The rounded cap on the dado, and the cove at the foot of a wall.
pub(super) fn cap() -> Vec<(f32, f32)> {
    let mut section = vec![(-CAP, -0.002), (-CAP, 0.006)];
    section.extend(arc((-0.018, 0.006), 0.016, PI, 0.0, 8));
    section.push((0.0, -0.002));
    section
}

pub(super) fn cove() -> Vec<(f32, f32)> {
    let mut section = arc((0.056, 0.056), 0.05, 1.5 * PI, PI, 6);
    section.extend([(0.006, 0.1), (0.0, 0.104)]);
    section
}

/// How far the cap stands out of the wall.
pub(super) const CAP: f32 = 0.034;

/// Where a moulding at `height` has to stop for an opening. At a round one it stops short of the
/// steel ring by its own width, which its end turned into the wall takes up.
fn stops(hole: &Hole, height: f32) -> Option<(f32, f32)> {
    match *hole {
        Hole::Door { u, v, .. } => (v.0 < height && v.1 > height).then_some(u),
        Hole::Round { centre, radius } => {
            let reach = radius + (RING - COLLAR) + CAP + 0.003;
            let half = (reach * reach - (height - centre.y).powi(2))
                .max(0.0)
                .sqrt();
            (half > 0.0).then_some((centre.x - half, centre.x + half))
        }
    }
}

/// Sheets of each tile, gathered over all the rooms.
#[derive(Default)]
pub(super) struct Tiling {
    pub(super) wall: Sheet,
    pub(super) dado: Sheet,
    pub(super) deck: Sheet,
    pub(super) trim: Sheet,
    pub(super) cove: Sheet,
}

/// One wall of a room.
pub(super) struct Side<'a> {
    pub(super) frame: Frame,
    pub(super) u: (f32, f32),
    pub(super) height: f32,
    pub(super) vault: Option<(f32, f32)>,
    pub(super) holes: &'a [Hole],
    /// Openings that something else tiles: not a way through.
    pub(super) patches: &'a [Hole],
    /// Niches: nothing is solid there but what is in them.
    pub(super) hollow: &'a [Hole],
    /// How much is solid behind the tiles.
    pub(super) thick: f32,
    /// Whether its mouldings are somebody else's: they go round a corner.
    pub(super) bare: bool,
}

impl Tiling {
    /// Tiles a wall, with a dado up to `DADO` if `dado`, and its cap and cove between openings.
    pub(super) fn side(&mut self, side: &Side<'_>, dado: bool, baths: &mut Baths<'_, '_>) {
        let all = [side.holes, side.patches].concat();
        let panel = |v: (f32, f32), vault| Panel {
            frame: side.frame,
            u: side.u,
            v,
            holes: &all,
            vault,
        };
        if dado {
            panel((0.0, DADO), None).add_to(&mut self.dado);
            panel((DADO, side.height), side.vault).add_to(&mut self.wall);
        } else {
            panel((0.0, side.height), side.vault).add_to(&mut self.wall);
        }
        // The pool in the wall is open as far as its water.
        let open = [side.holes, side.hollow].concat();
        let solid = Panel {
            frame: side.frame,
            u: side.u,
            v: (-0.6, side.height),
            holes: &open,
            vault: side.vault,
        };
        for (min, max) in solid_wall(&solid, side.thick) {
            baths.solid(min, max);
        }
        if side.bare {
            return;
        }
        // The stretches of wall between the openings that reach `height`.
        let free = |height: f32| {
            let mut runs = vec![side.u];
            for (from, to) in all.iter().filter_map(|hole| stops(hole, height)) {
                runs = runs
                    .into_iter()
                    .flat_map(|(a, b)| [(a, b.min(from)), (a.max(to), b)])
                    .filter(|(a, b)| b - a > 0.02)
                    .collect();
            }
            runs
        };
        // Seen from above a wall runs to the left of its own `u`, so the mouldings run back.
        for (a, b) in free(0.03) {
            let path = [side.frame.at(b, 0.0, 0.0), side.frame.at(a, 0.0, 0.0)];
            sweep(&mut self.cove, &path, false, Vec3::Y, &flip(&cove()));
        }
        if dado {
            let round = |at: f32| {
                all.iter()
                    .filter(|hole| matches!(hole, Hole::Round { .. }))
                    .filter_map(|hole| stops(hole, DADO))
                    .any(|(from, to)| at == from || at == to)
            };
            for (a, b) in free(DADO) {
                let mut path = vec![side.frame.at(b, DADO, 0.0), side.frame.at(a, DADO, 0.0)];
                if round(b) {
                    path.insert(0, side.frame.at(b, DADO, -CAP));
                }
                if round(a) {
                    path.push(side.frame.at(a, DADO, -CAP));
                }
                sweep(&mut self.trim, &path, false, Vec3::Y, &flip(&cap()));
            }
        }
    }

    /// A floor with `gaps`, a pool's first of all, and the lane let into it.
    pub(super) fn deck(&mut self, lane: &mut Sheet, x: (f32, f32), z: (f32, f32), gaps: &[Strip]) {
        let floor = Frame::floor(0.0);
        let mut holes = gaps.to_vec();
        for (sx, sz) in LANE_FLOOR.into_iter().chain([LANE_LAST]) {
            let cut = (
                (sx.0.max(x.0), sx.1.min(x.1)),
                (sz.0.max(z.0), sz.1.min(z.1)),
            );
            if cut.0.1 - cut.0.0 > 0.01 && cut.1.1 - cut.1.0 > 0.01 {
                holes.push(cut);
                slab(lane, floor, cut.0, cut.1, &[]);
            }
        }
        let rings = wrong::SWAN;
        if rings.u.0 > x.0 && -rings.v.0 < z.1 && -rings.v.1 > z.0 {
            holes.push((rings.u, (-rings.v.1, -rings.v.0)));
            rings.add_to(&mut self.deck, &floor);
        }
        slab(&mut self.deck, floor, x, z, &holes);
    }

    /// The corner of the changing room that is boxed in, with the staff door in its front.
    pub(super) fn boxed_in(&mut self, baths: &mut Baths<'_, '_>) {
        let (cheek, front, (_, (z0, _), height)) = (plant::CHEEK, plant::FRONT, ROOM_A);
        let opening = [Hole::rect(door::OPENING, (-1.0, door::TOP))];
        for (frame, u, holes) in [
            (Frame::wall_z(front, 1.0), (cheek, ROOM_A.0), &opening[..]),
            (Frame::wall_x(cheek, -1.0), (z0, front), &[]),
        ] {
            let side = Side {
                frame,
                u,
                height,
                vault: None,
                holes,
                patches: &[],
                hollow: &[],
                thick: 0.14,
                bare: true,
            };
            self.side(&side, true, baths);
        }
        // Its mouldings stop at the door and go round the corner, which has a bead of its own.
        for (y, section) in [(DADO, cap()), (0.0, cove())] {
            let at = |x: f32, z: f32| Vec3::new(x, y, z);
            let (left, right) = door::OPENING;
            let paths: [&[Vec3]; 2] = [
                &[at(ROOM_A.0, front), at(right, front)],
                &[at(left, front), at(cheek, front), at(cheek, z0)],
            ];
            let sheet = if y > 0.0 {
                &mut self.trim
            } else {
                &mut self.cove
            };
            for path in paths {
                sweep(sheet, path, false, Vec3::Y, &flip(&section));
            }
        }
        let mut bead = vec![(-0.07, 0.0), (-0.07, 0.005)];
        bead.extend(arc((-0.012, -0.012), 0.018, FRAC_PI_2, 0.0, 6));
        bead.extend([(0.005, -0.07), (0.0, -0.07)]);
        let edge = [0.0, height].map(|y| Vec3::new(cheek, y, front));
        sweep(&mut self.trim, &edge, false, Vec3::Z, &bead);
    }

    /// The bullnose round an opening through a wall, its reveals and its threshold.
    pub(super) fn opening(&mut self, front: Frame, u: (f32, f32), top: f32, deep: f32) {
        let r = ARCH.2;
        let path = door_path(&front, u, (0.0, top), r);
        sweep(&mut self.trim, &path, false, front.n, &bullnose());
        let back = Frame {
            o: front.o - front.n * deep,
            u: -front.u,
            v: front.v,
            n: -front.n,
        };
        let path = door_path(&back, (-u.1, -u.0), (0.0, top), r);
        sweep(&mut self.trim, &path, false, back.n, &bullnose());
        let path = door_path(&front, u, (0.0, top), r);
        sweep(
            &mut self.wall,
            &path,
            false,
            front.n,
            &[(0.003, -deep + 0.105), (0.003, -0.105)],
        );
    }
}

/// The section as it looks from the other end of the path.
pub(super) fn flip(section: &[(f32, f32)]) -> Vec<(f32, f32)> {
    section.iter().rev().map(|(a, b)| (-a, *b)).collect()
}

/// A flat floor or ceiling less some rectangles `(x, z)`.
pub(super) fn slab(sheet: &mut Sheet, frame: Frame, x: (f32, f32), z: (f32, f32), holes: &[Strip]) {
    let turned = |z: (f32, f32)| {
        let (a, b) = (z.0 * frame.v.z, z.1 * frame.v.z);
        (a.min(b), a.max(b))
    };
    let holes: Vec<Hole> = holes
        .iter()
        .map(|(x, z)| Hole::rect(*x, turned(*z)))
        .collect();
    Panel {
        frame,
        u: x,
        v: turned(z),
        holes: &holes,
        vault: None,
    }
    .add_to(sheet);
}
