//! One tick on foot: what the hands do with what the player looks at, and what the HUD says to it.

use relic::prelude::*;

use super::aim::{Target, aim, prompt};
use super::carry::{self, Grip, Handle, Hands, HoldView};
use super::filming::{self, Cover};
use super::runtime::{Place, Walker, wheel_of};
use super::spec::Trigger;
use super::wheel::Rim;
use super::{Deed, Play, ZONE_NAMES, film, float};
use crate::hud_state::{Chapter, Phase, Prompt};
use crate::input::Input;
use crate::player::Player;
use crate::puzzle::Outcome;
use crate::world::World;

impl Play {
    /// One tick on foot in `zone`, after the player has moved. Returns what the player did that
    /// is the game's to act on.
    pub fn walk(
        &mut self,
        dt: f32,
        input: &Input,
        zone: usize,
        player: &Player,
        world: &mut World,
    ) -> Option<Deed> {
        self.hud.age_toasts(dt);
        let bar = self.bar(&world.zone(zone)?.zone.gameplay);
        let (Some(loaded), Some(Some(runtime))) = (
            world.zones.get_mut(zone).and_then(Option::as_mut),
            self.zones.get_mut(zone),
        ) else {
            return None;
        };
        let gameplay = &loaded.zone.gameplay;
        let waiting = gameplay.goggles.as_ref();
        let waiting = waiting.filter(|_| self.signals.waiting());
        let exits = &loaded.zone.exits;
        let route = self.signals.route;
        let leads = |exit: usize| route.opens(zone, exit);
        let walkers = &mut loaded.physics;
        let view = HoldView {
            eye: player.eye(),
            dir: player.look_dir(),
            yaw: player.yaw,
            velocity: player.velocity,
            stance: player.footing().stance,
        };
        let puzzle = self.session.puzzle(zone);
        if puzzle.solved(&gameplay.puzzle) {
            if bar.is_some() {
                runtime.shut(gameplay, walkers);
            } else if runtime.unlock(gameplay)
                && !self.signals.home
                && !gameplay.puzzle.solved_toast.is_empty()
            {
                // Not over the last card.
                self.hud.push_toast(gameplay.puzzle.solved_toast);
            }
        }
        let shut = runtime.film.as_ref().and_then(|film| film.acts.shut);
        let locked = bar.or(shut).unwrap_or(gameplay.puzzle.locked);
        let way = runtime.way();
        let solved = way.unwrap_or_else(|| self.session.can_ride(zone, &gameplay.puzzle))
            && bar.is_none()
            && !runtime.opening();
        // Hands in VR are not these, but what they hold is what the player has to use.
        let vr_hands = Self::vr_hands(self.vr_held, runtime);
        self.target = match self.hands {
            // A hand on a wheel stays on it: the head does not turn while it does.
            Hands::Using { what, .. } if wheel_of(gameplay, what).is_some() => what.into(),
            // Nothing else is in the way of a thing that is being held up.
            Hands::Covering { .. } => Target::None,
            _ => aim(
                &view,
                gameplay,
                runtime,
                vr_hands.as_ref().unwrap_or(&self.hands),
                walkers,
                exits,
                leads,
                waiting.is_some(),
                solved,
                |step| puzzle.is_done(step),
                |step| puzzle.blocked(&gameplay.puzzle, step).is_none(),
            ),
        };
        let mut found = false;
        // What letting go would do just now, for a hand that has nothing else before it.
        let sets = (runtime.film.as_ref())
            .and_then(|film| film.acts.sets)
            .filter(|_| matches!(self.target, Target::None | Target::Remark(_)));

        let mut ride = exits
            .iter()
            .enumerate()
            .position(|(index, exit)| solved && exit.triggered_by(player.feet) && leads(index))
            .or_else(|| {
                self.vr_exit_requested
                    .take()
                    .filter(|&index| solved && index < exits.len() && leads(index))
            });
        self.vr_exit_requested = None;
        let mut complete = None;
        let mut hands = self.hands;
        if input.drop || input.throw || ride.is_some() {
            hands = hands.lowered();
        }
        match &mut hands {
            Hands::Covering {
                item,
                grip,
                swap,
                t,
            } => {
                let (item, index) = (*item, *swap);
                *t += dt;
                let def = gameplay.items.get(item);
                let half = def.map_or(Vec3::splat(0.1), |def| def.half);
                match filming::cover(runtime, gameplay, (index, item), half, &view, *t) {
                    Cover::Rises(at, out) => {
                        let radius = carry::sweep_radius(half);
                        let hold = def.map_or(Quat::IDENTITY, |def| def.hold);
                        grip.cover(dt, &view, (at, out), radius, hold, runtime.props());
                        let seen = grip.seen(view.eye, radius, half, runtime.props());
                        if let Some(state) = runtime.items.get_mut(item) {
                            state.pose = grip.pose();
                            state.shown = Some(seen);
                        }
                    }
                    Cover::Covers => {
                        let target = Target::Swap(index);
                        let done = filming::work(runtime, gameplay, puzzle, target, item);
                        complete = done.step;
                        // The other one comes down into the hand from there.
                        let grip = *grip;
                        hands = match done.holds {
                            Some(Some(item)) => Hands::Carrying { item, grip },
                            _ => hands.lowered(),
                        };
                        runtime.call_out("lookalikes-cut", grip.pose().position, 0.8);
                    }
                    Cover::Lowered => hands = hands.lowered(),
                }
            }
            Hands::Carrying { item, grip } => {
                let item = *item;
                if let Some(def) = gameplay.items.get(item) {
                    let bulky = (gameplay.film.as_ref())
                        .filter(|_| def.nature.ball)
                        .map_or(0.0, |set| set.bulky);
                    let radius = carry::sweep_radius(def.half) + bulky;
                    grip.step(dt, &view, radius, def.hold, runtime.props());
                    let seen = grip.seen(view.eye, radius, def.half, runtime.props());
                    if let Some(state) = runtime.items.get_mut(item) {
                        state.pose = grip.pose();
                        state.shown = Some(seen);
                    }
                }
                let fits = |socket: usize| {
                    gameplay.sockets.get(socket).filter(|s| {
                        s.accepts.contains(&item)
                            && puzzle.blocked(&gameplay.puzzle, s.step).is_none()
                    })
                };
                let mut throw = input.throw;
                if input.interact {
                    match self.target {
                        Target::Socket(socket) => {
                            if let Some(def) = fits(socket) {
                                runtime.place(gameplay, item, socket, walkers);
                                complete = Some(def.step);
                                hands = Hands::Empty;
                            }
                        }
                        Target::Fixture(fixture) => {
                            if let Some(def) = gameplay.fixtures.get(fixture) {
                                if def.hold <= 0.0 {
                                    complete = Some(def.step);
                                } else {
                                    self.hud.push_toast("Your hands are full");
                                }
                            }
                        }
                        Target::Toy(toy) => {
                            // A large wheel takes one hand, and the other keeps what it has.
                            let one = (gameplay.film.as_ref()).is_some_and(|set| set.one_handed);
                            let def = (gameplay.toys.get(toy))
                                .filter(|toy| toy.runs_free() || (one && toy.wheel.is_some()));
                            if let Some(def) = def {
                                hands = Hands::Using {
                                    what: Handle::Toy(toy),
                                    rim: if def.runs_free() {
                                        Rim::on_flywheel()
                                    } else {
                                        Rim::on_dial()
                                    },
                                    turned: 0.0,
                                    keeps: Some((item, *grip)),
                                };
                            } else {
                                runtime.play(gameplay, toy);
                            }
                        }
                        Target::Goggles => found = true,
                        Target::Mark(_) => throw = true,
                        Target::Exit(exit) if solved => ride = Some(exit),
                        Target::Exit(_) => self.hud.push_toast(locked),
                        Target::Swap(swap) => {
                            match filming::mismatch(runtime, gameplay, puzzle, swap, item) {
                                Some(why) => self.hud.push_toast(why),
                                None => {
                                    let (grip, t) = (*grip, 0.0);
                                    runtime.call_out("held-up", grip.pose().position, 0.5);
                                    hands = Hands::Covering {
                                        item,
                                        grip,
                                        swap,
                                        t,
                                    };
                                }
                            }
                        }
                        Target::Item(_) | Target::Spot(_) | Target::Cradle(_) => {
                            let done = filming::work(runtime, gameplay, puzzle, self.target, item);
                            if let Some(why) = done.why {
                                self.hud.push_toast(why);
                            }
                            complete = done.step;
                            if done.holds == Some(None) {
                                hands = Hands::Empty;
                            }
                        }
                        Target::Remark(_) if sets.is_none() => {
                            if let Some(remark) = filming::remark(runtime, gameplay, self.target) {
                                self.hud.push_toast(remark.says);
                            }
                        }
                        // Putting it down has a key of its own.
                        Target::None | Target::Trace(_) | Target::Remark(_) => {}
                    }
                }
                let let_go = input.drop || throw || (input.interact && sets.is_some());
                if let Hands::Carrying { item, grip } = hands
                    && (let_go || ride.is_some())
                {
                    // Nothing comes along on a ride.
                    let throw = throw && ride.is_none();
                    let (mut linear, mut angular) = grip.release(&view, throw);
                    if let (true, Some(def)) = (throw, gameplay.items.get(item)) {
                        // A ring or a board leaves the hand spinning flat.
                        angular = float::spin(def, grip.pose().rotation).unwrap_or(angular);
                    }
                    if let (true, Target::Mark(mark)) = (throw, self.target)
                        && let (Some(mark), Some(def)) =
                            (gameplay.marks.get(mark), gameplay.items.get(item))
                    {
                        // Aimed at something: the arm finds the arc.
                        let from = grip.pose().position;
                        linear = float::lob(from, mark.centre, runtime.falls(item, def));
                    }
                    runtime.release(gameplay, item, grip.pose(), linear, angular);
                    hands = Hands::Empty;
                    // What is thrown shows by itself what comes of it.
                    let settles = gameplay.film.as_ref().is_some_and(|set| set.settles);
                    if !(self.told_weight || throw || settles || runtime.is_real(item)) {
                        self.told_weight = true;
                        self.hud.push_toast(filming::WEIGHTLESS);
                    }
                }
            }
            Hands::Using {
                what, rim, turned, ..
            } => {
                let what = *what;
                if !input.interact_held || self.target != what.into() {
                    match (what, wheel_of(gameplay, what)) {
                        // Hardly touched: a press.
                        (Handle::Toy(toy), Some(wheel)) if *turned < 0.2 * wheel.travel.abs() => {
                            runtime.settle(gameplay, toy, rim.speed());
                            runtime.play(gameplay, toy);
                        }
                        (Handle::Toy(toy), _) => runtime.settle(gameplay, toy, rim.speed()),
                        (Handle::Fixture(_), _) => {}
                    }
                    hands = hands.off();
                } else {
                    let drag = Vec2::new(-input.look_yaw, input.look_pitch);
                    let worked = runtime.work(dt, gameplay, what, rim, drag);
                    *turned += worked.turned.abs();
                    if let (true, Handle::Fixture(fixture)) = (worked.done, what) {
                        complete = gameplay.fixtures.get(fixture).map(|def| def.step);
                        hands = Hands::Spent;
                    }
                }
            }
            Hands::Spent => {
                if !input.interact_held {
                    hands = Hands::Empty;
                }
            }
            Hands::Empty => {
                if input.interact {
                    match self.target {
                        Target::Item(item) => {
                            if let Some(why) = runtime.withheld(gameplay, item, view.eye) {
                                self.hud.push_toast(why);
                            } else if let Some(from) = runtime.pick_up(item) {
                                hands = Hands::Carrying {
                                    item,
                                    grip: Grip::take(from),
                                };
                            }
                        }
                        Target::Socket(socket) => {
                            if let Some(def) = gameplay.sockets.get(socket) {
                                self.hud.push_toast(def.missing);
                            }
                        }
                        Target::Fixture(fixture) => {
                            if let Some(def) = gameplay.fixtures.get(fixture) {
                                if let Some(why) = puzzle.blocked(&gameplay.puzzle, def.step) {
                                    self.hud.push_toast(why);
                                } else if def.hold <= 0.0 {
                                    complete = Some(def.step);
                                } else {
                                    hands = Hands::Using {
                                        what: Handle::Fixture(fixture),
                                        rim: Rim::on_wheel(),
                                        turned: 0.0,
                                        keeps: None,
                                    };
                                }
                            }
                        }
                        Target::Toy(toy) => {
                            let def = gameplay.toys.get(toy).filter(|t| t.wheel.is_some());
                            if let Some(def) = def {
                                hands = Hands::Using {
                                    what: Handle::Toy(toy),
                                    rim: if def.runs_free() {
                                        Rim::on_flywheel()
                                    } else {
                                        Rim::on_dial()
                                    },
                                    turned: 0.0,
                                    keeps: None,
                                };
                            } else {
                                runtime.play(gameplay, toy);
                            }
                        }
                        Target::Goggles => found = true,
                        Target::Exit(exit) if solved => ride = Some(exit),
                        Target::Exit(_) => self.hud.push_toast(locked),
                        Target::None => {
                            if let Some(film) = &mut runtime.film {
                                film.wave();
                            }
                        }
                        Target::Mark(_)
                        | Target::Spot(_)
                        | Target::Cradle(_)
                        | Target::Swap(_)
                        | Target::Trace(_)
                        | Target::Remark(_) => {}
                    }
                }
            }
        }
        self.hands = hands;
        if let Some((fixture, progress)) = self.vr_holding {
            runtime.set_worked(gameplay, fixture, progress);
        }
        let held_handle = self
            .vr_holding
            .map(|(fixture, _)| Handle::Fixture(fixture))
            .or_else(|| self.hands.on());
        runtime.relax(dt, gameplay, held_handle);
        if let Some(film) = &mut runtime.film {
            film.work(match held_handle {
                Some(Handle::Fixture(index)) => Some(index),
                _ => None,
            });
        }
        runtime.pass(gameplay, walkers, self.signals.then, player.feet);

        let walker = Walker {
            feet: player.feet,
            velocity: player.velocity,
        };
        let eyes = Some((walker, view.eye, view.dir));
        runtime.roll(dt, gameplay, eyes, puzzle.mask(), self.signals.story);
        if (runtime.film.as_ref()).is_some_and(|film| film.acts.empties) {
            if self.hands.item().is_some() {
                self.hands = Hands::Empty;
            }
            // Hands in VR hold what these know nothing of.
            for state in runtime.items.iter_mut().filter(|state| state.is_held()) {
                state.place = Place::Driven;
            }
        }
        let (made, said) =
            (runtime.film.as_ref()).map_or((0, None), |film| (film.acts.steps, film.acts.toast));
        if let Some(old) = (runtime.film.as_ref()).and_then(|film| film.acts.unsays) {
            self.hud.drop_toast(old);
        }
        if let Some(said) = said {
            self.hud.push_toast(said);
        }
        let happened = runtime.step(dt, gameplay, Some(walker));
        let complete = complete
            .or_else(|| gameplay.marks.get(happened.struck?)?.step)
            .or_else(|| {
                // A combination is right once the last of it is let go, not in passing.
                let settled = self.hands.on().is_none() && !self.vr_holding_toy;
                settled.then(|| runtime.cracked(gameplay, |step| puzzle.is_done(step)))?
            });
        let made = (0..8).filter(|step| made & (1 << step) != 0);
        for step in complete.into_iter().chain(made) {
            match self.session.complete(zone, &gameplay.puzzle, step) {
                Outcome::Done { solved } => {
                    runtime.fire(gameplay, Trigger::Step(step));
                    if let Some(toast) = gameplay.puzzle.steps.get(step).map(|s| s.toast)
                        && !toast.is_empty()
                    {
                        self.hud.push_toast(toast);
                    }
                    if solved {
                        runtime.fire(gameplay, Trigger::Solved);
                        runtime.unlock(gameplay);
                        if !gameplay.puzzle.solved_toast.is_empty() {
                            self.hud.push_toast(gameplay.puzzle.solved_toast);
                        }
                    }
                }
                Outcome::Blocked(why) => self.hud.push_toast(why),
                Outcome::Nothing => {}
            }
        }
        runtime.attend(dt, gameplay, walkers);
        self.drift += runtime.carry_walker(gameplay, walkers, player.feet);
        self.drift += (runtime.film.as_ref()).map_or(Vec3::ZERO, |film| film.acts.carry);
        // The goggles take the lens, once; what it came in stays in the hand, and comes along.
        let searching = self.signals.story.chapter < Chapter::Summer;
        let lens = runtime.lens(gameplay).filter(|_| searching);

        // The HUD.
        let puzzle = self.session.puzzle(zone);
        let solved = puzzle.solved(&gameplay.puzzle);
        let patience = puzzle.patience(&gameplay.puzzle);
        let stuck = self.pondering.step(dt, zone, puzzle.count(), patience);
        let hands = vr_hands.as_ref().unwrap_or(&self.hands);
        let carried = hands.item();
        self.hud.phase = Phase::Playing;
        self.hud.zone_index = zone;
        self.hud.zone_name = if gameplay.display_name.is_empty() {
            ZONE_NAMES.get(zone).copied().unwrap_or(loaded.name)
        } else {
            gameplay.display_name
        };
        self.hud.objective = match waiting {
            Some(found) if solved => found.objective,
            _ => (runtime.film.as_ref())
                .and_then(|film| film.acts.objective)
                .unwrap_or_else(|| puzzle.objective(&gameplay.puzzle, stuck)),
        };
        let acts = runtime.film.as_ref().map(|film| &film.acts);
        self.hints.step(
            dt,
            acts.and_then(|acts| acts.hints),
            acts.is_some_and(|acts| acts.unoffered),
        );
        self.hud.hint = self.hints.line();
        self.hud.reticle = true;
        let then = self.signals.then;
        let gives =
            (runtime.film.as_ref().zip(carried)).is_some_and(|(film, held)| film.has_colour(held));
        let carried = carried.and_then(|i| gameplay.items.get(i));
        self.hud.carrying = carried.map(|i| gameplay.called(i.name, then));
        let open = way.unwrap_or(solved) && bar.is_none() && !runtime.opening();
        self.hud.prompt = prompt(
            self.target,
            gameplay,
            hands,
            gives,
            (runtime.film.as_ref()).map_or(film::Year::Today, |film| film.year()),
            open,
            locked,
            |step| puzzle.blocked(&gameplay.puzzle, step),
            |item| runtime.withheld(gameplay, item, view.eye),
            |fixture| runtime.worked(fixture),
            |target, held| match target {
                Target::Spot(spot) => filming::refusal(runtime, gameplay, puzzle, spot, held),
                Target::Swap(swap) => filming::mismatch(runtime, gameplay, puzzle, swap, held),
                _ => None,
            },
        );
        if let Some(remark) = filming::remark(runtime, gameplay, self.target)
            && (carried.is_none() || matches!(self.target, Target::Remark(_)))
        {
            self.hud.prompt = Some(remark.prompt());
        }
        if let (Some(verb), Some(item)) = (sets, carried) {
            self.hud.prompt = Some(Prompt {
                verb,
                object: item.name,
                available: true,
                ..Prompt::default()
            });
        }
        if let Some(prompt) = self.hud.prompt.as_mut().filter(|prompt| prompt.available) {
            prompt.reason = filming::about(runtime, self.target);
        }
        if let Some(prompt) = &mut self.hud.prompt {
            prompt.object = gameplay.called(prompt.object, then);
            let comes_in = gameplay.film.as_ref().and_then(|film| film.lens);
            if searching && comes_in.is_some_and(|item| self.target == Target::Item(item)) {
                prompt.object = "lens";
            }
        }
        if let Some(slot) = self.hud.puzzles.get_mut(zone) {
            slot.done = puzzle.count() as u8;
            slot.solved = solved;
        }
        if found || std::mem::take(&mut self.vr_found_goggles) {
            return Some(Deed::Goggles);
        }
        if lens.is_some() {
            return Some(Deed::Lens);
        }
        ride.map(Deed::Ride)
    }
}
