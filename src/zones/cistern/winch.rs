//! What the gate is wound up with, over the gearing that was always there: a ratchet with its pawl
//! behind the handwheel, an endless chain from there up to the headstock, the light that comes in
//! under the gate, and the water that stood behind it, which falls the way water falls here: out
//! along the stones, and up.
//!
//! All of it is added with the puzzle, so the baked light knows nothing of it.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::{Vertex, WaterRippleImpulse};
use relic::prelude::*;

use super::foam::{CELL_WGSL, WHITE_WGSL};
use super::geo::{self, hash};
use super::mouths::EXIT_Z;
use super::penstock::{GATE, GATE_RISE, SPINDLE};
use super::{Mats, SPRAY, SPRING, wet};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::wheel::Wheel;

/// Turns that take the gate all the way up, and the ratchet's teeth: each of them is a hand's
/// breadth of gate.
pub(super) const TURNS: f32 = 3.0;
const TEETH: u8 = 8;
/// The wheel as the game turns it: clockwise is up.
pub(super) const WHEEL: Wheel = Wheel::pawled(-TURNS * TAU, TEETH);

/// The ratchet: how far out its teeth begin, how high they are, and where in front of the box it
/// turns.
const ROOT: f32 = 0.080;
const TOOTH: f32 = 0.017;
const RATCHET: f32 = -0.046;
/// Where round the ratchet the pawl rests on it, anticlockwise from the right, and its pin.
const RESTS: f32 = 1.83;
const PIN: Vec3 = Vec3::new(RATCHET, 0.134, 0.116);

/// The chain: how far in front of the shaft it runs, half the way across its sprockets, and from
/// one link to the next.
const CHAIN: f32 = -0.013;
const HALF: f32 = 0.05;
const LINK: f32 = 0.031;
/// The height of the upper sprocket: that of the shaft along the headstock.
const HEAD: f32 = SPRING + 0.43;

/// The foot of the tube behind the gate and its bore, and how far the foot of the gate is over the
/// floor while it is down.
const SILL: f32 = 0.40;
const BORE: f32 = 0.85;
const EDGE: f32 = 0.20;

/// Threads of water in the curtain, and places along each.
const THREADS: u32 = 112;
const STEPS: u16 = 22;
/// Seconds in which what stood behind the gate runs out when it is wide open.
const EMPTIES: f32 = 7.5;

/// Where round the shaft something is, anticlockwise from the right as the player sees it.
fn round(a: f32, r: f32) -> Vec3 {
    Vec3::new(0.0, a.sin() * r, -a.cos() * r)
}

/// What [`super::life`] moves as the wheel goes round.
pub(super) struct Winch {
    ratchet: NodeId,
    head: NodeId,
    pawl: NodeId,
    strands: [NodeId; 2],
    curtain: NodeId,
    light: usize,
    /// How far the pawl is lifted, in radians.
    lifted: f32,
    /// How much water is left behind the gate, and how hard what there is comes out.
    left: f32,
    runs: f32,
    /// When it next disturbs the ceiling.
    next: f32,
    count: u32,
}

