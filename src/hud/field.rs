//! The HUD's in-play pieces: reticle and prompt, objective, zone title card, toasts and the
//! carried-item chip.

use rune::{El, Spring, Transition, col, el, row, text};

use crate::hud::theme::{DRIFT, DRIFT_EXIT, GLIDE, GLIDE_EXIT};

use crate::hud::model::{Device, HudLive, PromptView, ToastView};
use crate::hud::theme::{
    Halo, body, brass, cap, caption, cream, enamel, ink, pasted, plate, rule, sign, verdigris,
};
use crate::hud_state::{Chapter, HintLine, STOP_COUNT};
use crate::zones::{GREENHOUSE, HOUSE, OBSERVATORY, ZONES};

/// Width of the bar that fills while an action's key is held.
pub const HOLD_WIDTH: f32 = 132.0;

/// Radius of the circle the hand goes round in on a wheel.
pub const WHEEL_RADIUS: f32 = 27.0;

/// Size of the box the reticle is centred in.
const RETICLE_BOX: f32 = 40.0;

/// The title card's lettering for each zone. The rooms under the hill are not on the map: the
/// park announces the stop its first slide should have reached.
const CARDS: [(&str, &str, &str); ZONES.len()] = [
    (
        "STOP ONE",
        "THE OBSERVATORY",
        "The dome has not turned since the last season",
    ),
    (
        "STOP TWO",
        "THE GREENHOUSE",
        "Palm house and wave pool, gone to seed",
    ),
    (
        "STOP THREE",
        "THE CINEMA",
        "Dive-in pictures, nightly at nine",
    ),
    ("STOP FOUR", "THE DEPOT", "End of the line. The tram waits."),
    (
        "STOP TWO",
        "THE GREENHOUSE",
        "There have always been nine slides",
    ),
    (
        "STOP TWO",
        "THE GREENHOUSE",
        "Please do not feed the exhibits",
    ),
    ("STOP TWO", "THE GREENHOUSE", "Mind your head"),
    ("STOP TWO", "THE GREENHOUSE", "No diving"),
    ("SEASON 1936", "THE PICTURE HOUSE", MISSING[0]),
    ("REEL EIGHT", "THE PIER", "The sea was painted on a Tuesday"),
    (
        "REEL NINE",
        "THE HOTEL",
        "Guests are asked to mind the floor",
    ),
    (
        "REEL TEN",
        "THE MINIATURE",
        "Please do not lean on the park",
    ),
    ("LAST STOP", "TERMINUS", "All change, please"),
    ("BY WATER", "THE DEEP SKY", "Look up before you dive"),
    ("REEL NOUGHT", "THE CUTTING ROOM", "Nothing is thrown away"),
    (
        "ROOM FOR THREE",
        "THE OTHER YOUS",
        "Kindly keep to your own floor",
    ),
    ("NO STOP", "THE LAST DOOR", "It was never locked"),
];

const CARD_KEYS: [&str; ZONES.len()] = [
    "card-0", "card-1", "card-2", "card-3", "card-4", "card-5", "card-6", "card-7", "card-8",
    "card-9", "card-10", "card-11", "card-12", "card-13", "card-14", "card-15", "card-16",
];

fn rise(distance: f32) -> Transition {
    Transition::offset(0.0, distance).combined(Transition::opacity())
}

/// The reticle: a dot, joined by a ring when something can be used, and by the rim of a wheel with
/// the hand on it while one is turned. Centred on its box.
pub fn reticle(prompt: Option<PromptView>, live: &HudLive) -> El {
    let mut mark = el()
        .key("reticle")
        .size(RETICLE_BOX, RETICLE_BOX)
        .center()
        .transition(Transition::scale(0.6).combined(Transition::opacity()))
        .child(
            el().size(4.0, 4.0)
                .radius(2.0)
                .fill(cream(0.95))
                .shadow(0.0, 4.0, ink(0.9)),
        );
    if let Some(prompt) = prompt {
        let ring = if prompt.available {
            brass(1.0)
        } else {
            cream(0.55)
        };
        mark = mark.child(
            el().key("reticle-ring")
                .absolute(RETICLE_BOX / 2.0 - 11.0, RETICLE_BOX / 2.0 - 11.0)
                .size(22.0, 22.0)
                .radius(11.0)
                .border(1.5, ring)
                .shadow(0.0, 5.0, ink(0.8))
                .transition(
                    Transition::scale(1.7)
                        .allow_small_scale()
                        .combined(Transition::opacity()),
                )
                .transition_motion(Spring::new(0.34, 0.25), GLIDE_EXIT),
        );
        if prompt.wheel.is_some_and(|wheel| wheel.held) {
            let middle = RETICLE_BOX / 2.0;
            mark = mark
                .child(
                    el().key("wheel-rim")
                        .absolute(middle - WHEEL_RADIUS, middle - WHEEL_RADIUS)
                        .size(2.0 * WHEEL_RADIUS, 2.0 * WHEEL_RADIUS)
                        .radius(WHEEL_RADIUS)
                        .border(1.5, cream(0.6))
                        .transition(Transition::scale(0.6).combined(Transition::opacity()))
                        .transition_motion(GLIDE, GLIDE_EXIT),
                )
                .child(
                    el().key("wheel-hand")
                        .absolute(middle - 5.0, middle - 5.0)
                        .size(10.0, 10.0)
                        .radius(5.0)
                        .fill(cream(1.0))
                        .border(1.5, brass(1.0))
                        .shadow(1.0, 5.0, ink(0.8))
                        .live_offset(&live.hand_at),
                );
        }
    }
    mark
}

