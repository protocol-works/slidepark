//! The whale (`crate::links::whale`), as large as she is up here: out of the top of the cloud, up
//! beside the car until there is nothing else in its windows, and with one eye before the one across
//! the aisle. Then she draws ahead and goes down into the cloud, with the night in her.

mod eye;
mod looks;

use relic::prelude::*;

use super::line::along;
use super::sky::Now;
use crate::assets::{TexKind, register};
use crate::links::whale::shape::{Held, Weave};
use crate::links::whale::skin::{self, GAZE, Look, SKIN_WGSL, SPINE_WGSL, SWIM_WGSL, dressed};
use crate::links::whale::{self, Make};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::whale::body;
use looks::{LIT_WGSL, OLD_WGSL, PLACE_WGSL};

/// How many times as long as in the sea.
const SIZE: f32 = 7.0;

/// Where her eye is: metres ahead of the passenger, to the left of the middle of the car and over the
/// rails, second by second. While she looks in, it stays within one pane.
const AHEAD: [(f32, f32); 4] = [(41.5, 165.0), (49.2, 3.7), (53.6, 2.5), (64.0, 84.0)];
const ASIDE: [(f32, f32); 5] = [
    (41.5, 74.0),
    (46.8, 13.0),
    (49.4, 7.8),
    (53.6, 7.9),
    (62.0, 17.0),
];
const OVER: [(f32, f32); 5] = [
    (41.5, 1.0),
    (45.0, 7.0),
    (49.4, 2.1),
    (53.4, 2.0),
    (61.0, -17.0),
];
/// How she is turned: her nose from the car, and her back from it.
const SLANT: [(f32, f32); 4] = [(41.5, -0.30), (48.6, -0.03), (53.6, 0.0), (62.0, 0.10)];
const LEAN: [(f32, f32); 4] = [(41.5, -0.25), (49.0, 0.06), (53.6, 0.08), (61.0, -0.10)];
/// When she can be seen at all.
const THERE: (f32, f32) = (41.5, 64.0);
/// How far her eye has come round to the passenger, and how far it is shut: once, and slowly.
pub(super) const LOOKS: [(f32, f32); 4] = [(45.0, 0.0), (48.8, 1.0), (54.5, 1.0), (57.0, 0.0)];
const BLINK: [(f32, f32); 4] = [(51.8, 0.0), (52.7, 1.0), (52.9, 1.0), (54.0, 0.0)];
/// How much of the sky she takes from the car.
const COVERS: [(f32, f32); 4] = [(46.0, 0.0), (49.0, 1.0), (55.0, 1.0), (59.0, 0.0)];
/// How far one sees into her.
const INSIDE: [(f32, f32); 2] = [(54.5, 0.0), (60.0, 1.0)];

/// See [`COVERS`].
pub(super) fn covers(ride: f32) -> f32 {
    along(&COVERS, ride)
}

/// How she is turned when the car goes to `heading`.
fn turned(ride: f32, heading: f32) -> Quat {
    Quat::from_rotation_y(heading + along(&SLANT, ride)) * Quat::from_rotation_z(along(&LEAN, ride))
}

/// What she is made of, the same as beside the first slide of the second lap, whose mesh this is.
const MAKE: Make<'static> = Make {
    weave: Weave {
        body: (112, 82),
        over: 0.36,
        fins: (54, 13),
    },
    held: [
        Held {
            up: -0.62,
            back: 0.62,
        },
        Held {
            up: 0.16,
            back: 0.2,
        },
    ],
    straps: &[],
    from_below: false,
    one_side: true,
};

/// The whale.
pub(super) struct Whale {
    node: NodeId,
}

