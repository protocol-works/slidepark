//! What has been going the same way: the whale (`crate::links::whale`). She is ahead at first; she
//! lets the rider come up beside her, keeps pace, looks in, and falls back.

use relic::prelude::*;

use super::Gallery;
use super::water::{put, sunken};
use crate::assets::{TexKind, register};
use crate::links::whale::shape::{Held, Weave};
use crate::links::whale::skin::{self, Look, SKIN_WGSL, SPINE_WGSL, SWIM_WGSL, dressed};
use crate::links::whale::{self, Make};
use crate::zone::{BuildCtx, BuildResult};

/// How far her middle is ahead of the rider, how far to the left of the tube and how high over
/// it: each at first, and then two changes by so much between two points of the ride, in metres
/// past the first window.
#[derive(Clone, Copy, Debug)]
struct Course {
    first: f32,
    changes: [(f32, f32, f32); 2],
}

const AHEAD: Course = Course {
    first: 19.0,
    changes: [(-21.3, 2.0, 31.0), (-14.0, 48.0, 73.0)],
};
const ASIDE: Course = Course {
    first: 8.4,
    changes: [(-3.8, 8.0, 33.0), (3.8, 48.0, 70.0)],
};
const OVER: Course = Course {
    first: -1.9,
    changes: [(2.3, 8.0, 33.0), (-3.4, 48.0, 70.0)],
};

impl Course {
    #[cfg(test)]
    fn at(&self, ridden: f32) -> f32 {
        let smooth = crate::links::meshkit::smooth;
        (self.changes.iter()).fold(self.first, |v, (by, a, b)| v + by * smooth(*a, *b, ridden))
    }

    fn uniforms(&self) -> [[f32; 4]; 2] {
        let [(a, b, c), (d, e, f)] = self.changes;
        [[self.first, a, b, c], [d, e, f, 0.0]]
    }
}

/// How she holds her flippers here: the one by the tube down along her side, the far one out; and
/// how far she leans to the far side when she has come up beside the rider, radians.
const HELD: [Held; 2] = [
    Held {
        up: -0.62,
        back: 0.62,
    },
    Held {
        up: 0.16,
        back: 0.2,
    },
];
const BEND: f32 = 0.017;
const LEAN: (f32, f32) = (0.06, 0.20);

