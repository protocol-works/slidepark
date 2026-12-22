use relic::physics::PhysicsWorld;

use super::state::{Story, Taker, Unlike};
use super::*;

use crate::interact::runtime::{Place, Walker, ZoneRuntime};
use crate::interact::spec::{Gameplay, Item, Nature, Water};
use crate::player::collision_world;

mod falls;
mod years;

const DT: f32 = 1.0 / 60.0;
const BALL: usize = 0;
const BAG: usize = 1;
const MOON: usize = 2;

/// A machine that does what a test tells it to.
#[derive(Default)]
struct Told {
    acts: Option<Acts>,
    seen: Vec<(bool, u8)>,
}

impl Machine for Told {
    fn reset(&mut self) {
        self.seen.clear();
    }

    fn restore(&mut self, done: u8, story: Story) {
        self.seen
            .push((true, done | story.reels << 4 | story.lit << 6));
    }

    fn step(&mut self, _dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.seen.push((facts.warm(0), facts.done));
        if let Some(told) = self.acts.take() {
            *acts = told;
        }
    }
}

fn thing(name: &'static str, home: Vec3, nature: Nature) -> Item {
    Item {
        name,
        parts: Vec::new(),
        half: Vec3::splat(0.15),
        home: Pose3::new(home, Quat::IDENTITY),
        mass: 1.0,
        hold: Quat::IDENTITY,
        nature,
    }
}

/// A floor with a ball of today, a sandbag of 1936 hanging in the air, and a moon to be had for a
/// ball.
fn stage() -> (Gameplay, PhysicsWorld, Shared<Told>) {
    let told = Shared::new(Told::default());
    let set = FilmSet {
        things: vec![
            Thing::today(2.0),
            Thing::prop(1.0),
            Thing::prop(1.0).waiting(),
        ],
        spots: vec![Spot {
            name: "rope",
            focus: Vec3::new(5.0, 1.0, 0.0),
            radius: 0.3,
            glow: 1.0,
            step: Some(0),
            parts: Vec::new(),
        }],
        swaps: vec![Swap {
            name: "moon",
            wants: "",
            alike: vec![BALL],
            gives: MOON,
            centre: Vec3::new(0.0, 8.0, -12.0),
            radius: 1.0,
            size: 1.0,
            reach: 30.0,
            step: None,
        }],
        cradles: vec![Cradle {
            name: "dish",
            verb: "Put in",
            year: Year::Film,
            accepts: vec![BALL, MOON],
            wrong: "",
            rest: Pose3::new(Vec3::new(-4.0, 1.0, 0.0), Quat::IDENTITY),
            focus: Vec3::new(-4.0, 1.0, 0.0),
            radius: 0.4,
        }],
        barriers: vec![Collider::cuboid(
            Vec3::new(0.0, 1.0, 9.0),
            Vec3::new(2.0, 2.0, 0.4),
        )],
        decks: vec![Deck {
            solids: vec![Collider::cuboid(
                Vec3::new(10.0, 0.4, 0.0),
                Vec3::new(2.0, 0.2, 2.0),
            )],
        }],
        machine: Some(run_by(&told)),
        ..FilmSet::default()
    };
    let gameplay = Gameplay {
        items: vec![
            thing("ball", Vec3::new(0.0, 0.15, 0.0), Nature::BALL),
            thing("sandbag", Vec3::new(5.0, 3.0, 5.0), Nature::PLAIN),
            thing("moon", Vec3::new(0.0, 0.15, 3.0), Nature::PLAIN),
        ],
        film: Some(set),
        ..Gameplay::default()
    };
    let walkers = collision_world(&[Collider::floor(0.0, 0.0, 30.0, 30.0, 0.0)]);
    (gameplay, walkers, told)
}

fn run(rt: &mut ZoneRuntime, gameplay: &Gameplay, seconds: f32, dt: f32) {
    for _ in 0..(seconds / dt).round() as u32 {
        rt.roll(dt, gameplay, None, 0, Story::default());
        rt.step(dt, gameplay, None);
    }
}

fn at(rt: &ZoneRuntime, item: usize) -> Vec3 {
    rt.items[item].pose.position
}

fn let_go(rt: &mut ZoneRuntime, gameplay: &Gameplay, item: usize, at: Vec3) {
    let pose = Pose3::new(at, Quat::IDENTITY);
    rt.release(gameplay, item, pose, Vec3::ZERO, Vec3::ZERO);
}

