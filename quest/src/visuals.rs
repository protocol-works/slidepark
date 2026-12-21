//! Zero-allocation VR scene visuals: tracked hand silhouettes, brass/enamel waist flashlight,
//! distance-grab aim rays, teleport parabolic arc + landing ring, matching-socket halo rings,
//! Observatory valve radial progress beads, and a 1-draw-call ride-comfort vignette ring.
//!
//! All meshes are pre-spawned once per loaded zone (and the comfort vignette once per link)
//! and driven solely through `transform_mut`, `material_mut`, and `set_visible` each frame.

pub mod gloved_hand;
mod loft;
pub mod torch;

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;
use relic_xr::{XrActions, XrHand, XrPose};
use slidepark::assets::Assets;
use slidepark::files::Files;
use slidepark::game::{Game, Stage};
use slidepark::interact::kit::Parts;
use slidepark::world::World;

use crate::hands::{HandState, HoverHint, SocketHint, ValveProgress, VrHands};
use crate::locomotion::{ARC_STEPS, TeleportState};
use crate::toolbelt::Toolbelt;
use gloved_hand::{GloveMaterials, GlovedHandNodes};
use torch::{TorchMaterials, TorchNodes};

/// Number of radial progress beads around the Observatory valve.
const VALVE_BEADS: usize = 8;

/// Pre-spawned VR overlay nodes inside one zone scene.
struct ZoneNodes {
    hand_left: GlovedHandNodes,
    hand_right: GlovedHandNodes,
    ray_left: NodeId,
    ray_right: NodeId,
    torch: TorchNodes,
    arc_beads: [NodeId; ARC_STEPS],
    arc_ring: NodeId,
    hover_rings: [NodeId; 2],
    socket_rings: [NodeId; 2],
    valve_beads: [NodeId; VALVE_BEADS],
    vignette: NodeId,
}

/// Pre-spawned comfort vignette inside one link scene (rides).
struct LinkNodes {
    vignette: NodeId,
}

/// Manages all pre-spawned VR overlay meshes across loaded zones and links.
pub struct VrVisuals {
    zones: Vec<Option<ZoneNodes>>,
    links: Vec<Option<LinkNodes>>,
}

impl VrVisuals {
    /// Spawns all reusable VR overlay meshes once into every loaded zone and link in `world`,
    /// loading PBR textures for the leather gloves and brass flashlight from `files`.
    pub fn install(world: &mut World, files: &Files) -> Self {
        let mut assets = Assets::with_files(files.clone());
        let zones = world
            .zones
            .iter_mut()
            .map(|loaded| {
                loaded
                    .as_mut()
                    .map(|z| spawn_zone(&mut z.zone.scene, &mut assets))
            })
            .collect();
        let links = world
            .links
            .iter_mut()
            .map(|loaded| loaded.as_mut().map(|l| spawn_link(&mut l.link.scene)))
            .collect();
        Self { zones, links }
    }

    /// Spawns VR hand, flashlight, ray, and halo nodes into a freshly streamed-in `zone`.
    pub fn install_streamed_zone(&mut self, zone: usize, scene: &mut Scene, files: &Files) {
        if self.zones.len() <= zone {
            self.zones.resize_with(zone + 1, || None);
        }
        let mut assets = Assets::with_files(files.clone());
        self.zones[zone] = Some(spawn_zone(scene, &mut assets));
    }

    /// Spawns VR comfort-vignette nodes into a freshly streamed-in `link`.
    pub fn install_streamed_link(&mut self, link: usize, scene: &mut Scene) {
        if self.links.len() <= link {
            self.links.resize_with(link + 1, || None);
        }
        self.links[link] = Some(spawn_link(scene));
    }

