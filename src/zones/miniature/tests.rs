//! The room by itself: its rules without its pictures.

use super::*;
use crate::bake::BakeQuality;
use crate::interact::film::state::Story;
use crate::interact::runtime::{Walker, ZoneRuntime};
use crate::interact::spec::{Gameplay, Pose3};
use crate::world::{LoadOptions, World};
use crate::zones::MINIATURE;
use loose::{BALL, CAN, GLOBE, JUG, REEL, WHEEL};
use state::{HOOK, PROJECTOR, STEP_BALL, STEP_COLOUR, STEP_REEL, STEP_THREAD, STEP_TREE};

mod dead_ends;
mod second_look;

const DT: f32 = 1.0 / 60.0;

fn faces(mesh: &MeshData) -> usize {
    mesh.indices.len() / 3
}

/// The model hangs in the scene twice, so it has to be light.
#[test]
fn the_model_is_light() {
    let track = park::Track::new();
    let mut all = 0;
    let mut count = |name: &str, faces: usize, times: usize| {
        println!("{name:>10} {faces:>7} x {times}");
        all += faces * times;
    };
    for (kind, mesh) in park::build(&track, true) {
        count(&format!("{kind:?}"), faces(&mesh), 1);
    }
    for (kind, mesh) in movers::tram() {
        count(&format!("tram {kind:?}"), faces(&mesh), 1);
    }
    count("ground", faces(&ground::mesh()), 1);
    count("fallen", faces(&movers::fallen()), 1);
    for kind in [0, 1] {
        let trees = movers::grove(&track, kind).len();
        count("sponge", faces(&movers::sponge(kind)), trees);
    }
    for colour in 0..3 {
        let flowers = movers::meadow(&track, colour).len();
        // Coarse ones on the table, fine ones outside: together as many as two of the middle.
        let [small, large] =
            [false, true].map(|fine| faces(&movers::flower(small::Swatch::Red, fine)));
        count("flower", (small + large) / 2, flowers);
    }
    let shell = loft::build();
    for (name, part) in [
        ("boards", shell.boards),
        ("plaster", shell.plaster),
        ("beams", shell.beams),
        ("frame", shell.frame),
        ("slates", shell.slates),
    ] {
        count(name, faces(&part.mesh()), 1);
    }
    println!("{all} triangles");
    assert!(all < 200_000, "{all} triangles");
}

/// What wears a light of its own is the table's ground and all that stands on it for good, and of the
/// set outside nothing.
#[test]
fn the_model_on_the_table_is_baked_by_itself() {
    let rig = Rig::new();
    let scene = &rig.world.zones[MINIATURE]
        .as_ref()
        .expect("loaded")
        .zone
        .scene;
    let model = board::model(scene);
    let name = |node: &NodeId| scene.graph().node(*node).expect("there").name.as_str();
    let named = |which: &str| model.wears.iter().filter(|n| name(n) == which).count();
    assert_eq!((named("ground"), named("edge")), (1, 1));
    assert!(named("park") > 3, "{}", named("park"));
    assert_eq!(model.stands.len(), 2, "both kinds of tree");
    let (painted, [least, most]) = model.painted.expect("something is painted");
    let mesh = scene.meshes().iter().find(|m| m.node == painted);
    let Geometry::Custom(mesh) = &mesh.expect("there").geometry else {
        panic!("the painted parts are one mesh");
    };
    let dark = |v: &&Vertex| Vec2::from(v.uv).clamp(least, most) == Vec2::from(v.uv);
    assert!(mesh.vertices.iter().filter(dark).count() > 20, "openings");
    let on_the_sheet = |v: &Vertex| v.uv.iter().all(|x| (0.0..=1.0).contains(x));
    assert!(
        mesh.vertices.iter().all(on_the_sheet),
        "a sheet of swatches"
    );
    for node in &model.wears {
        let bounds = scene.node_world_aabb(*node).expect("a mesh");
        assert!(
            (bounds.max - bounds.min).max_element() < 4.0,
            "{}",
            name(node)
        );
    }
}

/// The room as the game runs it, without anybody in front of the screen.
struct Rig {
    world: World,
    rt: ZoneRuntime,
    done: u8,
    feet: Vec3,
    look: Vec3,
    cues: Vec<&'static str>,
    /// What was said, in order.
    toasts: Vec<&'static str>,
}

