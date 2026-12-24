//! Everybody: the guests afloat left and right of the rider, tram 14 on its rails beside the river with
//! arms waving out of it, the whale over them all, the ball, and the rider's own knees.
//!
//! Where they are goes by how far the rider has come, so that nobody is left behind or run down whatever
//! the ride does. In the last climb they fall back one after the other, each in a way of their own.
//!
//! - `company/guests.rs`: who they are, where they float and what they do; `company/floats.rs`: on what;
//! - `company/audience.rs`: those in the cinema; `company/tram.rs`: the tram; `company/whale.rs`: the whale, her shadow and what drips from her.

mod audience;
mod floats;
mod guests;
mod tram;
pub mod whale;

use relic::prelude::*;

use super::ball::{Ball, YOU};
use super::course::Way;
use super::grey;
use super::shells::Site;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things::{Stuff, beach_ball};
use crate::links::cord::Aboard;
use crate::links::hill::Hour;
use crate::links::lucid::kit::RIDER;
use crate::links::meshkit::smooth;
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::guests::summer::aboard::{OUTFITS, like};
use crate::zones::guests::summer::{Bottom, Casual, Holiday, Outfit, Top};
use crate::zones::guests::{Act, Bearing};
use audience::{Audience, LIFTS};
use floats::{Float, balloon, vinyl};
use guests::{
    ABOARD, ASHORE, Berth, GUESTS, HOLDS, MANY, RIDERS, SITS, Sight, ashore, berth, boarded, made,
    sit,
};
use tram::Tram;
use whale::Whale;

/// Who the rider came as, and what they lie on: how far ahead of their eye its middle is.
const YOURS: usize = 6;
const YOUR_BED: f32 = 0.34;
/// What the rider has on in the light of the projector.
const DARK: Outfit = Outfit::new(
    Top::Shirt {
        cloth: 0x0b090d,
        trim: None,
    },
    Bottom::Trousers(0x0b090d),
)
.shoes(0x0b090d)
.gloves(0x0b090d);
/// How fast a balloon goes up, in metres a second.
const RISES: f32 = 1.1;

/// The balloon somebody holds, until they let go of it.
#[derive(Clone, Copy, Debug)]
enum Balloon {
    Held,
    Flies { from: Vec3, since: f32 },
}

/// All who go along.
pub struct Company {
    crowd: Holiday,
    /// The rider's clothes as they are between the projector and the screen: against its light.
    shade: Holiday,
    afloat: [Casual; MANY],
    aboard: [Casual; ABOARD],
    ashore: [(Casual, Vec3); ASHORE],
    you: Casual,
    berths: [Berth; MANY],
    beds: [NodeId; MANY],
    your_bed: NodeId,
    balloon: (NodeId, Balloon),
    tram: Tram,
    whale: Whale,
    audience: Audience,
    /// Seconds since the rider lifted their arms in the cinema.
    lifted: f32,
    ball: Vec<NodeId>,
    game: Ball,
    cord: Shared<Aboard>,
    /// Whether they were in it the last time.
    beam: bool,
    heard: u32,
    then: f32,
}

