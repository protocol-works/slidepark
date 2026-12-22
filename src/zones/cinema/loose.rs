//! The cinema's loose things, and the house as the goggles show it.

use relic::prelude::*;

use super::{HW, STAGE_Y, Z_APRON, Z_STAGE_BACK};
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{Effect, EffectKind, Gameplay, Pose3, Trigger};
use crate::interact::things::{self, Stuff};
use crate::zone::{BuildCtx, BuildResult};

/// What there was none of while the house was open.
pub const RUIN: [&str; 19] = [
    "fallen-laths",
    "fallen-timber",
    "fallen-slabs",
    "fallen-ceiling",
    "fallen-bricks",
    "plaster-chunks",
    "seat-dust",
    "seat-rips",
    "seat-stuffing",
    "water-stains",
    "carpet-rot",
    "screen-flaps",
    "ivy",
    "ferns",
    "rubble",
    "stains",
    "cobwebs",
    "cables",
    "coffer-hole",
];

/// Bottles along the edge of the stage with things to throw at them, a bell, and the house as
/// it was with the ceiling still up.
pub fn loose_things(scene: &mut Scene, stuff: &Stuff, fresh: &Fresh, gameplay: &mut Gameplay) {
    let at = |x: f32, y: f32, z: f32, yaw: f32| {
        Pose3::new(Vec3::new(x, y, z), Quat::from_rotation_y(yaw))
    };
    for k in 0..5 {
        let x = -1.1 + 0.42 * k as f32;
        gameplay.items.push(things::bottle(
            scene,
            at(x, STAGE_Y + 0.121, Z_APRON - 0.16, x),
        ));
    }
    gameplay.items.extend([
        things::beach_ball(scene, stuff, [0xb8402f, 0xd8a530], at(0.5, 0.2, -4.7, 0.3)),
        things::bucket(scene, stuff, at(-0.75, 0.13, -5.2, 1.1)),
        things::duck(scene, stuff, 1.6, at(-5.1, 0.072, -5.35, 0.9)),
    ]);
    let wall = Vec3::new(HW - 0.32, 2.3, -5.2);
    let (bell, swings) = things::bell(scene, stuff, wall, Vec3::NEG_X, gameplay.marks.len());
    gameplay.marks.push(bell);
    gameplay.effects.extend(swings);
    for name in RUIN {
        let effects = kit::only(scene, name, Trigger::Now);
        gameplay.effects.extend(effects);
    }
    let change = (Trigger::Now, Trigger::Then);
    let mut effects = as_new(scene, fresh, change, 1.5);
    effects.extend(kit::swap(scene, "screen", change, |own| {
        kit::scrubbed(own, 1.8)
    }));
    gameplay.effects.extend(effects);
}

/// How wide the boards of the stage are.
const PLANK: f32 = 0.145;

/// What the plaster was before it cracked: distemper laid on with a stipple brush, and the coffers of
/// the ceiling with their gilt.
#[derive(Clone, Copy, Debug)]
pub struct Fresh {
    pub plaster: StandardMaterial,
    pub coffer: StandardMaterial,
    /// Waxed boards for the stage.
    pub boards: StandardMaterial,
}

