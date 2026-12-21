//! Read-only 3D mechanism kinematics (`Wheel`, `Lever`, `Button`) and live VR manipulation hooks
//! extracted directly from [`Gameplay`] and [`Scene`] without touching any zone definition.

use relic::prelude::*;

use super::Play;
use crate::interact::effects::apply_by_hand;
use crate::interact::spec::{EffectKind, Gameplay, Pose3, Trigger};
use crate::world::World;

/// Live preview override while a VR hand physically drags a hinged lever or switch handle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VrLeverPreview {
    /// Previewing `Gameplay::fixtures[fixture]` at normalized progress `k` (`0.0..=1.0`).
    Fixture {
        /// Fixture index in `Gameplay::fixtures`.
        fixture: usize,
        /// Normalized lever travel (`0.0..=1.0`).
        k: f32,
    },
    /// Previewing `Gameplay::toys[toy]` at normalized progress `k` (`0.0..=1.0`).
    Toy {
        /// Toy index in `Gameplay::toys`.
        toy: usize,
        /// Normalized lever travel (`0.0..=1.0`).
        k: f32,
    },
}

/// Physical 3D kinematics of a zone [`crate::interact::spec::Fixture`] or
/// [`crate::interact::spec::Toy`] for direct VR hand attachment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VrMechanism {
    /// A rotary handwheel, sluice valve, pipe clamp wheel, winch crank, gauge wheel, or cross-tap.
    Wheel {
        /// World-space wheel hub / axle centre.
        hub: Vec3,
        /// Unit world-space rotation axis (`Quat::from_axis_angle(axis, angle_per_unit * u)`).
        axis: Vec3,
        /// Physical radius from `hub` to the rim centerline where the gloved fingers wrap.
        rim_radius: f32,
        /// Signed radians around `axis` per unit (`1.0` full fixture progress, or `1.0` toy state).
        angle_per_unit: f32,
        /// Current progress (`0.0..=1.0` for fixtures) or continuous state turns (`toys`).
        current_unit: f32,
        /// Whether valid travel is clamped to `0.0..=1.0` (`true` for fixtures, `false` for dials).
        clamped_01: bool,
    },
    /// A hinged lever, knife switch, hoist control arm, or locker door.
    Lever {
        /// World-space hinge pivot point.
        pivot: Vec3,
        /// Unit world-space hinge rotation axis.
        axis: Vec3,
        /// Signed total sweep angle (radians) from `k = 0.0` to `k = 1.0` around `axis`.
        angle: f32,
        /// World-space vector from `pivot` to the handle grip point at `k = 0.0`.
        grip_offset: Vec3,
        /// Current normalized travel (`0.0` or `1.0`).
        current_k: f32,
        /// Whether the lever can toggle back and forth (`true` for 2-state toys, `false` for step fixtures).
        reversible: bool,
    },
    /// A push button, toggle stud, visitor counter plunger, or pull/poke toy.
    Button {
        /// World-space contact centre.
        focus: Vec3,
        /// Contact sphere radius.
        radius: f32,
    },
}

impl VrMechanism {
    /// Nearest world-space grab/contact point on this mechanism to `hand_pos`.
    pub fn nearest_contact_point(&self, hand_pos: Vec3) -> Vec3 {
        match *self {
            Self::Wheel {
                hub,
                axis,
                rim_radius,
                ..
            } => {
                let rel = hand_pos - hub;
                let planar = rel - axis * rel.dot(axis);
                if let Some(dir) = planar.try_normalize() {
                    hub + dir * rim_radius
                } else {
                    hub + ortho_unit(axis) * rim_radius
                }
            }
            Self::Lever {
                pivot,
                axis,
                angle,
                grip_offset,
                current_k,
                ..
            } => pivot + Quat::from_axis_angle(axis, angle * current_k) * grip_offset,
            Self::Button { focus, .. } => focus,
        }
    }
}