impl Company {
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        way: &Way,
        (stuff, hour, hall): (&Stuff, &Hour, &Site),
        cord: Shared<Aboard>,
    ) -> BuildResult<Self> {
        let cast: Vec<Outfit> = (GUESTS.iter().map(|g| g.who))
            .chain(RIDERS.iter().map(|r| r.0))
            .chain(SITS.iter().map(|g| g.0))
            .chain([YOURS])
            .map(|who| OUTFITS[who])
            .collect();
        let crowd = Holiday::new(scene, &cast);
        // Water takes no shadows, and what else they would fall on nobody sees.
        crowd.shade(scene, false);
        let shade = Holiday::new(scene, &[DARK]);
        let vinyl = vinyl(scene);
        let mut float = |mesh: MeshData, name: &str| {
            scene.add(
                Mesh::new(Geometry::custom(mesh), vinyl)
                    .with_name(name)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            )
        };
        let beds = GUESTS.map(|g| float(g.on.mesh(g.paint), "again-float"));
        let your_bed = float(Float::Bed.mesh(2), "again-your-bed");
        let balloon = float(balloon(), "again-balloon");
        let ball = beach_ball(
            scene,
            stuff,
            [0xd8402f, 0x2f7fb8],
            Pose3::new(Vec3::ZERO, Quat::IDENTITY),
        )
        .parts;
        head(scene, way);
        Ok(Self {
            crowd,
            shade,
            afloat: std::array::from_fn(made),
            aboard: std::array::from_fn(boarded),
            ashore: std::array::from_fn(|k| ashore(way, k)),
            you: like(Casual::new(Vec3::ZERO, 0.0, Bearing::Seated), YOURS),
            berths: [Berth::NOWHERE; MANY],
            beds,
            your_bed,
            balloon: (balloon, Balloon::Held),
            tram: Tram::new(scene, ctx, way, hour)?,
            whale: Whale::new(scene, ctx)?,
            audience: Audience::new(scene, hall),
            lifted: 99.0,
            ball,
            game: Ball::new(),
            cord,
            beam: true,
            heard: 0,
            then: 0.0,
        })
    }

    /// Moves everybody on to `time` for a rider at `s` metres, with the rose at `rose`.
    pub fn show(&mut self, scene: &mut Scene, way: &Way, (s, time): (f32, f32), rose: Vec3) {
        let mut left = (time - self.then).clamp(0.0, 0.25);
        self.then = time;
        let stops = &way.stops;
        let pulls = self.cord.borrow().pulls;
        if pulls < self.heard {
            // Another ride.
            self.game = Ball::new();
            self.lifted = 99.0;
        }
        // In the cinema there is no ball, but a screen.
        let hall = s < stops.hall.1 + 20.0;
        if hall && pulls > self.heard {
            self.lifted = 0.0;
        }
        let mut hit = !hall && pulls > self.heard;
        self.heard = pulls;
        self.tram.show(scene, way, s, time);
        for (k, place) in self.berths.iter_mut().enumerate() {
            *place = berth(way, k, s, time);
        }
        let you = way.rail.position(s);
        let own = your_berth(way, s, time);
        // Who is near enough to play, and still here.
        let plays = |k: usize| {
            let ahead = guests::floats(way, k - 1, s).ahead;
            s > stops.wide - 22.0
                && s < stops.lift + GUESTS[k - 1].falls - 6.0
                && k - 1 != HOLDS
                && (-1.0..21.0).contains(&ahead)
        };
        let far = |k: usize| GUESTS[k - 1].ahead.hypot(GUESTS[k - 1].aside);
        let berths = self.berths;
        let hands = |k: usize| {
            let berth = if k == YOU { &own } else { &berths[k - 1] };
            let high = if k != YOU && GUESTS[k - 1].on == Float::Door {
                1.35
            } else {
                1.02
            };
            berth.at + berth.turn * Vec3::new(0.0, high, -0.42)
        };
        let mut ball = self.game.at(hands);
        while left > 1e-5 {
            let dt = left.min(1.0 / 60.0);
            left -= dt;
            self.game.step(dt, hit, MANY, plays, far);
            hit = false;
            ball = self.game.at(hands);
            let wanted = self.game.wanted_by();
            let cheers = smooth(0.1, 0.4, self.game.cheered) * smooth(1.9, 1.2, self.game.cheered);
            for (k, guest) in self.afloat.iter_mut().enumerate() {
                let sight = Sight {
                    you,
                    rose,
                    ball: ball.filter(|_| wanted == Some(k + 1)),
                    cheers,
                    through: arms_up(way, s + guests::floats(way, k, s).ahead),
                };
                let gone = s - stops.lift - GUESTS[k].falls;
                guests::step(guest, k, &self.berths[k], gone, &sight, dt);
            }
            for (k, guest) in self.aboard.iter_mut().enumerate() {
                self.tram.step(guest, k, you, time, dt);
            }
            for (k, guest) in self.ashore.iter_mut().enumerate() {
                sit(guest, k, you, dt);
            }
            self.lifted += dt;
            let up = self.lifted < LIFTS || arms_up(way, s);
            rest(
                &mut self.you,
                &own,
                (ball.filter(|_| wanted == Some(YOU)), up),
                dt,
            );
            self.audience.step(self.lifted, you, dt);
        }
        {
            let mut cord = self.cord.borrow_mut();
            cord.away = if hall {
                s > stops.hall.1 - 8.0 || self.lifted < LIFTS + 1.5
            } else {
                !self.game.in_reach()
            };
            cord.says = hall.then_some(("Lift", "your arms"));
        }
        self.audience.show(way, s);
        self.audience.draw(scene);

        let (afloat, aboard, me) = (&self.afloat, &self.aboard, &self.you);
        let ashore = &self.ashore;
        let (berths, there) = (&self.berths, self.tram.there);
        let wide = s > stops.hall.1 && s < stops.lift + 60.0;
        let beam = (stops.hall.0 - 1.0..stops.hall.1 + 1.0).contains(&s);
        self.crowd.draw(scene, |who| match who.checked_sub(MANY) {
            None => afloat.get(who).copied().filter(|_| berths[who].there),
            Some(k) if k < ABOARD => aboard.get(k).copied().filter(|_| there),
            Some(k) if k < ABOARD + ASHORE => ashore.get(k - ABOARD).map(|g| g.0).filter(|_| wide),
            _ => (s > stops.mouth - 6.0 && s < stops.tail + 4.0 && !beam).then_some(*me),
        });
        if beam || self.beam {
            self.shade.draw(scene, |_| beam.then_some(*me));
        }
        self.beam = beam;
        for (node, place) in (self.beds.iter().zip(&self.berths)).chain([(&self.your_bed, &own)]) {
            if let Some(transform) = scene.transform_mut(*node) {
                transform.visible = place.there;
                transform.position = place.at;
                transform.rotation = place.turn;
            }
        }
        // In the still water it is there once more, far away, and drifts.
        let ball = if s > stops.rose + 2.0 {
            let (at, on, right) = way.water(stops.rose);
            let drifts = -19.0 + 0.10 * (s - stops.rose) + 0.8 * (time * 0.2).sin();
            Some(at + on * 52.0 + right * drifts + Vec3::Y * 0.28)
        } else {
            ball
        };
        for node in &self.ball {
            if let Some(transform) = scene.transform_mut(*node) {
                transform.visible = ball.is_some();
                transform.scale = Vec3::splat(1.35);
                transform.position = ball.unwrap_or(Vec3::ZERO);
                transform.rotation =
                    Quat::from_rotation_x(time * 1.3) * Quat::from_rotation_z(0.5 + time * 0.6);
            }
        }
        self.fly(scene, s - stops.lift - GUESTS[HOLDS].falls, time);
        self.whale.show(scene, way, (s, time), rose);
    }

    /// The balloon, `gone` metres after whoever has it began to fall back.
    fn fly(&mut self, scene: &mut Scene, gone: f32, time: f32) {
        let palm = self.afloat[HOLDS].palm();
        self.balloon.1 = match self.balloon.1 {
            _ if gone < -20.0 => Balloon::Held,
            Balloon::Held => Balloon::Flies {
                from: palm,
                since: time,
            },
            flies @ Balloon::Flies { .. } => flies,
        };
        let sways = Vec3::new((time * 0.9).sin() * 0.05, 0.0, (time * 0.7).cos() * 0.05);
        let (at, up) = match self.balloon.1 {
            Balloon::Held => (palm, Vec3::Y + sways * 2.0),
            Balloon::Flies { from, since } => {
                let t = (time - since).max(0.0);
                let up = RISES * (t - (1.0 - (-t * 1.4).exp()) / 1.4);
                (from + Vec3::Y * up + sways * t.min(6.0), Vec3::Y + sways)
            }
        };
        if let Some(transform) = scene.transform_mut(self.balloon.0) {
            transform.visible = self.berths[HOLDS].there;
            transform.position = at;
            transform.rotation = Quat::from_rotation_arc(Vec3::Y, up.normalize());
        }
    }
}

