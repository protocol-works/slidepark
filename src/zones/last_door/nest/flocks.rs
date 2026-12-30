//! All that the frames of the nest are put together from, each kind of thing in one flock.

use std::f32::consts::TAU;

use relic::core::sphere_mesh;
use relic::prelude::*;

use super::super::frames::{
    self, DEEP, FINE, HOLE, MEDAL, MEDALS, OUTER, PANES, RIBBONS, RIM, Ribbon, STRUNG, ring,
};
use super::glass;
use super::order::{FRAMES, ROUND, has};
use crate::interact::kit::plain;
use crate::vision::{Bloom, Stuff, petals};

/// Pieces one after the other on the way from one frame to the next, at the most.
pub(super) const STEPS: usize = if PANES > STRUNG { PANES } else { STRUNG };
/// Seconds a medallion takes to go round once.
const TURN: f32 = 26.0;
/// Seconds a web takes to go round.
const WEAVES: f32 = 60.0;
/// How many seconds later than the first metal each layer of ribbons begins to fade.
const LATER: [f32; RIBBONS.len()] = [1.5, 0.0, 0.75];
/// How bright the light of each is where there is nothing else.
const HOT: [f32; RIBBONS.len()] = [1.25, 0.42, 0.7];
/// Seconds a wheel takes to go round once.
const WHEEL_TURNS: f32 = 48.0;
/// Wheels that stand round one frame, how far out as a share of its size, how large, and how far they face the way
/// through, in radians.
const WHEELS: usize = 3;
const WHEEL: (f32, f32, f32) = (1.42, 0.52, 0.8);
/// The shares of the picture's height below which something large is made with fewer pieces, and the same for medallions
/// and wheels, which have more to them.
const SMALL: [f32; 2] = [0.8, 0.3];
const SMALL_ROSE: [f32; 2] = [0.42, 0.14];
/// And for drops.
const SMALL_DROP: [f32; 2] = [0.03, 0.01];

/// One kind of thing that frames have: where on them, and how fast it turns by itself.
#[derive(Clone, Debug)]
pub(super) struct Flock {
    pub node: NodeId,
    pub on: Vec<Mat4>,
    /// Colours round the wheel, if they go with the frame's.
    pub hues: Vec<f32>,
    /// And the colours they have in each place.
    pub tones: Vec<[f32; 3]>,
    /// Pieces one after the other on the way from one frame to the next, if that goes on from each to the next one.
    pub steps: usize,
    pub spins: Spins,
    /// What a frame has to have for it to be there.
    pub needs: u16,
    /// Ribbons go on where those of the next frame end: how much farther round that is, and how many seconds they take to
    /// go round once.
    pub winds: Option<(f32, f32)>,
    /// How many seconds after the first of them it begins to fade: what is farther out goes first, while what is before
    /// it still hides it. So there is never much of it to be seen through at a time.
    pub later: f32,
    /// Whether its light goes with the metal: large panes are dark but for that, and would be smoke before the morning.
    pub large: bool,
    /// How bright it is where there is nothing but light, beside the rest of that.
    pub hot: f32,
    pub shines: Shines,
}

/// How it turns on its frame, and in how many seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Spins {
    Not,
    /// Each about its own middle.
    Each(f32),
    /// All of them together about the middle of the frame.
    Together(f32),
}

/// What light there is in one of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Shines {
    /// None of its own.
    Not,
    Glass,
    Tubes,
}

