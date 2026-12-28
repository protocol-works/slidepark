//! The picture on the screen: "The Last Summer", as much of it as there is. A reel that somebody
//! has just brought back is seen first, and only once: what is on it nobody has looked at since
//! 1936.

use std::f32::consts::PI;

use relic::prelude::*;

use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zones::cinema::{hash, shash, sheet};

/// Middle of the screen and half its size.
const SCREEN: Vec3 = Vec3::new(0.0, 3.72, -10.297);
const HALF: Vec2 = Vec2::new(3.6, 2.03);

/// The number of the first still: the scenes of the picture come before it.
pub const STILLS: u8 = 15;
/// The scene in which the player's ball hangs over the pier in place of the moon, and where on the
/// screen that is: it has kept its colour.
pub const BALL_SCENE: u8 = 9;
pub const BALL_OVER_PIER: Vec3 = Vec3::new(0.95, 5.02, -10.25);

/// Seconds a scene lasts, and the time at either end of it in which it is dark.
const SCENE: f32 = 6.0;
const CUT: f32 = 0.22;
/// Seconds of a scene of a new reel, and of all three of them.
pub const FRESH: f32 = 4.0;
pub const PREMIERE: f32 = FRESH * 3.0;
/// How brightly it shines.
const SHINE: f32 = 0.95;
/// Which scenes of the picture each reel holds, in the order they are run: the one that was never
/// lost, and the three that were. Those of the Pier end with the ball where the moon was, those of
/// the Hotel with the piano on its way through the floors.
const REELS: [&[u8]; 4] = [&[0, 1], &[3, 2, BALL_SCENE], &[4, 5, 12], &[6, 7, 8]];

/// What is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Showing {
    /// The scenes of the reel that was put on last, one after the other. This is one of them,
    /// `0.0..1.0` through it.
    New(u8, f32),
    /// All there is, over and over, for so many seconds.
    All(f32),
    /// One scene that stays.
    Still(u8),
}

impl Showing {
    /// What is on `since` seconds after the last of `reels` lost ones was put on, with `each` for
    /// every scene of that; or nothing if all of it has been on.
    pub fn fresh(since: f32, reels: u8, each: f32) -> Option<Self> {
        let at = (since / each).max(0.0);
        let new = REELS.get(usize::from(reels)).filter(|_| reels > 0)?;
        (new.get(at as usize)).map(|scene| Self::New(*scene, at.fract()))
    }

    /// The same for a reel of one of the evenings before the last.
    pub fn premiere(since: f32, reels: u8) -> Self {
        Self::fresh(since, reels, FRESH).unwrap_or(Self::All((since - PREMIERE).max(0.0)))
    }

    /// The scene, how far through it the picture is, and how many seconds it lasts, with `reels` of
    /// the lost ones brought back.
    pub fn scene(self, reels: u8) -> (u8, f32, f32) {
        match self {
            Self::New(scene, k) => (scene, k, FRESH),
            // One that stays does not go dark in between.
            Self::Still(scene) => (scene, 0.5, SCENE),
            Self::All(time) => {
                let held = REELS.len().min(usize::from(reels) + 1);
                let count: usize = REELS[..held].iter().map(|reel| reel.len()).sum();
                let at = (time / SCENE).max(0.0);
                let nth = at as usize % count.max(1);
                let scene = (REELS[..held].iter().copied().flatten().copied())
                    .nth(nth)
                    .unwrap_or_default();
                (scene, at.fract(), SCENE)
            }
        }
    }
}

/// The cloth of the screen, `lift` in front of where it hangs.
pub fn canvas(lift: f32) -> Parts {
    let mut cloth = Parts::new();
    cloth.add(
        &sheet(28, 16, |u, v| {
            let belly = 0.05 * (u * PI).sin() * (v * PI).sin();
            let at = SCREEN
                + Vec3::new(
                    HALF.x * (u * 2.0 - 1.0),
                    HALF.y * (v * 2.0 - 1.0),
                    belly + lift,
                );
            (at, [u, 1.0 - v])
        }),
        Mat4::IDENTITY,
    );
    cloth
}

/// The picture where it falls on the screen.
#[derive(Clone, Copy, Debug)]
pub struct Reel {
    /// Its node.
    pub node: NodeId,
    /// The picture, and the two scenes of it that stay on the screen.
    scenes: TextureId,
    stills: TextureId,
}

impl Reel {
    /// Hangs it up. `scenes` holds three by five of them, `stills` two, one over the other, and
    /// `black` is black.
    pub fn build(scene: &mut Scene, [scenes, stills]: [TextureId; 2], black: TextureId) -> Self {
        let light = StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 1.0)
            .with_rim(0.0)
            .with_albedo_map(black)
            .with_emissive_map(scenes)
            .with_emissive(SHINE)
            .with_uv_scale(1.0 / 3.0, 0.2)
            .additive();
        let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
        let node = canvas(0.012).spawn(scene, light, "new-picture", origin);
        if let Some(mut node) = scene.node_mut_by_id(node) {
            node.set_cast_shadow(false);
        }
        Self {
            node,
            scenes,
            stills,
        }
    }

    /// Shows what is on at `time` with `reels` of the lost ones brought back.
    pub fn draw(self, scene: &mut Scene, time: f32, reels: u8, showing: Showing) {
        let (cell, k, lasts) = showing.scene(reels);
        // Twelve pictures a second, none of them quite where the last one was.
        let frame = (time * 12.0).max(0.0) as u32;
        let weave = Vec2::new(shash(frame, 5) * 0.0012, shash(frame, 6) * 0.0022);
        // The camera moves in a little.
        let zoom = 1.0 - 0.07 * k - 0.02;
        let (sheet, across, down, cell) = if cell < STILLS {
            (self.scenes, 3_u8, 5_u8, cell)
        } else {
            (self.stills, 1, 2, cell - STILLS)
        };
        let (x, y) = (f32::from(cell % across), f32::from(cell / across));
        let size = Vec2::new(1.0 / f32::from(across), 1.0 / f32::from(down));
        let edge = (k.min(1.0 - k) * lasts / CUT).clamp(0.0, 1.0);
        if let Some(material) = scene.material_mut(self.node) {
            material.emissive_map = Some(sheet);
            material.uv_scale = [zoom * size.x, zoom * size.y];
            material.uv_offset = [
                (x + (1.0 - zoom) * 0.5 + weave.x) * size.x,
                (y + (1.0 - zoom) * 0.5 + weave.y) * size.y,
            ];
            material.emissive = SHINE * edge * (0.94 + 0.06 * hash(frame, 17));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_reel_shows_its_own_scenes_first_and_then_all_there_is() {
        for reels in 1..4_u8 {
            let mut seen = Vec::new();
            for tick in 0..120 {
                let showing = Showing::premiere(tick as f32 * 0.1, reels);
                assert!(matches!(showing, Showing::New(..)), "{showing:?}");
                let (scene, ..) = showing.scene(reels);
                if seen.last() != Some(&scene) {
                    seen.push(scene);
                }
            }
            assert_eq!(seen, REELS[usize::from(reels)]);
            let after = Showing::premiere(PREMIERE + 0.1, reels);
            assert_eq!(after.scene(reels).0, REELS[0][0]);
        }
        // On the first evening there is nothing new.
        assert!(matches!(Showing::premiere(1.0, 0), Showing::All(_)));
    }
}
