//! What polished things reflect in the light of 1936: the lit room itself as an environment map,
//! seen from its middle, with a small bright disc for each lamp that is baked. A baked lamp lights
//! the walls but puts no highlight on brass or varnish; the map does, and costs one read more.
//!
//! The engine lights everything evenly with its environment as well, dark corners and all. That
//! share is taken out of the bake again ([`Mirror::take_from`]), so only the reflections are left.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use relic::core::bake::{
    RUNTIME_DIRECT_LIGHT_SCALE, RUNTIME_DIRECTIONAL_TINT, RUNTIME_EMISSIVE_SCALE,
};
use relic::core::color::srgb_channel_to_linear;
use relic::core::{BakeSettings, Ray, RayHit, bake_lightmaps};
use relic::prelude::*;

use super::BakedLight;

const WIDTH: u32 = 256;
const HEIGHT: u32 = 128;
/// How much of the room's own light its picture has. The bake gives up as much of it as the map
/// adds, which in a dark corner is more than there is: so less than all.
const ROOM: f32 = 0.3;
/// What the brightest lamp adds to a surface that faces it, and how bright a lamp must shine at the
/// middle of the room to add half of that.
const LAMP: f32 = 0.25;
const HALF: f32 = 1.2;
/// How bright a lamp is in the map at most. Polished brass is white with it, and brighter ones
/// glitter on every grain of a painted thing.
const SHINE: f32 = 12.0;
/// Half the angle a lamp fills in the map at most, and at least: about a pixel.
const DISC: f32 = 0.065;
const DOT: f32 = 0.026;
/// Which part of a room is dark. The even light of the map falls on every bump of a wall from the
/// side of the lamps, whether they reach that wall or not, and only the share of a flat wall is taken
/// out again. Where that is more than the wall has, its plaster looks like crumpled foil. So all lamps
/// together add no more than the brightest place of the dark part has.
const DARK: f32 = 0.25;

/// The reflections of a room, and the even light that comes with them.
pub(super) struct Mirror {
    pub(super) map: EnvironmentMap,
    even: [Vec3; 9],
}

impl Mirror {
    pub(super) fn new(map: EnvironmentMap) -> Self {
        let even = harmonics(&map);
        Self { map, even }
    }

    /// The room `scene`, which wears the lightmap `light`, with the lamps of `lit`.
    pub(super) fn of(scene: &Scene, lit: &Scene, light: &BakedLight) -> Self {
        let from = (Vec3::from(light.volume_min) + Vec3::from(light.volume_max)) * 0.5;
        let lamps = discs(lit, from);
        let caster = lit.raycaster();
        let mut shapes = HashMap::new();
        let mut seen = Vec::with_capacity((WIDTH * HEIGHT) as usize);
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let hit = caster.cast(&Ray::new(from, direction(x, y)));
                let wall = hit.and_then(|hit| colour(scene, lit, light, &hit, &mut shapes));
                seen.push(wall.unwrap_or(Vec3::ZERO));
            }
        }
        let texels = super::film::decode(light)
            .into_iter()
            .map(|t| t.iter().sum::<f32>() / 3.0);
        Self::with_lamps(&seen, &lamps, dark(texels.collect()))
    }

    /// The room that is `seen` with its `lamps` in it, which together give no more even light than
    /// `most`.
    fn with_lamps(seen: &[Vec3], lamps: &[(Vec3, Vec3)], most: f32) -> Self {
        let all: f32 = (lamps.iter())
            .map(|(_, bright)| bright.max_element() * DISC * DISC)
            .sum();
        // As bright as they are, but smaller: what is polished shines as before.
        let share = (most / all.max(1e-6)).min(1.0);
        let disc = (DISC * share.sqrt()).max(DOT);
        let left = (share * DISC * DISC / (disc * disc)).min(1.0);
        let mut pixels = Vec::with_capacity(seen.len());
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let dir = direction(x, y);
                let shine: Vec3 = (lamps.iter())
                    .map(|(at, bright)| {
                        let off = dir.angle_between(*at) / disc;
                        *bright * left * (-off * off).exp()
                    })
                    .sum();
                let wall = seen
                    .get((y * WIDTH + x) as usize)
                    .copied()
                    .unwrap_or(Vec3::ZERO);
                pixels.push((wall * ROOM + shine).to_array());
            }
        }
        Self::new(EnvironmentMap::from_rgb_f32(WIDTH, HEIGHT, pixels))
    }

    /// The even light on a surface that faces `n`, in the units of a lightmap.
    pub(super) fn on(&self, n: Vec3) -> Vec3 {
        let shape = basis(n);
        let sum: Vec3 = (self.even.iter().zip(shape)).map(|(c, s)| *c * s).sum();
        sum.max(Vec3::ZERO)
    }

    /// The even light on all sides together, all three colours of it.
    pub(super) fn mean(&self) -> f32 {
        self.even[0].element_sum()
    }

    /// The even light on each texel of the room `lit`, laid out by `settings`.
    pub(super) fn over(&self, lit: &Scene, settings: &BakeSettings) -> Vec<Vec3> {
        let ways = facing(lit, settings).into_iter();
        ways.map(|n| if n == Vec3::ZERO { n } else { self.on(n) })
            .collect()
    }

    /// Takes the even light out of the `texels` of the room `lit`, laid out by `settings`, and out
    /// of its `probes`.
    pub(super) fn take_from(
        &self,
        lit: &Scene,
        settings: &BakeSettings,
        texels: &mut [[f32; 3]],
        probes: &mut [[[f32; 3]; 6]],
    ) {
        for (texel, n) in texels.iter_mut().zip(facing(lit, settings)) {
            if n != Vec3::ZERO {
                self.less(texel, n);
            }
        }
        for probe in probes {
            self.take_from_probe(probe);
        }
    }

    /// The same for one probe.
    pub(super) fn take_from_probe(&self, faces: &mut [[f32; 3]; 6]) {
        let ways = [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z];
        for (value, n) in faces.iter_mut().zip(ways) {
            self.less(value, n);
        }
    }

    /// Takes the even light on a surface that faces `n` out of `value`.
    fn less(&self, value: &mut [f32; 3], n: Vec3) {
        *value = (Vec3::from(*value) - self.on(n)).max(Vec3::ZERO).to_array();
    }
}

