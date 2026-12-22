//! Tests of the guests of 1988.

use super::*;

const DT: f32 = 1.0 / 60.0;

fn wait(guest: &mut Casual, seconds: f32) {
    for k in 0..(seconds / DT) as u32 {
        guest.step(DT, k as f32 * DT * 2.0);
    }
}

#[test]
fn somebody_who_is_sent_gets_there_and_never_jumps() {
    let mut guest = Casual::new(Vec3::ZERO, 0.4, Bearing::Standing);
    let to = Vec3::new(3.0, 0.4, -4.0);
    guest.go(to, 1.1, 2.0);
    let mut last = guest.pose();
    for _ in 0..1_200 {
        guest.step(DT, 0.0);
        let now = guest.pose();
        for i in 0..2 {
            for (a, b) in [
                (now.feet[i].0, last.feet[i].0),
                (now.thighs[i].0, last.thighs[i].0),
                (now.shins[i].0, last.shins[i].0),
                (now.arms[i].fore.0, last.arms[i].fore.0),
            ] {
                assert!(a.distance(b) < 0.09, "{a} was {b} a frame ago");
            }
        }
        last = now;
    }
    assert!(guest.there());
    assert!(guest.manner.feet().distance(to) < 0.02);
    assert!(arc(guest.facing() - 2.0).abs() < 0.05);
}

#[test]
fn legs_are_as_long_as_their_trousers() {
    for bearing in [Bearing::Standing, Bearing::Seated] {
        let mut guest = Casual::new(Vec3::ZERO, 0.0, bearing);
        wait(&mut guest, 1.0);
        let pose = guest.pose();
        for i in 0..2 {
            let thigh = pose.thighs[i].0.distance(pose.shins[i].0);
            assert!((thigh - LEG.0).abs() < 0.01, "{bearing:?}: {thigh}");
            let shin = pose.shins[i];
            let ankle = shin.0 + shin.1 * Vec3::NEG_Y * LEG.1;
            let foot = pose.feet[i].0;
            assert!(ankle.distance(foot) < 0.12, "{bearing:?}: {ankle} {foot}");
            assert!(foot.y.abs() < 1e-3, "they stand on the floor");
        }
    }
}

#[test]
fn whoever_spins_on_their_head_has_room_for_one_and_comes_back() {
    let mut guest = Casual::new(Vec3::new(1.0, 0.0, 2.0), 0.7, Bearing::Standing);
    guest.topple(true);
    wait(&mut guest, 4.0);
    let pose = guest.pose();
    let collar = pose.body.0 + pose.body.1 * Vec3::Y * 1.478;
    assert!((0.15..0.35).contains(&collar.y), "{collar}");
    assert!(pose.feet[0].0.y > 1.2, "the feet are up");
    guest.topple(false);
    wait(&mut guest, 3.0);
    assert!(guest.toppled() == 0.0);
    assert!(guest.pose().feet[0].0.y.abs() < 1e-3);
}

fn shown(scene: &Scene, node: NodeId) -> bool {
    scene
        .graph()
        .node(node)
        .is_some_and(|node| node.transform.visible)
}

#[test]
fn a_whole_queue_is_drawn_with_one_mesh_for_each_piece_of_clothing() {
    let cast = [
        Outfit::new(
            Top::Blouson {
                cloth: 0xf2b8c4,
                trim: 0x9fd8c8,
            },
            Bottom::Trousers(0x4a6a92),
        ),
        Outfit::new(Top::Dress(0xffffff), Bottom::Nothing),
        Outfit::new(Top::Print(0xffffff), Bottom::Shorts(0xffee33)).socks(),
    ];
    let mut scene = Scene::new();
    let all = Holiday::new(&mut scene, &cast);
    let nodes: Vec<_> = all.nodes().collect();
    assert!(nodes.iter().all(|node| !shown(&scene, *node)));
    let guest = Casual::new(Vec3::ZERO, 0.0, Bearing::Standing);
    all.draw(&mut scene, |who| (who < 2).then_some(guest));
    let seen = (nodes.iter()).filter(|node| shown(&scene, **node)).count();
    assert!((10..=16).contains(&seen), "{seen} meshes for two");
    let mut triangles = 0;
    for node in &nodes {
        if let Some(mesh) = scene.instanced_mesh_mut(*node) {
            triangles += mesh.geometry().to_mesh_data().indices.len() / 3;
        }
    }
    assert!(triangles < 16_000, "{triangles} triangles of clothes");
}
