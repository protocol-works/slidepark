//! The moving state of one zone's interactive things: where every item is, the rigid bodies
//! of the loose ones, how far each scene effect has run, and what the puzzle has made solid.

use relic::physics::{PhysicsShape, PhysicsWorld, RigidBody, RigidBodyId};
use relic::prelude::*;

use super::spec::{Effect, EffectKind, Gameplay, Item, Pose3, Trigger};
use crate::zone::Collider;

/// Seconds a placed item takes to slide into its socket.
const SEAT_SECONDS: f32 = 0.22;

/// Where an item is.
#[derive(Clone, Copy, Debug)]
pub enum Place {
    /// Lying about as a rigid body.
    Loose(RigidBodyId),
    /// In the player's hands.
    Held,
    /// Fitted in a socket, sliding in from `from` for the first moments.
    Placed {
        /// Index of the socket.
        socket: usize,
        /// Where it was let go.
        from: Pose3,
        /// Seconds since then.
        t: f32,
    },
}

/// One item's state.
#[derive(Clone, Copy, Debug)]
pub struct ItemState {
    /// Where it is drawn.
    pub pose: Pose3,
    /// What holds it there.
    pub place: Place,
}

/// A fixed body for `collider`.
fn fixed_body(collider: &Collider) -> RigidBody {
    match collider {
        Collider::Box {
            center,
            half_extents,
            rotation,
        } => RigidBody::fixed(PhysicsShape::box_shape(
            half_extents.abs().max(Vec3::splat(0.005)),
        ))
        .with_position(*center)
        .with_rotation(*rotation),
        Collider::Mesh {
            mesh,
            position,
            rotation,
            scale,
        } => RigidBody::fixed(PhysicsShape::trimesh_scaled(mesh.clone(), *scale))
            .with_position(*position)
            .with_rotation(*rotation),
    }
}

/// A rigid body for `item` at `pose`.
fn loose_body(item: &Item, pose: Pose3) -> RigidBody {
    RigidBody::dynamic(
        PhysicsShape::box_shape(item.half.abs().max(Vec3::splat(0.01))),
        item.mass.max(0.05),
    )
    .with_position(pose.position)
    .with_rotation(pose.rotation)
    .with_friction(0.85)
    .with_restitution(0.12)
    .with_damping(0.08, 0.6)
}

/// Smoothstep.
fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The moving state of one zone.
pub struct ZoneRuntime {
    /// The zone's static colliders plus the bodies of the loose items. The player does not
    /// collide with it: loose things are small, and a carried one must not block the way.
    props: PhysicsWorld,
    /// Items, by index.
    pub items: Vec<ItemState>,
    /// Per effect: seconds since its trigger, `None` before.
    clocks: Vec<Option<f32>>,
    /// Per effect: accumulated phase of a scroll or spin.
    phases: Vec<f32>,
    /// Bodies of the closed gate in the player's collision world.
    gate: Vec<RigidBodyId>,
    /// Per socket: the body it made solid in the player's collision world.
    solids: Vec<Option<RigidBodyId>>,
    /// Anything below this height has left the world.
    floor: f32,
}

impl ZoneRuntime {
    /// The starting state: every item at home and asleep, the gate closed. `walkers` is the
    /// collision world the player moves in.
    pub fn new(gameplay: &Gameplay, walkers: &mut PhysicsWorld) -> Self {
        let mut props = walkers.clone();
        let floor = props
            .bodies()
            .map(|(_, body)| body.world_aabb().min.y)
            .fold(0.0_f32, f32::min)
            - 3.0;
        let items = gameplay
            .items
            .iter()
            .map(|item| {
                let mut body = loose_body(item, item.home);
                body.sleeping = true;
                ItemState {
                    pose: item.home,
                    place: Place::Loose(props.add_body(body)),
                }
            })
            .collect();
        let gate = gameplay
            .gate
            .iter()
            .map(|c| walkers.add_body(fixed_body(c)))
            .collect();
        Self {
            props,
            items,
            clocks: vec![None; gameplay.effects.len()],
            phases: vec![0.0; gameplay.effects.len()],
            gate,
            solids: vec![None; gameplay.sockets.len()],
            floor,
        }
    }

    /// Undoes everything this runtime added to the player's collision world.
    pub fn retire(&mut self, walkers: &mut PhysicsWorld) {
        for id in self
            .gate
            .drain(..)
            .chain(self.solids.iter_mut().filter_map(Option::take))
        {
            walkers.remove_body(id);
        }
    }