/// Adds it to the hall.
pub(super) fn build(scene: &mut Scene, mats: &Mats) -> Winch {
    let up = Quat::IDENTITY;
    let out = Quat::from_rotation_arc(Vec3::Y, Vec3::X);
    // What stays where it is: the pawl's bracket, and a bearing for the upper sprocket.
    let mut still = Parts::new();
    still
        .block(
            Vec3::new(0.016, 0.07, 0.10),
            0.004,
            SPINDLE + PIN + Vec3::new(-0.093, -0.014, -0.006),
            up,
        )
        .rod(
            SPINDLE + PIN - Vec3::X * 0.10,
            SPINDLE + PIN + Vec3::X * 0.020,
            0.011,
            12,
        )
        .rod(
            SPINDLE.with_y(HEAD) - Vec3::X * 0.29,
            SPINDLE.with_y(HEAD) + Vec3::X * 0.022,
            0.019,
            14,
        );
    still.spawn(
        scene,
        mats.iron,
        "winch-bracket",
        Pose3::new(Vec3::ZERO, up),
    );

    let mut wheel = Parts::new();
    wheel.add(&teeth(), Mat4::from_translation(Vec3::X * RATCHET));
    pocket(&mut wheel);
    let ratchet = wheel.spawn(scene, mats.steel, "ratchet", Pose3::new(SPINDLE, up));
    let mut wheel = Parts::new();
    pocket(&mut wheel);
    let head = wheel.spawn(
        scene,
        mats.steel,
        "winch-head",
        Pose3::new(SPINDLE.with_y(HEAD), up),
    );

    // The pawl: a finger that drags over the teeth, and a tail with a weight on it that keeps it
    // down and stands out past the rim of the handwheel.
    let mut pawl = Parts::new();
    let tip = round(RESTS, ROOT) - PIN.with_x(0.0);
    let tail = -tip.normalize() * 0.165 + Vec3::Y * 0.02;
    pawl.turned(
        &[
            (0.011, -0.012),
            (0.021, -0.012),
            (0.021, 0.012),
            (0.011, 0.012),
        ],
        18,
        Vec3::ZERO,
        out,
    )
    .bent(
        &[
            tip.normalize() * 0.016,
            tip * 0.55 + Vec3::Y * 0.012,
            tip * 0.97 + Vec3::Y * 0.004,
        ],
        0.0085,
        8,
    )
    .bent(
        &[tail.normalize() * 0.016, tail * 0.5 - Vec3::Y * 0.004, tail],
        0.0065,
        8,
    )
    .egg(Vec3::new(0.019, 0.024, 0.024), tail * 1.06, up);
    let pawl = pawl.spawn(scene, mats.worn, "pawl", Pose3::new(SPINDLE + PIN, up));

    let strands = [-1.0_f32, 1.0].map(|side| {
        let mut chain = Parts::new();
        chain.add(&strand(), Mat4::IDENTITY);
        let at = SPINDLE + Vec3::new(CHAIN, 0.0, side * HALF);
        chain.spawn(scene, mats.rust, "winch-chain", Pose3::new(at, up))
    });

    let light = scene.add_point_light(PointLight::new(
        Vec3::new(GATE.x + 0.34, SILL, EXIT_Z),
        0xd9cf52,
        0.0,
        3.4,
    ));
    let curtain = scene.add(
        Mesh::from_shader(
            Geometry::custom(threads()),
            ShaderMaterial::new(wet::head() + CELL_WGSL + WHITE_WGSL + CURTAIN_WGSL)
                .transparent()
                .with_depth_write(false)
                .with_double_sided(true)
                .with_uniform(1, [SPRAY[0], SPRAY[1], SPRAY[2], 1.0]),
        )
        .with_name("gate-water")
        .with_cast_shadow(false)
        .with_pickable(false),
    );
    scene.set_visible(curtain, false);
    Winch {
        ratchet,
        head,
        pawl,
        strands,
        curtain,
        light,
        lifted: 0.0,
        left: 1.0,
        runs: 0.0,
        next: 0.0,
        count: 0,
    }
}

