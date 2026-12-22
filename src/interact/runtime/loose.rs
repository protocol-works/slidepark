//! The loose things of a room from one tick to the next: what pulls and pushes them, and where they end
//! up.

use relic::prelude::*;

use super::{Happened, ItemState, Place, SEAT_SECONDS, Walker, ZoneRuntime, within};
use crate::interact::bodies::struck;
use crate::interact::effects::ease;
use crate::interact::fall;
use crate::interact::float;
use crate::interact::spec::{Gameplay, Pose3};

/// How far outside the room a thing that does not fall to the floor may get before it is lost.
const LOST: f32 = 3.0;

impl ZoneRuntime {
    /// Lets the player, the water and whatever pulls on them have the loose things of the room. `were`
    /// is where the waters stood a tick ago.
    pub(super) fn let_fall(
        &mut self,
        dt: f32,
        gameplay: &Gameplay,
        walker: Option<Walker>,
        were: &[f32; float::MOST_WATERS],
        happened: &mut Happened,
    ) {
        let tides = self.tides;
        let up = (self.film.as_ref()).map_or(Vec3::Y, |film| -film.acts.footing.down());
        for (index, item) in gameplay.items.iter().enumerate() {
            let Some(ItemState {
                place: Place::Loose(id),
                water,
                fall: said,
                ..
            }) = self.items.get(index).copied()
            else {
                continue;
            };
            let set = gameplay.film.as_ref();
            let real = self.is_real(index);
            let floor = if real {
                None
            } else {
                self.floor_under(index, id)
            };
            let Some(body) = self.props.body_mut(id) else {
                continue;
            };
            if water.is_some_and(|w| tides.get(w) != were.get(w)) {
                // What floats goes up and down with the water, asleep or not.
                body.wake_up();
            }
            // What has no weight makes way as well.
            if (item.nature.light || !real)
                && let Some(walker) = walker
            {
                float::push(body, item, &walker, up);
            }
            let (waters, currents) = (&gameplay.waters, &gameplay.currents);
            let mut wading = tides;
            if let (Some(film), Some(set)) = (&self.film, set) {
                film.dry(set, real, &mut wading);
            }
            let wet = float::water(body, item, said, waters, &wading, currents, dt);
            match (said, &self.film) {
                (Some(fall), _) => fall.draw(body),
                (None, Some(film)) => film.weigh(item, body, real, floor),
                (None, None) => {}
            }
            if let (Some(now), None) = (wet, water)
                && body.linear_velocity.y.abs() > 0.8
            {
                happened.splash = Some(now);
                self.heard.splash(body.position);
            }
            self.items[index].water = wet;
        }
    }

    /// Moves them, and slides what was fitted somewhere into its place.
    pub(super) fn come_to_rest(&mut self, dt: f32, gameplay: &Gameplay, happened: &mut Happened) {
        let awake = self.items.iter().any(|s| match s.place {
            Place::Loose(id) => self.props.body(id).is_some_and(|b| !b.sleeping),
            _ => false,
        });
        if awake {
            self.props.step(dt);
        }
        for (index, (state, item)) in self.items.iter_mut().zip(&gameplay.items).enumerate() {
            match &mut state.place {
                Place::Loose(id) => {
                    let Some(body) = self.props.body(*id) else {
                        continue;
                    };
                    let inside = self.floor..self.roof;
                    let lost = body.sleeping
                        && (gameplay.pits.iter())
                            .any(|&(a, b)| within(body.position, a.min(b), a.max(b)));
                    // What is pulled to a wall, or nowhere, may leave by any of them.
                    let (low, high) = self.walls;
                    let far = Vec3::splat(LOST);
                    let inside = inside.contains(&body.position.y)
                        && (state.fall.is_none() || within(body.position, low - far, high + far));
                    if body.position.is_finite() && inside && !lost {
                        state.still += dt;
                        let pull = state.fall.unwrap_or_else(|| fall::of(item)).weight;
                        let adrift = pull == 0.0 || state.water.is_some();
                        let bob = if adrift {
                            float::bob(self.time, index, state.still, state.water.is_some())
                        } else {
                            Vec3::ZERO
                        };
                        let pose = Pose3::new(body.position + bob, body.rotation);
                        if !body.sleeping
                            && let Some(mark) = struck(
                                gameplay,
                                item,
                                state.pose.position,
                                pose.position,
                                dt,
                                &self.marks,
                            )
                        {
                            happened.struck = Some(mark);
                        }
                        state.pose = pose;
                    } else {
                        // Out of the world, or of reach: back where it started.
                        state.go_home(item, gameplay.carrier(index).is_some(), &mut self.props);
                        if let (Some(film), Some(set)) = (&mut self.film, &gameplay.film) {
                            film.went_home(set, index);
                            film.settle_years(index, state, &mut self.props);
                        }
                    }
                }
                Place::Held | Place::Riding | Place::Elsewhen | Place::Away | Place::Driven => {}
                Place::Resting { from, t } => {
                    *t += dt;
                    let rest = (self.film.as_ref().zip(gameplay.film.as_ref()))
                        .and_then(|(film, set)| film.rest(set, index));
                    if let Some(rest) = rest {
                        let k = ease(*t / SEAT_SECONDS);
                        state.pose = Pose3::new(
                            from.position.lerp(rest.position, k),
                            from.rotation.slerp(rest.rotation, k),
                        );
                    }
                }
                Place::Placed { socket, from, t } => {
                    *t += dt;
                    if let Some(rest) = gameplay.sockets.get(*socket).map(|s| s.rest) {
                        let k = ease(*t / SEAT_SECONDS);
                        state.pose = Pose3::new(
                            from.position.lerp(rest.position, k),
                            from.rotation.slerp(rest.rotation, k),
                        );
                    }
                }
            }
        }
    }
}
