"""The sound list: one entry per game sound, shared by generate.py and process.py.

Every prompt describes only a sound. `seeds` are the candidates generated; process.py picks
among them by analysis (it cannot listen) and keeps `keep` of them.

kind:
  bed     stereo ambience, made into a seamless loop of `loop` seconds
  loop    a continuous sound made into a seamless loop of `loop` seconds
  shot    a one-shot, trimmed to its sound and faded out
  steps   a recording of several footsteps, sliced into `keep` single steps

`rate` is the sample rate of the file: 22050 for what has nothing above 11 kHz to lose.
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


def s(name, kind, cat, prompt, duration, seeds, keep=1, loop=None, mono=True, max_len=None,
      rate=44100):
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
        rate=rate,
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

    # --- Under the hill ------------------------------------------------------------------
    s("amb_hall", "bed", "bed",
      "Room tone of a low concrete basement at night: old fluorescent tubes buzzing steadily, a "
      "ventilation duct droning far away, a slow drip of water, continuous ambience",
      34, [401, 402, 403], loop=28, mono=False),
    s("amb_whale", "bed", "bed",
      "Inside a huge empty unfinished building: plastic sheeting stirring softly in a draught, "
      "deep slow groans echoing far away like a whale calling under water, continuous ambience",
      34, [411, 412, 413], loop=28, mono=False),
    s("amb_cistern", "bed", "bed",
      "Inside a vast underground brick water reservoir: single water drops falling with very long "
      "echoes, deep still air, continuous ambience",
      34, [421, 422, 423], loop=28, mono=False),
    s("amb_deep_end", "bed", "bed",
      "Underwater ambience at the bottom of a calm swimming pool, muffled low hum, faint slow "
      "bubbles, gentle water lapping on tiles above, continuous ambience",
      34, [431, 432, 433], loop=28, mono=False),
    s("amb_sea", "bed", "bed",
      "Calm evening sea at the end of an old pier, small waves lapping and slapping against wooden "
      "posts, a few gulls calling far away, light breeze, continuous field recording",
      34, [434, 435, 436], loop=28, mono=False),
    s("goggles_on", "shot", "puzzle",
      "An old tube television set being switched on: a chunky click, an electric thump and a "
      "short burst of static hiss",
      3, [441, 442, 443], max_len=1.6),
    s("goggles_off", "shot", "puzzle",
      "An old tube television set being switched off: a click and a crackle of static dying away",
      3, [444, 445, 446], max_len=1.1),
    s("loop_static", "loop", "machine",
      "Quiet hum and faint hiss of an old cathode ray tube television with no signal, continuous",
      12, [451, 452, 453], loop=8),
    s("impact_ball", "shot", "impact",
      "An inflatable plastic beach ball bouncing once on a tiled floor, hollow light thump",
      3, [461, 462, 463, 464], keep=2, max_len=0.5),
    s("impact_plastic", "shot", "impact",
      "A light hollow plastic toy dropped on a tiled floor, single clack",
      3, [465, 466, 467, 468], keep=2, max_len=0.6),
    s("splash_small", "shot", "impact",
      "A small object dropped into a pool of water, single plop with a few drops after it",
      3, [471, 472, 473, 474], keep=2, max_len=1.4),
    s("bell_ring", "shot", "puzzle",
      "A small brass bell struck once, bright clear ring fading slowly away",
      4, [481, 482, 483], max_len=3.2),
    s("toy_click", "shot", "puzzle",
      "A stiff metal dial turned by one notch, single solid click",
      3, [491, 492, 493], max_len=0.5),
    s("pool_drain", "shot", "puzzle",
      "Water draining out of a swimming pool through a big drain, swirling and gurgling, ending "
      "in a long sucking gulp",
      8, [501, 502, 503], max_len=7.5),
    s("pool_whirl", "shot", "puzzle",
      "A huge whirlpool turning over the drain of a swimming pool as it empties, a deep steady "
      "swirling roar of water in a big tiled hall, slowly getting thinner and gurgling at the end",
      27, [506], max_len=26.0),
    s("grate_drag", "shot", "puzzle",
      "A heavy iron grating dragged slowly over ceramic tiles, deep metal scrape, stopping",
      4, [508, 509, 510], max_len=3.2),
    s("site_hooter", "shot", "puzzle",
      "An electric building site klaxon horn sounding one long harsh blast in a big empty hall, "
      "stopping and echoing away",
      4, [511, 512, 513], max_len=3.0),
    s("whale_answer", "shot", "puzzle",
      "A blue whale calling under water, one very deep long moan that slides up and then down, "
      "slow and huge, with a long echo",
      8, [521, 522, 523, 524], max_len=7.0),

    # --- What answers under the hill ------------------------------------------------------
    s("wet_slap", "shot", "impact",
      "A soggy ceiling tile falling flat onto still water, one soft wet slap and a few drips",
      3, [601, 602, 603], max_len=1.3),
    s("step_bare", "steps", "step",
      "Bare wet feet walking slowly on a smooth concrete floor, soft single slapping steps, "
      "quiet indoor recording",
      6, [611, 612, 613], keep=4),
    s("drip", "shot", "step",
      "A single drop of water falling into a still basin, one soft round plink with a short echo",
      3, [621, 622, 623, 624], keep=2, max_len=1.2),
    s("slosh", "shot", "body",
      "A large mass of water sloshing slowly once from side to side in a pool, low and heavy",
      4, [631, 632, 633], max_len=3.2),
    s("tube_catch", "shot", "body",
      "An old fluorescent tube light flickering on: a few quiet electric ticks and a short buzz "
      "that settles",
      3, [641, 642, 643, 644], keep=2, max_len=1.6),
    s("impact_tin", "shot", "impact",
      "An empty paint tin falling onto a concrete floor, light hollow tinny clatter",
      3, [651, 652, 653, 654], keep=2, max_len=1.2),
    s("ladder_over", "shot", "puzzle",
      "An aluminium ladder sliding sideways along a wall and clattering to a stop against a "
      "metal board, rattling",
      3, [661, 662, 663], max_len=2.6),
    s("pipe_knock", "shot", "impact",
      "Water hammer in a big pipe on a wall: two dull heavy knocks with a hollow ring",
      3, [671, 672, 673, 674], keep=2, max_len=1.2),
    s("water_cough", "shot", "puzzle",
      "A tap coughing and spitting air and water in bursts before it runs",
      3.5, [681, 682, 683], max_len=2.6),
    s("glass_clink", "shot", "body",
      "Glass light bulbs on a hanging cable swinging and clinking softly against each other",
      3, [691, 692, 693], max_len=2.4),
    s("paper_whirl", "shot", "body",
      "A rush of wind in a big hall lifting sheets of paper, fluttering and rustling round and "
      "settling again",
      7, [701, 702, 703], max_len=6.5),
    s("bell_toll", "shot", "puzzle",
      "A large deep bronze bell struck once, very low slow toll humming for a long time",
      6, [711, 712, 713], max_len=5.5),
    s("duck_squeak", "shot", "body",
      "A rubber duck toy squeezed once, one short squeak",
      3, [721, 722, 723, 724], keep=2, max_len=0.5),
    s("board_twang", "shot", "puzzle",
      "A springboard over a swimming pool twanging and drumming after a dive, quick wooden "
      "flutter slowing to a stop",
      3, [731, 732, 733], max_len=2.2),
    s("flakes", "shot", "body",
      "Small flakes of plaster and paint pattering down onto a tiled floor, light dry patter",
      3.5, [741, 742, 743], max_len=2.8),
    s("locker_slosh", "shot", "puzzle",
      "A metal locker door creaking open and water lapping and sloshing inside the box",
      3.5, [751, 752, 753], max_len=2.8),
    s("bucket_tip", "shot", "puzzle",
      "A big iron bucket full of water creaking on its pivot, tipping over and throwing out all "
      "its water with a heavy splash",
      4, [761, 762, 763], max_len=3.4),
    s("iron_groan", "shot", "puzzle",
      "The iron ribs and glass panes of a huge greenhouse groaning and creaking under pressure, "
      "slow deep metal creak",
      6, [771, 772, 773], max_len=5.5),
    s("wash_past", "shot", "body",
      "Something very large passing under water close by, a long low rush of water and many "
      "bubbles rising and fading",
      9, [781, 782, 783], max_len=8.5),
    s("whale_look", "shot", "puzzle",
      "One very long, very low, gentle hum of a whale close by under water, almost too deep to hear, "
      "swelling slowly and fading, calm, no clicks",
      8, [791, 792, 793, 794], max_len=7.0),
    s("pool_whistle", "shot", "puzzle",
      "A lifeguard blowing a plastic pea whistle once, one loud shrill trilling blast in a big "
      "empty tiled swimming hall, echoing away",
      3, [811, 812, 813, 814], max_len=2.6),
    s("castors", "shot", "body",
      "A plastic mop bucket on four small castor wheels rolling a short way over rough concrete, "
      "rattling and slowing to a stop",
      3, [821, 822, 823], max_len=2.2),
    s("glass_brush", "shot", "body",
      "Wet seaweed dragged slowly along a big pane of glass under water, soft rubbing and squeaking, "
      "small bubbles rising",
      6, [801, 802, 803], max_len=5.0),

    # --- The summer of 1936 --------------------------------------------------------------
    # What needs a recording. The applause, the waltz and the film's own crackle are made from
    # these and from notes by film.py.
    s("clap_glove", "steps", "body",
      "One person clapping slowly with thick soft gloves on, single muffled padded claps with "
      "silence between them, dry close indoor recording",
      6, [901, 902, 903, 904], keep=3, rate=22050),
    s("loop_roll", "loop", "machine",
      "A gigantic hollow rubber ball rolling slowly over a big wooden stage, deep soft continuous "
      "rumble with a slow wobble",
      12, [921, 922, 923], loop=6, rate=22050),
    s("film_on", "shot", "puzzle",
      "An old cinema projector clacked into gear with a lever, film leader ticking through, motor "
      "spinning up quickly",
      3, [931, 932, 933], max_len=1.8, rate=22050),
    s("film_off", "shot", "puzzle",
      "An old film projector switched off, motor spinning down, the loose end of the film "
      "flapping slower and slower",
      3, [941, 942, 943], max_len=2.0, rate=22050),
    s("sea_rise", "shot", "puzzle",
      "A whole sea rising in a big hall, one enormous slow wave swelling up from nothing, deep "
      "water surging and foaming, then settling",
      10, [951, 952, 953], max_len=9.0, rate=22050),
    s("canvas_rips", "shot", "puzzle",
      "A huge painted canvas theatre backdrop ripping open from top to bottom, long loud tearing "
      "of heavy cloth",
      4, [961, 962, 963], max_len=3.0, rate=22050),
    s("thunder_sheet", "shot", "puzzle",
      "A theatre thunder sheet, a big hanging sheet of thin steel shaken by hand, wobbling "
      "metallic thunder rolling and dying away",
      5, [971, 972, 973], max_len=4.6, rate=22050),
    s("piano_groan", "shot", "puzzle",
      "The wooden frame of a grand piano creaking slowly under its own weight, all its strings "
      "humming softly in sympathy",
      4, [981, 982, 983], max_len=3.2, rate=22050),
    s("piano_crash", "shot", "puzzle",
      "A grand piano dropped from a great height onto an iron safe, one enormous wooden crash and "
      "all the strings ringing out in a long jangling chord",
      6, [991, 992, 993, 994], max_len=5.4, rate=22050),
    s("piano_knock", "shot", "impact",
      "A grand piano bumping against a wall, one hollow heavy wooden thud and its bass strings "
      "ringing for a moment",
      3, [1001, 1002, 1003, 1004], keep=2, max_len=1.9, rate=22050),
    s("bed_springs", "shot", "puzzle",
      "Something very heavy landing on an old mattress, rusty bed springs boinging and squeaking "
      "to a rest",
      3, [1011, 1012, 1013], max_len=1.9, rate=22050),

    # --- Title ---------------------------------------------------------------------------
    s("title_sting", "shot", "title",
      "A soft warm low resonant swell with a gentle shimmering chime, calm and nostalgic, fading out",
      7, [281, 282, 283], max_len=6.5, mono=False),
    s("title_whoosh", "shot", "title",
      "A soft slow whoosh of air, gentle airy swoosh passing by",
      3, [284, 285, 286], max_len=2.5, mono=False),
]
