//! The tenth slide: it comes out of the ceiling, curls round once, stops in the air over the
//! basin with its lip half under the air, and drips on to it. Hit it and the whole curl swings,
//! slowly, ploughs through the air and brings a little of the ceiling down. It also takes the
//! weight of whoever the counter has let in.

use std::f32::consts::TAU;
use std::sync::Arc;

use relic::prelude::*;

use super::air::AIR;
use super::ceiling::{HOLE, height};
use super::geo::{Frame, Point, Sheets, frames, tube};
use super::paint::Paint;
use super::spray::{Crowd, Look, When};
use super::wet;
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Trigger};
use crate::zone::Collider;

/// Inner and outer radius of the tube.
pub(super) const INNER: f32 = 0.46;
pub(super) const OUTER: f32 = 0.492;
/// How far the curl stands from its own axis.
const CURL: f32 = 0.95;
/// Where the tube hangs from: everything of it turns about this point.
pub(super) const PIN: Vec3 = Vec3::new(HOLE.x, 3.9, HOLE.y);
/// The places along the lip that drip, and the drops each lets go of at a time: a large one, and
/// two small ones after it.
pub(super) const PLACES: usize = 5;
pub(super) const DROPS: usize = PLACES * 3;
/// How far the curl swings when something hits it, for how long, and how often: a lip that moves
/// half a metre, as slowly as a weight on two and a half metres of cable does.
const SWING: f32 = 0.205;
const SWINGS: f32 = 4.5;
const SECONDS: f32 = 14.5;

/// From where to where the curl goes round its axis, in radians, and how far the last length runs
/// out from there.
const TURNS: (f32, f32) = (0.36, 7.8);
const STRAIGHT: Vec2 = Vec2::new(-0.85, 0.05);

/// Where the curl is at angle `a` of its turns, seen from above and from the hole.
fn round_at(a: f32) -> Vec2 {
    Vec2::new(a.cos() - 1.0, a.sin()) * CURL
}

/// The centreline from above the ceiling to the lip.
fn line() -> Vec<Vec3> {
    let mut points = vec![
        Vec3::new(HOLE.x, 4.4, HOLE.y),
        Vec3::new(HOLE.x, 3.75, HOLE.y),
        Vec3::new(HOLE.x, 3.12, HOLE.y + 0.07),
    ];
    let ((from, to), fall) = (TURNS, 1.27 / TAU);
    for k in 0..=18 {
        let a = from + (to - from) * k as f32 / 18.0;
        let y = 2.63 - fall * (a - from);
        let at = HOLE + round_at(a);
        points.push(Vec3::new(at.x, y, at.y));
    }
    // The last length runs out straight and lifts a little.
    let last = points[points.len() - 1];
    points.push(last + Vec3::new(-0.4, -0.015, 0.02));
    points.push(last + Vec3::new(STRAIGHT.x, 0.0, STRAIGHT.y));
    CatmullRomCurve::new(points).spaced_points(110)
}

/// The middle of the open lip and the way it faces.
pub(super) fn lip() -> (Vec3, Vec3) {
    let line = line();
    let n = line.len();
    (
        line[n - 1],
        (line[n - 1] - line[n - 2]).normalize_or(Vec3::NEG_X),
    )
}

/// Where the drops leave the upper edge of the lip, and where they meet the air.
pub(super) fn fall() -> (Vec3, Vec3) {
    let (lip, way) = lip();
    let from = lip + way * 0.05 + Vec3::Y * 0.452;
    (from, from.with_y(AIR))
}

/// A flange round the tube at `frame`: a band from radius `inner` to `outer`, `half` wide each
/// way.
fn band(sheets: &mut Sheets, frame: &Frame, (inner, outer): (f32, f32), half: f32) {
    let circle = |along: f32, radius: f32| -> Vec<Point> {
        (0..=36)
            .map(|k| {
                let a = k as f32 / 36.0 * TAU;
                let out = frame.up * a.cos() + frame.right * a.sin();
                let at = frame.at + frame.along * along + out * radius;
                (at, Vec2::new(a * radius, along + radius))
            })
            .collect()
    };
    for (a, b) in [
        ((-half, inner), (-half, outer)),
        ((-half, outer), (half, outer)),
        ((half, outer), (half, inner)),
    ] {
        sheets.whole(&[circle(a.0, a.1), circle(b.0, b.1)], false);
    }
}

/// What the rest of the hall needs to move it.
#[derive(Clone, Debug)]
pub(super) struct Tenth {
    /// Turns about [`PIN`]: the idle sway.
    pub sway: NodeId,
    /// Turns about the same point inside it: the weight of somebody who climbs in.
    pub weight: NodeId,
    /// And inside that: what a hit sets going.
    pub swing: NodeId,
    /// Its skins, outside and inside.
    pub skins: [NodeId; 2],
    /// The drops, those of one place after another.
    pub drops: Vec<NodeId>,
    /// The surface of the air under them.
    pub pool: NodeId,
}

