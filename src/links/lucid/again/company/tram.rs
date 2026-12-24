//! Tram 14 on its rails beside the river: the car of the first lap, the conductor at its front, and at
//! its windows all who are not on the water.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::super::course::{Way, along};
use super::super::shells::{TURNS, turn_off};
use super::guests::{ABOARD, RIDERS};
use crate::links::hill::Hour;
use crate::links::meshkit::{Batch, add_batch, smooth};
use crate::links::rail::Rail;
use crate::links::tram::car::FLOOR;
use crate::links::tram::{self, SEAT};
use crate::zone::{Animator, BuildCtx, BuildResult};
use crate::zones::guests::Act;
use crate::zones::guests::summer::Casual;

/// How far the tram is ahead of the rider by metres from where the river is widest.
const AHEAD: [(f32, f32); 8] = [
    (-90.0, -14.0),
    (-62.0, 0.0),
    (-30.0, 10.0),
    (12.0, 14.0),
    (45.0, 15.0),
    (72.0, 20.0),
    (110.0, 40.0),
    (160.0, 90.0),
];
/// Where the rails begin, metres after the cinema.
const FROM: f32 = 12.0;
/// Half the way from rail to rail.
const GAUGE: f32 = 0.72;

/// The rails: beside the river, and away to the depot.
fn rails(way: &Way) -> Rail {
    let (turns, aside, _) = TURNS;
    let from = way.stops.hall.1 + FROM;
    let to = way.stops.wide + turns;
    let many = ((to - from) / 3.0) as u32;
    let mut points: Vec<Vec3> = (0..=many)
        .map(|k| {
            let s = from + (to - from) * k as f32 / many as f32;
            way.afloat(s, 0.0, aside).0 + Vec3::Y * 0.45
        })
        .collect();
    // To the right until they go west, as far as the gable and in.
    let (end, bend) = turn_off(way);
    points.extend(bend);
    points.extend((1..=10).map(|k| end - Vec3::X * (6.0 * k as f32)));
    Rail::from_curve(&CatmullRomCurve::new(points), 0.5).upright()
}

/// Lays them.
fn track(scene: &mut Scene, ctx: &mut BuildCtx<'_>, rail: &Rail) -> BuildResult<()> {
    let timber = ctx.material(scene, "hill_sleeper", 2.2)?;
    let mut steel = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.7);
    steel.color = [0.95, 0.80, 0.70];
    let ballast = ctx.material(scene, "ballast", 2.0)?;
    let (mut irons, mut bed) = (Batch::new(), Batch::new());
    let many = (rail.length() / 1.5) as u32;
    let at = |k: u32| rail.length() * k as f32 / many as f32;
    for k in 0..many {
        let (a, b) = (rail.position(at(k)), rail.position(at(k + 1)));
        let right = (b - a).cross(Vec3::Y).normalize_or(Vec3::X);
        for side in [-GAUGE, GAUGE] {
            irons.beam(
                a + right * side - Vec3::Y * 0.06,
                b + right * side - Vec3::Y * 0.06,
                0.065,
                0.12,
            );
        }
        bed.beam(a - Vec3::Y * 0.62, b - Vec3::Y * 0.62, 2.9, 0.80);
    }
    add_batch(scene, irons, steel, "again-rails", false);
    add_batch(scene, bed, ballast, "again-ballast", false);
    let sleepers: Vec<Mat4> = (0..(rail.length() / 0.75) as u32)
        .map(|k| {
            let s = k as f32 * 0.75;
            let on = rail.tangent(s);
            Mat4::from_rotation_translation(
                Quat::from_rotation_y(on.x.atan2(on.z)) * Quat::from_rotation_x(-on.y.asin()),
                rail.position(s) - Vec3::Y * 0.17,
            )
        })
        .collect();
    scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            Geometry::custom(crate::assets::uv::box_m(Vec3::new(2.15, 0.13, 0.24))),
            timber,
            sleepers,
        )
        .with_name("again-sleepers")
        .with_pickable(false)
        .with_cast_shadow(false),
    );
    Ok(())
}

/// The tram.
pub struct Tram {
    node: NodeId,
    sway: Animator,
    rails: Rail,
    /// Where it is, how it is turned, and whether it is there.
    at: Vec3,
    yaw: f32,
    pub there: bool,
    /// How far it is ahead of the rider.
    ahead: f32,
}

impl Tram {
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        way: &Way,
        hour: &Hour,
    ) -> BuildResult<Self> {
        let rails = rails(way);
        track(scene, ctx, &rails)?;
        let (node, sway) = tram::add_moving_car(scene, ctx, hour, false)?;
        Ok(Self {
            node,
            sway,
            rails,
            at: Vec3::ZERO,
            yaw: 0.0,
            there: false,
            ahead: 0.0,
        })
    }

    /// Goes on beside a rider at `s`.
    pub fn show(&mut self, scene: &mut Scene, way: &Way, s: f32, time: f32) {
        let from = way.stops.hall.1 + FROM;
        let on = s + along(&AHEAD, s - way.stops.wide) - from;
        self.there = (6.0..self.rails.length() - 6.0).contains(&on) && s > way.stops.hall.1 + 4.0;
        self.ahead = on + from - s;
        // On both its bogies.
        let (front, back) = (self.rails.position(on + 1.6), self.rails.position(on - 1.6));
        let ahead = (front - back).with_y(0.0).normalize_or(Vec3::Z);
        self.at = (front + back) * 0.5;
        self.yaw = (-ahead.x).atan2(-ahead.z);
        let turn = Quat::from_rotation_y(self.yaw);
        if let Some(transform) = scene.transform_mut(self.node) {
            transform.visible = self.there;
            transform.position = self.at + turn * Vec3::X * SEAT;
            transform.rotation = turn;
        }
        (self.sway)(scene, time);
    }

    /// Has passenger `k` do what they do, by `dt`: they lean out and wave to whoever is on the river, one
    /// after the other.
    pub fn step(&self, guest: &mut Casual, k: usize, you: Vec3, time: f32, dt: f32) {
        let (who, z) = RIDERS[k];
        let conducts = who == 0;
        let feet = Vec3::new(if conducts { -0.30 } else { -0.66 }, FLOOR, z);
        let turn = Quat::from_rotation_y(self.yaw);
        guest
            .manner
            .stand_at(self.at + turn * feet, self.yaw + FRAC_PI_2);
        guest.watch(Some(you));
        let near = smooth(30.0, 14.0, (self.ahead - 4.0).abs()) > 0.2;
        let beat = (time * 0.24 + k as f32 * 0.37).fract();
        guest.act(match (near, conducts) {
            (false, _) => Act::Rest,
            (true, true) => Act::Shade,
            (true, false) if beat < 0.62 => Act::Wave,
            (true, false) if k.is_multiple_of(2) => Act::ClapHigh,
            _ => Act::Rest,
        });
        guest.step(dt, 0.0);
    }
}

const _: () = assert!(ABOARD == RIDERS.len());