/// Where she is. Uniforms 2 to 7 = her [`Course`]s, 8 = [`LEAN`].
const PLACE_WGSL: &str = r#"
fn course(k: i32, on: f32) -> f32 {
    let a = model.custom[k];
    let b = model.custom[k + 1];
    return a.x + a.y * smoothstep(a.z, a.w, on) + b.x * smoothstep(b.y, b.z, on);
}
fn seconds() -> f32 { return scene.time.x; }
// Her right, her back and the way behind her.
fn axes() -> mat3x3<f32> {
    let along = model.custom[1].xyz;
    let right = normalize(cross(along, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, along);
    // She leans a little to her far side, so that the pale of her throat comes round.
    let lean = model.custom[8].x + model.custom[8].y * smoothstep(18.0, 34.0, ridden()) + 0.03 * sin(scene.time.x * 0.5);
    return mat3x3<f32>(right * cos(lean) + up * sin(lean), up * cos(lean) - right * sin(lean), -along);
}
fn turned(d: vec3<f32>) -> vec3<f32> { return axes() * d; }
fn homeward(d: vec3<f32>) -> vec3<f32> { return transpose(axes()) * d; }
fn placed(q: vec3<f32>) -> vec3<f32> {
    let on = ridden();
    let along = model.custom[1].xyz;
    let right = normalize(cross(along, vec3<f32>(0.0, 1.0, 0.0)));
    let heart = model.custom[0].xyz + along * (on + course(2, on)) - right * course(4, on)
        + cross(right, along) * (course(6, on) + 0.12 * sin(scene.time.x * 0.43));
    return heart + axes() * (q - vec3<f32>(0.2, 0.0, 0.0));
}
// She looks at the rider once he is there to look at.
fn looks() -> f32 { return smoothstep(19.0, 29.0, ridden()) * (1.0 - smoothstep(58.0, 66.0, ridden())); }
"#;

const LIT_WGSL: &str = r#"
@fragment
fn fs_main(in: Swum) -> @location(0) vec4<f32> {
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let hide = hide_of(in, view);
    let n = hide.n;
    // Her own body keeps the light from above off her belly.
    let hollow = 0.50 + 0.50 * smoothstep(-1.0, 0.25, n.y);
    let r = reflect(-view, n);
    let edge = pow(1.0 - max(dot(n, view), 0.0), 4.0);
    var color = hide.albedo * daylight(in.world_pos, n) * hollow * 1.10;
    // What the water below her throws back shows the pale of her throat.
    color += hide.albedo * vec3<f32>(0.035, 0.150, 0.150) * smoothstep(0.35, -0.6, n.y);
    // The sun comes through the thin end of a fin.
    color += hide.albedo * vec3<f32>(0.30, 0.62, 0.50) * hide.thin * max(-dot(n, SUN), 0.0) * 0.8;
    color += water_colour(r) * (0.035 + 0.30 * edge) * hide.wet;
    color += vec3<f32>(0.5, 0.85, 0.75) * pow(max(dot(r, SUN), 0.0), 70.0) * hide.wet * 0.9;
    if (hide.eye > 0.5) {
        // A wet ball, with the light from above standing in it.
        let gleam = smoothstep(0.955, 0.985, dot(r, normalize(view * 0.9 + vec3<f32>(0.0, 1.0, 0.0))));
        color = color * 1.35 + vec3<f32>(0.55, 0.95, 0.88) * gleam * (1.0 - hide.lid);
    }
    return vec4<f32>(drowned(color, in.world_pos), 1.0);
}
"#;

/// Puts her in the sea.
pub(super) fn add(scene: &mut Scene, ctx: &mut BuildCtx<'_>, line: &Gallery) -> BuildResult<()> {
    let mut map = |file: &str, kind| -> BuildResult<TextureId> {
        Ok(register(scene, &ctx.assets.texture(file, kind)?))
    };
    let hide = (
        map("links/first_whale_albedo.jpg", TexKind::Color)?,
        map("links/first_skin_height.jpg", TexKind::Data)?,
    );
    let stroke = skin::stroke();
    let parts = [
        &stroke, PLACE_WGSL, SPINE_WGSL, SWIM_WGSL, SKIN_WGSL, LIT_WGSL,
    ];
    let look = Look {
        stroke: (1.45, 1.0),
        bend: BEND,
        relief: 1.0,
        wet: 0.75,
        straps: &[],
    };
    let mut material =
        dressed(sunken(line, true, &parts), hide, look).with_uniform(8, [LEAN.0, LEAN.1, 0.0, 0.0]);
    for (k, course) in [AHEAD, ASIDE, OVER].iter().enumerate() {
        let [a, b] = course.uniforms();
        material = material
            .with_uniform(2 + 2 * k, a)
            .with_uniform(3 + 2 * k, b);
    }
    put(scene, whale::whole(&MAKE), material, "sea-whale");
    Ok(())
}

/// What she is made of: closely, as she comes near enough to count the folds round her eye.
const MAKE: Make<'static> = Make {
    weave: Weave {
        body: (112, 82),
        over: 0.36,
        fins: (54, 13),
    },
    held: HELD,
    straps: &[],
    from_below: false,
    one_side: true,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::whale::shape;
    use crate::zones::whale::body;

    /// She comes close enough to look in and never touches the tube.
    #[test]
    fn the_whale_comes_up_beside_the_tube_and_not_into_it() {
        // Her flank and the near flipper, sculled as far out as `SWIM_WGSL` can put it.
        let root = body::skin(body::SHOULDER.0, body::SHOULDER.1);
        let mut points: Vec<Vec3> = (shape::hull(&MAKE.weave, &[]).vertices.iter())
            .map(|v| Vec3::from(v.pos))
            .collect();
        let flipper = shape::flipper(&MAKE.weave, HELD[0]);
        for up in [-0.22_f32, 0.0, 0.22] {
            let spin = Quat::from_rotation_z(up);
            points.extend(
                (flipper.vertices.iter()).map(|v| root + spin * (Vec3::from(v.pos) - root)),
            );
        }
        let reach = (points.iter())
            .flat_map(|p| {
                let p = *p + Vec3::X * (BEND * p.z * p.z - 0.2);
                [LEAN.0 - 0.03, LEAN.0 + LEAN.1 + 0.03]
                    .map(|lean| (Quat::from_rotation_z(lean) * p).x)
            })
            .fold(0.0_f32, f32::max);
        let nearest = (0..=800)
            .map(|k| ASIDE.at(k as f32 * 0.1))
            .fold(f32::MAX, f32::min);
        assert!(nearest - reach > 1.2, "{nearest} {reach}");
        assert!(nearest < 5.5);
        // Beside the rider for long enough to be looked at, and behind him at the end.
        let beside = (0..800)
            .filter(|k| AHEAD.at(*k as f32 * 0.1).abs() < 3.0)
            .count();
        assert!(beside > 180, "{beside}");
        assert!(AHEAD.at(0.0) > 10.0 && AHEAD.at(70.0) < -8.0);
    }
}
