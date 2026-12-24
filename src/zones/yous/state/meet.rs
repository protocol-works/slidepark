//! What happens between the player and those they have been: a wave, and hands that clap.

use super::{Clap, RINGS, Time, Yous};
use crate::interact::film::Acts;
use crate::zones::yous::plan::Side;

/// How near somebody has to come to oneself to clap hands.
const CLAP: f32 = 1.6;
/// The same for one who stands and waits for it.
const TAKES: f32 = 1.2;

impl Yous {
    /// Two of the same person who pass each other clap hands.
    pub(super) fn meet(&mut self, dt: f32, acts: &mut Acts) {
        self.waved += dt;
        if let Some(clap) = &mut self.clap {
            clap.t += dt;
            if clap.t > RINGS {
                self.clap = None;
            }
        }
        let mut near = None;
        for side in Side::ALL {
            let Some(robe) = self.robe(side) else {
                continue;
            };
            // Each has their own way up: what counts is whether the chests come close.
            let (mine, theirs) = (
                self.feet - self.side.down() * 1.2,
                robe.feet - side.down() * 1.2,
            );
            let off = theirs - mine;
            // Whoever has just been left holds out a hand: it is for the player to take it.
            let far = match self.time {
                Time::Back { last, .. } if last == side && self.waved > 0.1 => TAKES,
                _ => CLAP,
            };
            if off.length() < far && off.normalize_or_zero().dot(self.look) > 0.2 {
                near = Some((side, (mine + theirs) * 0.5));
            }
        }
        match near {
            Some((side, at)) if self.clapped != Some(side) => {
                self.clapped = Some(side);
                self.clap = Some(Clap { at, t: 0.0 });
                acts.cue("yous-clap", self.side.own(at), 1.0);
            }
            None => self.clapped = None,
            _ => {}
        }
    }
}