    /// Updates transforms and visibility of all VR overlays for the currently active stage.
    /// Performs zero heap allocations.
    #[expect(
        clippy::too_many_arguments,
        reason = "updates all active-stage VR visuals from explicit immutable state snapshots"
    )]
    pub fn update(
        &self,
        game: &mut Game,
        head_world: XrPose,
        actions_world: &XrActions,
        hands: &VrHands,
        toolbelt: &Toolbelt,
        teleport: &TeleportState,
        vignette: f32,
        walking: bool,
    ) {
        let stage = game.stage();
        let goggles_bezel = walking && game.goggles_on();
        match stage {
            Stage::Zone(zone) => {
                let hovers = hands.hover_hints(zone, head_world.position, game);
                let sockets = hands.socket_hints(zone, game);
                let valve = hands.valve_progress(zone, game);
                let (Some(nodes), Some(loaded)) = (
                    self.zones.get(zone).and_then(Option::as_ref),
                    game.world.zones.get_mut(zone).and_then(Option::as_mut),
                ) else {
                    return;
                };
                let scene = &mut loaded.zone.scene;
                nodes.hand_left.update(
                    scene,
                    &actions_world.left,
                    hands.state(XrHand::Left),
                    hands.visual_blend(XrHand::Left),
                    walking,
                );
                update_ray(
                    scene,
                    nodes.ray_left,
                    &actions_world.left,
                    hands.state(XrHand::Left),
                    walking,
                );
                nodes.hand_right.update(
                    scene,
                    &actions_world.right,
                    hands.state(XrHand::Right),
                    hands.visual_blend(XrHand::Right),
                    walking,
                );
                update_ray(
                    scene,
                    nodes.ray_right,
                    &actions_world.right,
                    hands.state(XrHand::Right),
                    walking,
                );
                nodes.torch.update(scene, toolbelt, walking);
                update_teleport(scene, &nodes.arc_beads, nodes.arc_ring, teleport, walking);
                update_hovers(
                    scene,
                    &nodes.hover_rings,
                    &hovers,
                    head_world.position,
                    walking,
                );
                update_sockets(scene, &nodes.socket_rings, &sockets, walking);
                update_valve(
                    scene,
                    &nodes.valve_beads,
                    valve,
                    head_world.position,
                    walking,
                );
                update_vignette(scene, nodes.vignette, head_world, vignette, goggles_bezel);
            }
            Stage::Link(link) => {
                let (Some(nodes), Some(loaded)) = (
                    self.links.get(link).and_then(Option::as_ref),
                    game.world.links.get_mut(link).and_then(Option::as_mut),
                ) else {
                    return;
                };
                update_vignette(
                    &mut loaded.link.scene,
                    nodes.vignette,
                    head_world,
                    vignette,
                    false,
                );
            }
        }
    }
}

