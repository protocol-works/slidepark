//! Many guests at once. Everybody of a kind shares the same few shapes, so a full house costs
//! hardly more to draw than one person: each shape is one instanced mesh, and a guest is a place
//! in each.

use relic::prelude::*;

use super::model::{Arm, Detail, Dress, Hat, Shapes, Style, cotton, leather, ribbon};
use super::{Bearing, Manner};
use crate::interact::things::Stuff;

/// The hats there are, in the order of their meshes.
const HATS: [Hat; 5] = [Hat::Bowler, Hat::Top, Hat::Trilby, Hat::Cloche, Hat::Boater];

/// From how far off somebody is made more simply: those in fine detail, and the others.
const FAR: (f32, f32) = (4.6, 4.2);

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
    /// The guests, by index, each with their own colour, linear.
    who: Vec<(usize, Option<[f32; 3]>)>,
}

/// A whole audience.
#[derive(Debug)]
pub struct Crowd {
    parts: Vec<Part>,
    /// Whether it hides what nobody has, instead of the room.
    hides: bool,
    /// How they are made. Of a hundred nobody misses the shadows.
    detail: Detail,
}

/// Somebody in an audience: what they came in, how it is cut, and what they do.
pub type Guest = (Dress, Style, Manner);

impl Crowd {
    /// Makes everybody in `cast`, posed as they are. Whoever is not there yet can be hidden with
    /// [`Self::draw`].
    pub fn new(scene: &mut Scene, stuff: &Stuff, cast: &[(Dress, Manner)]) -> Self {
        Self::cut(scene, stuff, &coats(cast), (Detail::Fine, None), false)
    }

    /// Makes an audience that can get up out of its seats, `plain` if there are many of them. It is
    /// to be seen whenever [`Self::draw`] has somebody to draw: no effect is to show its nodes.
    pub fn rising(scene: &mut Scene, stuff: &Stuff, cast: &[(Dress, Manner)], plain: bool) -> Self {
        let detail = if plain { Detail::Plain } else { Detail::Fine };
        Self::cut(scene, stuff, &coats(cast), (detail, None), true)
    }

    /// The same as [`Self::rising`] with everybody in a style of their own, and in as much
    /// `detail` as they are looked at: a step less of it from a few metres off.
    pub fn styled(scene: &mut Scene, stuff: &Stuff, cast: &[Guest], detail: Detail) -> Self {
        let far = match detail {
            Detail::Fine => Some((Detail::Middle, FAR.0)),
            Detail::Middle => Some((Detail::Plain, FAR.1)),
            Detail::Plain => None,
        };
        Self::cut(scene, stuff, cast, (detail, far), true)
    }

    /// Whether they throw shadows: nobody misses them in a full house.
    pub fn shade(&self, scene: &mut Scene, on: bool) {
        for part in &self.parts {
            if let Some(mesh) = scene.instanced_mesh_mut(part.node) {
                mesh.cast_shadow = on && self.detail == Detail::Fine;
            }
        }
    }

