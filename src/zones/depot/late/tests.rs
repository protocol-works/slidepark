//! The last evening, played with the room's real walls and weights: in the right order, in every
//! wrong one, and by somebody who throws everything away.

use relic::physics::PhysicsWorld;

use super::state::{BOOMBOX, BOOTH, Call, HANDS, Head, LIFT};
use super::*;
use crate::assets::Assets;
use crate::hud_state::Chapter;
use crate::interact::film::Story;
use crate::interact::runtime::{Walker, ZoneRuntime};
use crate::player::collision_world;

/// The room as the game has it, without its light. The player stands where a test puts them.
struct Room {
    game: Gameplay,
    walkers: PhysicsWorld,
    now: ZoneRuntime,
    late: Shared<Late>,
    chapter: Chapter,
    feet: Vec3,
    /// Whether the player is in the room, and not still on a ride to it.
    here: bool,
    dt: f32,
}

/// The room and its machine, before anything is lit.
fn raise() -> (Zone, Shared<Late>) {
    let mut assets = Assets::new().with_max_texels(Some(8));
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "depot",
    };
    let mut zone = super::super::build(&mut ctx).expect("the depot builds");
    let furnish = zone.puzzle.take().expect("it has a puzzle");
    let game = furnish(&mut zone.scene);
    let machine = (game.film.as_ref()).and_then(|film| film.machine.clone());
    assert!(machine.is_some());
    zone.gameplay = game;
    let late = LATEST
        .with(|latest| latest.borrow().clone())
        .expect("joined");
    (zone, late)
}

thread_local! {
    /// The machine of the room that this test built last.
    pub(super) static LATEST: std::cell::RefCell<Option<Shared<Late>>> = const {
        std::cell::RefCell::new(None)
    };
}

impl Room {
    fn new() -> Self {
        let (zone, late) = raise();
        let mut walkers = collision_world(&zone.colliders);
        let now = ZoneRuntime::new(&zone.gameplay, &mut walkers);
        let mut room = Self {
            game: zone.gameplay,
            walkers,
            now,
            late,
            chapter: Chapter::Late,
            feet: Vec3::new(-0.3, 0.0, 5.0),
            here: true,
            dt: 1.0 / 60.0,
        };
        room.run(0.2);
        room
    }

    fn tick(&mut self) {
        let walker = Walker {
            feet: self.feet,
            velocity: Vec3::ZERO,
        };
        let eyes = (self.here).then_some((walker, self.feet + Vec3::Y * 1.62, Vec3::NEG_Z));
        let story = Story {
            chapter: self.chapter,
            ..Story::default()
        };
        self.now.roll(self.dt, &self.game, eyes, 0b11, story);
        self.now
            .step(self.dt, &self.game, self.here.then_some(walker));
        self.now.attend(self.dt, &self.game, &mut self.walkers);
        (self.now).carry_walker(&self.game, &mut self.walkers, self.feet);
        let hand = self.feet + Vec3::new(0.0, 1.24, -0.5);
        for state in &mut self.now.items {
            if state.is_held() {
                state.pose.position = hand;
            }
        }
    }

    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds / self.dt).round() as u32 {
            self.tick();
        }
    }

    fn show(&mut self, year: Year) {
        self.now.show_year(&self.game, year);
        self.run(0.1);
    }

    fn there(&self, item: usize) -> bool {
        self.now.there(item)
    }

    /// Takes `item` in the year it is in.
    fn take(&mut self, item: usize) {
        self.now
            .pick_up(item)
            .unwrap_or_else(|| panic!("{item} is not to be had: {:?}", self.now.items[item].place));
        self.tick();
    }

    fn throw(&mut self, item: usize, from: Vec3, velocity: Vec3) {
        let pose = Pose3::new(from, Quat::IDENTITY);
        (self.now).release(&self.game, item, pose, velocity, Vec3::ZERO);
        self.tick();
    }

    /// Hands `item` to `who`.
    fn hand(&mut self, item: usize, who: usize) -> bool {
        let cradle = (0..HANDS)
            .find(|cradle| state::hands_of(*cradle) == who)
            .expect("they are in reach");
        let took = self.now.cradle(&self.game, cradle, item);
        self.tick();
        took
    }

    fn night(&self) -> state::Night {
        *self.late.borrow().night().expect("it is the last lap").0
    }

    fn way(&self) -> Option<bool> {
        self.now.way()
    }

    /// From today: takes `item` there, and hands it to `who` in 1988.
    fn bring(&mut self, item: usize, who: usize) {
        self.show(Year::Today);
        self.take(item);
        self.show(Year::Then);
        assert!(self.hand(item, who), "{who} does not take {item}");
        self.run(1.0);
    }

    /// Throws the sunglasses up to the lifeguard.
    fn throw_up(&mut self) {
        self.show(Year::Today);
        self.take(SHADES);
        self.show(Year::Then);
        let seat = self.night().queue.all[LIFEGUARD].head();
        let from = seat + Vec3::new(-2.6, -1.4, 0.0);
        let t = 0.6;
        let speed = (seat - from) / t + Vec3::Y * (0.5 * 9.81 * t);
        self.throw(SHADES, from, speed);
        self.run(1.2);
    }

    /// Takes the board in 1936 and hangs it on the nose in 1988.
    fn name_it(&mut self) {
        self.show(Year::Film);
        self.take(SKY);
        self.show(Year::Then);
        assert!(self.now.cradle(&self.game, BRACKET, SKY));
        self.run(0.5);
    }
}

