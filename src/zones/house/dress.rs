//! What makes a house of the cinema: whole rows of seats, a screen without a tear, and white light.

use std::f32::consts::PI;

use relic::prelude::*;

use crate::interact::film::Year;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::zones::cinema::{self, hash, shash, sheet};

/// Middle of the screen and half its size.
const SCREEN: Vec3 = Vec3::new(0.0, 3.72, -10.297);
const HALF: Vec2 = Vec2::new(3.6, 2.03);
/// The cinema's two lamps, in the order it makes them: the projector, and the sun through its roof.
const LAMPS: (usize, usize) = (0, 1);

/// Half the width of the carpet in the aisle, and how wide the boards on either side of it are.
const AISLE: f32 = 0.75;
const PLANK: f32 = 0.136;

/// Builds the parts that are there only in the film.
pub fn build(
    scene: &mut Scene,
    boards: StandardMaterial,
    cloth: &cinema::seats::Cloth,
    taken: &[(u32, f32, u32)],
) -> Vec<NodeId> {
    let mut nodes = cinema::seats::whole(scene, taken, cloth);
    let white = StandardMaterial::from_hex(0x444441)
        .with_rim(0.0)
        .with_roughness(0.8);
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    nodes.push(canvas(0.0).spawn(scene, white, "new-screen", origin));
    // The same as on the stage, a little narrower.
    let deep = 8.0 * PLANK;
    let boards = boards
        .with_color_hex(0xa08468)
        .with_uv_scale(0.5, 1.0 / deep)
        .with_uv_offset(0.0, (1.0 - AISLE / deep).fract())
        .with_double_sided(true);
    // Boards under the seats, waxed, where there is bare concrete today.
    let mut floor = Parts::new();
    for side in [-1.0_f32, 1.0] {
        floor.add(
            &sheet(2, 24, |u, v| {
                let (x, z) = (side * (AISLE + 4.9 * u), -4.22 + 12.5 * v);
                let at = Vec3::new(x, cinema::floor_y(z) + 0.007, z);
                (at, [z, x])
            }),
            Mat4::IDENTITY,
        );
    }
    nodes.push(floor.spawn(scene, boards, "new-boards", origin));
    // The joints between them, which run down the house.
    let mut joints = Parts::new();
    for side in [-1.0_f32, 1.0] {
        for plank in 0..36_u8 {
            let x = side * (AISLE + PLANK * f32::from(plank));
            joints.sheet(1, 12, |u, v| {
                let z = -4.22 + 12.5 * v;
                (
                    Vec3::new(x + 0.005 * u, cinema::floor_y(z) + 0.0085, z),
                    [u, v],
                )
            });
        }
    }
    let gap = plain(0x140e0a, 0.9, 0.0).with_double_sided(true);
    nodes.push(joints.spawn(scene, gap, "new-boards-joints", origin));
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
    /// The picture, and the two scenes of it that stay on the screen.
    scenes: TextureId,
    stills: TextureId,
}

/// The number of the first still: the scenes of the picture come before it.
pub const STILLS: u8 = 15;

/// Seconds a scene lasts, and the time at either end of it in which it is dark.
const SCENE: f32 = 6.0;
const CUT: f32 = 0.22;
/// How brightly it shines.
const SHINE: f32 = 0.95;
/// Which scenes of the picture each reel holds, in the order they are run: the one that was never
/// lost, and the three that were.
const REELS: [&[u8]; 4] = [&[0, 1], &[2, 3], &[4, 5], &[6, 7, 8]];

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
        let (sheet, across, down, cell) = if cell < STILLS {
            (self.scenes, 3_u8, 5_u8, cell)
        } else {
            (self.stills, 1, 2, cell - STILLS)
        };
        let (x, y) = (f32::from(cell % across), f32::from(cell / across));
        let size = Vec2::new(1.0 / f32::from(across), 1.0 / f32::from(down));
        let edge = (k.min(1.0 - k) * SCENE / CUT).clamp(0.0, 1.0);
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

/// Light that is only there on a night with a film on: what the screen gives back to the first rows,
/// and a lamp over either side door. Where from, how much and how far.
const GLOWS: [(Vec3, f32, f32); 7] = [
    (Vec3::new(-2.2, 3.0, -7.6), 3.4, 8.0),
    (Vec3::new(2.2, 3.0, -7.6), 3.4, 8.0),
    (Vec3::new(-5.7, 3.5, -4.4), 2.2, 6.0),
    (Vec3::new(5.7, 3.5, -4.4), 2.2, 6.0),
    // In front of the hoist, for whoever holds the reel out there.
    (Vec3::new(-0.3, 2.35, 8.0), 0.9, 4.5),
    // The two lamps in the ceiling under the balcony, onto the backs of the seats.
    (Vec3::new(-3.5, 3.55, 8.6), 3.4, 11.0),
    (Vec3::new(3.5, 3.55, 8.6), 3.4, 11.0),
];

/// Hangs them up, all of them out. Returns the first.
pub fn glows(scene: &mut Scene) -> usize {
    let mut first = usize::MAX;
    for (at, _, far) in GLOWS {
        first = first.min(scene.add_point_light(PointLight::new(at, 0xffe6c4, 0.0, far)));
    }
    first
}

/// Sets them, from the `first`, to how the evening is. The two of the screen flicker with it.
pub fn glow(scene: &mut Scene, first: usize, house: &super::state::House) {
    let film = house.year == Year::Film;
    let frame = (house.time * 12.0).max(0.0) as u32;
    let shines = 0.86 + 0.14 * hash(frame, 17);
    let lamps = scene.point_lights_mut().iter_mut().skip(first);
    for (nth, (lamp, (_, bright, _))) in lamps.zip(GLOWS).enumerate() {
        lamp.intensity = match (film, nth) {
            (false, _) => 0.0,
            (true, 0 | 1) => bright * shines,
            _ => bright,
        };
    }
}

/// The projector's lamp in the film, and as the cinema has it.
const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const WARM: [f32; 3] = [1.0, 0.871, 0.716];
