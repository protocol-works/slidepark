//! The long straight of a ride: the axes of everything that is built along it, and where on it the
//! rider is.
//!
//! What stands there is laid out as `x` metres along the straight, `y` up from the middle of the
//! tube and `z` to the rider's right. The floor of the tube is [`FLOOR`] metres down.

use relic::prelude::*;

use super::super::rail::Rail;
use super::RADIUS;

/// The node that goes with the rider.
pub(super) const RIDER: &str = "rider";
/// The height of the bottom of the tube.
pub(super) const FLOOR: f32 = -RADIUS;

/// The top of whatever lines the tube on the straight: what the trolley runs on.
pub(super) const GROUND: f32 = FLOOR + 0.06;

/// The long straight.
#[derive(Clone, Debug)]
pub(super) struct Line {
    /// Where it starts and ends along the rail of the course, in metres.
    pub(super) from: f32,
    pub(super) to: f32,
    /// Its axes: where it starts, the way it runs, up and to the right.
    pub(super) origin: Vec3,
    pub(super) along: Vec3,
    pub(super) up: Vec3,
    pub(super) right: Vec3,
    /// How high the rail runs over the straight between its ends, at every metre: a ride may be
    /// steeper here and flatter there.
    heights: Vec<f32>,
    /// The node that goes with the rider.
    pub(super) rider: Option<NodeId>,
}

impl Line {
    /// The straight of about `length` metres after the first platform and bend of `rail`.
    pub(super) fn find(rail: &Rail, length: f32) -> Self {
        const STEP: f32 = 0.1;
        let heading = |s: f32| rail.tangent(s).with_y(0.0).normalize_or(Vec3::X);
        let middle =
            super::PLATFORM.0 + super::BEND_IN.0 * super::BEND_IN.1.to_radians() + length * 0.5;
        let ahead = heading(middle);
        let straight = |s: f32| heading(s).dot(ahead) > 0.999_9;
        let (mut from, mut to) = (middle, middle);
        while from > STEP && straight(from - STEP) {
            from -= STEP;
        }
        while to < rail.length() - STEP && straight(to + STEP) {
            to += STEP;
        }
        let (a, b) = (rail.position(from), rail.position(to));
        let along = (b - a).normalize_or(Vec3::X);
        let right = along.cross(Vec3::Y).normalize_or(Vec3::Z);
        let up = right.cross(along);
        let heights = (0..=(to - from).ceil() as u32)
            .map(|i| (rail.position((from + i as f32).min(to)) - a).dot(up))
            .collect();
        Self {
            from,
            to,
            origin: a,
            along,
            up,
            right,
            heights,
            rider: None,
        }
    }

    pub(super) fn length(&self) -> f32 {
        self.to - self.from
    }

    /// From the straight's axes to the scene's.
    pub(super) fn place(&self) -> Mat4 {
        Mat4::from_cols(
            self.along.extend(0.0),
            self.up.extend(0.0),
            self.right.extend(0.0),
            self.origin.extend(1.0),
        )
    }

    /// The point `p` of the scene in the straight's axes.
    pub(super) fn local(&self, p: Vec3) -> Vec3 {
        let d = p - self.origin;
        Vec3::new(d.dot(self.along), d.dot(self.up), d.dot(self.right))
    }

    /// How high the rail runs over the straight at `x`.
    pub(super) fn height(&self, x: f32) -> f32 {
        let last = self.heights.len() - 1;
        let x = x.clamp(0.0, last as f32);
        let i = (x as usize).min(last.saturating_sub(1));
        let (a, b) = (self.heights[i], self.heights[(i + 1).min(last)]);
        a + (b - a) * (x - i as f32)
    }

    /// Adds `mesh`, laid out in the straight's axes, to the scene.
    pub(super) fn put(
        &self,
        scene: &mut Scene,
        mut mesh: MeshData,
        look: ShaderMaterial,
        name: &str,
    ) -> NodeId {
        // Moved here rather than by its node: whoever checks what is in the tube's way reads the
        // mesh alone.
        let place = self.place();
        for v in &mut mesh.vertices {
            v.pos = place.transform_point3(Vec3::from(v.pos)).to_array();
            v.normal = place.transform_vector3(Vec3::from(v.normal)).to_array();
        }
        scene.add(
            Mesh::from_shader(Geometry::custom(mesh), look)
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false),
        )
    }

    /// The same for what the engine lights.
    pub(super) fn stand(
        &self,
        scene: &mut Scene,
        mesh: MeshData,
        material: StandardMaterial,
        name: &str,
    ) -> NodeId {
        scene.add(
            Mesh::new(Geometry::custom(mesh), material)
                .with_name(name)
                .with_transform(self.transform(Vec3::ZERO))
                .with_cast_shadow(false),
        )
    }

    /// Where something stands that is at `at` in the straight's axes and faces along it.
    pub(super) fn transform(&self, at: Vec3) -> Transform {
        let place = self.place();
        let (_, rotation, _) = place.to_scale_rotation_translation();
        Transform::from_translation(place.transform_point3(at)).with_rotation(rotation)
    }
}

