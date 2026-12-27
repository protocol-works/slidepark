//! The room as it is played: with the real player, the real clouds and the real weights.

mod letting_go;
mod newcomer;
mod shown;

use relic::prelude::*;

use super::plan::{self, ISLANDS, PUFFS, ROOST, SIZE};
use super::state::air::{self, Flight, Walks};
use super::state::hull::{Hull, Stroke};
use super::state::ride::Ride;
use super::state::show::{Aboard, STAYS, Show, WAKES};
use crate::app::playthrough::{Playthrough, Route};
use crate::bake::BakeQuality;
use crate::world::{LoadOptions, World};
use crate::zones::DEEP_SKY;

const TICK: f32 = 1.0 / 60.0;

fn world() -> World {
    World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(DEEP_SKY),
        ..LoadOptions::default()
    })
    .expect("the zone builds")
}

/// The whole puzzle by its script, and out through her mouth.
#[test]
fn the_deep_sky_can_be_played_through() {
    let mut run = Playthrough::new(world(), Route::Zone(DEEP_SKY)).expect("starts");
    let (mut ticks, mut last) = (0, Vec3::ZERO);
    loop {
        let tick = run.advance().expect("it does not get stuck");
        ticks += 1;
        if let Some(shot) = &tick.shot {
            println!(
                "{:7.2} s {shot}: feet {:.2}, {}",
                ticks as f32 * TICK,
                run.game.player().feet,
                run.game.hud().objective
            );
            if shot.ends_with("arrival") || shot.ends_with("the-sea") {
                weigh(&run);
            }
        }
        // Nobody is put back to where they came in: on her back one goes a long way round.
        let feet = run.game.player().feet;
        if (10_900..14_500).contains(&ticks) {
            let step = feet.distance(last);
            assert!(
                step < 1.5,
                "{step:.1} m in one step at {:.1} s, to {feet:.1}",
                ticks as f32 * TICK
            );
        }
        last = feet;
        if tick.done {
            break;
        }
    }
    println!("{:?}", run.warnings());
    assert!(run.warnings().is_empty(), "{:?}", run.warnings());
}

/// Prints what is shown now by its triangles, and checks that it stays within its budget even if all of
/// it were in view.
fn weigh(run: &Playthrough) {
    let zone = run.game.world().zone(DEEP_SKY).expect("it is loaded");
    let scene = &zone.zone.scene;
    let mut by_name = std::collections::BTreeMap::<&str, usize>::new();
    let mut add = |node, geometry: &Geometry, times: usize| {
        if let (true, Geometry::Custom(data)) = (scene.graph().world_visible(node), geometry) {
            let name = scene.graph().node(node).map_or("", |n| n.name.as_str());
            *by_name.entry(name).or_default() += data.indices.len() / 3 * times;
        }
    };
    for mesh in scene.meshes() {
        add(mesh.node, &mesh.geometry, 1);
    }
    let mut rows: Vec<_> = by_name.into_iter().collect();
    rows.sort_by_key(|(_, many)| std::cmp::Reverse(*many));
    let whole: usize = rows.iter().map(|(_, many)| many).sum();
    println!("{whole} triangles, {:?}", &rows[..rows.len().min(24)]);
    assert!(whole < 1_500_000, "{whole} triangles");
}

/// A body in the air with nobody's hands on it.
struct Faller {
    walks: Walks,
    flight: Flight,
    sag: [f32; PUFFS.len()],
    /// How often they have hit their head.
    bumps: u32,
}

/// How tall the player is, and how wide from their middle.
const TALL: f32 = 1.78;
const WIDE: f32 = 0.3;

impl Faller {
    fn at(feet: Vec3) -> Self {
        Self {
            walks: Walks {
                feet,
                velocity: Vec3::ZERO,
                look: Vec3::NEG_Z,
                wet: false,
                whale: Some(Hull::still(ROOST)),
                bounces: true,
                lift: 1.0,
                parasol: None,
                calls: None,
                borne: false,
                near: None,
            },
            flight: Flight::Own,
            sag: [0.0; PUFFS.len()],
            bumps: 0,
        }
    }