impl Whale {
    pub(super) fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let mut map = |file: &str, kind| -> BuildResult<TextureId> {
            Ok(register(scene, &ctx.assets.texture(file, kind)?))
        };
        let hide = (
            map("links/first_whale_albedo.jpg", TexKind::Color)?,
            map("links/first_skin_height.jpg", TexKind::Data)?,
        );
        let stroke = skin::stroke();
        let numbers = looks::measures();
        let module = [
            MODULE_WGSL,
            COMMON_WGSL,
            &stroke,
            &numbers,
            PLACE_WGSL,
            SPINE_WGSL,
            SWIM_WGSL,
            SKIN_WGSL,
            OLD_WGSL,
            LIT_WGSL,
        ];
        let look = Look {
            stroke: (0.55, 0.8),
            bend: 0.004,
            relief: 1.0,
            wet: 0.7,
            straps: &[],
        };
        let (at, out) = body::eye(1.0);
        let ball = at - out * eye::DEEP;
        let shader = dressed(ShaderMaterial::new(module.concat()), hide, look)
            .with_uniform(11, [ball.x, ball.y, ball.z, 0.0]);
        let mut whole = whale::eyeless(&MAKE);
        whole.add(&eye::lids(), Mat4::IDENTITY);
        whole.add(&eye::ball(), Mat4::IDENTITY);
        let node = scene.add(
            Mesh::from_shader(Geometry::custom(whole.mesh()), shader)
                .with_name("late-whale")
                .with_pickable(false)
                .with_frustum_culled(false)
                .with_cast_shadow(false)
                .with_receive_shadow(false),
        );
        Ok(Self { node })
    }

    /// Where her eye is from the middle of the car, in the car's coordinates, if she is there.
    pub(super) fn eye(ride: f32) -> Option<Vec3> {
        let there = (THERE.0..THERE.1).contains(&ride);
        there.then(|| {
            Vec3::new(
                -along(&ASIDE, ride),
                along(&OVER, ride),
                -along(&AHEAD, ride),
            )
        })
    }

    /// Moves her on. `lamps` is how bright those of the car are.
    pub(super) fn show(&self, scene: &mut Scene, now: &Now, lamps: f32) {
        let eye = Self::eye(now.ride);
        scene.set_visible(self.node, eye.is_some());
        let Some(at) = eye else {
            return;
        };
        let right = now.way.cross(Vec3::Y);
        let world = now.at + right * at.x + Vec3::Y * at.y - now.way * at.z;
        let turn = turned(now.ride, (-now.way.x).atan2(-now.way.z));
        let (own, _) = body::eye(1.0);
        if let Some(transform) = scene.transform_mut(self.node) {
            transform.rotation = turn;
            transform.scale = Vec3::splat(SIZE);
            transform.position = world - turn * (own * SIZE);
        }
        let (_, night) = super::sky::Sky::hours(now.ride);
        if let Some(shader) = scene.shader_mut(self.node) {
            let last = crate::links::hill::GOLDEN.sun_dir.with_y(0.12).normalize();
            shader.uniforms[0] = last.extend(night).to_array();
            shader.uniforms[1] = (now.at + Vec3::Y * 2.0).extend(0.55 * lamps).to_array();
            shader.uniforms[2] = [along(&LOOKS, now.ride), along(&INSIDE, now.ride), 0.0, 0.0];
            shader.uniforms[3] = now.way.extend(1.0).to_array();
            shader.uniforms[GAZE][3] = along(&BLINK, now.ride);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::tram::car::HALF_WIDTH;
    use crate::links::whale::shape;

    /// She looks in at the window and touches nothing of the car, not with her flukes either.
    #[test]
    fn her_eye_is_at_the_window_and_her_flank_clear_of_the_car() {
        let (own, _) = body::eye(1.0);
        let hull = shape::hull(&MAKE.weave, &[]);
        let flukes = shape::flukes(&MAKE.weave);
        let mut beside = 0;
        for tick in 0..225 {
            let ride = 41.5 + tick as f32 * 0.1;
            let Some(eye) = Whale::eye(ride) else {
                continue;
            };
            if (1.0..5.0).contains(&-eye.z) && eye.x > -9.0 {
                beside += 1;
            }
            let turn = turned(ride, 0.0);
            // Her stroke lifts her flukes and hardly moves the rest.
            for (mesh, swings) in [(&hull, 0.4), (&flukes, 7.0)] {
                for v in &mesh.vertices {
                    let p = eye + turn * ((Vec3::from(v.pos) - own) * SIZE);
                    if p.z.abs() < 5.6 && (-0.4 - swings..3.6 + swings).contains(&p.y) {
                        let off = -HALF_WIDTH - 0.2 - p.x;
                        assert!(off > 0.5, "{off} m off the car at {ride} s, {p}");
                    }
                }
            }
        }
        // For long enough to look back at her.
        assert!(beside >= 42, "{beside}");
    }

    /// The car gets dark behind her as it does behind a hill, and she blinks as the old do.
    #[test]
    fn nothing_of_her_is_sudden() {
        for (keys, least) in [(&COVERS[..], 2.9), (&BLINK[..], 0.85), (&INSIDE[..], 5.0)] {
            for pair in keys.windows(2).filter(|pair| pair[0].1 != pair[1].1) {
                assert!(pair[1].0 - pair[0].0 >= least);
            }
        }
    }
}
