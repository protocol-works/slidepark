//! Where the two steps go that the stair is short of: while somebody carries one of them or has laid one down near by,
//! the edges of both gaps stand in the air as thin lines of light, whether time does or not, and the gap that would take
//! it now is the brighter one. Once the stair stands they are there for everybody, with empty hands as well. So does a pot in the empty holder on the tower while somebody carries the plant.

use relic::prelude::*;

use super::lent;
use super::plan::SLAB;
use super::set::Set;
use super::stair::{APEX, Stair};
use super::state::{LENT, Leaf, POT, SLABS, Terminus, ease};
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

/// How bright a gap is, and the one that takes the step now; how bright they are while time goes on, and by how much
/// more in the stair's own moment and for how long round that.
const BRIGHT: (f32, f32) = (0.55, 1.5);
const PASSES: (f32, f32, f32) = (0.6, 0.4, 0.75);
/// Seconds the light takes to come.
const COMES: f32 = 0.25;

/// The two gaps, and the pot that is not in its holder.
pub struct Ghosts {
    nodes: [NodeId; 2],
    pot: NodeId,
}

/// A pot of light as the plant stands in: its foot and its rim, and little between them.
fn pot() -> Parts {
    let mut parts = Parts::new();
    let (low, high) = (-0.132_f32, 0.122);
    parts.sheet(40, 12, |u, v| {
        let a = u * std::f32::consts::TAU;
        let (y, r) = (low + (high - low) * v, 0.084 + 0.060 * v);
        (
            Vec3::new(a.cos() * r, y, a.sin() * r),
            [u, (y - low).min(high - y)],
        )
    });
    parts
}

/// How bright that is now.
fn wants_the_pot(now: &Terminus) -> f32 {
    if now.lit != 2 || now.hatch != Leaf::Shut || !now.holds(POT) || now.strains > 0.0 {
        return 0.0;
    }
    1.1 + 0.25 * (now.time * 1.6).sin()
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
    // Whoever has stopped it whole is told that it is short of two steps, and sees which.
    let stands = now.stopped() && now.missed().is_none();
    if !carries && !stands && !now.ready() {
        return [0.0; 2];
    }
    let there = if now.stopped() {
        0.35 + 0.65 * ease(now.since / COMES)
    } else {
        let near = match now.stair {
            Stair::Leaps(since, _) => 1.0 - ease((since - APEX).abs() / PASSES.2),
            _ => 0.0,
        };
        PASSES.0 + PASSES.1 * near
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
        let mut light = |parts: Parts, name: &str| {
            let node = set.scene.add(
                Mesh::from_shader(
                    Geometry::custom(parts.mesh()),
                    ShaderMaterial::from_fragment(GHOST_WGSL)
                        .additive()
                        .with_depth_write(false)
                        .with_double_sided(true),
                )
                .with_name(name)
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false),
            );
            set.scene.set_visible(node, false);
            node
        };
        let nodes = LENT.map(|_| light(outline(), "terminus-step-gap"));
        let pot = light(pot(), "terminus-hatch-gap");
        for (node, at) in nodes.into_iter().zip(lent::gaps()) {
            super::rig::place(set.scene, node, at, Quat::IDENTITY, Vec3::ONE);
        }
        Self { nodes, pot }
    }

    pub fn show(&self, scene: &mut Scene, now: &Terminus) {
        let hangs = super::crane::pot(now);
        super::rig::place(scene, self.pot, hangs.position, hangs.rotation, Vec3::ONE);
        let pot = (self.pot, wants_the_pot(now));
        for (node, glow) in self.nodes.into_iter().zip(glows(now)).chain([pot]) {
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

    /// Both gaps are to be seen while somebody carries a step and time stands still, the filled one no more. With empty
    /// hands they are only as long as the stair stands.
    #[test]
    fn a_carried_step_shows_both_gaps() {
        let mut now = Terminus {
            lit: 1,
            beside: true,
            stair: Stair::Leaps(APEX, true),
            ..Terminus::default()
        };
        assert!(
            glows(&now).iter().all(|glow| *glow > 0.3),
            "the stair stands"
        );
        now.stair = Stair::Leaps(0.0, true);
        assert_eq!(glows(&now), [0.0; 2], "it lies there in pieces");
        (now.stair, now.beside) = (Stair::Leaps(APEX, true), false);
        assert_eq!(glows(&now), [0.0; 2], "it comes by");
        (now.beside, now.held[SLABS[0]]) = (true, true);
        assert!(glows(&now).iter().all(|glow| *glow > 0.3));
        now.gap = Some(1);
        let [low, high] = glows(&now);
        assert!(high > low * 1.5);
        now.slabs[1] = Slab::Set(1);
        let [low, high] = glows(&now);
        assert!(low > 0.3 && high == 0.0);
        // They are there while time goes on, too, whatever the stair does.
        (now.beside, now.slabs[1]) = (false, Slab::Loose);
        for since in [0.0, APEX - 1.0, APEX] {
            now.stair = Stair::Leaps(since, true);
            assert!(glows(&now).iter().all(|glow| *glow > 0.25), "{since}");
        }
        // And for whoever has laid one down before the stair, but not at the tram.
        let slab = SLABS[0];
        (now.held[slab], now.touched_once[slab]) = (false, true);
        now.last[slab] = lent::before_it(0).position;
        assert!(glows(&now)[0] > 0.25);
        now.last[slab] = crate::zones::terminus::props::lent()[0].position;
        assert_eq!(glows(&now), [0.0; 2]);
    }
}
