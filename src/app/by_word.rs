//! Plays the game from lines on standard input and answers each with a picture: for whoever tries a
//! room without having seen its script, and has only what a player has to go by.
//!
//! A line is one or more of these, with `;` between them:
//!
//! ```text
//! at X Y       look at this pixel of the last picture      walk M / back M / left M / right M
//! turn DEG     turn right (negative: left)                 look DEG   look up (negative: down)
//! e / hold S   press E, or hold it for S seconds           wind N     hold E and turn a wheel N times
//! v / v S      the goggles, or hold their switch for S seconds
//! q            put it down          throw      throw it
//! h            the hint key
//! wait S       wait                 jump                   film N S   N more pictures, S seconds apart
//! leave        the end, on a line of its own
//! ```

use std::io::BufRead as _;
use std::path::Path;

use relic::prelude::*;

use super::hud_capture::{save, stepper};
use super::playthrough::TICK;
use super::shell::Shell;
use crate::game::{Event, Game};
use crate::input::Input;
use crate::player::{FOV_Y, WALK_SPEED};
use crate::quality::Quality;
use crate::script::{ScriptRunner, Step};
use crate::zone::{BuildResult, yaw_forward};

/// Seconds that pass with every line: whoever plays has to look at the picture first.
const THINKS: f32 = 2.5;
/// Seconds after which somebody who does not get any further stops walking.
const BLOCKED: f32 = 0.5;

type Stepper = rune::tooling::HeadlessStepper<Shell>;

/// One thing to do.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Word {
    At(f32, f32),
    /// Right and up, in degrees.
    Turn(f32, f32),
    /// Forward and to the right, in metres.
    Walk(f32, f32),
    Do(Step),
    Ask,
    Film(u16, f32),
}

/// Reads one line.
fn read(line: &str) -> Result<Vec<Word>, String> {
    let word = |text: &str| {
        let mut parts = text.split_whitespace();
        let name = parts.next().unwrap_or_default().to_lowercase();
        let numbers: Vec<f32> = parts.filter_map(|p| p.parse().ok()).collect();
        let n = |index: usize| {
            (numbers.get(index).copied()).ok_or_else(|| format!("'{text}' needs a number"))
        };
        Ok(match name.as_str() {
            "at" => Word::At(n(0)?, n(1)?),
            "turn" => Word::Turn(n(0)?, 0.0),
            "look" => Word::Turn(0.0, n(0)?),
            "walk" => Word::Walk(n(0)?, 0.0),
            "back" => Word::Walk(-n(0)?, 0.0),
            "right" => Word::Walk(0.0, n(0)?),
            "left" => Word::Walk(0.0, -n(0)?),
            "e" => Word::Do(Step::Interact),
            "hold" => Word::Do(Step::Hold(n(0)?.min(30.0))),
            "wind" => Word::Do(Step::Wind {
                turns: n(0)?,
                seconds: (n(0)?.abs() * 1.2).clamp(0.5, 20.0),
            }),
            "v" if numbers.is_empty() => Word::Do(Step::Goggles),
            "v" => Word::Do(Step::HoldGoggles(n(0)?.clamp(0.1, 5.0))),
            "q" => Word::Do(Step::Drop),
            "throw" => Word::Do(Step::Throw),
            "h" => Word::Ask,
            "jump" => Word::Do(Step::Jump),
            "wait" => Word::Do(Step::Wait(n(0)?.clamp(0.0, 60.0))),
            "film" => Word::Film(n(0)?.clamp(1.0, 24.0) as u16, n(1)?.clamp(0.05, 10.0)),
            _ => return Err(format!("'{text}' is not something one can do here")),
        })
    };
    line.split(';')
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(word)
        .collect()
}

/// The game, whoever draws it, and where the pictures go.
struct Table<'a> {
    stepper: Stepper,
    out: &'a Path,
    size: (u32, u32),
    count: u32,
}

