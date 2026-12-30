# Sources of `assets/miniature`

Everything here was made for this project. Sets are three files: `_albedo`, `_height` and
`_roughness`.

| File | What | How it was made |
| --- | --- | --- |
| `beam_*` | sawn softwood of the roof beams | picture generated with an image model, made to tile and split into its maps by a script |
| `boards_*` | new pine floorboards | the same |
| `oldboards_*` | the same floor after fifty years | the same |
| `plaster_*` | flaking whitewash | the same |
| `sheet_*` | cotton dust sheet | picture generated with an image model, made to tile and split into its maps, then upgraded to 1024px woven linen micro-detail by `tools/enhance_sheet.py` |
| `sponge_*` | dyed sponge, for the trees | the same |
| `sky.jpg` | the painted sky behind the set | picture generated with an image model, contrast evened out |
| `curtain.jpg`, `curtain_glow.jpg` | the curtain that turns into clouds, and how much it glows | painted by `tools/cloths.py` |
| `tunnel.jpg` | the way out as somebody painted it on the wall | painted by `tools/cloths.py` |
| `tunnel_dark.png` | how dark the end of that tunnel is | painted by `tools/cloths.py` |
| `gloom.png` | how dark it gets in the slides | painted by `tools/cloths.py` |
| `beam_light.jpg` | dust in the light of the projector | painted by `tools/cloths.py` |
| `curtain_far.png`, `clouds.png` | the end of the curtain and the clouds it comes apart into | cut out of `sky.jpg` by `tools/clouds.py` |
| `fresh_*` | new plaster with the laths showing through | drawn by `tools/walls.py` |
| `lining_*` | limewashed boards under the roof | drawn by `tools/walls.py` |
| `gloss_*` | gloss paint on the window's wood | drawn by `tools/walls.py` |
| `wall_marks.png` | damp stains, and a height line in pencil | drawn by `tools/walls.py` |
| `snow.png` | snow that runs out at its edge | drawn by `tools/walls.py` |
| `hand_shadow.png` | the shadow of the hand over the skylight | drawn by `tools/hand_shadow.py` |
| `ground.jpg` | meadow, paths and sand of the model, seen from above | put together by `tools/ground.py` from the grass of `assets/greenhouse` and the meadow of `assets/links` |
| `slates_*` | the slates of the loft's roof | drawn by `tools/ground.py` |
| `flats_*` | the same sixteen for the set outside: plywood, canvas, crepe paper, coach paint, wool and oilskin | drawn by `tools/flats.py` |
| `plywood_*` | sheets of painted plywood, for the cinema of the set | drawn by `tools/flats.py` |
| `matting.jpg`, `matting_height.jpg` | the grass matting on the ground of the set | drawn by `tools/flats.py` |
| `pour.png`, `pour_water.png`, `pool.jpg` | the ropes of paint and of water, and the pool the paint makes | painted by `tools/pour.py` |
| `paints_*` | sixteen swatches of poster paint for the model | drawn by `tools/paints.py` |

Everything else in the room is modelled in code or uses the sets of the other rooms.
