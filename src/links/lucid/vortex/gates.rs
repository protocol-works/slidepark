//! The four strips of film that hang across the way. Three of them hang over it at first, so that one sees to the
//! end below them; they come down picture by picture, as a projector draws film: one stands in the way, as
//! large as a house, and what comes to stand there just in time is the frame that somebody has cut out, with
//! somebody standing in it. From the last nothing has been cut out. It is there from the start, the
//! brightest thing there is, and one slides into its picture.

use relic::glam::Mat3;
use relic::prelude::*;

use super::super::super::meshkit::{Batch, smooth};
use super::super::film::{Film, PLACED_WGSL};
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
/// How wide the last one opens, and how far off whoever comes is when it begins to.
const OPENS: f32 = 1.1;
const FROM: f32 = 6.0;
/// How many pictures there are over and under the one that counts. Those before it end one under it.
const MANY: i32 = 7;
/// Half of the light round the last.
const HALO: f32 = 11.0;
/// How many pictures are drawn on before it, and how far off whoever comes is when each of them is: from
/// where to where.
const DRAWN: [(f32, f32); 3] = [(26.5, 24.0), (20.5, 18.0), (13.5, 11.0)];

/// How many pictures the film still has to go when whoever comes is `off` metres away.
pub fn to_go(off: f32) -> f32 {
    (DRAWN.iter())
        .map(|&(from, to)| 1.0 - smooth(from, to, off))
        .sum()
}

/// Texture 3 is the room at the end. Uniform 0 = (which strip it is, whether the picture that counts is there,
/// how bright, seconds), 1 = (how near whoever slides into it is, how far it has opened in metres, how bright the
/// room is, how much of the strip is as it was then).
const STRIP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let i = floor(in.uv.y + 0.5);
    let last = model.custom[0].y > 0.5;
    if (!last && in.uv.y < -1.5) { discard; }
    // A picture is 0.80 of the film wide here, with the holes beside it.
    let q = vec2<f32>(in.uv.x, (in.uv.y - i) * PITCH / WIDE);
    let pixel = max(fwidth(in.uv.x), fwidth(in.uv.y) * PITCH / WIDE);
    let soft = max(pixel, 0.0012);
    let edge = rounded(q, HALF / WIDE, 0.030);
    let which = model.custom[0].x;
    let cut = abs(i) < 0.5 && !last;
    if (cut && edge < 0.0) { discard; }
    var cell = any_cell(hash21(vec2<f32>(i * 1.7 + 3.0, which * 5.3 + 1.0)));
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
    // It goes by too fast to be bright right beside whoever slides through.
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    let calm = mix(0.35, 1.0, smoothstep(2.5, 9.0, far));
    if (edge < soft) {
        let bent = q + normalize(q - place + 1e-4) * ring * 0.016;
        let at = vec2<f32>(bent.x, -bent.y) * WIDE / (2.0 * HALF) + 0.5;
        var seen = vec3<f32>(0.0);
        if (last && abs(i) < 0.5) {
            // The room, large and sharp, and brighter than anything else.
            let lod = clamp(log2(max(pixel * 2048.0 / 0.80, 1e-4)) - 0.35, 0.0, 9.0);
            seen = textureSampleLevel(tex3, tex_sampler, clamp(at, vec2<f32>(0.002), vec2<f32>(0.998)), lod).rgb * model.custom[1].z * (1.0 + 0.55 * ring);
        } else {
            seen = day(picture(cell, at, blur_of(pixel, 2.0 * HALF.x / WIDE)), model.custom[1].w) * select(0.45 + 0.8 * calm, 0.45, last);
        }
        c = mix(BASE, seen * lamp, smoothstep(soft, -soft, edge));
        // Round the hole in it there is less and less picture, and more and more of the light behind.
        let glow = near * step(0.001, open) * exp(-max(reach - open, 0.0) * 4.0);
        let warm = vec3<f32>(1.12, 0.58, 0.26) * mix(0.62, 1.0, smoothstep(1.8, 6.0, far));
        c = mix(c, warm, clamp(glow, 0.0, 1.0) * 0.85);
    }
    // Four holes to a picture on either side.
    let hole = vec2<f32>(abs(q.x) - 0.452, (fract(in.uv.y * 4.0 + 0.5) - 0.5) / 4.0 * PITCH / WIDE);
    let light = mix(HOLE * 1.6, colour_of(cell) * 1.3, model.custom[1].w) * select(1.0, 0.6, last) * calm;
    c = mix(c, light, smoothstep(soft, -soft, rounded(hole, vec2<f32>(0.024, 0.030), 0.009)));
    // Where it was cut, the edge catches the light.
    if (cut) { c += vec3<f32>(0.80, 0.86, 1.0) * exp(-edge * 90.0) * 0.8 * calm; }
    if (!last) { c += vec3<f32>(0.80, 0.86, 1.0) * exp(-(in.uv.y + 1.5) * 40.0) * 0.5; }
    // Nothing dims the last.
    let haze = select(1.0 - exp(-far * 0.005), 0.0, last);
    c = mix(c * bright, mix(vec3<f32>(0.0045, 0.0052, 0.0105), vec3<f32>(0.011, 0.018, 0.058), model.custom[1].w), haze);
    return vec4<f32>(c, 1.0);
}
"#;

/// The light of the room at the end, in the dust about it. `uv` is from -1 to 1. Uniform 0.x = how much.
const HALO_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    // About a picture, and round further out.
    let r = length(in.uv);
    let off = length(max(abs(in.uv) - vec2<f32>(0.20, 0.15), vec2<f32>(0.0)));
    let much = (0.55 * exp(-off * 13.0) + 0.30 * exp(-off * 4.5)) * smoothstep(1.0, 0.45, r);
    return vec4<f32>(vec3<f32>(1.0, 0.62, 0.36) * much * model.custom[0].x, 1.0);
}
"#;

