//! Pictures of the evening as the car leaves, and how long a frame of it takes.

use super::*;
use super::super::super::TRAM_Z;

/// What there is to draw in `scene`: how many triangles each name has, how often it is drawn, and in which passes.
/// One line a name, the dearest first.
fn listing(scene: &Scene) -> String {
    let named = |node: NodeId| scene.graph().node(node).map_or("?", |node| node.name.as_str());
    let seen = |node: NodeId| {
        let mut at = Some(node);
        while let Some(node) = at.and_then(|id| scene.graph().node(id)) {
            if !node.transform.visible {
                return false;
            }
            at = node.parent;
        }
        true
    };
    let mut all: std::collections::BTreeMap<String, [usize; 5]> = std::collections::BTreeMap::new();
    let mut count = |name: String, tris: usize, [shade, mirror, culled]: [bool; 3]| {
        let sum = all.entry(name).or_default();
        let flags = [shade, mirror, culled].map(|on| if on { tris } else { 0 });
        for (sum, more) in sum.iter_mut().zip([1, tris, flags[0], flags[1], flags[2]]) {
            *sum += more;
        }
    };
    for mesh in scene.meshes().iter().filter(|mesh| seen(mesh.node)) {
        let tris = mesh.geometry.to_mesh_data().triangle_count();
        count(named(mesh.node).into(), tris, [mesh.cast_shadow, mesh.reflect_in_mirrors, mesh.frustum_culled]);
    }
    for entry in scene.instanced_meshes().iter().filter(|entry| seen(entry.node)) {
        let mesh = &entry.mesh;
        let each = mesh.geometry().to_mesh_data().triangle_count();
        let name = format!("{} x{} of {each}", mesh.name, mesh.instance_count());
        count(name, each * mesh.instance_count(), [mesh.cast_shadow, mesh.reflect_in_mirrors, mesh.frustum_culled]);
    }
    let mut all: Vec<_> = all.into_iter().collect();
    all.sort_by_key(|(_, [_, tris, shade, ..])| std::cmp::Reverse(tris + shade * 2));
    let sum = all.iter().fold([0; 3], |s, (_, n)| [s[0] + n[0], s[1] + n[1], s[2] + n[2]]);
    let mut text = format!("{} draws, {} tris, {} of them cast\n", sum[0], sum[1], sum[2]);
    for (name, [draws, tris, shade, mirror, culled]) in all.into_iter().take(45) {
        text += &format!("{draws:4} {tris:8} cast {shade:8} mirror {mirror:8} culled {culled:8}  {name}\n");
    }
    text
}