/// The middle of the pixel at `x` and `y`, as the engine reads the map.
fn direction(x: u32, y: u32) -> Vec3 {
    let turn = ((x as f32 + 0.5) / WIDTH as f32 - 0.5) * TAU;
    let (across, up) = ((y as f32 + 0.5) / HEIGHT as f32 * PI).sin_cos();
    Vec3::new(across * turn.cos(), up, across * turn.sin())
}

/// How bright the dark part of a room is whose lightmap has these `texels`: see [`DARK`].
fn dark(mut texels: Vec<f32>) -> f32 {
    // Where no wall is laid out there is nothing.
    texels.retain(|light| *light > 1e-4);
    texels.sort_by(f32::total_cmp);
    let at = (texels.len() as f32 * DARK) as usize;
    texels.get(at).copied().unwrap_or(0.0)
}

/// Where the lamps of `lit` are, seen from `from`, and how bright.
fn discs(lit: &Scene, from: Vec3) -> Vec<(Vec3, Vec3)> {
    let spots = (lit.spot_lights().iter()).map(|l| (l.position, l.color, l.intensity, l.range));
    let points = (lit.point_lights().iter()).map(|l| (l.position, l.color, l.intensity, l.range));
    spots
        .chain(points)
        .filter(|(_, _, intensity, _)| *intensity > 0.0)
        .map(|(at, color, intensity, _)| {
            let there = at - from;
            let light =
                intensity * RUNTIME_DIRECT_LIGHT_SCALE / PI / there.length_squared().max(1.0);
            // A disc with soft edges is as large as one of its half angle with hard ones.
            let adds = LAMP * light / (light + HALF);
            let bright = Vec3::from(color) * (adds / (DISC * DISC)).min(SHINE);
            (there.normalize_or(Vec3::Y), bright)
        })
        .collect()
}

/// The shape of a mesh, looked up once.
type Shapes = HashMap<NodeId, MeshData>;