/// The strips, and what somebody can stand on in what was cut out.
pub struct Gates {
    films: [NodeId; 4],
    halo: NodeId,
    steps: Vec<NodeId>,
    axis: Axis,
    turn: Quat,
}

impl Gates {
    /// `room` is the picture that one slides into.
    pub fn new(
        scene: &mut Scene,
        axis: Axis,
        film: &Film,
        room: TextureId,
        metal: StandardMaterial,
    ) -> Self {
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
        let look = film
            .look(&[&consts, PLACED_WGSL, STRIP_WGSL])
            .with_double_sided(true)
            .with_texture(3, room);
        let films = std::array::from_fn(|k| {
            let last = f32::from(u8::from(k == GATES.len() - 1));
            let look = look.clone().with_uniform(0, [k as f32, last, 1.0, 0.0]);
            scene.add(unseen(strip.clone(), look, "film-gate"))
        });
        // Two brackets, one on either side of the trough, with raised edge lips, diagonal struts,
        // stanchion collars, and grab rails clamped to the film.
        let mut step = Batch::new();
        for side in [-1.0, 1.0] {
            let x = side * (HALF.x - 0.46);
            step.cuboid(
                Vec3::new(x, -HALF.y - 0.03, 0.16),
                Vec3::new(0.46, 0.022, 0.22),
                Quat::IDENTITY,
            );
            // Front toe-kick lip and rear clamp bar.
            step.cuboid(
                Vec3::new(x, -HALF.y - 0.002, 0.375),
                Vec3::new(0.46, 0.018, 0.012),
                Quat::IDENTITY,
            );
            step.cuboid(
                Vec3::new(x, -HALF.y - 0.055, -0.02),
                Vec3::new(0.46, 0.045, 0.025),
                Quat::IDENTITY,
            );
            for off in [-0.36, 0.36] {
                let from = Vec3::new(x + off, -HALF.y - 0.05, 0.34);
                let foot = Vec3::new(x + off, -HALF.y - 0.42, 0.0);
                step.rod(from, foot, 0.016, 8);
                step.cuboid(
                    foot + Vec3::new(0.0, 0.02, 0.01),
                    Vec3::new(0.045, 0.045, 0.018),
                    Quat::IDENTITY,
                );
            }
            // Something to hold on to, with a flanged base collar and mid-rail tie.
            let post = side * (HALF.x - 0.05);
            step.cone(
                Vec3::new(post, -HALF.y - 0.01, 0.30),
                Vec3::new(post, -HALF.y + 0.07, 0.30),
                0.042,
                0.022,
                10,
            );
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
            step.rod(
                Vec3::new(post, -HALF.y + 0.54, 0.30),
                Vec3::new(post, -HALF.y + 0.54, -0.06),
                0.013,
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
        let mut halo = Parts::new();
        halo.sheet(1, 1, |u, v| {
            let at = Vec2::new(2.0 * u - 1.0, 2.0 * v - 1.0);
            ((at * HALO).extend(0.0), at.to_array())
        });
        let glow = film
            .look(&[PLACED_WGSL, HALO_WGSL])
            .additive()
            .with_depth_write(false)
            .with_double_sided(true);
        let place = axis.origin + axis.on * (LONG + 0.5) + axis.up * OVER;
        let halo = unseen(Geometry::custom(halo.mesh()), glow, "film-halo")
            .with_position(place)
            .with_rotation(turn);
        Self {
            films,
            halo: scene.add(halo),
            steps,
            axis,
            turn,
        }
    }

    /// Where the middle of the picture that counts is at gate `k`, for a rider at `x`.
    pub fn middle(&self, k: usize, x: f32) -> Vec3 {
        // The last is there from the start.
        let still = if k + 1 < GATES.len() {
            to_go(GATES[k] - x)
        } else {
            0.0
        };
        let high = OVER + PITCH * still;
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

    /// `then(x)` is how much of what is there is as it was in August 1988.
    pub fn show(
        &self,
        scene: &mut Scene,
        x: f32,
        bright: f32,
        time: f32,
        then: impl Fn(f32) -> f32,
    ) {
        for (k, gate) in GATES.iter().enumerate() {
            let place = self.middle(k, x);
            let off = gate - x;
            let near = smooth(FROM, 2.0, off);
            let nodes = [Some(self.films[k]), self.steps.get(k).copied()];
            for node in nodes.into_iter().flatten() {
                if let Some(transform) = scene.transform_mut(node) {
                    transform.position = place;
                    transform.rotation = self.turn;
                }
                scene.set_visible(node, (-0.4..60.0).contains(&off) || k == 3);
            }
            if let Some(shader) = scene.shader_mut(self.films[k]) {
                shader.uniforms[0][2] = bright;
                shader.uniforms[0][3] = time;
                // It shines from afar, and is a room by the time that one comes to it.
                let room = 1.15 + 1.5 * smooth(9.0, 45.0, off);
                let open = if k + 1 == GATES.len() {
                    OPENS * smooth(FROM, 0.6, off)
                } else {
                    0.0
                };
                shader.uniforms[1] = [near, open, room, then(*gate)];
            }
        }
        if let Some(shader) = scene.shader_mut(self.halo) {
            // The further away, the more dust there is before it; and once it opens one looks past it.
            let off = LONG - x;
            shader.uniforms[0][0] =
                (0.9 + 1.7 * smooth(20.0, 80.0, off)) * smooth(FROM + 1.0, 18.0, off);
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
        const { assert!(HALF.y - OVER - super::super::OVER > 0.85 + 0.12) };
        const { assert!(HALF.x - 0.62 - 0.32 > 0.85 + 0.1) };
    }
}
