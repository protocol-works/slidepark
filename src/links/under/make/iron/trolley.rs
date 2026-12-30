//! On the way into the Cistern: an inspection lamp on a rail under the crown. It runs ahead of the
//! rider, round the bend, waits, and runs on.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::super::style;
use super::{Laid, Lamp, Make, PLAIN_WGSL, STILL_WGSL, Standing, lay, spot};
use crate::interact::kit::Parts;
use crate::links::rail::Rail;
use crate::zone::{BuildCtx, BuildResult};

/// Metres from where the iron starts and before it ends to where the lamp waits and stays.
const WAITS: f32 = 1.6;
const STAYS: f32 = 0.8;
/// How far ahead of the rider it is, in metres, by how much that changes, and how often.
const LEAD: (f32, f32, f32) = (3.7, 1.05, 0.52);
/// How far under the middle of the crown the rail is, and the bulb.
const RAIL: f32 = 0.030;
const BULB: f32 = 0.165;
/// How bright it is.
const BRIGHT: f32 = 1.5;
/// What comes in from the culvert at the end of it: its lamps, and their light off its river.
pub(super) const CULVERT: [f32; 3] = [0.30, 0.25, 0.17];

/// The lamp on its rail.
pub(in crate::links::under) struct Trolley {
    laid: Laid,
    rail: Rail,
    /// What runs, and the glare round its bulb.
    runs: NodeId,
    /// From where to where along the ride.
    from: f32,
    to: f32,
}

/// `x` where it is well over nothing, and nothing where it is under, with a soft bend between.
fn soft(x: f32) -> f32 {
    if x > 6.0 {
        x
    } else {
        (1.0 + (x * 1.6).exp()).ln() / 1.6
    }
}

/// How far along the ride the lamp is when the rider is at `on`.
fn runs_to(on: f32, from: f32, to: f32) -> f32 {
    let lead = LEAD.0 + LEAD.1 * ((on - from) * LEAD.2).sin();
    to - soft(to - from - soft(on + lead - from))
}

impl Trolley {
    /// Runs on for a rider who is at `at`.
    pub(in crate::links::under) fn run(&self, scene: &mut Scene, at: Vec3, time: f32) {
        let on = super::whereabouts(&self.rail, at).0;
        let s = runs_to(on, self.from, self.to);
        let (along, _, up) = self.rail.frame(s);
        let wall = self.rail.position(s) + up * style().radius;
        // It hangs a little behind its wheels when it is fast, and rattles.
        let ahead = runs_to(on + 0.2, self.from, self.to) - s;
        let goes = (ahead / 0.2).clamp(0.0, 2.0);
        let swing = 0.10 * goes + 0.05 * (time * 9.0).sin() * (0.3 + goes);
        let rattle = 0.05 * (time * 13.0 + s * 3.0).sin() * goes.min(1.0);
        let bulb = wall - up * BULB - along * (swing * (BULB - RAIL));
        if let Some(t) = scene.transform_mut(self.runs) {
            t.position = wall;
            let ahead = Quat::from_rotation_arc(Vec3::NEG_Z, along);
            let upright = Quat::from_rotation_arc(ahead * Vec3::Y, up) * ahead;
            t.rotation = upright * Quat::from_rotation_x(-swing) * Quat::from_rotation_z(rattle);
        }
        // An old lamp on a sliding contact.
        let flicker = 1.0 - 0.10 * (0.5 + 0.5 * (s * 5.1).sin()) * goes.min(1.0);
        (self.laid).tell(scene, on, |_, _| (bulb, BRIGHT * flicker));
    }
}

/// The rail it runs on, held off the crown every half metre.
fn fittings(to: &mut Standing<'_>) {
    let radius = style().radius;
    let side = to.rail.frame((to.from + to.to) * 0.5).1;
    let line = |r: f32| -> Vec<Vec3> {
        (0..=8)
            .map(|k| spot(to.rail, to.from + (to.to - to.from) * k as f32 / 8.0, PI, r).0)
            .collect()
    };
    let (flat, web) = (line(radius - RAIL), line(radius - RAIL * 0.5));
    to.iron.strap(&flat, side, 0.052, 0.007);
    to.iron.strap(&web, side, 0.008, RAIL);
    let mut s = to.from + 0.25;
    while s < to.to {
        let (at, along, out) = spot(to.rail, s, PI, radius - 0.008);
        let turn = Quat::from_rotation_arc(Vec3::Y, -out);
        let turn = Quat::from_rotation_arc(turn * Vec3::X, along) * turn;
        to.iron.cuboid(Vec3::new(0.05, 0.016, 0.13), at, turn);
        for x in [-0.048_f32, 0.048] {
            let at = at + side * x - out * 0.010;
            super::head(&mut to.iron, 0.009, at, -out);
        }
        // Brass insulator collar around the hanger stem.
        to.brass.ring(at - out * 0.014, -out, 0.016, 0.005);
        s += 0.5;
    }
}

