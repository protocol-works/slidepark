//! All the guests of 1988 at once: every piece of clothing is one instanced mesh, however many
//! people have it on, and a colour is somebody's own.

use relic::prelude::*;

use super::super::{Bearing, Held};
use super::super::model::summer as shapes;
use super::super::model::{Wardrobe, summer};
use super::{Bottom, Casual, Outfit, Pose, Top};
use crate::interact::kit::plain as made_of;
use crate::shared::Shared;

/// Which part of a pose a shape follows; `0` is the right limb and `1` the left.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Limb {
    Body,
    /// The dress of somebody who is like this.
    Dress(Bearing),
    Upper(usize),
    Fore(usize),
    Thigh(usize),
    Shin(usize),
    Foot(usize),
    Held(Held),
}

/// One place in a mesh: whose, for what of them, and in which colour of their own, linear.
type Place = (usize, Limb, [f32; 3]);

/// One shape, and who has it on.
#[derive(Debug)]
struct Part {
    node: NodeId,
    who: Vec<Place>,
}

/// A queue, or a car full of them.
#[derive(Debug)]
pub struct Holiday {
    parts: Vec<Part>,
    /// Everybody as they were last drawn, worked out once for all their clothes.
    poses: Shared<Vec<Option<Pose>>>,
}

const BOTH: [usize; 2] = [0, 1];

/// `hex` where hardly any light gets to it: down the collar, where there is nobody. Of a light cloth only a cool
/// grey is left, or one would take it for skin.
fn within(hex: u32) -> u32 {
    let part = |at: u32| ((hex >> at) & 0xff) as f32;
    let grey = 0.30 * part(16) + 0.59 * part(8) + 0.11 * part(0);
    let pale = (grey / 110.0).min(1.0);
    [(16, 0.92), (8, 0.98), (0, 1.08)].into_iter().fold(0, |all, (at, cool)| {
        let own = part(at) * (1.0 - pale) + grey * cool * pale;
        all | (((own * 0.55).min(255.0) as u32) << at)
    })
}

