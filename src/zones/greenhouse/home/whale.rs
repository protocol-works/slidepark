//! The whale over the glass: the same animal as everywhere (`crate::links::whale`), three times
//! over, lit from behind by the sun she swims before and from below by what little comes out of
//! the house. Here is also what throws her shadow.

use relic::prelude::*;

use super::Maps;
use super::course::Swim;
use crate::interact::kit::Parts;
use crate::links::whale::shape::{self, Held, Weave};
use crate::links::whale::skin::{
    self, GAZE, Look, SKIN_WGSL, SPINE_WGSL, STROKE, SWIM_WGSL, TAIL, dressed,
};
use crate::links::whale::{self as living, Make};
use crate::sea::{COMMON_WGSL, MODULE_WGSL, Sea};
use crate::zones::whale::body;

/// How much bigger she is here than the one that hung in Phase Two.
pub const GROWN: f32 = 3.0;
/// Half of her length, metres.
pub const HALF: f32 = body::LENGTH * GROWN * 0.5;
/// What her skin and what throws her shadow are called.
pub const SKIN: &str = "home-whale";
pub const CORE: &str = "home-core";
/// What her shadow alone is called, which goes over the evening.
pub const GLIDE: &str = "home-whale-shadow";
/// Her stroke: radians per second, what it has come to when the show starts (her flukes are up
/// when they go over the house), and how far it swings.
const BEAT: f32 = 1.15;
const PHASE: f32 = 4.8;
const SIZE: f32 = 0.62;
/// How her flippers are held: the one on the side she looks in from, which is raised and lowered
/// about that, and the other one.
pub const HELD: [Held; 2] = [
    Held {
        up: 0.95,
        back: 0.0,
    },
    Held {
        up: -0.10,
        back: 0.05,
    },
];
/// How far the flipper on that side is raised when she swims ahead, and how much further when she
/// leans over to look in: then it lies over the ridge.
const RAISED: (f32, f32) = (-0.5, 1.85);
/// Where she shuts her eye, metres past the middle of the house, and over how many she does.
const BLINK: (f32, f32) = (-9.6, 1.5);
/// The uniform, and the part of it, that says how far she has come out of the murk.
const THERE: (usize, usize) = (5, 2);
/// The uniform that holds the seconds of her stroke.
const CLOCK: usize = 5;

/// How she holds herself at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// The side she looks in from: `1.0` is her right.
    pub inner: f32,
    /// How much her body bends to that side, metres aside per metre squared along it.
    pub bend: f32,
    /// Seconds of the show.
    pub t: f32,
    /// How far the flipper on that side is raised over where it is made, radians.
    pub raised: f32,
}

impl Pose {
    /// How she holds herself where she is in `swim`, swimming the way `way`.
    pub fn of(swim: &Swim, t: f32, way: f32) -> Self {
        Self {
            inner: way,
            bend: -swim.bend,
            t,
            raised: RAISED.0 + RAISED.1 * swim.looks,
        }
    }

    /// Seconds her stroke has gone on for.
    pub fn clock(&self) -> f32 {
        self.t + PHASE / BEAT
    }
}

