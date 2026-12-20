//! What a rider sees of the room ahead: until the end of the tube is reached, no more than shows
//! through its lip. The rest would be drawn for nothing, and where the room has a mirror of water,
//! drawn twice.

use relic::prelude::*;

use super::{Game, Mode, Stage};
use crate::links::LINKS;
use crate::world::World;
use crate::zone::{Chute, Gate};

/// How much larger than the lip the opening is taken to be, and by how much everything in the
/// room is taken to reach beyond its bounds (water and cloth move in their shaders), in metres.
const RIM: f32 = 0.12;
const SWAY: f32 = 0.3;
/// Nearer to the lip than this the whole room is drawn.
const NEAR: f32 = 0.35;
const SIDES: usize = 8;

/// The open end of a tube, seen from inside: where it is, and the way out.
#[derive(Clone, Copy, Debug)]
struct Lip {
    at: Vec3,
    out: Vec3,
    radius: f32,
}

/// The way of all lines of sight through a [`Lip`]: the planes round them, each through the eye.
#[derive(Clone, Copy, Debug)]
struct Sight {
    eye: Vec3,
    lip: Lip,
    /// Out of the way of sight.
    sides: [Vec3; SIDES],
}

impl Lip {
    fn of(chute: &Chute) -> Option<Self> {
        let [.., before, at] = chute.path[..] else {
            return None;
        };
        Some(Self {
            at,
            out: (at - before).try_normalize()?,
            radius: chute.radius + RIM,
        })
    }

    /// The way out for someone in the tube; `None` at its end and beyond, who sees everything.
    fn sight(self, eye: Vec3) -> Option<Sight> {
        let to = self.at - eye;
        if to.dot(self.out) < NEAR {
            return None;
        }
        let right = self.out.any_orthonormal_vector();
        let up = self.out.cross(right);
        let sides = std::array::from_fn(|k| {
            let (sin, cos) = (k as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
            let off = right * cos + up * sin;
            let side = (to + off * self.radius).cross(self.out.cross(off));
            // The middle of the lip is inside.
            side.normalize_or_zero() * -side.dot(to).signum()
        });
        Some(Sight {
            eye,
            lip: self,
            sides,
        })
    }
}

/// A box: its middle, and from there to its sides.
type Bounds = (Vec3, Vec3);

/// `local` where `world` puts it.
fn moved((middle, half): Bounds, world: Mat4) -> Bounds {
    let reach = world.x_axis.truncate().abs() * half.x
        + world.y_axis.truncate().abs() * half.y
        + world.z_axis.truncate().abs() * half.z;
    (world.transform_point3(middle), reach + Vec3::splat(SWAY))
}

impl Sight {
    /// Whether no line of sight comes near `bounds`.
    fn misses(&self, (middle, half): Bounds) -> bool {
        self.sides
            .iter()
            .any(|side| (middle - self.eye).dot(*side) > half.dot(side.abs()))
    }

    /// Whether `bounds` are in the room, all of them; what is not may be the tube itself.
    fn beyond(&self, (middle, half): Bounds) -> bool {
        (middle - self.lip.at).dot(self.lip.out) > half.dot(self.lip.out.abs())
    }
}

/// Everything of a room that may be left out for a rider on the way in.
pub(super) struct Peek {
    zone: usize,
    lip: Lip,
    /// Meshes that cast no shadow and carry nothing else, each with its own bounds and whether
    /// it is left out now.
    parts: Vec<(NodeId, Bounds, bool)>,
    /// The waters that mirror the room, and the heights of those in sight.
    mirrors: Vec<(NodeId, Bounds)>,
    heights: Vec<f32>,
    /// Whether anything is left out.
    looking: bool,
}

impl Peek {
    /// One for each zone of `world` whose way in says that it is closed.
    pub(super) fn all(world: &World) -> Vec<Self> {
        (world.zones.iter().enumerate())
            .filter_map(|(zone, loaded)| {
                let room = &loaded.as_ref()?.zone;
                let Some(Gate::Chute(chute)) = &room.way_in else {
                    return None;
                };
                let lip = Lip::of(chute).filter(|_| chute.closed)?;
                let scene = &room.scene;
                let parents: std::collections::HashSet<NodeId> =
                    scene.graph().iter().filter_map(|(_, n)| n.parent).collect();
                let parts = (scene.meshes().iter())
                    .filter(|mesh| !mesh.cast_shadow && !parents.contains(&mesh.node))
                    .filter(|mesh| !room.gameplay.shows(mesh.node))
                    .filter_map(|mesh| {
                        let local = mesh.geometry.local_aabb()?;
                        let bounds = ((local.min + local.max) * 0.5, local.max - local.min);
                        Some((mesh.node, (bounds.0, bounds.1 * 0.5), false))
                    })
                    .collect();
                let mirrors: Vec<_> = (scene.waters().iter())
                    .filter(|water| water.surface.planar_reflection)
                    .map(|water| {
                        let half = Vec3::new(water.size.x, 0.0, water.size.y) * 0.5;
                        (water.node, (Vec3::ZERO, half))
                    })
                    .collect();
                Some(Self {
                    zone,
                    lip,
                    parts,
                    heights: Vec::with_capacity(mirrors.len()),
                    mirrors,
                    looking: false,
                })
            })
            .collect()
    }