impl Rig {
    fn new() -> Self {
        let mut world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(MINIATURE),
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("the loft builds");
        let loaded = world.zones[MINIATURE].as_mut().expect("loaded");
        let rt = ZoneRuntime::new(&loaded.zone.gameplay, &mut loaded.physics);
        Self {
            world,
            rt,
            done: 0,
            feet: Vec3::new(0.0, 0.0, 2.4),
            look: Vec3::NEG_Z,
            cues: Vec::new(),
            toasts: Vec::new(),
        }
    }

    /// As it is at the start, with the steps in `done` behind it.
    fn restart(&mut self, done: u8) {
        let loaded = self.world.zones[MINIATURE].as_mut().expect("loaded");
        self.rt = ZoneRuntime::new(&loaded.zone.gameplay, &mut loaded.physics);
        self.done = done;
        self.rt
            .restore_film(&loaded.zone.gameplay, done, Story::default());
        self.cues.clear();
        self.toasts.clear();
        self.year(true);
    }

    fn with<R>(&mut self, act: impl FnOnce(&mut ZoneRuntime, &Gameplay) -> R) -> R {
        let zone = &self.world.zone(MINIATURE).expect("loaded").zone;
        act(&mut self.rt, &zone.gameplay)
    }

    fn year(&mut self, film: bool) {
        self.with(|rt, gameplay| rt.show_film(gameplay, film));
    }

    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds / DT).round() as u32 {
            let walker = Walker {
                feet: self.feet,
                velocity: Vec3::ZERO,
            };
            let seen = (walker, self.feet + Vec3::Y * 1.65, self.look);
            let done = self.done;
            self.with(|rt, gameplay| {
                rt.roll(DT, gameplay, Some(seen), done, Story::default());
                rt.step(DT, gameplay, Some(walker));
            });
            let acts = &self.rt.film.as_ref().expect("two years").acts;
            self.done |= acts.steps;
            self.cues.extend(acts.cues.iter().map(|cue| cue.name));
            self.toasts.extend(acts.toast);
        }
    }

    fn at(&self, item: usize) -> Vec3 {
        self.rt.items[item].pose.position
    }

    /// Takes `item`, carries it to `to` and lets go of it with a throw.
    fn throw(&mut self, item: usize, to: Vec3, speed: Vec3) -> bool {
        if self.rt.pick_up(item).is_none() {
            return false;
        }
        self.drop(item, to, speed);
        true
    }

    /// Lets go of `item`, which is in the hand, at `to`.
    fn drop(&mut self, item: usize, to: Vec3, speed: Vec3) {
        self.rt.items[item].pose.position = to;
        self.run(0.1);
        self.with(|rt, gameplay| {
            let at = Pose3::new(to, Quat::IDENTITY);
            rt.release(gameplay, item, at, speed, Vec3::ZERO);
        });
    }

    /// Turns the handwheel on, tooth by tooth, until it stands at `to` of its round.
    fn turn(&mut self, to: f32) {
        for _ in 0..state::CYCLE as u32 {
            let now = self.rt.toys[state::TOY_WHEEL].turns();
            if (now - to).rem_euclid(state::CYCLE) < 0.5 {
                return;
            }
            self.with(|rt, gameplay| rt.play(gameplay, state::TOY_WHEEL));
            self.run(0.08);
        }
    }

    /// The objective, where the room itself says it.
    fn says(&self) -> Option<&'static str> {
        (self.rt.film.as_ref()).and_then(|film| film.acts.objective)
    }

    /// Whether the way out can be taken, by the game and by what stands in it.
    fn way(&self) -> (Option<bool>, bool) {
        let acts = &self.rt.film.as_ref().expect("two years").acts;
        (acts.way, acts.open & (1 << state::WALL_MOUTH) != 0)
    }

    fn is(&self, step: usize) -> bool {
        self.done & (1 << step) != 0
    }

    /// Whether a hand gets hold of `item` where it is: over a floor one can stand on.
    fn within_reach(&self, item: usize) -> bool {
        let at = self.at(item);
        let loft = at.x.abs() < 4.6 && (-3.0..3.6).contains(&at.z);
        loft && (-0.05..2.3).contains(&at.y)
    }
}

