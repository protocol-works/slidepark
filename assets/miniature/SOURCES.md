# Sources of `assets/miniature`

Everything here was made for this project. Sets are three files: `_albedo`, `_height` and
`_roughness`.

| File | What | How it was made |
| --- | --- | --- |
| `beam_*` | sawn softwood of the roof beams | picture generated with an image model, made to tile and split into its maps by a script |
| `boards_*` | new pine floorboards | the same |
| `oldboards_*` | the same floor after fifty years | the same |
| `plaster_*` | flaking whitewash | the same |
| `sheet_*` | cotton dust sheet | the same |
| `sponge_*` | dyed sponge, for the trees | the same |
| `sky.jpg` | the painted sky behind the set | picture generated with an image model, contrast evened out |
| `curtain.jpg`, `curtain_glow.jpg` | the curtain that turns into clouds, and how much it glows | painted by `tools/cloths.py` |
| `tunnel.jpg` | the way out as somebody painted it on the wall | painted by `tools/cloths.py` |
| `fresh_*` | new plaster | drawn by `tools/cloths.py` |
| `ground.jpg` | meadow, paths and sand of the model, seen from above | put together by `tools/ground.py` from the grass of `assets/greenhouse` and the meadow of `assets/links` |
| `slates_*` | the slates of the loft's roof | drawn by `tools/ground.py` |
| `paints_*` | sixteen swatches of poster paint for the model | drawn by `tools/paints.py` |

Everything else in the room is modelled in code or uses the sets of the other rooms.
