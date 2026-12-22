use super::*;

#[test]
fn the_sign_calls_the_third_time_and_not_before() {
    let mut says = Says::Wait;
    let mut x = -6.0;
    let mut seen = Vec::new();
    for tick in 0..240 {
        let time = tick as f32 / 60.0;
        says = says.step(time, x);
        let glow = says.glow(time);
        if seen.last() != Some(&glow) {
            seen.push(glow);
        }
        x += 4.0 / 60.0;
    }
    assert_eq!(seen.first(), Some(&(1.0, 0.0)));
    assert_eq!(seen.last(), Some(&(0.0, 1.0)));
    assert!(matches!(says, Says::Next { .. }));
    assert_eq!(
        says.step(9.0, -7.0),
        Says::Wait,
        "it is ready for the next ride"
    );
    assert!(ROUNDS.iter().map(|r| r.called).eq([false, false, true]));
}

/// No stuff has more corners than a mesh can have, and none was left out for that.
#[test]
fn every_stuff_fits_its_mesh() {
    for round in &ROUNDS {
        for (stuff, mesh) in everything(round).finish() {
            let corners = mesh.vertices.len();
            assert!(
                (4..60_000).contains(&corners),
                "{stuff:?} has {corners} corners"
            );
        }
    }
}

/// The room was built for the slide that goes past it, and nothing in it is in the way.
#[test]
fn the_slide_is_clear_of_the_office() {
    let mut assets = crate::assets::Assets::new();
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "links",
    };
    let link = super::super::hall_to_hall(&mut ctx).expect("a ride");
    for (s, round) in super::super::DOORS.into_iter().zip(&ROUNDS) {
        let side = if link.rail.turn(s) > 0.0 { -1.0 } else { 1.0 };
        let into = stands(&link.rail, s, side).inverse();
        let axis: Vec<Vec3> = (0..=44)
            .map(|k| middle(s) - 5.5 + 0.25 * k as f32)
            .map(|s| into.transform_point3(link.rail.position(s)))
            .collect();
        for p in axis.iter().filter(|p| p.x.abs() < 4.0) {
            let (over, back) = shell::slide(p.x);
            assert!(
                (p.y - over).abs() < 0.05 && (p.z + back).abs() < 0.03,
                "{p}"
            );
        }
        let mut set = everything(round);
        if round.called {
            let up = into.inverse().y_axis.truncate();
            for leaf in door::ajar(&link.rail, s, side, up) {
                set.of(Stuff::Wood).add(&leaf, into);
            }
            for (stuff, mesh) in shell::soffit().finish() {
                set.of(stuff).add(&mesh, Mat4::IDENTITY);
            }
        }
        for (stuff, mesh) in set.finish() {
            for v in &mesh.vertices {
                let v = Vec3::from(v.pos);
                let near = (axis.windows(2))
                    .map(|w| {
                        let way = w[1] - w[0];
                        let t = (v - w[0]).dot(way) / way.length_squared();
                        v.distance(w[0] + way * t.clamp(0.0, 1.0))
                    })
                    .fold(f32::MAX, f32::min);
                assert!(
                    near > BORE + 0.04,
                    "{stuff:?} at {v:.2} is in the slide: {near:.2}"
                );
            }
        }
    }
}

/// The steel rings outside the tube get no light: none may stand at the edge of the open door. A
/// ride without windows has none at all, while one with windows shows them outside.
#[test]
fn no_steel_shows_past_the_open_door() {
    let mut assets = crate::assets::Assets::new();
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "links",
    };
    let rings = |scene: &Scene| crate::interact::kit::find(scene, "tube-flanges").len();
    let closed = super::super::hall_to_hall(&mut ctx).expect("a ride");
    assert_eq!(
        rings(&closed.scene),
        0,
        "steel outside a tube with a door in it"
    );
    let glazed = super::super::super::home::hall_to_greenhouse(&mut ctx).expect("a ride");
    assert!(rings(&glazed.scene) > 0, "the rings have another name now");
}
