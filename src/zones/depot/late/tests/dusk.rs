//! Pictures of the evening as the car leaves, and how long a frame of it takes.

use super::*;

/// Writes pictures of the evening as the car leaves to `out/dusk`, at draft light: `SHOTS` names those that are
/// wanted, or all. `cargo test dusk -- --ignored`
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
        show("windows", Vec3::new(0.8, eye, -2.0), Vec3::new(-7.0, 3.6, -9.0)),
        show("inside", Vec3::new(3.1, eye + 0.79, -9.4), Vec3::new(1.2, 2.2, -7.6)),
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
            if shot.name == "inside" {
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
            (headless.capture_to(&view, &out.join(format!("{name}.png")))).expect("written");
            let stats = headless.stats();
            println!("{name}: {} draws, {} tris", stats.draw_calls, stats.triangles);
        }
    };
    take(&mut game, 0);
    if let Late::Tonight { night, .. } = &mut *late.borrow_mut() {
        night.go_now();
    }
    for second in 1..=35_u32 {
        for _ in 0..60 {
            game.step(1.0 / 60.0, &still);
            game.prepare_frame();
        }
        if matches!(second, 2 | 5 | 8 | 11 | 18 | 26 | 35) {
            take(&mut game, second);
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
