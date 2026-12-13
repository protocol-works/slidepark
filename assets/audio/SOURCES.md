# Sound sources

Every sound here was generated locally with **Stable Audio 3 Small-SFX**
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
| `title_sting.flac` | A soft warm low resonant swell with a gentle shimmering chime, calm and nostalgic, fading out | 283 | 7 | 5.354 | -24.0 LUFS | -16.5 dBFS |
| `title_whoosh.flac` | A soft slow whoosh of air, gentle airy swoosh passing by | 286 | 3 | 2.024 | -24.0 LUFS | -14.3 dBFS |
