//! The walls of 1988: a dado of small tiles, and three bands of paint that go up and down all
//! round the hall like the river does on the floor.

use super::corner::{NAVY, RED, TEAL};
use super::*;
use crate::interact::kit::scrubbed;
use crate::zones::whale::phases::{BANDS, wave};
use crate::zones::whale::{BACK_X, FRONT_X};

/// Height of the tiles.
pub(super) const DADO: f32 = 1.02;
/// Half the side of the cast panel round each tube, which has neither tiles nor paint on it.
const PANEL: f32 = 1.25;

/// One wall as a painter goes along it, the hall at their back: `s` metres from its left end.
#[derive(Clone, Copy)]
pub(super) struct Run {
    k: usize,
    from: Vec3,
    along: Vec3,
    pub out: Vec3,
    pub long: f32,
    /// How far round the hall it begins.
    pub gone: f32,
}

impl Run {
    /// The four of them: the one with the pipes, the one with the rock, the one with the tube one
    /// comes by, the one behind the deck.
    pub(super) fn all() -> [Self; 4] {
        let (x, z) = (WALL_X, WALL_Z);
        let corner = [(-x, -z), (x, -z), (x, z), (-x, z)].map(|(x, z)| Vec3::new(x, 0.0, z));
        std::array::from_fn(|k| {
            let way = corner[(k + 1) % 4] - corner[k];
            let along = way.normalize();
            Self {
                k,
                from: corner[k],
                along,
                out: along.cross(Vec3::Y),
                long: way.length(),
                gone: [0.0, 2.0 * x, 2.0 * (x + z), 4.0 * x + 2.0 * z][k],
            }
        })
    }

    /// Which of them it is.
    pub(super) fn k(&self) -> usize {
        self.k
    }

    /// The place `s` along it at the height `y`, `off` the wall.
    pub(super) fn at(&self, s: f32, y: f32, off: f32) -> Vec3 {
        (self.from + self.along * s + self.out * off).with_y(y)
    }

    /// Where the tube goes through it.
    fn mouth(&self) -> Option<f32> {
        let x = [Some(BACK_X), None, Some(FRONT_X), None][self.k]?;
        Some((x - self.from.x) * self.along.x)
    }

    /// The bay between two piers that the mosaic fills.
    fn bay(&self) -> Option<(f32, f32)> {
        (self.k == 1).then_some((WALL_Z + roof::BEAMS[3], WALL_Z + roof::BEAMS[4]))
    }

    /// The stretches of it, from where to where, what is in each, and how far off the wall it is:
    /// bare wall, the panel round a tube, the bay with the mosaic, and the piers in front of them.
    pub(super) fn stretches(&self) -> Vec<(f32, f32, Kind, f32)> {
        let mut cuts = Vec::new();
        if let Some(s) = self.mouth() {
            cuts.push((s - PANEL, s + PANEL, Kind::Panel));
        }
        if let Some((a, b)) = self.bay() {
            cuts.push((a, b, Kind::Mosaic));
        }
        let (mut all, mut s) = (Vec::new(), 0.0);
        for (a, b, kind) in cuts {
            all.push((s, a, Kind::Wall, 0.0));
            all.push((a, b, kind, 0.0));
            s = b;
        }
        all.push((s, self.long, Kind::Wall, 0.0));
        let (piers, off): (&[f32], f32) = if self.k.is_multiple_of(2) {
            (&[-9.4, 0.9, 5.9, 10.9], 0.1755)
        } else {
            (&roof::BEAMS, 0.2555)
        };
        for p in piers {
            let s = if self.k.is_multiple_of(2) {
                (p - self.from.x) * self.along.x
            } else {
                (p - self.from.z) * self.along.z
            };
            all.push((s - 0.183, s + 0.183, Kind::Pier, off));
        }
        all
    }
}

/// What a stretch of wall is.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Wall,
    Panel,
    Mosaic,
    Pier,
}

/// The height of the upper edge of band `band`, `s` metres round the hall; of the lowest one's
/// lower edge for `3.0`.
pub(super) fn band(s: f32, band: f32) -> f32 {
    wave(s) + (1.5 - band) * BANDS.3
}

/// Puts both on.
pub(super) fn walls(past: &mut Past<'_>, props: &Props) {
    let (mut tiles, mut cap, mut paint) = (Batch::new(), Batch::new(), Batch::new());
    for run in Run::all() {
        for (s0, s1, kind, off) in run.stretches() {
            if matches!(kind, Kind::Wall | Kind::Mosaic) {
                let dado = |u: f32, v: f32| {
                    let s = s0 + (s1 - s0) * u;
                    let y = DADO * (1.0 - v);
                    (run.at(s, y, 0.005), [s, DADO - y])
                };
                tiles.add(&towards(sheet(1, 1, dado), run.out), Mat4::IDENTITY);
                let size = Vec3::new(s1 - s0, 0.045, 0.024);
                let turn = Quat::from_rotation_arc(Vec3::Z, run.out);
                cap.cuboid(size, run.at((s0 + s1) * 0.5, DADO + 0.02, 0.006), turn);
            }
            // Not behind the mosaic.
            if kind == Kind::Mosaic {
                continue;
            }
            let cells = ((s1 - s0) / 0.42).ceil().max(3.0) as u32;
            for (k, uv) in [TEAL, NAVY, RED].into_iter().enumerate() {
                let strip = |u: f32, v: f32| {
                    let s = s0 + (s1 - s0) * u;
                    let top = band(run.gone + s, k as f32);
                    (run.at(s, top - (BANDS.3 - 0.035) * v, off + 0.006), uv)
                };
                paint.add(&towards(sheet(cells, 1, strip), run.out), Mat4::IDENTITY);
            }
        }
    }
    let tile = props.green.tile;
    let tiles = past.add(
        tiles,
        scrubbed(tile.with_color_hex(0xbfe4ee), 1.5).with_uv_scale(1.5, 1.5),
        "then-dado",
    );
    past.thin(cap, 0xf3efe3);
    let lacquer = props.signs.with_roughness(0.30).with_clearcoat(0.6, 0.15);
    let bands = past.add(paint, lacquer, "then-bands");
    kit::shadowless(past.scene, &tiles);
    kit::shadowless(past.scene, &bands);
}

#[cfg(test)]
mod check {
    use super::*;

    /// The stretches go along every wall without a gap, and nothing is painted across a tube.
    #[test]
    fn every_wall_is_covered_once() {
        for run in Run::all() {
            let all = run.stretches();
            let flat: Vec<_> = all.iter().filter(|s| s.2 != Kind::Pier).collect();
            assert!(flat[0].0 == 0.0 && flat.last().is_some_and(|s| s.1 == run.long));
            assert!(flat.windows(2).all(|w| w[0].1 == w[1].0 && w[0].0 < w[0].1));
            for (s0, s1, ..) in all.iter().filter(|s| s.2 == Kind::Panel) {
                let middle = run.at((s0 + s1) * 0.5, DADO, 0.0);
                let own = [BACK_X, FRONT_X].map(|x| (x - middle.x).abs());
                assert!(own[0].min(own[1]) < 1e-3, "{middle}");
            }
        }
    }
}
