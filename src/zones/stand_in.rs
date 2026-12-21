//! A plain room to stand in for one that is still being built: four walls, a slide in, a slide out.

use relic::prelude::*;

use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::script::Step;
use crate::zone::{
    BakeSpec, BuildCtx, BuildResult, Chute, Collider, Exit, Gate, Pose, Zone, blank_scene,
};

/// A room `size` metres wide, high and deep around the origin, with its floor at `y = 0`. The way in
/// is through the wall at `+Z` and the way out through the one at `-Z`.
pub fn room(ctx: &mut BuildCtx<'_>, size: Vec3) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x000000);
    let plaster = ctx
        .assets
        .material(&mut scene, "cinema", "concrete", 2.2)?
        .with_rim(0.0);
    let half = size * 0.5;
    let mut shell = Parts::new();
    let mut colliders = Vec::new();
    let mut slab = |at: Vec3, size: Vec3| {
        shell.cuboid(size, at, Quat::IDENTITY);
        colliders.push(Collider::cuboid(at, size));
    };
    let thick = 0.4;
    slab(
        Vec3::new(0.0, -thick * 0.5, 0.0),
        Vec3::new(size.x, thick, size.z),
    );
    slab(
        Vec3::new(0.0, size.y + thick * 0.5, 0.0),
        Vec3::new(size.x, thick, size.z),
    );
    for side in [-1.0_f32, 1.0] {
        let wall = half.x + thick * 0.5;
        slab(
            Vec3::new(side * wall, half.y, 0.0),
            Vec3::new(thick, size.y, size.z),
        );
    }
    // A round hole is more than a stand-in needs: the end walls leave a square one for the slide.
    let (hole, sill) = (1.8, 0.1);
    for side in [-1.0_f32, 1.0] {
        let z = side * (half.z + thick * 0.5);
        let wing = (size.x - hole) * 0.5;
        for flank in [-1.0_f32, 1.0] {
            slab(
                Vec3::new(flank * (hole + wing) * 0.5, half.y, z),
                Vec3::new(wing, size.y, thick),
            );
        }
        let over = size.y - hole - sill;
        slab(
            Vec3::new(0.0, sill + hole + over * 0.5, z),
            Vec3::new(hole, over, thick),
        );
        slab(Vec3::new(0.0, sill * 0.5, z), Vec3::new(hole, sill, thick));
    }
    shell.spawn(
        &mut scene,
        plaster,
        "shell",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    );
    let mouth = Vec3::new(0.0, 1.0, -half.z);
    let lip = Vec3::new(0.0, 1.1, half.z);
    let arrival = Pose::facing(Vec3::new(0.0, 0.0, half.z - 2.4), Vec3::NEG_Z * half.z);
    let exit = Exit::new(mouth, Vec3::NEG_Z, 0.0);
    let mut zone = Zone::new(scene, arrival, exit);
    zone.colliders = colliders;
    zone.ways_out = vec![Gate::Chute(Chute::new(vec![mouth, mouth - Vec3::Z * 2.0]))];
    zone.way_in = Some(Gate::Chute(Chute::new(vec![lip + Vec3::Z * 2.0, lip])));
    zone.baked.rects.push(
        RectAreaLight::new(
            Vec3::Y * (size.y - 0.3),
            0xfff1dc,
            3.0,
            size.x * 0.5,
            size.z * 0.5,
        )
        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    );
    zone.bake = BakeSpec::default().with_texels_per_unit(4.0).with_volume(
        Vec3::new(-half.x + 0.4, 0.4, -half.z + 0.4),
        Vec3::new(half.x - 0.4, size.y - 0.4, half.z - 0.4),
    );
    zone.script = vec![
        Step::Wait(0.4),
        Step::Shot("arrival"),
        Step::WalkTo(exit.trigger_center),
    ];
    Ok(zone)
}