impl Holiday {
    /// Makes everybody in `cast`. Nobody is to be seen before the first [`Self::draw`].
    pub fn new(scene: &mut Scene, cast: &[Outfit]) -> Self {
        let mut all = Self {
            parts: Vec::new(),
            poses: Shared::new(vec![None; cast.len()]),
        };
        let wardrobe = Wardrobe::open(scene);
        let shapes::Summer {
            jersey,
            nylon,
            denim,
            leather,
            thread,
        } = shapes::Summer::open(scene);
        let print = shapes::printed_cloth(scene, thread);
        let body = [Limb::Body];
        let upper = BOTH.map(Limb::Upper);
        let fore = BOTH.map(Limb::Fore);
        let thigh = BOTH.map(Limb::Thigh);
        let shin = BOTH.map(Limb::Shin);
        let foot = BOTH.map(Limb::Foot);
        // Those who have something on, by the colour that it has for them.
        let those = |limbs: &[Limb], colour: &dyn Fn(&Outfit) -> Option<u32>| {
            (limbs.iter())
                .flat_map(|limb| cast.iter().enumerate().map(move |who| (*limb, who)))
                .filter_map(|(limb, (index, outfit))| {
                    let own = StandardMaterial::from_hex(colour(outfit)?).color;
                    Some((index, limb, own))
                })
                .collect::<Vec<Place>>()
        };
        let mut wear = |scene: &mut Scene, shape: Geometry, look, who, shade| {
            all.add(scene, shape, look, who, shade);
        };
        // Darker than the outside of it, whatever that is.
        let lined = |o: &Outfit| {
            Some(within(match o.top {
                Top::Blouson { cloth, .. } | Top::Shirt { cloth, .. } => cloth,
                Top::Print(tint) | Top::Dress(tint) => tint,
                Top::Uniform(_) => return None,
            }))
        };
        // It has no nap that would catch the light.
        let dark = jersey.with_sheen(0.0, 1.0, 0x000000);
        wear(scene, shapes::lining(), dark, those(&body, &lined), false);
        let blouson = |o: &Outfit| match o.top {
            Top::Blouson { cloth, .. } => Some(cloth),
            _ => None,
        };
        let yoke = |o: &Outfit| match o.top {
            Top::Blouson { trim, .. } => Some(trim),
            _ => None,
        };
        wear(
            scene,
            shapes::blouson(),
            nylon,
            those(&body, &blouson),
            true,
        );
        wear(
            scene,
            shapes::blouson_trim(),
            nylon,
            those(&body, &yoke),
            false,
        );
        let shirt = |o: &Outfit| match o.top {
            Top::Shirt { cloth, .. } => Some(cloth),
            _ => None,
        };
        let stripes = |o: &Outfit| match o.top {
            Top::Shirt { trim, .. } => trim,
            _ => None,
        };
        wear(scene, shapes::tee(), jersey, those(&body, &shirt), true);
        wear(
            scene,
            shapes::tee_trim(),
            jersey,
            those(&body, &stripes),
            false,
        );
        let printed = |o: &Outfit| match o.top {
            Top::Print(tint) => Some(tint),
            _ => None,
        };
        let dress = |o: &Outfit| match o.top {
            Top::Dress(tint) => Some(tint),
            _ => None,
        };
        wear(
            scene,
            shapes::printed_shirt(),
            print,
            those(&body, &printed),
            true,
        );
        for bearing in [Bearing::Standing, Bearing::Seated] {
            let limb = [Limb::Dress(bearing)];
            wear(
                scene,
                shapes::dress(bearing),
                print,
                those(&limb, &dress),
                true,
            );
        }
        let uniform = |o: &Outfit| match o.top {
            Top::Uniform(cloth) => Some(cloth),
            _ => None,
        };
        let staff = |o: &Outfit| uniform(o).map(|_| 0xffffff);
        let hands = |o: &Outfit| staff(o).or(o.gloves);
        let [jacket, linen] = shapes::uniform();
        wear(scene, jacket, wardrobe.wool, those(&body, &uniform), true);
        let white = wardrobe.cotton;
        wear(scene, linen, white, those(&body, &staff), false);
        wear(
            scene,
            shapes::glove(1.0),
            white,
            those(&fore[..1], &hands),
            false,
        );
        wear(
            scene,
            shapes::glove(-1.0),
            white,
            those(&fore[1..], &hands),
            false,
        );

        // The sleeve of a blouson has the second colour above the elbow.
        let long = |o: &Outfit| yoke(o).or(uniform(o));
        let lower = |o: &Outfit| blouson(o).or(uniform(o));
        let [sleeve, cuffed] = shapes::long_sleeve();
        // An arm hangs in the shadow of its own body: only bodies and legs cast one.
        wear(scene, sleeve, nylon, those(&upper, &long), false);
        wear(scene, cuffed, nylon, those(&fore, &lower), false);
        let [plain, flowers] = shapes::short_sleeve();
        wear(scene, plain, jersey, those(&upper, &shirt), false);
        let short = |o: &Outfit| printed(o).or(dress(o));
        wear(scene, flowers, print, those(&upper, &short), false);
        wear(
            scene,
            shapes::wristband(),
            jersey,
            those(&fore, &|o| o.bands),
            false,
        );

        let trousers = |o: &Outfit| match o.bottom {
            Bottom::Trousers(cloth) => Some(cloth),
            _ => None,
        };
        let shorts = |o: &Outfit| match o.bottom {
            Bottom::Shorts(cloth) => Some(cloth),
            _ => None,
        };
        let seat = |o: &Outfit| trousers(o).or(shorts(o));
        wear(scene, shapes::hips(), denim, those(&body, &seat), false);
        wear(
            scene,
            shapes::thigh(),
            denim,
            those(&thigh, &trousers),
            true,
        );
        wear(scene, shapes::shin(), denim, those(&shin, &trousers), true);
        wear(
            scene,
            shapes::short_leg(),
            denim,
            those(&thigh, &shorts),
            false,
        );
        // White trainers, but black shoes to a uniform.
        let shod = |o: &Outfit| Some(uniform(o).map_or(o.shoes, |_| 0x1d1b1c));
        wear(scene, shapes::shoe(), leather, those(&foot, &shod), false);
        let socks = |o: &Outfit| o.socks.then_some(uniform(o).map_or(0xf6f4ee, |_| 0x20222c));
        wear(scene, shapes::sock(), jersey, those(&foot, &socks), false);
        let ring = |o: &Outfit| o.ring;
        wear(
            scene,
            shapes::swim_ring(),
            summer::vinyl(),
            those(&body, &ring),
            false,
        );
        let things = [
            (Held::Radio, shapes::radio(), made_of(0xffffff, 0.42, 0.0), made_of(0xffffff, 0.28, 0.85), 0xc4c6ca),
            (Held::Ball, shapes::ball(), summer::vinyl(), summer::vinyl(), 0xf2eee4),
            (Held::Cone, shapes::cone(), made_of(0xffffff, 0.35, 0.0), made_of(0xffffff, 0.8, 0.0), 0xc98a4a),
            (Held::Towel, shapes::towel(), jersey, jersey, 0xf2ead8),
        ];
        for (what, [own, same], look, rest, hex) in things {
            let has = |o: &Outfit| o.holds.filter(|(held, _)| *held == what);
            let held = [Limb::Held(what)];
            let theirs = |o: &Outfit| Some(has(o)?.1);
            let every = |o: &Outfit| has(o).map(|_| hex);
            wear(scene, own, look, those(&held, &theirs), true);
            wear(scene, same, rest, those(&held, &every), false);
        }
        all
    }

