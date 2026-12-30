//! What the ride and the station it goes to have in common: the sky over the cloud, the landing beside
//! the rails and tram 14 itself. Terminus is built from the same pieces, so that whoever gets off steps
//! into the place they have seen through the window.

use relic::prelude::*;

use super::landing::{HIGH, Stage, lamp};
use super::line;
use super::sky::{DOME_WGSL, TOP_WGSL, sheet};
use crate::links::hill::{self, GOLDEN};
use crate::links::tram;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zone::{Animator, BuildCtx, BuildResult};

/// How high the setts are over the rails. In Terminus they are at the height `0.0`.
pub(crate) const RAILS: f32 = -HIGH;
/// How bright the last of the night is, as at the end of the ride.
const LATE: f32 = 0.70;

/// The sky over the cloud and the cloud under it.
pub(crate) struct Heavens {
    dome: NodeId,
    top: NodeId,
    /// By what angle the station is turned against the hill, and where the last light is there.
    turned: f32,
    west: Vec3,
    /// Where the station is.
    place: Transform,
}

impl Heavens {
    /// Hangs them in `scene`, in which the tram stands facing `-Z`, with the light there is.
    pub(crate) fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        Self::placed(scene, ctx, Transform::default())
    }

    /// Where the last light is for a station at `place`.
    pub(crate) fn west_from(place: Transform) -> Vec3 {
        let (_, way) = line::car(1.0);
        place.rotation * Quat::from_rotation_y(-(-way.x).atan2(-way.z)) * GOLDEN.sun_dir
    }

    /// The same round a station that is at `place`, turned about the vertical.
    pub(crate) fn placed(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        place: Transform,
    ) -> BuildResult<Self> {
        hill::add_light(scene, ctx, &GOLDEN)?;
        let (_, way) = line::car(1.0);
        let on = place.rotation * Vec3::NEG_Z;
        let turned = (-way.x).atan2(-way.z) - (-on.x).atan2(-on.z);
        let west = Self::west_from(place);
        let far = |mesh: Mesh, name: &str| {
            mesh.with_name(name)
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false)
        };
        let sun = GOLDEN.sun_dir;
        let sky = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{DOME_WGSL}"))
            .with_uniform(0, [sun.x, sun.y, sun.z, 0.0])
            .with_depth_write(false)
            .with_double_sided(true);
        let ball = Mesh::from_shader(SphereGeometry::new(640.0, 32), sky);
        let dome = scene.add(far(ball, "sky-dome"));
        let cloud = ShaderMaterial::new(format!("{MODULE_WGSL}{COMMON_WGSL}{TOP_WGSL}"))
            .with_double_sided(true);
        let cloud = Mesh::from_shader(Geometry::custom(sheet()), cloud);
        let top = scene.add(far(cloud, "late-cloud"));
        Ok(Self {
            dome,
            top,
            turned,
            west,
            place,
        })
    }

    /// Shows the cloud under it, or not.
    pub(crate) fn cloud(&self, scene: &mut Scene, there: bool) {
        scene.set_visible(self.top, there);
    }

    /// Which way the last light is.
    pub(crate) fn west(&self) -> Vec3 {
        self.west
    }

    /// Makes it as late as `night` says: `1.0` is when the tram gets there, less is nearer to morning.
    /// `lamps` is how much light the station throws on the cloud.
    pub(crate) fn show(&self, scene: &mut Scene, night: f32, lamps: f32, time: f32) {
        if let Some(shader) = scene.shader_mut(self.dome) {
            shader.uniforms[4] = [0.0, 1.0, night, time];
            shader.uniforms[5] = [0.0, LATE, 0.0, self.turned];
        }
        if let Some(shader) = scene.shader_mut(self.top) {
            let at = self.place.position;
            shader.uniforms[0] = [at.x, at.y + RAILS, at.z, night];
            let last = self.west.with_y(0.10).normalize();
            shader.uniforms[1] = last.extend(LATE).to_array();
            let glow = at + self.place.rotation * Vec3::new(-10.0, 3.0, 4.0);
            shader.uniforms[2] = glow.extend(lamps).to_array();
        }
        let mix = |dusk: [f32; 3], night_: [f32; 3]| {
            Vec3::from(dusk).lerp(Vec3::from(night_), night).to_array()
        };
        let light = &mut scene.directional_light;
        light.color = mix([1.0, 0.42, 0.30], [0.42, 0.50, 1.0]);
        light.intensity = 1.5 * (1.0 - night) + 0.16 * night;
        light.direction = self.west.with_y(0.13 + 0.37 * night).normalize();
        if let Some(sky) = &mut scene.hemisphere_light {
            sky.sky_color = mix([0.40, 0.26, 0.52], [0.10, 0.12, 0.30]);
            sky.ground_color = mix([0.42, 0.20, 0.24], [0.07, 0.06, 0.13]);
            sky.intensity = GOLDEN.hemisphere.2 * (1.0 - night * (1.0 - 0.8 * LATE));
        }
        scene.environment_intensity =
            GOLDEN.environment * 0.38 * (1.0 - 0.72 * night) * (1.0 - 0.3 * night * (1.0 - LATE));
        if let Some(fog) = &mut scene.fog {
            fog.color = mix([0.21, 0.12, 0.23], [0.016, 0.014, 0.040]);
        }
    }
}