    /// The world a carried item is kept out of.
    pub fn props(&self) -> &PhysicsWorld {
        &self.props
    }

    /// Takes item `index` out of the world and into the hands. Returns where it was.
    pub fn pick_up(&mut self, index: usize) -> Option<Pose3> {
        let state = self.items.get_mut(index)?;
        let Place::Loose(body) = state.place else {
            return None;
        };
        self.props.remove_body(body);
        state.place = Place::Held;
        Some(state.pose)
    }

    /// Lets item `index` go at `pose` with the given velocities.
    pub fn release(
        &mut self,
        gameplay: &Gameplay,
        index: usize,
        pose: Pose3,
        linear: Vec3,
        angular: Vec3,
    ) {
        let (Some(state), Some(item)) = (self.items.get_mut(index), gameplay.items.get(index))
        else {
            return;
        };
        let body = loose_body(item, pose)
            .with_velocity(linear)
            .with_angular_velocity(angular);
        state.pose = pose;
        state.place = Place::Loose(self.props.add_body(body));
    }

    /// Fits item `index` into `socket`, making the socket's collider solid for the player.
    pub fn place(
        &mut self,
        gameplay: &Gameplay,
        index: usize,
        socket: usize,
        walkers: &mut PhysicsWorld,
    ) {
        let Some(state) = self.items.get_mut(index) else {
            return;
        };
        if let Place::Loose(body) = state.place {
            self.props.remove_body(body);
        }
        state.place = Place::Placed {
            socket,
            from: state.pose,
            t: 0.0,
        };
        if let (Some(slot), Some(collider)) = (
            self.solids.get_mut(socket),
            gameplay.sockets.get(socket).and_then(|s| s.solid.as_ref()),
        ) && slot.is_none()
        {
            *slot = Some(walkers.add_body(fixed_body(collider)));
            self.props.add_body(fixed_body(collider));
        }
    }

    /// Opens the gate for the player.
    pub fn open_gate(&mut self, walkers: &mut PhysicsWorld) {
        for id in self.gate.drain(..) {
            walkers.remove_body(id);
        }
    }

    /// Starts every effect waiting on `trigger`.
    pub fn fire(&mut self, gameplay: &Gameplay, trigger: Trigger) {
        for (clock, effect) in self.clocks.iter_mut().zip(&gameplay.effects) {
            if effect.trigger == trigger && clock.is_none() {
                *clock = Some(0.0);
            }
        }
    }

    /// Advances the loose items, the seating of placed ones and the effects by `dt`.
    pub fn step(&mut self, dt: f32, gameplay: &Gameplay) {
        let awake = self.items.iter().any(|s| match s.place {
            Place::Loose(id) => self.props.body(id).is_some_and(|b| !b.sleeping),
            _ => false,
        });
        if awake {
            self.props.step(dt);
        }
        for (state, item) in self.items.iter_mut().zip(&gameplay.items) {
            match &mut state.place {
                Place::Loose(id) => {
                    let Some(body) = self.props.body(*id) else {
                        continue;
                    };
                    state.pose = Pose3::new(body.position, body.rotation);
                    if !(body.position.is_finite() && body.position.y > self.floor) {
                        // Out of the world: back where it started.
                        self.props.remove_body(*id);
                        let mut body = loose_body(item, item.home);
                        body.sleeping = true;
                        state.pose = item.home;
                        *id = self.props.add_body(body);
                    }
                }
                Place::Held => {}
                Place::Placed { socket, from, t } => {
                    *t += dt;
                    if let Some(rest) = gameplay.sockets.get(*socket).map(|s| s.rest) {
                        let k = ease(*t / SEAT_SECONDS);
                        state.pose = Pose3::new(
                            from.position.lerp(rest.position, k),
                            from.rotation.slerp(rest.rotation, k),
                        );
                    }
                }
            }
        }
        for ((clock, phase), effect) in self
            .clocks
            .iter_mut()
            .zip(&mut self.phases)
            .zip(&gameplay.effects)
        {
            if let Some(t) = clock {
                *t += dt;
                *phase += dt * progress(effect, Some(*t));
            }
        }
    }

    /// Whether any loose item is still moving.
    #[cfg(test)]
    pub fn busy(&self) -> bool {
        self.items.iter().any(|s| match s.place {
            Place::Loose(id) => self.props.body(id).is_some_and(|b| !b.sleeping),
            Place::Held => true,
            Place::Placed { t, .. } => t < SEAT_SECONDS,
        })
    }