#[test]
fn only_what_is_held_crosses_the_years() {
    let (gameplay, mut walkers, _) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    assert!(rt.there(BALL) && !rt.there(BAG) && !rt.there(MOON));
    rt.show_film(&gameplay, true);
    assert!(!rt.there(BALL), "it was left behind in the present");
    assert!(rt.there(BAG));
    rt.show_film(&gameplay, false);
    rt.pick_up(BALL).expect("it is there again");
    rt.show_film(&gameplay, true);
    assert!(rt.there(BALL));
    let_go(&mut rt, &gameplay, BALL, Vec3::new(1.0, 0.15, 1.0));
    rt.show_film(&gameplay, false);
    assert!(!rt.there(BALL), "it was left behind in the film");
    assert!(rt.pick_up(BALL).is_none(), "and no hand reaches it");
    rt.show_film(&gameplay, true);
    assert_eq!(at(&rt, BALL), Vec3::new(1.0, 0.15, 1.0));
}

#[test]
fn a_grey_thing_hangs_in_the_air_until_colour_comes_near() {
    let (gameplay, mut walkers, _) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(BALL);
    rt.show_film(&gameplay, true);
    rt.pick_up(BAG);
    let_go(&mut rt, &gameplay, BAG, Vec3::new(5.0, 2.0, 5.0));
    let_go(&mut rt, &gameplay, BALL, Vec3::new(-6.0, 0.15, -6.0));
    run(&mut rt, &gameplay, 30.0, DT);
    let hangs = at(&rt, BAG).y;
    assert!((0.8..1.6).contains(&hangs), "hangs at {hangs}");
    rt.pick_up(BALL);
    let_go(&mut rt, &gameplay, BALL, Vec3::new(5.4, 0.15, 5.0));
    run(&mut rt, &gameplay, 3.0, DT);
    let lies = at(&rt, BAG).y;
    assert!(
        lies < 0.45,
        "it has its weight back and still hangs at {lies}"
    );
}

#[test]
fn a_grey_thing_makes_way_for_whoever_walks_into_it() {
    let (gameplay, mut walkers, _) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.show_film(&gameplay, true);
    rt.pick_up(BAG);
    let_go(&mut rt, &gameplay, BAG, Vec3::new(5.0, 1.2, 5.0));
    let mut walker = Walker {
        feet: Vec3::new(5.0, 0.0, 6.5),
        velocity: Vec3::new(0.0, 0.0, -1.6),
    };
    for _ in 0..120 {
        walker.feet += walker.velocity * DT;
        rt.roll(DT, &gameplay, None, 0, Story::default());
        rt.step(DT, &gameplay, Some(walker));
    }
    let gone = at(&rt, BAG).z;
    assert!(
        gone < walker.feet.z,
        "it hangs at {gone}, in the way of one at {}",
        walker.feet.z
    );
}

#[test]
fn colour_is_given_and_taken_and_today_gives_it_back() {
    let (gameplay, mut walkers, _) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(BALL);
    assert_eq!(rt.pass_colour(BALL, Taker::Item(BAG)), None, "not today");
    rt.show_film(&gameplay, true);
    assert_eq!(rt.pass_colour(BALL, Taker::Item(BAG)), Some(true));
    let film = rt.film.as_ref().expect("a film set");
    assert!(film.tints[BAG].colour && !film.tints[BALL].colour);
    assert_eq!(
        rt.pass_colour(BALL, Taker::Spot(0)),
        None,
        "it has none left"
    );
    assert_eq!(rt.pass_colour(BALL, Taker::Item(BAG)), Some(false), "back");
    assert_eq!(rt.pass_colour(BALL, Taker::Spot(0)), Some(true));
    run(&mut rt, &gameplay, 1.0, DT);
    assert!(rt.film.as_ref().is_some_and(|film| film.warm(0)));
    rt.show_film(&gameplay, false);
    rt.show_film(&gameplay, true);
    let film = rt.film.as_ref().expect("a film set");
    assert!(film.tints[BALL].colour, "today is full of colour");
    assert!(film.given(0), "and what was given stays given");
}