/// How far her eye is shut when her middle is `along` metres past the middle of the house: once,
/// slowly, after she has looked.
fn shut(along: f32) -> f32 {
    let k = (1.0 - (along - BLINK.0).abs() / BLINK.1).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Sets her skin to `pose`, `along` metres past the middle of the house and `there` out of the
/// murk.
pub fn hold(shader: &mut ShaderMaterial, pose: &Pose, along: f32, there: f32) {
    shader.uniforms[STROKE] = [BEAT, SIZE, pose.bend, pose.inner];
    shader.uniforms[11][3] = pose.raised;
    shader.uniforms[GAZE][3] = shut(along);
    shader.uniforms[CLOCK][0] = pose.clock();
    shader.uniforms[THERE.0][THERE.1] = there;
}

/// Uniforms: 0 = the sun, 1 = the deep and how murky it is, 2 = its haze and the gain, 3 = the
/// day, 4 = the light out of the house, 5 = the seconds of her stroke and how much of her is
/// there.
const PLACE_WGSL: &str = r#"
fn seconds() -> f32 { return model.custom[5].x; }
// She is made to look in from her right; on the way back she is her own mirror.
fn sided(d: vec3<f32>) -> vec3<f32> { return vec3<f32>(d.x * model.custom[10].w, d.yz); }
fn placed(q: vec3<f32>) -> vec3<f32> { return (model.world * vec4<f32>(sided(q), 1.0)).xyz; }
fn turned(d: vec3<f32>) -> vec3<f32> { return normalize((model.world * vec4<f32>(sided(d), 0.0)).xyz); }
fn homeward(d: vec3<f32>) -> vec3<f32> { return sided((transpose(model.world) * vec4<f32>(d, 0.0)).xyz); }
fn looks() -> f32 { return 1.0; }
"#;

const LIT_WGSL: &str = r#"
// What comes up out of the house below her: the sun on the floor and the plants, and over the pool
// the net of light that its water throws up.
fn house(p: vec3<f32>, n: vec3<f32>, t: f32) -> vec3<f32> {
    let off = max(abs(p.xz) - vec2<f32>(3.0, 10.0), vec2<f32>(0.0));
    let high = max(p.y - 8.0, 0.0);
    let falls = 1.0 / (1.0 + dot(off, off) * 0.030 + high * high * 0.030);
    let faces = pow(clamp(0.5 - 0.5 * n.y, 0.0, 1.0), 1.4);
    let o = (p.xz - vec2<f32>(0.0, -0.5)) * vec2<f32>(0.105, 0.075);
    let pool = exp(-dot(o, o));
    let lace = net((p.xz + n.xz * 1.4) / 1.9, t * 0.75);
    return model.custom[4].rgb * model.custom[4].w * falls * faces * (0.30 + (0.30 + 1.9 * pool) * lace);
}
@fragment
fn fs_main(in: Swum) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let sun = normalize(model.custom[0].xyz);
    let deep = model.custom[1].rgb;
    let haze = model.custom[2].rgb;
    let day = model.custom[3].rgb;
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let hide = hide_of(in, view);
    let n = hide.n;
    // From above, the sun through the swell; from all round, the water, of which she hides most
    // from her own underside; from below, the house.
    let down = max(dot(n, sun), 0.0);
    let threads = 0.35 + 1.5 * net(in.world_pos.xz / 2.3 - sun.xz / sun.y * in.world_pos.y / 2.3, t * 0.7);
    let round = mix(deep * 0.9, haze, smoothstep(-0.5, 1.0, n.y)) * (0.085 + 0.40 * smoothstep(-0.45, 0.7, n.y));
    var color = hide.albedo * (day * down * threads * 1.25 + round + house(in.world_pos, n, t));
    // The sun stands behind her: it creeps round her outline and comes through the thin of a fin.
    let facing = max(dot(n, view), 0.0);
    let edge = pow(1.0 - facing, 3.5);
    let behind = pow(max(dot(-view, sun), 0.0), 2.0);
    color += (haze * 0.30 + day * 0.40 * behind) * edge * smoothstep(-0.75, 0.35, n.y);
    color += hide.albedo * day * hide.thin * max(-dot(n, sun), 0.0) * 0.55;
    let r = reflect(-view, n);
    color += house(in.world_pos, -r, t) * (0.03 + 0.28 * edge) * hide.wet;
    color += haze * (0.018 + 0.16 * edge) * hide.wet * smoothstep(-0.4, 0.6, r.y);
    if (hide.eye > 0.5) {
        // What she sees stands in her eye, small and bright: the house, and the day over it.
        let lamp = normalize(view * 0.86 + vec3<f32>(sun.x * 0.6, 0.42, sun.z * 0.3));
        let gleam = smoothstep(0.945, 0.982, dot(r, lamp));
        let pane = smoothstep(0.20, 0.0, abs(dot(r, view) - 0.62)) * 0.10;
        color = color * 2.0 + hide.albedo * (haze * 1.15 + day * 0.08) + (vec3<f32>(0.95, 1.15, 1.0) * gleam + haze * pane) * (1.0 - hide.lid);
    }
    let keep = exp(-vec3<f32>(2.1, 0.82, 0.62) * model.custom[1].w * far) * smoothstep(74.0, 40.0, far) * model.custom[5].z;
    // The water under her is in her own shade.
    let shade = mix(1.0, 0.55, model.custom[5].z * smoothstep(60.0, 36.0, far));
    let veil = mix(deep * 0.55, haze, pow(smoothstep(0.0, 1.0, max(-view.y, 0.0)), 1.25)) * shade;
    return vec4<f32>((color * keep + (vec3<f32>(1.0) - keep) * veil) * model.custom[2].w, 1.0);
}
"#;

/// What she is made of here: loosely over the back, which nobody in the house ever sees.
const MAKE: Make<'static> = Make {
    weave: Weave {
        body: (84, 58),
        over: 0.24,
        fins: (36, 8),
    },
    held: HELD,
    straps: &[],
    from_below: true,
    one_side: true,
};

/// All of her that is seen, in the size of Phase Two.
pub fn skin() -> MeshData {
    living::whole(&MAKE)
}

