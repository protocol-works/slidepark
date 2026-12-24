//! Who is in the picture. Everybody acts once while the room is built, and what they did is kept as a
//! film is: sixty pictures a second, to be shown in any order.

use std::f32::consts::PI;

use relic::prelude::*;

use super::cone;
use super::gust::{GUST, HATS};
use super::mats::Works;
use super::plan::{Bay, HUBS, LEDGE, RIM, TOP, WAY_OUT};
use super::state::Cutting;
use super::take::{self, BOARD, ENTRY, LONG};
use super::tower::{self, HOOK, PADLOCK, VALVE};
use crate::interact::things::Stuff;
use crate::zones::guests::summer::{Bottom, Casual, Holiday, Outfit, Top};
use crate::zones::guests::{Act, Bearing, Crowd, Detail, Dress, Hat, Manner, Style};

/// Pictures a second.
const RATE: f32 = 60.0;
/// Seconds they have been there before the take begins.
const BEFORE: f32 = 4.0;
const PEOPLE: usize = 9;
const DIVER: usize = 0;

/// Everybody in the picture, by what they came in and which part of it they are in.
const OUTFITS: [(Bay, Outfit); PEOPLE] = [
    (
        Bay::Pool,
        Outfit::new(
            Top::Shirt {
                cloth: 0xe7e0cc,
                trim: Some(0xc8402c),
            },
            Bottom::Shorts(0xc8402c),
        )
        .socks(),
    ),
    (
        Bay::Pool,
        Outfit::new(
            Top::Shirt {
                cloth: 0x4f9fb0,
                trim: None,
            },
            Bottom::Shorts(0xe0b040),
        )
        .ring(0xe86a4a),
    ),
    (
        Bay::Pool,
        Outfit::new(Top::Dress(0xffd9a0), Bottom::Nothing),
    ),
    (
        Bay::Deck,
        Outfit::new(
            Top::Blouson {
                cloth: 0x3f8f8a,
                trim: 0xf0c050,
            },
            Bottom::Trousers(0xd9cfb8),
        ),
    ),
    (
        Bay::Deck,
        Outfit::new(Top::Print(0xf2b0a0), Bottom::Shorts(0xefe8d8)).socks(),
    ),
    (
        Bay::Deck,
        Outfit::new(
            Top::Shirt {
                cloth: 0xf0a040,
                trim: None,
            },
            Bottom::Shorts(0x3a6a90),
        )
        .socks(),
    ),
    (
        Bay::Tower,
        Outfit::new(Top::Uniform(0xc23a28), Bottom::Trousers(0xece4d2)),
    ),
    (
        Bay::Tower,
        Outfit::new(
            Top::Shirt {
                cloth: 0xd8432c,
                trim: Some(0xfff2dc),
            },
            Bottom::Shorts(0xf0e8d6),
        )
        .socks()
        .bands(0xf2ead8),
    ),
    (
        Bay::Deck,
        Outfit::new(
            Top::Shirt {
                cloth: 0x7fb04a,
                trim: Some(0xf4ecd8),
            },
            Bottom::Shorts(0x5a4a80),
        ),
    ),
];

/// Those that have a straw hat in the second take, until the gust.
const HATTED: [usize; HATS] = [3, 4, 5];

/// Where they start.
fn enter(index: usize) -> Casual {
    let faces = PI;
    match index {
        DIVER => {
            let ahead = ENTRY - BOARD;
            Casual::new(BOARD, (-ahead.x).atan2(-ahead.z), Bearing::Standing)
        }
        1 => Casual::new(Vec3::new(-2.0, -0.45, -5.72), faces, Bearing::Seated).sized(0.72),
        2 => Casual::on_foot(Vec3::new(-1.35, 0.0, -6.5), faces + 0.25),
        3 => Casual::on_foot(Vec3::new(0.35, LEDGE, -7.1), faces - 0.4),
        4 => Casual::on_foot(Vec3::new(3.3, LEDGE, -2.2), faces + 0.5),
        5 => Casual::on_foot(Vec3::new(0.35, LEDGE, -5.5), faces).sized(0.70),
        6 => Casual::on_foot(VALVE.with_y(TOP) + Vec3::new(0.06, 0.0, 0.52), 0.0),
        7 => Casual::on_foot(Vec3::new(6.4, 0.0, -2.6), faces - 0.2),
        _ => Casual::on_foot(Vec3::new(2.95, 0.0, -1.95), faces).sized(0.68),
    }
}

