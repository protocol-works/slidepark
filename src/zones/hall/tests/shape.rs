//! The shapes the hall is built of close, and begin where the rides do.

use super::*;
use crate::zones::hall::trough::section;

#[test]
fn a_trough_can_be_walked_into_and_its_mouths_are_where_the_rides_begin() {
    assert!(section(trough::END).floor - trough::STEP_TOP <= 0.42);
    let bore = section(-8.0);
    assert!((bore.half - trough::BORE).abs() < 1e-4);
    assert!((bore.floor - (MOUTH_HEIGHT - trough::BORE)).abs() < 1e-4);
    // Every ride takes over at the same place behind its mouth.
    for index in 0..MOUTHS {
        let start = trough::chute(index)[0] - mouth(index);
        assert!(start.distance(trough::WAY * trough::OWN) < 1e-4);
    }
    // The bore begins level with its collar all the way round, and closes.
    for index in 0..MOUTHS {
        let rows = trough::throat(index);
        for row in &rows {
            assert!((row[0].0.z - mouth(index).z).abs() < 1e-4);
        }
        for (a, b) in rows[0].iter().zip(&rows[rows.len() - 1]) {
            assert!(a.0.distance(b.0) < 1e-4, "a slit at {}", a.0);
        }
    }
    for k in 0..100 {
        let s = section(-8.0 + k as f32 * 0.05);
        assert!(s.round <= s.half + 1e-4 && s.floor + s.round <= s.rim + 1e-4);
    }
}

#[test]
fn a_tube_is_smooth_where_it_closes() {
    let line = [
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(0.2, 0.0, -2.0),
    ];
    let rows = geo::tube(&geo::frames(&line, Vec3::Y), 0.5, 16, Vec2::ONE);
    let mut sheets = Sheets::new();
    sheets.whole(&rows, true);
    let mesh = sheets.finish().remove(0);
    for v in &mesh.vertices[..3] {
        let twin = mesh.vertices[3 * 16..]
            .iter()
            .find(|other| Vec3::from(other.pos).distance(Vec3::from(v.pos)) < 1e-4);
        let twin = twin.expect("the last row lies on the first");
        assert!(Vec3::from(twin.normal).dot(Vec3::from(v.normal)) > 0.9999);
        assert!(
            Vec3::from(v.normal).y > 0.9,
            "it faces outwards: {:?}",
            v.normal
        );
    }
}
