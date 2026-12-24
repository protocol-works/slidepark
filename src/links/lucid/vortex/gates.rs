//! The four strips of film that hang across the way. Whoever comes slides at a picture as large as a
//! house; it is drawn on, picture by picture, as a projector draws film, and what comes to stand before
//! them is the frame that somebody has cut out, with somebody standing in it. From the last nothing has
//! been cut out: there one slides into the picture.

use relic::glam::Mat3;
use relic::prelude::*;

use super::super::super::meshkit::{Batch, smooth};
use super::super::film::{PLACED_WGSL, module};
use super::{Axis, LONG};
use crate::interact::kit::Parts;
use crate::zones::deep_sky::looks::unseen;

/// How far along the vortex each of them hangs. The last is its end.
pub const GATES: [f32; 4] = [37.0, 70.0, 105.0, LONG];
/// How wide the film is, and from one picture to the next.
pub const WIDE: f32 = 5.6;
pub const PITCH: f32 = 3.72;
/// Half of what is cut out of it.
pub const HALF: Vec2 = Vec2::new(2.24, 1.68);
/// How far the middle of a picture is over the middle of the vortex.
const OVER: f32 = 0.28;
/// How wide the last one opens: no wider than the tube behind it.
const OPENS: f32 = 0.84;
/// How many pictures there are over and under the one that counts.
const MANY: i32 = 7;
/// How many pictures are drawn on before it, and how far off whoever comes is when each of them is: from
/// where to where.
const DRAWN: [(f32, f32); 3] = [(25.5, 23.0), (19.5, 17.0), (13.5, 11.0)];

/// How many pictures the film still has to go when whoever comes is `off` metres away.
pub fn to_go(off: f32) -> f32 {
    (DRAWN.iter())
        .map(|&(from, to)| 1.0 - smooth(from, to, off))
        .sum()
}

/// Uniform 0 = (which strip it is, whether the picture that counts is there, how bright, seconds), 1 = (how
/// near whoever slides into it is, and how far it has opened, metres).
const STRIP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let i = floor(in.uv.y + 0.5);
    // A picture is 0.80 of the film wide here, with the holes beside it.
    let q = vec2<f32>(in.uv.x, (in.uv.y - i) * PITCH / WIDE);
    let pixel = max(fwidth(in.uv.x), fwidth(in.uv.y) * PITCH / WIDE);
    let soft = max(pixel, 0.0012);
    let edge = rounded(q, HALF / WIDE, 0.030);
    let which = model.custom[0].x;
    let cut = abs(i) < 0.5 && model.custom[0].y < 0.5;
    if (cut && edge < 0.0) { discard; }
    var cell = floor(hash21(vec2<f32>(i * 1.7 + 3.0, which * 5.3 + 1.0)) * 25.99);
    if (abs(i) < 0.5) { cell = 28.0; }
    if (i < -0.5 && i > -3.5) { cell = NEXT[i32(which) * 3 + i32(-i) - 1]; }
    var c = BASE;
    let bright = model.custom[0].z;
    let near = model.custom[1].x * step(abs(i), 0.5);
    // It takes whoever slides into it as water does: in rings about the place, and there it opens.
    let place = vec2<f32>(0.0, -SINKS / WIDE);
    let reach = length(q - place) * WIDE;
    let open = model.custom[1].y;
    if (abs(i) < 0.5 && reach < open) { discard; }
    let ring = sin(reach * 9.0 - model.custom[0].w * 7.0) * near * exp(-reach * 0.9);
    let lamp = 0.82 + 0.40 * exp(-dot(q, q) * 6.0);
    if (edge < soft) {
        let bent = q + normalize(q - place + 1e-4) * ring * 0.016;
        let at = vec2<f32>(bent.x, -bent.y) * WIDE / (2.0 * HALF) + 0.5;
        let seen = picture(cell, at, blur_of(pixel, 2.0 * HALF.x / WIDE)) * (1.0 + 0.55 * ring);
        c = mix(BASE, seen * lamp, smoothstep(soft, -soft, edge));
        c += vec3<f32>(1.0, 0.62, 0.28) * near * exp(-max(reach - open, 0.0) * 7.0) * 0.6 * step(0.001, open);
    }
    // Four holes to a picture on either side.
    let hole = vec2<f32>(abs(q.x) - 0.452, (fract(in.uv.y * 4.0 + 0.5) - 0.5) / 4.0 * PITCH / WIDE);
    c = mix(c, HOLE, smoothstep(soft, -soft, rounded(hole, vec2<f32>(0.024, 0.030), 0.009)));
    // Where it was cut, the edge catches the light.
    if (cut) { c += vec3<f32>(1.0, 0.66, 0.34) * exp(-edge * 90.0) * 0.7; }
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    c = mix(c * bright, vec3<f32>(0.050, 0.026, 0.013), 1.0 - exp(-far * 0.005));
    return vec4<f32>(c, 1.0);
}
"#;

/// The strips, and what somebody can stand on in what was cut out.
pub struct Gates {
    films: [NodeId; 4],
    steps: Vec<NodeId>,
    axis: Axis,
    turn: Quat,
}