#[test]
fn lookalikes_change_places_and_back() {
    let (gameplay, mut walkers, _) = stage();
    let set = gameplay.film.as_ref().expect("a film set");
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(BALL);
    rt.show_film(&gameplay, true);
    let unlike = |rt: &ZoneRuntime, held| rt.film.as_ref().and_then(|f| f.unlike(set, 0, held));
    assert_eq!(unlike(&rt, BALL), Some(Unlike::Colour));
    assert_eq!(unlike(&rt, BAG), Some(Unlike::Shape));
    assert_eq!(rt.swap(&gameplay, 0, BALL), None);
    rt.pass_colour(BALL, Taker::Spot(0));
    assert_eq!(rt.swap(&gameplay, 0, BALL), Some(MOON));
    assert!(rt.items[MOON].is_held() && matches!(rt.items[BALL].place, Place::Away));
    assert_eq!(rt.swap(&gameplay, 0, MOON), Some(BALL));
    assert!(rt.items[BALL].is_held() && matches!(rt.items[MOON].place, Place::Away));
}

#[test]
fn a_moon_thrown_out_of_the_world_can_be_found_again() {
    let (gameplay, mut walkers, _) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(BALL);
    rt.show_film(&gameplay, true);
    rt.pass_colour(BALL, Taker::Spot(0));
    rt.swap(&gameplay, 0, BALL).expect("they are alike");
    let_go(&mut rt, &gameplay, MOON, Vec3::new(60.0, -50.0, 0.0));
    run(&mut rt, &gameplay, 1.0, DT);
    assert!(rt.there(MOON), "or neither the moon nor the ball is left");
    assert!(at(&rt, MOON).distance(gameplay.items[MOON].home.position) < 1.5);
    assert!(rt.pick_up(MOON).is_some());
}

#[test]
fn a_cradle_keeps_a_thing_until_it_is_taken() {
    let (gameplay, mut walkers, _) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(BALL);
    assert!(
        !rt.cradle(&gameplay, 0, BALL),
        "it stands in the other year"
    );
    rt.show_film(&gameplay, true);
    assert!(rt.cradle(&gameplay, 0, BALL));
    run(&mut rt, &gameplay, 1.0, DT);
    assert!(at(&rt, BALL).distance(Vec3::new(-4.0, 1.0, 0.0)) < 1e-3);
    assert!(rt.pick_up(BALL).is_some());
    assert!(rt.film.as_ref().is_some_and(|f| f.cradled(0).is_none()));
}

#[test]
fn a_floor_that_moves_takes_along_who_stands_on_it() {
    let (gameplay, mut walkers, told) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    let mut acts = Acts::default();
    acts.decks[0] = Vec3::new(0.0, 0.3, 0.1);
    told.borrow_mut().acts = Some(acts);
    rt.roll(DT, &gameplay, None, 0, Story::default());
    let on = Vec3::new(10.0, 0.5, 0.0);
    assert_eq!(
        rt.carry_walker(&gameplay, &mut walkers, on),
        Vec3::new(0.0, 0.3, 0.1)
    );
    let beside = rt.carry_walker(&gameplay, &mut walkers, Vec3::new(3.0, 0.0, 0.0));
    assert_eq!(beside, Vec3::ZERO);
}

#[test]
fn a_wall_goes_and_comes_and_everything_is_cleared_away() {
    let (gameplay, mut walkers, told) = stage();
    let before = walkers.bodies().count();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    let shut = walkers.bodies().count();
    let mut acts = Acts::default();
    acts.barrier(0, true);
    told.borrow_mut().acts = Some(acts);
    rt.roll(DT, &gameplay, None, 0, Story::default());
    rt.carry_walker(&gameplay, &mut walkers, Vec3::ZERO);
    assert_eq!(walkers.bodies().count(), shut - 1);
    rt.retire(&mut walkers);
    assert_eq!(walkers.bodies().count(), before);
}