#[test]
fn the_evening_goes_the_way_it_should() {
    let mut room = Room::new();
    assert!(room.there(PHONES) && room.there(SHADES) && room.there(CAP));
    assert_eq!(room.way(), Some(false), "the gate is shut again");
    room.bring(PHONES, LISTENER);
    assert!(matches!(room.night().heads[0], Head::Worn(_)));
    room.throw_up();
    assert!(matches!(room.night().heads[1], Head::Worn(_)), "caught");
    assert_eq!(room.night().call, Call::Waits, "nobody opens without a cap");
    room.bring(CAP, CONDUCTOR);
    room.run(2.0);
    assert!(matches!(room.night().call, Call::Boards(_)));
    assert_eq!(room.way(), Some(false), "it has nowhere to go yet");
    room.name_it();
    room.run(40.0);
    let night = room.night();
    assert!(matches!(night.call, Call::Rises(_)), "{:?}", night.call);
    assert!((night.lift() - LIFT).abs() < 1e-4);
    assert_eq!(room.way(), Some(true));
    // Only in 1988 is there a tram to get into.
    room.show(Year::Today);
    assert_eq!(room.way(), Some(false));
    room.show(Year::Then);
    assert_eq!(room.way(), Some(true));
}

#[test]
fn any_order_does_even_the_board_first() {
    let mut room = Room::new();
    room.name_it();
    room.bring(CAP, CONDUCTOR);
    room.run(2.0);
    assert_eq!(room.night().call, Call::Waits);
    room.throw_up();
    room.bring(PHONES, LISTENER);
    room.run(45.0);
    assert_eq!(room.way(), Some(true), "{:?}", room.night().call);
}

#[test]
fn a_wrong_guest_tries_it_on_and_holds_it_out() {
    let mut room = Room::new();
    for who in [queue::FIRST, queue::DANCER, CAST - 1, CONDUCTOR] {
        room.show(Year::Today);
        if !room.there(PHONES) {
            room.show(Year::Then);
        }
        room.take(PHONES);
        room.show(Year::Then);
        assert!(room.hand(PHONES, who));
        room.run(1.0);
        assert!(matches!(room.night().heads[0], Head::Tried { who: by, .. } if by == who));
        room.run(6.0);
        assert_eq!(room.night().heads[0], Head::Offered { who });
        let state = &room.now.items[PHONES];
        assert!(state.lies(), "it is to be had again: {:?}", state.place);
        let near = state
            .pose
            .position
            .distance(room.night().queue.all[who].palm());
        assert!(near < 0.35, "{near} m from the hand of {who}");
        assert!(state.pose.position.y > 0.8, "it hangs in the air");
    }
    room.take(PHONES);
    assert!(room.hand(PHONES, LISTENER));
    room.run(0.5);
    assert!(matches!(room.night().heads[0], Head::Worn(_)));
}