impl Fresh {
    /// Loads it; `ctx` is that of the cinema.
    pub fn load(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Self> {
        let plaster = ctx.material(scene, "fresh", 1.3)?.with_rim(0.0);
        let coffer = ctx.material(scene, "freshcoffer", 1.0)?.with_rim(0.0);
        // Eight planks on the sheet, and one of their edges is where the first joint is.
        let deep = 8.0 * PLANK;
        let boards = ctx
            .material(scene, "newboards", 1.0)?
            .with_uv_scale(0.5, 1.0 / deep)
            .with_uv_offset(0.0, (-(Z_APRON - 0.06) / deep).fract())
            .with_color_hex(0xd6c6b4)
            .with_clearcoat(0.35, 0.35)
            .with_rim(0.0);
        Ok(Self {
            // One feels it more than one sees it.
            plaster: StandardMaterial {
                normal_scale: 0.3,
                ..plaster
            },
            coffer: StandardMaterial {
                normal_scale: 0.8,
                ..coffer
            },
            boards: StandardMaterial {
                normal_scale: 0.4,
                ..boards
            },
        })
    }
}

/// The house as it was when the first bathers came through its wall: plaster whole and painted,
/// the carpet swept, every lamp lit.
pub fn as_new(
    scene: &mut Scene,
    fresh: &Fresh,
    change: (Trigger, Trigger),
    wood: f32,
) -> Vec<Effect> {
    let mut effects = Vec::new();
    for (name, hex) in [
        ("walls", 0xd59a86_u32),
        ("ceiling-beams", 0xeddcba),
        ("balcony", 0xe4b59c),
        ("proscenium", 0xeddcba),
        ("sunburst-back", 0xd59a86),
        ("exit-reveal", 0xeddcba),
        ("wall-panels", 0x8fb3a6),
        ("bay-brick", 0x8fb3a6),
        ("bay-lath", 0x8fb3a6),
    ] {
        let paint = fresh.plaster.with_color_hex(hex);
        effects.extend(kit::swap(scene, name, change, |_| paint));
    }
    effects.extend(kit::swap(scene, "coffers", change, |_| fresh.coffer));
    for (name, by) in [
        ("floor", 1.7),
        ("carpet", 1.9),
        ("stage-front", wood),
        ("dado", wood),
    ] {
        effects.extend(kit::swap(scene, name, change, |own| kit::scrubbed(own, by)));
    }
    effects.extend(kit::swap(scene, "stage", change, |_| fresh.boards));
    let joints = plank_joints(scene);
    effects.push(Effect::new(change.1, 0.0, EffectKind::Show(joints)));
    // The tubes' lengths dim with depth, which the fresh colour keeps.
    for (name, hex) in [("teal-slide", 0x2c9a92_u32), ("coral-slide", 0xd9694a)] {
        effects.extend(kit::swap(scene, name, change, |own| {
            let light = own.color.iter().sum::<f32>() / 3.0;
            kit::scrubbed(kit::repainted(own, hex, 0.3), light * 2.4)
        }));
    }
    for (dead, lit) in [("sconce-dead", "sconce-lit"), ("aisle-dead", "aisle-lit")] {
        let glow = kit::find(scene, lit)
            .first()
            .and_then(|node| scene.meshes().iter().find(|m| m.node == *node))
            .map(|m| m.material);
        if let Some(glow) = glow {
            effects.extend(kit::swap(scene, dead, change, |_| glow));
        }
    }
    effects
}

/// The joints between the new boards of the stage, which run across it: long ones every plank, and
/// a butt joint in each, staggered.
fn plank_joints(scene: &mut Scene) -> NodeId {
    let mut joints = Parts::new();
    let y = STAGE_Y + 0.0006;
    let rows = ((Z_APRON - Z_STAGE_BACK) / PLANK) as usize;
    for row in 0..rows {
        let z = Z_APRON - 0.06 - PLANK * row as f32;
        joints.cuboid(
            Vec3::new(2.0 * HW, 0.001, 0.005),
            Vec3::new(0.0, y, z),
            Quat::IDENTITY,
        );
        let start = -HW + (row * 7 % 12) as f32 * 0.3;
        for k in 0..4 {
            let x = start + 3.6 * k as f32;
            if x.abs() < HW - 0.05 {
                let at = Vec3::new(x, y, z - PLANK * 0.5);
                joints.cuboid(Vec3::new(0.004, 0.001, PLANK), at, Quat::IDENTITY);
            }
        }
    }
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let node = joints.spawn(
        scene,
        kit::plain(0x2a1a0e, 0.9, 0.0),
        "stage-joints",
        origin,
    );
    things::unshadowed(scene, node)
}
