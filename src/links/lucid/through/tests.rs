//! What nobody may notice on the way through her: that they go through something, or that there is nothing under them.

use super::*;
use crate::zones::deep_sky::looks::whale::{gullet, stream};
use crate::zones::deep_sky::plan;

/// How far the rider's eye is over the middle of the ride.
const EYE: f32 = 0.27;

fn rail() -> Rail {
    let start = Course::start(Vec3::ZERO, 0.0).straight(16.0, 1.6);
    let points = course(start).straight(10.0, 1.0).finish();
    Rail::from_curve(&CatmullRomCurve::new(points), 0.3).banked(5.0, 0.45)
}

#[test]
fn there_is_water_under_the_rider_all_the_way_and_never_in_their_way() {
    let rail = rail();
    let her = Her::round(&rail, heart_of(&rail));
    assert!(her.out > 0.0);
    let last = CLOSES * rail.length();
    let beds: Vec<(f32, stream::Bed)> = (0..=(last * 2.0) as u32)
        .map(|k| k as f32 * 0.5)
        .map(|s| (s, flow::bed(&rail, her.out, s)))
        .collect();
    for &(s, bed) in &beds {
        let up = rail.frame(s).2;
        let seat = rail.position(s) - bed.middle;
        assert!((0.75..0.95).contains(&seat.dot(up)), "{s}: {seat}");
        // What frays at its edges is a third of it at the most, and however narrow it gets that is beside the rider.
        assert!(bed.half.iter().all(|far| far * 0.6 > 0.5), "{s}: {bed:?}");
        assert!(bed.thick > 0.05, "{s}");
        let eye = rail.position(s) + up * EYE;
        for (other, bed) in beds.iter().filter(|(other, _)| (other - s).abs() > 4.0) {
            let off = eye - bed.middle;
            let aside = off.dot(bed.right);
            let aside = (aside.abs() - bed.half[usize::from(aside > 0.0)]).max(0.0);
            let on = off - bed.right * off.dot(bed.right) - bed.up * off.dot(bed.up);
            let over = off.dot(bed.up);
            let high = if over > 0.0 {
                over
            } else {
                (-over - bed.thick).max(0.0)
            };
            let far = Vec3::new(aside, high, on.length()).length();
            assert!(
                far > 0.6,
                "the water at {other} is {far} m from the eye at {s}"
            );
        }
    }
}

#[test]
fn her_throat_lets_the_rider_through() {
    for k in 0..180 {
        let x = -6.0 + k as f32 * 0.1;
        for j in 0..72 {
            let a = j as f32 / 72.0 * TAU;
            let wall = gullet::ring(x, a);
            let eye = Vec2::new(EYE, 0.0);
            assert!(wall.distance(eye) > 0.8, "{x} {a}: {wall}");
        }
    }
}

/// The ride's throat begins in the plane of the opening where the room's mouth ends, and the water in the one is as high
/// as in the other.
#[test]
fn the_ride_takes_up_where_the_room_leaves_off() {
    let rail = rail();
    let her = Her::round(&rail, heart_of(&rail));
    let first = &her.sides(&rail)[0];
    let gap = plan::gullet();
    let turns = 64;
    for vertex in first.vertices.iter().filter(|v| v.pos[0].abs() < 1e-3) {
        let ring = gullet::ring(0.0, vertex.uv[1] * TAU);
        let there = Vec2::new(vertex.pos[1], vertex.pos[2]);
        assert!(there.distance(ring) < 0.02, "{there} {ring}");
    }
    for k in 0..turns {
        // And the rim of the opening is behind her walls.
        let ring = gullet::ring(0.0, k as f32 / turns as f32 * TAU);
        assert!(ring.length() < gap.radius - 0.05, "{ring}");
    }
    let (room, ride) = (gullet::wells(0.0), flow::bed(&rail, her.out, 0.0));
    assert!(room.middle.distance(ride.middle) < 0.01);
    for (room, ride) in room.half.iter().zip(ride.half) {
        assert!((room - ride).abs() < 0.01, "{room} {ride}");
    }
    assert!((room.thick - ride.thick).abs() < 0.01);
}

/// It is not a ribbon: it is never as wide for long, and seldom reaches as far to the left as to the right.
#[test]
fn the_water_finds_its_own_way() {
    let rail = rail();
    let her = Her::round(&rail, heart_of(&rail));
    let last = (CLOSES * rail.length()) as u32;
    let halves: Vec<[f32; 2]> = (0..=last)
        .map(|s| flow::bed(&rail, her.out, s as f32).half)
        .collect();
    for part in halves.windows(16) {
        let wide = part.iter().map(|half| half[0] + half[1]);
        let (least, most) = wide.fold((9.0_f32, 0.0_f32), |(a, b), w| (a.min(w), b.max(w)));
        assert!(most > 1.12 * least, "{least} {most}");
    }
    let uneven = halves
        .iter()
        .filter(|half| (half[0] - half[1]).abs() > 0.15);
    assert!(uneven.count() * 2 > halves.len());
}

/// Nobody sees where the tube begins: there is none of it before the cloud is as thick as it gets, and that thins once one is
/// within.
#[test]
fn the_tube_begins_where_nothing_is_to_be_seen() {
    let air = Fog::new(0x263150, 30.0, 420.0);
    let sees = |off: f32| whitens(&air, thick(off)).far;
    for k in 0..=400 {
        let off = -39.0 + k as f32 * 0.12;
        // Nothing comes or goes at once: at six metres a second it takes a second or two to thicken, one to thin.
        assert!((thick(off + 0.1) - thick(off)).abs() < 0.04, "{off}");
    }
    // At its mouth one sees less than a metre, and further off never half of the way to it, from where there is any of it.
    assert!((-2..=1).all(|off| sees(off as f32) < 1.0));
    assert!((1..=THERE as i32).all(|before| sees(-before as f32) <= 0.5 * before as f32));
    assert!(thick(-31.5) == 0.0);
    // Nor does the tube that comes after this one, which has no air of its own.
    let left = (1.0 - CLOSES) * rail().length() - AHEAD.0;
    assert!(thick(left) == 0.0, "it has cleared before the end: {left}");
}
