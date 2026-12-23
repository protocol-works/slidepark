//! What the rides of the last lap are built of outside their tubes: iron hoops, lit glass and gilt.

use relic::prelude::*;

use super::super::rail::Rail;
use crate::interact::kit::Parts;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::deep_sky::looks::unseen;
pub use crate::zones::deep_sky::looks::whale::bones::horn;

/// A node that goes with the rider, by which what is round a ride knows where that is.
pub const RIDER: &str = "rider";

/// Glass with light in it: brightest where one looks into the middle of it, its colour at the rim.
/// Uniform 0 = its colour and how bright it is, 1 = (a place along the ride where a swell of light is,
/// how wide that is, how much brighter it is there). `uv` is not used: glass has no grain.
const GLASS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let view = away / max(far, 0.01);
    let round = abs(dot(normalize(in.world_normal), view));
    let tint = model.custom[0].rgb;
    let swell = 1.0 + model.custom[1].x;
    let core = pow(round, 5.0);
    let rim = pow(1.0 - round, 3.0);
    var c = tint * (0.30 + 1.10 * round) + mix(tint, vec3<f32>(1.0), 0.72) * core * 1.25 + tint * rim * 0.35;
    c *= model.custom[0].w * swell;
    // The air, or the water, takes a little of it.
    return vec4<f32>(c * exp(-far * 0.012), 1.0);
}
"#;

/// Lit glass of `colour`, `bright` times as bright as a tube of neon.
pub fn glass(colour: [f32; 3], bright: f32) -> ShaderMaterial {
    let [r, g, b] = colour;
    ShaderMaterial::from_fragment(GLASS_WGSL).with_uniform(0, [r, g, b, bright])
}

/// Adds `parts` as lit glass.
pub fn add_glass(scene: &mut Scene, parts: Parts, look: ShaderMaterial, name: &str) -> NodeId {
    scene.add(unseen(Geometry::custom(parts.mesh()), look, name).with_frustum_culled(true))
}

/// The metals: black iron and old gilt.
pub struct Metals {
    pub iron: StandardMaterial,
    pub gilt: StandardMaterial,
}

impl Metals {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let iron = (ctx.assets.material(scene, "links", "rust_steel", 1.0)?)
            .with_color_hex(0x59606e)
            .with_metallic(0.55)
            .with_rim(0.0);
        let gilt = (ctx.assets.material(scene, "links", "tram_brass", 1.0)?)
            .with_metallic(0.92)
            .with_roughness(0.42)
            .with_rim(0.0);
        Ok(Self { iron, gilt })
    }
}

/// The frame of a hoop round the trough at `s` metres: its middle, `lift` over the ride, and the two
/// ways across it.
pub fn round(rail: &Rail, s: f32, lift: f32) -> (Vec3, Vec3, Vec3) {
    let (_, right, up) = rail.level_frame(s);
    (rail.position(s) + up * lift, right, up)
}