/// What it is lit by itself. `uv.x` = iron, brass, wire or glass; the model is about the wall over
/// it, `-Z` ahead.
const LAMP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    var n = normalize(in.world_normal);
    if (dot(n, v) < 0.0) { n = -n; }
    let part = i32(in.uv.x + 0.5);
    let light = model.custom[1].rgb;
    let facing = max(dot(n, v), 0.0);
    if (part == 3) { return vec4<f32>(light * (1.5 + 3.6 * facing * facing), 1.0); }
    var albedo = vec3<f32>(0.045, 0.052, 0.046);
    var metal = 0.3;
    if (part == 1) { albedo = vec3<f32>(0.36, 0.23, 0.075); metal = 0.85; }
    if (part == 2) { albedo = vec3<f32>(0.30, 0.29, 0.26); metal = 0.7; }
    let color = iron(in.world_pos, n, v, albedo, 0.32, metal, model.custom[14].x + 4.0);
    let rim = pow(1.0 - facing, 3.0);
    return vec4<f32>(color + light * 0.02 * rim, 1.0);
}
"#;

/// The glare round it. `uv` = from its middle to its edge; it is turned to the eye.
const GLARE_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let at = model.custom[8].xyz;
    let see = normalize(scene.camera_pos.xyz - at);
    let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), see));
    let y = cross(see, x);
    return shown(at + see * 0.10 + (x * v.pos.x + y * v.pos.y) * 0.75, see, v.pos.xy);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    let fall = max(1.0 - r, 0.0);
    let near = smoothstep(0.3, 1.2, distance(in.world_pos, scene.camera_pos.xyz));
    let glare = 0.13 * fall * fall * fall + 0.55 * exp(-r * r * 220.0);
    return vec4<f32>(model.custom[1].rgb * glare * near * model.custom[8].w, 1.0);
}
"#;

