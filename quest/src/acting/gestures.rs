//! What the hands of [`HandPlayer`] do: taking, using, holding up, letting go, throwing, and working
//! levers and wheels.

use relic::prelude::*;
use relic_xr::XrHand;
use slidepark::app::playthrough::TICK;
use slidepark::interact::{Target, VrMechanism};
use slidepark::interact::spec::Pose3;

use super::{ARM, HandPlayer, Way};
use crate::hands::{COVERS, HandState, palm_world_pos};

impl HandPlayer<'_> {
    /// The pose of a hand's grip with its palm at `palm`.
    fn palm_at(hand: XrHand, palm: Vec3, turn: Quat) -> Vec3 {
        palm - palm_world_pos(hand, Pose3::new(Vec3::ZERO, turn))
    }

    /// Where a hand is that points along `way`: well in front of the lamp on the chest.
    fn pointing(&self, way: Vec3) -> Vec3 {
        let flat = way.with_y(0.0).normalize_or(Vec3::NEG_Z);
        let side = flat.cross(Vec3::Y) * 0.16;
        self.eye() + way * 0.3 + flat * 0.25 + side - Vec3::Y * 0.12
    }

    /// Takes hold of `item`: with the hand if it gets there, else from afar with a flick.
    pub fn take(&mut self, item: usize) {
        let hand = XrHand::Right;
        let (at, eye) = (self.item(item), self.eye());
        let near = at.distance(eye) < ARM;
        self.note(self.name_of(Target::Item(item)), at, if near { Way::Hand } else { Way::Flick });
        if near {
            self.bring(hand, 10, |player| {
                let to = player.item(item);
                let turn = looking(to - player.eye());
                (Self::palm_at(hand, to, turn), turn)
            });
            self.slot(hand).grip = 1.0;
            self.tick();
        } else {
            let aims = |player: &Self| {
                let out = (player.item(item) - player.eye()).normalize_or(Vec3::NEG_Z);
                let from = player.pointing(out);
                (from, looking(player.item(item) - from))
            };
            self.bring(hand, 10, aims);
            // Something is in the way: over it.
            if matches!(self.state(hand), HandState::Empty) {
                self.bring(hand, 10, |player| {
                    let (at, _) = aims(player);
                    let at = at + Vec3::Y * 0.3;
                    (at, looking(player.item(item) - at))
                });
            }
            let seen = self.state(hand);
            let why = (self.play_of()).vr_item_withheld(
                self.zone,
                &self.game().world,
                item,
                self.game().player().eye(),
            );
            self.slot(hand).grip = 1.0;
            for _ in 0..4 {
                self.tick();
            }
            if why.is_some() {
                // It says why not, and that is that.
                self.slot(hand).grip = 0.0;
                return self.put_back(hand);
            }
            if !matches!(
                self.state(hand),
                HandState::DistanceLock { .. } | HandState::HoldingItem { .. }
            ) {
                self.trouble(format!(
                    "{} is not to be had from afar, {seen:?} became {:?}",
                    self.name_of(Target::Item(item)),
                    self.state(hand)
                ));
            }
            // The flick: up and back.
            let back = (self.eye() - self.item(item)).normalize_or(Vec3::Z);
            for _ in 0..6 {
                self.shift(hand, back * 0.026 + Vec3::Y * 0.016);
                self.tick();
            }
            for _ in 0..90 {
                if self.held().is_some() {
                    break;
                }
                self.tick();
            }
        }
        // One of several that are the same is as good as another.
        let name = |item| self.name_of(Target::Item(item));
        if self.held().is_none_or(|(by, held)| by != hand || name(held) != name(item)) {
            let state = self.state(hand);
            self.trouble(format!("{} did not come: {state:?}", self.name_of(Target::Item(item))));
            self.slot(hand).grip = 0.0;
        }
        self.put_back(hand);
        self.wait(0.2);
    }

    /// Uses what is held on `target`: points at it, and pulls the trigger.
    pub fn use_on(&mut self, target: Target) {
        let Some((hand, _)) = self.held() else {
            return self.trouble(format!("nothing to use on {target:?}"));
        };
        let focus = |player: &Self| {
            let zone = player.zone;
            (player.play_of().vr_focus(zone, &player.game().world, target)).map(|(at, _)| at)
        };
        let Some(at) = focus(self) else {
            return self.trouble(format!("{target:?} is nowhere"));
        };
        let near = at.distance(self.eye()) < ARM;
        self.note(self.name_of(target), at, if near { Way::Hand } else { Way::Ray });
        self.bring(hand, 14, |player| {
            let to = focus(player).unwrap_or(at) - player.eye();
            let from = player.pointing(to.normalize_or(Vec3::NEG_Z));
            (from, looking(focus(player).unwrap_or(at) - from))
        });
        let seen = |player: &Self| player.player.hands().and_then(|hands| hands.uses(hand));
        if seen(self) != Some(target) {
            // Over what is in the way.
            self.bring(hand, 10, |player| {
                let to = focus(player).unwrap_or(at);
                let way = (to - player.eye()).normalize_or(Vec3::NEG_Z);
                let from = player.pointing(way) + Vec3::Y * 0.3;
                (from, looking(to - from))
            });
        }
        let seen = seen(self);
        if seen != Some(target) {
            self.trouble(format!("{} is not what {seen:?} is", self.name_of(target)));
        }
        self.press(hand);
        self.open(hand);
        self.put_back(hand);
    }

    /// Opens `hand` if there is nothing in it any more.
    fn open(&mut self, hand: XrHand) {
        if self.held().is_none() {
            self.slot(hand).grip = 0.0;
            self.tick();
        }
    }

    /// Presses the trigger of `hand` once, where it is.
    pub fn press(&mut self, hand: XrHand) {
        self.slot(hand).trigger = 1.0;
        self.tick();
        self.tick();
        self.slot(hand).trigger = 0.0;
        self.tick();
    }

    /// Holds what is held up to its double, until the two change places.
    pub fn cover(&mut self, swap: usize) {
        let target = Target::Swap(swap);
        let Some((hand, item)) = self.held() else {
            return self.trouble(format!("nothing to hold up to {}", self.name_of(target)));
        };
        let zone = self.zone;
        let Some((at, _)) = self.play_of().vr_focus(zone, &self.game().world, target) else {
            return self.trouble(format!("{target:?} is nowhere"));
        };
        self.note(self.name_of(target), at, Way::HeldUp);
        for n in 0..((COVERS + 1.2) / TICK) as usize {
            let Some((_, now)) = self.held() else { break };
            if now != item {
                break;
            }
            // By eye: the thing goes where it covers the other, and the arm is stretched, however
            // far the thing stands out from the hand.
            let eye = self.eye();
            let way = (at - eye).normalize_or(Vec3::NEG_Z);
            let out = (self.item(item) - self.hand(hand).0).dot(way).max(0.0);
            let wants = eye + way * (0.45 + out);
            let off = wants - self.item(item);
            let k = if n < 10 { 0.35 } else { 0.8 };
            self.shift(hand, off * k);
            self.tick();
        }
        if self.held().is_none_or(|(_, now)| now == item) {
            self.trouble(format!("{} does not change places", self.name_of(target)));
        }
        self.put_back(hand);
    }

    /// Lets go of what is held, without a swing.
    pub fn let_go(&mut self) {
        let Some((hand, _)) = self.held() else {
            return self.trouble("nothing to let go of".into());
        };
        // Where the player looks, as with the key.
        self.bring(hand, 12, |player| {
            let look = player.game().player().look_dir();
            (player.eye() + look * 0.55 - Vec3::Y * 0.1, looking(look))
        });
        self.bring(hand, 8, |player| {
            let look = player.game().player().look_dir();
            (player.eye() + look * 0.55 - Vec3::Y * 0.1, looking(look))
        });
        self.slot(hand).grip = 0.0;
        self.tick();
        self.put_back(hand);
    }

    /// Throws what is held where the player looks.
    pub fn throw(&mut self) {
        let Some((hand, _)) = self.held() else {
            return self.trouble("nothing to throw".into());
        };
        let look = self.game().player().look_dir();
        let from = self.eye() + look * 0.1 - Vec3::Y * 0.12;
        self.bring(hand, 10, |_| (from, looking(look)));
        let swing = (look * 5.5 + Vec3::Y * 1.3) * TICK;
        for _ in 0..6 {
            self.shift(hand, swing);
            self.tick();
        }
        self.shift(hand, swing);
        self.slot(hand).grip = 0.0;
        self.tick();
        self.put_back(hand);
    }

    /// Raises a hand to the brow and presses: the one that holds something, if there is one.
    pub fn goggles(&mut self) {
        let hand = self.held().map_or(XrHand::Right, |(hand, _)| hand);
        let before = self.game().hud().viewer;
        self.bring(hand, 10, |player| {
            let turn = Quat::from_rotation_y(player.game().player().yaw);
            let side = if hand == XrHand::Left { -0.15 } else { 0.15 };
            (player.eye() + turn * Vec3::new(side, 0.0, -0.03), turn)
        });
        self.press(hand);
        self.put_back(hand);
        self.wait(0.3);
        if self.game().hud().viewer == before {
            self.trouble(format!("the goggles do not switch from {before:?}"));
        }
    }

    /// Waits for as long as something still stands in the way of `fixture`: the hands take longer
    /// than a key, and what has its own clock has gone on meanwhile.
    fn patience(&mut self, fixture: usize) {
        for _ in 0..60 {
            let blocked = (self.game().world.zone(self.zone))
                .and_then(|loaded| loaded.zone.gameplay.fixtures.get(fixture))
                .and_then(|def| {
                    let world = &self.game().world;
                    self.play_of().vr_step_blocked(self.zone, world, def.step)
                });
            if blocked.is_none() {
                return;
            }
            self.wait(1.0);
        }
    }

    /// Works a toy or a fixture with a free hand. A wheel goes round `turns` times.
    pub fn work(&mut self, target: Target, turns: f32) {
        let hand = match self.held() {
            Some((XrHand::Right, _)) => XrHand::Left,
            _ => XrHand::Right,
        };
        if let Target::Fixture(fixture) = target {
            self.patience(fixture);
        }
        let play = self.play_of();
        let (mechanism, focus) = match target {
            Target::Toy(i) => (
                play.vr_toy_mechanism(self.zone, &self.game().world, i),
                (self.game().world.zone(self.zone))
                    .and_then(|z| z.zone.gameplay.toys.get(i))
                    .map(|toy| toy.focus),
            ),
            Target::Fixture(i) => (
                play.vr_fixture_mechanism(self.zone, &self.game().world, i),
                (self.game().world.zone(self.zone))
                    .and_then(|z| z.zone.gameplay.fixtures.get(i))
                    .map(|fixture| fixture.focus),
            ),
            _ => return self.trouble(format!("{target:?} is not to be worked")),
        };
        let Some(focus) = focus else {
            return self.trouble(format!("{target:?} is nowhere"));
        };
        let contact = |from: Vec3| mechanism.map_or(focus, |m| m.nearest_contact_point(from));
        let at = contact(self.eye());
        let near = at.distance(self.eye()) < ARM;
        self.note(self.name_of(target), at, if near { Way::Hand } else { Way::Over });
        let turn = looking(at - self.eye());
        // From the hand to where it works. The hand comes from the side of the player, so that
        // nothing is pressed before the button is.
        let mut over = Vec3::ZERO;
        if near {
            self.bring(hand, 12, |player| {
                let out = (at - player.eye()).normalize_or(Vec3::NEG_Z);
                (Self::palm_at(hand, at - out * 0.12, turn), turn)
            });
        } else {
            self.bring(hand, 12, |player| {
                let out = (focus - player.eye()).normalize_or(Vec3::NEG_Z);
                let from = player.pointing(out);
                (from, looking(focus - from))
            });
            let (from, turn) = self.hand(hand);
            let palm = palm_world_pos(hand, Pose3::new(from, turn));
            over = contact(palm) - palm;
        }
        let (_, turn) = self.hand(hand);
        self.slot(hand).grip = 1.0;
        self.tick();
        match self.state(hand) {
            HandState::AttachedWheel { hub, axis, grab_radial, .. } => {
                let ticks = (turns.abs() * 45.0).ceil().max(20.0) as usize;
                let round = turns * std::f32::consts::TAU / ticks as f32;
                for n in 1..=ticks {
                    if !matches!(self.state(hand), HandState::AttachedWheel { .. }) {
                        break;
                    }
                    let way = Quat::from_axis_angle(axis, round * n as f32) * grab_radial;
                    self.put(hand, Self::palm_at(hand, hub + way * 0.16 - over, turn), turn);
                    self.tick();
                }
            }
            HandState::AttachedLever { pivot, axis, angle, grip_offset, current_k, .. } => {
                let end = if current_k >= 0.5 { 0.0 } else { 1.0 };
                for n in 1..=24 {
                    let k = current_k + (end - current_k) * n as f32 / 24.0;
                    let way = Quat::from_axis_angle(axis, angle * k) * grip_offset;
                    self.put(hand, Self::palm_at(hand, pivot + way - over, turn), turn);
                    self.tick();
                }
            }
            // A button is pressed, and that is that.
            state => {
                if let Some(VrMechanism::Wheel { .. } | VrMechanism::Lever { .. }) = mechanism {
                    self.trouble(format!("{} is not in the hand: {state:?}", self.name_of(target)));
                }
            }
        }
        self.slot(hand).grip = 0.0;
        self.tick();
        self.put_back(hand);
    }
}

/// A turn that looks along `way`.
fn looking(way: Vec3) -> Quat {
    let way = way.normalize_or(Vec3::NEG_Z);
    let up = if way.y.abs() > 0.97 { Vec3::X } else { Vec3::Y };
    let right = way.cross(up).normalize_or(Vec3::X);
    Quat::from_mat3(&relic::glam::Mat3::from_cols(right, right.cross(way), -way)).normalize()
}
