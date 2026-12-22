use super::*;
use crate::input::Input;
use crate::player::{Footing, Player, collision_world, stance};
use crate::zone::{Collider, Pose};

/// A gate that opens as long as somebody stands on each plate and somebody turns the wheel: it has to
/// come up all the way, and falls when they leave. What a room makes of what everybody does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Gate {
    up: f32,
    best: f32,
    opened: Option<u32>,
}

const PLATES: [Vec3; 2] = [Vec3::new(2.0, 0.0, -2.0), Vec3::new(-4.7, 3.0, 0.0)];

impl Gate {
    fn beat<'a>(&mut self, at: u32, all: impl Iterator<Item = &'a Moment> + Clone) {
        let stood = |plate: Vec3| all.clone().any(|m| m.feet.distance(plate) < 0.7);
        let wheel = all.clone().any(|m| m.works == Some(1));
        let moving = PLATES.iter().all(|p| stood(*p)) && wheel;
        self.up = (self.up + if moving { 1.0 / 45.0 } else { -1.0 / 90.0 }).clamp(0.0, 1.0);
        self.best = self.best.max(self.up);
        if self.up >= 1.0 && self.opened.is_none() {
            self.opened = Some(at);
        }
    }
}

fn room() -> relic::physics::PhysicsWorld {
    collision_world(&[
        Collider::aabb(Vec3::new(-5.5, -0.5, -5.0), Vec3::new(5.0, 0.0, 5.0)),
        Collider::aabb(Vec3::new(-5.5, 0.0, -5.0), Vec3::new(-5.0, 8.0, 5.0)),
    ])
}

/// Plays one attempt at `hz` ticks a second beside those of `before` and writes it down.
fn attempt(
    hz: f32,
    up: Vec3,
    from: Vec3,
    wheel: std::ops::Range<f32>,
    before: &[Track],
) -> (Track, Gate) {
    let (world, dt) = (room(), 1.0 / hz);
    let mut player = Player::at(Pose::new(from, 0.0));
    player.stand(Footing::default().on(up));
    let (mut beats, mut track, mut gate) = (Beats::default(), Track::lasting(8.0), Gate::default());
    track.begin(stance(up));
    for tick in 0..(8.0 * hz) as u32 {
        let time = tick as f32 * dt;
        let input = Input {
            forward: if time < 1.2 { 1.0 } else { 0.0 },
            look_yaw: if time < 0.5 { 0.1 * dt } else { 0.0 },
            ..Input::default()
        };
        player.step(dt, &input, &world);
        for beat in beats.step(dt) {
            let moment = Moment {
                feet: player.feet,
                yaw: player.yaw,
                pitch: player.pitch,
                works: wheel.contains(&time).then_some(1),
                ..Moment::default()
            };
            track.write(beat, moment);
            let others = before.iter().filter_map(|t| t.moment(beat));
            gate.beat(beat, others.chain(track.moment(beat)));
        }
    }
    (track, gate)
}

/// Nobody plays any more: the attempts alone, at `hz` ticks a second.
fn again(hz: f32, tracks: &[Track]) -> Gate {
    let (mut beats, mut gate) = (Beats::default(), Gate::default());
    for _ in 0..(8.0 * hz) as u32 {
        for beat in beats.step(1.0 / hz) {
            gate.beat(beat, tracks.iter().filter_map(|t| t.moment(beat)));
        }
    }
    gate
}

#[test]
fn what_was_done_is_done_again_to_the_beat_at_any_rate() {
    let mut opened = Vec::new();
    for hz in [60.0, 72.0, 90.0, 120.0] {
        let mut tracks = Vec::new();
        // One on the floor, one on the wall, and the third turns the wheel.
        let (first, gate) = attempt(hz, Vec3::Y, Vec3::new(2.0, 0.0, 0.8), 9.0..9.0, &tracks);
        assert_eq!(gate.opened, None);
        tracks.push(first);
        let (second, gate) = attempt(hz, Vec3::X, Vec3::new(-5.0, 3.0, 2.9), 9.0..9.0, &tracks);
        assert_eq!(gate.opened, None);
        tracks.push(second);
        let (third, played) = attempt(hz, Vec3::Y, Vec3::new(0.0, 0.0, 3.0), 2.0..6.0, &tracks);
        assert!(played.opened.is_some(), "three can do it at {hz}");
        tracks.push(third);
        for other in [60.0, 72.0, 90.0, 120.0, 37.0] {
            assert_eq!(
                again(other, &tracks),
                played,
                "played at {hz}, again at {other}"
            );
        }
        opened.push(played.opened.unwrap_or_default());
    }
    let (first, last) = (opened.iter().min(), opened.iter().max());
    assert!(
        last.zip(first).is_some_and(|(a, b)| a - b <= 6),
        "{opened:?}"
    );
}

#[test]
fn the_last_to_take_a_thing_has_it() {
    let at = |x: f32| Pose3::new(Vec3::X * x, Quat::IDENTITY);
    let with = |from: u32, x: f32| {
        let mut track = Track::lasting(2.0);
        for beat in 0..100 {
            let thing = (beat >= from).then_some((3, at(x)));
            track.write(
                beat,
                Moment {
                    thing,
                    ..Moment::default()
                },
            );
        }
        track
    };
    let tracks = [with(10, 1.0), with(50, 2.0)];
    assert_eq!(keeper(&tracks, 3, 5), None);
    assert_eq!(keeper(&tracks, 3, 20), Some(at(1.0)));
    assert_eq!(keeper(&tracks, 3, 60), Some(at(2.0)));
    // Where it was left it stays.
    assert_eq!(keeper(&tracks, 3, 4_000), Some(at(2.0)));
    assert_eq!(keeper(&tracks, 2, 60), None);
}

#[test]
fn a_track_is_full_when_its_time_is_up_and_asks_for_no_more_memory() {
    let mut track = Track::lasting(1.0);
    let room = track.moments.capacity();
    for beat in 0..90 {
        assert_eq!(track.write(beat, Moment::default()), beat < 60);
    }
    assert_eq!((track.len(), track.moments.capacity()), (60, room));
}
