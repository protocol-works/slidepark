"""The sound list: one entry per game sound, shared by generate.py and process.py.

Every prompt describes only a sound. `seeds` are the candidates generated; process.py picks
among them by analysis (it cannot listen) and keeps `keep` of them.

kind:
  bed     stereo ambience, made into a seamless loop of `loop` seconds
  loop    a continuous sound made into a seamless loop of `loop` seconds
  shot    a one-shot, trimmed to its sound and faded out
  steps   a recording of several footsteps, sliced into `keep` single steps
"""

MODEL = "small-sfx"

# Loudness targets, LUFS (integrated), per category. Positional and one-shot sounds are mono.
TARGET = {
    "bed": -26.0,
    "ride": -22.0,
    "machine": -24.0,
    "step": -27.0,
    "body": -25.0,
    "impact": -22.0,
    "puzzle": -21.0,
    "title": -24.0,
}


# Generations shorter than about 2 s often came out as clipped full-scale noise (seen in a
# first run at 1.2 to 1.5 s); everything is generated at 3 s or more and trimmed afterwards.
MIN_DURATION = 3.0


def s(name, kind, cat, prompt, duration, seeds, keep=1, loop=None, mono=True, max_len=None):
    duration = max(duration, MIN_DURATION)
    return dict(
        name=name,
        kind=kind,
        cat=cat,
        prompt=prompt,
        duration=duration,
        seeds=seeds,
        keep=keep,
        loop=loop,
        mono=mono,
        max_len=max_len,
    )


