//! What makes a house of the cinema: whole rows of seats, a screen without a tear, and white light.

use std::f32::consts::PI;

use relic::prelude::*;

use crate::interact::film::Year;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zones::cinema::{self, hash, shash, sheet};

/// Middle of the screen and half its size.
const SCREEN: Vec3 = Vec3::new(0.0, 3.72, -10.297);
const HALF: Vec2 = Vec2::new(3.6, 2.03);
/// The cinema's two lamps, in the order it makes them: the projector, and the sun through its roof.
const LAMPS: (usize, usize) = (0, 1);

/// Builds the parts that are there only in the film.
pub fn build(
    scene: &mut Scene,
    boards: StandardMaterial,
    taken: &[(u32, f32, u32)],
) -> Vec<NodeId> {
    let mut nodes = cinema::seats::whole(scene, taken);
    let white = StandardMaterial::from_hex(0x444441)
        .with_rim(0.0)
        .with_roughness(0.8);
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    nodes.push(canvas(0.0).spawn(scene, white, "new-screen", origin));
    // Boards under the seats, waxed, where there is bare concrete today.
    let mut floor = Parts::new();
    for side in [-1.0_f32, 1.0] {
        floor.add(
            &sheet(2, 24, |u, v| {
                let (x, z) = (side * (0.75 + 4.9 * u), -4.22 + 12.5 * v);
                let at = Vec3::new(x, cinema::floor_y(z) + 0.007, z);
                (at, [z, x])
            }),
            Mat4::IDENTITY,
        );
    }
    nodes.push(floor.spawn(scene, boards, "new-boards", origin));
    nodes
}

/// The cloth of the screen, `lift` in front of where it hangs.
fn canvas(lift: f32) -> Parts {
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

/// The picture on the screen: "The Last Summer", as much of it as there is.
#[derive(Clone, Copy, Debug)]
pub struct Reel {
    /// Its node.
    pub node: NodeId,
}

/// Seconds a scene lasts, and the time at either end of it in which it is dark.
const SCENE: f32 = 6.0;
const CUT: f32 = 0.22;
/// How brightly it shines.
const SHINE: f32 = 0.95;
/// Which scenes of the picture each reel holds, in the order they are run: the one that was never
/// lost, and the three that were.
const REELS: [&[u8]; 4] = [&[0, 1], &[2, 3], &[4, 5], &[6, 7, 8]];

impl Reel {
    /// Hangs it up. `scenes` holds three by five of them, and `black` is black.
    pub fn build(scene: &mut Scene, scenes: TextureId, black: TextureId) -> Self {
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
        Self { node }
    }

    /// Shows what is on at `time` with `reels` of the lost ones brought back.
    /// Only the scene `still`, if there is one.
    pub fn draw(self, scene: &mut Scene, time: f32, reels: u8, still: Option<u8>) {
        let held = REELS.len().min(usize::from(reels) + 1);
        let count: usize = REELS[..held].iter().map(|reel| reel.len()).sum();
        let at = (time / SCENE).max(0.0);
        let nth = at as usize % count.max(1);
        let cell = (REELS[..held].iter().copied().flatten().copied())
            .nth(nth)
            .unwrap_or_default();
        let cell = still.unwrap_or(cell);
        // One that stays does not go dark in between.
        let k = if still.is_some() { 0.5 } else { at.fract() };
        // Twelve pictures a second, none of them quite where the last one was.
        let frame = (time * 12.0).max(0.0) as u32;
        let weave = Vec2::new(shash(frame, 5) * 0.0012, shash(frame, 6) * 0.0022);
        // The camera moves in a little.
        let zoom = 1.0 - 0.07 * k - 0.02;
        let (x, y) = (f32::from(cell % 3), f32::from(cell / 3));
        let edge = (k.min(1.0 - k) * SCENE / CUT).clamp(0.0, 1.0);
        if let Some(material) = scene.material_mut(self.node) {
            material.uv_scale = [zoom / 3.0, zoom * 0.2];
            material.uv_offset = [
                (x + (1.0 - zoom) * 0.5 + weave.x) / 3.0,
                (y + (1.0 - zoom) * 0.5 + weave.y) * 0.2,
            ];
            material.emissive = SHINE * edge * (0.94 + 0.06 * hash(frame, 17));
        }
    }
}

/// Turns the lamps to how they are in `year`, after the cinema has set them for today.
pub fn light(scene: &mut Scene, year: Year) {
    let film = year == Year::Film;
    let lamps = scene.spot_lights_mut();
    if let Some(projector) = lamps.get_mut(LAMPS.0) {
        projector.color = if film { WHITE } else { WARM };
        if film {
            projector.intensity *= 1.25;
        }
    }
    // The roof is whole, so there is no sun.
    if let Some(sun) = lamps.get_mut(LAMPS.1).filter(|_| film) {
        sun.intensity = 0.0;
    }
}

/// The projector's lamp in the film, and as the cinema has it.
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const WARM: [f32; 3] = [1.0, 0.871, 0.716];
