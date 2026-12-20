//! Things to throw at: the lifeguard's bell, the diving board, the row of ducks and the one on the
//! pool in the wall.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::answers::{self, Answers, Struck};
use super::kit::Frame;
use super::{HALL_X, Mats, WATER_Y, aged, loose, skin, sun_dir, wrong};
use crate::interact::kit::{find, plain};
use crate::interact::spec::{Effect, EffectKind, Gameplay, Mark, Pose3, Trigger};
use crate::interact::things::{self, Stuff};

/// The bell against the one every park has.
const BELL: f32 = 1.6;

/// Cast brass, which shines by what it mirrors: the room. Nobody has rubbed it since, but the
/// clapper has kept its lip bright. custom[10]: the pin it hangs from, and how far its lip is.
const BRASS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let today = model.custom[9].x;
    let eye = normalize(scene.camera_pos.xyz - p);
    let n = normalize(in.world_normal) * select(-1.0, 1.0, front);
    let sun = normalize(model.custom[0].xyz);
    let px = max(length(fwidth(p)), 0.0002);
    let pin = model.custom[10];
    // 0 at the crown, 1 at the lip.
    let down = distance(p, pin.xyz) / pin.w;
    let q = vec2<f32>(in.uv.x * 2.2, down * 1.7);
    // It was turned on a lathe, and has been knocked about.
    let turned = sin(down * 900.0) * smoothstep(0.0016, 0.0004, px) * 0.035;
    let uneven = vec2<f32>(noise(q * 5.0 + 3.0), noise(q * 5.0 + 41.0)) - 0.5;
    let m = normalize(n + (vec3<f32>(0.0, 1.0, 0.0) * turned + vec3<f32>(uneven.x, uneven.y, uneven.x) * 0.07) * 1.0);
    // Tarnish, brown over gold, thickest in the waist; rubbed at the lip; green where water stood.
    let old = layers(q * 2.6 + 7.0);
    let fine = layers(q * 13.0 + 2.0);
    let lip = smoothstep(0.86, 0.97, down);
    let rings = line_(down - 0.60, 0.010) + line_(down - 0.645, 0.006) + line_(down - 0.885, 0.008);
    var dull = clamp(0.30 + 1.15 * (old - 0.42) + 0.5 * (fine - 0.5) - 0.55 * lip + 0.5 * rings, 0.0, 1.0);
    dull = mix(0.05 + 0.25 * rings, dull, today);
    let gold = vec3<f32>(0.98, 0.64, 0.22);
    let brown = vec3<f32>(0.36, 0.195, 0.070);
    let tint = mix(gold, brown, dull);
    let way = reflect(-eye, m);
    // The image of the room, drawn out soft by the dullness of the metal: the dark of the floor, the
    // tiles, the ceiling along the side, the glass of the roof, and the lamps.
    let soft = 0.10 + 0.22 * dull;
    var image = mix(vec3<f32>(0.045, 0.042, 0.034), vec3<f32>(0.40, 0.39, 0.33), smoothstep(-0.12 - soft, 0.12 + soft, way.y));
    image = mix(image, vec3<f32>(0.11, 0.105, 0.085), smoothstep(0.30 - soft, 0.42 + soft, way.y));
    let up = way.y / max(-way.x, 0.05);
    let glass = smoothstep(0.34 - soft, 0.46 + soft, up) * smoothstep(2.3 + soft, 1.5 - soft, up) * step(way.x, 0.0);
    image = mix(image, mix(vec3<f32>(1.05, 1.20, 1.08), vec3<f32>(1.5, 1.7, 1.9), 1.0 - today), glass * 0.95);
    // It hangs close before the wall, which is in its shade.
    image = mix(image, vec3<f32>(0.115, 0.11, 0.09), smoothstep(0.0, 0.35 + soft, way.x));
    for (var i = 0; i < LIT_COUNT; i++) {
        let toward = max(dot(way, normalize(LIT[i].xyz - p)), 0.0);
        image += vec3<f32>(1.0, 0.62, 0.30) * pow(toward, mix(260.0, 30.0, dull)) * mix(5.0, 0.8, dull);
    }
    let facing = max(dot(m, eye), 0.0);
    let edge = pow(1.0 - facing, 5.0);
    var rgb = image * mix(tint, vec3<f32>(1.0), edge * 0.5) * mix(1.30, 0.85, dull);
    rgb += tint * relic_probe_light(p + vec3<f32>(-0.4, 0.0, 0.0), m) * mix(0.04, 0.20, dull);
    let reach = sunlit(p, sun);
    let half_ = max(dot(m, normalize(sun + eye)), 0.0);
    rgb += tint * reach * max(dot(m, sun), 0.0) * (mix(9.0, 2.0, dull) * pow(half_, mix(180.0, 24.0, dull)) + 0.5);
    // Verdigris has run down it from its crown.
    let run = smoothstep(0.58, 0.86, noise(vec2<f32>(q.x * 11.0, down * 1.3))) * smoothstep(0.95, 0.25, down) + 0.6 * rings * old;
    rgb = mix(rgb, vec3<f32>(0.13, 0.27, 0.20) * (relic_probe_light(p + vec3<f32>(-0.4, 0.0, 0.0), m) + reach * 0.8), clamp(run * today * 0.45, 0.0, 0.7));
    if (!front) { rgb *= mix(0.16, 0.55, smoothstep(0.55, 1.0, down)); }
    return vec4<f32>(rgb, 1.0);
}
fn line_(x: f32, half: f32) -> f32 { return smoothstep(half, half * 0.3, abs(x)); }
"#;

