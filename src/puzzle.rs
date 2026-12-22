//! Puzzle logic: pure state, no engine types.
//!
//! Every zone has one small puzzle that unlocks its exit. A puzzle is a short list of steps
//! ([`StepDef`]); a step may need earlier steps first. The world reports what the player did
//! with [`PuzzleState::complete`], and the exit asks [`PuzzleState::solved`]. A [`Session`]
//! holds the state of every zone's puzzle for one play session.

/// Most steps a puzzle can have.
pub const MAX_STEPS: usize = 8;

/// One step of a puzzle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepDef {
    /// The objective line shown while this is the first step still open. It says what is the
    /// matter, not what to do about it: that is for the room to show.
    pub objective: &'static str,
    /// What to do about it, for a player who has been stuck for a while; `""` for nothing more.
    pub plainly: &'static str,
    /// Seconds without getting any further after which that is said.
    pub patience: u16,
    /// Bit mask of the steps that must be done before this one can be.
    pub needs: u8,
    /// Shown in the prompt when the step is tried too early ("The valve has no handwheel").
    pub blocked: &'static str,
    /// The message shown when the step is completed; `""` for none.
    pub toast: &'static str,
}

impl StepDef {
    /// A step with no prerequisites.
    pub const fn new(objective: &'static str) -> Self {
        Self {
            objective,
            plainly: "",
            patience: PATIENCE,
            needs: 0,
            blocked: "",
            toast: "",
        }
    }

    /// Requires the steps in `mask` first; trying earlier shows `blocked`.
    pub const fn after(mut self, mask: u8, blocked: &'static str) -> Self {
        self.needs = mask;
        self.blocked = blocked;
        self
    }

    /// Sets the plainer objective for whoever is stuck.
    pub const fn plainly(mut self, plainly: &'static str) -> Self {
        self.plainly = plainly;
        self
    }

    /// Whoever is stuck is told after so many `seconds` already.
    pub const fn within(mut self, seconds: u16) -> Self {
        self.patience = seconds;
        self
    }

    /// Sets the message shown on completion.
    pub const fn with_toast(mut self, toast: &'static str) -> Self {
        self.toast = toast;
        self
    }
}

/// The definition of one zone's puzzle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PuzzleDef {
    /// The steps; at most [`MAX_STEPS`].
    pub steps: Vec<StepDef>,
    /// Why the exit is closed, for the prompt at the exit ("The slide is dry").
    pub locked: &'static str,
    /// The objective once everything is done ("Ride the slide").
    pub solved_objective: &'static str,
    /// The message shown when the last step is completed.
    pub solved_toast: &'static str,
}

impl PuzzleDef {
    /// Number of steps, capped at [`MAX_STEPS`].
    pub fn len(&self) -> usize {
        self.steps.len().min(MAX_STEPS)
    }

    /// Whether there is nothing to do: the exit is open from the start.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Bit mask with every step set.
    fn full(&self) -> u8 {
        ((1u16 << self.len()) - 1) as u8
    }
}

/// What came of trying a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The step is now done. `solved` is true when it was the last one open.
    Done {
        /// The whole puzzle is solved by this step.
        solved: bool,
    },
    /// An earlier step is missing; the reason to show.
    Blocked(&'static str),
    /// The step was done before, or does not exist: nothing changed.
    Nothing,
}

/// The progress of one puzzle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PuzzleState {
    done: u8,
}

impl PuzzleState {
    /// Whether `step` is done.
    pub fn is_done(self, step: usize) -> bool {
        step < MAX_STEPS && self.done & (1 << step) != 0
    }

    /// Bit mask of the steps done.
    pub fn mask(self) -> u8 {
        self.done
    }

    /// Number of steps done.
    pub fn count(self) -> usize {
        self.done.count_ones() as usize
    }

    /// Whether every step of `def` is done. A puzzle without steps is solved.
    pub fn solved(self, def: &PuzzleDef) -> bool {
        self.done & def.full() == def.full()
    }