    fn cut(
        scene: &mut Scene,
        stuff: &Stuff,
        cast: &[Guest],
        (detail, far): (Detail, Option<(Detail, f32)>),
        rises: bool,
    ) -> Self {
        let mut crowd = Self {
            parts: Vec::new(),
            hides: rises,
            detail,
        };
        let cloth = stuff.matt(0xffffff).with_double_sided(true);
        let white = cotton(stuff);
        let those = |wanted: &dyn Fn(&Guest) -> bool, colour: &dyn Fn(&Guest) -> Option<u32>| {
            (cast.iter().enumerate())
                .filter(|(_, guest)| wanted(guest))
                .map(|(index, guest)| {
                    let own = colour(guest).map(|hex| StandardMaterial::from_hex(hex).color);
                    (index, own)
                })
                .collect::<Vec<_>>()
        };
        let coat = |guest: &Guest| Some(guest.0.coat);
        let felt = |guest: &Guest| Some(guest.0.felt);
        let none = |_: &Guest| None;
        for style in Style::ALL {
            let theirs = |guest: &Guest| guest.1 == style;
            if !cast.iter().any(theirs) {
                continue;
            }
            for bearing in [Bearing::Standing, Bearing::Seated] {
                let who = |guest: &Guest| {
                    let up = rises && bearing == Bearing::Standing;
                    theirs(guest) && (guest.2.bearing == bearing || up)
                };
                if !cast.iter().any(who) {
                    continue;
                }
                let near = Shapes::of(style, bearing, detail);
                let [upon, cotton, shoes] = match far {
                    Some((detail, from)) => {
                        let far = Shapes::of(style, bearing, detail);
                        [far.coat, far.gloves, far.shoes].map(|shape| Some((shape, from)))
                    }
                    None => [None, None, None],
                };
                let body = Limb::Body(bearing);
                let bare = those(&who, &none);
                crowd.add(scene, (near.coat, upon, cloth), body, those(&who, &coat));
                crowd.add(scene, (near.gloves, cotton, white), body, bare.clone());
                crowd.add(scene, (near.shoes, shoes, leather()), body, bare);
            }
        }
        // A sleeve is a sleeve, but for those of a gown.
        for style in [Style::Coat, Style::Gown] {
            let gown = style == Style::Gown;
            let theirs = |guest: &Guest| (guest.1 == Style::Gown) == gown;
            if !cast.iter().any(theirs) {
                continue;
            }
            let near = Shapes::arm(style, detail);
            let far = far.map(|(detail, from)| (Shapes::arm(style, detail), from));
            let beyond = |of: &dyn Fn(&Arm) -> Option<Geometry>| {
                (far.as_ref()).and_then(|(arm, from)| Some((of(arm)?, *from)))
            };
            let upper = beyond(&|arm| Some(arm.upper.clone()));
            let hand = beyond(&|arm| Some(arm.hand.clone()));
            let long = beyond(&|arm| arm.long.clone());
            let fore = beyond(&|arm| arm.fore.clone());
            let bare = those(&theirs, &none);
            let own = those(&theirs, &coat);
            crowd.add(scene, (near.upper, upper, cloth), Limb::Upper, own.clone());
            crowd.add(scene, (near.hand, hand, white), Limb::Fore, bare.clone());
            if let Some(shape) = near.long {
                crowd.add(scene, (shape, long, white), Limb::Upper, bare);
            }
            if let Some(shape) = near.fore {
                crowd.add(scene, (shape, fore, cloth), Limb::Fore, own);
            }
        }
        for hat in HATS {
            let who = |guest: &Guest| guest.0.hat == hat;
            if !cast.iter().any(who) {
                continue;
            }
            let (crown, band) = Shapes::hat(hat, detail);
            let (upon, round) = match far {
                Some((detail, from)) => {
                    let (crown, band) = Shapes::hat(hat, detail);
                    (Some((crown, from)), Some((band, from)))
                }
                None => (None, None),
            };
            crowd.add(scene, (crown, upon, cloth), Limb::Hat, those(&who, &felt));
            crowd.add(
                scene,
                (band, round, ribbon()),
                Limb::Hat,
                those(&who, &none),
            );
        }
        crowd.draw(scene, |who| cast.get(who).map(|guest| guest.2));
        crowd
    }

    fn add(
        &mut self,
        scene: &mut Scene,
        (shape, far, look): (Geometry, Option<(Geometry, f32)>, StandardMaterial),
        limb: Limb,
        who: Vec<(usize, Option<[f32; 3]>)>,
    ) {
        let mut mesh = InstancedMesh::new(shape, look, who.len())
            .with_name("guests")
            .with_cast_shadow(self.detail == Detail::Fine)
            .with_pickable(false)
            .with_frustum_culled(false);
        if let Some((shape, from)) = far {
            mesh.push_lod_level(from, shape);
        }
        for (slot, (_, colour)) in who.iter().enumerate() {
            if let Some(colour) = colour {
                mesh.set_color_at(slot, *colour);
            }
        }
        self.parts.push(Part {
            node: scene.add_instanced_mesh(mesh),
            limb,
            who,
        });
    }

    /// The nodes of all of them.
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.parts.iter().map(|part| part.node)
    }

    /// Puts everybody where `manner` has them, and whoever it has not out of sight.
    pub fn draw(&self, scene: &mut Scene, manner: impl Fn(usize) -> Option<Manner>) {
        for part in &self.parts {
            // Whoever is there and, if this is a body, has this one now, one after the other: a
            // guest who is on their feet does not cost a seated one as well.
            let there = || {
                part.who.iter().filter_map(|(who, colour)| {
                    let manner = manner(*who)?;
                    let posture = manner.posture();
                    let (at, turn) = match part.limb {
                        Limb::Body(bearing) if bearing != posture.bearing => return None,
                        Limb::Body(_) => posture.body,
                        Limb::Hat => posture.hat,
                        Limb::Upper => posture.upper,
                        Limb::Fore => posture.fore,
                    };
                    let size = Vec3::splat(manner.size());
                    let place = Mat4::from_scale_rotation_translation(size, turn, at);
                    Some((place, colour))
                })
            };
            let count = there().count();
            if self.hides {
                scene.set_visible(part.node, count > 0);
                if count == 0 {
                    continue;
                }
            }
            let Some(mesh) = scene.instanced_mesh_mut(part.node) else {
                continue;
            };
            // One place at least: what is hidden by the room is still a mesh.
            mesh.set_instance_count(count.max(1));
            let mut next = there();
            mesh.refit_matrices(|_, matrix| {
                *matrix = next
                    .next()
                    .map_or(Mat4::from_scale(Vec3::splat(1e-4)), |(place, _)| place);
            });
            for (slot, (_, colour)) in there().enumerate() {
                if let Some(colour) = colour {
                    mesh.set_color_at(slot, *colour);
                }
            }
        }
    }
}

/// Everybody in the coat that they have always had.
fn coats(cast: &[(Dress, Manner)]) -> Vec<Guest> {
    (cast.iter())
        .map(|(dress, manner)| (*dress, Style::Coat, *manner))
        .collect()
}