/// Whether one is at `s` where everybody holds their arms up: between the walls of light before the rose.
fn arms_up(way: &Way, s: f32) -> bool {
    (way.stops.rose - 72.0..way.stops.rose - 12.0).contains(&s)
}

/// The rider's own bed: under their eye, and as level as the river is.
fn your_berth(way: &Way, s: f32, time: f32) -> Berth {
    let (at, on, _) = way.water(s);
    let slope = way.rail.tangent(s);
    let up = (Vec3::Y - slope * slope.y).normalize_or(Vec3::Y);
    let turn = Quat::from_rotation_arc(Vec3::Y, up)
        * Quat::from_rotation_y((-on.x).atan2(-on.z))
        * Quat::from_rotation_z(0.012 * (time * 0.8).sin());
    Berth {
        at: at + slope * YOUR_BED,
        turn,
        there: s > way.stops.mouth - 6.0 && s < way.stops.tail + 4.0,
    }
}

/// Has the rider's own clothes lie in their `berth`, with both hands up for the `ball`.
fn rest(you: &mut Casual, berth: &Berth, (ball, up): (Option<Vec3>, bool), dt: f32) {
    let (hips, leans) = Float::Bed.holds();
    let size = you.manner.size();
    let lean = Quat::from_rotation_x(leans + 0.06);
    let middle = lean * Vec3::new(0.0, 0.425, -0.02);
    let turn = berth.turn * lean;
    let at = berth.at + berth.turn * (hips + middle * size);
    you.carried(Some((at, turn)));
    let near = ball.filter(|ball| ball.distance(at) < 2.6);
    you.act(match near {
        Some(ball) => Act::Want(turn.inverse() * (ball - at) + Vec3::Y * (0.87 * size)),
        None if up => Act::Dance,
        None => Act::Rest,
    });
    you.step(dt, 0.0);
}

/// What only the shadow on the screen of the cinema needs: the rider has a head. It is behind the eye.
fn head(scene: &mut Scene, way: &Way) {
    let rider = scene.add_group(RIDER, Transform::from_translation(way.rail.position(0.0)));
    let mut head = Parts::new();
    head.egg(Vec3::new(0.105, 0.14, 0.12), Vec3::ZERO, Quat::IDENTITY);
    let mesh = Mesh::new(Geometry::custom(head.mesh()), grey(0xe8c8a8))
        .with_name("again-your-head")
        .with_position(Vec3::new(0.0, 0.02, 0.24));
    scene.add_mesh_to(rider, mesh);
}