#[test]
fn painted_water_is_wet_only_where_there_is_colour() {
    let (mut gameplay, mut walkers, _) = stage();
    gameplay.waters = vec![Water {
        min: Vec3::new(-12.0, 0.0, -12.0),
        max: Vec3::new(12.0, 1.2, 12.0),
        flipped: false,
        follows: None,
    }];
    if let Some(set) = &mut gameplay.film {
        set.painted = vec![0];
    }
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(BALL);
    let_go(&mut rt, &gameplay, BALL, Vec3::new(0.0, 0.4, 0.0));
    run(&mut rt, &gameplay, 4.0, DT);
    assert!(at(&rt, BALL).y < 0.4, "today the tank is dry");
    rt.pick_up(BALL);
    rt.show_film(&gameplay, true);
    let_go(&mut rt, &gameplay, BALL, Vec3::new(0.0, 1.3, 0.0));
    run(&mut rt, &gameplay, 4.0, DT);
    let floats = at(&rt, BALL).y;
    assert!(
        floats > 0.9,
        "its own colour makes the water real: {floats}"
    );
}

#[test]
fn a_room_that_was_unloaded_is_as_it_was_left() {
    let (gameplay, mut walkers, told) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    let story = Story {
        reels: 2,
        lit: 1,
        ..Story::default()
    };
    rt.restore_film(&gameplay, 0b1, story);
    assert!(rt.film.as_ref().is_some_and(|film| film.given(0)));
    assert_eq!(told.borrow().seen, [(true, 0b110_0001)]);
}

#[test]
fn the_nearest_colour_is_drawn_first_and_never_more_than_fits() {
    let (gameplay, mut walkers, told) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    // Nothing is left behind whose place would show.
    rt.pick_up(BALL);
    rt.show_film(&gameplay, true);
    rt.items[BALL].place = Place::Away;
    let leaks = (0..20)
        .map(|i| Leak::new(Vec3::X * (30.0 - i as f32), 1.0))
        .collect();
    told.borrow_mut().acts = Some(Acts {
        leaks,
        ..Acts::default()
    });
    rt.roll(DT, &gameplay, None, 0, Story::default());
    rt.roll(DT, &gameplay, None, 0, Story::default());
    // What a machine shines lasts a tick; what it did in this one is drawn in the next.
    let film = rt.film.as_ref().expect("a film set");
    let (patches, count) = film.patches(Vec3::ZERO);
    assert_eq!(count, MOST_LEAKS);
    assert!(patches.windows(2).all(|p| p[0].at.x <= p[1].at.x));
    assert_eq!(patches[0].at.x, 11.0);
}

#[test]
fn the_same_film_runs_the_same_way_every_time() {
    let play = |dt: f32| {
        let (gameplay, mut walkers, _) = stage();
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        rt.pick_up(BALL);
        rt.show_film(&gameplay, true);
        rt.pick_up(BAG);
        let_go(&mut rt, &gameplay, BAG, Vec3::new(5.0, 2.0, 5.0));
        rt.release(
            &gameplay,
            BALL,
            Pose3::new(Vec3::new(0.0, 1.0, 0.0), Quat::IDENTITY),
            Vec3::new(3.0, 2.0, 3.0),
            Vec3::ZERO,
        );
        run(&mut rt, &gameplay, 8.0, dt);
        (at(&rt, BALL), at(&rt, BAG))
    };
    assert_eq!(play(DT), play(DT));
    // A headset runs twice as fast: things end up in much the same place.
    let (slow, fast) = (play(DT), play(DT * 0.5));
    assert!((slow.1.y - fast.1.y).abs() < 0.3, "{slow:?} {fast:?}");
}

#[test]
fn a_patch_is_full_in_the_middle_and_fades_to_its_edge() {
    let leak = Leak::new(Vec3::ZERO, 2.0);
    assert_eq!(leak.colour_at(Vec3::X * 2.0 * SHARP * 0.99), 1.0);
    assert_eq!(leak.colour_at(Vec3::X * 2.0), 0.0);
    let mid = leak.colour_at(Vec3::X * (1.0 + SHARP));
    assert!((mid - 0.5).abs() < 1e-3);
    // The engine draws the very same edge.
    let drawn = FilmPatch::new(Vec3::ZERO, 2.0).with_softness(1.0 - SHARP);
    for step in 0..20 {
        let point = Vec3::X * (step as f32 * 0.12);
        assert!((leak.colour_at(point) - drawn.weight_at(point)).abs() < 1e-3);
    }
}

