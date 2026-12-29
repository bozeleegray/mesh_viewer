# dnd-maps: layered plotter battle maps

Layered (Optional Content Group) PDF battle maps for a 42 in roll plotter, compatible with the
`dnd-minis` printed figures and buildings. Specification: issue #399; map set: issue #423.

## Sheet and grid
- ARCH E, 36 x 48 in landscape (3456 x 2592 pt). Plot at **100 %** (no fit-to-page); the 100 mm and
  4 in scale-check bars on layer 15 confirm the scale.
- 1 in grid (25.4 mm): a 25 mm base fits one square or one hex, a Large 50 mm base fills 2 x 2.
- Playable area 46 x 34 squares, columns A..AT, rows 1..34, 1 in border; nothing but crop marks
  (layer 20) within 0.5 in of the sheet edge.
- `--paper roll42` builds a 42 x 60 in page with the same 46 x 34 grid centred (wider border); ARCH E
  is the acceptance target.

## Layers
The layers of #399 (01 Terrain - full color ... 20 Print aids), plus toolkit layer
`21 Rules - grid-exact edges` (off by default; #469) and `22 Building interiors` (on by default
since #475; #471). Layer 22 is painted straight after layer 04, so roofs, grid, labels, building keys and DM markers
stay on top of the interiors (#1457). 01/02 form a radio group; 18/19 (DM) are off and never printed by default. Map-specific layers
would be numbered 23+. Numbers 16 (Legend) and 17 (Beginner guide) are retired (#708): see below.

## Reference sheets (#708)
The plotted map carries only table content (terrain, grid, title cartouche, scale bar and scale-check
bars, DM markers on 18/19). Everything a reader consults rather than plays on is printed on US Letter
portrait sheets built by `src/sheets.py` alongside each map:
- `pdf/<key>_player_sheet.pdf`: legend (only entries the map uses, #1407), lighting key and note, the general beginner guide, and the
  map's tips (`beginner: callouts: [{near: <cell or region>, text}]`), each with its grid reference.
- `pdf/<key>_dm_sheet.pdf`: secrets and traps with their squares, `encounter_text`, the figure roster
  with start squares, and party start points. Keep it away from players.
The YAML keys `layout.legend`, `lighting.legend`, `beginner.general`, `dm_notes` and
`encounter_notes` (on-map box positions) are no longer used.

## Structures and interiors (#471)
`src/structures.py` draws built things in the same hand-inked style as the terrain of #469
(`maplib/style.py`): on layer 01 it paints paved squares (irregular flagstones with a darker edge wash, #472), palisade stakes, hedges and crop rows (before
trees and the vignette); layer 04 draws each footprint with a door step; layer 05 draws hipped roofs
textured as thatch, shingle or stone, with chimneys and special tops for wells, stalls, windmills,
towers, bridges and gates; layer 22 draws a floor plan inside each footprint (stone or timber walls,
door gaps, plank or flagstone floor, furniture chosen from the building key). Props on layer 03
(bridges, lanterns, barrels, crates) use the same ink-and-shadow style.
Since #475 layer 04 is an outline with corner ticks (no fill) so the interiors show through, and
roofs and interiors cast shadows whose length follows building height (tower and windmill longest,
stalls and wells shortest), with a contact shadow at the wall base and occlusion along inner walls.

## Set dressing (#475)
`src/dressing.py` places small props so a map reads as lived in. With `auto_dressing: true` in the
map YAML it draws worn dirt paths from each door to the nearest road (layer 01), yard props chosen by
building type (woodpiles, laundry lines, kitchen gardens, beehives, chickens, troughs, hay ...;
layer 03) and a seeded scatter of flowers, rocks and stumps. A `dressing:` list adds hand-placed set
pieces: `{prop: <name>, at: [gx, gy] | <cell>, rot: <deg>, ...prop options}`. Props live in
`src/props_village.py` and `src/props_nature.py` (`PROPS` dicts). Auto props never touch blocked,
door or marker squares or roads; `check_pdf.py` fails a hand-placed prop on such a square
unless it carries `on_road: true` (roads, cobbles) or `over_blocked: true` (water, deliberate overlap).

## Natural terrain (#469)
Terrain art is drawn with natural, noise-displaced edges, ground texture, relief shading, clustered
trees of varied size with shadows, flow lines and ruts. The **rules raster** is separate: a square is
water, trail, bank etc. when its centre lies inside the smooth (un-noised) shape, so drawn edges no
longer follow grid lines exactly. Layer 03 marks every difficult square with a corner triangle, and
layer 21 outlines the exact squares of difficult terrain (brown dashed), water (blue dashed) and
blocked terrain (solid, trees crossed).

YAML terrain shapes, in continuous grid positions `[x, y]` (squares; x east, y south; square C4 has
its centre at `[2.5, 3.5]`):
- `curve: [[x, y], ...]` with `width` (and optional `width_var`): spline path (trails, streams).
- `poly: [[x, y], ...]`: closed spline outline (ridges, clearings, ponds).
- `blobs: [{center: [x, y], radius: r or [rx, ry]}]`: irregular patches.
- `band_of: <area name>` with `width`: band inside another area (a bank around a ridge).
- `elevation: [{terrain: <area name>, height, bank}]` for contours and shading of a natural area.
Cell forms (`rect`, `rects`, `ring`, `path`, `cells`) still work and get natural edges for natural
kinds (`ORGANIC` in `mapdata.py`); built kinds such as cobbles, palisades and fields stay crisp.

## Free-form landscapes (#417)
The grid is an overlay: it measures distance and carries the rules, while the landscape is drawn
free-form. `river_ford` is built this way; the same keys work for any map.
- `trees: {placement: free, spacing, radius: [min, max], density: {...}}`: trees at off-grid positions
  (dart throwing, spacing scaled by crown size, groves from low-frequency noise). Crowns overlap into
  woods; for the rules a tree blocks only the square that holds its trunk. Without `placement: free`
  the one-tree-per-square placement is unchanged.
- `rules_overlay: true`: difficult-terrain corner triangles move from layer 03 to layer 21, and grid-placed
  ford stepping stones are not drawn; the legend and beginner guide on the player sheet say so.
- `within: <area name>` clips a natural shape to another (a ford or deep channel inside the river).
- `render:` on a terrain area selects free-form art in `src/wild.py`: `river` (sandy, pebbled shallows,
  cut banks where the channel meets the shore), `channel` (soft-edged deep water, flow lines), `ford`
  (an irregular shoal wider than the rules band, riffles, cobbles), `gravel`, `reeds`, `mud`, `paved`
  (an overgrown old road with kerbs), `hill` and `slope` (a grassy rise and its turf bank).
- New terrain kinds: `reeds` (difficult, lightly obscured) and `gravel` (normal ground).
- Layer 03 features `stone_bridge` (`broken: n|s`, piers with cutwaters), `masonry`, `ruin_shack`,
  `statue_head`, `waystone`, `weir`; `current:` flow arrows; `wildlife:` (heron, fish).
- Layer 06 `soundings:` (water depth labels); layer 07 `lighting: {fog: true}` adds fog banks.
- `pieces:` optional printed pieces: dashed footprint on layer 04, top on layer 05; `check_pdf.py` checks
  the size against `footprints.yaml`.
- Detail-only dnd-minis figures (for example `lizardfolk`, `giant_frog`) take their base size from the
  model's `META["diam"]`.

## Sea caves and coast (#421)
`src/coast.py` adds coast art selected with `render:` on a terrain area: `sea` (open water with swell lines
and whitecaps, darker offshore), `surf` (sandy shallows), `beach` (wet sand, ripples, wrack line, foam lace;
`wrack:` sets the high-water distance), `rock_pool` and `beach_rocks` (new kinds, both difficult), `cliff`
(a face band below the `top:` edge points), `headland` (solid rock with cliff faces where it meets water or
beach; `top:` names the cliff-top area that gets no face), `cave_floor` (all cave floors and passages draw as
one complex with an inked wall line) and `cave_water`. Layer 03 features: `cliff_stair`, `dock`, `wreck`.
Layer 07 zones also take `areas:` (named terrain) and `minus:`.
Map-specific layers: `layers_for(model)` in `layers.py` appends a layer numbered 23+ when the map YAML has
its key. `tide:` adds `23 Tide - high water` (off by default): `flood:` lists `poly`, `curve` or
`area: <name>` shapes, drawn as water with a dashed high-water line, plus optional `labels`. Maps with a tide
layer also get a fourth preview, `previews/<key>_tide.png`. `low_tide:` adds `24 Tide - low water` (off): `expose:` takes the same
shapes and draws them as wet sand with a dashed low-water line (preview `<key>_lowtide.png`). Offshore
renders (#914): `reef` and `kelp` (new kinds: reef awash, difficult; kelp, deep water and lightly
obscured), `stack` (sea stack on a `rock_wall` area) and `sandbar` (a causeway under shallow water).
Features `ship` (deck passable; masts listed in `solid`, a key any feature may carry for blocking
squares inside a passable footprint), `blowhole` and `hoist`; `ruin_shack` takes `barrier: false`. (#421 asked for the tide on layer 21, which is
the toolkit rules layer since #469, so it is 23.)

## Camps and firelight (#44)
`src/camp.py` adds camp art. Terrain kind `stakes` (half cover, difficult, does not block) with
`render: stakes` draws a waist-high palisade along a `curve`, leaning away from the `inside:` point.
`render: packed` on `trail` areas draws them as one patch of dirt without inner edges. Layer 03 features:
- `tent` (`door: n|s|e|w`, `canvas: canvas|hide|red`, `furnish: crew|stores|captain`): cut open on layer 03, so
  figures and DM markers inside stay visible; layer 05 closes the canvas.
- `lookout` (`ladder:` side, `ladder_at:`, `height:`; outlined on layer 06), `wagon` (2 x 3, shafts north),
  `horse_line`, `pen` (`door:` side of the locked gate), `fire_pit`; dressing prop `weapon_rack`.

`lighting: {lights: [{at: [x, y], bright: r, dim: r}]}` (radii in squares) makes layer 07 a night view: bright
and dim circles round each light, darkness elsewhere. Features with `blocks_sight: true` cast shadows and are dark
inside. Such maps get a further preview, `previews/<key>_night.png` (layers 05 and 07 on).

## Hilltop ruins (#46)
`src/ruin.py` adds ruin and hill art. New terrain kinds: `wall_high` (standing wall: three-quarters cover, blocks
movement, casts shadows on layer 07), `wall_low` (broken wall: half cover, difficult, figures can stand on it) and
`rubble` (difficult). New straight-edged shapes: `line: [[x, y], ...]` with `width` (rules squares) and `art_width`
(drawn width), `outline: [[x, y], ...]`, and `arc: {center, radii: [inner, outer], from, to}` (degrees, clockwise from
east; inner radius 0 gives a disc). A wall that crosses the grid diagonally needs `width: 1.45` (the default) to leave
no gap between its squares. Renders: `tier` (a 5 ft step of a hill; `ft:` sets its tone and its contour label on layer
06), `wall`, `rubble`, `yard`, `tower_floor`, `bramble`, `crag` and `den` (`mouth:` is the open side; layer 05 lays turf
over it). Layer 03 features: `old_well`, `broken_stair`, `fallen_wall` (`slabs: [[x, y, length, width, angle], ...]`)
and `nest`.

`lighting: {ambient: dim}` with `lights:` turns the night view of layer 07 into dusk: dim light everywhere outside the
bright circles, except in the terrain areas named in `dark_areas:`. The preview is then `previews/<key>_dusk.png`.

## Barrows and crypts (#45)
`src/crypt.py` adds two scenes on one sheet and crypt interiors. Terrain renders (`render:`):
- `mound` (on `grass`): turfed barrow with a kerb of stones, left open at `gap: [x, y, r]`; pair it with an
  `elevation: {terrain: ...}` entry for its contours.
- `carved_band` (on a `rock_wall` rect one square wide): interlace strip that divides the sheet.
- `crypt_rock` (on `rock_wall`): solid ground. `crypt_floor` (on `stone_floor` cell areas): flagstones with dressed
  walls; all such areas draw as one complex, so rooms and passages join without inner edges.

Layer 03 features: `barrow_door`, `standing_stone` (`facing:` degrees, `fallen: true`), `sarcophagus` (1 x 2,
`lid: effigy|spiral|broken`, `head: n|s|e|w`), `pillar`, `sealed_door`, `dais`, `cave_in`, `crypt_steps` (`down: e|w`)
and `floor_spiral`. `lighting: {tint: true}` shades the dim and dark zones of layer 07 as well as hatching them, and
adds the preview `previews/<key>_dark.png` (layer 07 on).

A false wall stays a blocked rock square, so the player view and layer 21 give nothing away; layer 18 marks it.

## Cliffs, chasms and canyons (#39, #43, #47)
`src/chasm.py` adds rock, open floors cut into it, and drops. Terrain renders (`render:`):
- Rock (on a `rock_wall` rect that covers the sheet, listed first): `cavern_rock`, `mesa` (banded sandstone;
  `levels: {ft: distance}` puts height lines on layer 06) and `alp` (mountain rock, snow toward the north).
- Floors: `cavern_floor`, `canyon`, `pass_road`, `scree`, `snow_chute`. All floor areas of a map draw as one surface. Rock rises
  from its edge; on `pass_road` maps it rises on the north side and drops away on the south side. `shelf: true` marks a
  ledge in a cliff face, whose north side drops.
- `abyss` (on `chasm`; `bottom: void|river|rocks`, `depth:` text at the `depth_at:` points on layer 06), `lip_ledge` (list it before the
  chasm, which cuts its open side), `isle`, `temple_floor`, `black_lake`, `lake_rim` (areas with the same `join:` name
  merge), `quicksand`, `flood_channel` (a `curve` with flow arrows).

New kinds: `scree`, `loose_snow` and `quicksand` (all difficult). `edge:` now also sets the art noise of areas given as cells.
Layer 03 features: `rock_bridge` and `rope_bridge` (east-west), `arch_bridge` and `rope_ladder` (north-south), `raft`, `roost`,
`rock_column`, `stalagmites`, `temple_front` (`door: [x0, x1]`), `colossus`, `altar`, `fallen_column`, `beacon`, `waterfall`.
Dressing props: `glowcaps`, `cactus`, `scrub`, `ox_skull`, `cairn`, `cold_brazier`.

`contours: [{ft, line | ring}]` draws hand-placed contours on layer 06. `lighting: {squall: [[x, y, rx, ry]]}` adds driven snow
to layer 07 and the preview `previews/<key>_squall.png`. `reveal: [regions]` on a secret outlines squares on layer 18 that the player view
does not show (a hidden room, a sunken causeway). `tag:` on a `pieces:` entry replaces the word "optional"; `""` leaves it out.

## Caves, mines and the underworld (#40, #41, #42)
`src/under.py` adds underground art. `underground: limestone|mine|fungal|sewer` selects the tones and switches the map to
cave rules: put one `rock_wall` area with `render: deep_rock` over the sheet first; every square that later areas open
draws as one complex with an inked wall line, and layer 07 is dark by default.
- Terrain renders: `cavern` (floors; cell areas and curves join without inner edges), `dark_water` (`water_shallow` and
  `water_deep` together), `wet_rock`, `stalagmites`, `rockfall` (on `rubble`), `lichen`, `spores`, `glow_pool`,
  `crevasse` (on `chasm`; `depth:`, `depth_at:` for layer 06), `shrine_floor` and `mountainside` (turf outside a mine).
- New terrain kinds: `stalagmites` (half cover, difficult), `wet_rock`, `sponge` and `spore_field` (difficult), `lichen`
  (normal ground).
- Layer 03 features: `column`, `rope_drop` (a step down to the south; `fall:` and `fall_foot:` for a waterfall), `webs`,
  `guano`, `rails` (`line:`, `stop: true`, `under: <rockfall area>`), `minecart`, `timbers`, `mine_shaft` (`ladder:`),
  `ore_vein`, `ore_heap`, `office`, `giant_mushroom` (the footprint is the stalk, the cap is art), `natural_bridge`,
  `shrine_altar`. The printed piece `mtn_mine_entrance` has its own roof and interior; a door with `open: true` leaves a
  gap without a leaf or step.
- `lighting: {lights: [{at: [x, y] | area: <name>, bright, dim, color}], dim: {areas: [...]}}`: radii in squares, measured
  from the edge of an `area`; rock and `blocks_sight` features stop light. Adds the preview `previews/<key>_dark.png`.
- `dm:` secrets take `tunnel: [[x, y], ...]`, a hidden one-square corridor drawn on layer 18 only. `difficult_note:` names
  the difficult terrain of the map in the beginner guide. `bare: true` on a `render: wall` area leaves out the turf.

## Infernal Citadel (#1447)
`src/infernal.py` adds the art of the Infernal Citadel set (#229): `base: ash` with these terrain renders:
- `basalt_floor` (on `basalt`; paved court, roads and causeway), `basalt_bank` (on `bank`; edge of a raised terrace),
  `lava_flow` (on `lava`), `ash_drift` (on `ash_drift`), `basalt_columns` (on `rock_wall`), `citadel_wall` (on
  `citadel_wall`; a ring one square thick at the size of the `hell_wall` modules).
- New terrain kinds: `ash` and `basalt` (normal ground), `ash_drift` (difficult), `lava` (blocks movement except on a
  bridge or causeway) and `citadel_wall` (blocks movement and sight).
- Layer 03 features: `glow_crack` (`at: [[x, y], ...]`), `avenue` (`rect`), `infernal_circle` (`center`, `radius`) and
  `basalt_steps` (`rect`, `down: n|s|e|w`).
- Dressing props: `hell_brazier`, `hanging_cage`, `iron_spikes`, `chain_posts`, `skull_heap`, `hell_banner`,
  `steam_vent` and `ingots`.

Every `hell_*` building key has its own roof (layer 05) and floor plan (layer 22) in `PLANS`. The plans of #230-#233,
#235 and #236 follow the finished models; the others follow the text of their issues and are to be compared with the
models later.
Building keys: `solid: true` marks scenery and wall modules without a door, `front: n|s|e|w` turns such a piece, and
`out: nw|ne|sw|se` is the outer corner of a corner module.

## Royal capital, Japan-inspired village and jungle temple city (#33, #34, #1634)
The buildings of these maps are cut from the finished models (see the next section): keys that start with `capital_`, `jp_` or `jungle_`. Their
colors are in `src/plans_capital.py`, `src/plans_japan.py` and `src/plans_jungle.py`, one module per set, which
`src/modelplan.py` loads.

`src/settings.py` registers the ground art: one module per setting (`src/capital.py`, `src/japan.py`, `src/jungle.py`) with the tables
`RENDERS`, `LOWINK`, `FEATURES`, `PROPS` and `LEGEND`; shared drawing code is in `src/artkit.py`. A legend entry is one line in
`LEGEND` and appears only on maps that use it. A new setting needs a module with these tables and its name in `MODULES`.
- Capital renders: `flagstones` (`tone: granite|ashlar|market|limestone`, `slab`), `avenue`, `setts`, `lawn`, `glacis`, `ward_cliff`, `canal`, `quay`,
  `parterre`, `box_hedge`, `gravel_walk`. Feature `canal_bridge`. Props: `street_lamp`, `city_statue`, `market_booth`, `topiary`,
  `flower_urn`, `carriage`, `royal_banner`, `barge`, `stone_well`, `sundial`, `pigeons`, `bollards`, `book_stall`, `street_stage`, `drain`.
- Japan renders: `street_earth` (`gutter: true`), `raked` (`stones: [[x, y, r], ...]`), `moss_garden`, `castle_court`, `paddy`
  (`stage: flooded|green|gold`), `dike`, `tea`, `bamboo`, `lotus_moat` (`lotus`: pads per square), `koi_pond`, `ishigaki` (stone rampart;
  `inner:` names the court it carries), `tiled_wall` (`line`). Feature `red_bridge`. Props: `stone_lantern`, `paper_lantern`, `sake_casks`,
  `food_stall`, `carp_streamers`, `parasol`, `votive_rack`, `water_basin`, `rice_rack`, `palanquin`, `drum`, `fish_rack`, `fox_statue`,
  `river_boat`, `clan_flag`, `buckets`.
- Jungle renders: `jungle_floor`, `village_earth`, `plaza`, `causeway`, `terrace` (`courses`, `tread`), `ruin_terrace`, `thicket`, `pool`,
  `milpa`. Features `ceiba` (give the trunk squares as `cells:` with `blocks: true`), `stela`, `vines` (`track`). `trees: {crowns: jungle}`
  draws the woods as mixed jungle crowns. Props: `broadleaf`, `bromeliad`, `maize_rack`, `canoe`, `hearth`, `macaw`, `incense_burner`,
  `stone_brazier`, `hammock`, `jaguar_statue`, `feather_line`, `fallen_giant`, `offerings`.
- Features for all three: `planted` (`style: lime|plane|cherry|maple|cacao|orchard|pine`, `radius`, `at`, `pit`), `steps` (`rect` or `box`,
  `down`, `treads`, `tone`), `inlay` (`style: compass|sun|arcane|garden`, `center`, `radius`) and `stepping` (`track`, `step`, `size`).
- New terrain kinds: `court` (normal ground), `flowerbed` and `paddy` (difficult).

Where a model has a passage one square wide (the capital's gatehouse and arch, the checkpoint, the shrine gate, the jungle gate,
the arched bridge and the rope bridge), a Large creature has to squeeze: the YAML routes through them are 1 square wide, and the Large
route of the jungle map starts inside its gate.

## Buildings cut from the models; arctic, coastal and desert villages (#32, #35, #36)
`src/modelplan.py` draws a building from its finished `dnd-minis` model instead of from a hand-written plan. It slices
the model horizontally and stacks the slices: layer 22 is the ground floor cut about 14 mm above the floor, layer 05
the complete model from above. Walls, doors, furniture and roofs therefore match the printed piece exactly.
- It is used for every key that starts with `arctic_`, `coast_`, `desert_`, `mtn_`, `swamp_` or `forest_` (not on an
  `underground` map: `mine_abandoned` keeps its hand-drawn mine entrance). `src/planstyles.py` holds what slices
  cannot tell: colors of walls, roofs, cloth and foliage, water, fires, lamps.
- `src/trace_plans.py` slices the models. `build_maps.py` starts it when a plan is missing (about 12 s for the 62
  models of the first three sets) and keeps the result in `plans/<hash of the model sources>/` (git-ignored; safe to delete).
- Building keys: `front: n|s|e|w` is the map side the model's front faces; a 3 x 1 piece with front `e` or `w` also needs
  `rot: 90`. A door may carry `at:` (exact place along its side, in squares) and `open: true` (no door leaf). A yellow arrow
  on layer 04 marks the way in, because the door itself often lies behind a yard.

`src/villages.py` adds the ground of the three villages:
- Arctic: `snowfield`, `snow_path` (on `trail`), `snowdrift` (on `loose_snow`), `sea_ice`, `thin_ice`, `lead` (on
  `water_deep`), `ice_wall`. Desert: `sand_ripples`, `packed_earth`, `sand_road` (on `road`), `dune`, `oasis_rim`,
  `oasis_pool`, `adobe_wall` (on `town_wall`). Coast: `breakwater` (on `stone_floor`).
- New terrain kinds: `sea_ice`, `thin_ice` and `packed_earth` (normal ground; thin ice is a hazard), `dune` (difficult),
  `ice_wall` and `town_wall` (block movement and sight).
- Layer 03 feature `palms` (`at: [[x, y], ...]`, `radius`). Dressing props: `sled`, `kayak`, `ice_blocks`, `pelts`,
  `fishing_net`, `crab_pots`, `buoy`, `lantern_post`, `rug`, `shade_cloth`, `date_palm`, `camel`, `fallen_block`.
- `lighting: beams: [{at, angle, spread, length}]` draws a cone of bright light (degrees clockwise from east) that no
  wall stops, such as a lighthouse beam. `auto_dressing: paths` draws door paths and scatter without yard props.

## Mountain, swamp and forest villages (#31, #37, #38)
`src/landscapes.py` adds the ground of three villages whose buildings also come from the models (sets #14, #29, #30):
- Mountain (`base: alpine`): `alpine` (`level: 0|1|2`, higher is barer), `cliff_band` (rock face falling to the south),
  `crag`, `mountain_road` (on `trail`, low stone walls), `flag_yard` (on `stone_floor`), `terrace_field` (on `field`,
  `crop: barley|cabbage|turnip|fallow`), `tarn` (`hot: true` for a hot spring), `snow_patch`, `ashlar_wall` (on
  `town_wall`).
- Swamp (`base: murk`): `murk` (shallows), `deep_murk` (`curve` and `width`), `islet` (firm ground), `mud_island`,
  `mire_path` (on `trail`, with runs of split logs).
- Forest (`base: moss_floor`): `moss`, `leaf_litter`, `clearing`, `root_tangle` (`heart: [x, y]`, `inner`), `fernbrake`
  (on `undergrowth`), `forest_track` (on `trail`), `brook` (on `stream`), `range_lane`.
- New terrain kinds: `alpine`, `islet` and `moss_floor` (normal ground), `crag`, `murk`, `hot_spring` and `root_tangle`
  (difficult), `deep_murk` (swim), `cliff_band` and `rock_step` (block movement).
- Layer 03 features: `canopy` (`at: [[x, y, r], ...]`, the crown of a great tree, clear enough to play under), `cascade`,
  `log_bridge`, `stepping_stones`, `ring_stones`, `rail_fence` (`line`, broken bays in `gaps`), `cable_landing` and
  `bridge_ends` (posts and a dashed outline where a bridge of layer 05 crosses).
  Layer 05 features: `plank_bridge` and `cableway` (`from`, `to`, `pylons`, `basket`).
- `raised: 30` on a building draws its outline and "+30 ft" on layer 06. `lighting: fog: [area names]` lays fog banks over
  the named areas. `trees: style: cypress | grove` draws cypresses with dead snags, or a mixed old wood.
- Dressing props: `ore_cart`, `ore_pile`, `rune_stone`, `goat`, `elk`, `punt`, `eel_traps`, `skull_post`, `mossy_log`,
  `toadstools`, `glow_shrooms`, `fern`, `tree_lantern`, `stone_blocks`, `statue`, `pennant`.
- `src/planstyles.py` keys added for these sets: `lift` (pieces taken off for the open plan), `low_paint` (ground under a
  raised floor), `planks` and `planks_over` (boards of a deck), `scatter`.

## City sewers and steppe nomad camp (#2377, #2375)
Two more modules of `src/settings.py`. A module may also have `LOWINK_DRAW` (render -> drawing function) where the low-ink
layer needs more than an outline and a hatch.

`src/sewer.py`, with `underground: sewer` (dark by default, straight brick walls stop the light):
- Renders `sewer_ground` (on a `rock_wall` rect over the sheet, listed first), `sewer_floor` (on `stone_floor`; walkways and rooms)
  and `sewage` (on `water_shallow` or `water_deep`; `flow: ew|ns`, `deep: true` for a cistern, `edge: 0`). All floors and channels
  draw as one complex with a brick wall round it.
- Features `planks` (`rect`, `along: ew|ns`, `rotten: true`; use with `passable: true`), `sewer_grate` (`line`), `outfall` (`at`, `dir`)
  and `manhole` (`at`). Props `refuse`, `slime`, `candle_ring`, `strongbox`.

`src/steppe.py`, for the Steppe Nomad Camp set (#162):
- Renders `steppe_grass` (on `grass`) and `camp_earth` (on `packed_earth`; all areas draw as one patch, `ruts: true` adds wheel ruts
  to a `curve:`). Props `horse` (`coat: 0..5`), `horse_standard`, `sheep` (`n`), `round_rug`, `saddle_rack`, `hay_heap`.
- `PLANS` has a roof and a floor plan for every `steppe_*` key but the stake wall (#187). They follow the descriptions in
  `dnd-minis/src/village/steppe_*.py`, not slices of the models, and are to be compared with the models later.

`rock_legend: "..."` in a map replaces the legend text of `cavern_rock` ("Cave rock: ...") where the rock is something else, as in
`pass_volcanic`.

## Build and check
```
pip install -r requirements.txt          # includes shapely          # pdftoppm (poppler-utils) is needed for previews
cd dnd-maps/src
python build_maps.py --previews trail_forest_ambush   # all maps if no key is given
python check_pdf.py trail_forest_ambush
```
Outputs: `pdf/<key>.pdf`, `pdf/<key>_player_sheet.pdf`, `pdf/<key>_dm_sheet.pdf` (git-ignored),
`previews/<key>_player.png`, `_dm.png`, `_hex_lowink.png` (20 dpi) and `_player_sheet.png`,
`_dm_sheet.png` (page 1, 50 dpi). Only `_player.png` is committed, for the catalog of Mesh Viewer; the others are
git-ignored. Rebuilds are byte-stable: all randomness is seeded from the map key.

`check_pdf.py` verifies page size, layer names/order/defaults, the radio group, DM print state, the
scale-check bars (measured from the PDF content stream, 100.0 mm +/- 0.1 mm), an empty plotter margin
on every layer but 20, and from the YAML: footprint sizes (`footprints.yaml`), encounter keys and
base sizes (read from `dnd-minis/src/catalog.py` and `minilib.py`), free 2 x 2 blocks for Large
markers, route widths on a cell-occupancy raster, and that both reference sheets exist with US Letter
pages.

`--previews` also notes in `previews/models.json` which state of the `dnd-minis` models a map shows. When a model has changed
since, `check_pdf.py` prints a warning with its key (#1675); rebuild the map and check the `doors` and `src/planstyles.py`
entries of that building, because neither follows a new layout.

## Files
- `src/maplib/` - grid geometry (`grid.py`), palette, halo text, vector symbol library.
- `src/mapdata.py` - YAML loader, terrain kinds, tree placement, movement raster, roster/prop registries.
- `src/layers.py` - one function per layer; `src/compose.py` - pikepdf OCG assembly;
  `src/sheets.py` - Letter player and DM reference sheets.
- `src/settings.py`, `src/artkit.py`, `src/capital.py`, `src/japan.py`, `src/jungle.py`, `src/sewer.py`, `src/steppe.py` - ground art of the
  capital, Japan, jungle, sewer and steppe maps (building sets #17, #18, #120 and #162).
- `maps/<key>.yaml` - one data file per map, in grid coordinates (see `trail_forest_ambush.yaml`).
- `footprints.yaml` - building sizes from the village set issues (Rustic Town #146 + #76, Infernal Citadel #229, Arctic Village #16,
  Coastal Fishing Village #27, Desert Oasis Town #28, Mountain Stone Town #14, Swamp Stilt Village #29, Forest Treetop
  Village #30, Steppe Nomad Camp #162).
- Village terrain kinds: `field` (normal), `hedge` and `palisade` (block movement); feature types
  `bridge` (plank deck, use with `passable: true`) and `lantern`.

## Maps
| Key | Issue | Status |
|---|---|---|
| `trail_forest_ambush` | #411 | built, checks pass |
| `village_rustic` | #402 | built, checks pass |
| `river_ford` | #417 | built, checks pass |
| `cave_sea` | #421 | built, checks pass |
| `camp_bandit` | #44 (this repository) | built, checks pass |
| `ruin_watchtower` | #46 (this repository) | built, checks pass |
| `crypt_barrow` | #45 (this repository) | built, checks pass |
| `pass_mountain` | #39 (this repository) | built, checks pass |
| `underworld_chasm` | #43 (this repository) | built, checks pass |
| `canyon_desert` | #47 (this repository) | built, checks pass |
| `cave_limestone` | #40 (this repository) | built, checks pass |
| `mine_abandoned` | #41 (this repository) | built, checks pass |
| `underworld_fungal` | #42 (this repository) | built, checks pass |
| `village_infernal` | #1447 (this repository) | built, checks pass |
| `village_capital` | #33 (this repository) | built, checks pass |
| `village_japan` | #34 (this repository) | built, checks pass |
| `village_jungle` | #1634 (this repository) | built, checks pass |
| `village_arctic` | #32 (this repository) | built, checks pass |
| `village_coastal` | #35 (this repository) | built, checks pass |
| `village_desert` | #36 (this repository) | built, checks pass |
| `village_mountain` | #31 (this repository) | built, checks pass |
| `village_swamp` | #37 (this repository) | built, checks pass |
| `village_forest` | #38 (this repository) | built, checks pass |
| `lake_frozen` | #2376 (this repository) | built, checks pass |
| `pass_volcanic` | #2378 (this repository) | built, checks pass |
| `sewer_city` | #2377 (this repository) | built, checks pass |
| `village_steppe` | #2375 (this repository) | built, checks pass |

## Manual checks still to do (once)
- Plot one map at 100 % on the real plotter: measure the scale-check bar and a 10-square run of grid
  (expected 254.0 mm); place a 25 mm base in a square and a hex and a 50 mm base on a 2 x 2 block.
- Open a PDF in Adobe Acrobat Reader and in a browser (pdf.js) and confirm the layers toggle.