/// What she looks like in `sea`.
pub fn material(sea: &Sea, maps: Maps) -> ShaderMaterial {
    let sun = sea.sun.normalize_or(Vec3::Y);
    let stroke = skin::stroke();
    let module = [
        MODULE_WGSL,
        COMMON_WGSL,
        &stroke,
        PLACE_WGSL,
        SPINE_WGSL,
        SWIM_WGSL,
        SKIN_WGSL,
        LIT_WGSL,
    ];
    let look = Look {
        stroke: (BEAT, SIZE),
        bend: 0.0,
        relief: 1.0,
        wet: 0.8,
        straps: &[],
    };
    dressed(ShaderMaterial::new(module.concat()), maps.hide, look)
        .with_uniform(0, [sun.x, sun.y, sun.z, sea.depth])
        .with_uniform_color_hex(1, sea.deep, sea.murk * 0.5)
        .with_uniform_color_hex(2, sea.haze, sea.gain)
        .with_uniform_color_hex(3, sea.day, 0.0)
        .with_uniform_color_hex(4, 0xd8efd0, 0.24)
}

/// Where a point of her skin is in her own space while she holds herself in `pose`.
#[cfg(test)]
pub fn swum(v: &relic::core::Vertex, pose: &Pose) -> Vec3 {
    let p = skin::swum(v, pose.clock() * BEAT, (SIZE, pose.bend, pose.raised));
    p.with_x(p.x * pose.inner)
}

/// A stiff piece of her that throws its share of the shadow.
#[derive(Clone, Copy, Debug)]
pub enum Piece {
    /// Her body between two stations.
    Body(f32, f32),
    /// Her right flipper (`1.0`) or her left one.
    Flipper(f32),
    /// The flukes.
    Flukes,
}

/// All the pieces.
pub const PIECES: [Piece; 7] = [
    Piece::Body(0.0, 0.28),
    Piece::Body(0.26, 0.54),
    Piece::Body(0.52, 0.78),
    Piece::Body(0.76, body::STUMP),
    Piece::Flipper(1.0),
    Piece::Flipper(-1.0),
    Piece::Flukes,
];

/// All the pieces in one, as she lies when she glides: what throws her shadow where nobody sees
/// more of her than that. Only what faces up is there, so that nobody below ever sees it.
pub fn gliding() -> MeshData {
    let mut whole = Parts::new();
    let flat = Pose {
        inner: 1.0,
        bend: 0.0,
        t: -PHASE / BEAT,
        raised: -0.7,
    };
    for piece in PIECES {
        let (at, turn) = piece.posed(&flat);
        whole.add(&piece.mesh(), Mat4::from_rotation_translation(turn, at));
    }
    let mut mesh = whole.mesh();
    let p = |i: u16| Vec3::from(mesh.vertices[usize::from(i)].pos);
    mesh.indices = (mesh.indices.as_chunks::<3>().0.iter())
        .filter(|[a, b, c]| (p(*b) - p(*a)).cross(p(*c) - p(*a)).y > 0.0)
        .flatten()
        .copied()
        .collect();
    mesh
}

/// How loosely what nobody sees is woven.
const LOOSE: Weave = Weave {
    body: (40, 18),
    over: 0.5,
    fins: (20, 6),
};

/// How the flipper on `side` of what throws her shadow is made.
fn made(side: f32) -> Held {
    if side > 0.0 { HELD[0] } else { HELD[1] }
}

impl Piece {
    /// The point of the spine it turns about.
    fn pivot(self) -> f32 {
        match self {
            Self::Body(a, b) => ((a + b) * 0.5 - 0.5) * body::LENGTH,
            Self::Flipper(_) => (body::SHOULDER.0 - 0.5) * body::LENGTH,
            Self::Flukes => TAIL,
        }
    }

    /// Its mesh about where it turns.
    pub fn mesh(self) -> MeshData {
        self.made(false)
    }

    /// `slim`: well inside her skin, which waves where this is stiff.
    fn made(self, slim: bool) -> MeshData {
        let mut own = match self {
            Self::Body(a, b) => {
                let mut part = shape::hull(&LOOSE, &[]);
                let (near, far) = ((a - 0.5) * body::LENGTH, (b - 0.5) * body::LENGTH);
                let vertices = &part.vertices;
                let inside = |i: &u16| (near..=far).contains(&vertices[usize::from(*i)].pos[2]);
                part.indices = (part.indices.as_chunks::<3>().0.iter())
                    .filter(|tri| tri.iter().any(inside))
                    .flatten()
                    .copied()
                    .collect();
                part
            }
            Self::Flipper(side) => {
                let mut right = shape::flipper(&LOOSE, made(side));
                if slim {
                    let root = body::skin(body::SHOULDER.0, body::SHOULDER.1);
                    let (out, back, _) = shape::flipper_axes(made(side));
                    for v in &mut right.vertices {
                        let p = Vec3::from(v.pos);
                        let (far, aft) = ((p - root).dot(out), (p - root).dot(back));
                        let t = far / shape::REACH;
                        let middle = 0.06 + 0.10 * t + 0.62 * t * t;
                        let less = out * (far * -0.15) + back * ((aft - middle) * -0.40);
                        v.pos = (p + less).to_array();
                    }
                }
                if side < 0.0 {
                    shape::mirrored(&right)
                } else {
                    right
                }
            }
            Self::Flukes => {
                let mut flukes = shape::flukes(&LOOSE);
                if slim {
                    let heart = Vec3::Z * (TAIL + 0.95);
                    for v in &mut flukes.vertices {
                        let off = (Vec3::from(v.pos) - heart) * Vec3::new(0.90, 1.0, 0.70);
                        v.pos = (heart + off).to_array();
                    }
                }
                flukes
            }
        };
        let about = match self {
            Self::Flipper(side) => {
                let root = body::skin(body::SHOULDER.0, body::SHOULDER.1);
                root.with_x(root.x * side)
            }
            _ => Vec3::Z * self.pivot(),
        };
        for v in &mut own.vertices {
            v.pos = (Vec3::from(v.pos) - about).to_array();
        }
        own
    }