    fn add(
        &mut self,
        scene: &mut Scene,
        shape: Geometry,
        look: StandardMaterial,
        who: Vec<Place>,
        shade: bool,
    ) {
        if who.is_empty() {
            return;
        }
        let mut mesh = InstancedMesh::new(shape, look, who.len())
            .with_name("summer-guests")
            .with_cast_shadow(shade)
            .with_pickable(false)
            .with_reflect_in_mirrors(false)
            .with_frustum_culled(false);
        for (slot, (_, _, colour)) in who.iter().enumerate() {
            mesh.set_color_at(slot, *colour);
        }
        let node = scene.add_instanced_mesh(mesh);
        scene.set_visible(node, false);
        self.parts.push(Part { node, who });
    }

    /// The nodes of all of them. No effect is to show them: [`Self::draw`] does.
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.parts.iter().map(|part| part.node)
    }

    /// Takes everybody's shadow away: nobody would miss those of people who are far off.
    pub fn throws_no_shadow(&self, scene: &mut Scene) {
        for part in &self.parts {
            if let Some(mesh) = scene.instanced_mesh_mut(part.node) {
                mesh.cast_shadow = false;
            }
        }
    }

    /// Puts everybody where `guest` has them, and whoever it has not out of sight.
    pub fn draw(&self, scene: &mut Scene, guest: impl Fn(usize) -> Option<Casual>) {
        let mut poses = self.poses.borrow_mut();
        for (who, pose) in poses.iter_mut().enumerate() {
            *pose = guest(who).map(|guest| guest.pose());
        }
        for part in &self.parts {
            let there = || {
                part.who.iter().filter_map(|(who, limb, colour)| {
                    let pose = poses.get(*who)?.as_ref()?;
                    let (at, turn) = match *limb {
                        Limb::Body => pose.body,
                        Limb::Dress(bearing) if (bearing == Bearing::Seated) != pose.seated => {
                            return None;
                        }
                        Limb::Dress(_) => pose.body,
                        Limb::Upper(i) => pose.arms.get(i)?.upper,
                        Limb::Fore(i) => pose.arms.get(i)?.fore,
                        Limb::Thigh(i) => *pose.thighs.get(i)?,
                        Limb::Shin(i) => *pose.shins.get(i)?,
                        Limb::Foot(i) => *pose.feet.get(i)?,
                        Limb::Held(what) => {
                            let (held, at, turn) = pose.held?;
                            (held == what).then_some((at, turn))?
                        }
                    };
                    let (wide, deep) = (pose.wide, pose.deep);
                    let size = pose.size
                        * match *limb {
                            Limb::Body | Limb::Dress(_) | Limb::Held(Held::Towel) => {
                                Vec3::new(wide, 1.0, deep)
                            }
                            Limb::Foot(_) | Limb::Held(_) => Vec3::ONE,
                            // They hang along `-Y`.
                            _ => Vec3::new(0.5, 0.0, 0.5) * (wide + deep) + Vec3::Y,
                        };
                    let place = Mat4::from_scale_rotation_translation(size, turn, at);
                    Some((place, *colour))
                })
            };
            let count = there().count();
            scene.set_visible(part.node, count > 0);
            if count == 0 {
                continue;
            }
            let Some(mesh) = scene.instanced_mesh_mut(part.node) else {
                continue;
            };
            mesh.set_instance_count(count);
            let mut next = there();
            mesh.refit_matrices(|_, matrix| {
                if let Some((place, _)) = next.next() {
                    *matrix = place;
                }
            });
            for (slot, (_, colour)) in there().enumerate() {
                mesh.set_color_at(slot, colour);
            }
        }
    }
}