/// The whole puzzle with the hands of a player, and what is heard on the way.
#[test]
fn the_puzzle_goes_from_the_ball_to_the_mouth() {
    let mut rig = Rig::new();
    assert!(rig.rt.pick_up(BALL).is_some());
    rig.year(true);
    rig.run(0.5);
    assert!(!rig.is(STEP_BALL));
    rig.drop(BALL, Vec3::new(-0.2, 1.4, 0.1), Vec3::ZERO);
    rig.run(3.0);
    assert!(rig.is(STEP_BALL), "the ball lies at {}", rig.at(BALL));
    assert!(rig.cues.contains(&"giant-thud"));
    assert!(!rig.is(STEP_TREE));
    free_the_tram(&mut rig);
    rig.run(20.0);
    for (item, name) in [(WHEEL, "wheel"), (CAN, "can")] {
        assert!(rig.rt.there(item), "the {name} was not handed in");
        assert!(rig.within_reach(item), "the {name} is at {}", rig.at(item));
    }
    assert!(rig.rt.pick_up(WHEEL).is_some());
    let reel = rig.with(|rt, gameplay| {
        let set = gameplay.film.as_ref()?;
        rt.film.as_mut()?.swap(set, 0, WHEEL, &mut rt.items)
    });
    assert_eq!(reel, Some(REEL));
    rig.done |= 1 << STEP_REEL;
    rig.run(0.5);
    // Let go of anywhere, it goes to the projector and waits there.
    rig.drop(REEL, Vec3::new(-2.6, 1.2, -1.8), Vec3::ZERO);
    rig.run(9.0);
    let off = rig.at(REEL).distance(projector::SPINDLE);
    assert!(off < 1.4, "the reel stays {off} m from the projector");
    assert!(rig.rt.pick_up(REEL).is_some());
    assert!(rig.with(|rt, gameplay| rt.cradle(gameplay, PROJECTOR, REEL)));
    rig.run(3.0);
    assert!(rig.is(STEP_THREAD));
    assert_eq!(rig.way(), (Some(false), false), "it is open without colour");
    pour(&mut rig);
    rig.run(12.0);
    assert!(rig.is(STEP_COLOUR));
    assert!(rig.cues.contains(&"mouth-opens"));
    assert!(rig.way().1, "the way out stays shut");
}

/// Takes the can, lets a drop fall, and hangs it over the model.
fn pour(rig: &mut Rig) {
    rig.feet = Vec3::new(-0.1, 0.0, -1.7);
    assert!(rig.rt.pick_up(CAN).is_some());
    rig.rt.items[CAN].pose.position = Vec3::new(-0.3, 1.45, -0.7);
    rig.run(4.0);
    assert!(rig.cues.contains(&"drop-falls"), "no drop fell off the can");
    assert!(rig.with(|rt, gameplay| rt.cradle(gameplay, HOOK, CAN)));
}

/// Who pours the colour first has a coloured room with one grey picture, and is told what it wants.
#[test]
fn colour_first_leaves_the_picture_grey_and_says_why() {
    let mut rig = Rig::new();
    rig.restart(1 << STEP_BALL | 1 << STEP_TREE);
    rig.run(4.0);
    pour(&mut rig);
    rig.run(14.0);
    assert!(rig.is(STEP_COLOUR));
    assert_eq!(
        rig.way(),
        (Some(false), false),
        "it opened without its reel"
    );
    assert!(rig.says().is_some_and(|text| text.contains("tiny cinema")));
    rig.done |= 1 << STEP_REEL;
    assert!(rig.rt.pick_up(WHEEL).is_some(), "the wheel is gone");
    let reel = rig.with(|rt, gameplay| {
        let set = gameplay.film.as_ref()?;
        rt.film.as_mut()?.swap(set, 0, WHEEL, &mut rt.items)
    });
    assert_eq!(reel, Some(REEL));
    rig.run(0.5);
    assert!(rig.says().is_some_and(|text| text.contains("projector")));
    assert!(rig.with(|rt, gameplay| rt.cradle(gameplay, PROJECTOR, REEL)));
    rig.run(8.0);
    assert!(
        rig.says().is_none() && rig.way().1,
        "the way out stays shut"
    );
}

/// Turns the wheel to and fro until the tree is out of the way, and puts the ball down once more
/// where that does not help. Returns how often it had to be.
fn free_the_tram(rig: &mut Rig) -> usize {
    let mut again = 0;
    for k in 0..40 {
        if rig.is(STEP_TREE) {
            return again;
        }
        // A quarter of the way round leans the table to one side, three quarters to the other.
        rig.turn(state::CYCLE * if k % 4 == 3 { 0.75 } else { 0.25 });
        rig.run(2.0);
        let off = rig.at(BALL).y < 0.6 || !rig.within_reach(BALL);
        if !rig.is(STEP_TREE) && (off || k % 8 == 7) {
            let over = Vec3::new(0.3, 1.4, 0.42);
            assert!(rig.throw(BALL, over, Vec3::ZERO), "the ball is lost");
            rig.run(1.0);
            again += 1;
        }
    }
    panic!("the tram is still stuck; the ball is at {}", rig.at(BALL));
}