#[test]
fn whatever_is_thrown_away_or_left_in_the_wrong_year_comes_back() {
    for item in [PHONES, SHADES, CAP, SKY] {
        for left_in in [Year::Today, Year::Film, Year::Then] {
            let mut room = Room::new();
            room.show(home_year(item));
            room.take(item);
            room.show(left_in);
            // Into the farthest corner, where nobody looks.
            let away = Vec3::new(-5.0, 1.4, -16.0);
            room.throw(item, away, Vec3::new(-1.0, 1.0, -1.0));
            let mut found = false;
            for _ in 0..30 {
                for year in [Year::Today, Year::Film, Year::Then] {
                    room.show(year);
                    room.run(2.5);
                }
                room.show(home_year(item));
                let there = room.there(item);
                let off = room.now.items[item].pose.position.distance(home(item));
                if there && off < 0.2 {
                    found = true;
                    break;
                }
            }
            assert!(found, "{item} left in {left_in:?} is gone for good");
        }
    }
}

#[test]
fn the_board_hangs_on_its_string_until_somebody_takes_it() {
    let mut room = Room::new();
    let hangs = |room: &Room| {
        let film = room.now.film.as_ref().expect("a film set");
        film.holds(crate::interact::spec::Trigger::Flag(state::flags::HANGS))
    };
    room.show(Year::Film);
    // It does not drift away from it either.
    room.run(6.0);
    let board = &room.now.items[SKY];
    assert!(hangs(&room), "{:?} at {:?}", board.place, board.pose);
    room.take(SKY);
    room.run(0.2);
    assert!(!hangs(&room));
}

#[test]
fn the_shelf_holds_what_is_on_it_for_somebody_who_was_here_before() {
    let mut room = Room::new();
    room.chapter = Chapter::default();
    room.run(1.0);
    assert!(!room.there(PHONES) && !room.there(SHADES));
    // The room begins the evening while they are on the slide to it.
    room.chapter = Chapter::Late;
    room.here = false;
    room.run(3.0);
    room.here = true;
    room.run(3.0);
    for item in [PHONES, SHADES, CAP] {
        let off = room.now.items[item].pose.position.distance(home(item));
        assert!(room.there(item) && off < 0.1, "{item} is {off} m off");
    }
    // Once round all the years, and it still lies there.
    for year in [Year::Film, Year::Then, Year::Today] {
        room.show(year);
        room.run(1.0);
    }
    let off = room.now.items[PHONES].pose.position.distance(home(PHONES));
    assert!(off < 0.1, "{off} m");
}

#[test]
fn a_ball_does_not_stay_in_the_pit() {
    let mut room = Room::new();
    room.show(Year::Then);
    room.take(BALL);
    room.throw(BALL, Vec3::new(3.2, -0.9, 0.0), Vec3::ZERO);
    room.run(2.0);
    assert!(room.now.items[BALL].pose.position.y < -0.4);
    room.run(8.0);
    let off = room.now.items[BALL].pose.position.distance(home(BALL));
    assert!(off < 0.3, "{off} m from where it belongs");
}

#[test]
fn the_ball_comes_back_and_the_third_time_it_stays_in_the_air() {
    let mut room = Room::new();
    room.show(Year::Then);
    let mut hands = Vec::new();
    for _ in 0..3 {
        // From wherever it is, at the middle of the queue.
        let who = room.night().queue.all[7];
        let from = who.head() + Vec3::new(-1.8, -0.2, 0.0);
        room.take(BALL);
        room.throw(BALL, from, Vec3::new(5.0, 1.6, 0.0));
        let mut long = 0.0;
        for _ in 0..(40.0 / room.dt) as u32 {
            room.tick();
            if room.night().ball.flies().is_some() {
                long += room.dt;
            } else if long > 0.0 {
                break;
            }
        }
        assert!(long > 0.5, "nobody got a hand to it");
        let at = room.now.items[BALL].pose.position;
        assert!(room.now.items[BALL].lies());
        assert!(at.distance(room.feet) < 14.0);
        hands.push(long);
        room.run(3.0);
    }
    assert!(hands[2] > hands[0] * 1.8, "a rally at last: {hands:?}");
}