/// How far something has been worked.
pub fn progress(live: &HudLive) -> El {
    el().size(HOLD_WIDTH, 3.0)
        .radius(1.5)
        .fill(ink(0.55))
        .border(0.5, brass(0.5))
        .child(
            el().h(3.0)
                .w(0.0)
                .radius(1.5)
                .fill(verdigris(1.0))
                .live_width(&live.hold),
        )
}

/// How far the shade behind the prompt goes beyond its words, to the sides and up and down.
pub const PROMPT_PAD: (f32, f32) = (11.0, 6.0);

/// The prompt beside the reticle: the key cap (the controller's A, or the on-screen Use button
/// for the `device` used last), verb and object, or why the action is not possible. A reason that is
/// longer than the `room` to the edge of the screen goes below, on as many lines as it takes.
pub fn prompt(prompt: PromptView, live: &HudLive, device: Device, room: f32) -> El {
    let long = prompt.object.len() as f32 * 8.6 + 21.0 + prompt.reason.len() as f32 * 7.6 > room;
    let line = if prompt.available {
        row()
            .items_center()
            .gap(9.0)
            .child(cap(
                match device {
                    Device::Keys => "E",
                    Device::Pad => "A",
                    Device::Touch => "USE",
                },
                device,
            ))
            .child(
                text(prompt.verb)
                    .font(body(16.0, 650.0))
                    .color(cream(1.0))
                    .halo(),
            )
            .child(
                text(prompt.object)
                    .font(body(16.0, 420.0))
                    .color(cream(0.92))
                    .halo(),
            )
    } else if long {
        col()
            .gap(4.0)
            .w(room.min(330.0))
            .child(
                text(prompt.object)
                    .font(body(16.0, 600.0))
                    .color(cream(0.9))
                    .halo(),
            )
            .child(
                text(prompt.reason)
                    .font(body(15.0, 420.0))
                    .color(brass(1.0))
                    .halo()
                    .w_full()
                    .wrap(),
            )
    } else {
        row()
            .items_center()
            .gap(9.0)
            .child(
                text(prompt.object)
                    .font(body(16.0, 600.0))
                    .color(cream(0.9))
                    .halo(),
            )
            .child(el().size(3.0, 3.0).radius(1.5).fill(brass(0.9)))
            .child(
                text(prompt.reason)
                    .font(body(15.0, 420.0))
                    .color(brass(1.0))
                    .halo(),
            )
    };
    let mut block = col()
        .key(format!(
            "prompt-{}-{}-{}",
            prompt.verb, prompt.object, prompt.available
        ))
        .gap(8.0)
        .px(PROMPT_PAD.0)
        .py(PROMPT_PAD.1)
        .radius(9.0)
        // White walls and lit screens are behind it as often as the dark.
        .fill(ink(0.46))
        .transition(Transition::offset(-8.0, 0.0).combined(Transition::opacity()))
        .transition_motion(GLIDE, Spring::new(0.14, 0.0))
        .child(line);
    if prompt.holds && prompt.available {
        block = block.child(progress(live));
    }
    if prompt.available && !prompt.reason.is_empty() {
        let says = text(prompt.reason)
            .font(body(15.0, 420.0))
            .color(brass(1.0))
            .halo();
        // On as many lines as it takes, where there is no room beside the reticle.
        block = block.child(if prompt.reason.len() as f32 * 7.6 > room {
            says.w(room.min(330.0)).wrap()
        } else {
            says
        });
    }
    if let Some(wheel) = prompt.wheel.filter(|_| prompt.available) {
        let with = match device {
            Device::Keys => "the mouse",
            Device::Pad => "the stick",
            Device::Touch => "a finger",
        };
        let way = match wheel.clockwise {
            Some(true) => "clockwise",
            Some(false) => "anticlockwise",
            None => "one way or the other",
        };
        let how = format!("Hold, and go round {way} with {with}");
        block = block.child(text(how).font(body(13.0, 420.0)).color(cream(0.78)).halo());
    }
    block
}