impl Play {
    /// Inspects `fixture` in `zone` and returns its exact 3D [`VrMechanism`] kinematics.
    pub fn vr_fixture_mechanism(
        &self,
        zone: usize,
        world: &World,
        fixture: usize,
    ) -> Option<VrMechanism> {
        let loaded = world.zone(zone)?;
        let gameplay = &loaded.zone.gameplay;
        let scene = &loaded.zone.scene;
        let def = gameplay.fixtures.get(fixture)?;

        // 1. Rotary wheel / crank fixture (`def.wheel.is_some()` or `Trigger::Holding` wheel turn).
        if let Some(wheel) = def.wheel {
            let current_unit = self.vr_fixture_worked(zone, fixture);
            for effect in &gameplay.effects {
                if effect.trigger != Trigger::Holding(fixture) {
                    continue;
                }
                match effect.kind {
                    EffectKind::TurnItem { item, axis, angle } => {
                        let hub = self
                            .vr_items(zone)
                            .and_then(|items| items.get(item))
                            .and_then(|s| match s.place {
                                crate::interact::runtime::Place::Placed { socket, .. } => {
                                    Some(gameplay.sockets.get(socket)?.rest.position)
                                }
                                _ => Some(s.pose.position),
                            })
                            .unwrap_or(def.focus);
                        let rim_r = gameplay
                            .items
                            .get(item)
                            .map_or(0.145, |it| (it.half.x.max(it.half.y) - 0.016).clamp(0.08, 0.24));
                        return Some(VrMechanism::Wheel {
                            hub,
                            axis: axis.normalize_or(Vec3::Z),
                            rim_radius: rim_r,
                            angle_per_unit: if angle.abs() > 1e-3 {
                                angle
                            } else {
                                wheel.travel
                            },
                            current_unit,
                            clamped_01: true,
                        });
                    }
                    EffectKind::Turn {
                        node, axis, angle, ..
                    } => {
                        let hub = node_world_pos(scene, node).unwrap_or(def.focus);
                        let ax = axis.normalize_or(Vec3::Z);
                        let rim_r = mesh_rim_radius(scene, node, ax)
                            .unwrap_or(def.radius * 0.62)
                            .clamp(0.08, 0.24);
                        return Some(VrMechanism::Wheel {
                            hub,
                            axis: ax,
                            rim_radius: rim_r,
                            angle_per_unit: if angle.abs() > 1e-3 {
                                angle
                            } else {
                                wheel.travel
                            },
                            current_unit,
                            clamped_01: true,
                        });
                    }
                    _ => {}
                }
            }
            // Skinned draw-clamp handwheels in Phase Two (`whale/pipes/draw.rs`: `Vec3::Z`, `RIM = 0.112`).
            return Some(VrMechanism::Wheel {
                hub: def.focus,
                axis: Vec3::Z,
                rim_radius: (def.radius * 0.56).clamp(0.09, 0.18),
                angle_per_unit: wheel.travel,
                current_unit,
                clamped_01: true,
            });
        }

        // 2. Hinged lever / knife switch (`Trigger::Step(def.step)` -> `EffectKind::Turn` on `def.parts`).
        if let Some(mech) = find_lever_turn(
            scene,
            gameplay,
            Trigger::Step(def.step),
            &def.parts,
            def.focus,
            0.0,
            false,
        ) {
            return Some(mech);
        }

        Some(VrMechanism::Button {
            focus: def.focus,
            radius: def.radius,
        })
    }