#[test]
fn the_music_plays_and_the_second_time_somebody_spins() {
    let mut room = Room::new();
    assert!(!room.now.has_toy(BOOMBOX), "it is not there today");
    room.show(Year::Then);
    assert!(room.now.has_toy(BOOMBOX) && room.now.has_toy(BOOTH));
    let toys = 0;
    room.now.play(&room.game, toys + BOOMBOX);
    room.run(2.0);
    assert!(room.night().music.plays() && !room.night().music.spins());
    room.now.play(&room.game, toys + BOOMBOX);
    room.run(2.0);
    assert!(room.night().queue.all[queue::DANCER].toppled() > 0.9);
    room.run(40.0);
    assert!(!room.night().music.plays());
    assert!(room.night().queue.all[queue::DANCER].toppled() < 0.01);
}

#[test]
fn the_booth_takes_four_pictures_of_nobody() {
    let mut room = Room::new();
    room.show(Year::Then);
    assert!(!room.there(STRIP));
    room.now.play(&room.game, BOOTH);
    room.run(12.0);
    assert!(room.there(STRIP));
    room.take(STRIP);
    // It can be kept, and taken along.
    room.show(Year::Today);
    assert!(room.now.items[STRIP].is_held());
}

#[test]
fn after_a_while_the_conductor_points_at_where_the_cap_hangs() {
    use crate::zones::guests::Act;
    let mut room = Room::new();
    room.show(Year::Then);
    let lamp = lost::homes()[2].position;
    let mut points = |seconds: f32| {
        (0..(seconds * 4.0) as u32).any(|_| {
            room.run(0.25);
            room.night().queue.all[CONDUCTOR].manner.doing() == Act::Point(lamp)
        })
    };
    assert!(!points(40.0), "nobody is helped who has only just come");
    assert!(points(30.0));
}

#[test]
fn the_strip_shows_what_was_in_hand_and_becomes_a_ticket() {
    use super::play::Paper;
    let mut room = Room::new();
    room.take(PHONES);
    room.show(Year::Then);
    room.now.play(&room.game, BOOTH);
    room.run(12.0);
    assert_eq!(room.night().strip.shows, 1, "the headphones are in it");
    room.throw(PHONES, room.feet + Vec3::Y, Vec3::ZERO);
    room.take(STRIP);
    room.run(1.0);
    let Paper::Eyed(_, pose) = room.night().strip.paper else {
        panic!("nobody looks at it: {:?}", room.night().strip);
    };
    let eye = room.feet + Vec3::Y * 1.62;
    assert!(pose.position.distance(eye) < 0.5, "{pose:?}");
    room.run(3.0);
    assert_eq!(room.night().strip.paper, Paper::Kept);
    room.feet = room.night().queue.all[CONDUCTOR].manner.feet() + Vec3::new(-1.2, 0.0, 0.4);
    room.run(3.0);
    assert_eq!(room.night().strip.paper, Paper::Punched);
    assert!(room.now.items[STRIP].is_held(), "it is only punched, not kept");
}

#[test]
fn before_the_last_lap_nothing_of_it_is_there() {
    let mut room = Room::new();
    room.run(1.0);
    room.chapter = Chapter::Park;
    room.run(0.5);
    for year in [Year::Today, Year::Then] {
        room.show(year);
        for item in state::NEW {
            assert!(!room.there(item), "{item} in {year:?}");
        }
        // What the first lap left lying about is there in both, as it always was.
        assert!((0..OLD).all(|item| room.there(item)), "{year:?}");
    }
    assert!(room.now.way().is_none());
    assert!(!room.now.has_toy(BOOMBOX));
}

#[test]
fn nobody_walks_through_anybody_or_jumps() {
    let mut queue = Queue::default();
    let dt = 1.0 / 60.0;
    let mut last = queue;
    for tick in 0..(50.0 / dt) as u32 {
        if tick == 60 {
            queue.board();
        }
        if tick >= 60 {
            queue.walk_to_the_nose();
        }
        queue.step(dt, 0.0, None, 0.0);
        for who in 0..CAST {
            let (now, was) = (queue.all[who].head(), last.all[who].head());
            assert!(now.distance(was) < 5.0 * dt, "{who} jumps at {tick}");
        }
        last = queue;
    }
    assert!(queue.aboard());
    for a in queue::FIRST..CAST {
        for b in a + 1..CAST {
            let off = queue.all[a]
                .manner
                .feet()
                .distance(queue.all[b].manner.feet());
            assert!(off > 0.5, "{a} sits on {b}: {off} m");
        }
    }
}