/// The objective line: a brass caption, and the objective itself, which changes with a small
/// rise so the eye catches it. Once it is no longer `fresh` only the words stay, smaller and
/// fainter.
pub fn objective(words: &'static str, fresh: bool) -> El {
    let mut block = col()
        .key("objective")
        .gap(6.0)
        .transition(rise(-8.0))
        .transition_motion(DRIFT, GLIDE_EXIT);
    if fresh {
        block = block.child(
            row()
                .key("objective-caption")
                .items_center()
                .gap(10.0)
                .transition(Transition::opacity())
                .transition_motion(DRIFT, DRIFT_EXIT)
                .child(caption("OBJECTIVE"))
                .child(rule(34.0).opacity(0.7)),
        );
    }
    let (size, strength) = if fresh { (19.0, 1.0) } else { (15.0, 0.94) };
    block.child(
        el().key("objective-words").size(520.0, 26.0).child(
            text(words)
                .key(format!("{words}{fresh}"))
                .absolute(0.0, 0.0)
                .font(body(size, 520.0))
                .color(cream(strength))
                .halo()
                .transition(Transition::asymmetric(rise(12.0), rise(-12.0)))
                .transition_motion(Spring::new(0.6, 0.0), GLIDE_EXIT)
                .enter_delay(0.12),
        ),
    )
}

/// How much of the height an objective that is news takes up, with the gap under it.
pub const OBJECTIVE_HIGH: f32 = 54.0;
/// How wide a hint gets before it goes on in a second line.
const HINT_WIDE: f32 = 560.0;

/// What the hint key has said, a little fainter than the objective over it, and that it has more to say.
/// Without words it only says that there is such a key.
pub fn hint(line: HintLine, device: Device) -> El {
    let key = match device {
        Device::Keys => Some("H"),
        Device::Pad => Some("D-PAD ↑"),
        // It has none yet.
        Device::Touch => None,
    };
    let mut block = col()
        .key(format!("hint-{}", line.says))
        .w(HINT_WIDE)
        .gap(9.0)
        .transition(rise(8.0))
        .transition_motion(DRIFT, GLIDE_EXIT);
    if !line.says.is_empty() {
        block = block.child(
            text(line.says)
                .key("hint-words")
                .font(body(16.0, 460.0))
                .color(cream(0.88))
                .halo()
                .w_full()
                .wrap(),
        );
    }
    if let Some(key) = key.filter(|_| line.more) {
        let what = if line.says.is_empty() { "A hint, if you want one" } else { "Say it more plainly" };
        block = block.child(
            row()
                .key("hint-more")
                .items_center()
                .gap(9.0)
                .child(cap(key, device))
                .child(text(what).font(body(13.0, 420.0)).color(cream(0.78)).halo()),
        );
    }
    block
}

/// What the card says where the story has moved on.
const WELCOME_BACK: (&str, &str, &str) = (
    "STOP ONE",
    "THE OBSERVATORY",
    "Welcome back. Nothing has been moved.",
);
const HOME: (&str, &str, &str) = ("STOP TWO", "THE GREENHOUSE", "This time it really is");
const FAREWELL: (&str, &str, &str) = (
    "SEASON 1989",
    "THANK YOU FOR YOUR VISIT",
    "The park opens again tomorrow at ten",
);

/// The same at the picture house, by the reels that are back: the last of them has yet to be shown.
const MISSING: [&str; 4] = [
    "The Last Summer, in ten reels. Three are missing.",
    "The Last Summer, in ten reels. Two are missing.",
    "The Last Summer, in ten reels. One is missing.",
    "The Last Summer, in ten reels. Tonight they are all here.",
];

/// The last card: a few lines in the corner of the picture, as at the end of a film.
pub fn end_card() -> El {
    let (season, thanks, tomorrow) = FAREWELL;
    let part = |child: El, delay: f32| {
        child
            .transition(rise(8.0))
            .transition_motion(Spring::new(1.4, 0.0), DRIFT_EXIT)
            .enter_delay(delay)
    };
    col()
        .key("card-farewell")
        .items_start()
        .gap(10.0)
        .transition(Transition::opacity())
        .transition_motion(DRIFT, DRIFT_EXIT)
        .child(part(
            text(season)
                .font(sign(11.0, 650.0))
                .color(brass(1.0))
                .halo(),
            0.0,
        ))
        .child(part(
            text(thanks)
                .font(sign(27.0, 560.0))
                .color(cream(1.0))
                .halo(),
            0.3,
        ))
        .child(part(rule(180.0), 0.7))
        .child(part(
            text(tomorrow)
                .font(body(16.0, 420.0))
                .color(cream(0.92))
                .halo(),
            1.1,
        ))
}