/// The landing where tram 14 stands facing `-Z` over the origin, its setts at the height `0.0`.
pub(crate) struct Quay(Stage);

impl Quay {
    /// Builds it, with its lantern lit. Returns the index of that light as well.
    pub(crate) fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<(Self, usize)> {
        let stage = Stage::new(scene, ctx, Transform::from_xyz(0.0, RAILS, 0.0))?;
        let light = scene.add_point_light(lamp(stage.flame));
        Ok((Self(stage), light))
    }

    /// Where its flame is.
    pub(crate) fn flame(&self) -> Vec3 {
        self.0.flame
    }

    /// Turns the glow round the flame to `eye`, as bright as it `burns`.
    pub(crate) fn show(&self, scene: &mut Scene, burns: f32, eye: Vec3) {
        self.0.face(scene, burns, eye);
    }
}

/// Tram 14 at a stand in the middle of the origin, its rails at [`RAILS`], without its trolley pole.
/// Returns what lets its lamps burn and its straps hang.
pub(crate) fn tram(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Animator> {
    let first = scene.meshes().len();
    let (car, sway) = tram::add_moving_car(scene, ctx, &GOLDEN, tram::Duty::AtTheStand)?;
    if let Some(place) = scene.transform_mut(car) {
        place.position = Vec3::new(tram::SEAT, RAILS, 0.0);
    }
    // Dirt on the panes glows against the sun, and there is none.
    let panes: Vec<NodeId> = scene.meshes()[first..]
        .iter()
        .filter(|mesh| mesh.shader.is_some())
        .map(|mesh| mesh.node)
        .collect();
    for pane in panes {
        if let Some(shader) = scene.shader_mut(pane) {
            for (slot, left) in [(1, 0.0), (2, 0.1), (3, 0.1), (4, 0.1), (5, 0.1)] {
                let [r, g, b, a] = shader.uniforms[slot];
                shader.uniforms[slot] = [r * left, g * left, b * left, a];
            }
        }
    }
    Ok(sway)
}

/// The door one gets off the tram by, walked through on the way out.
pub(crate) fn door() -> crate::zone::Door {
    let door = tram::boarding_door();
    let sill = door.sill + Vec3::new(tram::SEAT, RAILS, 0.0);
    crate::zone::Door::new(sill, -door.through)
}

/// The look of the ride at its end.
pub(crate) fn look() -> PostProcessConfig {
    let mut post = hill::outdoor_look(1.06, 1.0);
    post.ssao.enabled = true;
    post.ssao.radius = 0.4;
    post
}