    fn tick(&mut self, dt: f32) {
        self.walks.velocity.y -= air::WEIGHT * dt;
        self.walks.feet += self.walks.velocity * dt;
        // Wood overhead stops them, as it does the player.
        for roof in plan::ROOFS {
            let at = Vec2::new(self.walks.feet.x, self.walks.feet.z);
            let head = self.walks.feet.y + TALL;
            if roof.over(at, at, WIDE)
                && (roof.under..roof.under + 0.6).contains(&head)
                && self.walks.velocity.y > 0.0
            {
                self.walks.feet.y = roof.under - TALL;
                self.walks.velocity.y = 0.0;
                self.bumps += 1;
            }
        }
        if let Some(speed) = self.flight.step(dt, &self.walks, &mut self.sag) {
            self.walks.velocity = speed;
        }
    }
}

/// Every bounce is higher than the last, up to a height, whatever the game ticks at.
#[test]
fn a_cloud_throws_one_up_higher_every_time() {
    for rate in [60.0, 72.0, 120.0] {
        let dt = 1.0 / rate;
        let mut faller = Faller::at(PUFFS[0].at + Vec3::Y * 0.4);
        let (mut tops, mut top, mut rose) = (Vec::new(), f32::MIN, false);
        for _ in 0..(rate * 40.0) as u32 {
            faller.tick(dt);
            let up = faller.walks.velocity.y;
            top = top.max(faller.walks.feet.y);
            if rose && up < 0.0 {
                tops.push(top - PUFFS[0].at.y);
                top = f32::MIN;
            }
            rose = up > 0.0;
            assert!(
                faller.walks.feet.y > PUFFS[0].at.y - 1.7,
                "through it at {rate}"
            );
        }
        println!("{rate}: {tops:.1?}");
        assert!(tops[0] > 3.0 && tops[1] > tops[0] + 0.8, "{tops:?}");
        assert!(tops.iter().all(|t| *t < 15.5), "{tops:?}");
        assert!(tops.len() > 5);
    }
}

/// The beach can be reached by night without ever touching a hoop, and by day it lies under water.
#[test]
fn the_beach_can_always_be_reached() {
    /// Metres per second, and per second squared, by which somebody gets along in the air.
    const PACE: f32 = 5.2;
    const STEERS: f32 = 7.0;
    let beach = ISLANDS[plan::BEACH];
    assert!(beach.at.y + 4.0 < plan::SURFACE);
    let mut faller = Faller::at(PUFFS[7].at + Vec3::Y * 2.0);
    // The clouds, her tail, her back, and each only once one is high enough for the next.
    let way = [
        (PUFFS[7].at, 9.5),
        (PUFFS[8].at, 18.4),
        (Vec3::new(-20.0, 0.0, -14.0), 29.5),
        (beach.at + Vec3::new(-2.6, 0.0, 1.0), 100.0),
    ];
    let mut leg = 0;
    for tick in 0..60 * 90 {
        let feet = faller.walks.feet;
        if feet.y > way[leg].1 && faller.walks.velocity.y > 0.0 {
            leg += 1;
        }
        let wish = ((way[leg].0 - feet).with_y(0.0) * 2.0).clamp_length_max(PACE);
        let flat = faller.walks.velocity.with_y(0.0);
        faller.walks.velocity += (wish - flat).clamp_length_max(STEERS * TICK);
        faller.tick(TICK);
        let off = (faller.walks.feet - beach.at).with_y(0.0).length();
        let over = faller.walks.feet.y - beach.at.y;
        assert!(
            off > beach.radius || over > -1.0 || over < -5.0,
            "into its rock"
        );
        assert!(faller.walks.feet.y > -4.0, "off it on leg {leg}");
        if off < beach.radius * 0.8 && over.abs() < 0.3 {
            println!("there after {:.1} s", tick as f32 * TICK);
            return;
        }
    }
    panic!("on leg {leg}, at {}", faller.walks.feet);
}