fn spawn_zone(scene: &mut Scene, assets: &mut Assets) -> ZoneNodes {
    let leather = assets
        .material(scene, "vr", "leather_glove", 0.24)
        .map(|m| m.with_normal_scale(1.15))
        .unwrap_or_else(|_| {
            StandardMaterial::from_hex(0x5a341d)
                .with_roughness(0.58)
                .with_metallic(0.02)
        });
    let guard = leather
        .with_color_hex(0x6b452e)
        .with_roughness(0.76)
        .with_normal_scale(1.0);
    let lining = StandardMaterial::from_hex(0x160e09)
        .with_roughness(0.92)
        .with_metallic(0.0);
    let snap_brass = StandardMaterial::from_hex(0x6e5628)
        .with_roughness(0.36)
        .with_metallic(0.88);
    let brass_trim = StandardMaterial::from_hex(0x9a7d44)
        .with_roughness(0.34)
        .with_metallic(0.90);
    let brass_knurl = assets
        .material(scene, "vr", "torch_brass", 0.14)
        .map(|m| m.with_metallic(0.88).with_normal_scale(1.1))
        .unwrap_or(brass_trim);
    let enamel = assets
        .material(scene, "vr", "torch_enamel", 0.22)
        .map(|m| m.with_metallic(0.12))
        .unwrap_or_else(|_| {
            StandardMaterial::from_hex(0x214b39)
                .with_roughness(0.34)
                .with_metallic(0.12)
        });

    let glove_mats = GloveMaterials {
        leather,
        guard,
        lining,
        brass: snap_brass,
    };
    let torch_mats = TorchMaterials {
        brass_knurl,
        brass_trim,
        enamel,
    };

    let hand_left = GlovedHandNodes::spawn(scene, "vr-hand-left", -1.0, glove_mats);
    let hand_right = GlovedHandNodes::spawn(scene, "vr-hand-right", 1.0, glove_mats);
    let ray_left = spawn_ray_mesh(scene, "vr-ray-left");
    let ray_right = spawn_ray_mesh(scene, "vr-ray-right");
    let torch = TorchNodes::spawn(scene, torch_mats);
    let arc_beads = std::array::from_fn(|i| spawn_bead_mesh(scene, 0x7ce6d8, 0.018, i));
    let arc_ring = spawn_ring_mesh(scene, "vr-teleport-ring", 0x7ce6d8, 0.28, 0.014);
    let hover_rings = [
        spawn_ring_mesh(scene, "vr-hover-ring-0", 0xffcc66, 1.0, 0.036),
        spawn_ring_mesh(scene, "vr-hover-ring-1", 0xffcc66, 1.0, 0.036),
    ];
    let socket_rings = [
        spawn_ring_mesh(scene, "vr-socket-ring-0", 0xffc86b, 1.0, 0.045),
        spawn_ring_mesh(scene, "vr-socket-ring-1", 0xffc86b, 1.0, 0.045),
    ];
    let valve_beads = std::array::from_fn(|i| spawn_bead_mesh(scene, 0xffc86b, 0.02, i));
    let vignette = spawn_vignette_mesh(scene);

    ZoneNodes {
        hand_left,
        hand_right,
        ray_left,
        ray_right,
        torch,
        arc_beads,
        arc_ring,
        hover_rings,
        socket_rings,
        valve_beads,
        vignette,
    }
}

fn spawn_link(scene: &mut Scene) -> LinkNodes {
    LinkNodes {
        vignette: spawn_vignette_mesh(scene),
    }
}

/// Unit-length (`1.0 m` along `-Z`) unlit glowing ray rod scaled dynamically along `Z`.
fn spawn_ray_mesh(scene: &mut Scene, name: &str) -> NodeId {
    let mut parts = Parts::new();
    parts.rod(Vec3::ZERO, Vec3::NEG_Z, 0.0045, 6);
    let mat = StandardMaterial::from_hex(0xffd485)
        .with_emissive(-1.35)
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false);
    let node = scene.add(
        Mesh::new(Geometry::custom(parts.mesh()), mat)
            .with_name(name)
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    scene.set_visible(node, false);
    node
}

