//! That whoever has got into the pool gets out of it again, wherever they walk at its edge, and past the wheel that
//! stands before its steps.

use super::super::plan::HUBS;
use super::super::play::wind;
use super::*;

/// Somebody in the water before the steps, with the goggles off again. While time runs back it bears nobody who comes
/// over the edge.
fn in_the_water(game: &mut Game) {
    let mut steps = vec![
        Step::WalkTo(Vec3::new(-1.9, 0.0, 14.5)),
        Step::WalkTo(super::super::plan::stand(Bay::Pool)),
        Step::LookAt(HUBS[0] + Vec3::Y * 0.75),
    ];
    steps.extend(wind(Bay::Pool, MOMENTS[0], CROWN));
    steps.extend([
        Step::WalkTo(Vec3::new(-3.6, 0.0, 1.6)),
        Step::WalkTo(Vec3::new(-3.6, 0.0, 0.0)),
        Step::Goggles,
        Step::LookAt(Vec3::new(-3.0, 0.5, -3.0)),
        Step::Stride(1.3),
    ]);
    play(game, steps);
    assert!(game.player().feet.y < -1.0, "{}", game.player().feet);
    play(game, vec![Step::Goggles, Step::Wait(3.0)]);
}

#[test]
fn whoever_walks_at_the_edge_of_the_pool_from_the_water_comes_out() {
    for (index, x) in [-0.8, -1.1, -1.4, -1.7, -1.9, -2.3, -3.4, -4.8]
        .into_iter()
        .enumerate()
    {
        let mut game = game();
        in_the_water(&mut game);
        let before = Vec3::new(x, 0.3, -2.2);
        play(
            &mut game,
            vec![
                Step::LookAt(before),
                Step::Stride(0.9),
                Step::LookAt(Vec3::new(x, 0.3, 4.0)),
                Step::Stride(1.0),
                Step::Stride(1.0),
                Step::Stride(1.0),
            ],
        );
        let feet = game.player().feet;
        assert!(
            feet.y.abs() < 0.03 && feet.z > 0.8,
            "{index}, at {x}: {feet}"
        );
    }
}

#[test]
fn whoever_walks_at_the_edge_of_its_arm_behind_the_board_comes_out_there_too() {
    // From the middle of it to the left and to the right, up to the hedge, and past the corner next to the splash.
    let (left, right) = (Vec3::NEG_X, Vec3::X);
    let ways = [
        (Vec3::new(-4.1, 0.0, -5.9), left),
        (Vec3::new(-4.1, 0.0, -6.8), left),
        (Vec3::new(-4.1, 0.0, -7.7), left),
        (Vec3::new(-4.1, 0.0, -7.7), right),
        (Vec3::new(-4.1, 0.0, -6.8), right),
        (Vec3::new(-4.1, 0.0, -5.9), right),
        (Vec3::new(-4.1, 0.0, -5.2), Vec3::new(1.0, 0.0, -0.45)),
    ];
    for (from, way) in ways {
        let mut game = game();
        in_the_water(&mut game);
        play(
            &mut game,
            vec![Step::WalkTo(Vec3::new(-4.1, 0.0, -4.2)), Step::WalkTo(from)],
        );
        assert!(game.player().feet.y < -1.0, "{}", game.player().feet);
        play(
            &mut game,
            vec![
                Step::LookAt(from + Vec3::Y * 1.0 + way * 20.0),
                Step::Stride(1.0),
                Step::Stride(1.0),
            ],
        );
        let feet = game.player().feet;
        assert!(feet.y.abs() < 0.03, "{from} {way}: {feet}");
    }
}