/// The way of the whole tube in a sixth of its steps.
pub(super) fn coarse() -> Vec<Frame> {
    let all = frames(&line(), Vec3::X);
    let last = all.len() - 1;
    (0..last).step_by(4).chain([last]).map(|k| all[k]).collect()
}

/// Builds the slide; returns its handles and every mesh of it.
pub(super) fn build(
    scene: &mut Scene,
    paint: &Paint,
    colliders: &mut Vec<Collider>,
) -> (Tenth, Vec<NodeId>) {
    let pin = Transform::from_translation(PIN);
    let sway = scene.add_group("tenth-sway", pin);
    let weight = scene.add_group_to(sway, "tenth-weight", Transform::IDENTITY);
    let swing = scene.add_group_to(weight, "tenth-swing", Transform::IDENTITY);
    let line = line();
    let all = frames(&line, Vec3::X);
    let home = Mat4::from_translation(-PIN);
    let mut nodes = Vec::new();
    let mut add = |scene: &mut Scene, sheets: Sheets, material: StandardMaterial, name: &str| {
        let mut own = Vec::new();
        for mut mesh in sheets.finish() {
            for v in &mut mesh.vertices {
                v.pos = home.transform_point3(Vec3::from(v.pos)).to_array();
            }
            let mesh = Mesh::new(Geometry::custom(mesh), material).with_name(name);
            own.push(scene.add_mesh_to(swing, mesh));
        }
        nodes.extend(own.iter().copied());
        own
    };

    let mut skin = Sheets::new();
    skin.whole(&tube(&all, OUTER, 40, Vec2::new(0.2, 1.0)), true);
    // The lip is rolled outwards.
    let end = all[all.len() - 1];
    let round: Vec<Vec3> = (0..=40)
        .map(|k| {
            let a = k as f32 / 40.0 * TAU;
            let out = end.up * a.cos() + end.right * a.sin();
            end.at + out * ((INNER + OUTER) * 0.5 + 0.004)
        })
        .collect();
    skin.whole(&tube(&frames(&round, end.along), 0.03, 12, Vec2::ONE), true);
    let mut bolts = Parts::new();
    for at in [14_usize, 36, 58, 80, 101] {
        let f = all[at.min(all.len() - 1)];
        for s in [-0.014, 0.014] {
            let half = Frame {
                at: f.at + f.along * s,
                ..f
            };
            band(&mut skin, &half, (OUTER - 0.01, OUTER + 0.045), 0.012);
        }
        for k in 0..14 {
            let a = (k as f32 + 0.5) / 14.0 * TAU;
            let out = f.up * a.cos() + f.right * a.sin();
            let at = f.at + out * (OUTER + 0.024);
            bolts.rod(at - f.along * 0.034, at + f.along * 0.034, 0.0075, 6);
        }
    }
    let outside = add(scene, skin, paint.tenth, "tenth-skin");
    let mut inside = Sheets::new();
    inside.whole(&tube(&all, INNER, 36, Vec2::new(0.2, 1.0)), false);
    let lining = add(scene, inside, paint.tenth, "tenth-lining");
    // Steel straps under two of the turns, each on a pair of cables.
    let mut hung = Sheets::new();
    for at in [40_usize, 84] {
        let f = all[at];
        let side = f.along.cross(Vec3::Y).normalize_or(Vec3::X);
        let r = OUTER + 0.012;
        let mut strap: Vec<Vec3> = (0..=14)
            .map(|k| {
                let a = k as f32 / 14.0 * std::f32::consts::PI;
                f.at + side * (a.cos() * r) - Vec3::Y * (a.sin() * r)
            })
            .collect();
        strap.insert(0, f.at + side * r + Vec3::Y * 0.1);
        strap.push(f.at - side * r + Vec3::Y * 0.1);
        bolts.strap(&strap, f.along, 0.05, 0.005);
        for s in [-1.0, 1.0] {
            let foot = f.at + side * (s * r) + Vec3::Y * 0.1;
            // Far enough into the dark that its end never shows when it swings.
            let top = Vec3::new(foot.x, height(Vec2::new(foot.x, foot.z)) + 0.42, foot.z);
            bolts.rod(foot, top, 0.005, 8);
        }
    }
    hung.mesh(&bolts.mesh(), Mat4::IDENTITY);
    add(scene, hung, paint.steel, "tenth-steel");

    // Solid as far as it can be reached: the same tube with fewer sides.
    let coarse: Vec<Frame> = all[26..].iter().step_by(6).chain([&end]).copied().collect();
    let mut solid = Sheets::new();
    solid.whole(&tube(&coarse, OUTER, 10, Vec2::ONE), true);
    for mesh in solid.finish() {
        colliders.push(Collider::Mesh {
            mesh: Arc::new(mesh),
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        });
    }

    let water = ShaderMaterial::from_fragment(DROP).transparent();
    let (from, under) = fall();
    let drops: Vec<NodeId> = (0..DROPS)
        .map(|_| {
            let mut drop = Parts::new();
            drop.egg(Vec3::new(0.0105, 0.015, 0.0105), Vec3::ZERO, Quat::IDENTITY);
            let mesh = Mesh::from_shader(Geometry::custom(drop.mesh()), water.clone())
                .with_name("tenth-drop")
                .with_position(from)
                .with_cast_shadow(false);
            let node = scene.add(mesh);
            if let Some(mesh) = scene.mesh_mut(node) {
                mesh.reflect_in_mirrors = false;
            }
            node
        })
        .collect();
    let mut flat = Sheets::new();
    flat.mesh(
        &wet::pool(under + Vec3::Y * 0.003, Vec2::new(2.4, 2.4)),
        Mat4::IDENTITY,
    );
    let pool = wet::shader(POOL).transparent().with_double_sided(true);
    let pool = wet::lay(scene, flat, pool, "tenth-pool", Vec3::ZERO);
    nodes.extend(drops.iter().copied().chain([pool]));
    (
        Tenth {
            sway,
            weight,
            swing,
            skins: [outside[0], lining[0]],
            drops,
            pool,
        },
        nodes,
    )
}

