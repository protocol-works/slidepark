//! Where the two steps go that the stair is short of: while somebody carries one of them, the edges of both gaps
//! stand in the air as thin lines of light, and the gap that would take it now is the brighter one.

use relic::prelude::*;

use super::lent;
use super::plan::SLAB;
use super::set::Set;
use super::stair::{APEX, Stair};
use super::state::{LENT, SLABS, Terminus, ease};
use crate::interact::kit::Parts;

/// How far the light reaches in from the edges, in metres as the texture coordinates have them.
const GHOST_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let d = in.uv.y;
    let line = exp(-d * d * 9000.0);
    let glow = exp(-d * 26.0) * 0.16 + 0.018;
    let color = vec3<f32>(1.0, 0.74, 0.42);
    return vec4<f32>(color * (line + glow) * model.custom[0].x, 1.0);
}
"#;

/// How bright a gap is, and the one that takes the step now; how bright they are while time goes on, at the stair's
/// own moment, and for how long round that.
const BRIGHT: (f32, f32) = (0.55, 1.5);
const PASSES: (f32, f32) = (0.8, 0.75);
/// Seconds the light takes to come.
const COMES: f32 = 0.25;

/// The two gaps.
pub struct Ghosts {
    nodes: [NodeId; 2],
}

/// A box of light the size of a step: every face from its edges in to the middle, and how far that is from the edge.
fn outline() -> Parts {
    let mut parts = Parts::new();
    let half = SLAB * 0.5 + Vec3::splat(0.004);
    for (n, u, v) in [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::Z, Vec3::X, Vec3::Y),
    ] {
        let (long, wide) = (half.dot(u), half.dot(v));
        let deep = long.min(wide);
        for side in [-1.0_f32, 1.0] {
            let mut strip = |a: Vec2, b: Vec2, inwards: Vec2| {
                parts.sheet(1, 1, |s, t| {
                    let edge = a.lerp(b, s);
                    // Mitred at the corners.
                    let to_corner = 1.0 - 2.0 * s;
                    let along = (b - a).normalize_or_zero();
                    let at = edge + (inwards + along * to_corner) * (deep * t);
                    (
                        n * (half.dot(n) * side) + u * at.x + v * at.y,
                        [s, deep * t],
                    )
                });
            };
            let (l, w) = (Vec2::X * long, Vec2::Y * wide);
            strip(-l - w, l - w, Vec2::Y);
            strip(-l + w, l + w, Vec2::NEG_Y);
            strip(-l - w, -l + w, Vec2::X);
            strip(l - w, l + w, Vec2::NEG_X);
        }
    }
    parts
}

/// How bright each of the two is now.
pub fn glows(now: &Terminus) -> [f32; 2] {
    let carries = now.lit == 1 && SLABS.iter().any(|slab| now.holds(*slab));
    if !carries {
        return [0.0; 2];
    }
    let there = if now.stopped() {
        0.35 + 0.65 * ease(now.since / COMES)
    } else {
        match now.stair {
            Stair::Leaps(since, _) => PASSES.0 * (1.0 - ease((since - APEX).abs() / PASSES.1)),
            _ => 0.0,
        }
    };
    std::array::from_fn(|n| {
        if now.slabs.iter().any(|slab| slab.fills() == Some(n)) {
            return 0.0;
        }
        let breath = 0.88 + 0.12 * (now.time * 1.6 + n as f32).sin();
        let takes = if now.gap == Some(n) {
            BRIGHT.1
        } else {
            BRIGHT.0
        };
        there * takes * breath
    })
}

impl Ghosts {
    pub fn new(set: &mut Set<'_>) -> Self {
        let nodes = LENT.map(|_| {
            set.scene.add(
                Mesh::from_shader(
                    Geometry::custom(outline().mesh()),
                    ShaderMaterial::from_fragment(GHOST_WGSL)
                        .additive()
                        .with_depth_write(false)
                        .with_double_sided(true),
                )
                .with_name("terminus-step-gap")
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false),
            )
        });
        for (node, at) in nodes.into_iter().zip(lent::gaps()) {
            super::rig::place(set.scene, node, at, Quat::IDENTITY, Vec3::ONE);
            set.scene.set_visible(node, false);
        }
        Self { nodes }
    }

    pub fn show(&self, scene: &mut Scene, now: &Terminus) {
        for (node, glow) in self.nodes.into_iter().zip(glows(now)) {
            scene.set_visible(node, glow > 0.0);
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0][0] = glow;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zones::terminus::lent::Slab;

    /// Both gaps are to be seen while somebody carries a step and time stands still, the filled one no more, and
    /// neither with empty hands.
    #[test]
    fn a_carried_step_shows_both_gaps() {
        let mut now = Terminus {
            lit: 1,
            beside: true,
            stair: Stair::Leaps(APEX, true),
            ..Terminus::default()
        };
        assert_eq!(glows(&now), [0.0; 2]);
        now.held[SLABS[0]] = true;
        assert!(glows(&now).iter().all(|glow| *glow > 0.3));
        now.gap = Some(1);
        let [low, high] = glows(&now);
        assert!(high > low * 1.5);
        now.slabs[1] = Slab::Hangs(lent::gaps()[1]);
        let [low, high] = glows(&now);
        assert!(low > 0.3 && high == 0.0);
        // While time goes on they are there with the stair, and gone with it.
        (now.beside, now.slabs[1]) = (false, Slab::Loose);
        assert!(glows(&now)[0] > 0.3);
        now.stair = Stair::Leaps(APEX - 1.0, true);
        assert_eq!(glows(&now), [0.0; 2]);
    }
}
