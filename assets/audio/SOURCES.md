# Sound sources

Every sound in the first table was generated locally with **Stable Audio 3 Small-SFX**
(`stabilityai/stable-audio-3-small-sfx`, model id `small-sfx`, 44.1 kHz stereo), run offline
on the CPU from a local checkout of Stability AI's `stable-audio-3` repository, with 8 sampling
steps and the fixed seeds below. The model weights and their outputs are covered by the
Stability AI Community License (see the model card); the inference code is MIT-licensed
(the checkout's `LICENSE`).

`tools/sounds.py` holds the prompts and seeds, `tools/generate.py` generates the candidates and
`tools/process.py` picks among them by measurement (nobody listened), then trims, loops
(equal-power crossfade of the end into the start), downmixes positional and one-shot sounds
to mono, levels them (BS.1770 loudness per category, peaks at most -1 dBFS) and encodes
16-bit FLAC with ffmpeg. Footstep variants are single steps cut from one generated walk.
What belongs to the summer of 1936 is at 22.05 kHz: nothing in it is higher, and it is half
the size. With names after REPORT.json only those are made, and their rows are printed.

Regenerate (about 15 minutes on an Apple laptop CPU):

```bash
cd <stable-audio-3 checkout>
HF_HUB_OFFLINE=1 .venv/bin/python <slidepark>/assets/audio/tools/generate.py RAW_DIR
.venv/bin/python <slidepark>/assets/audio/tools/process.py RAW_DIR <slidepark>/assets/audio REPORT.json
```

| File | Prompt | Seed | Generated (s) | Final (s) | Loudness | Peak |
| --- | --- | --- | --- | --- | --- | --- |
| `amb_observatory.flac` | Night wind whistling softly through a narrow slit in a large metal observatory dome, hollow resonant room tone, occasional faint wooden creaks, quiet, eerie, continuous ambience | 11 | 34 | loop, 26 | -26.0 LUFS | -17.2 dBFS |
| `amb_greenhouse.flac` | Inside a warm humid glasshouse: slow water drips falling into shallow pools, soft birdsong outside, faint insects buzzing, glass panes ticking in the heat, calm continuous ambience | 23 | 34 | loop, 28 | -29.1 LUFS | -1.0 dBFS |
| `amb_cinema.flac` | Room tone of a vast empty old theatre hall, very quiet, distant pigeons cooing high in the roof, occasional soft wing flutter, large reverberant space, continuous ambience | 32 | 34 | loop, 28 | -26.0 LUFS | -14.7 dBFS |
| `amb_depot.flac` | Large empty brick train shed ambience, pigeons cooing in the rafters, wind blowing through broken windows, a loose sheet of corrugated tin rattling now and then, continuous | 43 | 34 | loop, 28 | -26.0 LUFS | -5.9 dBFS |
| `amb_hillside.flac` | Warm summer evening countryside ambience, gentle breeze through grass and trees, distant birds singing, crickets chirping, calm continuous field recording | 52 | 34 | loop, 28 | -26.0 LUFS | -12.0 dBFS |
| `ride_flume.flac` | Continuous rushing water sliding fast down a fibreglass waterslide flume, steady sloshing torrent, close perspective | 63 | 14 | loop, 8 | -22.0 LUFS | -6.6 dBFS |
| `ride_tube.flac` | Hollow low droning resonance inside an enclosed plastic tube, airy rumble, steady continuous tone | 64 | 14 | loop, 10 | -22.0 LUFS | -11.6 dBFS |
| `ride_splash.flac` | A big splash of a person landing in a swimming pool at the bottom of a waterslide, water spray settling afterwards | 67 | 4 | 3.214 | -22.0 LUFS | -3.9 dBFS |
| `tram_motor.flac` | Steady electric tram traction motor hum, whine and low drone from under the floor of a moving old tram car, continuous | 72 | 12 | loop, 8 | -22.0 LUFS | -10.9 dBFS |
| `tram_clatter.flac` | Old tram wheels clattering rhythmically over rail joints, steady clickety-clack, running along the track at moderate speed, continuous | 74 | 12 | loop, 8 | -22.0 LUFS | -8.4 dBFS |
| `tram_bell.flac` | An old brass tram bell rung twice, clang clang, ringing out | 78 | 3 | 2.35 | -22.0 LUFS | -10.7 dBFS |
| `tram_door.flac` | An old wooden tram sliding door rolling shut and closing with a thump | 82 | 3 | 2.2 | -22.0 LUFS | -5.9 dBFS |
| `step_stone_1.flac` | Footsteps of a person walking slowly on a stone floor with leather shoes, single distinct steps, dry indoor recording | 102 | 6 | 0.5 | -28.1 LUFS | -1.0 dBFS |
| `step_stone_2.flac` | Footsteps of a person walking slowly on a stone floor with leather shoes, single distinct steps, dry indoor recording | 102 | 6 | 0.5 | -27.0 LUFS | -2.5 dBFS |
| `step_stone_3.flac` | Footsteps of a person walking slowly on a stone floor with leather shoes, single distinct steps, dry indoor recording | 102 | 6 | 0.5 | -27.0 LUFS | -1.7 dBFS |
| `step_stone_4.flac` | Footsteps of a person walking slowly on a stone floor with leather shoes, single distinct steps, dry indoor recording | 102 | 6 | 0.5 | -27.0 LUFS | -2.0 dBFS |
| `step_wood_1.flac` | Footsteps of a person walking slowly on old wooden floorboards with shoes, single distinct steps, indoor recording | 111 | 6 | 0.5 | -27.0 LUFS | -1.5 dBFS |
| `step_wood_2.flac` | Footsteps of a person walking slowly on old wooden floorboards with shoes, single distinct steps, indoor recording | 111 | 6 | 0.416 | -27.0 LUFS | -3.6 dBFS |
| `step_wood_3.flac` | Footsteps of a person walking slowly on old wooden floorboards with shoes, single distinct steps, indoor recording | 111 | 6 | 0.5 | -27.0 LUFS | -3.6 dBFS |
| `step_wood_4.flac` | Footsteps of a person walking slowly on old wooden floorboards with shoes, single distinct steps, indoor recording | 111 | 6 | 0.5 | -27.0 LUFS | -5.2 dBFS |
| `step_water_1.flac` | Footsteps of a person wading slowly through shallow water, single splashy steps, close recording | 123 | 6 | 0.386 | -27.0 LUFS | -5.5 dBFS |
| `step_water_2.flac` | Footsteps of a person wading slowly through shallow water, single splashy steps, close recording | 123 | 6 | 0.446 | -27.0 LUFS | -7.2 dBFS |
| `step_water_3.flac` | Footsteps of a person wading slowly through shallow water, single splashy steps, close recording | 123 | 6 | 0.316 | -27.0 LUFS | -3.4 dBFS |
| `step_water_4.flac` | Footsteps of a person wading slowly through shallow water, single splashy steps, close recording | 123 | 6 | 0.316 | -27.0 LUFS | -8.1 dBFS |
| `jump.flac` | A person pushing off to jump, short shoe scuff and clothing rustle | 133 | 3 | 0.8 | -25.0 LUFS | -7.6 dBFS |
| `land.flac` | A person landing on a hard floor after a small jump, heavy shoe thud | 134 | 3 | 0.9 | -25.0 LUFS | -2.1 dBFS |
| `land_water.flac` | Feet landing in shallow water after a small jump, short splash | 137 | 3 | 1.2 | -25.0 LUFS | -5.5 dBFS |
| `pickup.flac` | Picking up a small object from a table, quick hand grab and soft cloth rustle | 141 | 3 | 0.7 | -27.2 LUFS | -1.0 dBFS |
| `throw.flac` | A quick whoosh of a small object thrown through the air | 145 | 3 | 0.514 | -25.0 LUFS | -8.8 dBFS |
| `impact_metal_1.flac` | A metal object dropped onto a stone floor, single clank and short rattle | 152 | 3 | 1.1 | -22.0 LUFS | -6.7 dBFS |
| `impact_metal_2.flac` | A metal object dropped onto a stone floor, single clank and short rattle | 153 | 3 | 1.1 | -22.0 LUFS | -7.2 dBFS |
| `impact_wood_1.flac` | A heavy wooden object dropped onto a floor, single hollow knock | 157 | 3 | 0.9 | -23.3 LUFS | -1.0 dBFS |
| `impact_wood_2.flac` | A heavy wooden object dropped onto a floor, single hollow knock | 158 | 3 | 0.9 | -23.5 LUFS | -1.0 dBFS |
| `impact_soft_1.flac` | A book dropped onto a floor, single soft papery thud | 162 | 3 | 0.174 | -24.6 LUFS | -1.0 dBFS |
| `impact_soft_2.flac` | A book dropped onto a floor, single soft papery thud | 159 | 3 | 0.254 | -22.9 LUFS | -1.0 dBFS |
| `impact_ceramic_1.flac` | A small ceramic pot set down hard on a stone floor, single clay knock | 166 | 3 | 0.274 | -27.1 LUFS | -1.0 dBFS |
| `impact_ceramic_2.flac` | A small ceramic pot set down hard on a stone floor, single clay knock | 163 | 3 | 0.8 | -22.8 LUFS | -1.0 dBFS |
| `socket_clunk.flac` | A heavy metal part slotting into its mount, solid mechanical clunk | 172 | 3 | 1 | -22.1 LUFS | -1.0 dBFS |
| `valve_squeal.flac` | A rusty iron valve handwheel being turned slowly, continuous squealing metal grinding creak | 203 | 5 | loop, 2.5 | -24.0 LUFS | -6.7 dBFS |
| `valve_open.flac` | An old water valve opening, pipes groaning and knocking, then water starting to gush through | 205 | 5 | 4.5 | -21.0 LUFS | -4.2 dBFS |
| `barrier_creak.flac` | An old metal barrier arm creaking as it swings up slowly on a rusty pivot | 208 | 3 | 2.054 | -21.0 LUFS | -6.9 dBFS |
| `timber_laid.flac` | A heavy wooden plank laid down onto a wooden trough, solid knock and short scrape | 212 | 3 | 1.4 | -21.2 LUFS | -1.0 dBFS |
| `lever_clank.flac` | A big rusty iron lever pulled down, loud clank with a ratchet | 214 | 3 | 1.5 | -21.0 LUFS | -2.3 dBFS |
| `water_start.flac` | Water starting to flow, gurgling and then rushing along a wooden channel | 218 | 5 | 4.5 | -21.0 LUFS | -3.9 dBFS |
| `chain_swing.flac` | A heavy iron chain swinging loose and rattling | 223 | 3 | 2.2 | -21.0 LUFS | -2.1 dBFS |
| `film_can.flac` | A metal film canister set down into a metal cradle, tinny clatter | 224 | 3 | 1 | -22.6 LUFS | -1.0 dBFS |
| `hoist_chain.flac` | A chain hoist rattling as a load is pulled up, metal chain running through a pulley | 227 | 3.5 | 3 | -23.1 LUFS | -1.0 dBFS |
| `projector_start.flac` | A vintage film projector motor starting up and spinning up to speed, mechanical clicking | 233 | 3.5 | 3.2 | -21.0 LUFS | -2.7 dBFS |
| `shutter_up.flac` | A metal roller shutter rolling up, rattling slats | 234 | 3.5 | 3 | -21.0 LUFS | -8.9 dBFS |
| `fuse_seat.flac` | A porcelain fuse pushed firmly into its holder, ceramic clink and click | 241 | 3 | 0.9 | -21.1 LUFS | -1.0 dBFS |
| `knife_switch.flac` | A large electrical knife switch thrown shut, heavy metallic clunk with a short spark crackle | 246 | 3 | 0.444 | -21.5 LUFS | -1.0 dBFS |
| `power_on.flac` | Old electric lamps switching on one after another with relay clicks and a rising buzzing hum | 248 | 3.5 | 3.2 | -21.0 LUFS | -6.2 dBFS |
| `gate_slide.flac` | An old metal lattice gate folding open, rattling and squeaking | 252 | 3 | 1.774 | -21.0 LUFS | -9.0 dBFS |
| `loop_projector.flac` | A vintage film projector running, steady mechanical whirring and fast clicking of film sprockets | 262 | 12 | loop, 8 | -24.0 LUFS | -9.6 dBFS |
| `loop_water.flac` | A steady stream of water flowing and splashing along a channel, continuous running water | 265 | 12 | loop, 8 | -24.0 LUFS | -5.8 dBFS |
| `loop_hum.flac` | Steady electrical mains hum and soft buzz of an old transformer, continuous drone | 268 | 12 | loop, 8 | -24.0 LUFS | -8.7 dBFS |
| `amb_hall.flac` | Room tone of a low concrete basement at night: old fluorescent tubes buzzing steadily, a ventilation duct droning far away, a slow drip of water, continuous ambience | 402 | 34 | loop, 28 | -26.0 LUFS | -12.5 dBFS |
| `amb_whale.flac` | Inside a huge empty unfinished building: plastic sheeting stirring softly in a draught, deep slow groans echoing far away like a whale calling under water, continuous ambience | 411 | 34 | loop, 28 | -26.0 LUFS | -14.1 dBFS |
| `amb_cistern.flac` | Inside a vast underground brick water reservoir: single water drops falling with very long echoes, deep still air, continuous ambience | 422 | 34 | loop, 28 | -26.8 LUFS | -1.0 dBFS |
| `amb_deep_end.flac` | Underwater ambience at the bottom of a calm swimming pool, muffled low hum, faint slow bubbles, gentle water lapping on tiles above, continuous ambience | 433 | 34 | loop, 28 | -26.0 LUFS | -5.9 dBFS |
| `amb_sea.flac` | Calm evening sea at the end of an old pier, small waves lapping and slapping against wooden posts, a few gulls calling far away, light breeze, continuous field recording | 434 | 34 | loop, 28 | -26.0 LUFS | -6.6 dBFS |
| `goggles_on.flac` | An old tube television set being switched on: a chunky click, an electric thump and a short burst of static hiss | 442 | 3 | 1.6 | -21.0 LUFS | -4.0 dBFS |
| `goggles_off.flac` | An old tube television set being switched off: a click and a crackle of static dying away | 444 | 3 | 1.1 | -21.7 LUFS | -1.0 dBFS |
| `loop_static.flac` | Quiet hum and faint hiss of an old cathode ray tube television with no signal, continuous | 451 | 12 | loop, 8 | -24.0 LUFS | -12.3 dBFS |
| `impact_ball_1.flac` | An inflatable plastic beach ball bouncing once on a tiled floor, hollow light thump | 464 | 3 | 0.5 | -22.0 LUFS | -3.8 dBFS |
| `impact_ball_2.flac` | An inflatable plastic beach ball bouncing once on a tiled floor, hollow light thump | 461 | 3 | 0.5 | -23.9 LUFS | -1.0 dBFS |
| `impact_plastic_1.flac` | A light hollow plastic toy dropped on a tiled floor, single clack | 465 | 3 | 0.6 | -26.4 LUFS | -1.0 dBFS |
| `impact_plastic_2.flac` | A light hollow plastic toy dropped on a tiled floor, single clack | 467 | 3 | 0.6 | -27.0 LUFS | -1.0 dBFS |
| `splash_small_1.flac` | A small object dropped into a pool of water, single plop with a few drops after it | 471 | 3 | 1.4 | -22.4 LUFS | -1.0 dBFS |
| `splash_small_2.flac` | A small object dropped into a pool of water, single plop with a few drops after it | 472 | 3 | 1.124 | -26.3 LUFS | -1.0 dBFS |
| `bell_ring.flac` | A small brass bell struck once, bright clear ring fading slowly away | 482 | 4 | 2.47 | -21.0 LUFS | -3.8 dBFS |
| `toy_click.flac` | A stiff metal dial turned by one notch, single solid click | 492 | 3 | 0.5 | -22.7 LUFS | -1.0 dBFS |
| `pool_drain.flac` | Water draining out of a swimming pool through a big drain, swirling and gurgling, ending in a long sucking gulp | 501 | 8 | 7.11 | -21.0 LUFS | -3.6 dBFS |
| `pool_whirl.flac` | A huge whirlpool turning over the drain of a swimming pool as it empties, a deep steady swirling roar of water in a big tiled hall, slowly getting thinner and gurgling at the end | 506 | 27 | 26 | -21.0 LUFS | -5.0 dBFS |
| `grate_drag.flac` | A heavy iron grating dragged slowly over ceramic tiles, deep metal scrape, stopping | 508 | 4 | 3.164 | -21.0 LUFS | -7.0 dBFS |
| `site_hooter.flac` | An electric building site klaxon horn sounding one long harsh blast in a big empty hall, stopping and echoing away | 513 | 4 | 2.904 | -21.0 LUFS | -9.8 dBFS |
| `whale_answer.flac` | A blue whale calling under water, one very deep long moan that slides up and then down, slow and huge, with a long echo | 523 | 8 | 5.134 | -21.0 LUFS | -10.1 dBFS |
| `wet_slap.flac` | A soggy ceiling tile falling flat onto still water, one soft wet slap and a few drips | 601 | 3 | 1.3 | -23.8 LUFS | -1.0 dBFS |
| `step_bare_1.flac` | Bare wet feet walking slowly on a smooth concrete floor, soft single slapping steps, quiet indoor recording | 611 | 6 | 0.356 | -27.2 LUFS | -1.0 dBFS |
| `step_bare_2.flac` | Bare wet feet walking slowly on a smooth concrete floor, soft single slapping steps, quiet indoor recording | 611 | 6 | 0.306 | -27.0 LUFS | -1.1 dBFS |
| `step_bare_3.flac` | Bare wet feet walking slowly on a smooth concrete floor, soft single slapping steps, quiet indoor recording | 611 | 6 | 0.326 | -27.7 LUFS | -1.0 dBFS |
| `step_bare_4.flac` | Bare wet feet walking slowly on a smooth concrete floor, soft single slapping steps, quiet indoor recording | 611 | 6 | 0.406 | -27.2 LUFS | -1.0 dBFS |
| `drip_1.flac` | A single drop of water falling into a still basin, one soft round plink with a short echo | 622 | 3 | 1.2 | -27.0 LUFS | -5.8 dBFS |
| `drip_2.flac` | A single drop of water falling into a still basin, one soft round plink with a short echo | 623 | 3 | 1.2 | -27.0 LUFS | -6.8 dBFS |
| `slosh.flac` | A large mass of water sloshing slowly once from side to side in a pool, low and heavy | 633 | 4 | 3.2 | -25.0 LUFS | -10.5 dBFS |
| `tube_catch_1.flac` | An old fluorescent tube light flickering on: a few quiet electric ticks and a short buzz that settles | 644 | 3 | 1.6 | -25.0 LUFS | -5.7 dBFS |
| `tube_catch_2.flac` | An old fluorescent tube light flickering on: a few quiet electric ticks and a short buzz that settles | 643 | 3 | 1.6 | -25.0 LUFS | -3.1 dBFS |
| `impact_tin_1.flac` | An empty paint tin falling onto a concrete floor, light hollow tinny clatter | 654 | 3 | 1.114 | -23.0 LUFS | -1.0 dBFS |
| `impact_tin_2.flac` | An empty paint tin falling onto a concrete floor, light hollow tinny clatter | 652 | 3 | 1.2 | -23.9 LUFS | -1.0 dBFS |
| `ladder_over.flac` | An aluminium ladder sliding sideways along a wall and clattering to a stop against a metal board, rattling | 661 | 3 | 1.794 | -21.0 LUFS | -2.0 dBFS |
| `pipe_knock_1.flac` | Water hammer in a big pipe on a wall: two dull heavy knocks with a hollow ring | 671 | 3 | 1.2 | -22.0 LUFS | -2.9 dBFS |
| `pipe_knock_2.flac` | Water hammer in a big pipe on a wall: two dull heavy knocks with a hollow ring | 672 | 3 | 1.2 | -23.2 LUFS | -1.0 dBFS |
| `water_cough.flac` | A tap coughing and spitting air and water in bursts before it runs | 681 | 3.5 | 2.6 | -21.0 LUFS | -5.7 dBFS |
| `glass_clink.flac` | Glass light bulbs on a hanging cable swinging and clinking softly against each other | 691 | 3 | 2.134 | -25.0 LUFS | -3.6 dBFS |
| `paper_whirl.flac` | A rush of wind in a big hall lifting sheets of paper, fluttering and rustling round and settling again | 703 | 7 | 6.5 | -25.0 LUFS | -5.2 dBFS |
| `bell_toll.flac` | A large deep bronze bell struck once, very low slow toll humming for a long time | 713 | 6 | 4.694 | -21.0 LUFS | -7.2 dBFS |
| `duck_squeak_1.flac` | A rubber duck toy squeezed once, one short squeak | 723 | 3 | 0.5 | -25.0 LUFS | -10.0 dBFS |
| `duck_squeak_2.flac` | A rubber duck toy squeezed once, one short squeak | 724 | 3 | 0.5 | -25.0 LUFS | -10.9 dBFS |
| `board_twang.flac` | A springboard over a swimming pool twanging and drumming after a dive, quick wooden flutter slowing to a stop | 731 | 3 | 2.2 | -22.8 LUFS | -1.0 dBFS |
| `flakes.flac` | Small flakes of plaster and paint pattering down onto a tiled floor, light dry patter | 743 | 3.5 | 2.8 | -25.0 LUFS | -3.8 dBFS |
| `locker_slosh.flac` | A metal locker door creaking open and water lapping and sloshing inside the box | 751 | 3.5 | 2.8 | -21.0 LUFS | -5.3 dBFS |
| `bucket_tip.flac` | A big iron bucket full of water creaking on its pivot, tipping over and throwing out all its water with a heavy splash | 763 | 4 | 2.534 | -21.0 LUFS | -4.2 dBFS |
| `iron_groan.flac` | The iron ribs and glass panes of a huge greenhouse groaning and creaking under pressure, slow deep metal creak | 773 | 6 | 4.994 | -21.0 LUFS | -9.1 dBFS |
| `wash_past.flac` | Something very large passing under water close by, a long low rush of water and many bubbles rising and fading | 783 | 9 | 7.224 | -25.0 LUFS | -11.6 dBFS |
| `whale_look.flac` | One very long, very low, gentle hum of a whale close by under water, almost too deep to hear, swelling slowly and fading, calm, no clicks | 792 | 8 | 7 | -21.0 LUFS | -7.2 dBFS |
| `pool_whistle.flac` | A lifeguard blowing a plastic pea whistle once, one loud shrill trilling blast in a big empty tiled swimming hall, echoing away | 814 | 3 | 1.804 | -21.0 LUFS | -15.4 dBFS |
| `castors.flac` | A plastic mop bucket on four small castor wheels rolling a short way over rough concrete, rattling and slowing to a stop | 821 | 3 | 2.2 | -25.0 LUFS | -6.3 dBFS |
| `glass_brush.flac` | Wet seaweed dragged slowly along a big pane of glass under water, soft rubbing and squeaking, small bubbles rising | 802 | 6 | 5 | -25.0 LUFS | -12.9 dBFS |
| `clap_glove_1.flac` | One person clapping slowly with thick soft gloves on, single muffled padded claps with silence between them, dry close indoor recording | 903 | 6 | 0.5 | -25.9 LUFS | -1.0 dBFS |
| `clap_glove_2.flac` | One person clapping slowly with thick soft gloves on, single muffled padded claps with silence between them, dry close indoor recording | 903 | 6 | 0.446 | -25.5 LUFS | -1.0 dBFS |
| `clap_glove_3.flac` | One person clapping slowly with thick soft gloves on, single muffled padded claps with silence between them, dry close indoor recording | 903 | 6 | 0.5 | -26.8 LUFS | -1.0 dBFS |
| `loop_roll.flac` | A gigantic hollow rubber ball rolling slowly over a big wooden stage, deep soft continuous rumble with a slow wobble | 922 | 12 | loop, 6 | -24.0 LUFS | -6.4 dBFS |
| `film_on.flac` | An old cinema projector clacked into gear with a lever, film leader ticking through, motor spinning up quickly | 932 | 3 | 1.8 | -21.0 LUFS | -2.4 dBFS |
| `film_off.flac` | An old film projector switched off, motor spinning down, the loose end of the film flapping slower and slower | 941 | 3 | 2 | -21.0 LUFS | -3.7 dBFS |
| `sea_rise.flac` | A whole sea rising in a big hall, one enormous slow wave swelling up from nothing, deep water surging and foaming, then settling | 952 | 10 | 9 | -21.0 LUFS | -7.8 dBFS |
| `canvas_rips.flac` | A huge painted canvas theatre backdrop ripping open from top to bottom, long loud tearing of heavy cloth | 963 | 4 | 2.464 | -21.0 LUFS | -3.4 dBFS |
| `thunder_sheet.flac` | A theatre thunder sheet, a big hanging sheet of thin steel shaken by hand, wobbling metallic thunder rolling and dying away | 971 | 5 | 4.404 | -21.0 LUFS | -7.7 dBFS |
| `piano_groan.flac` | The wooden frame of a grand piano creaking slowly under its own weight, all its strings humming softly in sympathy | 982 | 4 | 3.2 | -21.0 LUFS | -5.7 dBFS |
| `piano_crash.flac` | A grand piano dropped from a great height onto an iron safe, one enormous wooden crash and all the strings ringing out in a long jangling chord | 992 | 6 | 4.644 | -21.0 LUFS | -6.7 dBFS |
| `piano_knock_1.flac` | A grand piano bumping against a wall, one hollow heavy wooden thud and its bass strings ringing for a moment | 1001 | 3 | 0.904 | -22.0 LUFS | -1.4 dBFS |
| `piano_knock_2.flac` | A grand piano bumping against a wall, one hollow heavy wooden thud and its bass strings ringing for a moment | 1004 | 3 | 0.804 | -22.0 LUFS | -1.6 dBFS |
| `bed_springs.flac` | Something very heavy landing on an old mattress, rusty bed springs boinging and squeaking to a rest | 1013 | 3 | 1.9 | -22.2 LUFS | -1.0 dBFS |
| `title_sting.flac` | A soft warm low resonant swell with a gentle shimmering chime, calm and nostalgic, fading out | 283 | 7 | 5.354 | -24.0 LUFS | -16.5 dBFS |
| `title_whoosh.flac` | A soft slow whoosh of air, gentle airy swoosh passing by | 286 | 3 | 2.024 | -24.0 LUFS | -14.3 dBFS |

## Computed

These are not generated but computed by `tools/film.py` (NumPy, fixed seeds, 22.05 kHz), which runs
after `process.py` and reads two of the sounds above:

```bash
.venv/bin/python <slidepark>/assets/audio/tools/film.py <slidepark>/assets/audio
```

The waltz was written for this game, sixteen bars in F that stand as a table in that script; it is no
known tune, and no recording of anybody's playing is in it. The loops are laid out on a circle, so
they have no seam.

| File | What it is | Final (s) | Loudness | Peak |
| --- | --- | --- | --- | --- |
| `amb_film.flac` | The projector (`loop_projector.flac`) through the wall of its booth, hiss, and synthetic dust and scratches | loop, 16 | -28.0 LUFS | -15.1 dBFS |
| `loop_gate.flac` | Film running through a gate, 24 pictures a second: synthetic claw, plate and flutter | loop, 6 | -24.0 LUFS | -5.5 dBFS |
| `loop_gloves.flac` | Six people in gloves who clap, mixed from `clap_glove_1..3.flac` | loop, 6 | -26.0 LUFS | -2.9 dBFS |
| `loop_applause.flac` | Ninety-five of them, more than half at the back of the house, mixed from the same | loop, 9 | -23.0 LUFS | -9.2 dBFS |
| `loop_waltz.flac` | The waltz on a synthetic piano, from a worn gramophone record | loop, 29.76 | -24.0 LUFS | -11.6 dBFS |
| `piano_waltz.flac` | Its first two bars by the piano itself, and a last chord | 5.62 | -21.0 LUFS | -8.4 dBFS |
| `piano_note.flac` | One low key of the same piano | 3.4 | -21.0 LUFS | -10.0 dBFS |

The song the queue for the late tram waits with is computed by `tools/summer.py` (NumPy, fixed seeds,
22.05 kHz, packed with `flac`), which needs none of the other files:

```bash
python3 assets/audio/tools/summer.py assets/audio
```

It was written for this game, four chords and a tune that stand as tables in that script; it is no known
song, and there is no sample in it.

| File | What it is | Final (s) | RMS | Peak |
| --- | --- | --- | --- | --- |
| `summer_song.flac` | Sixteen beats of it out of a boombox; what rings on at the end does so over the beginning | loop, 8.42 | -17.1 dBFS | -4.2 dBFS |
| `summer_thin.flac` | The same as others hear it out of headphones | loop, 8.42 | -28.1 dBFS | -10.5 dBFS |

What the last lap is played on is made by `tools/late.py` (NumPy, fixed seeds, 22.05 kHz, packed with `flac`), which
reads some of the sounds above:

```bash
python3 assets/audio/tools/late.py assets/audio
```

These three are computed, and nobody's recording is in them:

| File | What it is | Final (s) | Loudness | Peak |
| --- | --- | --- | --- | --- |
| `loop_glass.flac` | The four chords of that song, four times as slow and a tone higher, on glasses that are stroked | loop, 33.68 | -26.0 LUFS | -13.8 dBFS |
| `tone_glass.flac` | One A, almost pure, that is played at any height | loop, 1 | -26.0 LUFS | -22.4 dBFS |
| `amb_high.flac` | The air over the clouds: pink noise in a narrow band, with two slow swells | loop, 28 | -32.0 LUFS | -18.4 dBFS |

These three are mixed from sounds of the first table, which Stable Audio 3 Small-SFX has generated, so the Stability AI
Community License covers them as it does those:

| File | What it is | Made from | Final (s) | Loudness | Peak |
| --- | --- | --- | --- | --- | --- |
| `amb_bath.flac` | Drops and their echo in a tiled hall, and water behind the tiles | `amb_cistern.flac`, `loop_water.flac` | loop, 28 | -30.0 LUFS | -16.9 dBFS |
| `amb_shallows.flac` | Laps of a hand's breadth of water on a sand bank | `slosh.flac`, `drip_1..2.flac`, `loop_water.flac` | loop, 24 | -32.0 LUFS | -20.8 dBFS |
| `loop_robes.flac` | Ten pairs of slippers on tiles, and computed cloth round them | `step_bare_1..4.flac` | loop, 6 | -26.0 LUFS | -14.0 dBFS |