/// The lifeguard's bell on the right wall: a large one, of brass nobody has rubbed since.
fn bell(scene: &mut Scene, stuff: &Stuff, game: &mut Gameplay) {
    let wall = Frame::wall_x(HALL_X, -1.0);
    // Its bracket still starts on the wall.
    let pin = answers::bell_pin(0.2 * BELL + 0.015);
    let (mut mark, swings) = things::bell(scene, stuff, pin, wall.n, game.marks.len());
    let brass = skin::lit(
        ShaderMaterial::from_fragment(skin::source(BRASS_WGSL)),
        1.0,
        1.0,
    )
    .with_uniform(9, [1.0, 0.0, 0.0, 0.0])
    .with_uniform(10, [pin.x, pin.y, pin.z, 0.4735 * BELL / 1.6])
    .with_double_sided(true);
    let iron = plain(0x5b625e, 0.5, 0.2);
    let nodes = |scene: &Scene, name: &str| find(scene, name).last().copied();
    for name in ["bell-arm", "bell-cup", "bell-clapper"] {
        let Some(node) = nodes(scene, name) else {
            continue;
        };
        if name == "bell-arm" {
            if let Some(material) = scene.material_mut(node) {
                *material = iron;
            }
        } else if let Some(mesh) = scene.mesh_mut(node) {
            mesh.shader = Some(brass.clone());
        }
        if let Some(at) = scene.transform_mut(node) {
            at.scale = Vec3::splat(BELL);
            // The arm is modelled where it hangs: it grows about the pin.
            if name == "bell-arm" {
                at.position = pin * (1.0 - BELL);
            }
        }
    }
    mark.centre = pin - Vec3::Y * (0.1 * BELL);
    mark.radius *= 1.3;
    game.marks.push(mark);
    // The heavier bell swings slower, and along the wall, where it has room to go right up. The
    // clapper goes with it and a little further each time, as far as the rim lets it.
    for (mut swing, (wide, times)) in swings.into_iter().zip([(1.35, 4.6), (1.63, 4.6)]) {
        swing.seconds = 5.4;
        if let EffectKind::Swing {
            angle,
            swings,
            axis,
            ..
        } = &mut swing.kind
        {
            (*angle, *swings, *axis) = (wide, times, wall.n);
        }
        game.effects.push(swing);
    }
}