    /// Why `step` cannot be done yet, or `None` when it can (or is already done).
    pub fn blocked(self, def: &PuzzleDef, step: usize) -> Option<&'static str> {
        let s = def.steps.get(step).filter(|_| step < MAX_STEPS)?;
        (!self.is_done(step) && self.done & s.needs != s.needs).then_some(s.blocked)
    }

    /// Tries to complete `step`.
    pub fn complete(&mut self, def: &PuzzleDef, step: usize) -> Outcome {
        if step >= def.len() || self.is_done(step) {
            return Outcome::Nothing;
        }
        if let Some(reason) = self.blocked(def, step) {
            return Outcome::Blocked(reason);
        }
        self.done |= 1 << step;
        Outcome::Done {
            solved: self.solved(def),
        }
    }

    /// What there is to do next: the first open step whose prerequisites are met, else the first
    /// open one.
    fn next(self, def: &PuzzleDef) -> Option<&StepDef> {
        let open = |i: &usize| !self.is_done(*i);
        (0..def.len())
            .filter(open)
            .find(|i| self.blocked(def, *i).is_none())
            .or_else(|| (0..def.len()).find(open))
            .and_then(|i| def.steps.get(i))
    }

    /// The objective to show: that of the next step, else the solved objective. Whoever is `stuck`
    /// is told more plainly.
    pub fn objective(self, def: &PuzzleDef, stuck: bool) -> &'static str {
        self.next(def).map_or(def.solved_objective, |s| {
            if stuck && !s.plainly.is_empty() {
                s.plainly
            } else {
                s.objective
            }
        })
    }

    /// Seconds without getting any further after which the player counts as stuck.
    pub fn patience(self, def: &PuzzleDef) -> f32 {
        self.next(def).map_or(PATIENCE, |s| s.patience).into()
    }
}

/// Seconds in a room without getting any further after which its objective is put more plainly,
/// unless the step has its own.
const PATIENCE: u16 = 150;

/// How long the player has been in a room without getting any further.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pondering {
    /// The zone and the number of steps done there.
    at: (usize, usize),
    seconds: f32,
}

impl Pondering {
    /// Another `dt` in `zone` with `done` steps behind the player; whether that is being stuck, which
    /// it is after `patience` seconds.
    pub fn step(&mut self, dt: f32, zone: usize, done: usize, patience: f32) -> bool {
        if self.at != (zone, done) {
            *self = Self {
                at: (zone, done),
                seconds: 0.0,
            };
        }
        self.seconds += dt;
        self.seconds > patience
    }
}

/// The puzzles of one play session, by zone index.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Session {
    puzzles: [PuzzleState; crate::zones::ZONES.len()],
}

impl Session {
    /// The state of the puzzle of `zone`.
    pub fn puzzle(&self, zone: usize) -> PuzzleState {
        self.puzzles.get(zone).copied().unwrap_or_default()
    }

    /// Tries to complete `step` of the puzzle of `zone`.
    pub fn complete(&mut self, zone: usize, def: &PuzzleDef, step: usize) -> Outcome {
        self.puzzles
            .get_mut(zone)
            .map_or(Outcome::Nothing, |p| p.complete(def, step))
    }

    /// Whether the exit of `zone` may be used.
    pub fn can_ride(&self, zone: usize, def: &PuzzleDef) -> bool {
        self.puzzle(zone).solved(def)
    }

    /// A new game: every puzzle open again.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fit the wheel, then turn the valve.
    fn valve() -> PuzzleDef {
        PuzzleDef {
            steps: vec![
                StepDef::new("Find the handwheel").with_toast("Fitted"),
                StepDef::new("Turn the valve").after(0b01, "The valve has no handwheel"),
            ],
            locked: "The slide is dry",
            solved_objective: "Ride the slide",
            solved_toast: "Water is running",
        }
    }

    #[test]
    fn whoever_is_stuck_is_told_more_plainly_until_the_next_step() {
        let mut def = valve();
        def.steps[0] = def.steps[0].plainly("The handwheel hangs by the door");
        let mut state = PuzzleState::default();
        let mut pondering = Pondering::default();
        let mut said = |state: PuzzleState, seconds: usize| {
            let mut stuck = false;
            for _ in 0..seconds {
                stuck = pondering.step(1.0, 4, state.count(), state.patience(&def));
            }
            state.objective(&def, stuck)
        };
        assert_eq!(said(state, 100), "Find the handwheel");
        assert_eq!(said(state, 60), "The handwheel hangs by the door");
        state.complete(&valve(), 0);
        // A step with nothing plainer to say keeps its words.
        assert_eq!(said(state, 1), "Turn the valve");
        assert_eq!(said(state, 400), "Turn the valve");
    }

