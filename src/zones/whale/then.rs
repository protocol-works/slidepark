//! The hall through the goggles: August 1988, finished, the river full, the whale on its rail.
//! Nothing here can be walked into: whatever is solid today is something else as solid then.
//!
//! One submodule each: the [`rooms`] fabric, its [`fittings`], the [`whale`], the [`furniture`], the
//! [`ices`] counter, the [`stall`], the [`planting`], what people left lying about that [`sunday`],
//! the [`notices`], the [`balloons`], and the [`twins`] of everything that can be picked up.

mod balloons;
mod coat;
mod corner;
mod fittings;
mod frieze;
mod furniture;
mod ices;
mod lookout;
mod notices;
mod planting;
mod rooms;
mod sandpit;
mod stall;
mod sunday;
mod twins;
mod walls;
mod wet;
mod whale;

pub use twins::CALLED;

use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::rc::Rc;

use relic::prelude::*;

use super::clutter::COLOURS;
use super::kit::{self, Batch, Rng, sheet, smooth};
use super::pipes::{self, GAPS};
use super::puzzle::{LENGTHS, Props, plate};
use super::shell::{HALF, RIM, bank, towards};
use super::{WALL_X, WALL_Z, beast, body, deck, mixer, rock, roof, shell, site, wrap};
use crate::assets::TexKind;
use crate::interact::kit::{self as props_kit, Parts};
use crate::interact::spec::{Effect, EffectKind, Item, Pose3, Toy, Trigger};
use crate::interact::things;
use crate::zone::{Animator, BuildCtx, BuildResult};

/// Materials that only the finished hall has.
#[derive(Clone, Copy)]
pub struct Green {
    pub whale: StandardMaterial,
    pub eye: StandardMaterial,
    pub tile: StandardMaterial,
    /// Four leaves and four flowers, cut out.
    pub leaves: StandardMaterial,
    /// Ice cream, boards, straw and the mosaic, in one picture.
    pub opening: StandardMaterial,
    pub sand: StandardMaterial,
    pub sky: StandardMaterial,
    /// The painted sea, and what lives in it.
    pub sea: StandardMaterial,
    pub life: StandardMaterial,
    /// Signs and papers of that Sunday.
    pub printed: StandardMaterial,
    /// Wet feet and what drips off a swimmer.
    pub wet: StandardMaterial,
}

/// Loads them.
pub fn materials(
    ctx: &mut BuildCtx<'_>,
    scene: &mut Scene,
    skins: &beast::Skins,
) -> BuildResult<Green> {
    let plain = StandardMaterial::from_hex(0xffffff).with_rim(0.0);
    let leaves = ctx.texture(scene, "leaves.webp", TexKind::Color)?;
    let opening = ctx.texture(scene, "opening.jpg", TexKind::Color)?;
    let sky = ctx.texture(scene, "sky.jpg", TexKind::Color)?;
    let sunday = ctx.texture(scene, "sunday.jpg", TexKind::Color)?;
    let frieze = ctx.texture(scene, "frieze.webp", TexKind::Color)?;
    let gloss = ctx.texture(scene, "gloss.webp", TexKind::Color)?;
    let strokes = ctx.texture(scene, "gloss_normal.jpg", TexKind::Data)?;
    let wet = ctx.texture(scene, "wet.webp", TexKind::Color)?;
    Ok(Green {
        // One coat, so that the blocks show through.
        sea: plain
            .with_albedo_map(gloss)
            .with_normal_map(strokes)
            .with_normal_scale(0.14)
            .with_roughness(0.36)
            .with_clearcoat(0.35, 0.22)
            .transparent(1.0),
        life: plain
            .with_albedo_map(frieze)
            .with_roughness(0.34)
            .with_alpha_cutoff(0.5),
        printed: plain
            .with_albedo_map(sunday)
            .with_roughness(0.36)
            .with_clearcoat(0.3, 0.2),
        wet: StandardMaterial::from_hex(0x3a3630)
            .with_rim(0.0)
            .with_albedo_map(wet)
            .with_roughness(0.05)
            .transparent(0.92),
        whale: skins.clean,
        eye: skins.eye,
        tile: ctx.material(scene, "pooltile", 1.0)?.with_rim(0.0),
        leaves: plain
            .with_albedo_map(leaves)
            .with_roughness(0.46)
            .with_alpha_cutoff(0.5)
            .with_double_sided(true)
            .with_translucency(0.35, 0x9fc04a),
        opening: plain
            .with_albedo_map(opening)
            .with_roughness(0.5)
            .with_clearcoat(0.25, 0.3),
        sand: ctx.material(scene, "sand", 1.1)?.with_rim(0.0),
        sky: StandardMaterial::emissive_hex(0xffffff, 1.25).with_emissive_map(sky),
    })
}

