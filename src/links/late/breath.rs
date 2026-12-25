//! One breath of darkness, in which the ride takes over from the shed: whatever gives light in and round the car goes
//! down to nearly nothing just before that, and comes up again after it. Both scenes hold their own lights back with
//! this and by the same curve, so that the picture before the change and the one after it are equally dark, and still.
//!
//! It only turns down what is there: the lamps, the baked light, what glows, and in the shaders of the two nights
//! [`SHUT`], which each of them takes off what it draws.

use relic::prelude::*;

use super::night::JOINS;
use crate::links::meshkit::smooth;

/// How long it takes to get dark, and as long to get light again, in seconds.
const LASTS: f32 = 1.0;
/// What is left at the darkest. Not nothing, so that what has been turned down is told from what is out.
const LEFT: f32 = 2e-4;
/// How much of its light a shader keeps to itself: 0 unless told otherwise, 1 is all of it.
const SHUT: (usize, usize) = (15, 3);

/// How much of the light there is `off` seconds from the change, before it or after it.
pub(crate) fn light(off: f32) -> f32 {
    let k = smooth(0.0, LASTS, off.abs());
    // The eye takes half of the light for three quarters of it: so it falls evenly for that.
    LEFT + (1.0 - LEFT) * k * k
}

/// The same after `ride` seconds of the ride.
pub(super) fn after(ride: f32) -> f32 {
    light(ride - JOINS)
}

/// A number that somebody else may set in any frame, or once for all.
#[derive(Clone, Copy, Debug)]
struct Held {
    /// What it is when nothing is held back, and what it was last turned down to.
    own: f32,
    gave: f32,
}

impl Held {
    const NEW: Self = Self { own: 0.0, gave: f32::NAN };

    /// Leaves `k` of `value`, which is its own again if somebody has set it since.
    fn hold(&mut self, value: &mut f32, k: f32) {
        if *value != self.gave {
            self.own = *value;
        }
        *value = self.own * k;
        self.gave = *value;
    }
}

/// The lights of a scene.
pub(crate) struct Breath {
    /// Meshes and what they glow with, and their baked light.
    meshes: Vec<(NodeId, [Held; 2])>,
    rows: Vec<(NodeId, Held)>,
    lines: Vec<(NodeId, Held)>,
    shaders: Vec<NodeId>,
    points: Vec<Held>,
    spots: Vec<Held>,
    suns: Vec<Held>,
    /// The sun, the light from all round, and the haze and the ground behind everything.
    round: [Held; 8],
    behind: [Held; 6],
    /// Whether anything is held back.
    held: bool,
}

impl Breath {
    /// Of everything that is in `scene` by now.
    pub(crate) fn of(scene: &Scene) -> Self {
        let plain = scene.meshes().iter().filter(|mesh| mesh.shader.is_none());
        Self {
            meshes: plain.map(|mesh| (mesh.node, [Held::NEW; 2])).collect(),
            rows: scene.instanced_meshes().iter().map(|row| (row.node, Held::NEW)).collect(),
            lines: scene.lines().iter().map(|line| (line.node, Held::NEW)).collect(),
            shaders: (scene.meshes().iter()).filter(|mesh| mesh.shader.is_some()).map(|mesh| mesh.node).collect(),
            points: vec![Held::NEW; scene.point_lights().len()],
            spots: vec![Held::NEW; scene.spot_lights().len()],
            suns: vec![Held::NEW; scene.extra_directional_lights().len()],
            round: [Held::NEW; 8],
            behind: [Held::NEW; 6],
            held: false,
        }
    }