/// What guest `index` does at `t`; `just` says of a moment whether it has just come.
fn act(index: usize, guest: &mut Casual, t: f32, just: impl Fn(f32) -> bool) {
    let dive = take::diver(t).position;
    match index {
        DIVER => {
            // The arms go up for the leap and stay there.
            let ahead = (ENTRY - BOARD).with_y(0.0).normalize_or(Vec3::X);
            guest.act(if t < 1.9 {
                Act::Hang
            } else {
                Act::Raise(BOARD + Vec3::Y * 2.12 + ahead * 0.08)
            });
        }
        1 => {
            guest.watch(Some(dive));
            guest.act(match t {
                t if t < 5.2 => Act::Rest,
                t if t < 7.6 => Act::Shade,
                t if t < 12.0 => Act::Clap,
                _ => Act::Rest,
            });
        }
        2 => {
            guest.watch(Some(dive.with_y(dive.y.max(0.6))));
            guest.act(match t {
                t if t < 4.8 => Act::Shade,
                t if t < 6.0 => Act::Offer(ENTRY + Vec3::Y * 1.2),
                t if t < 13.0 => Act::ClapHigh,
                _ => Act::Hang,
            });
        }
        3 => {
            guest.watch(Some(Vec3::new(1.4, LEDGE + 2.2, -4.6)));
            guest.act(match t {
                t if t < 7.6 => Act::Watch,
                t if t < 11.0 => Act::Pat,
                _ => Act::Hang,
            });
        }
        4 => {
            let shade = super::gust::flyer(super::gust::PARASOL, t).position;
            guest.watch(Some(shade));
            guest.act(if (7.4..12.0).contains(&t) {
                Act::Raise(shade.with_y(shade.y.min(LEDGE + 1.9)))
            } else {
                Act::Hang
            });
        }
        5 => {
            guest.manner.hop((GUST - 1.2..12.5).contains(&t));
            guest.act(if t > GUST - 1.5 && t < 12.5 {
                Act::ClapHigh
            } else {
                Act::Hang
            });
        }
        6 => {
            let chain = Vec3::new(PADLOCK.x, TOP, PADLOCK.z + 0.55);
            let edge = Vec3::new(5.35, TOP, -5.15);
            if just(9.35) {
                guest.go(chain, 1.7, 0.0);
            }
            if just(11.5) {
                guest.go(edge, 1.5, PI);
            }
            guest.watch(None);
            guest.act(match t {
                t if t < 1.8 || (7.6..9.3).contains(&t) => {
                    let (s, c) = tower::valve(t).sin_cos();
                    Act::Offer(VALVE + Vec3::new(s, c, 0.0) * tower::GRIP)
                }
                t if (10.1..11.4).contains(&t) => Act::Offer(PADLOCK),
                t if (13.0..14.4).contains(&t) => Act::Point(Vec3::new(5.3, TOP + 1.9, -4.0)),
                t if t > 14.4 => Act::Shade,
                _ => Act::Hang,
            });
        }
        7 => {
            if just(11.0) {
                guest.go(Vec3::new(5.55, 0.0, -2.0), 1.1, 0.35);
            }
            let key = tower::key(t).map(|key| key.position);
            let ice = (t < 10.0).then_some(if t < cone::TIPS {
                cone::HELD
            } else {
                cone::HELD.with_y(0.0) + Vec3::Z * 0.2
            });
            guest.watch(key.filter(|_| t > 13.0).or(ice));
            guest.act(match (t, key) {
                // It was a good one.
                (t, _) if t < cone::LET_GO => Act::Offer(cone::HELD - Vec3::Y * 0.07),
                // Both arms up to it, from when it leaves the hand up there until they have it.
                (t, Some(key)) if t > 13.7 && t < 16.4 => Act::Raise(key),
                (t, Some(key)) if (16.4..17.3).contains(&t) => Act::Offer(key),
                (t, _) if (17.3..18.2).contains(&t) => Act::Offer(HOOK),
                (t, _) if t > 12.5 && t <= 13.7 => Act::Shade,
                _ => Act::Hang,
            });
        }
        _ => {
            // Gives the ball a push, and looks after it.
            guest
                .manner
                .bow(if (2.0..3.0).contains(&t) { 0.55 } else { 0.0 });
            guest.act(match t {
                t if t < 3.2 => Act::Offer(Vec3::new(2.85, 0.45, -1.7)),
                t if t < 9.0 => Act::Shade,
                _ => Act::Hang,
            });
        }
    }
}

