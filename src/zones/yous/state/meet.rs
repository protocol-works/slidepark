//! What happens between the player and those they have been: a wave, and hands that clap.

use super::{Clap, RINGS, Yous};
use crate::interact::film::Acts;
use crate::zones::yous::plan::Side;

/// How near somebody has to come to oneself to clap hands.
const CLAP: f32 = 1.15;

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
            if off.length() < CLAP && off.normalize_or_zero().dot(self.look) > 0.2 {
                near = Some((side, (mine + theirs) * 0.5));
            }
        }
        match near {
            Some((side, at)) if self.clapped != Some(side) => {
                self.clapped = Some(side);
                self.clap = Some(Clap { at, t: 0.0 });
                acts.cue("terminus-clap", self.side.own(at), 1.0);
            }
            None => self.clapped = None,
            _ => {}
        }
    }
}
