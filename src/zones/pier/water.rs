//! The sea itself: one level sheet over the whole hall that rises and falls.

use relic::prelude::*;

use super::plan::{BACK, FRONT, HALL, LAMP};
use super::state::{Pier, Sea, ran};
use crate::assets::TexKind;
use crate::interact::kit::{Parts, plain};
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

const SEA_WGSL: &str = include_str!("sea.wgsl");

/// Lays the sheet down.
pub fn build(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<NodeId> {
    let sky = ctx.texture(scene, "sky_albedo.jpg", TexKind::Color)?;
    let mut sheet = Parts::new();
    sheet.sheet(76, 144, |a, b| {
        let (x, z) = (-HALL + 2.0 * HALL * a, FRONT + (BACK - FRONT) * b);
        (Vec3::new(x, 0.0, z), [a, b])
    });
    let shader = ShaderMaterial::new([COMMON_WGSL, SEA_WGSL].concat())
        .with_texture(0, sky)
        .transparent()
        .with_double_sided(true);
    Ok(scene.add(
        Mesh::new(Geometry::custom(sheet.mesh()), plain(0x0f3b40, 0.1, 0.0))
            .with_shader(shader)
            .with_name("sea")
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_frustum_culled(false),
    ))
}

/// Tells it what there is to know. `moon` is where the moon shines and how much, `lights` how bright
/// the canvas, the hall and the lighthouse are and how hard the lamp over the set.
pub fn draw(
    scene: &mut Scene,
    sea: NodeId,
    pier: &Pier,
    film: bool,
    moon: (Vec3, f32),
    lights: [f32; 4],
) {
    if let Some(mut node) = scene.node_mut_by_id(sea) {
        node.set_visible(film);
    }
    let Some(shader) = scene.shader_mut(sea) else {
        return;
    };
    let (from, film) = match pier.sea {
        Sea::Painted => (Vec3::ZERO, 0.0),
        Sea::Flood(from, t) => (from, ran(t)),
        Sea::Real(_) => (Vec3::ZERO, 60.0),
    };
    shader.uniforms[0] = [pier.tide.level, pier.time, pier.front(), film];
    shader.uniforms[4] = [moon.0.x, moon.0.y, moon.0.z, moon.1];
    shader.uniforms[5] = [LAMP.x, LAMP.y, LAMP.z, pier.light()];
    shader.uniforms[6] = [pier.aim.x, pier.aim.y, pier.aim.z, pier.wind.blows];
    let open = f32::from(u8::from(pier.through()));
    shader.uniforms[7] = [
        pier.thunder.rain(),
        pier.thunder.glow(),
        open,
        pier.tide.speed,
    ];
    let boat = pier.ferry.deck(0.0);
    let there = f32::from(u8::from(pier.ferry.afloat()));
    shader.uniforms[8] = [boat.x, boat.z, there, lights[3]];
    shader.uniforms[9] = [
        lights[0],
        lights[1],
        lights[2],
        pier.flush().map_or(0.0, |l| l.strength),
    ];
    for (slot, gave) in shader.uniforms[1..].iter_mut().zip(pier.tinted()) {
        *slot = gave.map_or([0.0; 4], |(at, far, much)| [at.x, at.z, far, much]);
    }
    let (raft, afloat) = pier.raft(1);
    shader.uniforms[10] = [from.x, from.z, raft.x, raft.z];
    shader.uniforms[11] = [afloat, pier.splash.1, pier.splash.0.x, pier.splash.0.z];
    let (from, way) = pier.led;
    shader.uniforms[12] = [from.x, from.y, way.x, way.y];
}
