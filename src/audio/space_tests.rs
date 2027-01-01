//! What [`Space`] makes of a sound, sample by sample: no device is opened.

use kira::Frame;
use relic::audio::AudioClip;
use relic::physics::PhysicsWorld;
use relic::prelude::*;

use super::cue::{Listener, LoopLevel, Mix};
use super::space::{Mixer, Space};
use super::zones::{Room, room};
use crate::player::collision_world;
use crate::zone::Collider;

const RATE: u32 = 48_000;
/// Samples of a frame of the game.
const FRAME: usize = 800;

fn hiss(seconds: f32) -> AudioClip {
    AudioClip::white_noise(7, seconds, RATE)
}

fn shot(at: Option<Vec3>) -> LoopLevel {
    LoopLevel {
        gain: 0.5,
        rate: 1.0,
        at,
        size: 1.0,
    }
}

/// `frames` frames of the game, with `clip` played at `at` in the first of them.
fn heard(
    mix: &Mix,
    walls: Option<&PhysicsWorld>,
    clip: &AudioClip,
    at: Option<Vec3>,
    frames: usize,
) -> Vec<Frame> {
    let (mut space, mut mixer) = Space::new(&[]);
    let mut out = Vec::new();
    for frame in 0..frames {
        space.follow(mix, walls, 1.0 / 60.0);
        if frame == 0 {
            space.play(mix, walls, clip, shot(at));
        }
        out.extend(step(&mut mixer));
    }
    out
}

fn step(mixer: &mut Mixer) -> [Frame; FRAME] {
    let mut out = [Frame::ZERO; FRAME];
    mixer.listen();
    mixer.mix(&mut out);
    out
}

/// Loudness of the left and of the right.
fn loud(frames: &[Frame]) -> (f32, f32) {
    let n = frames.len().max(1) as f32;
    let sum = |ear: fn(&Frame) -> f32| frames.iter().map(|f| ear(f).powi(2)).sum::<f32>();
    ((sum(|f| f.left) / n).sqrt(), (sum(|f| f.right) / n).sqrt())
}

fn open() -> Mix {
    Mix::default()
}

#[test]
fn the_players_own_sounds_are_as_loud_as_they_were_recorded_and_in_the_middle() {
    for pitch in [220.0, 1_000.0, 5_000.0] {
        let clip = AudioClip::sine_tone(pitch, 0.4, RATE);
        let samples = clip.samples();
        let was = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt() * 0.5;
        let (left, right) = loud(&heard(&open(), None, &clip, None, 24));
        assert!(
            (left - right).abs() < 0.02 * left,
            "{pitch}: {left} {right}"
        );
        assert!((left / was - 1.0).abs() < 0.1, "{pitch}: {left} for {was}");
    }
}

#[test]
fn what_is_on_the_right_is_louder_there_and_heard_there_first() {
    let out = heard(
        &open(),
        None,
        &hiss(0.2),
        Some(Vec3::new(4.0, 0.0, 0.0)),
        12,
    );
    let (left, right) = loud(&out);
    assert!(right > 1.8 * left, "{left} {right}");
    let first = |ear: fn(&Frame) -> f32| out.iter().position(|f| ear(f).abs() > 0.01);
    let (l, r) = (first(|f| f.left), first(|f| f.right));
    assert!(l > r, "{l:?} {r:?}");
    // With the head turned over to its side, up is on the left.
    let mut mix = open();
    mix.listener.up = Vec3::X;
    let (left, right) = loud(&heard(&mix, None, &hiss(0.2), Some(Vec3::Y * 4.0), 12));
    assert!(left > 1.8 * right, "{left} {right}");
}

#[test]
fn a_vault_goes_on_sounding_and_the_open_air_does_not() {
    let tail = |zone: &str| {
        let mut mix = open();
        mix.room = room(zone);
        let out = heard(&mix, None, &hiss(0.1), None, 90);
        (loud(&out[..12 * FRAME]).0, loud(&out[60 * FRAME..]).0)
    };
    let (_, sky) = tail("terminus");
    let (step, vault) = tail("cistern");
    let (_, plush) = tail("cinema");
    assert!(sky < 1e-6, "{sky}");
    assert!(vault > 3.0 * plush && plush > 0.0, "{vault} {plush}");
    assert!(
        vault < 0.5 * step,
        "a second later it is quieter: {vault} {step}"
    );
}

#[test]
fn a_wall_in_between_takes_the_edge_off() {
    let walls = collision_world(&[Collider::cuboid(Vec3::Z * -3.0, Vec3::new(8.0, 8.0, 0.2))]);
    let at = Some(Vec3::new(0.0, 0.0, -6.0));
    let (clear, _) = loud(&heard(&open(), None, &hiss(0.3), at, 18));
    let (behind, _) = loud(&heard(&open(), Some(&walls), &hiss(0.3), at, 18));
    assert!(
        behind < 0.7 * clear && behind > 0.05 * clear,
        "{behind} {clear}"
    );
    // What stands in the way within reach of the sound is the thing that makes it.
    let near = Some(Vec3::new(0.0, 0.0, -3.4));
    let (a, _) = loud(&heard(&open(), None, &hiss(0.3), near, 18));
    let (b, _) = loud(&heard(&open(), Some(&walls), &hiss(0.3), near, 18));
    assert_eq!(a, b);
}

#[test]
fn the_same_orders_give_the_same_samples_and_too_many_do_no_harm() {
    let run = || {
        let (mut space, mut mixer) = Space::new(&[Some(hiss(0.5))]);
        let mut mix = open();
        mix.room = Room::TUBE;
        let clip = hiss(0.3);
        let mut out = Vec::new();
        for frame in 0..30 {
            mix.listener = Listener {
                eye: Vec3::X * frame as f32 * 0.1,
                ..Listener::default()
            };
            space.follow(&mix, None, 1.0 / 60.0);
            space.set(&mix, 0, &shot(Some(Vec3::NEG_Z)), &clip, false);
            for i in 0..16 {
                space.play(&mix, None, &clip, shot(Some(Vec3::Z * i as f32)));
            }
            out.extend(step(&mut mixer).map(|f| (f.left, f.right)));
        }
        out
    };
    let first = run();
    assert!(first.iter().all(|(l, r)| l.is_finite() && r.is_finite()));
    assert_eq!(first, run());
    // Nobody takes the orders: the game goes on.
    let (mut space, _mixer) = Space::new(&[]);
    for _ in 0..2_000 {
        space.follow(&open(), None, 1.0 / 60.0);
    }
}

#[test]
fn a_loop_that_is_turned_down_falls_silent() {
    let clip = hiss(0.5);
    let (mut space, mut mixer) = Space::new(&[Some(clip.clone())]);
    let mix = open();
    let quiet = LoopLevel {
        gain: 0.0,
        ..shot(None)
    };
    let mut last = [Frame::ZERO; FRAME];
    let mut most = 0.0_f32;
    for frame in 0..60 {
        let level = if frame < 20 { shot(None) } else { quiet };
        space.follow(&mix, None, 1.0 / 60.0);
        space.set(&mix, 0, &level, &clip, false);
        last = step(&mut mixer);
        most = most.max(loud(&last).0);
    }
    assert!(most > 0.05, "{most}");
    assert!(last.iter().all(|f| *f == Frame::ZERO));
}
