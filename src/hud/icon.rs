//! The web app's icon, drawn in the HUD's enamel-sign style: a brass "S" in the title's face
//! inside a brass ring, on the deep enamel fired darker towards its edges.
//!
//! `--icons DIR` renders it headlessly at every size the page links ([`ICONS`]), so the files
//! in `web/icons/` can be made again from here at any time.

use rune::{El, Gradient, TextStyle, el, text};

use relic_rune::rune_srgb_color as srgb;

use crate::hud::theme::{brass, enamel, ink};

/// One icon file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    /// File name under `web/icons/`.
    pub file: &'static str,
    /// Width and height, in pixels.
    pub size: u32,
    /// A maskable icon: the platform crops it to its own shape, so the artwork keeps inside
    /// the central circle of 80 % of its width that every mask leaves whole.
    pub maskable: bool,
}

/// Every icon the page and its manifest link.
pub const ICONS: [Icon; 4] = [
    Icon {
        file: "apple-touch-icon.png",
        size: 180,
        maskable: false,
    },
    Icon {
        file: "icon-192.png",
        size: 192,
        maskable: false,
    },
    Icon {
        file: "icon-512.png",
        size: 512,
        maskable: false,
    },
    Icon {
        file: "icon-maskable-512.png",
        size: 512,
        maskable: true,
    },
];

impl Icon {
    /// Diameter of the brass ring as a fraction of the icon's width. A maskable icon's ring
    /// stays well inside the safe circle (0.8).
    pub fn ring(&self) -> f32 {
        if self.maskable { 0.66 } else { 0.8 }
    }
}

/// The icon, `icon.size` points square.
pub fn view(icon: &Icon) -> El {
    let s = icon.size as f32;
    let d = s * icon.ring();
    let rim = (s * 0.016).max(1.5);
    let circle = |diameter: f32| {
        el().absolute((s - diameter) / 2.0, (s - diameter) / 2.0)
            .size(diameter, diameter)
            .radius(diameter / 2.0)
    };
    let letter_size = d * 0.7;
    // Polished brass, lit from above: pale at the top of the letter, darker at its foot.
    let polish = Gradient::linear(
        std::f32::consts::PI,
        [
            (0.0, srgb(0xf6e2a8, 1.0)),
            (0.45, brass(1.0)),
            (1.0, srgb(0x9c7434, 1.0)),
        ],
    );
    let letter = text("S")
        .font(TextStyle::new(letter_size, 600.0).lh(letter_size))
        .text_gradient(polish)
        .text_shadow(0.0, s * 0.012, s * 0.02, ink(0.85));
    el().key("icon")
        .absolute(0.0, 0.0)
        .size(s, s)
        .fill(ink(1.0))
        .radial_gradient(
            [0.5, 0.4],
            s * 0.72,
            [
                (0.0, srgb(0x17504c, 1.0)),
                (0.55, enamel(1.0)),
                (1.0, ink(1.0)),
            ],
        )
        .child(circle(d).border(rim, brass(0.95)))
        .child(circle(d - 2.0 * rim - s * 0.03).border(rim * 0.45, brass(0.5)))
        .child(
            el().absolute(0.0, 0.0)
                .size(s, s)
                .center()
                // The capital sits low in its line box: lift it onto the ring's centre.
                .pb(letter_size * 0.06)
                .child(letter),
        )
}