/// Hangs all of them, dark. The frames are gilded with `gilt`.
pub(super) fn all(scene: &mut Scene, stuff: &Stuff, gilt: StandardMaterial) -> Vec<Flock> {
    let lead = plain(0x2a_28_2c, 0.45, 0.8);
    // Small panes and drops are deep in colour until there is light in them, or they look like sweets.
    let mut jewel = stuff.glass;
    (jewel.color, jewel.roughness) = ([0.32; 3], 0.34);
    let leaded = Stuff {
        iron: lead,
        glass: jewel,
    };
    let scales = Stuff {
        iron: lead,
        glass: gilt,
    };
    let mut flocks = Vec::new();
    let mut add = |scene: &mut Scene,
                   mesh: InstancedMesh,
                   on: &[Mat4],
                   hues: Vec<f32>,
                   spins: Spins,
                   needs: u16,
                   shines: Shines| {
        let node = scene.add_instanced_mesh(mesh);
        flocks.push(Flock {
            node,
            on: on.to_vec(),
            tones: vec![[1.0; 3]; hues.len() * FRAMES],
            hues,
            steps: 1,
            spins,
            needs,
            winds: None,
            later: 0.0,
            large: false,
            hot: 1.0,
            shines,
        });
    };
    let shaped = |mesh: &dyn Fn(u32) -> MeshData,
                  small: [f32; 2],
                  stuff: StandardMaterial,
                  on: &[Mat4],
                  name: &str| {
        let [fine, rest @ ..] = FINE.map(|fine| Geometry::custom(mesh(fine)));
        let all = InstancedMesh::from_matrices(fine, stuff, on.repeat(FRAMES));
        (small.into_iter().zip(rest))
            .fold(all, |all, (share, coarser)| {
                all.with_screen_height_lod(share, coarser)
            })
            .with_name(name)
            .with_pickable(false)
            .with_cast_shadow(false)
    };
    let made =
        |mesh: &dyn Fn(u32) -> MeshData, stuff: StandardMaterial, on: &[Mat4], name: &str| {
            let small = if on.len() > 1 { SMALL_ROSE } else { SMALL };
            shaped(mesh, small, stuff, on, name)
        };
    let v = Vec2::new;
    // The reveal: two rows of panes that face the way through. On one kind of frame a rose of three rows, on
    // another scales of gold that lie over each other.
    for (line, folds, slim, hues, stuff, needs) in [
        (
            [v(HOLE, -0.012), v(HOLE, -DEEP + 0.010)],
            48,
            1.42,
            Some((0.0, 0.08)),
            &leaded,
            has::GOLD,
        ),
        (
            [v(RIM + 0.002, -0.020), v(OUTER, -0.034)],
            46,
            1.12,
            Some((0.34, 0.50)),
            &leaded,
            has::ROSE,
        ),
        (
            [v(RIM + 0.002, -0.018), v(OUTER, -0.030)],
            38,
            0.92,
            None,
            &scales,
            has::SCALES,
        ),
    ] {
        let bloom = Bloom::over(&line, folds, slim, 0.0, hues.unwrap_or_default());
        let on: Vec<Mat4> = bloom.places().map(|(at, _)| at).collect();
        let colours: Vec<f32> = bloom.places().map(|(_, hue)| hue).collect();
        let (frame, pane) = petals(stuff, &on.repeat(FRAMES));
        let frame = frame.with_cast_shadow(false);
        add(
            scene,
            frame,
            &on,
            Vec::new(),
            Spins::Not,
            needs,
            Shines::Not,
        );
        let (colours, shines) = if hues.is_some() {
            (colours, Shines::Glass)
        } else {
            (Vec::new(), Shines::Not)
        };
        add(scene, pane, &on, colours, Spins::Not, needs, shines);
    }
    let one = [Mat4::IDENTITY];
    let gold = made(&frames::moulding, gilt, &one, "nest-moulding");
    add(
        scene,
        gold,
        &one,
        Vec::new(),
        Spins::Not,
        has::GOLD,
        Shines::Not,
    );
    let dark = plain(0x14_10_1e, 0.34, 0.6);
    let bronze = plain(0x2c_18_0a, 0.55, 0.9);
    for (stuff, needs) in [(dark, has::ROSE), (bronze, has::SCALES)] {
        let back = made(&frames::plate, stuff, &one, "nest-plate");
        add(
            scene,
            back,
            &one,
            Vec::new(),
            Spins::Not,
            needs,
            Shines::Not,
        );
    }
    let iron = made(&frames::scrolls, stuff.iron, &one, "nest-scrolls");
    add(
        scene,
        iron,
        &one,
        Vec::new(),
        Spins::Not,
        has::IRON,
        Shines::Not,
    );
    // Nor has a tube any colour but that of its light, or it would be tape by day.
    let mut light = plain(0xff_ff_ff, 0.6, 0.0);
    light.color = [0.2; 3];
    let lit = made(&frames::tubes, light, &one, "nest-tubes");
    add(
        scene,
        lit,
        &one,
        // Near the colour of the glass it lies against.
        vec![0.06],
        Spins::Not,
        has::GOLD,
        Shines::Tubes,
    );

    // Deep in the hollow it is always dark.
    let hollow = made(&frames::hollow, bronze, &one, "nest-hollow");
    add(
        scene,
        hollow,
        &one,
        Vec::new(),
        Spins::Not,
        has::GOLD,
        Shines::Not,
    );
    // A web of gold wire from rim to rim before iron and bare hoops, with drops of glass on it.
    let wire = made(&frames::web, gilt, &one, "nest-web");
    let together = Spins::Together(WEAVES);
    add(
        scene,
        wire,
        &one,
        Vec::new(),
        together,
        has::WEB,
        Shines::Not,
    );
    let (on, hues): (Vec<Mat4>, Vec<f32>) = frames::dew()
        .map(|(at, round)| (at, 0.2 + 0.16 * (round * TAU * 2.0).sin()))
        .unzip();
    let drop = |fine| sphere_mesh(1.0, 4 + fine * 2, 7 + fine * 3);
    let drops = shaped(&drop, SMALL_DROP, jewel, &on, "nest-dew");
    add(scene, drops, &on, hues, together, has::WEB, Shines::Glass);

    // Medallions: large ones in the iron, small ones on the gold.
    let places = |count: usize, (out, large): (f32, f32), from: f32, z: f32| -> Vec<Mat4> {
        ring(count, out, from)
            .map(|(_, at)| {
                Mat4::from_translation(at + Vec3::Z * z) * Mat4::from_scale(Vec3::splat(large))
            })
            .collect()
    };
    let medals = places(MEDALS, MEDAL, 0.0, 0.0);
    let studs = places(12, ((RIM + OUTER) * 0.5, 0.040), 0.5, 0.004);
    for (shape, on, from, step, needs) in [
        (
            frames::medallion as fn(bool, u32) -> MeshData,
            &medals,
            0.45,
            0.02,
            has::IRON,
        ),
        (frames::medallion, &studs, 0.30, 0.0, has::SCALES),
    ] {
        let metal = made(&|fine| shape(true, fine), gilt, on, "nest-metal");
        add(
            scene,
            metal,
            on,
            Vec::new(),
            Spins::Each(TURN),
            needs,
            Shines::Not,
        );
        let glass = made(&|fine| shape(false, fine), jewel, on, "nest-glass");
        let hues = (0..on.len()).map(|k| from + k as f32 * step).collect();
        add(
            scene,
            glass,
            on,
            hues,
            Spins::Each(TURN),
            needs,
            Shines::Glass,
        );
    }
    // The first ones are of wire.
    let wire =
        |all: [(f32, f32); 2]| made(&|fine| frames::hoops(&all, fine), gilt, &one, "nest-hoops");
    add(
        scene,
        wire(frames::BARE),
        &one,
        Vec::new(),
        Spins::Not,
        has::HOOPS,
        Shines::Not,
    );
    // And beside them wheels that turn in planes of their own.
    let (out, large, faces) = WHEEL;
    let on: Vec<Mat4> = ring(WHEELS, out, 0.0)
        .map(|(angle, at)| {
            Mat4::from_translation(at + Vec3::Z * 0.2)
                * Mat4::from_rotation_z(angle)
                * Mat4::from_rotation_y(-faces)
                * Mat4::from_scale(Vec3::splat(large))
        })
        .collect();
    let gold = made(&frames::wheel, gilt, &on, "nest-wheels");
    let spins = |row: usize| {
        // The rows of its glass turn against each other.
        let way = if row.is_multiple_of(2) { 1.0 } else { -1.0 };
        Spins::Each(WHEEL_TURNS * way * (1.0 + 0.25 * row as f32))
    };
    add(
        scene,
        gold,
        &on,
        Vec::new(),
        spins(0),
        has::WHEELS,
        Shines::Not,
    );
    for row in 0..frames::ROWS.len() {
        let mesh = |lead: bool| move |fine: u32| frames::row(row, lead, fine);
        let leads = made(&mesh(true), lead, &on, "nest-wheel-lead");
        add(
            scene,
            leads,
            &on,
            Vec::new(),
            spins(row),
            has::WHEELS,
            Shines::Not,
        );
        let glass = made(&mesh(false), jewel, &on, "nest-wheel-glass");
        let hues = (0..WHEELS)
            .map(|k| 0.2 * row as f32 + k as f32 / 3.0)
            .collect();
        add(
            scene,
            glass,
            &on,
            hues,
            spins(row),
            has::WHEELS,
            Shines::Glass,
        );
    }
    // What winds round the way in the end, in all colours.
    let first = flocks.len();
    let mut winds = Vec::new();
    let mut add = |scene: &mut Scene, mesh, on: &[Mat4], hues: Vec<f32>, needs, shines| {
        let node = scene.add_instanced_mesh(mesh);
        flocks.push(Flock {
            node,
            on: on.to_vec(),
            tones: vec![[1.0; 3]; hues.len() * FRAMES],
            hues,
            steps: 1,
            spins: Spins::Not,
            needs,
            winds: None,
            later: 0.0,
            large: false,
            hot: 1.0,
            shines,
        });
    };
    add(
        scene,
        wire(frames::LEFT),
        &one,
        Vec::new(),
        has::RIBBONS,
        Shines::Not,
    );
    winds.push(((0.41, ROUND), 0.0, false, 1, 1.0));
    // Large panes only have the colour of their own light, or they look painted, and are of a calmer glass, or they look
    // like wood.
    let mut clear = stuff
        .glass
        .with_emissive_map(crate::assets::register(scene, &glass::rolled()));
    (clear.color, clear.roughness) = ([0.12; 3], 0.28);
    // What is nearest is drawn last, as one sees through all of it while it fades.
    for n in [1, 2, 0] {
        let ribbons = RIBBONS[n];
        let on: Vec<Mat4> = ribbons.places().collect();
        let hues: Vec<f32> = (0..on.len())
            .map(|i| {
                let (ribbon, pane) = (i / PANES, i % PANES);
                // From one frame to the next the colours go on as those of the frames do.
                0.5 * n as f32 + ribbon as f32 / ribbons.count as f32
                    - 0.115 * pane as f32 / PANES as f32
            })
            .collect();
        for (of, stuff, shines) in [
            (Ribbon::Lead, gilt, Shines::Not),
            (Ribbon::Glass, clear, Shines::Glass),
            (Ribbon::Tube, light, Shines::Tubes),
        ] {
            let hues = if shines == Shines::Not {
                Vec::new()
            } else {
                hues.clone()
            };
            let mesh = made(&|fine| ribbons.mesh(of, fine), stuff, &on, "nest-ribbons");
            let needs = match (of, n) {
                // The outer layer only has any where there is nothing else.
                (Ribbon::Tube, 1) => has::LIGHT,
                (Ribbon::Tube, 2) => has::LIGHT | has::FINE,
                (Ribbon::Tube, _) => has::LIGHT | has::RIBBONS,
                (_, 2) => has::FINE,
                _ => has::RIBBONS,
            };
            add(scene, mesh, &on, hues, needs, shines);
            winds.push((
                (ribbons.twist, ribbons.round),
                LATER[n],
                of == Ribbon::Glass,
                PANES,
                HOT[n],
            ));
        }
        if n < 2 {
            let (on, along): (Vec<Mat4>, Vec<f32>) = ribbons.beads().unzip();
            let hues = (along.iter().enumerate())
                .map(|(i, far)| 0.5 * n as f32 + 0.3 + i as f32 / on.len() as f32 - 0.115 * far)
                .collect();
            let beads = shaped(&drop, SMALL_DROP, jewel, &on, "nest-beads");
            add(scene, beads, &on, hues, has::LIGHT, Shines::Glass);
            winds.push(((ribbons.twist, ribbons.round), 0.0, false, STRUNG, 1.6));
        }
    }
    for (flock, (winds, later, large, steps, hot)) in flocks[first..].iter_mut().zip(winds) {
        (flock.winds, flock.later, flock.large) = (Some(winds), later, large);
        (flock.steps, flock.hot) = (steps, hot);
    }
    flocks
}
