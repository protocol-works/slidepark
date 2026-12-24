//! Android activity lifecycle pumping, APK asset reading, and rolling frame telemetry.

use std::cell::Cell;
use std::ffi::CString;
use std::time::{Duration, Instant};

use android_activity::ndk::asset::AssetManager;
use android_activity::{AndroidApp, InputStatus, MainEvent, PollEvent};
use relic_xr::XrFrame;
use slidepark::files::Bytes;
use slidepark::game::Game;
use slidepark::zone::BuildResult;

use crate::draw::Painter;
use crate::hud::tracker::VrStatsSnapshot;

/// A gap over this (the headset was taken off) is not game time.
const LONGEST_FRAME: f32 = 0.1;
/// Seconds between two lines of statistics.
const REPORT_SECONDS: f32 = 2.0;

/// Reads a file from the APK.
pub(super) fn read(assets: &AssetManager, name: &str) -> BuildResult<Bytes> {
    let path = CString::new(name)?;
    let mut asset = assets
        .open(&path)
        .ok_or_else(|| format!("{name} is not in the APK"))?;
    let bytes = asset
        .buffer()
        .map_err(|e| format!("{name} could not be read from the APK: {e}"))?;
    Ok(Bytes::from(bytes))
}

/// Waits for Android to attach the activity's native window before creating the OpenXR session.
/// Returns `false` if the activity is destroyed before a window appears.
pub(super) fn wait_for_window(app: &AndroidApp) -> bool {
    let mut ready = app.native_window().is_some();
    let mut going = true;
    while going && !ready {
        app.poll_events(Some(Duration::from_millis(16)), |event| match event {
            PollEvent::Main(MainEvent::InitWindow { .. }) => ready = true,
            PollEvent::Main(MainEvent::Destroy) => going = false,
            _ => {}
        });
        if app.native_window().is_some() {
            ready = true;
        }
    }
    going
}

/// Handles Android's events. Returns whether the app goes on.
pub(super) fn pump(app: &AndroidApp, wait: Duration) -> bool {
    let mut going = true;
    app.poll_events(Some(wait), |event| match event {
        PollEvent::Main(MainEvent::Destroy) => going = false,
        // The controllers come through OpenXR; Android's own queue must still be emptied.
        PollEvent::Main(MainEvent::InputAvailable) => {
            if let Ok(mut events) = app.input_events_iter() {
                while events.next(|_| InputStatus::Unhandled) {}
            }
        }
        _ => {}
    });
    going
}

/// A frame that takes longer is told about on its own: nobody misses it with a headset on.
const LONG_FRAME: Duration = Duration::from_millis(40);

/// When the parts of drawing one frame were done: the picture was there to draw to, the scene was drawn,
/// and its motion. All of it only recorded; what comes after is the driver's and the headset's.
pub(super) struct Laps {
    began: Instant,
    laps: [Cell<Duration>; 3],
}

impl Laps {
    pub(super) fn since(began: Instant) -> Self {
        Self {
            began,
            laps: Default::default(),
        }
    }

    pub(super) fn lap(&self, at: usize) {
        self.laps[at].set(self.began.elapsed());
    }

    /// Prints what took how long if the frame took too long, of which the game was `prepared`, the next
    /// scenes warmed, and all of it `done` so long after it began.
    pub(super) fn tell(
        &self,
        [prepared, warmed, done]: [Duration; 3],
        painter: &Painter,
        now: &Game,
    ) {
        if done < LONG_FRAME {
            return;
        }
        let ms = |time: Duration| time.as_secs_f32() * 1000.0;
        let [there, drawn, moved] = [0, 1, 2].map(|at| self.laps[at].get());
        println!(
            "slidepark: a long frame, {:.0} ms: game {:.0}, warming {:.0}, waiting for the picture {:.0}, scene {:.0}, motion {:.0}, handing in {:.0}, {} draws, {:?}",
            ms(done),
            ms(prepared),
            ms(warmed.saturating_sub(prepared)),
            ms(there.saturating_sub(warmed)),
            ms(drawn.saturating_sub(there)),
            ms(moved.saturating_sub(drawn)),
            ms(done.saturating_sub(moved.max(warmed))),
            painter.stats().draw_calls,
            now.stage(),
        );
    }
}

