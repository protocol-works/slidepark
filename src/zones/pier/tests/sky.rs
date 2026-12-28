//! The seam learns one the throw, and gives way to a push as well; and the first water comes in without
//! a jump.

use super::*;
use crate::zones::pier::plan::{BRIDGE, FLOOR, REST};

/// On the bridge, so far from the canvas.
fn before_the_seam(off: f32) -> Vec3 {
    Vec3::new(SEAM.x, BRIDGE.y, SEAM.z + off)
}

#[test]
fn a_moon_pushed_into_the_seam_goes_through() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    room.reach_the_bridge();
    let mut widest = 0.0_f32;
    for step in 0..60_u8 {
        // The hand is half a metre ahead of the feet.
        room.feet = before_the_seam(2.0 - 1.4 * f32::from(step) / 59.0);
        room.tick();
        room.tick();
        if !room.pier.borrow().through() {
            widest = widest.max(room.pier.borrow().gives());
        }
    }
    assert!(widest > 0.3, "it gives before it tears: {widest}");
    assert!(room.pier.borrow().through());
    assert!(room.did(state::STEP_SKY));
}

#[test]
fn a_weak_throw_makes_the_seam_gape_and_close() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    room.reach_the_bridge();
    room.feet = before_the_seam(2.6);
    room.run(0.3);
    room.let_go(PAPER_MOON, Vec3::new(0.0, 0.0, -1.2));
    let mut widest = 0.0_f32;
    for _ in 0..60 {
        room.tick();
        widest = widest.max(room.pier.borrow().gives());
    }
    assert!((0.2..0.9).contains(&widest), "{widest}");
    room.run(4.0);
    assert!(!room.pier.borrow().through());
    assert!(room.pier.borrow().gives() < 0.03);
}

#[test]
fn the_first_water_comes_in_without_a_jump() {
    let mut room = Room::new(60.0);
    room.take(LIFEBUOY);
    room.film(true);
    room.feet = Vec3::new(-0.9, 0.0, 9.0);
    room.run(0.2);
    room.let_go(LIFEBUOY, Vec3::new(4.0, 1.0, -4.0));
    let mut was = room.pier.borrow().tide.level;
    assert!(was < FLOOR + 0.05, "it is dry: {was}");
    for _ in 0..60 * 16 {
        room.tick();
        let is = room.pier.borrow().tide.level;
        assert!((is - was).abs() < 0.03, "from {was} to {is}");
        was = is;
    }
    assert!((was - REST).abs() < 0.1, "it is full: {was}");
}
