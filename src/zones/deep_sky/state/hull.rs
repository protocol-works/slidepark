//! Her body as something to stand on, to bounce off and to be carried by, wherever she is and however she
//! bends just then.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::super::plan::{self, Berth};
use crate::links::whale::skin::lifted;
use crate::zones::whale::body;

/// How far she has got with a stroke of her tail, and how large it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stroke {
    pub phase: f32,
    pub swing: f32,
}

/// Her, in one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hull {
    pub berth: Berth,
    pub stroke: Stroke,
    /// How she bends to a side, on her own scale.
    pub bend: f32,
    /// Where along her her solid body begins: behind her mouth, once that is open.
    pub from: f32,
}

/// How far along her her head is as wide as her lips are for whoever swims at them.
const BLUNT: f32 = 0.06;

/// How steep her skin may be to stand on: the least its way out points up.
const STANDS: f32 = 0.45;

impl Hull {
    /// Her at `berth`, straight and without a stroke.
    #[cfg(test)]
    pub fn still(berth: Berth) -> Self {
        Self {
            berth,
            stroke: Stroke::default(),
            bend: 0.0,
            from: 0.0,
        }
    }

    /// How far her spine is out of its line at `z` along her.
    fn spine(&self, z: f32) -> Vec3 {
        let s = z / body::LENGTH + 0.5;
        let lifts = if self.stroke.swing > 0.0 {
            lifted(s, self.stroke.phase, self.stroke.swing)
        } else {
            0.0
        };
        Vec3::new(self.bend * z * z, lifts, 0.0)
    }

    /// A place in the room, on her as she would be if she lay still.
    pub fn own(&self, at: Vec3) -> Vec3 {
        let own = self.berth.own(at);
        own - self.spine(own.z)
    }

    /// The other way round.
    pub fn place(&self, own: Vec3) -> Vec3 {
        self.berth.place(own + self.spine(own.z))
    }

    /// How far `at` is within `spare` metres of her skin and the way out.
    pub fn against(&self, at: Vec3, spare: f32) -> Option<(f32, Vec3)> {
        let own = self.own(at);
        let s = own.z / body::LENGTH + 0.5;
        if s < self.from {
            return None;
        }
        let (top, bottom, wide) = girth(s)?;
        let spare = spare / plan::SIZE;
        let tall = if own.y > 0.0 { top } else { -bottom }.max(0.05) + spare;
        let wide = wide.max(0.05) + spare;
        let k = Vec2::new(own.x / wide, own.y / tall);
        let out = Vec2::new(k.x / wide, k.y / tall).normalize_or(Vec2::Y);
        let inside = 1.0 - k.length();
        (inside > 0.0).then(|| {
            let deep = inside * wide.min(tall) * plan::SIZE;
            (deep, self.berth.turn * Vec3::new(out.x, out.y, 0.0))
        })
    }

    /// The same for whoever swims, who must not get in at her lips either: out is away from her skin along her
    /// too, not only straight out from her middle.
    pub fn shuts(&self, at: Vec3, spare: f32) -> Option<(f32, Vec3)> {
        let own = self.own(at);
        let s = own.z / body::LENGTH + 0.5;
        let spare = spare / plan::SIZE;
        // Her lips are as blunt as a head.
        if self.from <= 0.0 && (-spare / body::LENGTH..0.0).contains(&s) {
            let (top, bottom, wide) = girth(BLUNT)?;
            let within = own.x.abs() < wide && (bottom..top).contains(&own.y);
            return within.then(|| {
                let deep = (spare + s * body::LENGTH) * plan::SIZE;
                (deep, self.berth.turn * Vec3::NEG_Z)
            });
        }
        let (deep, out) = self.against(at, spare * plan::SIZE)?;
        // Towards her lips she gets thinner: how much from here on, for each metre of her.
        let half = |s: f32| girth(s).map(|(top, bottom, wide)| (top - bottom) * 0.25 + wide * 0.5);
        let (Some(before), Some(after)) = (half((s - 0.01).max(0.0)), half(s + 0.01)) else {
            return Some((deep, out));
        };
        let along = -(after - before) / (0.02 * body::LENGTH);
        let along = self.berth.turn * Vec3::Z * along.clamp(-3.0, 3.0);
        Some((deep, (out + along).normalize_or(out)))
    }

    /// How high her back is over or under `feet`, and the way out of it there. Nothing beside her, and
    /// where she is too steep to stand on.
    pub fn back(&self, feet: Vec3) -> Option<(f32, Vec3)> {
        let up = (self.berth.turn * Vec3::Y).y.max(0.3);
        let mut at = feet;
        for _ in 0..3 {
            let own = self.own(at);
            at.y += (top(own)? - own.y) * plan::SIZE / up;
        }
        let own = self.own(at);
        let side = |x: f32| top(own + Vec3::X * x);
        let slope = match (side(-0.05), side(0.05)) {
            (Some(a), Some(b)) => (a - b) / 0.1,
            _ => return None,
        };
        let out = Vec3::new(slope, 1.0, 0.0).normalize();
        (out.y > STANDS).then(|| (at.y, self.berth.turn * out))
    }
}

/// Her back, belly and half width at `s` of her length, on her own scale.
fn girth(s: f32) -> Option<(f32, f32, f32)> {
    (0.0..body::STUMP).contains(&s).then(|| {
        (
            body::skin(s, 0.0).y,
            body::skin(s, PI).y,
            body::skin(s, FRAC_PI_2).x,
        )
    })
}

/// How high her skin is over or under the place `own` on her.
fn top(own: Vec3) -> Option<f32> {
    let s = own.z / body::LENGTH + 0.5;
    if !(0.0..body::STUMP).contains(&s) {
        return None;
    }
    let far = own.x.abs();
    let (mut low, mut high) = (0.0, FRAC_PI_2);
    if body::skin(s, high).x <= far {
        return None;
    }
    for _ in 0..12 {
        let middle = (low + high) * 0.5;
        if body::skin(s, middle).x < far {
            low = middle;
        } else {
            high = middle;
        }
    }
    Some(body::skin(s, (low + high) * 0.5).y)
}