/// Frame statistics, printed to the log and exposed as a quantized live snapshot for `VrMenu`.
pub(super) struct Report {
    last: Option<i64>,
    frames: u32,
    seconds: f32,
    late: u32,
    game: Duration,
    draw: Duration,
    /// The longest single frame of the window: game step, draw, both together, and the gap
    /// between two displayed frames, so that a hitch cannot hide in an average.
    max_game: Duration,
    max_draw: Duration,
    max_cpu: Duration,
    max_gap: f32,
    snapshot: VrStatsSnapshot,
}

impl Report {
    pub(super) fn new() -> Self {
        Self {
            last: None,
            frames: 0,
            seconds: 0.0,
            late: 0,
            game: Duration::ZERO,
            draw: Duration::ZERO,
            max_game: Duration::ZERO,
            max_draw: Duration::ZERO,
            max_cpu: Duration::ZERO,
            max_gap: 0.0,
            snapshot: VrStatsSnapshot::default(),
        }
    }

    pub(super) const fn snapshot(&self) -> VrStatsSnapshot {
        self.snapshot
    }

    /// The time from the frame before to `frame`, as the headset will show them.
    pub(super) fn frame(&mut self, frame: &XrFrame) -> f32 {
        let now = frame.predicted_display_time_nanos;
        let nanos = now
            - self
                .last
                .replace(now)
                .unwrap_or(now - frame.predicted_display_period_nanos);
        let dt = nanos as f32 * 1e-9;
        self.frames += 1;
        self.seconds += dt;
        self.max_gap = self.max_gap.max(dt);
        if nanos > frame.predicted_display_period_nanos * 3 / 2 {
            self.late += 1;
        }
        dt.clamp(1e-4, LONGEST_FRAME)
    }

    pub(super) fn add(&mut self, game: Duration, draw: Duration, painter: &Painter, now: &Game) {
        self.game += game;
        self.draw += draw;
        self.max_game = self.max_game.max(game);
        self.max_draw = self.max_draw.max(draw);
        self.max_cpu = self.max_cpu.max(game + draw);
        if self.frames >= 16 && self.seconds > 0.05 {
            let fps = (self.frames as f32 / self.seconds * 10.0).round();
            let cpu_ms =
                ((self.game + self.draw).as_secs_f32() * 10_000.0 / self.frames as f32).round();
            let stats = painter.stats();
            self.snapshot = VrStatsSnapshot {
                fps_tenths: fps.clamp(0.0, 2400.0) as u16,
                cpu_ms_tenths: cpu_ms.clamp(0.0, 9999.0) as u16,
                draw_calls: stats.draw_calls.min(u32::from(u16::MAX)) as u16,
                tris_k: (stats.triangles / 1000).min(u64::from(u16::MAX)) as u16,
            };
        }
        if self.seconds < REPORT_SECONDS {
            return;
        }
        let per_frame = |time: Duration| time.as_secs_f32() * 1000.0 / self.frames as f32;
        let stats = painter.stats();
        println!(
            "slidepark: {:.1} fps, {} late of {}, cpu game {:.1} ms draw {:.1} ms, {} draws, {} k triangles, {} lamps ({} sorted), {} of {} shadows kept, left out by the GPU: {}, max game {:.1} ms draw {:.1} ms cpu {:.1} ms gap {:.1} ms, {:?}",
            self.frames as f32 / self.seconds,
            self.late,
            self.frames,
            per_frame(self.game),
            per_frame(self.draw),
            stats.draw_calls,
            stats.triangles / 1000,
            stats.active_lights,
            stats.clustered_lights,
            stats.cached_shadow_tiles,
            stats.shadow_tiles,
            painter.occlusion(),
            self.max_game.as_secs_f32() * 1000.0,
            self.max_draw.as_secs_f32() * 1000.0,
            self.max_cpu.as_secs_f32() * 1000.0,
            self.max_gap * 1000.0,
            now.stage(),
        );
        *self = Self {
            last: self.last,
            snapshot: self.snapshot,
            ..Self::new()
        };
    }
}