SOUNDS = [
    # --- Ambience beds -------------------------------------------------------------------
    s("amb_observatory", "bed", "bed",
      "Night wind whistling softly through a narrow slit in a large metal observatory dome, "
      "hollow resonant room tone, occasional faint wooden creaks, quiet, eerie, continuous ambience",
      34, [11, 12, 13], loop=26, mono=False),
    s("amb_greenhouse", "bed", "bed",
      "Inside a warm humid glasshouse: slow water drips falling into shallow pools, soft "
      "birdsong outside, faint insects buzzing, glass panes ticking in the heat, calm continuous ambience",
      34, [21, 22, 23], loop=28, mono=False),
    s("amb_cinema", "bed", "bed",
      "Room tone of a vast empty old theatre hall, very quiet, distant pigeons cooing high in "
      "the roof, occasional soft wing flutter, large reverberant space, continuous ambience",
      34, [31, 32, 33], loop=28, mono=False),
    s("amb_depot", "bed", "bed",
      "Large empty brick train shed ambience, pigeons cooing in the rafters, wind blowing "
      "through broken windows, a loose sheet of corrugated tin rattling now and then, continuous",
      34, [41, 42, 43], loop=28, mono=False),
    s("amb_hillside", "bed", "bed",
      "Warm summer evening countryside ambience, gentle breeze through grass and trees, "
      "distant birds singing, crickets chirping, calm continuous field recording",
      34, [51, 52, 53], loop=28, mono=False),

    # --- Rides ---------------------------------------------------------------------------
    s("ride_flume", "loop", "ride",
      "Continuous rushing water sliding fast down a fibreglass waterslide flume, steady "
      "sloshing torrent, close perspective",
      14, [61, 62, 63], loop=8, mono=False),
    s("ride_tube", "loop", "ride",
      "Hollow low droning resonance inside an enclosed plastic tube, airy rumble, steady continuous tone",
      14, [64, 65, 66], loop=10, mono=False),
    s("ride_splash", "shot", "ride",
      "A big splash of a person landing in a swimming pool at the bottom of a waterslide, "
      "water spray settling afterwards",
      4, [67, 68, 69], max_len=3.5),
    s("tram_motor", "loop", "ride",
      "Steady electric tram traction motor hum, whine and low drone from under the floor of a "
      "moving old tram car, continuous",
      12, [71, 72, 73], loop=8, mono=False),
    s("tram_clatter", "loop", "ride",
      "Old tram wheels clattering rhythmically over rail joints, steady clickety-clack, "
      "running along the track at moderate speed, continuous",
      12, [74, 75, 76], loop=8, mono=False),
    s("tram_bell", "shot", "ride",
      "An old brass tram bell rung twice, clang clang, ringing out",
      3, [77, 78, 79], max_len=2.8),
    s("tram_door", "shot", "ride",
      "An old wooden tram sliding door rolling shut and closing with a thump",
      2.5, [80, 81, 82], max_len=2.2),

    # --- Player --------------------------------------------------------------------------
    s("step_stone", "steps", "step",
      "Footsteps of a person walking slowly on a stone floor with leather shoes, "
      "single distinct steps, dry indoor recording",
      6, [101, 102, 103], keep=4),
    s("step_wood", "steps", "step",
      "Footsteps of a person walking slowly on old wooden floorboards with shoes, "
      "single distinct steps, indoor recording",
      6, [111, 112, 113], keep=4),
    s("step_water", "steps", "step",
      "Footsteps of a person wading slowly through shallow water, single splashy steps, "
      "close recording",
      6, [121, 122, 123], keep=4),
    s("jump", "shot", "body",
      "A person pushing off to jump, short shoe scuff and clothing rustle",
      1.5, [131, 132, 133], max_len=0.8),
    s("land", "shot", "body",
      "A person landing on a hard floor after a small jump, heavy shoe thud",
      1.5, [134, 135, 136], max_len=0.9),
    s("land_water", "shot", "body",
      "Feet landing in shallow water after a small jump, short splash",
      1.5, [137, 138, 139], max_len=1.2),

    # --- Interaction ---------------------------------------------------------------------
    s("pickup", "shot", "body",
      "Picking up a small object from a table, quick hand grab and soft cloth rustle",
      1.2, [141, 142, 143], max_len=0.7),
    s("throw", "shot", "body",
      "A quick whoosh of a small object thrown through the air",
      1.2, [144, 145, 146], max_len=0.8),
    s("impact_metal", "shot", "impact",
      "A metal object dropped onto a stone floor, single clank and short rattle",
      1.5, [151, 152, 153, 154], keep=2, max_len=1.1),
    s("impact_wood", "shot", "impact",
      "A heavy wooden object dropped onto a floor, single hollow knock",
      1.5, [155, 156, 157, 158], keep=2, max_len=0.9),
    s("impact_soft", "shot", "impact",
      "A book dropped onto a floor, single soft papery thud",
      1.5, [159, 160, 161, 162], keep=2, max_len=0.7),
    s("impact_ceramic", "shot", "impact",
      "A small ceramic pot set down hard on a stone floor, single clay knock",
      1.5, [163, 164, 165, 166], keep=2, max_len=0.8),
    s("socket_clunk", "shot", "puzzle",
      "A heavy metal part slotting into its mount, solid mechanical clunk",
      1.5, [171, 172, 173], max_len=1.0),

    # --- Puzzles -------------------------------------------------------------------------
    s("valve_squeal", "loop", "machine",
      "A rusty iron valve handwheel being turned slowly, continuous squealing metal grinding creak",
      5, [201, 202, 203], loop=2.5),
    s("valve_open", "shot", "puzzle",
      "An old water valve opening, pipes groaning and knocking, then water starting to gush through",
      5, [204, 205, 206], max_len=4.5),
    s("barrier_creak", "shot", "puzzle",
      "An old metal barrier arm creaking as it swings up slowly on a rusty pivot",
      3, [207, 208, 209], max_len=2.6),
    s("timber_laid", "shot", "puzzle",
      "A heavy wooden plank laid down onto a wooden trough, solid knock and short scrape",
      2, [211, 212, 213], max_len=1.4),
    s("lever_clank", "shot", "puzzle",
      "A big rusty iron lever pulled down, loud clank with a ratchet",
      2, [214, 215, 216], max_len=1.5),
    s("water_start", "shot", "puzzle",
      "Water starting to flow, gurgling and then rushing along a wooden channel",
      5, [217, 218, 219], max_len=4.5),
    s("chain_swing", "shot", "puzzle",
      "A heavy iron chain swinging loose and rattling",
      2.5, [221, 222, 223], max_len=2.2),
    s("film_can", "shot", "puzzle",
      "A metal film canister set down into a metal cradle, tinny clatter",
      1.5, [224, 225, 226], max_len=1.0),
    s("hoist_chain", "shot", "puzzle",
      "A chain hoist rattling as a load is pulled up, metal chain running through a pulley",
      3.5, [227, 228, 229], max_len=3.0),
    s("projector_start", "shot", "puzzle",
      "A vintage film projector motor starting up and spinning up to speed, mechanical clicking",
      3.5, [231, 232, 233], max_len=3.2),
    s("shutter_up", "shot", "puzzle",
      "A metal roller shutter rolling up, rattling slats",
      3.5, [234, 235, 236], max_len=3.0),
    s("fuse_seat", "shot", "puzzle",
      "A porcelain fuse pushed firmly into its holder, ceramic clink and click",
      1.5, [241, 242, 243], max_len=0.9),
    s("knife_switch", "shot", "puzzle",
      "A large electrical knife switch thrown shut, heavy metallic clunk with a short spark crackle",
      2, [244, 245, 246], max_len=1.5),
    s("power_on", "shot", "puzzle",
      "Old electric lamps switching on one after another with relay clicks and a rising buzzing hum",
      3.5, [247, 248, 249], max_len=3.2),
    s("gate_slide", "shot", "puzzle",
      "An old metal lattice gate folding open, rattling and squeaking",
      3, [251, 252, 253], max_len=2.6),
    s("loop_projector", "loop", "machine",
      "A vintage film projector running, steady mechanical whirring and fast clicking of film sprockets",
      12, [261, 262, 263], loop=8),
    s("loop_water", "loop", "machine",
      "A steady stream of water flowing and splashing along a channel, continuous running water",
      12, [264, 265, 266], loop=8),
    s("loop_hum", "loop", "machine",
      "Steady electrical mains hum and soft buzz of an old transformer, continuous drone",
      12, [267, 268, 269], loop=8),

    # --- Title ---------------------------------------------------------------------------
    s("title_sting", "shot", "title",
      "A soft warm low resonant swell with a gentle shimmering chime, calm and nostalgic, fading out",
      7, [281, 282, 283], max_len=6.5, mono=False),
    s("title_whoosh", "shot", "title",
      "A soft slow whoosh of air, gentle airy swoosh passing by",
      3, [284, 285, 286], max_len=2.5, mono=False),
]