/// What was there in 1988 as it is today, or under another coat of paint, by the name it is built
/// under. Whatever is not in this list belongs to the building site, and a visitor never saw it.
const STAYS: &[&str] = &[
    "roof-outer",
    "roof-shoes",
    "cable-eyes",
    "skylight-bars",
    "wall-outer",
    "pipe-bolts",
    "pipe-steel",
    "slide-steel",
    "slide-rubber",
    "slide-sleeve",
    "landing-mats",
    "landing-seams",
    "way-lamp",
];
/// Today's things that are in the scene under names of their own.
const ALONE: &[&str] = &[
    "today",
    "wall-planks",
    "wall-keyed",
    "wall-skim",
    "wall-primed",
    "wall-foil",
    "sheeting",
    "whale-core",
    "whale",
    "whale-fins",
    "whale-eyes",
    "whale-baleen",
    "whale-stickers",
    "whale-foam",
    "whale-card",
    "whale-straps",
    "whale-tails",
    "whale-pallet",
    "whale-steel",
    "whale-cables",
    "whale-film",
    "whale-streamers",
    "rockwork-edge",
    "channel-stop",
    "mixer-drum",
    "mixer-inside",
    "mixer-teeth",
    "mixer-stripe",
    "mixer-crust",
    "mixer-slurry",
    "mixer-stones",
    "lamp-lead",
    "lamp-shade",
    "lamp-cage",
    "lamp-filament",
    "lamp-bulb",
    "hooter-beacon",
    "loose-board",
    "loose-board-iron",
    "board-dust",
    "board-shade",
    "skylight",
    "gate-frame",
    "gate-netting",
    "gate-board",
    "gate-sign",
    "puddles",
    "pool-water",
    "ball",
    "chips",
    "papers",
    "ladder",
    "ladder-feet",
];

/// What the part called `name` may share a mesh with.
pub fn class(name: &'static str) -> &'static str {
    match name {
        "deck-rail" | "stairs-rail" | "bridge-rail" | "gate-post" => "rails",
        "slide-shell" | "slide-length" => "slide-shell",
        "pipe-run" => name,
        _ if STAYS.contains(&name) => "hall",
        _ => "today",
    }
}

/// Everything [`Trigger::Then`], gathered by material before it goes into the scene.
struct Past<'a> {
    scene: &'a mut Scene,
    effects: Vec<Effect>,
    coats: coat::Coats,
    /// Striped cloth, and what `sunday.jpg` is on.
    cloth: Batch,
    paper: Batch,
}