/// How the curl hangs so many seconds after somebody has climbed into its lip. It leans to where
/// they are, the further out the more: the lip dips under them, the lean goes round with them as
/// they go up, and it swings until it has come to rest.
pub(super) fn under_weight(since: f32) -> Quat {
    /// Radians for each metre their weight is out from under the pin, and those of the swing.
    const LEANS: f32 = 0.042;
    const ROCKS: f32 = 0.055;
    /// Seconds to the top, and the part of them in the straight length at the lip.
    const CLIMB: f32 = 3.4;
    const IN: f32 = 0.2;
    let up = (since / CLIMB).clamp(0.0, 1.0);
    let lip = round_at(TURNS.1) + STRAIGHT;
    let out = if up < IN {
        lip.lerp(round_at(TURNS.1), up / IN)
    } else {
        round_at(TURNS.1 + (TURNS.0 - TURNS.1) * (up - IN) / (1.0 - IN))
    };
    let taken = smoothstep(since / 0.5) * (1.0 - smoothstep((up - 0.85) / 0.15));
    let k = (since / SECONDS).clamp(0.0, 1.0);
    let rocks = (TAU * SWINGS * k).sin() * (1.0 - k).powi(2);
    let lean = out * LEANS * taken + lip.normalize_or(Vec2::X) * ROCKS * rocks;
    // What is out to one side goes down.
    Quat::from_scaled_axis(Vec3::new(lean.x, 0.0, lean.y).cross(Vec3::NEG_Y))
}

