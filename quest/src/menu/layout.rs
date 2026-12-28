//! Control grid layout, hit-testing, and ray-quad intersection for [`super::VrMenu`].

use relic::prelude::*;
use relic_xr::XrPose;
use slidepark::vr::VrPreset;
use slidepark::zones::ZONES;

use super::{MENU_SCALES, MENU_WIDTH_PX, MenuCommand, MenuValues};
use crate::locomotion::{MoveMode, TurnMode};

const ZONE_BUTTONS: [(usize, &str); ZONES.len()] = [
    (0, "OBSERVATORY"),
    (1, "GREENHOUSE"),
    (2, "CINEMA"),
    (3, "TRAM DEPOT"),
    (4, "LANDING HALL"),
    (5, "PHASE TWO"),
    (6, "CISTERN"),
    (7, "DEEP END"),
    (8, "PICTURE HOUSE"),
    (9, "THE PIER"),
    (10, "THE HOTEL"),
    (11, "MINIATURE"),
    (12, "TERMINUS"),
    (13, "DEEP SKY"),
    (14, "CUTTING ROOM"),
    (15, "OTHER YOUS"),
    (16, "LAST DOOR"),
];

/// Interactive control identifier on [`super::VrMenu`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlId {
    Preset(VrPreset),
    Msaa(u32),
    Scale(usize),
    TurnSnap30,
    TurnSnap45,
    TurnSmooth,
    MoveSmooth,
    MoveTeleport,
    Comfort(bool),
    Mute(bool),
    Hints(bool),
    Stats(bool),
    Zone(usize),
    ResetPosition,
    Resume,
}

#[derive(Clone, Copy)]
pub(super) struct ButtonRect {
    pub id: ControlId,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub label: &'static str,
}

