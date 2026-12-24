//! What there is to be seen of a guest.

mod cloth;
mod hats;
pub(super) mod robe_cloth;
pub(super) mod summer;
mod tailor;

use relic::prelude::*;

use super::{Bearing, Manner, Posture};
use crate::interact::kit::{Parts, plain};
use crate::interact::things::Stuff;
pub(super) use cloth::Wardrobe;
use tailor::{Cloths, Grain};

/// What somebody has on their head, or would.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hat {
    /// Round and stiff.
    Bowler,
    /// Tall, for an opening night.
    Top,
    /// Soft, with a dent.
    Trilby,
    /// Close, with a flower on the side.
    Cloche,
    /// Flat, of straw, as a child wears it.
    Boater,
}

/// What they came in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dress {
    /// The hat.
    pub hat: Hat,
    /// The cloth of the coat, sRGB. It is grey until somebody brings colour.
    pub coat: u32,
    /// The hat, sRGB.
    pub felt: u32,
}

/// What a guest looks like from behind and from far off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// A coat down to the thigh.
    #[default]
    Coat,
    /// An overcoat nearly to the ground.
    Long,
    /// A dinner jacket, a white shirt and a tie.
    Short,
    /// A gown and long gloves.
    Gown,
    /// A child in short trousers, two thirds as tall ([`Manner::sized`] makes them so).
    Child,
}

impl Style {
    /// Every one.
    pub(super) const ALL: [Self; 5] =
        [Self::Coat, Self::Long, Self::Short, Self::Gown, Self::Child];

    /// How tall somebody of this kind is; a grown-up is `1.0`.
    pub fn size(self) -> f32 {
        if self == Self::Child { 0.68 } else { 1.0 }
    }
}

/// How closely somebody is looked at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Detail {
    /// From an arm's length.
    #[default]
    Fine,
    /// From across a few rows.
    Middle,
    /// One of a hundred.
    Plain,
}

/// The nodes of one guest.
#[derive(Clone, Debug)]
pub struct Figure {
    body: Vec<NodeId>,
    hat: Vec<NodeId>,
    upper: Vec<NodeId>,
    fore: Vec<NodeId>,
    size: f32,
}

/// The shapes of somebody's body, for one bearing. Their origin is on the floor.
pub(super) struct Shapes {
    /// Coat, trousers and the left arm.
    pub coat: Geometry,
    /// The left glove, the shirt and its collar.
    pub gloves: Geometry,
    /// The shoes, and the tie.
    pub shoes: Geometry,
}

/// The shapes of an arm. They hang along `-Y`, and but for the hand they are those of either one.
#[derive(Clone)]
pub(super) struct Arm {
    /// From the shoulder down.
    pub upper: Geometry,
    /// A long glove over that, with a gown.
    pub long: Option<Geometry>,
    /// From the elbow down, unless that is all glove.
    pub fore: Option<Geometry>,
    /// The glove of the right hand, from the elbow down as well, and that of the left one.
    pub hand: Geometry,
    pub left: Geometry,
}

impl Shapes {
    /// Those for `bearing` of somebody in `style`, with a left arm that does nothing but rest.
    pub fn of(style: Style, bearing: Bearing, detail: Detail) -> Self {
        Self::with(style, bearing, detail, true)
    }

    /// The same without that arm, for somebody who has two that move.
    pub fn armless(style: Style, bearing: Bearing, detail: Detail) -> Self {
        Self::with(style, bearing, detail, false)
    }

    fn with(style: Style, bearing: Bearing, detail: Detail, arm: bool) -> Self {
        let grain = Grain::of(detail);
        let mut cloths = Cloths::default();
        tailor::coat(&mut cloths, style, bearing, grain);
        tailor::legs(&mut cloths, style, bearing, grain);
        if arm {
            let (shoulder, elbow, palm) = left_arm(bearing);
            tailor::upper(&mut cloths, shoulder, elbow, style, grain);
            tailor::fore(&mut cloths, elbow, palm, -1.0, style, grain);
        }
        Self {
            coat: Geometry::custom(cloths.coat.mesh()),
            gloves: Geometry::custom(cloths.cotton.mesh()),
            shoes: Geometry::custom(cloths.black.mesh()),
        }
    }

    /// The arms that go with it.
    pub fn arm(style: Style, detail: Detail) -> Arm {
        let grain = Grain::of(detail);
        let (a, b) = super::ARM;
        let (mut upper, mut fore) = (Cloths::default(), Cloths::default());
        tailor::upper(&mut upper, Vec3::ZERO, Vec3::NEG_Y * a, style, grain);
        tailor::fore(&mut fore, Vec3::ZERO, Vec3::NEG_Y * b, 1.0, style, grain);
        let mut other = Cloths::default();
        tailor::fore(&mut other, Vec3::ZERO, Vec3::NEG_Y * b, -1.0, style, grain);
        let gown = style == Style::Gown;
        Arm {
            upper: Geometry::custom(upper.coat.mesh()),
            long: gown.then(|| Geometry::custom(upper.cotton.mesh())),
            fore: (!gown).then(|| Geometry::custom(fore.coat.mesh())),
            hand: Geometry::custom(fore.cotton.mesh()),
            left: Geometry::custom(other.cotton.mesh()),
        }
    }