/// From every other place on the model the handwheel alone brings the ball to the tree; behind the
/// buildings it stays, and can be had again.
#[test]
fn the_ball_frees_the_tram_from_anywhere() {
    let mut rig = Rig::new();
    let mut straight = 0;
    let mut hard = Vec::new();
    for x in [-1.3, -0.7, -0.1, 0.5, 1.2] {
        for z in [-0.9, -0.3, 0.1, 0.5] {
            rig.restart(1 << STEP_BALL);
            rig.year(false);
            assert!(rig.rt.pick_up(BALL).is_some());
            rig.year(true);
            rig.drop(BALL, Vec3::new(x, 1.45, z), Vec3::ZERO);
            rig.run(1.5);
            let from = rig.at(BALL);
            if free_the_tram(&mut rig) == 0 {
                straight += 1;
            } else {
                hard.push(format!("dropped at {x}, {z}, lay at {from:.2}"));
            }
        }
    }
    println!(
        "{straight} of 20 by the wheel alone; not {}",
        hard.join("; ")
    );
    assert!(straight >= 10, "{}", hard.join("\n"));
}

/// What rolls off the end of the table does not stop beside it in the air.
#[test]
fn a_ball_that_rolls_off_comes_down() {
    let mut rig = Rig::new();
    rig.restart(1 << STEP_BALL | 1 << STEP_TREE);
    for z in [-0.9, -0.3, 0.1, 0.3, 0.5] {
        rig.year(false);
        if rig.rt.pick_up(BALL).is_some() {
            rig.year(true);
            rig.turn(state::CYCLE * 0.25);
            rig.drop(BALL, Vec3::new(1.55, 1.3, z), Vec3::X * 0.4);
        } else {
            rig.year(true);
            assert!(rig.throw(BALL, Vec3::new(1.55, 1.3, z), Vec3::X * 0.4));
        }
        rig.run(4.0);
        let lies = rig.at(BALL);
        assert!(lies.y < 0.6, "let go at {z} it is at {lies}");
    }
}

/// Everything stays where it was put down in the first place, but what is grey: once it was touched
/// it hangs in the air over it.
#[test]
fn everything_lies_where_it_is_authored() {
    let mut rig = Rig::new();
    let homes = loose::homes();
    for film in [false, true] {
        rig.year(film);
        let there: Vec<usize> = (0..loose::COUNT).filter(|i| rig.rt.there(*i)).collect();
        assert!(there.len() >= 3, "{there:?} in the year {film}");
        for &index in &there {
            let from = rig.rt.pick_up(index).expect("it lies loose");
            rig.with(|rt, gameplay| rt.release(gameplay, index, from, Vec3::ZERO, Vec3::ZERO));
        }
        rig.run(3.0);
        for index in there {
            let off = rig.at(index).distance(homes[index].position);
            let far = if film { 0.7 } else { 0.11 };
            assert!(off < far, "item {index} went {off} m, to {}", rig.at(index));
        }
    }
}

/// Nothing one needs is ever lost, wherever it is thrown and from wherever.
#[test]
fn nothing_one_needs_is_ever_out_of_reach() {
    let mut rig = Rig::new();
    let stands = [
        Vec3::new(0.0, 1.5, 2.6),
        Vec3::new(-2.6, 1.5, 0.0),
        Vec3::new(2.6, 1.5, -0.6),
        Vec3::new(0.0, 1.5, -1.9),
    ];
    let mut lost = Vec::new();
    for item in [BALL, WHEEL, CAN, JUG, GLOBE] {
        for from in stands {
            for k in 0..8 {
                let done = if item == BALL { 0 } else { 0b0011 };
                rig.restart(done);
                if item == BALL {
                    rig.year(false);
                    assert!(rig.rt.pick_up(BALL).is_some());
                    rig.year(true);
                } else {
                    rig.run(4.0);
                }
                let way = Quat::from_rotation_y(k as f32 * 0.785) * Vec3::X;
                let speed = way * 7.0 + Vec3::Y * 2.5;
                if item == BALL {
                    rig.drop(BALL, from, speed);
                } else {
                    assert!(rig.throw(item, from, speed), "item {item} cannot be had");
                }
                rig.feet = from.with_y(0.0);
                rig.run(12.0);
                if !rig.within_reach(item) {
                    lost.push(format!("item {item} from {from} way {k}: {}", rig.at(item)));
                }
            }
        }
    }
    assert!(lost.is_empty(), "{}", lost.join("\n"));
}

