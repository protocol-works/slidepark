//! The slings and the bolts keep to the length on its way in.

use super::*;

/// A fitting from the moment the slings have the length until it is home, in small steps.
fn all_the_way() -> impl Iterator<Item = Way> {
    let flies = (23..=170).map(|step| Way::new(1, step as f32 * 0.01, 0.0));
    flies.chain((0..=200).map(|step| Way::new(1, 1.7, step as f32 / 200.0)))
}

/// The slings are round the length from when it is laid in them until the bolts have it, and
/// the last of those is in by the time its click is heard.
#[test]
fn it_is_held_all_the_way() {
    let mut scene = Scene::new();
    let mut effects = Vec::new();
    let rig = build(
        &mut scene,
        &mut effects,
        StandardMaterial::default(),
        [3, 4, 5],
    );
    let x = GAPS[1];
    for way in all_the_way().take_while(|way| way.t < SLACK.0) {
        let t = way.t;
        hang(&mut scene, &rig.hung[HUNG..2 * HUNG], x, way, Vec3::ZERO);
        let place = |b: usize| scene.world_position(rig.hung[HUNG + b]);
        let (load, turned) = lies(x, way);
        let along = turned * Vec3::X;
        for b in [1, 4] {
            let out = place(b) - load;
            let aside = out.reject_from(along).length();
            assert!(aside < 0.005, "{t}: {aside}");
            assert!((out.dot(along).abs() - APART).abs() < 0.001, "{t}: slips");
            let way = scene.world_matrix(rig.hung[HUNG + b]).x_axis.truncate();
            assert!(way.dot(along) > 0.9999, "{t}: {way} across {along}");
        }
        let long = (place(0) - load).with_x(0.0).length();
        assert!((long - SLING).abs() < 0.005, "{t}: {long}");
        assert!(place(0).y < eye(x).y - 0.15, "{t}: in the hoist");
    }
    for b in 0..16 {
        let (_, _, from) = bolt(b);
        assert!(from + TUG.1 < 2.81 && driven(2.81, from).0 < 1e-5, "{b}");
    }
    assert!(squeezed(3.0, 1.0) > 0.999 && squeezed(BOLTS, 1.0) < 1e-6);
}

/// A bolt is whole from when the length lies in the slings, its shank in the hole it came in
/// and short of the fixed flange, until it runs in; and it ends in its place.
#[test]
fn the_bolts_come_with_the_length() {
    let mut scene = Scene::new();
    let rig = build(
        &mut scene,
        &mut Vec::new(),
        StandardMaterial::default(),
        [3, 4, 5],
    );
    let x = GAPS[1];
    for way in all_the_way() {
        let t = way.t;
        let (load, turned) = lies(x, way);
        hold(&mut scene, &rig.holds[HOLDS..2 * HOLDS], x, way);
        for b in 0..16 {
            let (side, a, from) = bolt(b);
            let world = scene.world_matrix(rig.holds[HOLDS + b]);
            let (scale, _, at) = world.to_scale_rotation_translation();
            assert!((scale - Vec3::ONE).length() < 1e-4, "{t}: {b} grows");
            // Where it is in the length.
            let own = turned.inverse() * (at - load);
            let hole = Vec2::new(a.cos(), a.sin()) * CIRCLE;
            assert!((Vec2::new(own.y, own.z) - hole).length() < 1e-4, "{t}: {b}");
            let tip = own.x * side + 0.098;
            assert!(tip > HALF - 0.036, "{t}: {b} is out of its hole");
            assert!(t > from || tip < HALF - 0.010, "{t}: {b} sticks out");
        }
    }
    let at = scene.world_position(rig.holds[HOLDS]);
    assert!((at - seat(x, 0)).length() < 1e-4);
}
