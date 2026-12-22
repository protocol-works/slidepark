//! The switch, both ways, and what is in the glass.

use super::*;

#[test]
fn nothing_happens_before_they_are_found() {
    let mut goggles = Goggles::default();
    assert!(!goggles.toggle(&[View::Then]) && !goggles.found() && !goggles.on());
    let post = crate::look::base();
    assert_eq!(goggles.picture(post, 1.0, 1.0), post);
}

#[test]
fn they_toggle_and_settle_both_ways() {
    let mut goggles = Goggles::worn();
    let post = crate::look::base();
    assert_eq!(
        goggles.picture(post, 1.0, 1.0),
        post,
        "off, nothing is changed"
    );
    assert!(goggles.toggle(&[View::Then]) && goggles.on());
    let struck = goggles.picture(post, 1.0, 1.0);
    for _ in 0..120 {
        goggles.step(1.0 / 60.0);
    }
    let settled = goggles.picture(post, 1.0, 1.0);
    assert!(settled.cinematic.scanline_intensity > 0.3);
    assert!(settled.cinematic.crt_curvature < struck.cinematic.crt_curvature);
    assert!((settled.exposure / post.exposure - 1.14).abs() < 0.06);
    assert!(goggles.toggle(&[View::Then]) && !goggles.on());
    for _ in 0..60 {
        goggles.step(1.0 / 60.0);
    }
    assert_eq!(goggles.picture(post, 1.0, 1.0), post);
}

#[test]
fn a_ride_loses_the_picture_but_not_the_goggles() {
    let mut goggles = Goggles::settled(View::Then);
    goggles.lose_picture();
    assert!(!goggles.on() && goggles.found());
}

/// The switch is over in well under a second, begins and ends in nothing, and the world is
/// back before the dot has gone out.
#[test]
fn the_switch_is_a_line_a_burst_and_a_dot() {
    let on = |since: f32| {
        let shows = View::Then;
        Goggles::On { shows, since }.sweep()
    };
    let off = |since: f32| {
        let was = View::Then;
        Goggles::Off { was, since }.sweep()
    };
    let first = on(0.0).expect("struck");
    assert!(first.high < 0.01 && first.wide < 0.05 && first.black == 1.0);
    let line = on(LINE).expect("a line");
    assert!(line.high < 0.01 && line.wide > 1.0);
    assert!(on(OPEN).expect("open").high > 1.0);
    assert!(on(0.69).is_none() && Goggles::settled(View::Then).sweep().is_none());
    let fallen = off(FALLEN).expect("a line");
    assert!(fallen.high < 0.01 && fallen.wide > 0.5);
    let dot = off(PAST).expect("the dot lingers");
    assert!(dot.black < 1e-3 && dot.wide < 0.01 && dot.glow > 0.2);
    assert!(off(0.69).is_none() && Goggles::worn().sweep().is_none());
    assert!(Goggles::Lost.sweep().is_none());
    for goggles in [Goggles::settled(View::Then), Goggles::worn(), Goggles::Lost] {
        assert_eq!(goggles.jump(), 0.0);
    }
}

/// Through the depot on the last lap: 1936, then 1988, then today, and each of them is a picture
/// of its own.
#[test]
fn they_go_round_what_there_is_to_be_seen() {
    let mut goggles = Goggles::worn();
    let cycle = [View::Film, View::Then];
    let mut seen = Vec::new();
    for _ in 0..4 {
        assert_eq!(goggles.next(&cycle), {
            let mut then = goggles;
            then.toggle(&cycle);
            then.on().then(|| then.shows()).flatten()
        });
        assert!(goggles.toggle(&cycle) && !goggles.rested());
        seen.push(goggles.viewer());
        for _ in 0..90 {
            goggles.step(1.0 / 60.0);
        }
        assert!(goggles.rested());
        assert_eq!(
            goggles.greyness(),
            f32::from(u8::from(goggles.viewer() == Viewer::Film))
        );
    }
    assert_eq!(
        seen,
        [Viewer::Film, Viewer::Then, Viewer::Now, Viewer::Film]
    );
    // Where there is nothing else to be seen they stay off, and a picture from elsewhere goes.
    assert!(goggles.toggle(&[]) && !goggles.on() && !goggles.toggle(&[]));
}

/// Next door is in full colour, with nothing of a tube; the picture is shut while it changes.
#[test]
fn the_diamond_only_blinks() {
    let post = crate::look::base();
    let settled = Goggles::settled(View::Beside);
    for room in [true, false] {
        assert_eq!(settled.look(post, room, 3.0, 2.0), post);
    }
    assert_eq!((settled.greyness(), settled.jump()), (0.0, 0.0));
    let sweep = |goggles: Goggles| goggles.sweep().expect("something is drawn");
    let open = sweep(settled);
    assert!(open.high > 1.0 && open.black == 0.0 && open.facets == 1.0);
    for i in 0..60 {
        let since = i as f32 / 60.0;
        for goggles in [
            Goggles::On {
                shows: View::Beside,
                since,
            },
            Goggles::Off {
                was: View::Beside,
                since,
            },
        ] {
            let Some(sweep) = goggles.sweep() else {
                continue;
            };
            assert_eq!((sweep.glow, sweep.flash, sweep.pale), (0.0, 0.0, 0.0));
        }
    }
    // Shut when it changes, both ways.
    let shut = |s: Sweep| s.high < 0.01 && s.black == 1.0 && s.facets < 0.01;
    assert!(shut(sweep(Goggles::put_on(View::Beside))));
    let was = View::Beside;
    assert!(shut(sweep(Goggles::Off { was, since: FALLEN })));
    assert!(Goggles::Off { was, since: 0.6 }.sweep().is_none());
}

/// The shader is sound: one that is not would only be missed when the goggles are first switched.
#[test]
fn what_covers_the_picture_can_be_drawn() {
    use relic::wgpu::naga;
    let whole = format!("{MODULE_WGSL}{SCREEN_WGSL}");
    let module = naga::front::wgsl::parse_str(&whole)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&whole)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&whole)));
}
