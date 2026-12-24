//! The one thing to use on a ride, by the key that uses things in a room: the bell cord of a tram.
//!
//! A ride that has one puts a [`Cord`] into [`super::Link::cord`] and keeps a clone of its
//! [`Cord::aboard`], which its `animate` reads: how far the ride is, how often the cord was pulled and
//! where the last time was. The game keeps that up to date and shows the prompt.

use crate::shared::Shared;

/// How a ride is going.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aboard {
    /// How far it has come, `0.0..=1.0`.
    pub progress: f32,
    /// Times the cord was pulled on this ride.
    pub pulls: u32,
    /// How far the ride had come the last time.
    pub pulled_at: Option<f32>,
    /// Said by the ride itself: what there is to be used is out of reach just now, and there is no prompt.
    pub away: bool,
    /// Said by the ride itself: what the prompt says instead, where there is something else to be done.
    pub says: Option<(&'static str, &'static str)>,
}

/// Something to be used on the way.
#[derive(Clone, Debug)]
pub struct Cord {
    /// What the prompt says: "Pull", "bell cord".
    pub verb: &'static str,
    /// See [`Self::verb`].
    pub object: &'static str,
    /// From where to where it can be used, as fractions of the ride.
    pub within: (f32, f32),
    /// Where the scripted player uses it, in order, as fractions of the ride.
    pub scripted: Vec<f32>,
    /// How the ride is going.
    pub aboard: Shared<Aboard>,
}

impl Cord {
    /// The same on a rail on which what was at `at` is now at `to(at)`.
    pub(super) fn moved(&mut self, to: impl Fn(f32) -> f32) {
        self.within = (to(self.within.0), to(self.within.1));
        for at in &mut self.scripted {
            *at = to(*at);
        }
    }

    /// The ride has come as far as `progress`, and the player has pressed the key or not. Returns
    /// whether the cord is in reach there.
    pub fn ride(&self, progress: f32, used: bool) -> bool {
        let mut aboard = self.aboard.borrow_mut();
        if progress < aboard.progress {
            // Another ride.
            *aboard = Aboard::default();
        }
        aboard.progress = progress;
        let (from, to) = self.within;
        let near = (from..=to).contains(&progress) && !aboard.away;
        if near && used {
            aboard.pulls = aboard.pulls.saturating_add(1);
            aboard.pulled_at = Some(progress);
        }
        near
    }

    /// What the prompt says just now: what to do, and with what.
    pub fn prompt(&self) -> (&'static str, &'static str) {
        (self.aboard.borrow().says).unwrap_or((self.verb, self.object))
    }

    /// Whether the scripted player pulls it now.
    pub fn is_due(&self) -> bool {
        let aboard = self.aboard.borrow();
        (self.scripted.get(aboard.pulls as usize)).is_some_and(|at| aboard.progress >= *at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_pulled_where_it_is_in_reach_and_every_ride_starts_anew() {
        let cord = Cord {
            verb: "Pull",
            object: "bell cord",
            within: (0.2, 0.8),
            scripted: vec![0.5],
            aboard: Shared::default(),
        };
        assert!(!cord.ride(0.1, true), "out of reach");
        assert_eq!(cord.aboard.borrow().pulls, 0);
        assert!(cord.ride(0.4, false) && !cord.is_due());
        assert!(cord.ride(0.5, false) && cord.is_due());
        assert!(cord.ride(0.51, true) && !cord.is_due());
        let aboard = *cord.aboard.borrow();
        assert_eq!((aboard.pulls, aboard.pulled_at), (1, Some(0.51)));
        cord.aboard.borrow_mut().away = true;
        assert!(!cord.ride(0.6, true), "somewhere else");
        assert_eq!(cord.aboard.borrow().pulls, 1);
        cord.ride(0.0, false);
        assert_eq!(*cord.aboard.borrow(), Aboard::default());
    }
}