impl Past<'_> {
    fn show(&mut self, node: NodeId) {
        self.scene.set_visible(node, false);
        self.effects
            .push(Effect::new(Trigger::Then, 0.0, EffectKind::Show(node)));
    }

    fn add(&mut self, batch: Batch, look: StandardMaterial, name: &str) -> Vec<NodeId> {
        let nodes = batch.spawn(self.scene, look, name, true);
        for node in &nodes {
            self.show(*node);
        }
        nodes
    }

    fn mesh(&mut self, mesh: MeshData, look: StandardMaterial, name: &str) -> Option<NodeId> {
        let mut batch = Batch::new();
        batch.add(&mesh, Mat4::IDENTITY);
        self.add(batch, look, name).first().copied()
    }

    /// Repaints every mesh called `name`.
    fn paint(&mut self, name: &str, change: impl Fn(StandardMaterial) -> StandardMaterial) {
        let own: Vec<(NodeId, Option<NodeId>)> = props_kit::find(self.scene, name)
            .into_iter()
            .map(|node| (node, self.scene.graph().node(node).and_then(|n| n.parent)))
            .collect();
        for (node, parent) in own {
            let Some(look) = self.scene.mesh_mut(node).map(|m| m.material) else {
                continue;
            };
            let Some(other) = props_kit::twin(self.scene, node, change(look)) else {
                continue;
            };
            // What hangs from something goes on hanging from it.
            let place = self.scene.graph().node(node).map(|n| n.transform);
            if let (Some(parent), Some(place)) = (parent, place) {
                self.scene.graph_mut().set_parent(other, Some(parent));
                if let Some(t) = self.scene.transform_mut(other) {
                    *t = Transform {
                        visible: t.visible,
                        ..place
                    };
                }
            }
            self.effects
                .push(Effect::new(Trigger::Now, 0.0, EffectKind::Show(node)));
            self.show(other);
        }
    }
}

/// Builds it and returns the effects that show and hide it. The site's `items` and `toys` get the
/// parts they have in 1988.
pub fn build(
    scene: &mut Scene,
    props: &Props,
    items: &mut [Item],
    toys: &mut [Toy],
) -> Vec<Effect> {
    let mut effects = Vec::new();
    for name in ALONE.iter().copied() {
        effects.extend(props_kit::only(scene, name, Trigger::Now));
    }
    for node in props.odd.iter().copied() {
        effects.push(Effect::new(Trigger::Now, 0.0, EffectKind::Show(node)));
    }
    let mut past = Past {
        scene,
        effects,
        coats: coat::Coats::default(),
        cloth: Batch::new(),
        paper: Batch::new(),
    };
    rooms::rooms(&mut past, props);
    walls::walls(&mut past, props);
    frieze::frieze(&mut past, props);
    lookout::lookout(&mut past);
    fittings::fittings(&mut past, props);
    furniture::furniture(&mut past, props);
    ices::ices(&mut past, props, toys);
    stall::stall(&mut past, props, toys);
    planting::planting(&mut past, props);
    notices::notices(&mut past);
    sunday::sunday(&mut past, props);
    balloons::balloons(&mut past, props);
    twins::dress(&mut past, props, items);
    coat::lay(&mut past, props);
    past.effects
}

/// Something that floats down the river of 1988.
pub struct Float {
    nodes: Vec<NodeId>,
    /// Metres along it at the start, how far off its middle, and how high it rides.
    start: f32,
    lane: f32,
    rides: f32,
}

/// Shared between what makes them and what moves them.
pub type Afloat = Rc<RefCell<Vec<Float>>>;

/// Carries them along: out from behind the fall, and under the deck at the other end.
pub fn drift(afloat: Afloat) -> Animator {
    const FROM: f32 = 13.9;
    const TO: f32 = -14.2;
    Box::new(move |scene: &mut Scene, time: f32| {
        for (k, float) in afloat.borrow().iter().enumerate() {
            let k = k as f32;
            let gone = (float.start + time * 0.30).rem_euclid(FROM - TO);
            let x = FROM - gone;
            let wander = float.lane + 0.22 * (time * 0.13 + k * 1.7).sin();
            let (p, _, _) = bank(x, wander);
            // Nobody sees it go down under the deck and come up behind the fall.
            let under = smooth(FROM - 0.7, FROM, x).max(smooth(TO + 0.7, TO, x));
            let bob = 0.010 * (time * 1.5 + k * 2.0).sin();
            let at = p.with_y(-0.05 + float.rides + bob - 0.5 * under);
            let turn = Quat::from_rotation_x(0.035 * (time * 1.1 + k).sin())
                * Quat::from_rotation_z(0.030 * (time * 0.9 + k * 3.0).cos())
                * Quat::from_rotation_y(time * 0.16 * (1.0 - 0.6 * k) + k);
            for node in &float.nodes {
                if let Some(t) = scene.transform_mut(*node) {
                    t.position = at;
                    t.rotation = turn;
                }
            }
        }
    })
}