/// Whoever stands in a room is told to its machine.
#[test]
fn a_machine_knows_how_long_nothing_has_happened() {
    let (gameplay, mut walkers, _) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    let walker = Walker {
        feet: Vec3::ZERO,
        velocity: Vec3::ZERO,
    };
    let here = Some((walker, Vec3::Y * 1.6, Vec3::NEG_Z));
    for _ in 0..90 {
        rt.roll(DT, &gameplay, here, 0, Story::default());
    }
    let film = rt.film.as_ref().expect("a film set");
    assert!((film.stuck() - 1.5).abs() < 0.05);
    rt.roll(DT, &gameplay, here, 1, Story::default());
    assert_eq!(rt.film.as_ref().map(FilmState::stuck), Some(0.0));
}

#[test]
fn what_belongs_to_today_is_tidied_away_to_today() {
    let (gameplay, mut walkers, told) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(BALL);
    rt.show_film(&gameplay, true);
    rt.pass_colour(BALL, Taker::Spot(0));
    let_go(&mut rt, &gameplay, BALL, Vec3::new(3.0, 1.0, 3.0));
    // Somebody comes back with the goggles on, and the room puts it where it was.
    told.borrow_mut().acts = Some(Acts {
        drives: vec![(BALL, Drive::Away), (BALL, Drive::Home)],
        ..Acts::default()
    });
    run(&mut rt, &gameplay, 0.5, DT);
    assert!(!rt.there(BALL), "it is not from 1936");
    rt.show_film(&gameplay, false);
    run(&mut rt, &gameplay, 0.5, DT);
    assert!(rt.there(BALL));
    assert!(at(&rt, BALL).distance(gameplay.items[BALL].home.position) < 0.1);
    let film = rt.film.as_ref().expect("a film set");
    assert!(film.tints[BALL].colour, "and it has its colour");
}

#[test]
fn what_has_given_its_colour_away_stays_grey_next_to_it() {
    let (gameplay, mut walkers, _) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(BALL);
    rt.show_film(&gameplay, true);
    rt.pass_colour(BALL, Taker::Spot(0));
    // Next to the rope, which has it now.
    let_go(&mut rt, &gameplay, BALL, Vec3::new(5.0, 1.0, 0.2));
    run(&mut rt, &gameplay, 2.0, DT);
    let film = rt.film.as_ref().expect("a film set");
    let ball = at(&rt, BALL);
    assert!(film.colour_at(ball) > 0.5, "there is colour all round it");
    assert!(!film.real(BALL, ball) && ball.y > 0.5, "it weighs nothing");
    let (patches, count) = film.patches(Vec3::new(5.0, 1.6, 3.0));
    let grey: Vec<_> = patches[..count]
        .iter()
        .filter(|p| p.strength < 0.0)
        .collect();
    assert_eq!(grey.len(), 1);
    assert!(grey[0].at.distance(ball) < 0.01 && grey[0].strength < -0.99);
    // A prop of 1936 next to colour is in colour, as ever.
    assert!(film.real(BAG, Vec3::new(5.0, 1.0, 0.0)));
}

#[test]
fn what_is_held_up_covers_its_double_and_then_they_change_places() {
    use crate::interact::carry::{Grip, HoldView};
    use crate::interact::filming::{Cover, cover};
    let (gameplay, mut walkers, _) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    let swap = gameplay.film.as_ref().expect("a film set").swaps[0].centre;
    let half = gameplay.items[BALL].half;
    let eye = Vec3::new(0.0, 1.65, 0.0);
    let looking = |at: Vec3| {
        let dir = (at - eye).normalize();
        HoldView {
            eye,
            dir,
            yaw: (-dir.x).atan2(-dir.z),
            velocity: Vec3::ZERO,
            stance: Quat::IDENTITY,
        }
    };
    let view = looking(swap);
    let up = |rt: &ZoneRuntime, view: &HoldView, t| cover(rt, &gameplay, (0, BALL), half, view, t);
    rt.pick_up(BALL);
    assert_eq!(up(&rt, &view, 0.0), Cover::Lowered, "there is no film on");
    rt.show_film(&gameplay, true);
    assert_eq!(up(&rt, &view, 0.0), Cover::Lowered, "its colour shows");
    rt.pass_colour(BALL, Taker::Spot(0));

    let mut grip = Grip::take(Pose3::new(Vec3::new(0.42, 1.25, -0.98), Quat::IDENTITY));
    let mut t = 0.0;
    while let Cover::Rises(at, out) = up(&rt, &view, t) {
        assert_eq!(at, swap);
        grip.cover(DT, &view, (at, out), 0.15, Quat::IDENTITY, rt.props());
        t += DT;
    }
    assert_eq!(up(&rt, &view, t), Cover::Covers);
    assert!((0.4..0.8).contains(&t), "it took {t} s");
    let (near, far) = (grip.pose().position - eye, swap - eye);
    let edge = |to: Vec3, radius: f32| (radius / to.length()).asin();
    let hides = edge(near, 0.15) - near.angle_between(far) - edge(far, 1.0);
    assert!(hides > 0.0, "the moon looks out by {} rad", -hides);

    // Right in front of something large one may look at its edge: it is offered there, so it works.
    let near = |up: f32| HoldView {
        eye: swap + Vec3::Z * 1.2,
        ..looking(eye + Vec3::new(0.0, up, -1.0))
    };
    assert_ne!(up(&rt, &near(0.95), 0.2), Cover::Lowered);
    assert_eq!(up(&rt, &near(2.0), 0.2), Cover::Lowered);

    // Whoever turns away has thought better of it.
    let away = looking(eye + Vec3::new(3.0, 0.0, 1.0));
    assert_eq!(up(&rt, &away, 0.2), Cover::Lowered);
}