/// The ratchet about its shaft (`X`): as the wheel goes clockwise the pawl climbs each tooth and
/// drops off the end of it.
fn teeth() -> MeshData {
    let mut mesh = geo::empty();
    let step = TAU / f32::from(TEETH);
    let half = 0.008;
    for k in 0..TEETH {
        let from = RESTS + step * f32::from(k);
        for side in [1.0_f32, -1.0] {
            geo::patch(&mut mesh, (6, 1), |a, b| {
                let r = 0.022 + (ROOT + TOOTH * a - 0.022) * b;
                let p = round(from + step * a, r) + Vec3::X * (half * side);
                (p, Vec3::X * side, [p.y, p.z])
            });
        }
        geo::patch(&mut mesh, (6, 1), |a, b| {
            let p = round(from + step * a, ROOT + TOOTH * a);
            let n = round(from + step * a, 1.0);
            (
                p + Vec3::X * (half * (b * 2.0 - 1.0)),
                n,
                [a * 0.06, b * half * 2.0],
            )
        });
        let end = from + step;
        geo::patch(&mut mesh, (1, 1), |a, b| {
            let p = round(end, ROOT + TOOTH * a) + Vec3::X * (half * (b * 2.0 - 1.0));
            (p, round(end + FRAC_PI_2, 1.0), [a * TOOTH, b * half * 2.0])
        });
    }
    mesh
}

/// The pocket wheel the chain runs over, about its shaft: thick enough to hide where the chain
/// goes round it.
fn pocket(wheel: &mut Parts) {
    let r = HALF + 0.016;
    wheel.turned(
        &[
            (0.018, CHAIN - 0.018),
            (r * 0.62, CHAIN - 0.018),
            (r * 0.66, CHAIN - 0.015),
            (r, CHAIN - 0.015),
            (r, CHAIN - 0.006),
            (r - 0.010, CHAIN),
            (r, CHAIN + 0.006),
            (r, CHAIN + 0.015),
            (r * 0.66, CHAIN + 0.015),
            (r * 0.62, CHAIN + 0.018),
            (0.018, CHAIN + 0.018),
        ],
        28,
        Vec3::ZERO,
        Quat::from_rotation_arc(Vec3::Y, Vec3::X),
    );
    // What one sees turning of it: four holes' worth of ribs.
    for k in 0..4 {
        let a = k as f32 * FRAC_PI_2 + 0.4;
        wheel.rod(
            round(a, 0.024) + Vec3::X * (CHAIN + 0.017),
            round(a, 0.040) + Vec3::X * (CHAIN + 0.017),
            0.0045,
            6,
        );
    }
}

/// One side of the chain, from the middle of one sprocket up to that of the other, and two links
/// more: it is moved by less than that and looks as if it ran for ever.
fn strand() -> MeshData {
    let mut mesh = geo::empty();
    let links = ((HEAD - SPINDLE.y) / LINK) as u32 + 2;
    for k in 0..links {
        let across = if k % 2 == 0 { Vec3::X } else { Vec3::Z };
        let middle = Vec3::Y * ((k as f32 - 1.0) * LINK);
        geo::patch(&mut mesh, (8, 3), |a, b| {
            let (a, b) = (a * TAU, b * TAU);
            let out = (across * (a.cos() * 2.0) + Vec3::Y * a.sin()).normalize();
            let n = out * b.cos() + across.cross(Vec3::Y) * b.sin();
            let on = across * (a.cos() * 0.0095) + Vec3::Y * (a.sin() * 0.0205);
            (middle + on + n * 0.0038, n, [a * 0.02, b * 0.005])
        });
    }
    mesh
}

/// The curtain: a ribbon for every thread. The place says where along the gate it is, `-1..=1`; `u`
/// is the thread's number and which edge, `v` how far it is on its way.
fn threads() -> MeshData {
    let mut mesh = geo::empty();
    for id in 0..THREADS {
        let base = mesh.vertices.len() as u16;
        let along = (id as f32 + 0.2 + 0.6 * hash(id + 7100)) / THREADS as f32 * 2.0 - 1.0;
        for k in 0..=STEPS {
            for side in 0..2 {
                mesh.vertices.push(Vertex::new(
                    [along, 0.0, 0.0],
                    [0.0, 1.0, 0.0],
                    [(id * 2 + side) as f32, f32::from(k) / f32::from(STEPS)],
                ));
            }
        }
        for k in 0..STEPS {
            let j = base + 2 * k;
            mesh.indices.extend([j, j + 1, j + 2, j + 2, j + 1, j + 3]);
        }
    }
    // Two corners no triangle uses, for the bounds.
    for p in [
        Vec3::new(GATE.x - 0.1, 0.0, EXIT_Z - 1.2),
        Vec3::new(GATE.x + 1.6, HEAD, EXIT_Z + 1.2),
    ] {
        mesh.vertices
            .push(Vertex::new(p.to_array(), [0.0, 1.0, 0.0], [0.0, 0.0]));
    }
    mesh
}