/// Adds what can be hit: the bell, the diving board, the row of ducks and the one on the pool in
/// the wall.
pub(super) fn targets(
    scene: &mut Scene,
    mats: &Mats,
    stuff: &Stuff,
    game: &mut Gameplay,
) -> Option<Answers> {
    let rung = game.marks.len();
    bell(scene, stuff, game);

    let parts = wrong::board(scene, stuff, mats.steel);
    let mark = game.marks.len();
    for node in &parts {
        game.effects.push(Effect::new(
            Trigger::Struck(mark),
            3.4,
            EffectKind::Swing {
                node: *node,
                base: Quat::from_rotation_x(0.018),
                axis: Vec3::X,
                angle: 0.08,
                swings: 10.0,
            },
        ));
    }
    let end = wrong::board_collider();
    game.colliders.push(end);
    game.marks.push(Mark {
        name: "diving board",
        centre: wrong::board_tip(),
        radius: 0.34,
        step: None,
        parts,
    });

    // Aiming at the row on the shelf is aiming at its middle. One after another, from one end to
    // the other, they hop and turn right round.
    let row = game.marks.len();
    for k in 0..loose::DUCKS.1 {
        let item = loose::DUCKS.0 + k;
        let late = 0.10 + 0.13 * k as f32;
        let up = Vec3::Y * (0.15 + 0.02 * (k as f32 * 2.3).sin());
        let of = |seconds, kind| Effect::new(Trigger::Struck(row), seconds, kind);
        game.effects.extend([
            of(0.16, EffectKind::ShiftItem { item, by: up }).after(late),
            of(0.20, EffectKind::ShiftItem { item, by: -up }).after(late + 0.16),
            of(
                0.36,
                EffectKind::TurnItem {
                    item,
                    axis: Vec3::Y,
                    angle: TAU,
                },
            )
            .after(late),
            // And once more, lower.
            of(
                0.07,
                EffectKind::ShiftItem {
                    item,
                    by: up * 0.22,
                },
            )
            .after(late + 0.36),
            of(
                0.09,
                EffectKind::ShiftItem {
                    item,
                    by: up * -0.22,
                },
            )
            .after(late + 0.43),
        ]);
    }
    game.marks.push(Mark {
        name: "row of ducks",
        centre: loose::middle_duck(),
        radius: 0.2,
        step: None,
        parts: Vec::new(),
    });

    // A duck on the water in the wall, at home there.
    let frame = wrong::Upright::frame();
    let sit = Quat::from_mat4(&Mat4::from_cols(
        frame.u.extend(0.0),
        frame.n.extend(0.0),
        (-frame.v).extend(0.0),
        Vec3::ZERO.extend(1.0),
    )) * Quat::from_rotation_y(0.7);
    let at = frame.at(3.15, 2.02, WATER_Y + 0.025 * 1.3);
    let mut duck = [loose::rubber_duck(
        scene,
        mats,
        (1.3, 8),
        Pose3::new(at, sit),
    )];
    game.effects.extend(aged::dress(scene, mats, &mut duck));
    let [duck] = duck;
    // An item is struck by its middle, so each mark bulges a hand's breadth out of the water. The
    // one by the duck comes first.
    for (k, u) in [3.3, 2.4, 1.5].into_iter().enumerate() {
        let centre = frame.at(u, 1.8, WATER_Y);
        let mark = game.marks.len();
        for node in duck.parts.iter().filter(|_| k == 0) {
            game.effects.push(Effect::new(
                Trigger::Struck(mark),
                3.4,
                EffectKind::Swing {
                    node: *node,
                    base: sit,
                    axis: (frame.u + frame.v * 0.4).normalize_or(Vec3::Y),
                    angle: 0.42,
                    swings: 5.0,
                },
            ));
        }
        game.effects.push(Effect::new(
            Trigger::Struck(mark),
            2.8,
            EffectKind::Scale {
                node: wall_rings(scene, mats.pool.albedo_map, &frame, centre, false),
                from: Vec3::splat(0.001),
                to: Vec3::ONE,
            },
        ));
        game.marks.push(Mark {
            name: "pool",
            centre: centre - frame.n * 0.35,
            radius: 0.62,
            step: None,
            parts: if k == 0 {
                duck.parts.clone()
            } else {
                Vec::new()
            },
        });
    }
    // The bell's strokes get there too, from the side it hangs on.
    let centre = frame.at(wrong::UPRIGHT.u.1 - 0.15, 1.9, WATER_Y);
    game.effects.push(answers::wall_answers(Effect::new(
        Trigger::Struck(rung),
        3.6,
        EffectKind::Scale {
            node: wall_rings(scene, mats.pool.albedo_map, &frame, centre, false),
            from: Vec3::splat(0.001),
            to: Vec3::ONE,
        },
    )));
    let struck = Struck {
        bell: rung,
        board: mark,
    };
    answers::build(scene, game, &struck)
}