    /// Inspects `toy` in `zone` and returns its exact 3D [`VrMechanism`] kinematics.
    pub fn vr_toy_mechanism(&self, zone: usize, world: &World, toy: usize) -> Option<VrMechanism> {
        let loaded = world.zone(zone)?;
        let gameplay = &loaded.zone.gameplay;
        let scene = &loaded.zone.scene;
        let def = gameplay.toys.get(toy)?;
        let rt = self.zones.get(zone)?.as_ref()?;
        let toy_state = rt.toys.get(toy)?;

        // 1. Rotary gauge valve / dial / cross-head tap (`EffectKind::Dial` or `def.wheel.is_some()`).
        for effect in &gameplay.effects {
            if let EffectKind::Dial {
                toy: dial_toy,
                node,
                axis,
                angle,
                ..
            } = effect.kind
                && dial_toy == toy
            {
                let hub = node_world_pos(scene, node).unwrap_or(def.focus);
                let ax = axis.normalize_or(Vec3::Z);
                let rim_r = mesh_rim_radius(scene, node, ax)
                    .unwrap_or(def.radius * 0.55)
                    .clamp(0.034, 0.22);
                let per_unit = if angle.abs() > 1e-3 {
                    angle
                } else {
                    def.wheel.map_or(1.57, |w| w.travel)
                };
                return Some(VrMechanism::Wheel {
                    hub,
                    axis: ax,
                    rim_radius: rim_r,
                    angle_per_unit: per_unit,
                    current_unit: toy_state.turns(),
                    clamped_01: false,
                });
            }
        }
        if let Some(wheel) = def.wheel {
            return Some(VrMechanism::Wheel {
                hub: def.focus,
                axis: Vec3::Z,
                rim_radius: (def.radius * 0.58).clamp(0.06, 0.22),
                angle_per_unit: wheel.travel,
                current_unit: toy_state.turns(),
                clamped_01: false,
            });
        }

        // 2. Hinged 2-state switch / locker door (`Trigger::Toy { toy, state: 1 }` -> `EffectKind::Turn`).
        if def.states == 2 {
            let current_k = if toy_state.state == 0 { 0.0 } else { 1.0 };
            if let Some(mech) = find_lever_turn(
                scene,
                gameplay,
                Trigger::Toy { toy, state: 1 },
                &def.parts,
                def.focus,
                current_k,
                true,
            ) {
                return Some(mech);
            }
        }

        // 3. Push-button / poke toy (light switch, visitor counter, whistle, lamp, mixer).
        Some(VrMechanism::Button {
            focus: def.focus,
            radius: def.radius,
        })
    }

    /// Current continuous visual dial/wheel position (`shown`) of `toy` in `zone`.
    pub fn vr_toy_shown(&self, zone: usize, toy: usize) -> f32 {
        self.zones
            .get(zone)
            .and_then(Option::as_ref)
            .and_then(|rt| rt.toys.get(toy))
            .map_or(0.0, |t| t.shown())
    }

    /// Current continuous accumulated state turns (`turns`) of `toy` in `zone` (`O(1)`).
    pub fn vr_toy_turns(&self, zone: usize, toy: usize) -> f32 {
        self.zones
            .get(zone)
            .and_then(Option::as_ref)
            .and_then(|rt| rt.toys.get(toy))
            .map_or(0.0, |t| t.turns())
    }

    /// Fast `O(1)` query returning `(focus, radius)` if `toy` is a push/poke button (not a wheel
    /// or `>= 8.5 cm` hinged lever).
    pub fn vr_toy_button_target(&self, zone: usize, world: &World, toy: usize) -> Option<(Vec3, f32)> {
        let loaded = world.zone(zone)?;
        if loaded.zone.gameplay.toys.get(toy)?.wheel.is_some() {
            return None;
        }
        match self.vr_toy_mechanism(zone, world, toy)? {
            VrMechanism::Button { focus, radius } => Some((focus, radius)),
            VrMechanism::Wheel { .. } | VrMechanism::Lever { .. } => None,
        }
    }

    /// Continuously turns `toy`'s wheel/dial by `delta_states` (`1.0` = one notch/state), firing
    /// mechanical sounds and triggers whenever a notch boundary is crossed. Returns the current
    /// discrete state index.
    pub fn vr_turn_toy_wheel(
        &mut self,
        zone: usize,
        world: &World,
        toy: usize,
        delta_states: f32,
    ) -> Option<u8> {
        let loaded = world.zone(zone)?;
        let runtime = self.zones.get_mut(zone)?.as_mut()?;
        runtime.turn(&loaded.zone.gameplay, toy, delta_states);
        runtime.toys.get(toy).map(|t| t.state)
    }

    /// Settles `toy`'s wheel/dial onto its nearest state notch on hand release and completes any
    /// dial combination (`Code`) that has now come right.
    pub fn vr_settle_toy(&mut self, zone: usize, world: &mut World, toy: usize) -> bool {
        let step_to_complete = {
            let (Some(loaded), Some(runtime)) = (
                world.zone(zone),
                self.zones.get_mut(zone).and_then(Option::as_mut),
            ) else {
                return false;
            };
            let gameplay = &loaded.zone.gameplay;
            runtime.settle(toy);
            let puzzle = self.session.puzzle(zone);
            runtime.cracked(gameplay, |step| puzzle.is_done(step))
        };
        if let Some(step) = step_to_complete {
            return self.vr_complete_step(zone, world, step);
        }
        false
    }