/// The film of them: everybody at every picture.
fn shoot() -> Vec<[Casual; PEOPLE]> {
    let mut all: [Casual; PEOPLE] = std::array::from_fn(enter);
    let dt = 1.0 / RATE;
    let mut film = Vec::with_capacity((LONG * RATE) as usize + 2);
    let ahead = (BEFORE * RATE) as i32;
    for k in -ahead..=(LONG * RATE) as i32 {
        let t = k as f32 * dt;
        let just = |at: f32| t >= at && t - dt < at;
        for (index, guest) in all.iter_mut().enumerate() {
            act(index, guest, t.max(0.0), just);
            guest.step(dt, t);
            if index == DIVER {
                let dive = take::diver(t.max(0.0));
                guest.carried(Some((dive.position, dive.rotation)));
            }
        }
        if k >= 0 {
            film.push(all);
        }
    }
    film
}

/// Everybody, and who cuts the film.
#[derive(Debug)]
pub struct Cast {
    crowd: Holiday,
    film: Vec<[Casual; PEOPLE]>,
    cutter: Crowd,
}

/// Where whoever cuts the film stands, at the left of the first wheel.
const CUTTER: Vec3 = Vec3::new(HUBS[0].x - 0.95, 0.0, 1.05);

/// How whoever cuts the film stands there to begin with.
pub fn cutter() -> Manner {
    Manner::new(CUTTER, -0.35, Bearing::Standing)
}

/// Moves whoever cuts the film on: `away` is for how long they have been leaving, if they are, and
/// `turned` how far round their wheel is.
pub fn direct(manner: &mut Manner, away: Option<f32>, turned: f32, open: bool, dt: f32) {
    let hub = HUBS[0];
    match away {
        None => {
            let a = turned - 1.0;
            let rim = hub + Vec3::new(a.sin(), a.cos(), 0.0) * RIM + Vec3::Z * 0.06;
            manner.act(Act::Offer(rim));
            manner.watch(Some(ENTRY + Vec3::Y * 1.5));
        }
        Some(since) => {
            // One step back at a time, without turning away.
            let k = super::plan::ease(since, 0.3, 3.4);
            let at = CUTTER.lerp(Vec3::new(-4.9, 0.0, 3.0), k);
            manner.stand_at(at, -0.35 - 0.55 * k);
            if since < 0.3 {
                manner.act(Act::Rest);
            } else if since - dt < 1.4 && since >= 1.4 {
                manner.tip();
            } else if since > 4.6 && since < 13.0 {
                manner.act(Act::Point(WAY_OUT + Vec3::Y * 1.1));
            } else if since >= 13.0 {
                manner.act(if open { Act::Clap } else { Act::Rest });
            }
            manner.watch(Some(if since < 4.0 { hub } else { WAY_OUT + Vec3::Y }));
        }
    }
    manner.step(dt);
}

/// Builds them. Returns what they block, which is next to nothing.
pub fn build(works: &mut Works<'_>, stuff: &Stuff) -> Cast {
    let outfits = OUTFITS.map(|(_, outfit)| outfit);
    let crowd = Holiday::new(works.scene, &outfits);
    works.loose.extend(crowd.nodes());
    let dress = Dress {
        hat: Hat::Trilby,
        coat: 0x2c2620,
        felt: 0x3a2f26,
    };
    let cutter = Crowd::styled(
        works.scene,
        stuff,
        &[(dress, Style::Long, cutter())],
        Detail::Fine,
    );
    works.loose.extend(cutter.nodes());
    Cast {
        crowd,
        film: shoot(),
        cutter,
    }
}

impl Cast {
    /// Where the hats are at first.
    pub fn heads(&self) -> [Vec3; HATS] {
        let first = self.film.first();
        HATTED.map(|index| first.map_or(Vec3::ZERO, |all| all[index].head() - Vec3::Y * 0.02))
    }

    /// Draws the moments that `room` has come to.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting) {
        let pictures = Bay::ALL.map(|bay| {
            let last = self.film.len().saturating_sub(1);
            ((room.t(bay) * RATE).round() as usize).min(last)
        });
        self.crowd.draw(scene, |index| {
            let (bay, _) = OUTFITS.get(index)?;
            Some(self.film.get(pictures[*bay as usize])?[index])
        });
        let manner = *room.cutter();
        self.cutter.draw(scene, |_| Some(manner));
    }
}