    /// A hat and its band.
    pub fn hat(kind: Hat, detail: Detail) -> (Geometry, Geometry) {
        let (hat, band) = hats::hat_of(kind, detail);
        let mut felt = Parts::new();
        cloth::FELT.cut(&mut felt, |felt| {
            felt.add(&hat.mesh(), Mat4::IDENTITY);
        });
        (Geometry::custom(felt.mesh()), Geometry::custom(band.mesh()))
    }
}

/// Polished shoes, and silk.
pub(super) fn leather() -> StandardMaterial {
    plain(0x15110e, 0.28, 0.0)
        .with_clearcoat(0.6, 0.2)
        .with_double_sided(true)
}

/// The band of a hat.
pub(super) fn ribbon() -> StandardMaterial {
    plain(0x0d0c0c, 0.5, 0.0)
}

/// A hat with nobody under it, and its band, about the middle of the brim.
pub fn hat(scene: &mut Scene, _: &Stuff, kind: Hat, felt: u32) -> [NodeId; 2] {
    let (crown, band) = Shapes::hat(kind, Detail::Fine);
    let felt = Wardrobe::open(scene).felt.with_color_hex(felt);
    [
        scene.add(Mesh::new(crown, felt).with_name("loose-hat")),
        scene.add(Mesh::new(band, ribbon()).with_name("loose-hat-band")),
    ]
}

impl Figure {
    /// Makes one guest of `dress`, posed as `manner` has it.
    pub fn new(scene: &mut Scene, stuff: &Stuff, dress: Dress, manner: &Manner) -> Self {
        Self::styled(scene, stuff, dress, Style::Coat, manner)
    }

    /// The same in another style. A child also needs a [`Manner::sized`].
    pub fn styled(
        scene: &mut Scene,
        _: &Stuff,
        dress: Dress,
        style: Style,
        manner: &Manner,
    ) -> Self {
        let wardrobe = Wardrobe::open(scene);
        let cloth = wardrobe.of(style).with_color_hex(dress.coat);
        let felt = wardrobe.felt.with_color_hex(dress.felt);
        let mut put = |shape: Geometry, material: StandardMaterial, name: &str| {
            scene.add(Mesh::new(shape, material).with_name(name))
        };
        let shapes = Shapes::of(style, manner.bearing, Detail::Fine);
        let arm = Shapes::arm(style, Detail::Fine);
        let (hat, band) = Shapes::hat(dress.hat, Detail::Fine);
        let white = wardrobe.cotton;
        let mut upper = vec![put(arm.upper, cloth, "guest-sleeve")];
        upper.extend(arm.long.map(|long| put(long, white, "guest-glove")));
        let mut fore = vec![put(arm.hand, white, "guest-glove")];
        fore.extend(arm.fore.map(|fore| put(fore, cloth, "guest-sleeve")));
        let figure = Self {
            body: vec![
                put(shapes.coat, cloth, "guest-coat"),
                put(shapes.gloves, white, "guest-glove"),
                put(shapes.shoes, leather(), "guest-shoes"),
            ],
            hat: vec![
                put(hat, felt, "guest-hat"),
                put(band, ribbon(), "guest-band"),
            ],
            upper,
            fore,
            size: manner.size(),
        };
        figure.pose(scene, &manner.posture());
        figure
    }

    /// Puts everything where `posture` has it.
    pub fn pose(&self, scene: &mut Scene, posture: &Posture) {
        for (nodes, (at, turn)) in [
            (&self.body, posture.body),
            (&self.hat, posture.hat),
            (&self.upper, posture.upper),
            (&self.fore, posture.fore),
        ] {
            for node in nodes {
                if let Some(mut node) = scene.node_mut_by_id(*node) {
                    node.set_position(at);
                    node.set_rotation(turn);
                    node.set_scale(Vec3::splat(self.size));
                }
            }
        }
    }

    /// Every node.
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        (self.body.iter())
            .chain(&self.hat)
            .chain(&self.upper)
            .chain(&self.fore)
            .copied()
    }
}

/// The shoulder, the elbow and the palm of the arm that rests.
fn left_arm(bearing: Bearing) -> (Vec3, Vec3, Vec3) {
    let shoulder = Vec3::new(0.185, 1.375 - bearing.drop(), 0.0);
    let (elbow, palm) = super::bend(shoulder, bearing.rest());
    (
        super::mirrored(shoulder),
        super::mirrored(elbow),
        super::mirrored(palm),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_costs_more_than_their_place_in_the_room_is_worth() {
        let mut dear = Vec::new();
        for style in Style::ALL {
            for bearing in [Bearing::Standing, Bearing::Seated] {
                for (detail, most) in [
                    (Detail::Fine, 9_900),
                    (Detail::Middle, 5_700),
                    (Detail::Plain, 1_500),
                ] {
                    let body = Shapes::of(style, bearing, detail);
                    let arm = Shapes::arm(style, detail);
                    let (hat, band) = Shapes::hat(Hat::Bowler, detail);
                    let count = [body.coat, body.gloves, body.shoes, arm.upper, arm.hand]
                        .into_iter()
                        .chain([hat, band])
                        .chain(arm.long)
                        .chain(arm.fore)
                        .map(|shape| shape.to_mesh_data().indices.len() / 3)
                        .sum::<usize>();
                    if count >= most {
                        dear.push(format!("{style:?} {bearing:?} {detail:?}: {count}"));
                    }
                }
            }
        }
        assert!(dear.is_empty(), "{dear:#?}");
    }
}