/// Whoever falls off anywhere is soon back on an island, and is never thrown against its rock, nor against
/// the wood of the jetty or of the diving board.
#[test]
fn whoever_falls_is_thrown_back_to_an_island() {
    let wide = (0..220).map(|k| {
        let a = k as f32 * 2.399;
        let far = 1.0 + (k as f32 * 0.137).fract() * 40.0;
        plan::MIDDLE + Vec3::new(a.cos() * far, -7.0, a.sin() * far)
    });
    // Off every side of the lawn and of the diving board, right under what is built there too.
    let round = [plan::LAWN, plan::TOWER].into_iter().flat_map(|index| {
        (0..90).flat_map(move |k| {
            let a = k as f32 / 90.0 * std::f32::consts::TAU;
            [4.0, 8.5, 12.0].map(|far| {
                ISLANDS[index].at.with_y(-7.0) + Vec3::new(a.cos() * far, 0.0, a.sin() * far)
            })
        })
    });
    for (k, from) in wide.chain(round).enumerate() {
        let mut faller = Faller::at(from);
        faller.walks.whale = None;
        let mut home = None;
        for tick in 0..60 * 14 {
            faller.tick(TICK);
            let feet = faller.walks.feet;
            for island in &ISLANDS[..plan::BEACH] {
                let off = (feet - island.at).with_y(0.0).length();
                let under = (island.at.y - 1.4..island.at.y - 0.1).contains(&feet.y);
                let up = faller.walks.velocity.y > 0.0;
                if under && up {
                    assert!(
                        off > island.radius * 1.05,
                        "{k}: against the rock at {feet}"
                    );
                }
                if off < island.radius * 0.8 && (feet.y - island.at.y).abs() < 0.3 && !up {
                    home = Some(tick);
                }
            }
            if home.is_some() {
                break;
            }
        }
        assert_eq!(faller.bumps, 0, "{k}: from {from}, against the wood");
        assert!(home.is_some(), "{k}: from {from}, at {:?}", faller.walks);
    }
}

/// While she waits, every cloud and the great one throw whoever comes down on them up onto her back, past
/// every island and not through her.
#[test]
fn while_she_waits_every_throw_leads_to_her_back() {
    use crate::zones::whale::body;
    let back = ROOST.place(body::skin(plan::CALLS_TO, 0.0));
    let hull = Hull::still(ROOST);
    let clouds = PUFFS.iter().map(|puff| puff.at + Vec3::Y * 1.5);
    let below = (0..120).map(|k| {
        let a = k as f32 * 2.399;
        let far = 1.0 + (k as f32 * 0.137).fract() * 38.0;
        plan::MIDDLE + Vec3::new(a.cos() * far, -7.0, a.sin() * far)
    });
    let mut slowest = 0;
    for from in clouds.chain(below) {
        let mut faller = Faller::at(from);
        faller.walks.whale = None;
        faller.walks.calls = Some(back);
        let mut there = None;
        for tick in 0..60 * 14 {
            faller.tick(TICK);
            let (feet, velocity) = (faller.walks.feet, faller.walks.velocity);
            assert!(velocity.length() < 30.0, "{from}: at {velocity}");
            if velocity.y < 0.0
                && let Some((high, _)) = hull.back(feet)
                && (-1.0..0.3).contains(&(feet.y - high))
            {
                there = Some(tick);
                break;
            }
            for up in [0.2, 1.6] {
                assert!(
                    hull.against(feet + Vec3::Y * up, 0.3).is_none() || feet.y > back.y - 1.0,
                    "{from}: into her at {feet}"
                );
            }
            for island in &ISLANDS {
                let off = (feet - island.at).with_y(0.0).length();
                let beside = off > island.radius + 0.4;
                let past = feet.y > island.at.y - 0.3 || feet.y + TALL < island.at.y - island.deep;
                assert!(
                    beside || past,
                    "{from}: into the rock at {} at {feet}",
                    island.at
                );
            }
        }
        assert_eq!(faller.bumps, 0, "{from}: against the wood");
        slowest = slowest.max(there.unwrap_or_else(|| panic!("{from}: at {:?}", faller.walks)));
    }
    println!("on her back after {:.1} s at most", slowest as f32 * TICK);
}