    /// Writes the items and the effects into `scene`. `holding` gives the progress of the
    /// fixture being held, if one is, and `done` says whether a puzzle step is complete.
    pub fn write(
        &self,
        scene: &mut Scene,
        gameplay: &Gameplay,
        holding: Option<(usize, f32)>,
        done: impl Fn(usize) -> bool,
    ) {
        for (state, item) in self.items.iter().zip(&gameplay.items) {
            for part in &item.parts {
                if let Some(transform) = scene.transform_mut(*part) {
                    transform.position = state.pose.position;
                    transform.rotation = state.pose.rotation;
                }
            }
        }
        for ((clock, phase), effect) in self.clocks.iter().zip(&self.phases).zip(&gameplay.effects)
        {
            let k = match effect.trigger {
                Trigger::Holding(fixture) => {
                    let step = gameplay
                        .fixtures
                        .get(fixture)
                        .map_or(usize::MAX, |f| f.step);
                    if done(step) {
                        1.0
                    } else {
                        holding
                            .filter(|(f, _)| *f == fixture)
                            .map_or(0.0, |(_, k)| k)
                    }
                }
                _ => progress(effect, *clock),
            };
            if let EffectKind::TurnItem { item, axis, angle } = effect.kind {
                let turn = Quat::from_axis_angle(axis, angle * k);
                for part in gameplay.items.get(item).map_or(&[][..], |i| &i.parts) {
                    if let Some(transform) = scene.transform_mut(*part) {
                        transform.rotation = turn * transform.rotation;
                    }
                }
            } else if let EffectKind::ShiftItem { item, by } = effect.kind {
                let k = k * k * (3.0 - 2.0 * k);
                for part in gameplay.items.get(item).map_or(&[][..], |i| &i.parts) {
                    if let Some(transform) = scene.transform_mut(*part) {
                        transform.position += by * k;
                    }
                }
            } else {
                apply(scene, &effect.kind, k, *phase);
            }
        }
    }
}

/// How far `effect` has run, `0.0..=1.0`, given the seconds since its trigger.
fn progress(effect: &Effect, clock: Option<f32>) -> f32 {
    match clock {
        None => 0.0,
        Some(t) if effect.seconds <= 0.0 => f32::from(u8::from(t >= effect.delay)),
        Some(t) => ((t - effect.delay) / effect.seconds).clamp(0.0, 1.0),
    }
}