/// Two wheels on the rail, the hanger, and a ship's lamp with its guard.
fn trolley() -> MeshData {
    let mut all = Parts::new();
    let mut add = |number: f32, build: &dyn Fn(&mut Parts)| {
        let mut part = Parts::new();
        build(&mut part);
        let mut mesh = part.mesh();
        for v in &mut mesh.vertices {
            v.uv = [number, 0.0];
        }
        all.add(&mesh, Mat4::IDENTITY);
    };
    let down = |y: f32| Vec3::NEG_Y * y;
    add(0.0, &|p| {
        for side in [-1.0_f32, 1.0] {
            // The cheeks, with a wheel between them fore and aft.
            p.block(
                Vec3::new(0.006, 0.050, 0.170),
                0.002,
                down(0.030) + Vec3::X * (side * 0.036),
                Quat::IDENTITY,
            );
            for z in [-0.055_f32, 0.055] {
                let at = Vec3::new(side * 0.026, -0.022, z);
                let axle = Vec3::X * 0.007;
                p.rod(at - axle, at + axle, 0.016, 16);
                p.rod(at, at + axle * side * 3.0, 0.005, 8);
            }
        }
        p.block(
            Vec3::new(0.078, 0.008, 0.07),
            0.002,
            down(0.056),
            Quat::IDENTITY,
        );
        p.rod(down(0.055), down(0.085), 0.008, 10);
    });
    add(1.0, &|p| {
        p.turned(
            &[
                (0.034, -0.128),
                (0.040, -0.126),
                (0.068, -0.120),
                (0.066, -0.114),
                (0.042, -0.112),
                (0.034, -0.102),
                (0.020, -0.090),
                (0.011, -0.082),
                (0.0, -0.081),
            ],
            24,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        p.turned(
            &[
                (0.0, -0.214),
                (0.016, -0.213),
                (0.020, -0.206),
                (0.012, -0.200),
            ],
            20,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    });
    add(2.0, &|p| {
        for k in 0..4 {
            let turn = Quat::from_rotation_y((k as f32 + 0.5) * std::f32::consts::FRAC_PI_2);
            let line = [
                (0.040, 0.122),
                (0.046, 0.150),
                (0.043, 0.182),
                (0.026, 0.204),
                (0.012, 0.208),
            ]
            .map(|(r, y)| turn * Vec3::new(0.0, -y, r));
            p.bent(&line, 0.0022, 6);
        }
        p.ring(down(0.158), Vec3::Y, 0.046, 0.0022);
    });
    add(3.0, &|p| {
        p.turned(
            &[
                (0.0, -0.198),
                (0.014, -0.195),
                (0.027, -0.180),
                (0.031, -0.160),
                (0.030, -0.140),
                (0.028, -0.126),
            ],
            24,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    });
    all.mesh()
}

/// Lays it in the closed sections of `rail` within `part` of its length.
pub(in crate::links::under) fn run_ahead(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    part: (f32, f32),
) -> BuildResult<Trolley> {
    let length = super::Stretch::of(rail, part);
    let (from, to) = (length.from + WAITS, length.from + length.length - STAYS);
    let light = [1.62, 1.06, 0.56, 0.0035];
    let start = rail.position(from) + rail.frame(from).2 * (style().radius - BULB);
    let mut laid = lay(
        scene,
        ctx,
        rail,
        part,
        Make {
            paint: [0.070, 0.098, 0.084],
            rust: 0.55,
            light,
            ends: [super::YELLOW, CULVERT],
            // One that is wherever it is wanted: every piece has it.
            lamps: vec![Lamp {
                s: from,
                at: start,
                bright: BRIGHT,
            }],
            let_in: false,
            own: &format!("{STILL_WGSL}{PLAIN_WGSL}"),
            told: [0.0; 4],
            fittings: &fittings,
        },
    )?;
    for piece in &mut laid.pieces {
        (piece.lamps, piece.many) = ([0; super::LAMPS], 1);
        let mesh = scene.mesh_mut(piece.node);
        if let Some(shader) = mesh.and_then(|mesh| mesh.shader.as_mut()) {
            shader.uniforms[2][0] = 1.0;
        }
    }
    let lit = |material: ShaderMaterial| {
        material
            .with_uniform(1, light)
            .with_uniform(2, [1.0, 0.0, 0.0, 0.0])
            .with_uniform(3, [-1e3, 1e3, 0.0, 0.0])
            .with_uniform(8, [start.x, start.y, start.z, BRIGHT])
            .with_uniform(14, [0.0, -1.0, 0.0, 0.0])
            .with_double_sided(true)
    };
    let common = super::common([[0.0; 3]; 2]);
    let lamp = lit(ShaderMaterial::from_fragment(format!(
        "{common}{LAMP_WGSL}"
    )));
    let runs = super::put(scene, trolley(), lamp, "trolley-lamp");
    let mut square = Parts::new();
    square.card(
        Vec3::ZERO,
        Vec3::X * 2.0,
        Vec3::Y * 2.0,
        [0.0, 0.0, 1.0, 1.0],
    );
    let bindings = super::super::super::first::BINDINGS_WGSL;
    let glare = lit(ShaderMaterial::new(format!("{bindings}{GLARE_WGSL}")))
        .additive()
        .with_depth_write(false);
    let glare = scene.add(
        Mesh::from_shader(Geometry::custom(square.mesh()), glare)
            .with_name("trolley-glare")
            .with_pickable(false)
            .with_frustum_culled(false)
            .with_cast_shadow(false),
    );
    for node in [runs, glare] {
        laid.add(node, from);
    }
    Ok(Trolley {
        laid,
        rail: rail.clone(),
        runs,
        from,
        to,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It never runs back by more than it swings, keeps a metre ahead of the rider's face, and
    /// stays on its rail.
    #[test]
    fn the_lamp_runs_ahead_and_stops_at_the_end_of_its_rail() {
        let (from, to) = (20.6, 37.8);
        let mut last = runs_to(0.0, from, to);
        assert!((last - from).abs() < 0.1);
        for on in (0..500).map(|k| k as f32 * 0.1) {
            let s = runs_to(on, from, to);
            assert!(s >= last - 1e-4, "it runs back at {on}");
            assert!(s >= from - 0.01 && s <= to + 0.01);
            if on < to - 4.0 {
                assert!(s - on > 1.8, "{} ahead at {on}", s - on);
            }
            last = s;
        }
        assert!((last - to).abs() < 0.01);
    }
}
