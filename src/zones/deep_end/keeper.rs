//! The plant room while somebody is in it: one lamp with a shadow that stands for whatever lights
//! the place one is in, the bulbs of 1988, and what goes on by itself down there.

use relic::prelude::*;

use super::porthole::{self, MIDDLE, SOURCE};
use super::turtle::Turtle;
use super::{HALL_H, HALL_Z, POOL_X, keepsakes, plant, sun_dir};
use crate::interact::kit::{find, find_all};
use crate::interact::spec::Item;

/// What the lamp with the shadow stands for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lamp {
    /// Nothing: nobody is near.
    Out,
    /// The bulb in the lobby, seen through the open door in 1988.
    Door,
    /// The light of the pool in the window.
    Window,
}

impl Lamp {
    /// What it has to be for an eye at `eye`.
    fn wanted(eye: Vec3, today: bool) -> Self {
        if plant::holds(eye) && (eye.y < 1.2 || today) {
            Self::Window
        } else if !today && eye.z > 5.5 {
            Self::Door
        } else {
            Self::Out
        }
    }
}

/// The name of the node [`upstairs`] is gathered under. It has to be there before anything else.
pub(super) const UPSTAIRS: &str = "upstairs";

/// A bulb of 1988: its place, how strong it is and how far it reaches.
pub(super) const BULBS: [(Vec3, f32, f32); 4] = [
    (Vec3::new(3.62, 2.02, 6.42), 2.6, 4.0),
    (Vec3::new(5.15, -0.62, 2.80), 4.2, 5.4),
    (Vec3::new(5.05, -0.62, -2.35), 4.2, 5.0),
    // In the corner of the landing, for the steps.
    (Vec3::new(6.98, 0.46, 6.66), 2.3, 3.2),
];
const WARM: u32 = 0xffd9a0;
/// What the wall and the floor that the window lights give back to the room, where there is no bulb:
/// its place before them, its colour, how strong it is and how far it reaches.
const GLOW: (Vec3, u32, f32, f32) = (Vec3::new(5.65, -1.45, -1.55), 0x86d8cc, 3.3, 12.0);
/// The scale of the wireless on the bench, which somebody has left on.
const SCALE: (Vec3, u32, f32, f32) = (Vec3::new(3.95, -1.50, 4.05), 0xffb468, 0.75, 4.4);
/// How bright the window's lamp is today, and the lobby's; and how wide a cone takes in the window.
/// The light that falls on the floor by the chair is what passes the lower edge of the ring.
const WINDOW: f32 = 84.0;
const DOOR: f32 = 14.0;
const WIDE: f32 = 0.29;

/// What of it is seen from the pool or stops the sun, and so is always there.
const STAYS: [&str; 4] = ["plant-bore", "plant-tube", "plant-bolts", "plant-earth"];
/// What of it is seen through the open door of 1988 from the changing room.
const LOBBY: [&str; 10] = [
    "plant-walls",
    "plant-dado",
    "plant-ceiling",
    "plant-floor",
    "plant-edges",
    "plant-lane",
    "plant-lining",
    "plant-shades",
    "plant-cords",
    "plant-lens",
];
/// What has a shadow: the walls, and the one body that stands for everything between them.
const CASTERS: [&str; 3] = ["plant-walls", "plant-dado", plant::SHADE];

/// What the animation has to know of it.
pub(super) struct Keeper {
    spot: usize,
    bulbs: [usize; 4],
    /// The steps and the walls, everything that is in the room, and what has a shadow.
    lobby: Vec<NodeId>,
    room: Vec<NodeId>,
    casters: Vec<NodeId>,
    /// The parent of all that is up in the baths and cannot be seen from down here.
    upstairs: Option<NodeId>,
    nets: Vec<NodeId>,
    glass: Vec<NodeId>,
    lenses: Vec<NodeId>,
    steam: Vec<NodeId>,
    turtle: Turtle,
    lamp: Option<(Lamp, bool)>,
    /// Seconds somebody has been down here today.
    inside: f32,
}

/// Gives everything that is up in the baths, and neither seen from the plant room nor in the way of
/// the sun on the long pool, one parent: hidden, it takes all of them with it, and what each of them
/// is shown or hidden by itself for stays as it is. Not what can be carried down there.
fn upstairs(scene: &mut Scene, items: &[Item]) -> Option<NodeId> {
    let parent = find(scene, UPSTAIRS).first().copied()?;
    let nodes: Vec<NodeId> = scene
        .meshes()
        .iter()
        .filter(|mesh| {
            let Geometry::Custom(data) = &mesh.geometry else {
                return false;
            };
            let place = scene.world_matrix(mesh.node);
            let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
            for vertex in &data.vertices {
                let p = place.transform_point3(Vec3::from_array(vertex.pos));
                (low, high) = (low.min(p), high.max(p));
            }
            let elsewhere = low.z > HALL_Z.1 - 0.1 || high.z < HALL_Z.0 + 0.1;
            let beside = low.y > -0.1 && high.y < HALL_H && (low.x > POOL_X || high.x < -POOL_X);
            elsewhere || beside
        })
        .map(|mesh| mesh.node)
        .collect();
    for node in nodes {
        let plants = (scene.graph().node(node)).is_none_or(|n| n.name.starts_with("plant"));
        let carried = items.iter().any(|item| item.parts.contains(&node));
        if !plants && !carried {
            scene.graph_mut().set_parent(node, Some(parent));
        }
    }
    Some(parent)
}

