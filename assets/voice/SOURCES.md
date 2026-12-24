# Sources for `assets/voice`

- `*.ogg`: the narrator's lines, one file for each line of `src/narrator/`, named after it. They are
  **synthetic speech**: said by a computer in the voice of a real person, who agreed to that and to their being
  shipped with this game. The words were never spoken by them. Made for this project, offline, with
  [Qwen3-TTS-12Hz-1.7B-Base](https://huggingface.co/Qwen/Qwen3-TTS-12Hz-1.7B-Base) (Apache License 2.0).
  Ogg Vorbis, mono, 24 kHz.
- Please do not use them to imitate that person.

The recording that the voice was made from is not part of this repository.

## Loudness

How loud each line is, measured as it lies here (BS.1770, integrated over the line, and its true peak). Nothing has been
levelled after it: the 118 lines lie between -22.8 and -20.6 LUFS, half of them between -21.7 and -21.3, the middle one at
-21.6.

| Line | Seconds | LUFS | Peak, dBTP |
| --- | --- | --- | --- |
| `cistern-notes` | 3.0 | -21.7 | -6.2 |
| `cistern-up` | 1.8 | -22.3 | -4.4 |
| `cistern-wait` | 2.8 | -21.8 | -5.7 |
| `cutting-falls` | 2.5 | -21.6 | -6.8 |
| `cutting-photograph` | 1.9 | -21.5 | -5.9 |
| `cutting-pool` | 3.0 | -21.9 | -3.8 |
| `cutting-throw` | 3.0 | -21.5 | -5.4 |
| `deep-door` | 2.4 | -21.7 | -6.5 |
| `deep-marks` | 4.0 | -21.6 | -1.7 |
| `deep-plug` | 2.3 | -21.3 | -5.4 |
| `deep-shallow` | 2.5 | -20.9 | -6.2 |
| `dome-again` | 2.2 | -21.9 | -4.6 |
| `dome-atlas` | 2.3 | -22.2 | -4.9 |
| `dome-august` | 1.9 | -21.2 | -5.0 |
| `dome-colour` | 2.8 | -21.0 | -4.9 |
| `dome-desk` | 2.0 | -21.8 | -5.7 |
| `dome-early` | 2.6 | -22.5 | -5.9 |
| `dome-turn` | 2.8 | -21.8 | -6.3 |
| `dome-wheel` | 3.3 | -22.1 | -4.7 |
| `door-distance` | 2.8 | -22.1 | -4.2 |
| `door-last` | 2.1 | -21.3 | -3.5 |
| `door-plain` | 2.8 | -21.7 | -5.8 |
| `door-table` | 2.4 | -21.7 | -6.8 |
| `hall-floor` | 2.0 | -21.5 | -5.3 |
| `hall-full` | 3.4 | -21.5 | -5.8 |
| `hall-numbers` | 3.3 | -21.5 | -6.4 |
| `hall-plug` | 2.0 | -21.8 | -6.4 |
| `hall-rings` | 2.0 | -21.3 | -6.3 |
| `hall-strict` | 3.0 | -21.6 | -5.6 |
| `hall-three` | 2.1 | -21.1 | -5.4 |
| `hall-used` | 2.8 | -21.3 | -7.1 |
| `home-glint` | 2.1 | -22.4 | -7.5 |
| `home-whale` | 2.8 | -22.0 | -6.8 |
| `hotel-booked` | 2.4 | -21.3 | -6.6 |
| `hotel-light` | 3.0 | -20.8 | -4.5 |
| `hotel-piano` | 2.6 | -20.8 | -4.8 |
| `hotel-pot` | 3.7 | -21.4 | -4.2 |
| `hotel-tuned` | 1.6 | -21.4 | -8.7 |
| `house-gloves` | 2.6 | -22.5 | -4.7 |
| `house-insist` | 2.4 | -21.8 | -6.0 |
| `house-last` | 3.3 | -22.1 | -5.5 |
| `house-missed` | 1.6 | -21.5 | -4.9 |
| `house-painting` | 3.1 | -21.5 | -5.2 |
| `house-twice` | 3.0 | -21.2 | -4.0 |
| `house-waiting` | 1.6 | -20.6 | -5.9 |
| `late-all` | 3.2 | -22.1 | -4.3 |
| `late-board` | 2.4 | -21.4 | -6.0 |
| `late-bracket` | 2.8 | -21.5 | -3.4 |
| `late-cap` | 2.0 | -22.7 | -4.6 |
| `late-glasses` | 2.2 | -21.6 | -7.1 |
| `late-lost` | 2.8 | -21.6 | -4.0 |
| `lens-fits` | 3.2 | -21.3 | -3.9 |
| `palms-blue` | 3.6 | -21.5 | -6.5 |
| `palms-second` | 2.4 | -22.0 | -4.0 |
| `palms-taller` | 2.0 | -21.7 | -4.7 |
| `palms-wet` | 1.8 | -22.0 | -4.1 |
| `pier-floats` | 2.9 | -21.6 | -7.6 |
| `pier-follows` | 2.8 | -21.2 | -4.0 |
| `pier-lean` | 2.2 | -21.6 | -7.5 |
| `pier-round` | 3.8 | -21.2 | -3.9 |
| `pier-sky` | 1.2 | -21.6 | -3.6 |
| `pier-tower` | 2.8 | -21.3 | -2.4 |
| `ride-burnt` | 2.3 | -20.7 | -5.9 |
| `ride-ducks` | 2.0 | -21.1 | -4.6 |
| `ride-film` | 3.1 | -22.1 | -4.6 |
| `ride-frames` | 2.0 | -21.2 | -6.9 |
| `ride-hill` | 2.1 | -21.6 | -6.7 |
| `ride-lanes` | 2.0 | -21.7 | -6.1 |
| `ride-lights` | 2.5 | -21.7 | -6.3 |
| `ride-one` | 2.2 | -21.5 | -4.3 |
| `ride-picture` | 2.5 | -21.2 | -6.0 |
| `ride-ribs` | 1.6 | -21.1 | -8.1 |
| `ride-rose` | 2.4 | -21.6 | -6.2 |
| `ride-round` | 1.9 | -21.7 | -6.9 |
| `ride-swim` | 3.2 | -20.9 | -4.6 |
| `ride-three` | 3.6 | -21.6 | -4.2 |
| `ride-tram` | 2.7 | -21.4 | -5.0 |
| `ride-two` | 2.4 | -21.1 | -5.8 |
| `ride-waiter` | 2.8 | -21.2 | -5.0 |
| `ride-wrong` | 2.1 | -21.2 | -6.3 |
| `seats-film` | 2.8 | -21.1 | -6.3 |
| `seats-free` | 1.6 | -21.3 | -4.5 |
| `seats-light` | 2.5 | -21.4 | -7.0 |
| `seats-popcorn` | 1.3 | -22.8 | -7.2 |
| `seats-stay` | 2.8 | -21.8 | -4.5 |
| `shed-asleep` | 1.7 | -21.6 | -4.8 |
| `shed-foreman` | 2.5 | -21.6 | -5.0 |
| `shed-hum` | 1.5 | -21.4 | -4.5 |
| `shed-leaves` | 1.5 | -21.0 | -8.6 |
| `shed-oil` | 2.8 | -21.6 | -5.8 |
| `sky-bigger` | 3.5 | -21.7 | -3.0 |
| `sky-mouth` | 2.3 | -21.3 | -0.4 |
| `sky-net` | 2.5 | -21.5 | -6.1 |
| `sky-rises` | 2.4 | -21.6 | -5.3 |
| `sky-star` | 1.7 | -21.6 | -6.0 |
| `table-coat` | 1.9 | -21.3 | -5.6 |
| `table-drop` | 2.2 | -21.7 | -5.1 |
| `table-landed` | 2.4 | -21.7 | -6.0 |
| `table-roof` | 2.5 | -21.6 | -3.7 |
| `table-sorry` | 2.1 | -21.0 | -5.7 |
| `table-tree` | 3.0 | -21.1 | -6.4 |
| `terminus-ask` | 1.6 | -20.8 | -5.7 |
| `terminus-end` | 2.4 | -21.1 | -6.2 |
| `terminus-everybody` | 3.5 | -21.7 | -5.1 |
| `terminus-fish` | 2.4 | -21.7 | -6.5 |
| `terminus-knock` | 3.0 | -21.8 | -5.3 |
| `terminus-plant` | 3.8 | -21.2 | -1.9 |
| `terminus-steps` | 3.1 | -22.1 | -4.1 |
| `terminus-we` | 2.6 | -21.4 | -4.5 |
| `tram-all` | 1.8 | -21.0 | -5.9 |
| `tram-shoes` | 2.4 | -22.0 | -5.5 |
| `tram-stop` | 1.0 | -22.2 | -5.0 |
| `whale-finished` | 1.8 | -21.5 | -6.8 |
| `whale-spring` | 1.9 | -22.1 | -7.3 |
| `yous-leave` | 3.8 | -21.4 | -4.0 |
| `yous-robes` | 2.7 | -21.5 | -7.1 |
| `yous-turns` | 3.0 | -21.6 | -5.5 |
| `yous-wave` | 1.6 | -21.1 | -6.6 |
