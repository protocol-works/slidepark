//! The parasol of the Deep Sky in a tracked hand.

use slidepark::zones::DEEP_SKY;

use super::*;

/// In the flat game it leans back over one's shoulder, out of the picture. A hand of one's own has it
/// where the hand is, also when one looks down.
#[test]
fn the_parasol_stays_in_a_tracked_hand() {
    let mut game = load_zone_game(DEEP_SKY);
    let item = (game.world.zone(DEEP_SKY).expect("deep sky").zone.gameplay.items)
        .iter()
        .position(|item| item.name == "parasol")
        .expect("it is there");
    game.play_mut().vr_pick_up(DEEP_SKY, item).expect("it is taken");
    for tick in 0..144 {
        let at = game.player().eye() + Vec3::new(0.2, -0.3, -0.4);
        let hand = Pose3::new(at, Quat::from_rotation_y(0.3));
        game.play_mut().vr_set_held_pose(DEEP_SKY, item, hand);
        game.step(1.0 / 72.0, &Input::default());
        game.prepare_frame();
        let scene = &game.world.zone(DEEP_SKY).expect("deep sky").zone.scene;
        let graph = scene.graph();
        let nearest = (scene.meshes().iter())
            .filter(|mesh| graph.node(mesh.node).is_some_and(|node| node.name == "parasol-frame"))
            .map(|mesh| graph.world_matrix(mesh.node).w_axis.truncate().distance(at))
            .fold(f32::INFINITY, f32::min);
        assert!(nearest < 0.02, "its pole is {nearest:.2} m from the hand at tick {tick}");
    }
}