    /// Leaves out of `scene` what someone in the tube at `eye` cannot see, and brings back what
    /// they can; everything, if nobody is in the tube.
    fn look(&mut self, scene: &mut Scene, eye: Option<Vec3>) {
        let sight = eye.and_then(|eye| self.lip.sight(eye));
        if sight.is_none() && !self.looking {
            return;
        }
        self.looking = sight.is_some();
        self.heights.clear();
        for &(node, local) in &self.mirrors {
            let bounds = moved(local, scene.world_matrix(node));
            let seen = sight.is_none_or(|sight| !sight.misses(bounds));
            if seen && scene.graph().world_visible(node) {
                self.heights.push(bounds.0.y);
            }
            if let Some(water) = scene.water_mut(node) {
                water.surface.planar_reflection = seen;
            }
        }
        for (node, local, out) in &mut self.parts {
            let hide = sight.is_some_and(|sight| {
                let (middle, half) = moved(*local, scene.world_matrix(*node));
                let in_water = |height: f32| (middle.with_y(2.0 * height - middle.y), half);
                sight.beyond((middle, half))
                    && sight.misses((middle, half))
                    && (self.heights.iter()).all(|height| sight.misses(in_water(*height)))
            });
            if hide {
                // What the room itself has put away is for the room to bring back.
                if scene.graph().world_visible(*node) {
                    scene.set_visible(*node, false);
                    *out = true;
                }
            } else if std::mem::take(out) {
                scene.set_visible(*node, true);
            }
        }
    }

    /// How many meshes are left out.
    #[cfg(test)]
    fn left_out(&self) -> usize {
        self.parts.iter().filter(|(.., out)| *out).count()
    }
}

impl Game {
    /// Leaves out what the rider cannot see yet of the room ahead. Call it last of all that
    /// prepares a frame: everything else is to find its things as it left them.
    pub(super) fn peek(&mut self) {
        let into = match (self.mode, self.stage()) {
            (Mode::Ride { link, .. }, Stage::Zone(zone)) if LINKS[link].to == zone => Some(zone),
            _ => None,
        };
        let eye = into.and_then(|_| self.eye()).map(|eye| eye.at);
        for peek in &mut self.peeks {
            let room = self.world.zones.get_mut(peek.zone);
            if let Some(room) = room.and_then(Option::as_mut) {
                let eye = eye.filter(|_| into == Some(peek.zone));
                peek.look(&mut room.zone.scene, eye);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::BakeQuality;
    use crate::world::LoadOptions;
    use crate::zones;

    fn lip() -> Lip {
        let path = vec![Vec3::new(0.0, 2.0, 9.0), Vec3::new(0.0, 2.0, 6.0)];
        Lip::of(&Chute::new(path)).expect("a way out")
    }

    /// Straight ahead is seen, beside the tube is not, and at the end of it everything is.
    #[test]
    fn only_what_is_ahead_shows_through_the_lip() {
        let sight = lip().sight(Vec3::new(0.0, 2.0, 11.0)).expect("inside");
        let at = |x: f32, y: f32, z: f32| (Vec3::new(x, y, z), Vec3::splat(0.2));
        assert!(!sight.misses(at(0.0, 2.0, -5.0)));
        assert!(!sight.misses(at(2.5, 2.0, -5.0)), "the opening widens");
        assert!(sight.misses(at(6.0, 2.0, -5.0)));
        assert!(sight.misses(at(0.0, 6.5, -5.0)));
        assert!(sight.beyond(at(0.0, 2.0, 5.0)) && !sight.beyond(at(0.0, 2.0, 5.9)));
        assert!(lip().sight(Vec3::new(0.0, 2.0, 6.2)).is_none());
        assert!(lip().sight(Vec3::new(0.0, 2.0, 1.0)).is_none());
    }

    /// Much of the hall is left out for someone deep in the tube, less for someone near its end,
    /// and all of it is as it was once they are out.
    #[test]
    fn the_hall_comes_back_as_it_was() {
        let world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(zones::HALL),
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("the zone builds");
        let mut world = world;
        let mut peeks = Peek::all(&world);
        assert_eq!(peeks.len(), 1, "the hall's way in is closed");
        let peek = &mut peeks[0];
        let room = world.zones[zones::HALL].as_mut().expect("loaded");
        let scene = &mut room.zone.scene;
        let shown = |scene: &Scene| -> Vec<bool> {
            (scene.meshes().iter())
                .map(|mesh| scene.graph().world_visible(mesh.node))
                .collect()
        };
        let before = shown(scene);
        let all = before.iter().filter(|shown| **shown).count();
        let from = |far: f32| Some(peek.lip.at - peek.lip.out * far);
        let (deep, near, end) = (from(6.0), from(1.0), from(0.0));
        peek.look(scene, deep);
        let left = peek.left_out();
        assert!(left * 4 > all, "{left} of {all} left out");
        peek.look(scene, near);
        assert!(peek.left_out() < left);
        peek.look(scene, end);
        assert_eq!(shown(scene), before);
        assert!(scene.waters().iter().all(|w| w.surface.planar_reflection));
    }
}