    /// Sets or clears the live VR lever-drag preview applied during [`Play::write`].
    pub fn vr_set_lever_preview(&mut self, preview: Option<VrLeverPreview>) {
        self.vr_lever_preview = preview;
    }

    /// Sets or clears an in-flight world-space pose override for the waiting goggles during a
    /// gravity-glove flick catch.
    pub fn vr_set_goggles_flight_pose(&mut self, pose: Option<Pose3>) {
        self.vr_goggles_pose = pose;
    }

    /// Completes a hinged lever `fixture` in `zone` that the player physically pulled to `at_k`
    /// (`0.0..=1.0`), advancing the lever's own `Turn` clock to `at_k` so it finishes smoothly
    /// without snapping back to `0.0`.
    pub fn vr_complete_lever_fixture(
        &mut self,
        zone: usize,
        world: &mut World,
        fixture: usize,
        at_k: f32,
    ) -> bool {
        self.vr_lever_preview = None;
        let Some((step, parts)) = world
            .zone(zone)
            .and_then(|z| z.zone.gameplay.fixtures.get(fixture))
            .map(|def| (def.step, def.parts.clone()))
        else {
            return false;
        };
        let done = self.vr_complete_step(zone, world, step);
        if done
            && let (Some(loaded), Some(runtime)) = (
                world.zone(zone),
                self.zones.get_mut(zone).and_then(Option::as_mut),
            )
        {
            runtime.advance_lever_clocks(&loaded.zone.gameplay, Trigger::Step(step), &parts, at_k);
        }
        done
    }

    /// Sets a 2-state hinged `toy` (`lamp switch`, `locker door`) directly to `want_state` (`0` or
    /// `1`) when pulled across its threshold in VR.
    pub fn vr_set_toy_binary_state(
        &mut self,
        zone: usize,
        world: &mut World,
        toy: usize,
        want_state: u8,
        at_k: f32,
    ) -> bool {
        self.vr_lever_preview = None;
        let cur = self
            .zones
            .get(zone)
            .and_then(Option::as_ref)
            .and_then(|rt| rt.toys.get(toy))
            .map(|t| t.state);
        if cur == Some(want_state) {
            return false;
        }
        let used = self.vr_use_toy(zone, world, toy);
        if used
            && want_state == 1
            && let (Some(loaded), Some(runtime)) = (
                world.zone(zone),
                self.zones.get_mut(zone).and_then(Option::as_mut),
            )
            && let Some(def) = loaded.zone.gameplay.toys.get(toy)
        {
            runtime.advance_lever_clocks(
                &loaded.zone.gameplay,
                Trigger::Toy { toy, state: 1 },
                &def.parts,
                at_k,
            );
        }
        used
    }

    /// Applies any active VR lever preview or in-flight goggles pose to `scene` after
    /// `ZoneRuntime::write`.
    pub(crate) fn write_vr_preview(&self, scene: &mut Scene, gameplay: &Gameplay) {
        if !self.vr_mode {
            return;
        }
        if let Some(preview) = self.vr_lever_preview {
            let (trigger, parts, k) = match preview {
                VrLeverPreview::Fixture { fixture, k } => {
                    let Some(def) = gameplay.fixtures.get(fixture) else {
                        return;
                    };
                    (Trigger::Step(def.step), def.parts.as_slice(), k.clamp(0.0, 1.0))
                }
                VrLeverPreview::Toy { toy, k } => {
                    let Some(def) = gameplay.toys.get(toy) else {
                        return;
                    };
                    (
                        Trigger::Toy { toy, state: 1 },
                        def.parts.as_slice(),
                        k.clamp(0.0, 1.0),
                    )
                }
            };
            for effect in &gameplay.effects {
                if effect.trigger == trigger
                    && let EffectKind::Turn { node, .. } | EffectKind::Move { node, .. } =
                        effect.kind
                    && parts.contains(&node)
                {
                    apply_by_hand(scene, &effect.kind, k, 0.0);
                }
            }
        }
        if let (true, Some(pose), Some(found)) = (
            self.signals.waiting(),
            self.vr_goggles_pose,
            gameplay.goggles.as_ref(),
        ) {
            for &part in &found.parts {
                if let Some(t) = scene.transform_mut(part) {
                    t.position = pose.position;
                    t.rotation = pose.rotation;
                }
            }
        }
    }
}