/// Uniforms: 0 = (how hard it comes out, the foot of the gate, the water over it, half as wide as
/// the gap is); 2 = (the gate's face, the middle of the gap, how much of the tube's light there is,
/// 0); 1 and 12.. as [`wet`] has them.
const CURTAIN_WGSL: &str = r#"
struct ThreadOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    // Across it, -1..1; how long it has been under way; when it came out; which it is.
    @location(1) at: vec4<f32>,
    @location(2) side: vec3<f32>,
};
// Where thread `id` is, `t` seconds after it came out `along` the gap.
fn place(id: f32, along: f32, t: f32) -> vec3<f32> {
    let hard = model.custom[0].x;
    let own = fract(id * 0.618034);
    let fast = (0.34 + 1.75 * hard * (0.62 + 0.38 * own));
    // It clings to the iron a little before it is off.
    let clings = 1.0 - 0.45 * exp(-t * 9.0) * (1.0 - hard);
    let x = model.custom[2].x + 0.035 + fast * t * (1.0 - 0.10 * t);
    let y = model.custom[0].y - 0.012 - 0.55 * hard * own * t + 4.9 * t * t * clings;
    // It leaves the edge as one sheet, which its own skin draws together into ropes.
    let rope = floor(along * 6.5 + 0.35 * sin(along * 21.0)) + 0.5;
    let gathers = (rope / 6.5 - along) * model.custom[0].w * 0.80 * smoothstep(0.05, 0.36, t);
    let wavers = 0.010 * sin(t * 13.0 - scene.time.x * 6.0 + rope * 2.7) + 0.004 * sin(t * 31.0 + id * 2.7 - scene.time.x * 11.0);
    let z = model.custom[2].y + along * model.custom[0].w + gathers
        + (along * 0.22 + 0.13 * (own - 0.5)) * t * (0.4 + hard) + wavers * smoothstep(0.0, 0.2, t);
    return vec3<f32>(x, y, z);
}
// How long it is on its way to the ceiling.
fn lasts(id: f32) -> f32 {
    let rise = max(model.custom[0].z - model.custom[0].y, 0.05);
    let first = 0.55 * model.custom[0].x * fract(id * 0.618034);
    return (first + sqrt(first * first + 19.6 * rise)) / 9.8;
}
@vertex
fn vs_main(v: VertIn) -> ThreadOut {
    let id = floor(v.uv.x * 0.5);
    let edge = (v.uv.x - id * 2.0) * 2.0 - 1.0;
    let t = v.uv.y * v.uv.y * lasts(id) * 0.4 + v.uv.y * lasts(id) * 0.6;
    let c = place(id, v.pos.x, t);
    let way = normalize(place(id, v.pos.x, t + 0.01) - c);
    let see = normalize(scene.camera_pos.xyz - c);
    var side = cross(way, see);
    side = side / max(length(side), 1e-3);
    // Thick where it comes over the edge, drawn out as it gathers speed.
    let own = hash11(id * 3.7 + 1.0);
    let comes = 0.7 + 0.6 * hash11(floor((scene.time.x - t) * 9.0) + id * 1.7);
    let r = mix(0.013, 0.0036, smoothstep(0.0, 0.34, t)) * (0.35 + 1.25 * own * own) * comes * (0.5 + 0.5 * model.custom[0].x);
    let far = distance(c, scene.camera_pos.xyz);
    var out: ThreadOut;
    out.world_pos = c + side * edge * max(r, 0.0011 * far);
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    out.at = vec4<f32>(edge, t, scene.time.x - t, id);
    out.side = side;
    return out;
}
@fragment
fn fs_main(in: ThreadOut) -> @location(0) vec4<f32> {
    let hard = model.custom[0].x;
    let id = in.at.w;
    let t = in.at.y;
    let born = in.at.z;
    let p = in.world_pos;
    // What was a thread or a gap as it came out stays one, and draws out on its way.
    let seed = hash11(id * 5.3);
    let beads = cell(vec2<f32>(born * (21.0 + 9.0 * seed) + seed * 50.0, id * 3.1));
    let slow = cell(vec2<f32>(born * 3.1 + seed * 90.0, id * 7.7));
    // The less of it there is, the fewer threads, and the sooner they are drops.
    let much = smoothstep(0.0, 0.85, hard);
    let on = step(1.0 - smoothstep(0.02, 0.60, hard) * 0.94 - 0.05, slow * 0.72 + 0.28 * hash11(id * 9.1));
    let parted = smoothstep(0.06 + 0.22 * much, 0.16 + 0.42 * much, t);
    let neck = mix(1.0, smoothstep(0.42, 0.60, beads), parted) * on;
    if (neck < 0.02) { discard; }
    let a = in.at.x / max(sqrt(neck), 0.05);
    if (abs(a) > 1.0) { discard; }
    let see = normalize(scene.camera_pos.xyz - p);
    let wave = (cell(vec2<f32>(born * 60.0, id + a * 1.6)) - 0.5) * 0.9;
    let s = clamp(a + wave * (1.0 - abs(a)), -1.0, 1.0);
    let n = normalize(in.side * s + see * sqrt(max(1.0 - s * s, 0.02)));
    let m = mirrored(n, see);
    // Clear water: dark towards its edges, with the tube's yellow drawn together down its middle.
    let edge = smoothstep(0.45, 1.0, abs(a));
    let glow = vec3<f32>(0.62, 0.56, 0.16) * model.custom[2].z * exp(-max(p.y - model.custom[0].y, 0.0) * 1.1);
    let through = (glow * 0.26 + lit(p, -n) * 0.035 + cold(p) * 0.04) * (1.0 - 0.85 * edge);
    let glint = around(p, reflect(-see, n)) * (m + 0.06);
    let torn = smoothstep(0.55, 0.9, cell(vec2<f32>(born * 95.0, id * 3.0 + a * 4.0))) * (0.16 + 0.34 * parted);
    let light = mix(through, white(p, n) * 0.8, torn) + glint;
    let bends = (0.07 + 0.50 * edge) * smoothstep(1.0, 0.86, abs(a));
    let wet = clear(light, bends);
    return vec4<f32>(wet.rgb, wet.a * smoothstep(1.0, 0.80, abs(a)));
}
"#;