/// What the title card says on arrival in `zone`, with so many `reels` of the film back: the stop,
/// the name and a line under it.
pub fn title_words(
    (zone, chapter): (usize, Chapter),
    reels: u8,
) -> (&'static str, &'static str, &'static str) {
    match (zone, chapter) {
        (OBSERVATORY, Chapter::Astray) => WELCOME_BACK,
        (GREENHOUSE, Chapter::Home) => HOME,
        _ => {
            let (number, name, line) = CARDS[zone.min(CARDS.len() - 1)];
            let missing = MISSING[usize::from(reels).min(MISSING.len() - 1)];
            (number, name, if zone == HOUSE { missing } else { line })
        }
    }
}

/// The title card shown on arrival in `zone`, with so many `reels` of the film back.
pub fn title_card((zone, chapter): (usize, Chapter), reels: u8) -> El {
    let (number, name, line) = title_words((zone, chapter), reels);
    // The rooms under the hill have the stop's name pasted over their own.
    let name = text(name).font(sign(40.0, 560.0));
    let name = if (STOP_COUNT..HOUSE).contains(&zone) {
        pasted(name, -0.014, [26.0, 3.0])
    } else {
        name.color(cream(1.0)).halo()
    };
    let part = |child: El, delay: f32| {
        child
            .transition(rise(14.0))
            .transition_motion(Spring::new(0.9, 0.0), DRIFT_EXIT)
            .enter_delay(delay)
    };
    col()
        .key(CARD_KEYS[zone.min(CARD_KEYS.len() - 1)])
        .items_center()
        .gap(14.0)
        .transition(Transition::opacity())
        .transition_motion(DRIFT, DRIFT_EXIT)
        .child(part(
            text(number)
                .font(sign(11.0, 650.0))
                .color(brass(1.0))
                .halo(),
            0.0,
        ))
        .child(part(name, 0.1))
        .child(
            row()
                .key("card-rule")
                .items_center()
                .gap(10.0)
                .transition(
                    Transition::scale(0.2)
                        .allow_small_scale()
                        .combined(Transition::opacity()),
                )
                .transition_motion(Spring::new(1.1, 0.0), DRIFT_EXIT)
                .enter_delay(0.25)
                .child(rule(96.0))
                .child(
                    el().size(5.0, 5.0)
                        .rotate(std::f32::consts::FRAC_PI_4)
                        .fill(brass(1.0)),
                )
                .child(rule(96.0)),
        )
        .child(part(
            text(line).font(body(16.0, 420.0)).color(cream(0.92)).halo(),
            0.4,
        ))
}

/// The toasts, oldest first, newest lowest.
pub fn toasts(toasts: &[ToastView]) -> El {
    col()
        .key("toasts")
        .items_center()
        .gap(8.0)
        .children(toasts.iter().map(|toast| {
            row()
                .key(format!("toast-{}", toast.id))
                .h(34.0)
                .px(16.0)
                .items_center()
                .gap(10.0)
                .radius(17.0)
                .fill(enamel(0.86))
                .border(1.0, brass(0.45))
                .shadow(4.0, 16.0, ink(0.45))
                .transition(rise(10.0))
                .transition_motion(GLIDE, GLIDE_EXIT)
                .child(el().size(5.0, 5.0).radius(2.5).fill(verdigris(1.0)))
                .child(text(toast.text).font(body(14.5, 500.0)).color(cream(1.0)))
        }))
}

/// The chip naming the carried object, with the key (or the button, for the `device` used
/// last) that puts it down.
pub fn carried(item: &'static str, device: Device) -> El {
    plate()
        .key("carried")
        .transition(Transition::offset(-14.0, 0.0).combined(Transition::opacity()))
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(
            row()
                .h(48.0)
                .pl(14.0)
                .pr(12.0)
                .items_center()
                .gap(14.0)
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            text("CARRYING")
                                .font(crate::hud::theme::label(9.0))
                                .color(brass(0.95)),
                        )
                        .child(
                            text(item)
                                .key(item)
                                .font(body(15.0, 560.0))
                                .color(cream(1.0)),
                        ),
                )
                .child(el().size(1.0, 26.0).fill(brass(0.35)))
                .child(put_down(device)),
        )
}

/// How to put the carried object down: the key or button and the word, or on a touchscreen
/// the two buttons that do it.
fn put_down(device: Device) -> El {
    let keys = row().items_center().gap(7.0);
    let word = |word| text(word).font(body(13.0, 450.0)).color(cream(0.8));
    let (drop, throw) = match device {
        Device::Pad => ("B", "RT"),
        _ => ("Q", "RIGHT CLICK"),
    };
    match device {
        Device::Keys | Device::Pad => keys
            .child(cap(drop, device))
            .child(word("Drop"))
            .child(el().size(5.0, 1.0))
            .child(cap(throw, device))
            .child(word("Throw")),
        Device::Touch => keys.child(cap("DROP", device)).child(cap("THROW", device)),
    }
}