/// Once she is awake she sets out soon, for the jetty shines and they are told to go there; and goes as soon as somebody
/// stands on her; not while they are in the air on their way there.
#[test]
fn she_sets_out_soon() {
    let sets_out = |who: &dyn Fn(f32) -> Aboard| {
        let mut show = Show::Wakes(0.0);
        let mut acts = crate::interact::film::Acts::default();
        let mut time = 0.0;
        while !show.under_way() {
            show.step(TICK, true, who(time), &mut acts);
            time += TICK;
            assert!(time < 60.0, "she never goes");
        }
        time
    };
    let near = |a: f32, b: f32| assert!((a - b).abs() < 0.1, "{a} and not {b}");
    near(sets_out(&|_| Aboard::Stands), WAKES);
    near(sets_out(&|_| Aboard::No), WAKES + STAYS);
    let lands = |t| if t < 8.0 { Aboard::No } else { Aboard::Stands };
    near(sets_out(&lands), 8.0);
    let late = |t| match t {
        t if t < 9.0 => Aboard::No,
        t if t < 13.0 => Aboard::Flies,
        _ => Aboard::Stands,
    };
    near(sets_out(&late), 13.0);
}

/// What the puzzle asks for is where the hints say: the holes over their islands, and nobody can reach
/// her belly or her eye with something that falls.
#[test]
fn the_holes_are_where_the_islands_point() {
    let hole = |index| ROOST.place(plan::hole(index).0);
    let belly = hole(plan::BELLY);
    let stand = ISLANDS[plan::STAND].at;
    println!(
        "belly {belly}, back {}, eye {}",
        hole(plan::BACK),
        hole(plan::EYE)
    );
    assert!((belly - stand).with_y(0.0).length() < 0.6, "{belly}");
    assert!((7.0..10.0).contains(&belly.y));
    let back = hole(plan::BACK);
    assert!((back - plan::FUNNEL).with_y(0.0).length() < 0.6, "{back}");
    let eye = hole(plan::EYE);
    let hand = plan::BOARD + Vec3::Y * 1.3;
    assert!((eye.x - hand.x).abs() < 0.8, "{eye}");
    assert!((4.4..7.0).contains(&(eye.y - hand.y)), "{eye}");
    assert!((3.0..6.0).contains(&(hand.z - eye.z)), "{eye}");
    assert!((60.0..66.0).contains(&(16.0 * SIZE)));
}

/// Her way to the jetty has no jumps in it and goes over nobody's head too low.
#[test]
fn she_comes_round_smoothly_and_takes_the_jetty_into_her_mouth() {
    let mut show = Show::Comes(0.0);
    let mut acts = crate::interact::film::Acts::default();
    let mut was = show.berth();
    let mut ticks = 0;
    while !show.open() {
        show.step(TICK, true, Aboard::No, &mut acts);
        let now = show.berth();
        assert!(
            now.at.distance(was.at) < 0.5,
            "at {show:?}: {} to {}",
            was.at,
            now.at
        );
        assert!(now.turn.angle_between(was.turn) < 0.03, "at {show:?}");
        for island in &ISLANDS {
            let middle = island.at + Vec3::Y;
            assert!(
                Hull::still(now).against(middle, 1.0).is_none(),
                "at {show:?}: {island:?}"
            );
        }
        // From her head to her flukes she clears what hangs further out as well.
        for (at, wide) in super::looks::ground::far_shadows() {
            for k in 0..=8 {
                let on = now.place(Vec3::Z * (k as f32 * 2.0 - 8.0));
                let off = on - at;
                let beside = off.with_y(0.0).length() > wide + 6.0;
                assert!(
                    beside || off.y > 7.0 || off.y < -14.0,
                    "at {show:?}: {k} against the one at {at}"
                );
            }
        }
        (was, ticks) = (now, ticks + 1);
    }
    assert!(ticks > 60 * 20);
    // The end of the jetty is in it, between her jaws.
    let own = was.own(plan::MOUTH);
    println!("the mouth of the slide is at {own} on her");
}

