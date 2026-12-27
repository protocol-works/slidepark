//! What the sound has to know of the slides of the last lap: where on the way something happens that is heard. All
//! of it comes from the slides themselves. Fractions are of a ride, everything else is metres along it.

use super::{again, down, projector, rope, spiral, through, vortex};

/// Where the trough of the star tube has no roof, and where it goes into the sea, out of it, and in for good.
pub const STAR_OPEN: (f32, f32) = down::OPEN;
/// See [`STAR_OPEN`].
pub const STAR_DIVES: [f32; 3] = down::DIVES;

/// From where to where one is in the whale: from before the ride begins to her blowhole.
pub const WITHIN: (f32, f32) = (-0.05, through::BLOWHOLE);
/// Where the tube begins that one comes to in the cloud: up to there one is on open water.
pub const CLOUD: f32 = through::CLOSES;
/// How long one beat of her heart takes, and how bright it is at `time`.
pub use through::beat;

/// Where the vortex begins and ends, as fractions, and how long it is.
pub const VORTEX: (f32, f32) = vortex::OPEN;
/// See [`VORTEX`].
pub const VORTEX_LONG: f32 = vortex::LONG;

/// Where a wave runs away through its pictures, for whoever has not turned three of them over, in metres along it;
/// and how fast it runs.
pub const VORTEX_WAVE: (f32, f32) = (vortex::Wave::AT_LAST, vortex::Wave::FAST);

/// From where to where one is on the film.
pub const FILM: (f32, f32) = projector::ON_FILM;
/// The two teeth of the claw, and the three glasses of the lens.
pub const CLAW: [f32; 2] = projector::CLAWS;
/// See [`CLAW`].
pub const LENS: [f32; 3] = projector::LENS;

/// Where the robes wave by themselves: the first, four of them, the rope, the rope again and the first again.
pub const WAVES: [f32; 5] = rope::WAVES;
/// From where on a wave goes round four of them, and from where on through the whole rope.
pub const ROPE: (f32, f32) = rope::MANY;

/// Where the bore of tiles begins, where its three streams part, where the horn begins, and the last tube.
pub const BORE: [f32; 4] = spiral::STOPS;

/// The last slide `s` metres on: where the river begins and where the sea does.
pub fn river() -> [f32; 2] {
    let stops = &again::course::way().stops;
    [stops.mouth, stops.sea]
}

/// How far everything has lost its colours there.
pub fn pale(s: f32) -> f32 {
    again::course::way().pale(s)
}