/// What `hit` looks like: its colour in the light that is baked on it.
fn colour(
    scene: &Scene,
    lit: &Scene,
    light: &BakedLight,
    hit: &RayHit,
    shapes: &mut Shapes,
) -> Option<Vec3> {
    let entry = scene.meshes().iter().find(|m| m.node == hit.tag)?;
    // What is only there today throws no shadow in the scene of 1936.
    if entry.material.is_transparent() || entry.lightmap.is_none() {
        return None;
    }
    let material = &entry.material;
    let picture = (material.albedo_map.and_then(|id| lit.texture(id))).map_or(Vec3::ONE, |map| {
        let uv = hit.uv * Vec2::from(material.uv_scale) + Vec2::from(material.uv_offset);
        texel(map.rgba(), map.width(), map.height(), uv)
    });
    let shape = (shapes.entry(hit.tag)).or_insert_with(|| entry.geometry.to_mesh_data());
    let corner = |k: usize| {
        shape
            .indices
            .get(hit.face_index? * 3 + k)
            .map(|i| usize::from(*i))
    };
    let corners = [corner(0)?, corner(1)?, corner(2)?];
    let world = scene.world_matrix(entry.node);
    let [a, b, c] = corners.map(|i| world.transform_point3(Vec3::from(shape.vertices[i].pos)));
    let across = (b - a).cross(c - a);
    let area = across.length_squared().max(1e-12);
    let (v, w) = (
        (hit.point - a).cross(c - a).dot(across) / area,
        (b - a).cross(hit.point - a).dot(across) / area,
    );
    let uvs = corners.map(|i| {
        (shape.lightmap_uvs.get(i)).map_or(Vec2::from(shape.vertices[i].uv), |uv| Vec2::from(*uv))
    });
    let map = entry.lightmap?;
    let uv = (uvs[0] * (1.0 - v - w) + uvs[1] * v + uvs[2] * w) * Vec2::from(map.uv_scale)
        + Vec2::from(map.uv_offset);
    let light = texel(&light.rgba, light.width, light.height, uv) * light.intensity;
    let glow = Vec3::splat(material.emissive.max(0.0) * RUNTIME_EMISSIVE_SCALE);
    Some(Vec3::from(material.color) * picture * (light + glow))
}

/// The colour of an sRGB picture at `uv`, which it repeats.
fn texel(rgba: &[u8], width: u32, height: u32, uv: Vec2) -> Vec3 {
    let at = |v: f32, size: u32| ((v.rem_euclid(1.0) * size as f32) as u32).min(size - 1);
    let index = (at(uv.y, height.max(1)) * width + at(uv.x, width.max(1))) as usize;
    (rgba.as_chunks::<4>().0.get(index)).map_or(Vec3::ZERO, |t| {
        Vec3::from([t[0], t[1], t[2]].map(|v| srgb_channel_to_linear(f32::from(v) / 255.0)))
    })
}

/// The second-order spherical harmonics in the direction `n`, without their constants.
fn basis(n: Vec3) -> [f32; 9] {
    [
        1.0,
        n.x,
        n.y,
        n.z,
        n.x * n.y,
        n.y * n.z,
        n.z * n.x,
        3.0 * n.z * n.z - 1.0,
        n.x * n.x - n.y * n.y,
    ]
}

/// The even light of `map` on a surface, as factors for its [`basis`].
fn harmonics(map: &EnvironmentMap) -> [Vec3; 9] {
    // The square of each constant, and how much of the band is left on a surface.
    const FACTORS: [f32; 9] = [
        0.079_577_47,
        0.238_732_41 * 2.0 / 3.0,
        0.238_732_41 * 2.0 / 3.0,
        0.238_732_41 * 2.0 / 3.0,
        1.193_662 * 0.25,
        1.193_662 * 0.25,
        1.193_662 * 0.25,
        0.099_471_84 * 0.25,
        0.298_415_5 * 0.25,
    ];
    let mut sums = [Vec3::ZERO; 9];
    let part = (TAU / WIDTH as f32) * (PI / HEIGHT as f32);
    for y in 0..HEIGHT {
        let size = part * ((y as f32 + 0.5) / HEIGHT as f32 * PI).sin();
        for x in 0..WIDTH {
            let dir = direction(x, y);
            let light = Vec3::from(map.sample_direction(dir)) * size;
            for (sum, shape) in sums.iter_mut().zip(basis(dir)) {
                *sum += light * shape;
            }
        }
    }
    for (sum, factor) in sums.iter_mut().zip(FACTORS) {
        *sum *= factor;
    }
    sums
}

