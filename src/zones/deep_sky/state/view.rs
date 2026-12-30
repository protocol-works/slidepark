//! Which way somebody looks whom the night puts back on an island: level, and at what is to be done next. Their view is
//! only ever set behind the shut lids of the goggles: in the tick in which the sea becomes the night, and with a blink
//! when the great cloud throws somebody back who looks at the floor or into the sky.

use relic::prelude::*;

use super::super::plan::{self, ISLANDS};
use super::air;
use super::hull::Hull;
use super::show::Show;
use super::thing::At;
use super::words::Focus;
use super::{STARS, Sky};

/// How near something is that one cannot face: it is overhead.
const OVERHEAD: f32 = 3.0;
/// Lower than this nobody lands on anything by themselves: the great cloud has them, and throws them back.
const FALLS: f32 = -1.0;

/// Whether somebody with their feet there has the ground of an island under them, or what is on it. Who rests in the
/// water is as still as who stands.
pub fn on_land(feet: Vec3) -> bool {
    ISLANDS.iter().any(|island| {
        let off = feet - island.at;
        let on_it = (-FOOT..ON_IT).contains(&off.y) || (feet.y - plan::BOARD.y).abs() < FOOT;
        off.with_y(0.0).length() < island.radius && on_it
    })
}

/// How far under the top of an island, and how far over it, one still stands on it.
const FOOT: f32 = 0.5;
const ON_IT: f32 = 1.2;

/// How far up or down somebody looks, as the height of it, who would come to an island with nothing but the floor or
/// the sky before them.
const OFF: f32 = 0.4;

/// Whether that is so with `look`.
pub fn astray(look: Vec3) -> bool {
    look.y.abs() > OFF
}

/// Where somebody comes down who hangs in the night at `feet` and goes at `velocity`, if that is not up to them.
pub fn lands(feet: Vec3, velocity: Vec3, hull: &Hull) -> Option<Vec3> {
    let to = match air::let_down(feet, velocity, hull) {
        Some(air::Flight::Thrown { to }) => to,
        _ if feet.y < FALLS => air::nearest(feet),
        _ => return None,
    };
    Some(lands_on(to))
}

/// The free place of island `to`.
fn lands_on(to: usize) -> Vec3 {
    let island = ISLANDS[to];
    island.at + Vec3::new(island.lands.x, 0.0, island.lands.y)
}

impl Sky {
    /// The heading in which somebody who is thrown back to island `to` has what is next before them.
    pub fn faces_from(&self, to: usize) -> f32 {
        self.faces(lands_on(to))
    }

    /// The heading, in radians, in which somebody who stands at `at` has what is to be done next before them: the
    /// thread over the star the hints are about, or her, or the jetty she comes to.
    pub fn faces(&self, at: Vec3) -> f32 {
        let Focus(about) = self.about;
        // Whoever holds one has only her to look for.
        let holds = self.things[..STARS].iter().any(|star| star.at == At::Held);
        let star = (self.things[about.min(STARS - 1)].marked(about)).filter(|_| !holds);
        let to = if self.show == Show::Hangs {
            star.unwrap_or(plan::ROOST.at)
        } else {
            plan::MOUTH
        };
        let way = |to: Vec3| Some((to - at).with_y(0.0)).filter(|way| way.length() > OVERHEAD);
        let way = way(to)
            .or_else(|| way(plan::ROOST.at))
            .unwrap_or(plan::LAWN_MIDDLE - at);
        (-way.x).atan2(-way.z)
    }
}