/// Follows the rider along the straight. The node that goes with the rider is moved after
/// everything else, so it is a frame behind: where it will be is worked out from its pace.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Follow {
    seen: Option<(f32, f32)>,
    /// Metres along the straight now, and metres per second.
    pub(super) x: f32,
    pub(super) pace: f32,
}

impl Follow {
    /// Takes the rider's place at `time` from the scene. Before the straight it counts up to
    /// nothing, after it on from its end.
    pub(super) fn step(&mut self, scene: &mut Scene, line: &Line, time: f32) {
        if let Some(at) = line.rider.and_then(|node| place_of(scene, node)) {
            self.see(line.local(at), line.length(), time);
        }
    }

    /// The same along a piece of `rail` that bends: metres are counted from `from` on.
    pub(super) fn step_rail(
        &mut self,
        scene: &mut Scene,
        rider: NodeId,
        rail: &Rail,
        from: f32,
        time: f32,
    ) {
        let Some(at) = place_of(scene, rider) else {
            return;
        };
        // They were last seen near here; on a new ride, anywhere.
        let near = self.seen.map_or(0.0, |(x, _)| x + from);
        let best = |low: f32, high: f32, step: f32| {
            let count = ((high - low) / step).ceil().max(1.0) as u32;
            (0..=count)
                .map(|i| (low + i as f32 * step).clamp(0.0, rail.length()))
                .min_by(|a, b| {
                    let far = |s: f32| rail.position(s).distance_squared(at);
                    far(*a).total_cmp(&far(*b))
                })
                .unwrap_or(low)
        };
        let mut s = best(near - 1.0, near + 2.0, 0.2);
        if rail.position(s).distance(at) > 0.6 {
            s = best(0.0, rail.length(), 0.5);
        }
        let s = best(s - 0.3, s + 0.3, 0.02);
        self.at(s - from, time);
    }

    fn see(&mut self, at: Vec3, length: f32, time: f32) {
        // Off to the side is somewhere in a bend: only its end of the straight matters.
        let x = if at.z.abs() < 0.6 && at.y.abs() < 4.0 {
            at.x
        } else if at.x < length * 0.5 {
            at.x.min(-0.5) - at.z.abs()
        } else {
            at.x.max(length + 0.5) + at.z.abs()
        };
        self.at(x, time);
    }

    fn at(&mut self, x: f32, time: f32) {
        if let Some((before, then)) = self.seen {
            let dt = time - then;
            if dt > 1e-5 {
                let pace = (x - before) / dt;
                // A jump is a new ride, not a pace.
                self.pace = if pace.abs() < 25.0 { pace } else { 0.0 };
                self.seen = Some((x, time));
                self.x = x + self.pace * dt;
            }
        } else {
            self.seen = Some((x, time));
            self.x = x;
        }
    }
}

/// Where `node` is.
fn place_of(scene: &mut Scene, node: NodeId) -> Option<Vec3> {
    scene.transform_mut(node).map(|t| t.position)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rider_is_seen_where_the_picture_will_show_them() {
        let mut follow = Follow::default();
        for i in 0..20 {
            let t = i as f32 / 60.0;
            // The node is where the rider was a frame ago.
            follow.see(Vec3::new(7.0 * (t - 1.0 / 60.0), 0.0, 0.0), 50.0, t);
            if i > 1 {
                assert!((follow.x - 7.0 * t).abs() < 1e-3, "{} at {t}", follow.x);
            }
        }
        // Asked twice at one time, it says the same.
        let x = follow.x;
        follow.see(Vec3::new(2.0, 0.0, 0.0), 50.0, 19.0 / 60.0);
        assert_eq!(follow.x, x);
    }
}