/// Which way the surface at each texel of the lightmap faces: zero where there is none.
fn facing(lit: &Scene, settings: &BakeSettings) -> Vec<Vec3> {
    let mut scene = lit.clone();
    for lamp in scene.spot_lights_mut() {
        lamp.intensity = 0.0;
    }
    for lamp in scene.point_lights_mut() {
        lamp.intensity = 0.0;
    }
    for node in super::film::casters(&scene) {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.cast_shadow = false;
        }
    }
    // A light along each axis, in a colour of its own, shows how far a surface is turned to it.
    let one = PI / RUNTIME_DIRECT_LIGHT_SCALE;
    let settings = settings.clone().with_bounces(0).with_samples(4);
    let along = |side: f32| {
        let mut scene = scene.clone();
        for axis in 0..3 {
            let mut light = scene.directional_light;
            light.direction = Vec3::AXES[axis] * side;
            light.color = [0.0; 3];
            light.color[axis] = 1.0 / RUNTIME_DIRECTIONAL_TINT[axis];
            light.intensity = one;
            light.cast_shadow = false;
            scene.add_directional_light(light);
        }
        bake_lightmaps(&scene, &settings).texels().to_vec()
    };
    let (front, back) = (along(1.0), along(-1.0));
    (front.iter().zip(back))
        .map(|(front, back)| (Vec3::from(*front) - Vec3::from(back)).normalize_or_zero())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn painted(light: impl Fn(Vec3) -> f32) -> Mirror {
        let pixels = (0..HEIGHT)
            .flat_map(|y| (0..WIDTH).map(move |x| direction(x, y)))
            .map(|dir| [light(dir); 3])
            .collect();
        Mirror::new(EnvironmentMap::from_rgb_f32(WIDTH, HEIGHT, pixels))
    }

    #[test]
    fn the_even_light_of_a_map_is_known_on_every_side() {
        let grey = painted(|_| 0.5);
        for n in [Vec3::X, -Vec3::Y, Vec3::new(0.6, 0.0, 0.8)] {
            assert!(
                (grey.on(n) - 0.5).abs().max_element() < 2e-3,
                "{}",
                grey.on(n)
            );
        }
        // A sky over a black floor: all of it, none of it and half of it.
        let sky = painted(|dir| if dir.y > 0.0 { 1.0 } else { 0.0 });
        let [up, down, side] = [Vec3::Y, -Vec3::Y, Vec3::Z].map(|n| sky.on(n).x);
        assert!((up - 1.0).abs() < 0.03 && down < 0.03, "{up} {down}");
        assert!((side - 0.5).abs() < 0.03, "{side}");
    }

    #[test]
    fn a_floor_with_reflections_is_as_bright_as_one_without() {
        let mut scene = crate::zone::blank_scene(0);
        let look = StandardMaterial::from_hex(0x808080);
        let floor = scene.add(Mesh::new(PlaneGeometry::new(2.0, 2.0), look));
        let settings = BakeSettings::default().with_receivers([floor]);
        relic::core::generate_lightmap_uvs(&mut scene, &settings);
        let sky = painted(|dir| 0.2 + 0.1 * dir.y);
        let count = facing(&scene, &settings).len();
        let mut texels = vec![[0.5; 3]; count];
        let mut probes = [[[0.5; 3]; 6]];
        sky.take_from(&scene, &settings, &mut texels, &mut probes);
        let least = texels.iter().map(|t| t[0]).fold(1.0, f32::min);
        let expected = 0.5 - sky.on(Vec3::Y).x;
        assert!((least - expected).abs() < 0.01, "{least}, not {expected}");
        assert!((probes[0][2][0] - expected).abs() < 1e-5);
        assert!(probes[0][3][0] > probes[0][2][0]);
    }

    /// A wall with bumps in the dark part of a room with many lamps.
    #[test]
    fn no_lamp_in_the_map_crumples_a_dark_wall() {
        let mut lit = Scene::new();
        for turn in 0..6 {
            let at = Quat::from_rotation_y(turn as f32 * 0.4) * Vec3::new(1.5, 1.0, 0.0);
            lit.add_point_light(PointLight::new(at, 0xffffff, 60.0, 30.0));
        }
        // More than a quarter of the room has this light, and the rest much more.
        let wall = 0.1;
        let texels = (0..100).map(|at| if at < 30 { wall } else { 2.0 });
        let most = dark(texels.chain([0.0; 50]).collect());
        assert!((most - wall).abs() < 1e-6, "{most}");
        let mirror = Mirror::with_lamps(&[], &discs(&lit, Vec3::ZERO), most);
        for turn in 0..24 {
            let flat = Quat::from_rotation_y(turn as f32 * TAU / 24.0) * Vec3::X;
            let even = mirror.on(flat);
            assert!(
                even.max_element() <= wall * 1.05,
                "{even} on a wall with {wall}"
            );
            // What is left of the wall's own light, and what falls on a bump of ten degrees.
            for tilt in [-0.17, 0.17] {
                let bump = Quat::from_rotation_y(tilt) * flat;
                let seen = (Vec3::splat(wall) - even).max(Vec3::ZERO) + mirror.on(bump);
                let off = (seen - wall).abs().max_element() / wall;
                assert!(off < 0.2, "a bump is {off} off");
            }
        }
        let brightest = |map: &EnvironmentMap| {
            (0..WIDTH * HEIGHT)
                .map(|at| Vec3::from(map.sample_direction(direction(at % WIDTH, at / WIDTH))))
                .fold(0.0, |most: f32, light| most.max(light.max_element()))
        };
        assert!(brightest(&mirror.map) > 3.0, "and it still shines");
    }
}