/// What lies in today shows through in 1936, until it is brought along; and that is only to be seen.
#[test]
fn the_place_of_a_thing_of_today_shows_in_1936() {
    let (gameplay, mut walkers, _) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    let places = |rt: &ZoneRuntime| -> Vec<(usize, Vec3)> {
        (rt.film.iter())
            .flat_map(|film| film.traces.places())
            .collect()
    };
    run(&mut rt, &gameplay, 1.0, DT);
    let lies = at(&rt, BALL);
    assert!(places(&rt).is_empty(), "today it lies there itself");
    rt.show_film(&gameplay, true);
    run(&mut rt, &gameplay, 2.0, DT);
    assert_eq!(places(&rt), [(BALL, lies)]);
    let film = rt.film.as_ref().expect("a film set");
    let (patches, count) = film.patches(Vec3::new(0.0, 1.6, 4.0));
    assert!(patches[..count].iter().any(|patch| patch.at == lies));
    assert_eq!(film.colour_at(lies), 0.0, "and nothing gets real by it");
    let mut seen = 0;
    for _ in 0..204 {
        run(&mut rt, &gameplay, DT, DT);
        let film = rt.film.as_ref().expect("a film set");
        seen += u32::from(film.traces.flickers(BALL));
        assert!(!film.traces.flickers(BAG));
        assert!(!rt.there(BALL), "it is no more than a picture");
    }
    assert!((192..202).contains(&seen), "seen in {seen} of 204 frames");
    rt.show_film(&gameplay, false);
    rt.pick_up(BALL).expect("it is there");
    rt.show_film(&gameplay, true);
    run(&mut rt, &gameplay, 1.0, DT);
    assert!(places(&rt).is_empty(), "it has come along");
}

/// Whoever gave the wrong thing's colour away can still make the right one grey.
#[test]
fn what_has_its_colour_takes_another_one_too() {
    let (gameplay, mut walkers, _) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(BALL);
    rt.show_film(&gameplay, true);
    assert_eq!(rt.pass_colour(BALL, Taker::Spot(0)), Some(true));
    rt.show_film(&gameplay, false);
    rt.show_film(&gameplay, true);
    assert!(rt.film.as_ref().is_some_and(|film| film.has_colour(BALL)));
    assert_eq!(rt.pass_colour(BALL, Taker::Spot(0)), Some(true));
    let film = rt.film.as_ref().expect("a film set");
    assert!(film.given(0) && !film.has_colour(BALL));
}

/// A place for a thing says what it wants, and in which year.
#[test]
fn a_cradle_says_what_is_missing() {
    let (gameplay, ..) = stage();
    let set = gameplay.film.as_ref().expect("a film set");
    let mut dish = set.cradles[0].clone();
    assert_eq!(dish.refusal(true, Year::Film), None);
    assert_eq!(dish.refusal(false, Year::Film), None, "it takes no notice");
    dish.wrong = "It wants a ball";
    assert!(dish.takes(BALL) && !dish.takes(BAG));
    assert_eq!(dish.refusal(false, Year::Film), Some("It wants a ball"));
    assert_eq!(dish.refusal(true, Year::Today), Some("Only in 1936"));
}