impl Table<'_> {
    fn game(&self) -> &Game {
        self.stepper.state().game()
    }

    /// One tick with `input`; says what of note happened in it.
    fn tick(&mut self, input: &Input) -> BuildResult<()> {
        self.stepper.state_mut().draw_scene = false;
        let event = self.stepper.state_mut().tell(TICK, input);
        self.stepper.step_by(f64::from(TICK))?;
        self.stepper.state_mut().prepare_frame();
        match event {
            Some(Event::RideStarted(_)) => println!("you are on a slide"),
            Some(Event::Arrived(_)) => println!("you have come to another room"),
            Some(Event::ZoneCompleted(_)) => println!("THE ROOM IS DONE: you have left it"),
            Some(Event::Ended) => println!("THE END"),
            None => {}
        }
        Ok(())
    }

    fn picture(&mut self) -> BuildResult<()> {
        self.stepper.state_mut().draw_scene = true;
        self.stepper.state_mut().tell(TICK, &Input::default());
        self.stepper.step_by(f64::from(TICK))?;
        self.count += 1;
        let path = self.out.join(format!("{:03}.png", self.count));
        save(&mut self.stepper, &path)?;
        println!("{:03}.png", self.count);
        Ok(())
    }

    /// Plays one step of a script.
    fn play(&mut self, step: Step) -> BuildResult<()> {
        let mut runner = ScriptRunner::new(vec![step]);
        while !runner.finished() {
            let view = self.game().player().view();
            let input = runner.tick(TICK, &view).input;
            self.tick(&input)?;
        }
        Ok(())
    }

    /// Turns to the heading and pitch.
    fn face(&mut self, yaw: f32, pitch: f32) -> BuildResult<()> {
        let pitch = pitch.clamp(-1.4, 1.4);
        let way = yaw_forward(yaw) * pitch.cos() + Vec3::Y * pitch.sin();
        let eye = self.game().player().view().eye;
        self.play(Step::LookAt(eye + way * 4.0))
    }

    /// Walks this far forward and to the right, or until something is in the way.
    fn walk(&mut self, forward: f32, right: f32) -> BuildResult<()> {
        let far = forward.hypot(right).min(30.0);
        let from = self.game().player().view().feet;
        let (mut gone, mut held) = (0.0, 0.0);
        while gone < far && held < BLOCKED {
            let before = self.game().player().view().feet;
            self.tick(&Input {
                forward: forward.clamp(-1.0, 1.0),
                strafe: right.clamp(-1.0, 1.0),
                ..Input::default()
            })?;
            // Whoever swims goes where they look, also straight up.
            let step = self.game().player().view().feet - before;
            let step = if self.game().player().swims() {
                step
            } else {
                step.with_y(0.0)
            };
            gone += step.length();
            held = if step.length() < 0.25 * WALK_SPEED * TICK {
                held + TICK
            } else {
                0.0
            };
        }
        let made = self.game().player().view().feet - from;
        let made = if self.game().player().swims() {
            made.length()
        } else {
            made.with_y(0.0).length()
        };
        if held >= BLOCKED {
            println!("something is in the way after {made:.1} m");
        }
        Ok(())
    }

    fn obey(&mut self, word: Word) -> BuildResult<()> {
        let view = self.game().player().view();
        match word {
            Word::At(x, y) => {
                let (w, h) = (self.size.0 as f32, self.size.1 as f32);
                let tan = (FOV_Y * 0.5).tan();
                let across = (2.0 * x / w - 1.0) * tan * w / h;
                let up = (1.0 - 2.0 * y / h) * tan;
                let turn = Quat::from_rotation_y(view.yaw) * Quat::from_rotation_x(view.pitch);
                let way = (turn * Vec3::new(across, up, -1.0)).normalize();
                self.face((-way.x).atan2(-way.z), way.y.asin())
            }
            Word::Turn(right, up) => {
                self.face(view.yaw - right.to_radians(), view.pitch + up.to_radians())
            }
            Word::Walk(forward, right) => self.walk(forward, right),
            Word::Do(step) => self.play(step),
            Word::Ask => {
                self.stepper.state_mut().ask();
                Ok(())
            }
            Word::Film(frames, every) => {
                for _ in 0..frames {
                    self.picture()?;
                    self.play(Step::Wait(every))?;
                }
                Ok(())
            }
        }
    }
}

/// Plays `game` until the lines end, with a picture in `out` after each.
pub fn play(game: Game, out: &Path, size: (u32, u32), quality: Quality) -> BuildResult<()> {
    let shell = Shell::told(game, size).with_quality(quality);
    let mut table = Table {
        stepper: stepper(shell, size, 1.0)?,
        out,
        size,
        count: 0,
    };
    table.play(Step::Wait(2.0))?;
    table.picture()?;
    println!("ready");
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if line.trim() == "leave" {
            break;
        }
        match read(&line) {
            Ok(words) => {
                for word in words {
                    table.obey(word)?;
                }
                table.play(Step::Wait(THINKS))?;
                table.picture()?;
            }
            Err(why) => println!("{why}"),
        }
        println!("ready");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_read_word_by_word() {
        let words = read("at 640 200; walk 2.5;e ; WIND -2").expect("all known");
        assert_eq!(words[0], Word::At(640.0, 200.0));
        assert_eq!(words[1], Word::Walk(2.5, 0.0));
        assert_eq!(words[2], Word::Do(Step::Interact));
        assert!(matches!(words[3], Word::Do(Step::Wind { turns, .. }) if turns == -2.0));
        assert_eq!(read("h").expect("known"), [Word::Ask]);
        assert!(read("walk").is_err() && read("fly 3").is_err());
    }
}
