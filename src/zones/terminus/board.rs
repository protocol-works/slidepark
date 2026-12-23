//! The flap board: four lines that clack round to what is due. Whoever throws something at it is told
//! about places that never were.

use relic::prelude::*;

use super::set::Set;
use super::shelter::{BOARD, BOARD_HALF};
use crate::assets::{TexKind, register};
use crate::interact::kit::{Parts, twin};
use crate::zone::{BuildCtx, BuildResult};

/// What the flaps are printed with, in the order of the picture.
const PRINT: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .-'";
const ACROSS: usize = 8;
const DOWN: usize = 5;
/// Letters in a line, and lines on the board.
const LONG: usize = 22;
const LINES: usize = 4;

/// Everything it can say.
const SAYS: [&str; 20] = [
    "1 DEEP SKY         DUE",
    "2 CUTTING ROOM WAS DUE",
    "3 OTHER YOUS     AGAIN",
    "4 HOME             ...",
    "1 DEEP SKY        SWUM",
    "2 CUTTING ROOM  WAS IS",
    "3 OTHER YOUS       YOU",
    "4 HOME         NOT YET",
    "3 OTHER YOUS ALONGSIDE",
    "4 HOME            SOON",
    "  HOME            HOME",
    "5 LAST WEDNESDAY  LATE",
    "6 UNDER THE STAIRS  12",
    "7 A SMALLER SEA   FULL",
    "8 THE OTHER SIDE    UP",
    "9 SEPTEMBER      NEVER",
    "0 YOUR SEAT      TAKEN",
    "5 NORTH OF THE MOON  2",
    "6 ALMOST THERE  ALMOST",
    "9 STAIRS    FOR A BEAT",
];
/// What it says on each visit, and where what never was begins.
const DUE: [[usize; LINES]; 4] = [[0, 1, 2, 3], [4, 1, 6, 7], [4, 5, 8, 9], [10; LINES]];
const NEVER: usize = 11;

/// Seconds a line takes to go round by one, and how long it goes on about what never was.
const FLIPS: f32 = 0.13;
const RAVES: f32 = 7.0;

/// How far over the flaps of each line are while time stands still, in radians: it was caught at it.
const CAUGHT: [f32; LINES] = [0.0, 0.62, 1.02, 0.30];

/// A line of it.
#[derive(Clone, Copy, Debug, Default)]
struct Line {
    shows: usize,
    wants: usize,
    /// Flips there are still to come, and seconds into this one.
    left: u32,
    since: f32,
}

/// The board.
pub struct Board {
    /// Every text in every line: a thing can only be in one place.
    rows: Vec<[NodeId; LINES]>,
    lines: [Line; LINES],
    then: f32,
}

impl Board {
    pub fn new(set: &mut Set<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let picture = ctx.assets.texture("terminus/flaps.png", TexKind::Color)?;
        let picture = register(set.scene, &picture);
        // The lamp over the board shines on it.
        let skin = StandardMaterial::new([0.9, 0.9, 0.9], 0.0, 0.6)
            .with_albedo_map(picture)
            .with_emissive_map(picture)
            .with_emissive(0.32)
            .with_rim(0.0);
        let high = BOARD_HALF.y * 2.0 / LINES as f32;
        let wide = BOARD_HALF.x * 2.0 / LONG as f32;
        let mut rows = Vec::new();
        for text in SAYS {
            let mut parts = Parts::new();
            for (k, letter) in text.chars().enumerate() {
                let at = PRINT.find(letter).unwrap_or(36);
                let (u, v) = ((at % ACROSS) as f32, (at / ACROSS) as f32);
                let x = BOARD_HALF.x - (k as f32 + 0.5) * wide;
                let part = [
                    u / ACROSS as f32,
                    v / DOWN as f32,
                    (u + 1.0) / ACROSS as f32,
                    (v + 1.0) / DOWN as f32,
                ];
                let (across, up) = (Vec3::NEG_X * wide, Vec3::Y * (high - 0.006));
                parts.card(Vec3::X * x, across, up, part);
            }
            let first = set.lit(parts, skin, "terminus-line", 0);
            let row = std::array::from_fn(|k| {
                if k == 0 {
                    first
                } else {
                    twin(set.scene, first, skin).unwrap_or(first)
                }
            });
            for (k, node) in row.iter().enumerate() {
                if let Some(place) = set.scene.transform_mut(*node) {
                    let y = BOARD_HALF.y - (k as f32 + 0.5) * high;
                    // As far forward as the frame, or its rim would hide a letter from the side.
                    place.position = BOARD + Vec3::new(0.0, y, -0.024);
                    place.visible = false;
                }
            }
            rows.push(row);
        }
        Ok(Self {
            rows,
            lines: std::array::from_fn(|k| Line {
                shows: DUE[0][k],
                wants: DUE[0][k],
                ..Line::default()
            }),
            then: 0.0,
        })
    }

    /// On visit `lit`, `struck` seconds after something hit it. `heard` is how much of the way home is open.
    pub fn show(
        &mut self,
        scene: &mut Scene,
        lit: u8,
        heard: Option<usize>,
        struck: f32,
        stopped: bool,
        time: f32,
    ) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        for (k, line) in self.lines.iter_mut().enumerate() {
            let wants = if struck < RAVES {
                // Other places every time, by when it was hit.
                let hit = ((time - struck) * 7.0).max(0.0) as usize;
                NEVER + (hit + k * 3) % (SAYS.len() - NEVER)
            } else {
                match heard {
                    // Home comes line by line.
                    Some(heard) if k > heard => 7,
                    _ => DUE[usize::from(lit).min(3)][k],
                }
            };
            if wants != line.wants {
                line.wants = wants;
                line.left = 4 + 2 * k as u32;
            }
            let was = line.shows;
            if line.left > 0 {
                line.since += dt;
                if line.since > FLIPS {
                    line.since = 0.0;
                    line.left -= 1;
                    line.shows = if line.left == 0 {
                        wants
                    } else {
                        (line.shows + 5) % SAYS.len()
                    };
                }
            }
            let turned = if line.left > 0 {
                (line.since / FLIPS).min(1.0)
            } else {
                1.0
            };
            if was != line.shows {
                scene.set_visible(self.rows[was][k], false);
            }
            let node = self.rows[line.shows][k];
            scene.set_visible(node, true);
            if let Some(place) = scene.transform_mut(node) {
                place.rotation = Quat::from_rotation_x(if stopped {
                    CAUGHT[k]
                } else {
                    (1.0 - turned) * 1.35
                });
            }
        }
    }
}