/// The vapour over a mug that has been there for thirty years.
const STEAM_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let up = in.uv.y;
    let x = in.uv.x - 0.5 + 0.16 * up * sin(up * 5.0 - t * 0.9) + 0.07 * sin(up * 11.0 - t * 1.5);
    let wide = 0.10 + 0.20 * up;
    let body = exp(-x * x / (wide * wide * 0.6));
    let curl = noise(vec2<f32>(x * 9.0 + 2.0 * sin(up * 4.0 - t * 0.6), up * 5.0 - t * 0.75)) * 0.65
             + noise(vec2<f32>(x * 21.0, up * 11.0 - t * 1.2)) * 0.35;
    let a = body * smoothstep(0.38, 0.78, curl) * smoothstep(0.0, 0.10, up) * pow(1.0 - up, 1.4);
    return vec4<f32>(vec3<f32>(0.30, 0.46, 0.43) * model.custom[0].x, a * 0.34);
}
"#;

impl Keeper {
    /// Adds what is not baked: the lights, the vapour and what swims.
    pub(super) fn build(scene: &mut Scene, items: &[Item]) -> Self {
        let spot = scene.add_spot_light(
            SpotLight::look_at(SOURCE, MIDDLE, 0xa8efe2, 0.0, 11.0, 0.95)
                .with_angles(0.75, 0.95)
                .with_shadow_bias(0.0015)
                .with_shadow_light_radius(0.05),
        );
        let bulbs =
            BULBS.map(|(at, _, far)| scene.add_point_light(PointLight::new(at, WARM, 0.0, far)));
        let mut cards = super::kit::Sheet::new();
        for turn in [0.5_f32, 2.1] {
            let side = Vec3::new(turn.cos(), 0.0, turn.sin()) * 0.075;
            let foot = keepsakes::MUG + Vec3::Y * 0.070;
            let p = [
                foot - side,
                foot + side,
                foot + side + Vec3::Y * 0.30,
                foot - side + Vec3::Y * 0.30,
            ];
            let uv = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(Vec2::from);
            cards.quad(p, side.cross(Vec3::Y).normalize_or(Vec3::X), uv);
        }
        let source = [super::skin::NOISE_WGSL, STEAM_WGSL].concat();
        let vapour = ShaderMaterial::from_fragment(source)
            .with_uniform(0, [1.0, 0.0, 0.0, 0.0])
            .with_double_sided(true)
            .transparent();
        let steam = cards
            .finish()
            .into_iter()
            .map(|mesh| {
                scene.add(
                    Mesh::from_shader(Geometry::custom(mesh), vapour.clone())
                        .with_name("plant-steam")
                        .with_cast_shadow(false),
                )
            })
            .collect();
        let lobby: Vec<NodeId> = LOBBY.iter().flat_map(|name| find(scene, name)).collect();
        let room = find_all(scene, |name| {
            name.starts_with("plant-")
                && !name.starts_with("plant-door")
                && !["plant-glass", "plant-plate"].contains(&name)
                && !STAYS.contains(&name)
                && !LOBBY.contains(&name)
        });
        // Everything else of it throws none, also where it is always there.
        for node in find_all(scene, |name| {
            name.starts_with("plant-") && name != "plant-earth" && !name.starts_with("plant-door")
        }) {
            if let Some(mesh) = scene.mesh_mut(node) {
                mesh.cast_shadow = false;
            }
        }
        let casters = CASTERS.iter().flat_map(|name| find(scene, name)).collect();
        let nets = [find(scene, "plant-net"), find(scene, "plant-beam")].concat();
        let mut keeper = Self {
            lobby,
            room,
            casters,
            upstairs: upstairs(scene, items),
            spot,
            bulbs,
            nets,
            glass: [find(scene, "plant-glass"), find(scene, "plant-tube")].concat(),
            lenses: find(scene, "plant-lens"),
            steam,
            turtle: Turtle::build(scene, sun_dir()),
            lamp: None,
            inside: 0.0,
        };
        keeper.light(scene, Lamp::Out, true);
        keeper
    }