fn find_lever_turn(
    scene: &Scene,
    gameplay: &Gameplay,
    trigger: Trigger,
    parts: &[NodeId],
    fallback_focus: Vec3,
    current_k: f32,
    reversible: bool,
) -> Option<VrMechanism> {
    // Prefer the last matching node in `parts` (typically the grip bar / knob mesh).
    let mut chosen = None;
    for &part in parts {
        for effect in &gameplay.effects {
            if effect.trigger == trigger
                && let EffectKind::Turn {
                    node,
                    base,
                    axis,
                    angle,
                } = effect.kind
                && node == part
                && angle.abs() > 0.05
            {
                chosen = Some((node, base, axis, angle));
            }
        }
    }
    let (node, base, axis, angle) = chosen?;
    let pivot = node_world_pos(scene, node).unwrap_or(fallback_focus);
    let ax = axis.normalize_or(Vec3::X);
    // Tiny `< 8.5 cm` wall rocker toggles (e.g. Landing Hall's Bakelite light switch) behave as
    // tactile fingertip push-buttons (`VrMechanism::Button`), while real `>= 8.5 cm` levers,
    // knife switches, and locker doors expose a physical pull arc (`VrMechanism::Lever`).
    let grip_offset = mesh_far_tip(scene, node)
        .map(|local_tip| base * local_tip)
        .filter(|off| (off - ax * off.dot(ax)).length() >= 0.085)?;
    Some(VrMechanism::Lever {
        pivot,
        axis: ax,
        angle,
        grip_offset,
        current_k,
        reversible,
    })
}

fn mesh_rim_radius(scene: &Scene, node: NodeId, axis: Vec3) -> Option<f32> {
    let entry = scene.meshes().iter().find(|m| m.node == node)?;
    let Geometry::Custom(data) = &entry.geometry else {
        return None;
    };
    let aabb = data.local_aabb()?;
    let rot = if scene.graph().is_live(node) {
        scene.world_matrix(node).to_scale_rotation_translation().1
    } else {
        Quat::IDENTITY
    };
    let u = ortho_unit(axis);
    let v = axis.cross(u).normalize_or(Vec3::Y);
    let c = rot * aabb.center();
    let h = aabb.half_extents();
    let rx = rot * Vec3::X;
    let ry = rot * Vec3::Y;
    let rz = rot * Vec3::Z;
    let support = |dir: Vec3| {
        c.dot(dir).abs()
            + h.x * rx.dot(dir).abs()
            + h.y * ry.dot(dir).abs()
            + h.z * rz.dot(dir).abs()
    };
    let r = support(u).max(support(v));
    (r > 1e-2).then(|| (r - 0.013).max(0.032))
}

fn mesh_far_tip(scene: &Scene, node: NodeId) -> Option<Vec3> {
    let entry = scene.meshes().iter().find(|m| m.node == node)?;
    let Geometry::Custom(data) = &entry.geometry else {
        return None;
    };
    let aabb = data.local_aabb()?;
    let c = aabb.center();
    let h = aabb.half_extents();
    if h.max_element() < 1e-3 && c.length() < 1e-3 {
        return None;
    }
    if c.length() >= h.max_element() * 0.65 {
        return Some(c);
    }
    let axis_tip = |lo: f32, hi: f32, mid: f32| {
        if hi.abs() > lo.abs() * 2.2 {
            hi * 0.88
        } else if lo.abs() > hi.abs() * 2.2 {
            lo * 0.88
        } else {
            mid
        }
    };
    Some(Vec3::new(
        axis_tip(aabb.min.x, aabb.max.x, c.x),
        axis_tip(aabb.min.y, aabb.max.y, c.y),
        axis_tip(aabb.min.z, aabb.max.z, c.z),
    ))
}

fn node_world_pos(scene: &Scene, node: NodeId) -> Option<Vec3> {
    scene
        .graph()
        .is_live(node)
        .then(|| scene.world_matrix(node).to_scale_rotation_translation().2)
}

fn ortho_unit(axis: Vec3) -> Vec3 {
    let seed = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    axis.cross(seed).normalize_or(Vec3::X)
}