fn smoothstep(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// What a hit on the slide, mark `index`, sets going: the swing, and dust and crumbs of tile out of
/// the hole it hangs in, which fall no further than the air lets them.
pub(super) fn struck(scene: &mut Scene, tenth: &Tenth, index: usize) -> Vec<Effect> {
    let hit = Trigger::Struck(index);
    let hole = Vec3::new(HOLE.x, height(HOLE) + 0.05, HOLE.y);
    let round = Vec3::new(0.95, 0.04, 0.95);
    let swing = EffectKind::Swing {
        node: tenth.swing,
        base: Quat::IDENTITY,
        // Across the way its lip looks, and a little along it.
        axis: Vec3::new(1.0, 0.0, 0.42).normalize(),
        angle: SWING,
        swings: SWINGS,
    };
    let mut effects = vec![Effect::new(hit, SECONDS, swing)];
    let mut fall = |crowd: Crowd, name: &str, delay: f32| {
        let When::Once { seconds, .. } = crowd.when else {
            return;
        };
        let node = crowd.spawn(scene, name);
        let go = EffectKind::Move {
            node,
            from: Vec3::ZERO,
            to: Vec3::X,
        };
        effects.push(Effect::new(hit, seconds, go).after(delay));
    };
    let dust = Crowd {
        look: Look::Puff,
        when: When::Once {
            seconds: 8.0,
            over: 2.6,
        },
        count: 46,
        from: hole - Vec3::Y * 0.1,
        spread: round,
        way: Vec3::new(0.0, -0.34, 0.0),
        wild: Vec3::new(0.14, 0.16, 0.14),
        life: 4.4,
        size: [0.16, 0.62],
        light: [0.62, 0.5, 0.37],
        solid: 0.44,
        ..Crowd::EMPTY
    };
    fall(dust, "tenth-dust", 0.05);
    let crumbs = Crowd {
        look: Look::Crumb,
        when: When::Once {
            seconds: 5.0,
            over: 3.4,
        },
        count: 90,
        from: hole,
        spread: round,
        way: Vec3::new(0.0, -0.1, 0.0),
        wild: Vec3::new(0.22, 0.1, 0.22),
        pull: -9.81,
        floor: AIR,
        life: 1.4,
        size: [0.028, 0.028],
        light: [0.66, 0.6, 0.5],
        solid: 1.0,
        ..Crowd::EMPTY
    };
    fall(crumbs, "tenth-crumbs", 0.05);
    effects
}

/// The surface under the lip: from every drop that has met it a few fine ripples run out, thin as a
/// thread, and are gone within the second. They show by what they mirror, as ripples do.
///
/// `uv` is `-1..1` both ways; uniform `k` up to [`PLACES`] = (where the last drop of place `k` met
/// it along X and Z, the seconds since, 0).
const POOL: &str = r#"
const SPEED: f32 = 0.34;

// How the surface leans at `p`.
fn lean(p: vec2<f32>) -> vec2<f32> {
    var sum = vec2<f32>(0.0);
    for (var k = 0; k < 5; k++) {
        let hit = model.custom[k];
        if (hit.z > 1.6) { continue; }
        let to = p - hit.xy;
        let far = max(length(to), 1e-3);
        let front = hit.z * SPEED;
        let back = (front - far) / (0.035 + 0.05 * hit.z);
        if (back < -1.0 || back > 4.0) { continue; }
        // The finest run ahead, and each one after it is lower.
        let train = smoothstep(-1.0, 0.1, back) * exp(-max(back, 0.0) * 1.1);
        let high = 0.3 * exp(-hit.z * 2.2) / (1.0 + 7.0 * far) * smoothstep(0.0, 0.05, hit.z);
        sum += to / far * sin(back * 5.2) * train * high;
    }
    return sum;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos.xz;
    let tilt = lean(p);
    let stir = length(tilt);
    if (stir < 5e-4) { discard; }
    let ray = normalize(in.world_pos - scene.camera_pos.xyz);
    let n = normalize(vec3<f32>(-tilt.x, 1.0, -tilt.y));
    let ndv = clamp(abs(dot(n, ray)), 0.0, 1.0);
    let fresnel = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
    var r = reflect(ray, n);
    r.y = max(abs(r.y), 0.02);
    // The work lamp in its corner is the one that shows in these.
    let lamp = normalize(vec3<f32>(13.2, 1.72, 7.12) - in.world_pos);
    let glint = pow(clamp(dot(r, lamp), 0.0, 1.0), 60.0);
    let around = relic_probe_ambient(in.world_pos + vec3<f32>(0.0, 0.5, 0.0));
    let facing = dot(normalize(tilt + vec2<f32>(1e-5, 0.0)), normalize(-ray.xz));
    let some = smoothstep(5e-4, 0.02, stir) * smoothstep(1.0, 0.6, length(in.uv));
    // One side of a ripple mirrors the bright end of the room, the other the dark one.
    let lit = around * (0.35 + 0.5 * facing) + vec3<f32>(1.0, 0.72, 0.42) * glint * 1.5;
    let a = clamp((fresnel * 2.2 + 0.3 * stir / 0.06 + glint) * some, 0.0, 0.75);
    return vec4<f32>(lit, a);
}
"#;

/// A drop: clear in its middle, dark at its rim where it bends the room away, with the work lamp
/// as a point on one side and the light it gathers on the other.
const DROP: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let n = normalize(in.world_normal);
    let ndv = clamp(dot(n, view), 0.0, 1.0);
    let lamp = normalize(vec3<f32>(13.2, 1.72, 7.12) - in.world_pos);
    let glint = pow(clamp(dot(reflect(-view, n), lamp), 0.0, 1.0), 90.0);
    let gathered = pow(clamp(dot(refract(-view, n, 0.75), lamp) * 0.5 + 0.5, 0.0, 1.0), 3.0);
    let around = relic_probe_ambient(in.world_pos);
    let rim = pow(1.0 - ndv, 3.0);
    let dark = smoothstep(0.75, 0.35, ndv) * (1.0 - rim);
    let warm = vec3<f32>(1.0, 0.72, 0.42);
    let colour = around * (0.3 + 1.9 * rim) + warm * (glint * 6.0 + gathered * 0.95 * ndv) + vec3<f32>(0.05, 0.055, 0.055);
    return vec4<f32>(colour, clamp(0.24 + 0.46 * dark + 0.65 * rim + glint + gathered * 0.45, 0.0, 0.97));
}
"#;