/// Whoever stands on her back when she wakes is still there when she lies at the jetty, wherever on it
/// they stood, and is then set down on the lawn.
#[test]
fn her_back_carries_whoever_stands_on_it() {
    use crate::interact::film::Acts;
    for (s, x) in [
        (0.227, 0.2),
        (0.227, -0.2),
        (0.24, 0.0),
        (0.36, 0.5),
        (0.55, 0.0),
        (0.72, -0.2),
    ] {
        let (mut show, mut ride) = (Show::Wakes(0.0), Ride::default());
        let hull = |show: Show, time: f32| Hull {
            berth: show.berth(),
            stroke: Stroke {
                phase: time * 0.95,
                swing: 0.85,
            },
            bend: show.bend() * SIZE,
            from: 0.0,
        };
        let mut faller = Faller::at(ROOST.place(Vec3::new(x, 1.9, (s - 0.5) * 16.0)));
        let (mut time, mut was, mut stood, mut set_down) = (0.0, hull(show, 0.0), 0, None);
        for tick in 0..60 * 60 {
            let mut acts = Acts::default();
            let who = if ride.stands() {
                Aboard::Stands
            } else {
                Aboard::No
            };
            show.step(TICK, true, who, &mut acts);
            time += TICK;
            let now = hull(show, time);
            let before = faller.walks.feet;
            if !ride.has() || matches!(ride, Ride::Blown { .. }) {
                faller.walks.velocity.y -= air::WEIGHT * TICK;
                faller.walks.feet += faller.walks.velocity * TICK;
            }
            ride.step(
                TICK,
                Some((was, now)),
                show.open(),
                &faller.walks,
                &mut acts,
            );
            if let Some(speed) = acts.speed {
                faller.walks.velocity = speed;
            }
            faller.walks.feet += acts.carry;
            if let Some(high) = acts.stands {
                faller.walks.feet.y = high;
                faller.walks.velocity = Vec3::ZERO;
                stood += 1;
            }
            let moved = faller.walks.feet.distance(before);
            assert!(moved < 0.6, "{s} {x}: {moved} at {show:?}");
            was = now;
            if show.under_way() {
                assert!(ride.on(), "{s} {x}: off her at {show:?}");
            }
            if show.open() && faller.walks.feet.y < 0.0 {
                set_down = Some((tick, faller.walks.feet));
                break;
            }
        }
        println!("{s} {x}: stood {stood} ticks, set down {set_down:?}");
        let (_, at) = set_down.expect("she sets them down");
        assert!((at - plan::SET_DOWN).with_y(0.0).length() < 1.5, "{at}");
    }
}

/// Every shader is sound: one that is not would only be missed when its mesh is first drawn.
#[test]
fn every_shader_is_sound() {
    use relic::prelude::SHADER_PRELUDE_WGSL;
    use relic::wgpu::naga;
    /// What the engine adds for the light that was baked.
    const PROBES: &str = "
fn relic_fog_color(p: vec3<f32>) -> vec3<f32> { return scene.fog_color.rgb * p.x; }
fn relic_probe_light(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> { return p * n; }
fn relic_probe_ambient(p: vec3<f32>) -> vec3<f32> { return p; }
";
    let mut assets = crate::assets::Assets::new();
    let mut ctx = crate::zone::BuildCtx {
        assets: &mut assets,
        dir: "deep-sky",
    };
    let zone = super::build(&mut ctx).expect("the room builds");
    let mut wrong = Vec::new();
    for mesh in zone.scene.meshes() {
        let Some(shader) = &mesh.shader else { continue };
        let whole = if shader.is_fragment_only {
            format!("{SHADER_PRELUDE_WGSL}{PROBES}{}", shader.wgsl)
        } else {
            shader.wgsl.to_string()
        };
        let called = (zone.scene.graph().node(mesh.node)).map_or("", |n| n.name.as_str());
        let checked = naga::front::wgsl::parse_str(&whole)
            .map_err(|e| e.emit_to_string(&whole))
            .and_then(|module| {
                let (flags, can) = (
                    naga::valid::ValidationFlags::all(),
                    naga::valid::Capabilities::empty(),
                );
                (naga::valid::Validator::new(flags, can).validate(&module))
                    .map_err(|e| e.emit_to_string(&whole))
            });
        if let Err(e) = checked {
            wrong.push(format!("{called}: {e}"));
        }
    }
    wrong.sort();
    wrong.dedup();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