/// Writes pictures of the evening as the car leaves to `out/dusk`, at draft light: `SHOTS` names those that are
/// wanted, or all. `cargo test dusk -- --ignored`
#[test]
#[ignore = "writes pictures"]
fn dusk() {
    use crate::game::{Game, shot_camera};
    use crate::input::Input;
    use crate::quality::{QualityPreset, Rendering, TemporalAa};
    use crate::render::Headless;
    use crate::route::Later;
    use crate::world::{LoadOptions, World};
    use crate::zone::Shot;
    let options = LoadOptions {
        only_zone: crate::world::zone_index("depot"),
        ..LoadOptions::default()
    };
    let world = World::load(&options).expect("the depot loads");
    let depot = options.only_zone.expect("there is a depot");
    let mut game = Game::start_in_zone(world, depot)
        .expect("it starts there")
        .at_later(Later::Late(0));
    let still = Input::default();
    for tick in 0..260 {
        let put_on = Input {
            goggles: tick == 60 || tick == 140,
            ..Input::default()
        };
        game.step(1.0 / 60.0, &put_on);
        game.prepare_frame();
    }
    let late = LATEST.with(|latest| latest.borrow().clone()).expect("joined");
    let show = Shot::new;
    let eye = 1.62;
    let shots = [
        show("aisle", path::FROM, Vec3::new(-0.4, 2.9, -20.0)),
        show("nose", Vec3::new(0.4, eye, -2.6), Vec3::new(2.6, 2.3, -12.0)),
        show("empty-track", Vec3::new(-1.2, eye, -8.0), Vec3::new(-3.4, 2.6, -20.0)),
        show("side", Vec3::new(-1.0, eye, -10.4), Vec3::new(3.2, 1.5, -9.0)),
        show("back", Vec3::new(-1.0, eye, -15.5), Vec3::new(2.4, 3.0, 4.0)),
        show("long", Vec3::new(-0.2, eye, 5.5), Vec3::new(0.0, 3.4, -20.0)),
        show("windows", Vec3::new(0.8, eye, -2.0), Vec3::new(-7.0, 3.6, -9.0)),
    ];
    let wanted = std::env::var("SHOTS").unwrap_or_default();
    let rendering = Rendering::of(QualityPreset::High, TemporalAa::Native);
    let mut headless = Headless::new(1600, 900, rendering).expect("a GPU");
    let out = std::path::Path::new("out/dusk");
    let mut take = |game: &mut Game, second: u32| {
        for shot in &shots {
            let name = format!("{}-{second:02}", shot.name);
            let any = wanted.split(',').any(|part| name.starts_with(part));
            if !wanted.is_empty() && !any {
                continue;
            }
            let mut view = game.view(headless.aspect()).expect("a view");
            view.camera = shot_camera(shot, headless.aspect());
            (headless.capture_to(&view, &out.join(format!("{name}.png")))).expect("written");
            let stats = headless.stats();
            println!("{name}: {} draws, {} tris", stats.draw_calls, stats.triangles);
        }
    };
    take(&mut game, 0);
    if let Late::Tonight { night, .. } = &mut *late.borrow_mut() {
        night.go_now();
    }
    for second in 1..=26_u32 {
        for _ in 0..60 {
            game.step(1.0 / 60.0, &still);
            game.prepare_frame();
        }
        if matches!(second, 4 | 7 | 10 | 13 | 18 | 26) {
            take(&mut game, second);
        }
    }
    // How long a frame takes back down the shed with everything open, drawn as a window draws it.
    if std::env::var_os("PACE").is_none() {
        return;
    }
    for (name, shot) in shots.iter().map(|shot| (shot.name, shot)) {
        let mut millis = Vec::new();
        for batch in 0..70 {
            let watch = crate::clock::Stopwatch::start();
            for _ in 0..4 {
                game.step(1.0 / 60.0, &still);
                game.prepare_frame();
                let mut view = game.view(headless.aspect()).expect("a view");
                view.camera = shot_camera(shot, headless.aspect());
                headless.draw_live(&view);
            }
            headless.finish();
            if batch >= 10 {
                millis.push(watch.seconds() * 1000.0 / 4.0);
            }
        }
        millis.sort_by(f64::total_cmp);
        let [quick, half, slow] = [millis[6], millis[30], millis[57]];
        println!("{name}: {half:.1} ms a frame, one in ten under {quick:.1}, one in 20 over {slow:.1}");
    }
}
