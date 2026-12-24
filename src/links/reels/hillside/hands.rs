//! The model maker, in 1936: a pair of white gloves as large as houses comes down ahead, sets a tree
//! on the hill, and is drawn up again. They are cut-out pictures, like a good deal of any film.
//! Today the tree comes down out of the sky all the same, with nobody holding it.

use relic::prelude::*;

use super::{Made, look};
use crate::assets::TexKind;
use crate::film::Filmed;
use crate::interact::kit::Parts;
use crate::links::meshkit::smooth;
use crate::zone::{BuildCtx, BuildResult};

/// Where they are in their picture, as left, top, right and bottom, and where the tree is.
const GLOVES: [f32; 4] = [0.0, 0.0, 0.5132, 0.6973];
const TREE: [f32; 4] = [0.6836, 0.0, 0.9473, 0.7852];
/// The foot and the height of the tree in the picture of the gloves, as shares of its size.
const HELD: (Vec2, f32) = (Vec2::new(0.5657, 1.0), 0.2815);
/// How high the tree is, in metres, and how much wider than high the gloves are.
const HIGH: f32 = 0.95;
const WIDE: f32 = 1.472;
/// Where the straight starts that they stand at the end of, and where that is, along the open part.
const SEEN: (f32, f32) = (45.0, 50.0);
/// From where to where along the open part the rider is while they come down, and go.
const DOWN: (f32, f32) = (38.5, 45.0);
const GONE: (f32, f32) = (46.0, 52.0);
/// How high up they come from.
const UP: f32 = 5.5;
/// How long the sleeves are.
const SLEEVES: f32 = 9.0;

pub(super) struct Hands {
    gloves: NodeId,
    tree: NodeId,
    foot: Vec3,
}

/// How high the gloves are over where they set down the tree, and the tree they hold.
fn heights(x: f32) -> (f32, f32) {
    let down = 1.0 - smooth(DOWN.0, DOWN.1, x);
    (UP * down.max(smooth(GONE.0, GONE.1, x)), UP * down)
}

impl Hands {
    pub(super) fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        made: &Made<'_>,
    ) -> BuildResult<Self> {
        let rail = &made.open.rail;
        let (ahead, right, _) = rail.level_frame(SEEN.0);
        let ahead = ahead.with_y(0.0).normalize_or(Vec3::X);
        let at = rail.position(SEEN.1) + ahead * 2.6 + right * 0.75;
        let foot = at.with_y(made.land.ground(at.x, at.z) - 0.02);
        let art = look::picture(scene, ctx, "reel_hands.jpg", TexKind::Color)?;
        let mask = look::picture(scene, ctx, "reel_hands_cut.png", TexKind::Data)?;
        let look = (made.shared)(HANDS_WGSL)
            .with_texture(0, art)
            .with_texture(1, mask)
            .transparent()
            .with_double_sided(true);
        let mut hang = |high: f32, wide: f32, held: Vec2, part: [f32; 4], near: f32, name: &str| {
            let mut parts = Parts::new();
            // The sleeves go on up as far as anybody sees: the first rows of the picture, drawn out.
            if part == GLOVES {
                let top = Vec3::Y * high * held.y - ahead * near + right * wide * (0.5 - held.x);
                parts.sheet(2, 1, |u, v| {
                    let out = (u * 2.0 - 1.0) * wide * 0.5 * (1.0 + 0.55 * v);
                    let at = top + right * out + Vec3::Y * v * SLEEVES;
                    let row = part[1] + (part[3] - part[1]) * 0.012 * (1.0 - v);
                    (at, [part[0] + (part[2] - part[0]) * u, row + 0.004])
                });
            }
            parts.card(
                right * wide * (0.5 - held.x) + Vec3::Y * high * (held.y - 0.5) - ahead * near,
                right * wide,
                Vec3::Y * high,
                part,
            );
            scene.add(
                Mesh::from_shader(Geometry::custom(parts.mesh()), look.clone())
                    .with_name(name)
                    .with_position(foot)
                    .with_cast_shadow(false)
                    .with_pickable(false),
            )
        };
        let shape = (TREE[2] - TREE[0]) / (TREE[3] - TREE[1]) * 2.0;
        let middle = Vec2::new(0.5, 1.0);
        let tree = hang(HIGH, HIGH * shape, middle, TREE, 0.0, "outside-new-tree");
        let high = HIGH / HELD.1;
        let gloves = hang(high, high * WIDE, HELD.0, GLOVES, 0.03, "outside-gloves");
        let hands = Self { gloves, tree, foot };
        hands.step(scene, -10.0);
        Ok(hands)
    }

    /// With the rider at `x` metres along the open part.
    pub(super) fn step(&self, scene: &mut Scene, x: f32) {
        let (film, on) = (scene.in_film(), x > DOWN.0);
        let (gloves, tree) = heights(x);
        for (node, up, on) in [
            (self.gloves, gloves, film && on && x < GONE.1),
            (self.tree, tree, on),
        ] {
            scene.set_visible(node, on);
            if let Some(transform) = scene.transform_mut(node) {
                transform.position = self.foot + Vec3::Y * up;
            }
        }
    }
}

const HANDS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let art = textureSample(tex0, tex_sampler, in.uv).rgb;
    let mask = textureSample(tex1, tex_sampler, in.uv).r;
    let near = textureSampleBias(tex1, tex_sampler, in.uv, 3.0).r;
    let px = max(fwidth(mask), 0.10);
    // The low sun comes round their edges.
    let c = art * vec3<f32>(0.92, 0.78, 0.62) + vec3<f32>(1.0, 0.55, 0.22) * smoothstep(1.0, 0.5, near) * 0.35;
    return vec4<f32>(aired(c, in.world_pos, 0.1), smoothstep(0.5 - px, 0.5 + px, mask));
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tree_stays_where_it_was_put() {
        assert_eq!(heights(30.0), (UP, UP));
        assert_eq!(heights(45.5), (0.0, 0.0));
        let (gloves, tree) = heights(52.0);
        assert!(gloves == UP && tree == 0.0);
    }
}