impl Winch {
    /// One frame with the gate `raised`, `0.0..=1.0`, and the hall's water at `level`.
    pub(super) fn step(
        &mut self,
        scene: &mut Scene,
        raised: f32,
        level: f32,
        (time, dt): (f32, f32),
        lamps: &[[f32; 4]],
    ) {
        let turned = raised * TURNS * TAU;
        for node in [self.ratchet, self.head] {
            if let Some(t) = scene.transform_mut(node) {
                t.rotation = Quat::from_rotation_x(-turned);
            }
        }
        let pays = (turned * HALF).rem_euclid(2.0 * LINK);
        for (node, off) in self.strands.into_iter().zip([2.0 * LINK - pays, pays]) {
            if let Some(t) = scene.transform_mut(node) {
                t.position.y = SPINDLE.y - LINK + off;
            }
        }
        // Up the tooth with the wheel, and off the end of it.
        let climbs = (turned / TAU * f32::from(TEETH)).fract() * TOOTH / 0.10;
        self.lifted = if climbs >= self.lifted {
            climbs
        } else {
            (self.lifted - dt * 5.0).max(climbs)
        };
        if let Some(t) = scene.transform_mut(self.pawl) {
            t.rotation = Quat::from_rotation_x(self.lifted);
        }

        // The gap: how high it is over the foot of the tube, and how wide there.
        let foot = EDGE + GATE_RISE * raised;
        let gap = (foot - SILL).max(0.0);
        let chord = |h: f32| (BORE * BORE - (BORE - h.min(BORE)).powi(2)).max(0.0).sqrt();
        let wide = chord(gap);
        let open = (gap / 0.30).min(1.0);
        self.left = if gap > 0.0 {
            (self.left - dt / EMPTIES * (0.25 + 0.75 * open)).max(0.0)
        } else {
            // Shut again, it gathers behind it once more.
            (self.left + dt * 0.08).min(1.0)
        };
        // The last of it only drips, and goes on dripping.
        let wanted = if gap > 0.0 {
            (self.left * 1.15 - 0.15).max(0.0).sqrt() * (0.35 + 0.65 * open) + 0.06 * self.left
        } else {
            0.0
        };
        self.runs += (wanted - self.runs) * (1.0 - (-dt * 5.0).exp());
        let lens = gap * wide;
        let glow = (lens / 0.45).min(1.0);
        if let Some(light) = scene.point_lights_mut().get_mut(self.light) {
            light.intensity = 1.5 * glow;
            light.position.y = SILL + 0.5 * gap.min(1.3) - 0.04;
        }
        let shows = self.runs > 0.004;
        scene.set_visible(self.curtain, shows);
        if !shows {
            return;
        }
        if let Some(shader) = scene.shader_mut(self.curtain) {
            shader.uniforms[0] = [self.runs, foot, level, wide * 0.97];
            shader.uniforms[2] = [GATE.x, EXIT_Z, glow.max(0.15), 0.0];
        }
        wet::light(scene, self.curtain, SPINDLE, lamps);
        if time > self.next {
            self.next = time + 0.11 + 0.3 * (1.0 - self.runs);
            self.count += 1;
            let (a, b) = (hash(self.count * 2), hash(self.count * 2 + 1));
            let rise = (2.0 * (level - foot).max(0.0) / 9.8).sqrt();
            let at = [
                GATE.x + 0.1 + (0.4 + 1.5 * self.runs * a) * rise,
                EXIT_Z + (b * 2.0 - 1.0) * wide,
            ];
            scene.push_water_ripple(WaterRippleImpulse::new(
                at,
                0.2 + 0.2 * self.runs,
                0.3 + 0.9 * self.runs,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pawl holds what the hand has wound, and its teeth are those of the ratchet one sees.
    #[test]
    fn every_tooth_is_a_hands_breadth_of_gate() {
        let teeth = WHEEL.travel.abs() / TAU * f32::from(WHEEL.teeth);
        let breadth = GATE_RISE / teeth;
        assert!((0.06..0.11).contains(&breadth), "{breadth} m");
        assert_eq!(teeth.fract(), 0.0, "the last tooth holds it wide open");
    }

    /// The chain's ends stay inside the sprockets wherever it has got to.
    #[test]
    fn the_chain_does_not_end_in_the_air() {
        let mesh = strand();
        let (low, high) = mesh
            .vertices
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), v| {
                (lo.min(v.pos[1]), hi.max(v.pos[1]))
            });
        let disc = ((HALF + 0.016_f32).powi(2) - HALF * HALF).sqrt();
        let long = HEAD - SPINDLE.y;
        for off in [0.0, LINK, 2.0 * LINK] {
            assert!(low - LINK + off < disc, "open below");
            assert!(high - LINK + off > long - disc, "open above");
        }
        assert!(
            high + LINK < long + HALF + 0.07,
            "{high} stands out above {long}"
        );
    }
}