/// Who comes back finds the room as it was left, in both years.
#[test]
fn a_room_that_is_done_stays_done() {
    let mut rig = Rig::new();
    let stage = |rig: &Rig| {
        let film = rig.rt.film.as_ref().expect("two years");
        (film.acts.way, film.acts.open)
    };
    rig.restart(0);
    rig.run(1.0);
    let shut = stage(&rig);
    for done in 0..32_u8 {
        // The tram is free only after the ball, everything else comes with the tram, and the
        // projector wants the reel first.
        let has = |step: usize| done & (1 << step) != 0;
        if has(STEP_TREE) && !has(STEP_BALL)
            || done > 0b0011 && !has(STEP_TREE)
            || has(STEP_THREAD) && !has(STEP_REEL)
        {
            continue;
        }
        rig.restart(done);
        rig.run(3.0);
        assert_eq!(rig.done, done, "nothing happens by itself");
        // The tram stands at the window until the can is poured, and then the way out opens.
        let changed = has(STEP_TREE) && !has(STEP_COLOUR) || done == 0b11111;
        assert_eq!(stage(&rig) != shut, changed, "after {done:05b}");
        if has(STEP_TREE) && !has(STEP_COLOUR) {
            assert!(rig.within_reach(CAN), "after {done:05b}: {}", rig.at(CAN));
        }
        if has(STEP_TREE) && !has(STEP_REEL) {
            assert!(rig.within_reach(WHEEL), "after {done:05b}");
        }
        if has(STEP_REEL) && !has(STEP_THREAD) {
            assert!(rig.within_reach(REEL), "after {done:05b}: {}", rig.at(REEL));
        }
        rig.year(false);
        rig.run(1.0);
        assert_eq!(rig.done, done);
        if done == 0b11111 {
            assert_ne!(stage(&rig).0, Some(false), "the way out is shut today");
        }
    }
}

/// After a while without a step the nearest guest points, and later the room shows how it goes.
#[test]
fn somebody_points_when_nothing_happens() {
    let mut rig = Rig::new();
    rig.restart(0);
    rig.run(50.0);
    rig.cues.clear();
    rig.run(85.0);
    assert!(rig.cues.contains(&"giant-thud"), "nothing was shown");
}

/// The loft stays grey, so the jug and the globe hang in the air there; both can still be had.
#[test]
fn the_jug_still_floods_the_valley_in_the_grey_loft() {
    let mut rig = Rig::new();
    rig.restart(0b11111);
    rig.run(30.0);
    for item in [JUG, GLOBE] {
        assert!(rig.within_reach(item), "item {item}: {}", rig.at(item));
    }
    assert!(rig.rt.pick_up(JUG).is_some());
    assert!(rig.with(|rt, gameplay| rt.cradle(gameplay, HOOK, JUG)));
    rig.run(4.0);
    assert!(rig.cues.contains(&"water-lands"), "the valley is dry");
}

/// The wheel looks like a reel and is none, and the can looks like nothing much: in the hand, both say
/// what they are good for.
#[test]
fn what_the_tram_brought_says_what_it_is_for() {
    let mut rig = Rig::new();
    rig.restart(1 << STEP_BALL | 1 << STEP_TREE);
    rig.run(4.0);
    assert!(rig.says().is_none());
    assert!(rig.rt.pick_up(WHEEL).is_some());
    rig.run(0.2);
    assert!(
        rig.says()
            .is_some_and(|text| text.contains("Only a cartwheel"))
    );
    assert!(!rig.with(|rt, gameplay| rt.cradle(gameplay, PROJECTOR, WHEEL)));
    let mut rig = Rig::new();
    rig.restart(1 << STEP_BALL | 1 << STEP_TREE);
    rig.run(4.0);
    assert!(rig.rt.pick_up(CAN).is_some());
    rig.run(0.2);
    assert!(
        rig.says()
            .is_some_and(|text| text.contains("full of colour"))
    );
    rig.run(20.0);
    assert!(
        rig.says()
            .is_some_and(|text| text.contains("Pour the can over"))
    );
}