impl ButtonRect {
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

/// Intersects a ray `(ray_origin, ray_dir)` with an OpenXR quad layer centered at `quad_pose`
/// (`+Z` normal facing the viewer, `+X` right, `+Y` up). Returns `([u, v], hit_point)` with `u`
/// left-to-right (`0..=1`) and `v` top-to-bottom (`0..=1`).
pub fn intersect_quad(
    ray_origin: Vec3,
    ray_dir: Vec3,
    quad_pose: XrPose,
    size_m: [f32; 2],
) -> Option<([f32; 2], Vec3)> {
    let normal = quad_pose.orientation * Vec3::Z;
    let denom = ray_dir.dot(normal);
    if denom >= -1e-4 {
        return None;
    }
    let t = (quad_pose.position - ray_origin).dot(normal) / denom;
    if !(0.05..=4.5).contains(&t) {
        return None;
    }
    let hit = ray_origin + ray_dir * t;
    let local = quad_pose.orientation.conjugate() * (hit - quad_pose.position);
    let (half_w, half_h) = (0.5 * size_m[0], 0.5 * size_m[1]);
    if local.x.abs() > half_w || local.y.abs() > half_h {
        return None;
    }
    let u = (local.x + half_w) / size_m[0];
    let v = (half_h - local.y) / size_m[1];
    Some(([u, v], hit))
}

pub(super) fn command_for(id: ControlId) -> MenuCommand {
    match id {
        ControlId::Preset(p) => MenuCommand::SetPreset(p),
        ControlId::Msaa(samples) => MenuCommand::SetMsaa(samples),
        ControlId::Scale(idx) => MenuCommand::SetScale(MENU_SCALES[idx].0),
        ControlId::TurnSnap30 => MenuCommand::SetTurn(TurnMode::Snap { degrees: 30.0 }),
        ControlId::TurnSnap45 => MenuCommand::SetTurn(TurnMode::Snap { degrees: 45.0 }),
        ControlId::TurnSmooth => MenuCommand::SetTurn(TurnMode::Smooth { rad_per_sec: 1.9 }),
        ControlId::MoveSmooth => MenuCommand::SetMove(MoveMode::Smooth),
        ControlId::MoveTeleport => MenuCommand::SetMove(MoveMode::Teleport),
        ControlId::Comfort(on) => MenuCommand::SetComfort(on),
        ControlId::Mute(muted) => MenuCommand::SetMute(muted),
        ControlId::Hints(on) => MenuCommand::SetHints(on),
        ControlId::Stats(on) => MenuCommand::SetStats(on),
        ControlId::Zone(z) => MenuCommand::JumpZone(z),
        ControlId::ResetPosition => MenuCommand::ResetPosition,
        ControlId::Resume => MenuCommand::Close,
    }
}

pub(super) fn is_active(id: ControlId, v: &MenuValues) -> bool {
    match id {
        ControlId::Preset(p) => v.preset == Some(p),
        ControlId::Msaa(s) => v.msaa_samples == s,
        ControlId::Scale(idx) => (v.render_scale - MENU_SCALES[idx].0).abs() < 0.02,
        ControlId::TurnSnap30 => {
            matches!(v.locomotion.turn, TurnMode::Snap { degrees } if (degrees - 30.0).abs() < 1.0)
        }
        ControlId::TurnSnap45 => {
            matches!(v.locomotion.turn, TurnMode::Snap { degrees } if (degrees - 45.0).abs() < 1.0)
        }
        ControlId::TurnSmooth => matches!(v.locomotion.turn, TurnMode::Smooth { .. }),
        ControlId::MoveSmooth => v.locomotion.movement == MoveMode::Smooth,
        ControlId::MoveTeleport => v.locomotion.movement == MoveMode::Teleport,
        ControlId::Comfort(on) => v.locomotion.comfort_vignette == on,
        ControlId::Mute(muted) => v.muted == muted,
        ControlId::Hints(on) => v.hints == on,
        ControlId::Stats(on) => v.stats == on,
        ControlId::Zone(z) => v.active_zone == z,
        ControlId::ResetPosition | ControlId::Resume => false,
    }
}

pub(super) fn build_layout() -> Vec<ButtonRect> {
    let mut out = Vec::with_capacity(40);
    let x0 = 246.0_f32;
    let gap = 10.0_f32;
    let row_h = 31.0_f32;

    let presets = [
        (VrPreset::Quest3Performance, "PERFORMANCE"),
        (VrPreset::Quest3Crisp, "CRISP (80 HZ)"),
        (VrPreset::Quest3Balanced, "BALANCED"),
        (VrPreset::Quest3Fidelity, "FIDELITY"),
    ];
    let pw = (606.0 - 3.0 * gap) / 4.0;
    for (i, (p, label)) in presets.into_iter().enumerate() {
        out.push(ButtonRect {
            id: ControlId::Preset(p),
            x: x0 + i as f32 * (pw + gap),
            y: 98.0,
            w: pw,
            h: row_h,
            label,
        });
    }

    let mw = (420.0 - 2.0 * gap) / 3.0;
    for (i, (s, label)) in [(1, "1× OFF"), (2, "2× MSAA"), (4, "4× MSAA")]
        .into_iter()
        .enumerate()
    {
        out.push(ButtonRect {
            id: ControlId::Msaa(s),
            x: x0 + i as f32 * (mw + gap),
            y: 140.0,
            w: mw,
            h: row_h,
            label,
        });
    }

    let sw = (606.0 - 4.0 * gap) / 5.0;
    for (i, (_, label)) in MENU_SCALES.into_iter().enumerate() {
        out.push(ButtonRect {
            id: ControlId::Scale(i),
            x: x0 + i as f32 * (sw + gap),
            y: 182.0,
            w: sw,
            h: row_h,
            label,
        });
    }

    let tw = (460.0 - 2.0 * gap) / 3.0;
    for (i, (id, label)) in [
        (ControlId::TurnSnap30, "SNAP 30°"),
        (ControlId::TurnSnap45, "SNAP 45°"),
        (ControlId::TurnSmooth, "SMOOTH"),
    ]
    .into_iter()
    .enumerate()
    {
        out.push(ButtonRect {
            id,
            x: x0 + i as f32 * (tw + gap),
            y: 232.0,
            w: tw,
            h: row_h,
            label,
        });
    }

    let mvw = (320.0 - gap) / 2.0;
    for (i, (id, label)) in [
        (ControlId::MoveSmooth, "SMOOTH WALK"),
        (ControlId::MoveTeleport, "TELEPORT ARC"),
    ]
    .into_iter()
    .enumerate()
    {
        out.push(ButtonRect {
            id,
            x: x0 + i as f32 * (mvw + gap),
            y: 274.0,
            w: mvw,
            h: row_h,
            label,
        });
    }

    let cw = (606.0 - 3.0 * gap) / 4.0;
    for (i, (id, label)) in [
        (ControlId::Comfort(true), "VIGNETTE ON"),
        (ControlId::Comfort(false), "VIGNETTE OFF"),
        (ControlId::Mute(false), "SOUND ON"),
        (ControlId::Mute(true), "SOUND MUTED"),
    ]
    .into_iter()
    .enumerate()
    {
        out.push(ButtonRect {
            id,
            x: x0 + i as f32 * (cw + gap),
            y: 316.0,
            w: cw,
            h: row_h,
            label,
        });
    }

    for (i, (id, label)) in [
        (ControlId::Hints(false), "HINTS OFF"),
        (ControlId::Hints(true), "HINTS ON (X)"),
        (ControlId::Stats(false), "STATS OFF"),
        (ControlId::Stats(true), "STATS ON"),
    ]
    .into_iter()
    .enumerate()
    {
        out.push(ButtonRect {
            id,
            x: x0 + i as f32 * (cw + gap),
            y: 358.0,
            w: cw,
            h: row_h,
            label,
        });
    }

    let zw = (606.0 - 3.0 * gap) / 4.0;
    // Five rows of them have to do between two lines.
    let (zone_h, zone_step) = (21.0_f32, 26.0_f32);
    for (idx, (zone, label)) in ZONE_BUTTONS.into_iter().enumerate() {
        let col = idx % 4;
        let row = idx / 4;
        out.push(ButtonRect {
            id: ControlId::Zone(zone),
            x: x0 + col as f32 * (zw + gap),
            y: 406.0 + row as f32 * zone_step,
            w: zw,
            h: zone_h,
            label,
        });
    }

    out.push(ButtonRect {
        id: ControlId::ResetPosition,
        x: 44.0,
        y: 616.0,
        w: 220.0,
        h: 38.0,
        label: "RESET POSITION",
    });
    out.push(ButtonRect {
        id: ControlId::Resume,
        x: MENU_WIDTH_PX as f32 - 264.0,
        y: 616.0,
        w: 220.0,
        h: 38.0,
        label: "RESUME GAME",
    });
    out
}