    /// The same for the moments in which she is there herself: a little less than her, and inside
    /// out. So the sun is stopped by the side turned away from it, and a camera sees only the side
    /// behind her skin.
    pub fn hidden(self) -> MeshData {
        let less = match self {
            Self::Body(..) => 0.11,
            Self::Flipper(_) | Self::Flukes => 0.015,
        };
        let mut own = self.made(true);
        for v in &mut own.vertices {
            let n = Vec3::from(v.normal);
            v.pos = (Vec3::from(v.pos) - n * less).to_array();
            v.normal = (-n).to_array();
        }
        for tri in own.indices.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
        own
    }

    /// Where it is in the whale, who holds herself in `pose`, and how it is turned.
    pub fn posed(self, pose: &Pose) -> (Vec3, Quat) {
        let phase = pose.clock() * BEAT;
        let lifted = |s: f32| skin::lifted(s, phase, SIZE);
        // A fin takes the turn of the spine from beside its middle, not from its root.
        let pivot = self.pivot();
        let z = match self {
            Self::Body(..) => pivot,
            Self::Flipper(_) => pivot + 1.9,
            Self::Flukes => pivot + 0.8,
        };
        let s = z / body::LENGTH + 0.5;
        let bend = pose.bend * pose.inner;
        let slope = (lifted(s + 0.01) - lifted(s - 0.01)) / (0.02 * body::LENGTH);
        let spine =
            Quat::from_rotation_y((2.0 * bend * z).atan()) * Quat::from_rotation_x((-slope).atan());
        let at = Vec3::new(bend * z * z, lifted(s), z);
        match self {
            Self::Body(..) => (at, spine),
            Self::Flipper(side) => {
                let root = body::skin(body::SHOULDER.0, body::SHOULDER.1);
                let looks_in = side * pose.inner;
                let up = if looks_in > 0.0 {
                    HELD[0].up + pose.raised
                } else {
                    HELD[1].up
                };
                let held = up - made(side).up + skin::sculled(phase, looks_in);
                let turn = Quat::from_rotation_z(side * held)
                    * Quat::from_rotation_x(skin::twisted(phase, looks_in));
                let off = Vec3::new(root.x * side, root.y, pivot - z);
                (at + spine * off, spine * turn)
            }
            Self::Flukes => {
                let turn = skin::flipped(phase, SIZE);
                let off = Vec3::Z * (pivot - z);
                (at + spine * off, spine * Quat::from_rotation_x(-turn))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ending is the heaviest scene there is.
    #[test]
    fn all_of_her_is_light_enough() {
        let skin = skin().indices.len() / 3;
        assert!(skin < 46_000, "{skin}");
        let pieces: usize = PIECES.iter().map(|p| p.hidden().indices.len() / 3).sum();
        assert!(pieces < 9_000, "{pieces}");
        assert!(gliding().indices.len() / 3 < pieces);
    }

    /// Whichever side she looks in from, the pieces are the same animal.
    #[test]
    fn the_pieces_mirror() {
        let pose = |inner| Pose {
            inner,
            bend: -0.019,
            t: 31.0,
            raised: 1.2,
        };
        let tip = |inner: f32, side: f32| {
            let piece = Piece::Flipper(side * inner);
            let (at, turn) = piece.posed(&pose(inner));
            let mesh = piece.mesh();
            (mesh.vertices.iter())
                .map(|v| at + turn * Vec3::from(v.pos))
                .max_by(|a, b| (a.z - at.z).abs().total_cmp(&(b.z - at.z).abs()))
                .expect("it has vertices")
        };
        for side in [1.0_f32, -1.0] {
            let (one, other) = (tip(1.0, side), tip(-1.0, side));
            let mirrored = Vec3::new(-other.x, other.y, other.z);
            assert!(one.distance(mirrored) < 0.5, "{side}: {one} {mirrored}");
        }
    }
}
