//! The one sheet all signs, tags and papers of the late tram are on (`late_albedo.jpg`, painted by
//! `assets/depot/tools/paint_late.py`): where on it each of them is.

/// `[left, top, right, bottom]` of so many pixels of the sheet, which has 1024 to a side.
const fn part(x: f32, y: f32, wide: f32, high: f32) -> [f32; 4] {
    // Half a pixel in, so that no neighbour shows at the edges.
    [
        (x + 1.0) / 1024.0,
        (y + 1.0) / 1024.0,
        (x + wide - 1.0) / 1024.0,
        (y + high - 1.0) / 1024.0,
    ]
}

/// The ride has this word in its car as well.
pub(crate) const SKY: [f32; 4] = part(0.0, 0.0, 512.0, 160.0);
pub const LATE_TRAM: [f32; 4] = part(512.0, 0.0, 512.0, 160.0);
pub const POSTER: [f32; 4] = part(0.0, 160.0, 320.0, 480.0);
pub const CALENDAR: [f32; 4] = part(320.0, 160.0, 192.0, 256.0);
pub const TAGS: [[f32; 4]; 2] = [part(320.0, 416.0, 192.0, 80.0), part(320.0, 496.0, 192.0, 80.0)];
/// Nothing but black enamel.
pub const DARK: [f32; 4] = part(40.0, 60.0, 16.0, 16.0);
pub const PAINTED: [f32; 4] = part(608.0, 160.0, 416.0, 480.0);
pub const PHOTOS: [f32; 4] = part(0.0, 640.0, 320.0, 96.0);
pub const FACES: [f32; 4] = part(0.0, 736.0, 320.0, 96.0);
/// The towel on the high chair, and the curtain of the booth.
pub const STRIPES: [f32; 4] = part(320.0, 656.0, 192.0, 192.0);
pub const CURTAIN: [f32; 4] = part(896.0, 640.0, 128.0, 192.0);
/// Enamelled sheet with its screws, in cream and in blue-green.
pub const CREAM: [f32; 4] = part(512.0, 848.0, 192.0, 176.0);
pub const TEAL: [f32; 4] = part(704.0, 848.0, 192.0, 176.0);
/// The sheet beside the curtain, with the bands down it.
pub const FRONT: [f32; 4] = part(512.0, 160.0, 96.0, 300.0);
/// The enamel sign over the shelf, the card that says where the cap is, and the labels of 1988 for what is not lost
/// yet.
pub const NAME: [f32; 4] = part(8.0, 981.0, 272.0, 38.0);
pub const CAP_CARD: [f32; 4] = part(512.0, 460.0, 96.0, 180.0);
pub const LABELS: [[f32; 4]; 3] = [
    part(896.0, 848.0, 128.0, 58.0),
    part(896.0, 906.0, 128.0, 58.0),
    part(896.0, 964.0, 128.0, 58.0),
];
pub const BOOMBOX: [f32; 4] = part(512.0, 640.0, 384.0, 192.0);
pub const DUST: [f32; 4] = part(0.0, 848.0, 512.0, 128.0);