/// Rings running outwards over the pool in the wall: the basin behind them seen through their
/// bent surface, or only light and shade on it if they are those of 1988. The quad they are on grows with them, and the shader reads their age from its
/// size.
const WALL_RINGS_WGSL: &str = r#"
// custom[0]: centre and reach; custom[1]: the basin's `u` and `v`; custom[2]: the surface, the
// back wall and the lane; custom[3]: the sun, and 1 for the rings of 1988.
fn slope_at(r: f32, age: f32, px: f32) -> f32 {
    let behind = age * model.custom[0].w - r;
    let k = 25.0;
    let seen = exp(-k * k * px * px * 0.3);
    return 0.62 * cos(behind * k) * exp(-behind * 2.1) * smoothstep(0.0, 0.07, behind)
         * smoothstep(0.02, 0.12, r) * pow(max(1.0 - age, 0.0), 1.2) / (1.0 + 1.5 * r) * seen;
}
fn behind_it(p: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let u = model.custom[1].xy;
    let v = model.custom[1].zw;
    let back = (model.custom[2].y - p.x) / min(d.x, -0.02);
    let side = (select(u.x, u.y, d.z < 0.0) + p.z) / select(-d.z, 1e-5, abs(d.z) < 1e-5);
    let end = (select(v.x, v.y, d.y > 0.0) - p.y) / select(d.y, 1e-5, abs(d.y) < 1e-5);
    let far = max(min(back, min(side, end)), 0.0);
    let q = p + d * far;
    var at = vec2<f32>(-q.z, -q.y);
    if (end < min(back, side)) { at = vec2<f32>(-q.z, q.x); } else if (side < back) { at = q.xy; }
    var tile = textureSampleLevel(tex0, tex_sampler, at / 1.2, 1.0).rgb * vec3<f32>(0.95, 1.0, 0.92);
    if (side > min(back, end)) {
        let lane = smoothstep(0.056, 0.044, abs(-q.z - model.custom[2].w));
        tile = mix(tile, tile * vec3<f32>(0.10, 0.17, 0.46), lane);
    }
    // The sun comes in past the upper and the far edge of the opening.
    let sun = model.custom[3].xyz;
    let door = q + sun * ((model.custom[2].z - q.x) / sun.x);
    let lit = smoothstep(0.03, -0.03, door.y - v.y) * smoothstep(0.03, -0.03, -door.z - u.y)
            * smoothstep(-0.03, 0.03, door.y - v.x) * select(0.0, 1.0, end > min(back, side) || d.y < 0.0);
    tile *= mix(vec3<f32>(0.95, 0.90, 0.92), vec3<f32>(2.5, 2.05, 2.0), lit);
    let through = exp(-far * vec3<f32>(0.34, 0.085, 0.10));
    return (tile * through + vec3<f32>(0.05, 0.26, 0.235) * (1.0 - through))
         * mix(vec3<f32>(0.42, 0.70, 0.58), vec3<f32>(1.0), lit);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let u = model.custom[1].xy;
    let v = model.custom[1].zw;
    let edge = min(min(-p.z - u.x, u.y + p.z), min(p.y - v.x, v.y - p.y));
    if (edge < 0.0) { discard; }
    let off = p - model.custom[0].xyz;
    let r = max(length(off), 0.001);
    let age = r / max(length(in.uv), 0.001) / model.custom[0].w;
    let px = length(fwidth(p.yz));
    let s = slope_at(r, age, px);
    let way = vec3<f32>(0.0, off.y, off.z) / r;
    if (model.custom[3].w > 0.5) {
        // Slow ones, of which only the light and the shade are seen.
        let bright = select(vec3<f32>(0.004, 0.030, 0.026), vec3<f32>(0.50, 0.74, 0.68), s > 0.0);
        return vec4<f32>(bright, min(abs(s) * select(1.5, 0.75, s > 0.0), 0.40) * smoothstep(0.0, 0.03, edge));
    }
    let n0 = vec3<f32>(1.0, 0.0, 0.0);
    let n = normalize(n0 - way * s);
    let ray = normalize(p - scene.camera_pos.xyz);
    let bent = normalize(ray + refract(ray, n, 0.752) - refract(ray, n0, 0.752));
    // The slopes gather the light behind them or spread it, and mirror the bright roof or the
    // dark side of the hall.
    let sun = model.custom[3].xyz;
    var rgb = behind_it(p, bent) * clamp(1.0 + 1.5 * dot(way, sun) * s + 0.8 * s * way.y, 0.35, 1.9);
    let back = reflect(ray, n);
    let mirror = 0.05 + 0.95 * pow(1.0 - clamp(dot(n, -ray), 0.0, 1.0), 3.7);
    let roof = smoothstep(0.25, 0.75, back.y);
    let image = mix(mix(vec3<f32>(0.10, 0.17, 0.13), vec3<f32>(0.42, 0.44, 0.38), smoothstep(-0.15, 0.05, back.y)),
                    vec3<f32>(0.35, 0.72, 0.72), roof);
    let toward = max(dot(back, sun), 0.0);
    rgb = mix(rgb, image, mirror) + vec3<f32>(1.0, 0.98, 0.88) * (pow(toward, 60.0) * 1.1 + pow(toward, 8.0) * 0.10) * min(abs(s) * 8.0, 1.0);
    return vec4<f32>(rgb, smoothstep(0.004, 0.055, abs(s)) * smoothstep(0.0, 0.02, edge));
}
"#;