/// Writes pictures of the evening as the car leaves to `out/dusk`, at draft light: `SHOTS` names those that are
/// wanted, or all; `FINAL` bakes the light for good, and `DRY` leaves out what surfaces mirror. `cargo test dusk -- --ignored`
#[test]
#[ignore = "writes pictures"]
fn dusk() {
    use crate::game::{Game, shot_camera};
    use crate::input::Input;
    use crate::quality::{QualityPreset, Rendering, TemporalAa};
    use crate::render::Headless;
    use crate::route::Later;
    use crate::world::{LoadOptions, World};
    use crate::zone::Shot;
    let options = LoadOptions {
        only_zone: crate::world::zone_index("depot"),
        quality: if std::env::var_os("FINAL").is_some() {
            crate::bake::BakeQuality::Final
        } else {
            crate::bake::BakeQuality::Draft
        },
        ..LoadOptions::default()
    };
    let world = World::load(&options).expect("the depot loads");
    let depot = options.only_zone.expect("there is a depot");
    let mut game = Game::start_in_zone(world, depot)
        .expect("it starts there")
        .at_later(Later::Late(0));
    let still = Input::default();
    for tick in 0..260 {
        let put_on = Input {
            goggles: tick == 60 || tick == 140,
            ..Input::default()
        };
        game.step(1.0 / 60.0, &put_on);
        game.prepare_frame();
    }
    let late = LATEST.with(|latest| latest.borrow().clone()).expect("joined");
    let show = Shot::new;
    let eye = 1.62;
    let shots = [
        show("aisle", path::FROM, Vec3::new(-0.4, 2.9, -20.0)),
        show("nose", Vec3::new(0.4, eye, -2.6), Vec3::new(2.6, 2.3, -12.0)),
        show("empty-track", Vec3::new(-1.2, eye, -8.0), Vec3::new(-3.4, 2.6, -20.0)),
        show("side", Vec3::new(-1.0, eye, -10.4), Vec3::new(3.2, 1.5, -9.0)),
        show("back", Vec3::new(-1.0, eye, -15.5), Vec3::new(2.4, 3.0, 4.0)),
        show("long", Vec3::new(-0.2, eye, 5.5), Vec3::new(0.0, 3.4, -20.0)),
        show("hall", Vec3::new(-0.4, eye, -6.0), Vec3::new(0.6, 3.2, 20.0)),
        show("up", Vec3::new(-0.6, eye, 1.5), Vec3::new(-0.2, 9.0, -9.0)),
        show("windows", Vec3::new(0.8, eye, -2.0), Vec3::new(-7.0, 3.6, -9.0)),
        show("inside", Vec3::new(3.1, eye + 0.79, -9.4), Vec3::new(1.2, 2.2, -7.6)),
        // Aboard, and forward: out of the front windows, where the ride goes.
        show("inside-fore", Vec3::new(3.0, eye + 0.79, -8.5), Vec3::new(1.0, 3.3, -20.0)),
        show("inside-seat", Vec3::new(3.25, eye + 0.79, TRAM_Z + 1.1), Vec3::new(2.3, 3.4, -21.0)),
        show("inside-up", Vec3::new(3.25, eye + 0.79, TRAM_Z + 0.6), Vec3::new(3.0, 9.5, TRAM_Z - 1.2)),
        show("inside-back", Vec3::new(3.25, eye + 0.79, TRAM_Z - 1.0), Vec3::new(0.6, 4.6, 10.0)),
    ];
    let wanted = std::env::var("SHOTS").unwrap_or_default();
    let rendering = Rendering::of(QualityPreset::High, TemporalAa::Native);
    let mut headless = Headless::new(1600, 900, rendering).expect("a GPU");
    let out = std::path::Path::new("out/dusk");
    let mut take = |game: &mut Game, second: u32| {
        for shot in &shots {
            let name = format!("{}-{second:02}", shot.name);
            let any = wanted.split(',').any(|part| name.starts_with(part));
            if !wanted.is_empty() && !any {
                continue;
            }
            let mut shot = *shot;
            if shot.name.starts_with("inside") {
                // Whoever is in there goes up with it, and sees it as one does in there.
                if let Late::Tonight { night, .. } = &mut *late.borrow_mut() {
                    let up = night.lift();
                    shot.eye.y += up;
                    shot.target.y += up * 0.7;
                    night.eye = shot.eye;
                }
                game.prepare_frame();
            }
            let mut view = game.view(headless.aspect()).expect("a view");
            view.camera = shot_camera(&shot, headless.aspect());
            let dry = std::env::var_os("DRY").is_some();
            if dry {
                view.post.ssr.enabled = false;
            }
            let file = out.join(format!("{name}{}.png", if dry { "-dry" } else { "" }));
            headless.capture_to(&view, &file).expect("written");
            let stats = headless.stats();
            println!("{name}: {} draws, {} tris", stats.draw_calls, stats.triangles);
        }
    };
    let list = |game: &Game, name: &str| {
        let view = game.view(16.0 / 9.0).expect("a view");
        std::fs::write(format!("out/dusk/list-{name}.txt"), listing(view.scene)).expect("written");
    };
    list(&game, "0");
    take(&mut game, 0);
    if let Late::Tonight { night, .. } = &mut *late.borrow_mut() {
        night.go_now();
    }
    for second in 1..=35_u32 {
        for _ in 0..60 {
            game.step(1.0 / 60.0, &still);
            game.prepare_frame();
        }
        if matches!(second, 2 | 5 | 8 | 11 | 14 | 17 | 20 | 24 | 35) {
            take(&mut game, second);
        }
        if matches!(second, 2 | 20) {
            list(&game, &format!("{second}"));
        }
    }
    // How long a frame takes back down the shed with everything open, drawn as a window draws it.
    if std::env::var_os("PACE").is_none() {
        return;
    }
    for (name, shot) in shots.iter().map(|shot| (shot.name, shot)) {
        let mut millis = Vec::new();
        for batch in 0..70 {
            let watch = crate::clock::Stopwatch::start();
            for _ in 0..4 {
                game.step(1.0 / 60.0, &still);
                game.prepare_frame();
                let mut view = game.view(headless.aspect()).expect("a view");
                view.camera = shot_camera(shot, headless.aspect());
                headless.draw_live(&view);
            }
            headless.finish();
            if batch >= 10 {
                millis.push(watch.seconds() * 1000.0 / 4.0);
            }
        }
        millis.sort_by(f64::total_cmp);
        let [quick, half, slow] = [millis[6], millis[30], millis[57]];
        println!("{name}: {half:.1} ms a frame, one in ten under {quick:.1}, one in 20 over {slow:.1}");
    }
}