fn spawn_bead_mesh(scene: &mut Scene, hex: u32, radius: f32, index: usize) -> NodeId {
    let mut parts = Parts::new();
    parts.cuboid(Vec3::splat(radius * 2.0), Vec3::ZERO, Quat::IDENTITY);
    let mat = StandardMaterial::from_hex(hex).with_emissive(-1.4);
    let node = scene.add(
        Mesh::new(Geometry::custom(parts.mesh()), mat)
            .with_name(format!("vr-bead-{index}"))
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    scene.set_visible(node, false);
    node
}

fn spawn_ring_mesh(scene: &mut Scene, name: &str, hex: u32, radius: f32, tube: f32) -> NodeId {
    let mut parts = Parts::new();
    parts.ring(Vec3::ZERO, Vec3::Y, radius, tube);
    let mat = StandardMaterial::from_hex(hex).with_emissive(-1.3);
    let node = scene.add(
        Mesh::new(Geometry::custom(parts.mesh()), mat)
            .with_name(name)
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    scene.set_visible(node, false);
    node
}

/// 1-draw-call flat annular dark mask positioned in front of the headset for ride comfort.
fn spawn_vignette_mesh(scene: &mut Scene) -> NodeId {
    let mesh = annulus_mesh(0.11, 0.36, 24);
    let mat = StandardMaterial::from_hex(0x040507)
        .with_emissive(-1.0)
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false)
        .with_double_sided(true);
    let node = scene.add(
        Mesh::new(Geometry::custom(mesh), mat)
            .with_name("vr-comfort-vignette")
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    scene.set_visible(node, false);
    node
}

fn annulus_mesh(inner_r: f32, outer_r: f32, segments: u16) -> MeshData {
    let mut vertices = Vec::with_capacity((segments as usize + 1) * 2);
    let mut indices = Vec::with_capacity(segments as usize * 6);
    for i in 0..=segments {
        let a = i as f32 / segments as f32 * TAU;
        let (c, s) = (a.cos(), a.sin());
        vertices.push(Vertex {
            pos: [c * inner_r, s * inner_r, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
        });
        vertices.push(Vertex {
            pos: [c * outer_r, s * outer_r, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [1.0, 0.0],
        });
    }
    for i in 0..segments {
        let base = i * 2;
        indices.extend_from_slice(&[base, base + 1, base + 2, base + 1, base + 3, base + 2]);
    }
    MeshData::new(vertices, indices)
}

fn update_ray(
    scene: &mut Scene,
    ray_node: NodeId,
    ctrl: &relic_xr::XrControllerState,
    state: HandState,
    walking: bool,
) {
    if walking {
        match state {
            HandState::HoverDistance { hit, .. } => {
                if let Some(aim) = ctrl.aim_pose.or(ctrl.grip_pose) {
                    let delta = hit - aim.position;
                    let len = delta.length();
                    if len > 0.05 {
                        scene.set_visible(ray_node, true);
                        if let Some(t) = scene.transform_mut(ray_node) {
                            t.position = aim.position;
                            t.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, delta / len);
                            t.scale = Vec3::new(0.65, 0.65, len);
                        }
                        return;
                    }
                }
            }
            HandState::DistanceLock {
                anchor, elapsed, ..
            } => {
                if let Some(grip) = ctrl.grip_pose.or(ctrl.aim_pose) {
                    let delta = anchor - grip.position;
                    let len = delta.length();
                    if len > 0.05 {
                        let pulse = 1.15 + 0.30 * (elapsed * 10.0).sin();
                        scene.set_visible(ray_node, true);
                        if let Some(t) = scene.transform_mut(ray_node) {
                            t.position = grip.position;
                            t.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, delta / len);
                            t.scale = Vec3::new(pulse, pulse, len);
                        }
                        return;
                    }
                }
            }
            _ => {}
        }
    }
    scene.set_visible(ray_node, false);
}

fn update_teleport(
    scene: &mut Scene,
    beads: &[NodeId; ARC_STEPS],
    ring: NodeId,
    teleport: &TeleportState,
    walking: bool,
) {
    let TeleportState::Aiming {
        points,
        count,
        landing,
    } = *teleport
    else {
        for &node in beads {
            scene.set_visible(node, false);
        }
        scene.set_visible(ring, false);
        return;
    };
    if !walking {
        for &node in beads {
            scene.set_visible(node, false);
        }
        scene.set_visible(ring, false);
        return;
    }
    let valid = landing.is_some();
    let tint = if valid {
        [0.48, 0.92, 0.85]
    } else {
        [0.85, 0.32, 0.25]
    };
    for (i, &node) in beads.iter().enumerate() {
        let idx = i + 1;
        let show = idx < count;
        scene.set_visible(node, show);
        if show {
            if let Some(t) = scene.transform_mut(node) {
                t.position = points[idx];
            }
            if let Some(m) = scene.material_mut(node) {
                m.color = tint;
            }
        }
    }
    scene.set_visible(ring, valid);
    if let Some(at) = landing
        && let Some(t) = scene.transform_mut(ring)
    {
        t.position = at + Vec3::Y * 0.02;
    }
}

fn update_hovers(
    scene: &mut Scene,
    rings: &[NodeId; 2],
    hints: &[Option<HoverHint>; 2],
    head_pos: Vec3,
    walking: bool,
) {
    for (&node, hint) in rings.iter().zip(hints) {
        let Some(hint) = (*hint).filter(|_| walking) else {
            scene.set_visible(node, false);
            continue;
        };
        scene.set_visible(node, true);
        let to_head = (head_pos - hint.position).normalize_or(Vec3::Y);
        if let Some(t) = scene.transform_mut(node) {
            t.position = hint.position;
            t.rotation = Quat::from_rotation_arc(Vec3::Y, to_head);
            t.scale = Vec3::splat(hint.radius);
        }
        if let Some(m) = scene.material_mut(node) {
            m.color = hint.tint;
        }
    }
}

fn update_sockets(
    scene: &mut Scene,
    rings: &[NodeId; 2],
    hints: &[Option<SocketHint>; 2],
    walking: bool,
) {
    for (&node, hint) in rings.iter().zip(hints) {
        let Some(hint) = (*hint).filter(|_| walking) else {
            scene.set_visible(node, false);
            continue;
        };
        scene.set_visible(node, true);
        if let Some(t) = scene.transform_mut(node) {
            t.position = hint.position;
            let s = if hint.in_snap_range {
                hint.radius * 0.78
            } else {
                hint.radius * 0.92
            };
            t.scale = Vec3::splat(s);
        }
        if let Some(m) = scene.material_mut(node) {
            m.color = if hint.in_snap_range {
                [0.48, 0.95, 0.65]
            } else {
                [1.0, 0.78, 0.42]
            };
        }
    }
}

fn update_valve(
    scene: &mut Scene,
    beads: &[NodeId; VALVE_BEADS],
    valve: Option<ValveProgress>,
    head_pos: Vec3,
    walking: bool,
) {
    let Some(valve) = valve.filter(|_| walking) else {
        for &node in beads {
            scene.set_visible(node, false);
        }
        return;
    };
    let to_head = (head_pos - valve.position).normalize_or(Vec3::Z);
    let right = Vec3::Y.cross(to_head).normalize_or(Vec3::X);
    let up = to_head.cross(right).normalize_or(Vec3::Y);
    let lit_count = (valve.progress * VALVE_BEADS as f32).ceil() as usize;
    for (i, &node) in beads.iter().enumerate() {
        let show = i < lit_count;
        scene.set_visible(node, show);
        if show
            && let Some(t) = scene.transform_mut(node)
        {
            let a = i as f32 / VALVE_BEADS as f32 * TAU + FRAC_PI_2;
            t.position = valve.position + (right * a.cos() + up * a.sin()) * 0.24;
            t.rotation = Quat::from_rotation_arc(Vec3::Z, to_head);
        }
    }
}

fn update_vignette(
    scene: &mut Scene,
    node: NodeId,
    head: XrPose,
    vignette: f32,
    goggles_bezel: bool,
) {
    // When the 1988 goggles are worn and settled in Finish::Direct, frame the outer 1/16th FFR
    // periphery in a subtle rounded CRT bezel while leaving the >83° central cone 100% clear.
    let effective = if goggles_bezel {
        vignette.max(0.32)
    } else {
        vignette
    };
    let show = effective > 0.005;
    scene.set_visible(node, show);
    if !show {
        return;
    }
    let forward = (head.orientation * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
    if let Some(t) = scene.transform_mut(node) {
        t.position = head.position + forward * 0.14;
        t.rotation = head.orientation;
        // Shrink aperture smoothly as comfort vignette strengthens.
        t.scale = Vec3::splat(1.25 - 0.35 * effective.clamp(0.0, 1.0));
    }
    if let Some(m) = scene.material_mut(node) {
        m.color = if goggles_bezel && vignette < 0.32 {
            [0.012, 0.026, 0.030]
        } else {
            [0.02, 0.025, 0.035]
        };
        m.opacity = (effective * 0.68).clamp(0.0, 0.75);
    }
}