impl Gates {
    pub fn new(scene: &mut Scene, axis: Axis, sheet: TextureId, metal: StandardMaterial) -> Self {
        let mut strip = Parts::new();
        let tall = 2.0 * MANY as f32 + 1.0;
        strip.sheet(6, 60, |u, v| {
            let (x, y) = (u - 0.5, (v - 0.5) * tall);
            // It hangs a little hollow, and swings out where it is far from the way.
            let z = 0.9 * x * x + 0.012 * (y * PITCH).powi(2) * 0.3;
            (Vec3::new(x * WIDE, y * PITCH, -z), [x, y])
        });
        let strip = Geometry::custom(strip.mesh());
        // What comes before the frame that counts, for each of them.
        let next = [
            10.0, 3.0, 7.0, 9.0, 12.0, 16.0, 20.0, 22.0, 24.0, 26.0, 27.0, 29.0,
        ]
        .map(|cell: f32| format!("{cell:.1}"))
        .join(", ");
        let consts = format!(
            "const WIDE = {WIDE:.4};\nconst PITCH = {PITCH:.4};\nconst HALF = vec2<f32>({:.4}, {:.4});\nconst SINKS = {:.4};\nvar<private> NEXT: array<f32, 12> = array<f32, 12>({next});\n",
            HALF.x,
            HALF.y,
            OVER + super::OVER - 0.15
        );
        let look = ShaderMaterial::new(module(&[&consts, PLACED_WGSL, STRIP_WGSL]))
            .with_double_sided(true)
            .with_texture(0, sheet);
        let films = std::array::from_fn(|k| {
            let last = f32::from(u8::from(k == GATES.len() - 1));
            let look = look.clone().with_uniform(0, [k as f32, last, 1.0, 0.0]);
            scene.add(unseen(strip.clone(), look, "film-gate"))
        });
        // Two brackets, one on either side of the trough, and what they are clamped to the film with.
        let mut step = Batch::new();
        for side in [-1.0, 1.0] {
            let x = side * (HALF.x - 0.46);
            step.cuboid(
                Vec3::new(x, -HALF.y - 0.03, 0.16),
                Vec3::new(0.46, 0.022, 0.22),
                Quat::IDENTITY,
            );
            for off in [-0.36, 0.36] {
                let from = Vec3::new(x + off, -HALF.y - 0.05, 0.34);
                step.rod(from, Vec3::new(x + off, -HALF.y - 0.42, 0.0), 0.014, 8);
            }
            // Something to hold on to.
            let post = side * (HALF.x - 0.05);
            step.rod(
                Vec3::new(post, -HALF.y, 0.30),
                Vec3::new(post, -HALF.y + 1.05, 0.30),
                0.018,
                8,
            );
            step.rod(
                Vec3::new(post, -HALF.y + 1.05, 0.30),
                Vec3::new(post, -HALF.y + 1.05, -0.12),
                0.018,
                8,
            );
        }
        let mut steps = Vec::new();
        for mesh in step.finish() {
            let mesh = Geometry::custom(mesh);
            for _ in 0..GATES.len() - 1 {
                steps.push(
                    scene.add(
                        Mesh::new(mesh.clone(), metal)
                            .with_name("gate-steps")
                            .with_cast_shadow(false),
                    ),
                );
            }
        }
        let turn = Quat::from_mat3(&Mat3::from_cols(axis.right, axis.up, -axis.on));
        Self {
            films,
            steps,
            axis,
            turn,
        }
    }

    /// Where the middle of the picture that counts is at gate `k`, for a rider at `x`.
    pub fn middle(&self, k: usize, x: f32) -> Vec3 {
        let high = OVER + PITCH * to_go(GATES[k] - x);
        self.axis.origin + self.axis.on * GATES[k] + self.axis.up * high
    }

    /// Where somebody stands in what was cut out of it, on the one side or the other.
    pub fn stand(&self, k: usize, x: f32) -> Vec3 {
        let side = if k == 1 { -1.0 } else { 1.0 };
        self.middle(k, x) + self.axis.right * (side * (HALF.x - 0.62))
            - self.axis.up * (HALF.y + 0.008)
            - self.axis.on * 0.17
    }

    /// The next of them before a rider at `x`, but for the last.
    pub fn next(x: f32) -> usize {
        (GATES[..GATES.len() - 1].iter())
            .position(|gate| x < gate + 0.6)
            .unwrap_or(GATES.len() - 2)
    }

    pub fn show(&self, scene: &mut Scene, x: f32, bright: f32, time: f32) {
        for (k, gate) in GATES.iter().enumerate() {
            let place = self.middle(k, x);
            let near = smooth(6.0, 1.5, gate - x);
            let nodes = [Some(self.films[k]), self.steps.get(k).copied()];
            for node in nodes.into_iter().flatten() {
                if let Some(transform) = scene.transform_mut(node) {
                    transform.position = place;
                    transform.rotation = self.turn;
                }
                scene.set_visible(node, (-0.4..60.0).contains(&(gate - x)) || k == 3);
            }
            if let Some(shader) = scene.shader_mut(self.films[k]) {
                shader.uniforms[0][2] = bright;
                shader.uniforms[0][3] = time;
                if k == GATES.len() - 1 {
                    // As wide as the tube before one is there.
                    shader.uniforms[1][..2]
                        .copy_from_slice(&[near, OPENS * smooth(2.8, 0.5, gate - x)]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_cut_out_stands_still_before_anybody_comes_to_it() {
        assert_eq!(to_go(40.0), 3.0);
        assert_eq!(to_go(9.0), 0.0);
        assert_eq!(to_go(0.0), 0.0);
        let mut last = 3.0;
        for k in 0..400 {
            let now = to_go(40.0 - 0.1 * k as f32);
            assert!(now <= last + 1e-5, "it is never drawn back");
            last = now;
        }
        // The trough goes through it, with a hand's width all round and room for somebody beside it.
        let under = HALF.y - OVER - super::super::OVER;
        assert!(under > 0.85 + 0.12, "{under}");
        assert!(HALF.x - 0.62 - 0.32 > 0.85 + 0.1);
    }
}