    /// Puts the lamps where they belong.
    fn light(&mut self, scene: &mut Scene, lamp: Lamp, today: bool) {
        if self.lamp == Some((lamp, today)) {
            return;
        }
        self.lamp = Some((lamp, today));
        if let Some(spot) = scene.spot_lights_mut().get_mut(self.spot) {
            let (from, to, strength, wide) = match lamp {
                Lamp::Door => (
                    BULBS[0].0 - Vec3::Y * 0.03,
                    Vec3::new(3.35, 0.0, 8.1),
                    DOOR,
                    0.86,
                ),
                _ => (
                    SOURCE,
                    MIDDLE,
                    if today { WINDOW } else { WINDOW * 0.30 },
                    WIDE,
                ),
            };
            let warm = lamp == Lamp::Door;
            let colour = if warm { WARM } else { 0xa8efe2 };
            let on = lamp != Lamp::Out;
            *spot = SpotLight::look_at(
                from,
                to,
                colour,
                if on { strength } else { 0.0 },
                if warm { 5.5 } else { 11.0 },
                wide,
            )
            .with_angles(wide * if warm { 0.6 } else { 0.8 }, wide)
            .with_shadow_bias(0.0015)
            .with_shadow_light_radius(if warm { 0.03 } else { 0.05 })
            .with_cast_shadow(on);
        }
        // From elsewhere nobody sees it, and the sun does not come in: it costs nothing there.
        let there = lamp != Lamp::Out;
        for node in &self.lobby {
            scene.set_visible(*node, there);
        }
        for node in &self.room {
            scene.set_visible(*node, lamp == Lamp::Window);
        }
        for node in &self.casters {
            if let Some(mesh) = scene.mesh_mut(*node) {
                mesh.cast_shadow = there;
            }
        }
        for (k, (index, (at, strength, far))) in self.bulbs.into_iter().zip(BULBS).enumerate() {
            if let Some(bulb) = scene.point_lights_mut().get_mut(index) {
                // Today two of them stand in for what else gives light there.
                let instead = [SCALE, GLOW].get(k).filter(|_| today);
                *bulb = if let Some((at, colour, strength, far)) = instead {
                    let on = if lamp == Lamp::Window { *strength } else { 0.0 };
                    PointLight::new(*at, *colour, on, *far)
                } else {
                    let on = !today && (lamp == Lamp::Window || (there && (k == 0 || k == 3)));
                    PointLight::new(at, WARM, if on { strength } else { 0.0 }, far)
                };
            }
        }
        for node in &self.lenses {
            if let Some(lens) = scene.material_mut(*node) {
                lens.emissive = if today { 0.0 } else { 3.2 };
            }
        }
        for node in &self.steam {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0][0] = if today { 1.0 } else { 1.9 };
            }
        }
    }

    /// Moves it all on by `passed` seconds. `level` is how high the pool stands.
    pub(super) fn pose(
        &mut self,
        scene: &mut Scene,
        eye: Option<Vec3>,
        passed: f32,
        today: bool,
        level: f32,
    ) {
        let pos = eye.unwrap_or(plant::STAND);
        self.light(scene, Lamp::wanted(pos, today), today);
        // What comes back from the walls is all there is at the far end, and lost beside the window.
        if let Some((Lamp::Window, true)) = self.lamp
            && let Some(glow) = scene.point_lights_mut().get_mut(self.bulbs[1])
        {
            let far = ((pos.z + 1.0) / 4.0).clamp(0.0, 1.0);
            glow.intensity = GLOW.2 * (0.42 + 0.58 * far * far * (3.0 - 2.0 * far));
        }
        let below = plant::holds(pos) && pos.y < 0.9;
        // From the second flight on nothing of the baths is seen but through the window.
        // Only hide upstairs when a real player eye is downstairs, never in static named shots.
        let hide_upstairs =
            eye.is_some_and(|e| plant::holds(e) && e.y < 0.9 && e.z < plant::LOBBY.1.0 - 0.3);
        if let Some(node) = self.upstairs {
            scene.set_visible(node, !hide_upstairs);
        }
        if below && today {
            self.inside += passed;
        } else if !below {
            self.inside = 0.0;
        }
        let full = level > super::WATER_Y - 0.25;
        let shadow = self
            .turtle
            .pose(scene, below && today && full, self.inside, passed, level);
        if !below {
            return;
        }
        // As much of the window as has water before it throws the swell about.
        let wet =
            ((level - MIDDLE.y + porthole::RADIUS) / (2.0 * porthole::RADIUS)).clamp(0.0, 1.0);
        let net = if today { wet } else { wet * 0.42 };
        for node in &self.nets {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[porthole::SHADOW] = shadow;
                shader.uniforms[porthole::STATE] = [level, net, 0.0, 0.0];
            }
        }
        for node in &self.glass {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[porthole::STATE] = [level, wet, 0.0, 0.0];
                shader.uniforms[2][3] = if today { 0.0 } else { 1.0 };
            }
        }
    }
}