/// Puts the scene in the state `kind` has at progress `k`.
pub fn apply(scene: &mut Scene, kind: &EffectKind, k: f32, phase: f32) {
    match *kind {
        EffectKind::Move { node, from, to } => {
            if let Some(t) = scene.transform_mut(node) {
                t.position = from.lerp(to, ease(k));
            }
        }
        EffectKind::Turn {
            node,
            base,
            axis,
            angle,
        } => {
            if let Some(t) = scene.transform_mut(node) {
                t.rotation = Quat::from_axis_angle(axis, angle * ease(k)) * base;
            }
        }
        // Needs the item's parts: see `ZoneRuntime::write`.
        EffectKind::TurnItem { .. } | EffectKind::ShiftItem { .. } => {}
        EffectKind::Scale { node, from, to } => {
            if let Some(t) = scene.transform_mut(node) {
                t.scale = from.lerp(to, ease(k));
            }
        }
        EffectKind::Show(node) => {
            scene.set_visible(node, k > 0.0);
        }
        EffectKind::Glow { node, from, to } => {
            if let Some(m) = scene.material_mut(node) {
                m.emissive = from + (to - from) * k;
            }
        }
        EffectKind::Scroll { node, rate } => {
            if let Some(m) = scene.material_mut(node) {
                m.uv_offset = [(rate[0] * phase).fract(), (rate[1] * phase).fract()];
            }
        }
        EffectKind::GlowScale { node, from, to } => {
            if let Some(m) = scene.material_mut(node) {
                m.emissive *= from + (to - from) * k;
            }
        }
        EffectKind::SpotScale { index, from, to } => {
            if let Some(light) = scene.spot_lights_mut().get_mut(index) {
                light.intensity *= from + (to - from) * k;
            }
        }
        EffectKind::PointLight { index, from, to } => {
            if let Some(light) = scene.point_lights_mut().get_mut(index) {
                light.intensity = from + (to - from) * k;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::collision_world;

    const DT: f32 = 1.0 / 60.0;

    fn crate_item(home: Vec3) -> Item {
        Item {
            name: "box",
            parts: Vec::new(),
            half: Vec3::new(0.15, 0.1, 0.2),
            home: Pose3::new(home, Quat::IDENTITY),
            mass: 2.0,
            hold: Quat::IDENTITY,
        }
    }

    /// A floor at `y = 0` and a thin wall whose near face is at `z = -3`.
    fn room(item: Item) -> (Gameplay, PhysicsWorld) {
        let walkers = collision_world(&[
            Collider::floor(0.0, 0.0, 30.0, 30.0, 0.0),
            Collider::aabb(Vec3::new(-10.0, 0.0, -3.2), Vec3::new(10.0, 4.0, -3.0)),
        ]);
        let gameplay = Gameplay {
            items: vec![item],
            ..Gameplay::default()
        };
        (gameplay, walkers)
    }

    #[test]
    fn an_item_at_home_sleeps_until_it_is_touched() {
        let (gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        assert!(!rt.busy());
        for _ in 0..60 {
            rt.step(DT, &gameplay);
        }
        assert_eq!(rt.items[0].pose.position, Vec3::new(0.0, 0.1, 0.0));
    }

    #[test]
    fn a_dropped_item_comes_to_rest_on_the_floor_and_sleeps() {
        let (gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        let from = rt.pick_up(0).expect("it is loose");
        assert_eq!(from.position.y, 0.1);
        let tilted = Pose3::new(Vec3::new(1.0, 1.3, 1.0), Quat::from_rotation_z(0.5));
        rt.release(&gameplay, 0, tilted, Vec3::new(0.5, 0.0, -0.3), Vec3::ZERO);
        let mut rested_at = None;
        for tick in 0..600 {
            rt.step(DT, &gameplay);
            let y = rt.items[0].pose.position.y;
            assert!(y > 0.05, "sank into the floor: y = {y} at tick {tick}");
            if rested_at.is_none() && !rt.busy() {
                rested_at = Some(tick as f32 * DT);
            }
        }
        let rested = rested_at.expect("the item goes to sleep");
        assert!(rested < 6.0, "took {rested} s to rest");
        let y = rt.items[0].pose.position.y;
        assert!((0.09..0.22).contains(&y), "rests at y = {y}");
    }

    #[test]
    fn a_thrown_item_does_not_tunnel_through_a_thin_wall() {
        let (gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        rt.pick_up(0);
        let pose = Pose3::new(Vec3::new(0.0, 1.4, -1.6), Quat::IDENTITY);
        rt.release(
            &gameplay,
            0,
            pose,
            Vec3::new(0.0, 1.0, -7.5),
            Vec3::new(3.0, 0.0, 0.0),
        );
        for tick in 0..400 {
            rt.step(DT, &gameplay);
            let p = rt.items[0].pose.position;
            assert!(p.z > -3.0, "through the wall at tick {tick}: z = {}", p.z);
            assert!(p.y > 0.0, "through the floor at tick {tick}: y = {}", p.y);
        }
    }

    #[test]
    fn an_item_that_leaves_the_world_returns_home() {
        let (gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        rt.pick_up(0);
        // Let go beyond the edge of the floor.
        let pose = Pose3::new(Vec3::new(40.0, 1.0, 0.0), Quat::IDENTITY);
        rt.release(&gameplay, 0, pose, Vec3::ZERO, Vec3::ZERO);
        for _ in 0..300 {
            rt.step(DT, &gameplay);
        }
        assert_eq!(rt.items[0].pose.position, Vec3::new(0.0, 0.1, 0.0));
        assert!(!rt.busy());
    }

    #[test]
    fn the_same_throw_replays_exactly() {
        let run = || {
            let (gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
            let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
            rt.pick_up(0);
            let pose = Pose3::new(Vec3::new(0.3, 1.4, 0.0), Quat::from_rotation_x(0.3));
            rt.release(
                &gameplay,
                0,
                pose,
                Vec3::new(1.0, 2.0, -5.0),
                Vec3::new(1.0, 2.0, 0.5),
            );
            (0..300)
                .map(|_| {
                    rt.step(DT, &gameplay);
                    rt.items[0].pose
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn the_gate_blocks_the_player_until_it_is_opened() {
        let (mut gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
        gameplay.gate = vec![Collider::cuboid(Vec3::new(0.0, 1.0, 2.0), Vec3::ONE)];
        let before = walkers.body_count();
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        assert_eq!(walkers.body_count(), before + 1);
        rt.open_gate(&mut walkers);
        assert_eq!(walkers.body_count(), before);
    }
}
