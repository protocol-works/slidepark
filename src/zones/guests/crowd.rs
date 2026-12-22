//! Many guests at once. Everybody shares the same few shapes, so a full house costs hardly more to
//! draw than one person: each shape is one instanced mesh, and a guest is a place in each.

use relic::prelude::*;

use super::model::{Dress, Hat, ROUND, Shapes, cotton, leather, ribbon};
use super::{Bearing, Manner};
use crate::interact::things::Stuff;

/// The hats there are, in the order of their meshes.
const HATS: [Hat; 4] = [Hat::Bowler, Hat::Top, Hat::Trilby, Hat::Cloche];

/// Which part of a posture a shape follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Limb {
    /// The body somebody has while they are like this.
    Body(Bearing),
    Hat,
    Upper,
    Fore,
}

/// One shape, and who has it.
#[derive(Debug)]
struct Part {
    node: NodeId,
    limb: Limb,
    /// The guests, by index.
    who: Vec<usize>,
}

/// A whole audience.
#[derive(Debug)]
pub struct Crowd {
    parts: Vec<Part>,
    /// Whether it hides what nobody has, instead of the room.
    hides: bool,
    /// Whether there are so many of them that nobody misses their shadows.
    plain: bool,
}

/// How an audience is made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Cut {
    /// With few stitches, for a full house.
    plain: bool,
    /// Those with a seat can get up.
    rises: bool,
}

impl Crowd {
    /// Makes everybody in `cast`, posed as they are. Whoever is not there yet can be hidden with
    /// [`Self::draw`].
    pub fn new(scene: &mut Scene, stuff: &Stuff, cast: &[(Dress, Manner)]) -> Self {
        Self::cut(scene, stuff, cast, Cut::default())
    }

    /// Makes an audience that can get up out of its seats, `plain` if there are many of them. It is
    /// to be seen whenever [`Self::draw`] has somebody to draw: no effect is to show its nodes.
    pub fn rising(scene: &mut Scene, stuff: &Stuff, cast: &[(Dress, Manner)], plain: bool) -> Self {
        Self::cut(scene, stuff, cast, Cut { plain, rises: true })
    }

    /// Whether they throw shadows: nobody misses them in a full house.
    pub fn shade(&self, scene: &mut Scene, on: bool) {
        for part in &self.parts {
            if let Some(mesh) = scene.instanced_mesh_mut(part.node) {
                mesh.cast_shadow = on && !self.plain;
            }
        }
    }

    fn cut(scene: &mut Scene, stuff: &Stuff, cast: &[(Dress, Manner)], cut: Cut) -> Self {
        let mut crowd = Self {
            parts: Vec::new(),
            hides: cut.rises,
            plain: cut.plain,
        };
        let everybody: Vec<usize> = (0..cast.len()).collect();
        let cloth = stuff.matt(0xffffff).with_double_sided(true);
        let coat = |who: usize| Some(cast.get(who)?.0.coat);
        let felt = |who: usize| Some(cast.get(who)?.0.felt);
        for bearing in [Bearing::Standing, Bearing::Seated] {
            let who: Vec<usize> = everybody
                .iter()
                .copied()
                .filter(|k| {
                    cast.get(*k).is_some_and(|c| {
                        c.1.bearing == bearing || (cut.rises && bearing == Bearing::Standing)
                    })
                })
                .collect();
            if who.is_empty() {
                continue;
            }
            let shapes = if cut.plain {
                Shapes::plain(bearing)
            } else {
                Shapes::of(bearing)
            };
            let body = Limb::Body(bearing);
            crowd.add(scene, (shapes.coat, cloth), body, &who, coat);
            crowd.add(scene, (shapes.gloves, cotton(stuff)), body, &who, |_| None);
            crowd.add(scene, (shapes.shoes, leather()), body, &who, |_| None);
        }
        let arm = if cut.plain {
            Shapes::plain_arm()
        } else {
            Shapes::arm()
        };
        crowd.add(scene, (arm.upper, cloth), Limb::Upper, &everybody, coat);
        crowd.add(scene, (arm.fore, cloth), Limb::Fore, &everybody, coat);
        crowd.add(
            scene,
            (arm.hand, cotton(stuff)),
            Limb::Fore,
            &everybody,
            |_| None,
        );
        for hat in HATS {
            let who: Vec<usize> = everybody
                .iter()
                .copied()
                .filter(|k| cast.get(*k).is_some_and(|c| c.0.hat == hat))
                .collect();
            if who.is_empty() {
                continue;
            }
            let (crown, band) = Shapes::hat(hat, if cut.plain { 12 } else { ROUND });
            crowd.add(scene, (crown, cloth), Limb::Hat, &who, felt);
            crowd.add(scene, (band, ribbon()), Limb::Hat, &who, |_| None);
        }
        crowd.draw(scene, |who| cast.get(who).map(|c| c.1));
        crowd
    }

    fn add(
        &mut self,
        scene: &mut Scene,
        (shape, look): (Geometry, StandardMaterial),
        limb: Limb,
        who: &[usize],
        tint: impl Fn(usize) -> Option<u32>,
    ) {
        let mut mesh = InstancedMesh::new(shape, look, who.len())
            .with_name("guests")
            .with_cast_shadow(!self.plain)
            .with_pickable(false)
            .with_frustum_culled(false);
        for (slot, guest) in who.iter().enumerate() {
            if let Some(hex) = tint(*guest) {
                mesh.set_color_at(slot, StandardMaterial::from_hex(hex).color);
            }
        }
        self.parts.push(Part {
            node: scene.add_instanced_mesh(mesh),
            limb,
            who: who.to_vec(),
        });
    }

    /// The nodes of all of them.
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.parts.iter().map(|part| part.node)
    }

    /// Puts everybody where `manner` has them, and whoever it has not out of sight.
    pub fn draw(&self, scene: &mut Scene, manner: impl Fn(usize) -> Option<Manner>) {
        for part in &self.parts {
            // Whoever is there and, if this is a body, has this one now.
            let posed = |slot: usize| {
                let posture = manner(*part.who.get(slot)?)?.posture();
                match part.limb {
                    Limb::Body(bearing) if bearing != posture.bearing => None,
                    _ => Some(posture),
                }
            };
            if self.hides {
                let any = (0..part.who.len()).any(|slot| posed(slot).is_some());
                scene.set_visible(part.node, any);
                if !any {
                    continue;
                }
            }
            let Some(mesh) = scene.instanced_mesh_mut(part.node) else {
                continue;
            };
            mesh.refit_matrices(|slot, matrix| {
                *matrix = posed(slot).map_or(Mat4::from_scale(Vec3::splat(1e-4)), |posture| {
                    let (at, turn) = match part.limb {
                        Limb::Body(_) => posture.body,
                        Limb::Hat => posture.hat,
                        Limb::Upper => posture.upper,
                        Limb::Fore => posture.fore,
                    };
                    Mat4::from_rotation_translation(turn, at)
                });
            });
        }
    }
}