    #[test]
    fn a_step_can_be_put_more_plainly_sooner() {
        let mut def = valve();
        def.steps[0] = def.steps[0].within(45);
        let mut state = PuzzleState::default();
        assert_eq!(state.patience(&def), 45.0);
        state.complete(&def, 0);
        assert_eq!(state.patience(&def), 150.0);
        state.complete(&def, 1);
        assert_eq!(state.patience(&def), 150.0);
    }

    #[test]
    fn steps_complete_in_order_and_solve_the_puzzle() {
        let def = valve();
        let mut state = PuzzleState::default();
        assert_eq!(state.objective(&def, false), "Find the handwheel");
        assert!(!state.solved(&def));
        assert_eq!(state.complete(&def, 0), Outcome::Done { solved: false });
        assert_eq!(state.objective(&def, false), "Turn the valve");
        assert_eq!(state.complete(&def, 1), Outcome::Done { solved: true });
        assert!(state.solved(&def));
        assert_eq!(state.count(), 2);
        assert_eq!(state.objective(&def, false), "Ride the slide");
    }

    #[test]
    fn a_step_is_blocked_until_its_prerequisites_are_done() {
        let def = valve();
        let mut state = PuzzleState::default();
        assert_eq!(state.blocked(&def, 1), Some("The valve has no handwheel"));
        assert_eq!(
            state.complete(&def, 1),
            Outcome::Blocked("The valve has no handwheel")
        );
        assert_eq!(state.count(), 0);
        state.complete(&def, 0);
        assert_eq!(state.blocked(&def, 1), None);
    }

    #[test]
    fn repeating_a_step_or_an_unknown_step_changes_nothing() {
        let def = valve();
        let mut state = PuzzleState::default();
        state.complete(&def, 0);
        assert_eq!(state.complete(&def, 0), Outcome::Nothing);
        assert_eq!(state.complete(&def, 7), Outcome::Nothing);
        assert_eq!(state.complete(&def, 99), Outcome::Nothing);
        assert_eq!(state.count(), 1);
    }

    #[test]
    fn independent_steps_can_be_done_in_any_order() {
        let def = PuzzleDef {
            steps: vec![
                StepDef::new("a"),
                StepDef::new("b"),
                StepDef::new("c").after(0b11, "not yet"),
            ],
            ..PuzzleDef::default()
        };
        let mut state = PuzzleState::default();
        assert_eq!(state.complete(&def, 1), Outcome::Done { solved: false });
        assert_eq!(state.objective(&def, false), "a");
        assert_eq!(state.complete(&def, 2), Outcome::Blocked("not yet"));
        assert_eq!(state.complete(&def, 0), Outcome::Done { solved: false });
        assert_eq!(state.complete(&def, 2), Outcome::Done { solved: true });
    }

    #[test]
    fn the_exit_is_locked_until_solved_and_stays_open_for_the_session() {
        let def = valve();
        let mut session = Session::default();
        assert!(!session.can_ride(0, &def));
        session.complete(0, &def, 0);
        assert!(!session.can_ride(0, &def));
        session.complete(0, &def, 1);
        assert!(session.can_ride(0, &def));
        // Solving one zone opens no other, and leaving and coming back changes nothing.
        assert!(!session.can_ride(1, &def));
        session.complete(1, &def, 0);
        assert!(session.can_ride(0, &def));
        assert_eq!(session.puzzle(0).count(), 2);
    }

    #[test]
    fn a_new_game_resets_every_puzzle() {
        let def = valve();
        let mut session = Session::default();
        session.complete(0, &def, 0);
        session.complete(0, &def, 1);
        session.complete(3, &def, 0);
        session.reset();
        assert_eq!(session, Session::default());
        assert!(!session.can_ride(0, &def));
    }

    #[test]
    fn a_zone_without_a_puzzle_is_open() {
        assert!(Session::default().can_ride(2, &PuzzleDef::default()));
        assert_eq!(
            Session::default().complete(crate::zones::ZONES.len(), &valve(), 0),
            Outcome::Nothing
        );
    }
}
