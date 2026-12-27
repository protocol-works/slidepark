//! Openings that show the ride behind them ([`crate::portal::hole`]): which ride that is, how it is now, and
//! lending its scene to the picture in the opening.
//!
//! A ride's scene is lent from the end of [`Game::prepare_frame`] to the next [`Game::step`], and nobody finds
//! it in [`crate::world::World::links`] meanwhile: [`Game::scene`] knows where it is.

use relic::prelude::*;

use super::{Game, Mode, Stage};
use crate::links::LINKS;
use crate::links::join::Placement;
use crate::links::seam::Change;
use crate::portal::hole::{Looker, Shows};

/// For how much of the ride after the scenes were exchanged the room still shows it, in metres. Nobody sees that
/// in the game: it is what the two are measured against each other by.
const STILL: f32 = 0.24;

/// Frames from one picture to the next of a ride that is not to be seen yet: enough that the renderer lets go of
/// nothing it has fetched for it.
const KEPT: u32 = 60;

/// A room whose openings may be in the picture.
struct Before {
    zone: usize,
    looker: Looker,
    /// The way out and the ride whoever looks is taking, if they are on their way through an opening.
    taken: Option<(usize, usize)>,
}

/// A ride's scene that is behind an opening of a room now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lent {
    link: usize,
    zone: usize,
    /// Which of [`crate::zone::Zone::holes`].
    hole: usize,
}

impl Game {
    /// Where on its rail `link` leaves its first zone's scene, if it is joined to it that way.
    pub(super) fn change_out(&self, link: usize) -> Option<Change> {
        self.world.link(link)?.ends.out.change()
    }

    /// Where on its rail `link` comes into its second zone's scene.
    pub(super) fn change_in(&self, link: usize) -> Option<Change> {
        self.world.link(link)?.ends.into.change()
    }

    /// Whether `link` leaves its first zone through an opening, and whether it comes into its second so.
    pub(super) fn in_the_open(&self, link: usize) -> (bool, bool) {
        (self.world.link(link)).map_or((false, false), |link| {
            (link.ends.out.is_gap(), link.ends.into.is_gap())
        })
    }

    /// Link space into the first zone of `link`, at its way out `exit`.
    pub(super) fn place_out(&self, link: usize, exit: usize) -> Option<Placement> {
        self.world.link(link)?.ends.out.place(exit)
    }

    /// Link space into the second zone of `link`.
    pub(super) fn place_in(&self, link: usize) -> Option<Placement> {
        self.world.link(link)?.ends.into.place(0)
    }

    /// The scene of `link`, if it is lent to an opening.
    pub(super) fn lent_scene(&self, link: usize) -> Option<&Scene> {
        let lent = self.lent.filter(|lent| lent.link == link)?;
        let zone = &self.world.zone(lent.zone)?.zone;
        zone.holes.get(lent.hole)?.behind(&zone.scene)
    }

    /// Puts the scene that is behind an opening back where it belongs, or one that belongs there behind it.
    fn trade(&mut self, lent: Lent) -> bool {
        let zone = self.world.zones.get_mut(lent.zone).and_then(Option::as_mut);
        let link = self.world.links.get_mut(lent.link).and_then(Option::as_mut);
        let (Some(zone), Some(link)) = (zone, link) else {
            return false;
        };
        let zone = &mut zone.zone;
        (zone.holes.get(lent.hole)).is_some_and(|hole| hole.trade(&mut zone.scene, &mut link.link.scene))
    }

    /// Takes the scene back that was lent for the last picture. Whoever changes [`Self::world`] between a
    /// picture and the next step calls this first.
    pub fn recall(&mut self) {
        if let Some(lent) = self.lent
            && self.trade(lent)
        {
            self.lent = None;
        }
    }

    /// See [`Before`].
    fn before_openings(&self) -> Option<Before> {
        let (stage, mut eye) = (self.stage(), self.eye()?);
        let (zone, taken) = match self.mode {
            Mode::Enter { zone, exit, link, .. } => (zone, Some((exit, link))),
            Mode::Ride { link, exit, rider } if self.in_the_open(link).0 => {
                let swap = self.change_out(link)?.swap;
                if rider.s < swap + STILL {
                    if stage == Stage::Link(link) {
                        eye = eye.placed(&self.place_out(link, exit)?);
                    }
                    (LINKS[link].from, Some((exit, link)))
                } else if let Stage::Zone(zone) = stage {
                    (zone, None)
                } else {
                    return None;
                }
            }
            _ => match stage {
                Stage::Zone(zone) => (zone, None),
                Stage::Link(_) => return None,
            },
        };
        let looker = Looker {
            at: eye.at,
            turn: eye.turn,
            fov: eye.fov,
        };
        Some(Before {
            zone,
            looker,
            taken,
        })
    }

    /// Shows in every opening of the room on screen what is to be seen there. At most one ride is filmed.
    pub(super) fn lend(&mut self) {
        let Some(Before {
            zone,
            looker,
            taken,
        }) = self.before_openings() else {
            return;
        };
        let count = self.world.zone(zone).map_or(0, |loaded| loaded.zone.holes.len());
        for index in 0..count {
            let Some(hole) = (self.world.zone(zone)).and_then(|loaded| loaded.zone.holes.get(index)) else {
                continue;
            };
            let exit = hole.exit;
            let through = taken.filter(|(way, _)| *way == exit).map(|(_, link)| link);
            // Whoever is on their way through finds it open, whatever the room says.
            let shows = match (through, hole.shows()) {
                (Some(_), _) => Shows::Ride(1.0),
                (None, shows) => shows,
            };
            let due = match shows {
                Shows::Nothing => false,
                Shows::Soon => self.frame.is_multiple_of(KEPT),
                Shows::Ride(_) => hole.in_view(&looker),
            };
            let film = (due && self.lent.is_none())
                .then(|| through.or_else(|| self.route.leads(zone, exit)))
                .flatten()
                .and_then(|link| Some((link, self.place_out(link, exit).filter(|_| self.in_the_open(link).0)?)));
            if let Some((link, _)) = film {
                let ready = [Some(self.stage()), self.other_side()].contains(&Some(Stage::Link(link)));
                if !ready {
                    self.roll_film(Stage::Link(link));
                    self.move_on(link);
                }
                let lent = Lent { link, zone, hole: index };
                if self.trade(lent) {
                    self.lent = Some(lent);
                }
            }
            let film = film.filter(|_| self.lent.is_some_and(|lent| lent.hole == index));
            if let Some(loaded) = self.world.zones.get_mut(zone).and_then(Option::as_mut)
                && let Some(hole) = loaded.zone.holes.get(index)
            {
                hole.draw(&mut loaded.zone.scene, shows, film.map(|(_, place)| (looker, place)));
            }
        }
    }
}
