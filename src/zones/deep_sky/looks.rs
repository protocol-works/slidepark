//! What the Deep Sky looks like: by night and as the sea.
//!
//! - `sky.rs`: the night, the great cloud, and the light of both worlds; `valley.rs`: what hangs over it.
//! - `water.rs`: the sea; `life.rs`: what lives in it; `bed.rs`: what lies at the bottom.
//! - `whale.rs`: her, drawn, alive and as a galaxy; `webs.rs`: the neon and the wheel round her.
//! - `hoops.rs`: what one leaps through; `puffs.rs`: the clouds to bounce on; `sparks.rs`: points of light; `star.rs`: the stars to throw;
//!   `threads.rs`: the light that shows where they are.
//! - `hers.rs`: the light she gives; `lamps.rs`: what else lights the night besides the moon.
//! - `company.rs`: who is here; `parasol.rs`: what one can hang on.
//! - `ground.rs`: the islands, near and far; `built.rs`: what the park left on them.

use relic::prelude::*;

use super::plan::{BED, CLOUD, ISLANDS, MIDDLE, PEDALO, SURFACE};
use super::state::Sky;
use crate::zone::{BuildCtx, BuildResult, Collider};

pub mod bed;
pub mod built;
pub mod company;
pub mod ground;
pub mod hers;
pub mod hoops;
pub mod lamps;
pub mod life;
pub mod parasol;
pub mod puffs;
pub mod sky;
pub mod sparks;
pub mod star;
pub mod threads;
pub mod towers;
pub mod valley;
pub mod water;
pub mod webs;
pub mod whale;

/// A deterministic number for thing `i`, `0.0..1.0`; `seed` makes it another.
pub fn hash(i: u32, seed: u32) -> f32 {
    let mut h = i
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(seed.wrapping_mul(0x85EB_CA77));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

/// A mesh that its shader moves or lights by itself: it casts and takes no shadow and is always drawn.
pub fn unseen(geometry: Geometry, shader: ShaderMaterial, name: &str) -> Mesh {
    Mesh::from_shader(geometry, shader)
        .with_name(name)
        .with_cast_shadow(false)
        .with_receive_shadow(false)
        .with_pickable(false)
        .with_frustum_culled(false)
}

/// All of it.
pub struct Looks {
    heavens: sky::Heavens,
    valley: valley::Valley,
    water: Vec<NodeId>,
    life: life::Life,
    whale: whale::Whale,
    webs: webs::Webs,
    hoops: hoops::Hoops,
    lamps: lamps::Lamps,
    hers: hers::Hers,
    puffs: puffs::Puffs,
    glows: star::Glows,
    threads: threads::Threads,
    /// The telescope, which can be turned.
    pub telescope: NodeId,
    company: company::Company,
    /// What is only there by night, and only in the sea.
    dry: Vec<NodeId>,
    drowned: Vec<NodeId>,
}

impl Looks {
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        colliders: &mut Vec<Collider>,
    ) -> BuildResult<Self> {
        let hung: Vec<(Vec3, f32)> = (ISLANDS.iter())
            .map(|island| (island.at, island.radius))
            .chain(ground::far_shadows())
            .collect();
        let mut heavens = sky::Heavens::under(scene, ctx, MIDDLE.with_y(CLOUD), &hung, &[])?;
        heavens.swallow(scene, &hoops::feet(), hoops::POLE + 0.008);
        let valley = valley::Valley::new(scene, ctx)?;
        let mut dry = ground::add(scene, ctx, colliders)?;
        dry.extend(towers::add(scene));
        let built::Built { lamp, telescope } = built::add(scene, ctx, colliders)?;
        let drowned = bed::add(scene, ctx, colliders)?;
        Ok(Self {
            heavens,
            valley,
            water: water::add(scene, MIDDLE.with_y(BED), SURFACE),
            life: life::Life::new(scene, ctx)?,
            whale: whale::Whale::new(scene, ctx)?,
            webs: webs::Webs::new(scene),
            hoops: hoops::Hoops::new(scene, ctx)?,
            lamps: lamps::Lamps::new(scene, lamp.0),
            hers: hers::Hers::new(scene),
            puffs: puffs::Puffs::new(scene, lamp),
            glows: star::Glows::new(scene),
            threads: threads::Threads::new(scene, telescope),
            telescope,
            company: company::Company::new(scene, ctx)?,
            dry,
            drowned,
        })
    }

    /// Draws the room as it is `time` seconds after it was built.
    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) {
        self.lamps.show(scene, sky);
        let (shine, woken) = self.hers.show(scene, time, sky);
        self.heavens.show(scene, sky);
        self.heavens.wake(scene, sky, &shine, woken);
        self.valley.show(scene, time, sky);
        self.life.show(scene, time, sky);
        self.whale.show(scene, time, sky);
        self.webs.show(scene, time, sky);
        self.hoops.show(scene, time, sky, woken);
        self.puffs.show(scene, time, sky, &shine);
        self.glows.show(scene, time, sky);
        self.threads.show(scene, time, sky);
        let under = PEDALO.with_y(CLOUD - 1.6);
        let much = self.glows.under * (1.25 + 0.2 * (time * 0.8).sin());
        (self.heavens).lamp(scene, under, Vec3::new(1.0, 0.62, 0.28), (much, 0.085));
        self.company.show(scene, time, sky);
        for node in self.water.iter().chain(&self.drowned) {
            scene.set_visible(*node, sky.wet);
        }
        for node in &self.dry {
            scene.set_visible(*node, !sky.wet);
        }
    }
}