pub(super) fn wall_rings(
    scene: &mut Scene,
    tiles: Option<TextureId>,
    frame: &Frame,
    centre: Vec3,
    then: bool,
) -> NodeId {
    const REACH: f32 = 2.4;
    let at = centre + frame.n * 0.005;
    let pool = wrong::UPRIGHT;
    let lane = (wrong::LANE_U.0 + wrong::LANE_U.1) * 0.5;
    let sun = sun_dir();
    let mut mesh = super::marks::card(Vec2::splat(2.0 * REACH), (-1.0, -1.0, 2.0, 2.0), 1.0);
    for vertex in &mut mesh.vertices {
        vertex.uv = [vertex.uv[0], -vertex.uv[1]];
    }
    let shader = ShaderMaterial::from_fragment(WALL_RINGS_WGSL)
        .with_uniform(0, [at.x, at.y, at.z, REACH])
        .with_uniform(1, [pool.u.0, pool.u.1, pool.v.0, pool.v.1])
        .with_uniform(
            2,
            [at.x, frame.at(0.0, 0.0, -wrong::DEEP).x, frame.o.x, lane],
        )
        .with_uniform(3, [sun.x, sun.y, sun.z, f32::from(u8::from(then))]);
    let shader = match tiles {
        Some(tiles) => shader.with_texture(0, tiles),
        None => shader,
    }
    .transparent();
    scene.add(
        Mesh::from_shader(Geometry::custom(mesh), shader)
            .with_name("wall-rings")
            .with_position(at)
            .with_rotation(frame.rotation())
            .with_scale(Vec3::splat(0.001))
            .with_cast_shadow(false),
    )
}
