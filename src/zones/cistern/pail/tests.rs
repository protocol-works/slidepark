//! The bucket on its own, without a hall.

use super::*;

/// A bucket on its own, without a hall.
fn pail() -> Pail {
    let mut scene = Scene::new();
    let mut node = || scene.add_group("part", Transform::default());
    Pail {
        shell: [node(), node()],
        inside: node(),
        stream: node(),
        slop: node(),
        spill: None,
        handle: node(),
        doing: Doing::Fills(0.82, FILL),
        was_open: 1.0,
        seed: 0.0,
        washed: (Vec2::ZERO, WASHES),
    }
}

const DT: f32 = 1.0 / 60.0;

/// The script films the spill after the water has come to rest, so it must come when expected.
#[test]
fn it_goes_over_as_long_after_the_tap_is_opened_whatever_was_in_it() {
    for before in [0.0, 1.3, 2.9, 5.1] {
        let mut pail = pail();
        pail.advance(1.0, before);
        pail.advance(0.0, 3.2);
        assert!(matches!(pail.doing, Doing::Fills(..)), "{:?}", pail.doing);
        let mut waited = 0.0;
        while matches!(pail.doing, Doing::Fills(..)) {
            pail.advance(1.0, DT);
            waited += DT;
        }
        assert!((waited - FILL).abs() < 0.1, "{waited} s after {before} s");
    }
}

#[test]
fn it_never_jumps() {
    let mut pail = pail();
    let (mut was, _) = pail.stands();
    for _ in 0..1200 {
        pail.advance(1.0, DT);
        let (turn, full) = pail.stands();
        assert!((turn - was).abs() < 0.28, "from {was} to {turn}");
        assert!((0.0..=1.0).contains(&full));
        was = turn;
    }
}