    /// Leaves `k` of all of it. This comes last in a frame, after whatever else sets a light.
    pub(crate) fn hold(&mut self, scene: &mut Scene, k: f32) {
        if k >= 1.0 && !self.held {
            return;
        }
        for (node, [glow, baked]) in &mut self.meshes {
            if let Some(mesh) = scene.mesh_mut(*node) {
                glow.hold(&mut mesh.material.emissive, k);
                if let Some(map) = &mut mesh.lightmap {
                    baked.hold(&mut map.intensity, k);
                }
            }
        }
        for (node, glow) in &mut self.rows {
            if let Some(row) = scene.instanced_mesh_mut(*node) {
                glow.hold(&mut row.material.emissive, k);
            }
        }
        for (node, glow) in &mut self.lines {
            if let Some(line) = scene.lines_mut(*node) {
                glow.hold(&mut line.emissive, k);
            }
        }
        for node in &self.shaders {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[SHUT.0][SHUT.1] = 1.0 - k;
            }
        }
        for (held, lamp) in self.points.iter_mut().zip(scene.point_lights_mut()) {
            held.hold(&mut lamp.intensity, k);
        }
        for (held, lamp) in self.spots.iter_mut().zip(scene.spot_lights_mut()) {
            held.hold(&mut lamp.intensity, k);
        }
        for (held, sun) in self.suns.iter_mut().zip(scene.extra_directional_lights_mut()) {
            held.hold(&mut sun.intensity, k);
        }
        let [sun, all, fill, sky, ambient, dome, volume, hemisphere] = &mut self.round;
        sun.hold(&mut scene.directional_light.intensity, k);
        all.hold(&mut scene.environment_intensity, k);
        fill.hold(&mut scene.studio_fill_intensity, k);
        ambient.hold(&mut scene.ambient_light.intensity, k);
        if let Some(there) = &mut scene.environment {
            sky.hold(&mut there.background_intensity, k);
            dome.hold(&mut there.intensity, k);
        }
        if let Some(there) = &mut scene.irradiance_volume {
            volume.hold(&mut there.intensity, k);
        }
        if let Some(there) = &mut scene.hemisphere_light {
            hemisphere.hold(&mut there.intensity, k);
        }
        let haze = scene.fog.iter_mut().flat_map(|fog| &mut fog.color);
        for (held, value) in self.behind.iter_mut().zip(scene.background.iter_mut().chain(haze)) {
            held.hold(value, k);
        }
        self.held = k < 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It goes down once and comes up once, evenly on both sides, and at the change it is dark and stands still.
    #[test]
    fn it_is_one_breath() {
        const TICK: f32 = 1.0 / 60.0;
        assert!(light(0.0) <= LEFT && light(TICK) < 1e-3 && light(LASTS) == 1.0 && light(-9.0) == 1.0);
        for tick in 0..90 {
            let off = tick as f32 * TICK;
            assert_eq!(light(off), light(-off));
            assert!(light(off + TICK) >= light(off));
            // As bright as it looks, it changes by no more than a twentieth in a frame.
            let seen = |off: f32| light(off).powf(1.0 / 2.2);
            assert!(seen(off + TICK) - seen(off) < 0.05, "{off}");
        }
    }

    /// Whatever is set in every frame, and whatever was set once, is itself again afterwards.
    #[test]
    fn everything_comes_back() {
        let mut scene = Scene::new();
        let node = scene.add(Mesh::new(BoxGeometry::new(1.0, 1.0, 1.0), StandardMaterial::default().with_emissive(3.0)));
        scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffffff, 1.0, 5.0));
        let around = scene.environment_intensity;
        let mut breath = Breath::of(&scene);
        for tick in -80..=80 {
            let off = tick as f32 / 60.0;
            let own = 2.0 + off;
            scene.point_lights_mut()[0].intensity = own;
            breath.hold(&mut scene, light(off));
            let glow = scene.material_mut(node).expect("it is there").emissive;
            assert!((scene.point_lights()[0].intensity - own * light(off)).abs() < 1e-5);
            assert!((glow - 3.0 * light(off)).abs() < 1e-5);
        }
        assert_eq!(scene.environment_intensity, around);
        assert!(!breath.held);
    }
}
