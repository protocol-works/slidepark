//! The linings built into the zones, and which rides share one.

use relic::prelude::*;

use super::super::join::Placement;
use super::super::reels::Trace;
use super::super::tube::TubeStyle;
use super::Mouth;

/// One of a zone's openings to the rides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    /// The way out at this index into [`Zone::exits`].
    Out(usize),
    /// The way in.
    In,
}

/// One lining built into a zone behind one of its openings. Rides that look the same there
/// share it; rides that do not each bring their own, and only one of them is shown at a time.
#[derive(Clone, Debug)]
pub struct Lining {
    /// Registry index of the zone.
    pub zone: usize,
    /// Which opening it lines.
    pub opening: Opening,
    /// The links that are ridden through it.
    pub links: Vec<usize>,
    /// Its meshes, the water apart.
    pub walls: Vec<NodeId>,
    pub(super) water: Vec<NodeId>,
    /// What crosses it, by distance from the start of its approach.
    pub(super) screens: Vec<(NodeId, f32)>,
    pub(super) style: TubeStyle,
    pub(super) color: u32,
    pub(super) signs: Option<Trace>,
    pub(super) path: Vec<Vec3>,
}

/// Distance in metres within which two approaches are the same tube.
const SAME_TUBE: f32 = 0.01;

impl Lining {
    /// The zone's side of a ride that comes through it, placed in the zone by `place`.
    pub(super) fn mouth(&self, place: Placement) -> Mouth {
        Mouth {
            place,
            screens: self.screens.clone(),
            water: self.water.clone(),
        }
    }

    /// Notes that `other`, the lining of another mouth, stands in this one wherever their bends
    /// cross: mouths side by side share the space behind the wall.
    pub(super) fn cross(&mut self, other: &Self) {
        let near = self.style.radius + other.style.radius + 0.1;
        let mut along = 0.0;
        let mut last = None;
        for (index, point) in self.path.iter().enumerate() {
            along += index
                .checked_sub(1)
                .map_or(0.0, |before| (*point - self.path[before]).length());
            if other.path.iter().any(|p| (*p - *point).length() < near) {
                last = Some(along);
            }
        }
        if let Some(last) = last {
            let parts = other.walls.iter().chain(&other.water);
            self.screens.extend(parts.map(|node| (*node, last)));
        }
    }

    /// Whether a ride that comes through `opening` of `zone` along `path`, looking like `style`
    /// and `color`, can use this lining as it is.
    pub(super) fn serves(
        &self,
        at: (usize, Opening),
        path: &[Vec3],
        style: &TubeStyle,
        color: u32,
        signs: Option<Trace>,
    ) -> bool {
        let close = |a: Vec3, b: Vec3| (a - b).length() < SAME_TUBE;
        (self.zone, self.opening) == at
            && self.color == color
            && self.signs == signs
            && close(self.style.sun_dir, style.sun_dir)
            && TubeStyle {
                sun_dir: style.sun_dir,
                ..self.style
            } == *style
            && same_path(&self.path, path)
    }
}

/// Whether two centrelines are the same tube in the same place.
pub(super) fn same_path(a: &[Vec3], b: &[Vec3]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (*a - *b).length() < SAME_TUBE)
}

/// Leaves only the linings of openings that more than one ride looks different through: the
/// ones whose visibility the game has to mind.
pub fn contested(linings: Vec<Lining>) -> Vec<Lining> {
    let openings: Vec<(usize, Opening)> = linings.iter().map(|l| (l.zone, l.opening)).collect();
    linings
        .into_iter()
        .filter(|l| {
            let here = (l.zone, l.opening);
            openings.iter().filter(|o| **o == here).count() > 1
        })
        .collect()
}
