# D&D models in Rust

Signed-distance modeling kernel and the models built with it. The Python programs in `dnd-minis/` call it through
`dnd-minis/src/detailkit/rustmodel.py`, then engrave, validate and tag the result as before. Mesh Viewer contains
this crate: it draws the catalog pictures and the 3D view of these models itself (`src/figures.rs`) and creates their STL files
without Python, and the Python
programs run it as `mesh_viewer --dnd-model`, so its users need no Rust.

Building needs git, cmake and a C++ compiler besides Rust 1.85: [`manifold-csg`](https://crates.io/crates/manifold-csg)
compiles the Manifold library.

    cargo run --release -p dnd-models -- list
    cargo run --release -p dnd-models -- build KEY [--draft] [--fdm] --out FILE
    cargo run --release -p dnd-models -- export wolf --name Wolf --base 25 --size M --out FOLDER
    cargo run --release -p dnd-models -- export jp_gate --name "Shrine Gate" --grid 2x1 --out FOLDER
    cargo run --release -p dnd-models -- plan jp_inn --grid 3x2 --lift roof --lift upper --out FILE.json

`build` writes the bare mesh for `rustmodel.py`. `export` writes the STL files to print: text under the base, repairs and
checks as in `build_detail.py` and the other build programs. Its options are at the top of `src/finish.rs`.

| Path | Content |
|---|---|
| `src/models/KEY.rs` | one model each: `pub fn build(cfg: &Cfg) -> Result<Built>`. `build.rs` finds the files; there is no list to edit |
| `src/kits/` | parts shared by several models; add new modules to `kits/mod.rs` |
| `src/sdf.rs` | primitives, blends, `Field` |
| `src/mesh.rs` | field to solid (marching cubes) |
| `src/bases.rs` | beveled and textured bases |
| `src/roster.rs` | `catalog-KEY`: a baseline figure (`baseline_KEY`) put on its base, as `catalog.py` does; Mesh Viewer draws these |
| `src/geom.rs`, `rng.rs`, `noise.rs` | vectors and rotations, NumPy's random numbers, value noise |
| `src/label.rs` | the text under a base, the key under a building (`detailkit/engrave.py`, `village/vkit_terrain.py`); the HP table is read from `engrave.py` when the program is compiled |
| `src/check.rs` | checks before printing, welding of contacts (`detailkit/validate.py`, `village/vkit.py`, `build_village.py`) |
| `src/finish.rs` | `export`: from a model to its STL files. Lists the buildings that Python gives a fixed key place, `loose` or `on_pins` |
| `src/maps/` | battle maps (#2380), begun: `pdf.rs` writes a PDF with layers and has the drawing commands that `dnd-maps/src` uses of ReportLab (`Canvas`), `layers.rs` is the table of layers, `flat.rs` does what `dnd-maps/src` uses of Shapely, `plans.rs` cuts the plan of a building from its model (`plan`, the counterpart of `dnd-maps/src/trace_plans.py`) and `modelplan.rs` draws it, with the colors in `planstyles.rs` and `plans_*.rs`; `random.rs` gives the numbers of Python's `random`, `grid.rs` (paper, sheets, cells), `palette.rs`, `text.rs` (wrapped labels), `symbols.rs`, `organic.rs` (splines, noise, uneven outlines) and `style.rs` (ink, shadows, trees, rock faces) are ported from `maplib`, as far as a map uses them; `draw.rs` holds the small parts that the drawing modules share (from `infernal.py`, `natural.py`, `wild.py`), and `artkit.rs` is `artkit.py` (masonry, planted trees, steps, inlays). No map uses them yet |
| `src/lib.rs` | `Cfg` (draft/print, resin/FDM), `Built`, command line, tests |

## Add a model

1. Write `src/models/KEY.rs`. Millimeters, Z up, the figure faces -Y, x > 0 is its left side. A figure is one solid with
   its base, its underside at z = 0: return `Ok(solid.into())`. A building returns named pieces in assembled position.
2. Add the Python file with the description, `META`, `TAGS` and
   `def build(): return rustmodel.build("KEY")`, and list it where a Python model would be listed (`MODELS` in
   `build_detail.py`, the HP table in `detailkit/engrave.py`, `environments.py`). A building's builder is
   `def KEY(): return rustmodel.pieces("KEY")`, with its attributes (`open_view`, `loose`, ...) and roster entry as before.
3. Run the checks in `CLAUDE.md` (Claude cloud sessions build no models, see there) and look at the preview, `dnd-minis/previews/rust/KEY.jpg`. It is git-ignored: do not
   commit pictures of Rust models, Mesh Viewer draws them.

A Rust model is part of the program: users get it with a new version of Mesh Viewer, not through File → Import.

## Port a model

Start with the tool; for figures it does the mechanical part of each step:

    python3 dnd-models/port.py draft KEY      # writes src/models/KEY.rs
    python3 dnd-models/port.py reduce KEY     # shortens the Python file (--keep-used: keeps the helpers other files import)
    python3 dnd-models/port.py check KEY ...  # step 4 and 5; not in Claude cloud sessions

1. Finish the draft: same numbers, same order of operations, same order of random draws as the original. The draft
   translates statement by statement, and what it cannot translate stays in it as a TODO comment with the Python code. Work
   through those, then through the compiler's errors: most name a variable whose statement is still a TODO. Use the shared
   kits (table below) and remove names and comments that make no sense in Rust. How much is left depends on the figure:
   little for those that are one `Field` of simple parts or a person posed with `human.py`, most of it for those built on
   arrays of the grid. Three translators read the figure: `py2rs_traced.py` runs it once and notes the type of every
   expression (`tracetypes.py`), `py2rs_human.py` knows posed people, `py2rs.py` goes by the text alone. The draft with the
   fewest TODOs is written. Their tables `KIT` and `FN` list the shared helpers that Rust has, with their defaults: add a line
   when you port one. Where `py2rs.py` guesses the types of a helper's parameters wrong, give them:
   `port.py draft KEY --force 'straw=f:Field,top:V,n:I,k:F:0.12'`. Heroes are ported by hand.
   For a building or prop, `port.py part village.MODULE FUNCTION ... main=1` prints a draft (`py2rs_village.py`), which goes
   into `src/models/KEY.rs`; `pub=1` drafts shared parts for a kit. Reduce its Python file by hand.

   `draft` and `reduce` also take a building file of `dnd-minis/src/village/` (its name without `.py`, `village/NAME` if a
   figure has the same name), with all the buildings in it; `draft` takes several such names at once. `py2rs_buildings.py` runs the builders with a stand-in for the solids, so nothing is modeled, and translates
   them with the helpers they reach: one that several buildings use goes to `src/kits/`, to `draft_KIT.rs` if that kit exists.
   It leaves out helpers that a kit has under the same name; the compiler says where their parameters differ. Add a line
   to its table `KIT` for those. Look at three things the compiler does not see: numbers in `KIT` that are defaults of the Python function,
   a variable that an inner scope declares again, and whether `village/buildings.py` wraps the building in `filled(...)`
   (the draft always does).
2. Reduce the Python file as above. Keep its description, `META`, `TAGS`, embedded block and any function other files
   use (`measure_height`; pass the numbers it needs through `Built::info`). `reduce` refuses when other files import a helper
   that would go; `--keep-used` keeps those, with all they use. It also deletes the model's pictures in `dnd-minis/previews/`,
   which Mesh Viewer draws from now on; by hand, delete them too. Then run `tools/embed_tags.sh`.
3. Before removing Python code by hand, search for imports of it. Many figures import helpers from other figures. Leave
   helpers that Python files still use, and delete a Python kit when nothing imports it any more.
4. Compare with the original. The boxes must agree within 0.1 mm and at most 1 % of the volume may differ:

       python3 dnd-models/compare_port.py detailed.KEY
       python3 dnd-models/compare_port.py detailed.KEY --draft --fdm
       python3 dnd-models/compare_port.py village.MODULE:BUILDER
       python3 dnd-models/compare_port.py catalog:KEY               # a baseline figure of catalog.py

   A missing limb can be less than 1 % of a figure with a large base. The program also lists the places where the two
   surfaces are more than 0.25 mm apart ("far apart"), and so does `port.py check`. They do not fail the check: look at
   each one, and correct it or say in the pull request why it differs.

   Reduce first: a file that still builds in Python is compared with itself and differs by 0.000 %.

   After a change of a kit that must not change its models, compare them with the commit before it in the same way; `--rev`
   may hold the models in Rust already:

       python3 dnd-models/compare_port.py detailed.KEY detailed.KEY2 --rev COMMIT

   Cargo then compiles the crate of that commit once, into `target/compare/`. Delete that folder when you are done.
5. Validate with `build_detail.py` or `build_village.py`. If a check fails that the original failed too, say so and
   file an issue; do not loosen the check. A part that only grazes another (across a voxel diagonal) is loose in Rust and
   fails `single_body`: root it deeper and say so in the pull request.

| Python | Rust |
|---|---|
| `ops += [("add", prim, k)]`, `"sub"` | `ops.push(add(prim, k))`, `sub(prim, k)` |
| `Sphere`, `Ellipsoid`, `Cone`, `Ring`, `Func`, `Displace` | same names |
| `Box` | `Cuboid` |
| `Tube(pts, rs, exact=True)` | `Tube::new(&pts, &rs, true)` |
| `f.add(prim, k)`, `f.sub(prim, k)`, `f.apply(prim, op, k)` | `f.add(prim, k)`, `f.sub(prim, k)` |
| `field_from_ops(ops, h, pad)` | `Field::from_ops(&ops, h, pad)` |
| `f.d = np.maximum(f.d, expression of X, Y, Z)` | `f.map(\|p, d\| d.max(expression of p))` |
| `f.to_manifold()` | `f.to_solid()?` |
| `config.vox(h)`, `r_feature`, `r_haft`, `fdm_min`, `fdm_pick`; `_tip` | `cfg.vox(h)`, ..., `cfg.pick`; `cfg.tip` |
| `rot_matrix`, `_basis`, `_n(v)`, `R[:, i]` | `rot`, `basis`, `v.unit()`, `r.0[i]` |
| `np.interp` | `interp` |
| `np.random.default_rng(seed)`: `uniform`, `normal`, `choice` of one item | `Rng::new(seed)`: same values |
| `spline(pts, n)` of `undead.py`, `catmull`, `_curve`; `Torus` of `folk.py` | `kits::undead::spline(&pts, n)`; `Ring` (unit axis) |
| `_limb`, `limb_tube`; `FlatCone` | `kits::limbs`: `limb`, `limb_swell`, `FlatCone` |
| `two_bone`, `Union`; `PchipInterpolator`, `grad` | `kits::place`; `kits::human` |
| the arm, open hand and boot of the bandit kit and `biped.py`; `ground` | `kits::figure` |
| creatures of a swarm that stand and climb on a scene (no Python original) | `kits::mob` |
| `Profile` of a body, `_finish` of a figure in one field with its scene; cut stones | `kits::sculpt` |
| skull of `parts.py`, an open hand of either side, a screaming head | `kits::person` |
| more of `human.py`: `boot_ops`, `mask_ops`, `surface_ring`, `add_strap`, `sleeve_folds`; its `Skirt`, `Blade`, `Inter`, `Plane` | `kits::pose`; `kits::prims` |
| `bandit_kit.py`, `tricorn_ops`; `hood_ops`, `hood_folds` of `bandit_dagger.py`; `grip_ops` | `kits::bandit` (the first four); `kits::human` |
| `folk.py`: dresses, cloth noise, bow, arrows, quiver, rabbits; `strip_along` of `tailor.py` | `kits::garb` |
| `hunter.build` with another hat; `kobold.py`; `candy.py`; `loft.py`, `figkit.py` | `kits::hunter`; `kits::kobold`; `kits::candy`; `kits::loft` |
| `fur_pass`, `fur_region_pass`, `LockFur`; `paw_ops`, the Panther's head | `kits::fur` (`fur_pass`, `patch`, `LockFur`); `kits::beast` |
| hands, limbs and wings of the Rust mephits (no Python original) | `kits::mephit` |
| `tube_ops(pts, r, k)` | `kits::limbs`: `chain` (radius per point), `chain_even` |
| `Local` of `sdf.py`; `Blade`, `mushroom_ops`; clipping and joining with the base | `kits::common` |
| `bone_ops`, `rib_ops`, `bezier_tube_ops`, `sword_ops`; `skull_ops` of `parts.py`, of `undead.py` | `kits::bones` (the skull: `plain_skull`); `kits::monster::undead::skull_ops` |
| (Rust only) a skeleton in a scene, about 24 mm high: hips with spine and ribs, two bones with knobs, bare foot, spread hand | `kits::bones`: `torso`, `limb`, `leg`, `spread` (Ruined Amphitheater, Iron Town Gate, Tram Station) |
| `membrane.py` (`polyline`, `Slab`, `membrane_ops`); `_wing` of `imp.py` | `kits::parts`; `kits::wing` (`bat_wing`) |
| (Rust only) head of a dragon just hatched | `kits::dragon::whelp_head` (Field Forge, Beacon Tower) |
| `young_dragon.py`: head, horns, eyes, scales; the body, legs, wings, spines and boulder; `wyrmling.py`; `dragon_heads.py` (one head per color) | `kits::dragon`; `kits::true_dragon` (`Spine::along`, `young`, `wyrmling`); `kits::dragon_heads` |
| (Rust only) adult and ancient dragons of any color: a standing and a perched pose, legs, wings that can have holes, the ancient one's tower; the scene is the model's own | `kits::great_dragon`: `adult_pose`, `ancient_pose`, `build`, `tower`, `pillar`, `on_tower`, `up` (Adult and Ancient Black Dragon) |
| (Rust only) scenery round a dragon: ground or water over the base, sand, jars, coffee pot, cushions, carpets, lightning glass, wheels, casks, starfish, barnacles, surf, arrows stuck in the hide | `kits::dragon_lairs` (Adult and Ancient Blue, Brass and Bronze Dragon) |
| (Rust only) scenery round a dragon of the mountains or the ice: heaps of coins, crown, goblet, shield, charred beams, fire, a piece of wall, plates of lava or ice, snow, footprints, firs, icicles, banks of cloud | `kits::dragon_peaks` (Adult and Ancient Red, Silver and White Dragon) |
| (Rust only) soil and water on a base, uneven hide, beaded hide of a lizard, fur over a body, feathers or scales in rows, fins along a back, toes with claws, fingers with suckers, tree trunk, grass and reeds, horse's head, eye, a small person and a hat for scenes with a large creature | `kits::legends`: `soil`, `water`, `floor`, `hide`, `beads`, `fur`, `shingles`, `fins`, `toes`, `suckers`, `trunk`, `blades`, `horse_head`, `eye`, `person`, `hat` (creatures of #174) |
| (Rust only) sitting animal, paw, cat's head, stripes round a body, sawn stump, axe | `kits::lumberwoods`: `sitter`, `paw`, `cat_head`, `stripes`, `stump`, `axe` (tall-tale animals of #2582) |
| (Rust only) head of a small cat in a scene, about 2.2 mm wide | `kits::lumberwoods::small_cat_head` (Well, Water Tower) |
| (Rust only) rays of light on a ring, a bare body, neck, torc, fangs, bands on limbs, rabbit, butterfly; a flintlock and a dagger as lists of parts | `kits::animal_lord` (the three animal lords); `kits::bandit`: `pistol_op`, `dagger` |
| (Rust only) boards of a stage or a deck, a dressed body, a coat open in front, boots, ruff, epaulet, plume, bicorne, a hat full of coins, a rose, a parrot, a bent sheet, a chest | `kits::troupe` (the three performers of #1069, Pirate, Pirate Admiral); `kits::bandit::bandolier`: five daggers (Bandit Deceiver, Pirate) |
| (Rust only) a vampire's head, long claws, a high collar, bats, wisps of darkness, a goblet, a jabot, a pool of shadow | `kits::vampires` (the three vampires of #1083) |
| (Rust only) a crossbow for the back or the belt, a belt with a buckle | `kits::toughs` (Spy Master, Tough, Tough Boss) |
| (Rust only) a horse in any stance with points on its hide: saddle and stirrup, straps, bridle, mane, tail, feathered feet, bows, a duck | `kits::mounts` (Riding Horse, Draft Horse, Pony) |
| (Rust only) serpent's head at any scale, cobra hood, a tail coiled round something, a ball of poison, a frame that looks in a given direction | `kits::yuan_ti` (Yuan-ti Abomination, the three Malisons; head and hood also Desert Watchtower) |
| (Rust only) a pixie: body, dress of petals, butterfly wings, head with a wreath, faerie dust, a star | `kits::pixie` (Pixie, Pixie Wonderbringer) |
| (Rust only) a snail's shell, a whole snail that crawls | `kits::snail`: `shell`, `snail` (Natural Stone Span, Giant Snail, Tram Station) |
| (Rust only) a sheep's curly fleece, fleece or plumage that stands on end, head, legs | `kits::sheep`: `fleece`, `charged`, `head`, `leg` (Dry-Stone Wall Segment, Felt-Making Yard, Lightning Tower) |
| (Rust only) robe, hem, belt, sleeve, cape, breastplate, pauldron, wavy pact blade, candle, sigil, wild hair, fire | `kits::cult` (the six cultists of #1052) |
| `Limbs`, `_bark`, `_dead`, `_maw` of `tree_blight.py`: limbs with bark along them, bare hooked branches, a rotten maw | `kits::blight` (Tree Blight, Gulthias Blight) |
| (Rust only) pose of a great dragon with its head turned or its raised forefoot flat on something level; heap of coins, crown | `kits::great_dragon`: `Pose::look`, `Pose::flat` (`REST` high), `hoard`, `crown` (Adult and Ancient Copper, Gold and Green Dragon) |
| (Rust only) demonic gnoll: digitigrade body with fur, hyena's head, mane, tail, loincloth, chain of vertebrae | `kits::hyena` (Gnoll Pack Lord, Fang of Yeenoghu, Demoniac) |
| (Rust only) plate armor by the scale of the body: cuirass, tassets, arm, leg; straight sword, slung longbow, arrow | `kits::harness` (Hobgoblin Captain and Warlord, Questing Knight) |
| (Rust only) head of a gith, coils and twisted strands of force or fire, bare foot; for tests: which parts of a figure hang in the air, what covers a point seen from the front, how high it is | `kits::gith`: `head`, `coil`, `strands`, `bare_foot`; `assert_whole`, `assert_seen`, `assert_top` (Githyanki, Githzerai, Empyrean) |
| (Rust only) bloated head with sunken eyes and ragged teeth, clawed hand, limb with dead skin, sores | `kits::manes`: `head`, `hand`, `limb`, `sores` (Manes, Manes Vaporspawn) |
| (Rust only) body, limbs, fins, head and crest, harness of a kuo-toa in any stance (`Stance`), a hand round a haft or spread over something, scallop shell, wet rock, driftwood shaft | `kits::kuo_toa` (Kuo-toa, Whip, Monitor, Archpriest) |
| (Rust only) scaled body in any pose of `kits::pose`, webbed feet, tail with a fin, shark's head, trident | `kits::sea_devil`: `body`, `tail`, `head`, `trident` (Sahuagin Priest, Sahuagin Baron) |
| (Rust only) lick of flame, head and burning mane of a salamander, spines along a body, floor of lava plates | `kits::fire_kin`: `lick`, `head`, `mane`, `spines`, `lava` (Salamander Fire Snake, Salamander Inferno Master) |
| (Rust only) head, clawed hand and foot of a quaggoth, into a field or a list of parts | `kits::quaggoth`: `head`, `hand`, `foot` (Quaggoth, Quaggoth Thonot) |
| body of the Lizardfolk in any stance (`Stance`, `Figure`): limbs, tail, regional scales, crest, clawed grip for either hand, loincloth, necklace | `kits::lizardfolk` (Lizardfolk, Geomancer, Sovereign) |
| (Rust only) a slaad on the joints of `pose`: trunk with a hump and a paunch, toad's head with teeth, vocal sac, clawed hands, blades on a hand, webbed feet, warts; ground of loose plates, drifting rocks, a four-sided die | `kits::slaad` (the six slaadi of #1078) |
| (Rust only) living shadow: wisps off a body or along a spine, a shade that rises from the ground, a snuffed candle; a Medium dragon in a pose of `great_dragon` | `kits::shade`; `kits::great_dragon::build_small`, `Color::Shadow` (Shadow Dragon, Juvenile Shadow Dragon) |
| (Rust only) ringed maggot along a line, its human head, a frame that looks a given way | `kits::larva`: `body`, `head`, `facing` (Larva, Swarm of Larvae) |
| `horse.py`; `bow_ops` of `folk.py` | `kits::horse`; `kits::bow` |
| `wolf.py`: the whole furred animal; `head_ops` of `lion.py` | `kits::wolf`; `kits::lion` |
| `LockFur` of `bugbear.py` (the same on both printers) | `LockFur::plain` in `kits::fur` |
| `FeatherFur` and the limbs, paws and head of the Owlbear; `spinefur.py` | `kits::owlbear`; `kits::spinefur` |
| `lion.build`, `panther.build` with another head or coat; `_true_scale` | `kits::lion`, `kits::panther`: `stalking`; `cfg.before_scaling` |
| (Rust only) goose: trunk with tail, legs and webbed feet, head with an open bill, wing spread wide | `kits::goose`: `trunk`, `head`, `spread_wing` (Fence Segment, Fighting Pit) |
| (Rust only) deer: trunk and neck, legs, cloven hooves, head, eyes and ears, antler tines, a wren, tufts of grass (Elk, Giant Elk, Deer, Goat) | `kits::deer` |
| `foreleg_ops`, `hindleg_ops`, `paw_ops` of `wolf.py`, `_seg_ell`, hoof; `arthro.py` | `kits::quadruped`; `kits::arthro` |
| `human.py`, `undead.py`, wings of `bone_devil.py`, hands of `ghoul.py`; `giant_spider.py`, `giant_snake.py` | `kits::pose`, `skeleton`, `wing`, `talons`; `spider`, `snake` |
| `_cubic`, `_frame_z`, `_tube` and the torn `_wing` of `bone_devil.py`; `lick` of `flameskull.py`; `_foot`, `_frame` of `troll.py`; `_shard` of `glabrezu.py`; `notch_and_rust_ops`; `_Grown` of `couatl.py`, `_Xform` of `pit_fiend.py` | `kits::fiend` (the last two: `placed`) |
| `elemental.py` (`Vortex`, `rock`, `crystal_cluster`, `blade_ops`, `tube_ops`, `groove_cutter`, `CurlSheet`, `Octa`, ...; not `flame_ops`) | `kits::elemental` |
| `DWARF`; the end of `build` when it is not `on_base` | `kits::dwarf::dwarf`; `kits::common`: `clipped`, `whole`, `parts_over` |
| `Dress` of `folk.py` with a ragged hem, a turn or a hollow; `_chela` of `giant_crab.py`; `eagle_head_ops`, `talon_ops`, `feather_wing_ops` of `griffon.py` | `kits::garb::Gown`; `kits::arthro::chela`; `kits::griffon` |
| `mail_texture` of `tailor.py`; `rng.choice(n, size, replace=False)`; `rng.permutation(n)` | `kits::garb::mail`; `Rng::sample`; `Rng::permutation` |
| `Facet` of `galeb_duhr.py`; a kobold on something else than level ground (`pose["ground"]`) | `kits::prims::Stone`; `kits::kobold::build_on` |
| `vkit.py`: `box`, `cyl`, `rod`, `U`, `D`, `hull`, `make_room`, ...; `_clip`; `scipy.spatial.Voronoi`; `CrossSection.bounds` | `kits::village`: `bx`, `cyl`, `rod`, `union`, `diff`, `hull`, `make_room`; `clip`; `voronoi`; `section_bounds` |
| `vkit.py`: walls, openings, stone, timber and clapboard faces, gable roofs, shingles | `kits::village_walls` |
| `vkit_arch.py`, `vkit_dome.py`, `vkit_flat.py`, `vkit_hip.py`, `vkit_join.py`, `vkit_masonry.py`, `vkit_organic.py`, `vkit_terrain.py` | `kits::village_arch`, `village_dome`, ... (what the ported buildings use) |
| `capital_*.py`, `desert_*.py`, `forest_*.py`, `japan_*.py`, `mtn_*.py`: parts that several buildings of a set share | `kits::capital`, `desert`, `forest`, `japan`, `mountain`; parts of several sets: `kits::village_props` |
| what the buildings of the Rustic village share: casks, packed earth, walls, openings, hoists, hay bales, an undershot water wheel with its open bearing blocks (Watermill, River Sawmill); the parts of the ethereal houses (`eth_kit.py`, `eth_homes.py`) | `kits::rustic_village`; `kits::eth` (ground, mist, mist columns, stars, ring sectors, spirits), `kits::eth_house` (openings, walls, roofs, eight-sided spire, stairs, lanterns, lamp posts) |
| (Rust only) Clockwork Artificer Town: cobbled street with rails, brick joints, gears that mesh, riveted plates, round windows, pipes, valves, gauges, clock dial, boiler, wind-up chick, hen, weathercock | `kits::cog`: `street`, `brick_joints`, `Gear` (`next` gives the next gear of a train), `plate`, `rivet`, `porthole`, `pipe`, `valve`, `gauge`, `dial`, `boiler`, `wind_key`, `chick`, `hen`, `weathercock` (Tinker's House) |
| (Rust only) houses of the Clockwork Artificer Town: a brick storey with its openings that stacks on another, hipped and cut-off copper roofs, copper domes, round brick walls, dormers, skylights, door leaves, stairs, railings, chimneys, street lamp, great clock dial, clockwork doorman | `kits::cog_house`: `Storey` with `Face` (`door`, `window`, `porthole`), `Mansard`, `dome`, `drum`, `on_drum`, `round_seat`, `round_plug`, `hoop`, `dormer`, `skylight`, `leaf`, `flight`, `railing`, `chimney`, `lamp`, `vent`, `rack`, `great_dial`, `doorman`, `partition`; `check_pieces` for the test of a building (Stacked Flats, Great Clock Hall) |
| (Rust only) works, shops and railway of the Clockwork Artificer Town: gauge of the tracks, lattice girders, clockwork soldiers in four stages, tram car, crane claw, great keys, coiled pipes, heaps, crates, shelves of flasks, shutters, warning signs, safe | `kits::cog_works`: `GAUGE`, `TRACK`, `strut`, `lattice`, `legs`, `trunk`, `soldier`, `tram`, `claw`, `great_key`, `coil`, `heap`, `crate_box`, `flask_shelf`, `shutters`, `warning`, `safe`, `shovel` (Automaton Works, Tram Station) |
| (Rust only) viaduct of the tram: section of the deck, joints and clip of the ends, riveted arches, track with sleepers, ladder, guards | `kits::cog_rail`: `DECK`, `JOINT`, `joints`, `clip`, `arch`, `side`, `track`, `deck`, `ladder`, `guard` (Raised Rail) |
| (Rust only) Feywild Court: what grows on or is painted on a round wall (creeper, crack, daisy, bead), flower meadow with fairy rings, tall flowers, teacup, teapot, biscuit; round-headed doors, round windows and sprites' doors in a round wall; overlapping petals, twisted stem, honey lamp, rose, bramble, bare branch and the snow on it, frost star, snail, saddled snail, bumblebee, drum, harp, dancing shoe | `kits::fey`: `Round` (`door_frame`, `door_cut`, `window`, `sprite_door`), `door_leaf`, `meadow`, `flower`, `daisy`, `creeper`, `teacup`, `teapot`, `biscuit`; `petals`, `stem`, `honey_lamp`, `rose`, `bramble`, `branch`, `snow_on`, `frost_star`, `snail`, `snail_mount`, `bumblebee`, `drum`, `harp`, `dancing_shoe` (the buildings of batches 1 and 2) |
| (Rust only) Feywild Court, further parts: leg of a giant bird, roof of leaves, tendril with a coil, water lily, lily pad, clipped hedge, topiary beasts, bone, burning skull, smooth cane | `kits::fey_garden`: `bird_leg`, `leaf_roof`, `tendril`, `water_lily`, `lily_pad`, `clipped_hedge`, `beast`, `topiary`, `bone`, `skull_lamp`, `cane` (the buildings of batches 3 and 7) |
| (Rust only) Feywild Court, trade: awning folded over a ridge, masks, cage with a shadow, bottled voice, heap of fruit, goblin trader, silk spider, dress form, spool, mirror, garland with lanterns, wheel, thing hung from a ceiling, tankard picture, pin cushion | `kits::fey_trade`: `peaked`, `mask`, `cage`, `voice`, `heap`, `trader`, `silk_spider` with `on_surface`, `dress_form`, `spool`, `mirror`, `garland`, `wheel`, `overhead`, `tankard`, `cushion` (the buildings of batch 4) |
| (Rust only) Feywild Court, thorns: core wound with briars, end post with its joint and clip, hoop of thorn, rime, briar leaves, ground of two seasons, knight in armor, rose hip | `kits::fey_thorn`: `wound`, `thorn_post`, `thorn_socket`, `thorn_clip`, `thorn_hoop`, `hoop_points`, `rime`, `briar_leaves`, `two_seasons`, `knight`, `hip` (the buildings of batch 6) |
| (Rust only) Feywild Court, sugar and gingerbread: icing that drips down a wall, gumdrop, peppermint, heart, lollipop, striped candy and candy cane, wafer tiles for a roof, gingerbread person, whipped cream, tiers of a cake | `kits::fey_candy`: `drips`, `gumdrop`, `peppermint`, `heart`, `lollipop`, `striped` with `cane_line`, `wafers`, `ginger`, `cream`, `Tier` (`solid`, `places`, `bead`, `shells`, `drips`), `flat` (the buildings of batch 5) |
| (Rust only) Feywild Court, confectionery: garlands of icing, dollop of cream; gingerbread guard in three stages of making; copper kettle; baking mold | `kits::fey_sweets`: `swags`, `dollop`, `guard`, `kettle`, `mold` (the Confectioner's Kitchen) |
| (Rust only) Island Fortress: profile, wall-walk height, joint and parapet that walls, gate and bastions share, sloped round body, ashlar joints, corbel recess, arrow slit with a splay; sea rock, foam, a wave on a wall, weed, barnacles; drain spout, rung, mooring ring, chain, ballista | `kits::isle`: `wall`, `Z_WALK`, `YARD`, `joint`, `clip`, `parapet`, `drum`, `round_joints`, `flat_joints`, `corbel_recess`, `slit`; `sea_rock`, `foam`, `splash`, `weed`, `barnacles`; `beast_spout`, `rung`, `mooring_ring`, `iron_chain`, `ballista` (Round Bastion) |
| (Rust only) Island Fortress, behind the walls: ashlar of upright walls and rooms, openings with 45-degree shoulders, iron-bound door, barred window, keys that hold a lift-off roof, what grows on a straight sea wall; spear rack, shield, crossbow, kettle hat, armor stand, bunk, barrel of bolts, crab | `kits::isle_yard`: `ashlar_box`, `on_wall`, `opening`, `door_frame`, `iron_door`, `barred_window`, `key`, `keyhole`, `sea_foot`; `spear_rack`, `shield`, `crossbow`, `kettle_hat`, `armor_stand`, `bunk`, `bolt_barrel`, `crab` (Armory, Garrison Barracks, Harbor Chain Tower, Galley Shed, Fortress Smithy, Siege Storehouse, Tidal Dungeon) |
| (Rust only) Sunken Reef Town: rippled seabed, sea grass, kelp, bubbles; rubble wall, bed of sponge; brain, branching and climbing coral, sea fans, tube sponges, anemones, urchins; barnacles, starfish, scallops, oysters, clam chest, conch, eel; hot vent; net between posts; coral walls on a rounded rectangle; trident, pearl lamp, perch, door and porthole in a round coral wall; the reef wall with its joint | `kits::reef_growth`: `seabed`, `brain_column`, `rubble`, `sponge_bed`, `branch_coral`, `climbing`, `fan_coral`, `sponges`, `anemone`, `urchin`, `starfish`, `scallop`, `oyster`, `clam_chest`, `conch`, `eel`, `vent`, `net_panel`, `squarish_column`, `on_squarish`, `trident`, `pearl_lamp`, `perch`, `door`, `porthole`, `Reef`, `joint`, `clip` (Living Coral House, Whalebone Gate) |
| (Rust only) Sunken Reef Town, salvage: helm, ship's bell, heap of coins, amphora, figurehead; hull of a wreck with strakes and frames, the deck that rests in it with its seams, stump of a mast | `kits::reef_wreck`: `helm`, `bell`, `coins`, `amphora`, `figurehead`, `Wreck` (`half`, `room`, `solid`, `deck`), `deck_seams`, `mast_stump` (Temple of the Tides, Sunken Ship) |
| `village/buildings.py`, `props.py`: doors, windows, barrel, plate, bark; the shared parts of `swamp*.py` and `stilts.py`, of `coast*.py` | `kits::village_base`; `kits::swamp`; `kits::coast` |
| Goblinoid War Camp, gear of soldiers and smiths (no Python original): a ridge tent that lifts off, bedroll, pack, straw soldiers, pell, arrow, archery butt, war drum; furnace with a tusked mouth, bellows, anvil on a stump, blade molds, heap of scrap | `kits::war_yard`: `soldier_tent`, `bedroll`, `pack`, `dummy`, `pell`, `arrow`, `butt`, `war_drum`, `furnace`, `bellows`, `stump_anvil`, `molds`, `scrap_heap` |
| Goblinoid War Camp, for Rust buildings (no Python original): churned mud with ruts and footprints, crooked logs and stakes, walls of scrap timber or boulders, a gable roof with lips, stitched hides, tusks, iron plates, clan marks, banners, weapons, trophies, crude tables | `kits::war`: `mud`, `log`, `stake`, `timber_walls`, `boulder_walls`, `Roof` (`frame`, `hides`, `ridge_log`), `tusk`, `iron_plate`, `clan_mark`, `banner`, `cleaver`, `axe`, `spear`, `trophy_pole`, `beast_skull`, `bone_heap`, `table`, `sleeping_place` |
| (Rust only) goblin part of the Goblinoid War Camp: a wolf that lies or howls, cooking pot, line of clattering things, spiked gate, wall between pens, rope bridge, overturned boat, junk heap, roof filling that is hollow at 45 degrees | `kits::war_goblin`: `hound`, `pot`, `alarm`, `gate`, `pen_wall`, `rope_bridge`, `boat`, `junk_heap`, `hollowed`; `kits::war::timber_face` for one wall |
| Goblinoid War Camp, for Rust buildings (no Python original): captured banners with arms, a knight's sword, skull brazier, potion gourd, charm, cauldron; a closed surface turned round an axis whose outline changes with the angle; parts on a round wall | `kits::war_ritual`: `captured_banner`, `sword`, `skull_brazier`, `gourd`, `fetish`, `cauldron`, `propped`; `turned`; `on_round` |
| (Rust only) defences of the Goblinoid War Camp: ditch, bank and fire-step, pointed logs, rails, outward stakes, plank wall, deck, broken log, gong, joint | `kits::war_defense`: `earth`, `ditch`, `revetment`, `palings`, `rail`, `low_stakes`, `high_stakes`, `plank_wall`, `pickets`, `decking`, `broken_log`, `gong`, `sockets`, `clip` |
| `steppe_kit.py`; tents, carts and tack of the other `steppe_*.py` | `kits::steppe` (Felt-Making Yard); `kits::steppe_camp`; `kits::steppe_stakes` (bank, leaning stakes and hides of the stake wall) |
| `arctic_kit.py` (deleted) and the shared parts of `arctic_*.py`; its `snow_plate`, `flat_rod`, `stitch_seam` | `kits::arctic_village` (domes, tents, snow roofs, lamps, pots, drifts), `arctic_walls` (log and ice-block walls), `arctic_shore` (ice, jetty); `kits::village_terrain::snow_plate`, `kits::village::flat_rod`, `kits::village_props::stitch_seam` |
| wattle houses, hearths, mats, sacks, fish, crates and signs of `swamp.py`, `swamp_trade.py`; `socket` of `swamp_tower.py`; `fire_basket` of `mtn_beacon.py` | `kits::swamp`; `kits::mountain::fire_basket` |
| `log_texture`, `log_walls` of `vkit_masonry.py`; `cradle`, `woven_wall` of `vkit_organic.py` | `kits::village_masonry`; `kits::village_organic` |
| `ud_kit.py` with `filled`; shared parts of the other `ud_*.py` files | `kits::underdark` (`filled` closes sealed hollows); `kits::deepworks` (slab houses, rivets, `on_side`), `kits::cavern` (flags, niches, casks, cocoons, cables) |
| `jungle_kit.py`; what other files take from `jungle_homes.py`, `jungle_ceremonial.py`, `jungle_market.py`, `jungle_water.py` | `kits::jungle` (`Surface` casts rays at a solid; vines, moss, thatch, corbels, serpents, masks, skulls; cane houses, feathers, baskets, cables, reeds, ripples) |
| `ruin_kit.py`: broken walls, paving, rubble, columns, timbers, growth; props that several `ruin_*.py` files share | `kits::ruin`; `kits::ruin_props` |
| (Rust only) parts of the Haunted Gothic Town: leaning storeys, sagging slate roofs, warped half-timber, boarded openings, bare trees, wet cobbles, iron fences, graves, coffins, gargoyles, ridge cresting, portraits, pews, a rose window, two rooms with a shared wall (`party_wall`) | `kits::gothic` |
| (Rust only) more of the Haunted Gothic Town: closed stair, square slated spire, stopped dial, raven for a weathervane, gargoyle, curtain, wax figures, specimens, props of the doctor, the scholar and the chandler; `inner` puts a part on the inside of a wall | `kits::gothic_trades` |
| (Rust only) props of the Haunted Gothic Town: grave markers, raven, chain, iron cage, noose, pillory, notice post, garlic, tavern sign, lantern, spade | `kits::gothic_props` |
| (Rust only) edge of the Haunted Gothic Town: bare earth, street tiles, street lamp, hanging lantern, rail fence, roof patches | `kits::gothic_outskirts` |
| (Rust only) River Trading Post: flowing water with wakes and eddies round posts, stone-filled log crib, planks and stair of a deck 16 mm high, bale, tapped cask | `kits::river`: `water`, `crib_face`, `crib_body`, `planks`, `stair`, `bale`, `tapped_cask` (Wharf Segments); `DECK`, `FRONT`, `WATER` are the same for the whole set |
| (Rust only) River Trading Post, houses and boats: muddy bank, crib with crossed corners, walls of squared logs with dovetailed corners, trade signs, railing with crossed braces, boat hull (solid, hollow or plan), balance, pennant, goods rack, tier of casks, stretched hide, mooring line | `kits::river`: `bank`, `crib`, `log_walls` with `doorway` and `window`, `trade_sign` with `Emblem`, `railing`, `boat_body`, `boat_slab`, `boat_plan`, `scales`, `pennant`, `rack`, `cask_tier`, `stretched_hide`, `mooring_line`; `whole_and_fit` for the tests |
| (Rust only) River Trading Post, crossings: capstan with turns of rope, trade sign on two posts, joint of the wharf (Wagon Ferry, Lift Bridge, River Lock) | `kits::river`: `capstan`, `standing_sign`, `JOINT` with `MID` |
| (Rust only) River Trading Post, outskirts: trodden ground with ruts, woven fence, heron, woodpecker, standing lantern (Fish Weir, Stockade) | `kits::river`: `trodden`, `woven_fence`, `heron`, `woodpecker`, `standing_lantern` |
| (Rust only) Island Fortress, the life of the garrison: round-headed window with its dressing, buttress, joints of flags; winch with a crank, bolts of the ballista and their rack, bucket, trestle table or bench, mug, plate with a fish, open fire, roasting spit, flag that carries its yard; `check_pieces` for the test of a building | `kits::isle_life`: `window`, `buttress`, `flagstones`; `winch`, `bolt`, `bolt_rack`, `bucket`, `trestle`, `mug`, `fish_plate`, `fire`, `spit`, `flag` (Mess Hall, Ballista Tower, Signal Tower, Causeway Drawbridge, Rain Cistern) |
| (Rust only) Island Fortress, gate and walls: portcullis that lifts out, windlass, octopus on a wall (Sea Gate, Sea Wall Segments) | `kits::isle`: `portcullis`, `windlass`, `octopus` |
| (Rust only) Island Fortress, houses: paved plot, ashlar for `faced_shell`, dormer, buttress; trident, anchor, sculpted arm of a kraken, winding stair, toy ship, boots, memorial tablet (Sea Keep, Castellan's House, Storm Chapel) | `kits::isle_house`: `yard`, `ashlar`, `dormer`, `buttress`; `trident`, `anchor`, `tentacle`, `winding_stair`, `toy_ship`, `boots`, `tablet` |
| (Rust only) River Trading Post, houses on the wharf: a whole plate of wharf with its sockets, a pile of hides, an open ledger, otters with tankards (Fur Trader's Store, Weigh House, Boatmen's Inn) | `kits::river`: `quay`, `wharf_socket`, `hides`, `ledger`, `otter_upright`, `otter_afloat`, `tankard`, `sculpted`; `Emblem::Pelt` |
| a perched crow without thin legs (Toll Bridge, Haunted Gothic Town) | `kits::village_props::crow` |
| a sitting bear cub: body, head, forelegs (Smokehouse, Fish Weir) | `kits::bear_cub` |
| the brick sewer of `ruin_sewer.py`; the city wall, bridge and aqueduct of `ruin_works.py` | `kits::sewer`; `kits::rampart` (`no_crumbs` drops loose crumbs) |
| a rope coil, cross braces; `_field` of `ruin_sacred.py` (parts blended in one field) | `kits::village_props`: `rope_coil`, `cross_brace`; `kits::village::field` |
| `round_pile`, `plank_platform` of `stilts.py` | `kits::village_props` |
| a leaf and a cabbage of `mtn_terrace_store.py` (Terrace Farm Storehouse, Wagon Ferry) | `kits::village_props`: `leaf`, `cabbage` |
| `hell_kit.py` and the shared parts of `hell_*.py`; what these take from the `ud_*.py` files | `kits::infernal`; `kits::underdark` |
| `Mint`, `cane_ops`, `corn_ops`, `Crystal` of `candy.py`; its `Cookie` and the mitts and trim of the gingerbread figures | `kits::candy`: `mint`, `cane`, `corn` (`corn_in` for other sizes), `crystal`; `kits::gingerbread` |
| (Rust only) surfaces of food: scattered bubbles, a skin of boiled sugar with bubbles and cracks, coarse sugar; salted pretzel stick, vanes of an arrow | `noise::bubbles`; `kits::candy`: `glaze`, `sugar`; `kits::gingerbread`: `pretzel`, `vanes` |
| figures of Japanese folklore: a cone with flat ends, frames along a curve, a flat section swept along it | `kits::bands`; `kits::common::on_base` for the end of `build` |
| `np.gradient`, `cumsum`, `interp` on points, `cKDTree.query`, the largest piece of a solid | `kits::monster::num`: `gradient`, `arclen`, `interp3`, `Cells`, `largest` |
| `yokai_kit.py`, `yokaikit.py`, `tengu.Sheet`; parts of the large beasts (roc, cockatrice, young dragon, dire wolf, pelts) | `kits::monster::yokai` (`Cloth::torn` for cloth with relief and holes, `ik`); the module of `kits::monster` with the name of the Python file |
| robes, bare legs, arms and hands of `yokai_kit.py`, `rusalka.py`, `tengu.py` (`robe`, `seam`, `leg`, `open_end`, `_folded`, `_feather`) | `kits::robed` |
| `_bone`, `_hand`, `_ribs` of `hone_onna.py`; `_skull`, `on_skull` of `skeleton_mage.py` | `kits::boned` |
| `_path`, `_muscle`, `leg` of `balor_demon.py`; `fold_path` of `cultist.py`; a `Loft` whose rows give their own 'above' | `kits::fiend`: `path`, `muscle`, `goat_leg`; `kits::human::fold_path`; `Loft::roll` |
| `shell`, `dome`, `lap`, `rim`, `_finger` of `death_knight.py` (plate armor); `bandit_kit.head_ops` without a rig | `kits::plate`; `kits::bandit::head_at` |
| `distance_transform_edt`, `binary_fill_holes`; `_thicken` of `inugami.py`, `_tidy` of `nuckelavee.py` | `kits::edt`: `edt`, `thicken`, `close_open` |
| `wulver.Rock`, `bean_nighe.Sleeve`; the convex hull of a few points as a part | `kits::parts`: `Boulder`, `TwistSleeve`, `hull` |
| `kelpie.Loft`; `head_ops` of `hippocampus.py` | `kits::steed`: `Skin`, `neighing_head` |
| `loft.py`: `Loft` with `blade`, `curve`; `figkit.feather` | `kits::loft`: `Loft::blade`, `curve`, `vane` |
| `CubicSpline`; `PchipInterpolator(...)(t, 1)`; `rng.choice(n, p=...)`; `L.R.T @ (p - L.c)` | `kits::monster::num::Cubic`; `Pchip::slope`; `Rng::weighted`; `Local::inv` |
| `horse_ops` of `horse.py`; `_scales` of `spirit_naga.py`; `branch` of `treant.py` | `kits::horse::whole_horse`; `kits::serpent`; `kits::foliage` |
| `wrap_ops`, `strip_ops`, `tilt` of `mummy.py`; the ogre's head of `ogre.py`; flattened, keeled limb segments (`mezzoloth.py`) | `kits::linen`; `kits::ogre`; `kits::arthro::jointed_plated` |
| parts of a skeleton (`pelvis_ops`, `femur_ops`, `foot_ops`, `bone_grip_ops`, ... of `undead.py`), whole legs, arms and trunk | `kits::anatomy`; `kits::skeleton` (`ribcage_with` for another shoulder blade) |
| `rf` of `undead.py`: 0.04 mm more than `config.r_feature`. Look at which of the two a function means by `rf` | `kits::monster::undead::rf(cfg, r)` |
| the ghouls (`ghoul.py`, `ghast_gravecaller.py`, `lacedon_ghoul.py`); `Garment` of `undead.py` | `kits::ghoul`; `kits::undead::Garment` |
| `np.polyfit`, `CubicSpline`, a closed smooth curve; noise inside `Displace`; a sheet of cloth; a solid of dense points | `kits::common`: `polyfit`, `cubic_line`, `smooth_loop`, `grain`, `Cloud`; `kits::parts::sheet` |
| an arm with the sleeve tied up above the elbow, for Rust figures (no Python original) | `kits::folk::sleeved` |
| a woman's head in a kerchief knotted under the chin, for Rust figures (Salt Raker, Reed Cutter) | `kits::folk::kerchief_head` |
| a plait of two rows of lobes with a tie and a tuft, for Rust figures (Goatherd, Skald) | `kits::folk::plait` |
| a woman's face with its own brows, nose and mouth, for Rust figures (Dairymaid, Toll Collector) | `kits::faces::woman` |
| a garment or plate of even thickness from a `Gown`, open where a function says so, for Rust figures (Longhouse Chief, Armorer) | `kits::folk::shell` |
| places for fur or scales spread over a field that do not depend on the order of mesh vertices (Krampus) | `kits::monster::num::scattered` |
| fur trim with tufts round a hem, cuff or hood, for Rust figures (Snow-Block Builder, Kayak Hunter) | `kits::arctic`: `fur`, `circle` |
| a fur-trimmed coat in layers, boots, sleeves with a hand or mitten round a rod, a woman's face with open or squeezed eyes, for Rust figures (Fish Smoker, Signal Watcher, Hide Scraper) | `kits::arctic`: `coat`, `hem_fur`, `boot_leg`, `sleeve`, `mitt`, `woman` |
| a fur-trimmed hood, a sleeve on an arm of given joints, a hand with each finger bent by itself, the relief of long hair, a spring trap, for Rust figures (Bone Carver, Fur Trader, Trapper) | `kits::arctic`: `hood`, `sleeve_on`, `hand`, `locks`, `trap` |
| (Rust only) head and jointed leg with a paw of a sled dog, about 7 mm at the shoulder (Sled Driver, Sled Kennel and Shed) | `kits::sled_dog`: `dog_head`, `dog_leg` |
| a snowshoe, whole or broken off; a frame drum held by its bar; a saddlebag, a wound turban, for Rust figures (Sled Driver, Ice Shaman, Camel Driver) | `kits::arctic::snowshoe`; `kits::steppe_folk::frame_drum`; `kits::desert_folk`: `saddlebag`, `turban` |
| bundles spun in silk, small spiders, a spider the size of a cat, mail as the folds of a `Gown`, long straight hair, for Rust figures (Spider Priestess, Pit Warden, Silk Spinner, Drow Matron) | `kits::drow_folk`: `spun`, `young`, `tame_spider`, `mail`, `long_hair` |
| worn paving, a bare arm or leg, a strapped sandal, ear spools, a feather, carved signs, for Rust figures (Cacao Grinder, Ball Player, Star Reader) | `kits::temple_folk`: `paved`, `bare_arm`, `bare_leg`, `sandal`, `ear_spools`, `feather`, `sign` |
| a headcloth fitted to any skull, a wide sash with fringed ends, an arm in a wide sleeve round something it holds, stacked bracelets, for Rust figures (Spice Merchant, Dyer, Caravanserai Keeper) | `kits::desert_folk`: `Headcloth`, `sash`, `wide_arm`, `bracelets` |
| a bowl on three feet, wound smoke, a strip of cloth along a line, a sitting monkey, for Rust figures (Sun King, Altar Priestess, Spirit Healer) | `kits::temple_folk`: `tripod_bowl`, `smoke`, `strip`, `monkey` |
| a bare foot in any direction, a fish, a crab, a flat scroll, trodden earth, a short coat of tufts, a table fork, for Rust figures (Aswang, Tiyanak, Nuno sa punso, Sigbin, Sarimanok, Berberoka, Drop bear, Tokoloshe) | `kits::folklore`: `bare_foot`, `fish`, `crab`, `scroll`, `earth`, `coat`, `fork` |
| frames of a body that stands or sits, an arm with any sleeve that holds something or has an open hand, a cloak, hems of leaves, ivy, roots, a fox, rabbit, owl, dormouse or frog, sand, a mud-brick wall, scales on cloth, for Rust figures (Treetop Sentinel, Council Speaker, Gate Sentry) | `kits::forest_folk`: `Body`, `holding`, `open_arm`, `cloak`, `leaves`, `ivy`, `root`, `fox`, `rabbit`, `owl`, `dormouse`, `frog`, `turned`, `sand`, `mud_wall`, `scales` |
| boggy ground with pools, a plank deck over water, a coil of rope, an arm that holds a rod, a firefly, for Rust figures (Swamp Guide, Bog Smith, Trap Fisher) | `kits::marsh_folk`: `mire`, `deck`, `coil`, `rod_arm`, `firefly` |
| a buttress root, a plant leaf as broad as a hand on its stalk, an orchid, a cable of three strands, turns of cord round a pole, for Rust figures (Blowgun Hunter, Bridge Weaver, Canoe Paddler) | `kits::jungle_folk`: `buttress`, `broad_leaf`, `orchid`, `cable`, `lashing` |
| a leg with stocking or boot, an arm that holds a rod, a ruffled sleeve, a mouth open in speech, eyebrows, combed hair, a garment open in front, for Rust figures (Playwright, Coachman, Dressmaker) | `kits::city`: `leg`, `reach` with `hold`, `ruffled_sleeve`, `talking`, `brows`, `combed`, `front_opening` |
| a settled gull, beak open or shut (Harbor Master, Fish Smoker) | `kits::folk::gull` |
| a cat asleep in a curl (Baker, Rice-Wine Brewer); pointed ears for a human head (Bowyer, Banker) | `kits::folk::sleeping_cat`; `kits::faces::pointed_ears` |
| an ant 4.6 mm long that walks on any surface, with a sugar cube if wanted (Master Confectioner, Thatched Pole House) | `kits::ants::Ant`: `parts`, `frame`, `cube` |
| an arm in a tied-up sleeve with its hand round a rod, a sheet apron with a rolled edge, a woven basket, balls of yarn, for Rust figures (Weaver, Tanner, Village Brewer) | `kits::rustic` |
| a woven basket that leans or flares; courses of dry stone on a wall of any shape, for Rust figures (Terrace Farmer, Smelter Worker) | `kits::rustic::basket_in`; `kits::sculpt::courses` |
| robes of the Japan-Inspired Village: crossed collars, wide sash with drum knot, long sleeves with an arm, pinned-up hair, sandals, a paper umbrella, someone kneeling on their heels, for Rust figures (Tea Master, Inn Hostess, Silk Merchant); the sleeves in motion (Shrine Maiden) | `kits::kimono`; `sleeve_flying`, `arm_flying` |
| warriors of the Japan-Inspired Village: armor of laced plates (cuirass, skirt panels, shoulder and thigh plates, sleeves, shin guards), helmet, swords worn in the sash, a hand closed round a rod with its thumb toward a given side, pleated trousers, topknot, a sparrow, for Rust figures (Sworn Retainer, Castle Lord, Checkpoint Officer) | `kits::samurai` |
| grazed ground with tufts, tall boots, sleeves with turned-back cuffs, closing edge, collar and sash of a side-fastened robe, elbow and wrist of an arm that holds a rod, head and mane of a foal, for Rust figures (Horn Bowyer, Milk Churner, Field Smith, Horse Herder, Sky Shaman, Great Khan) | `kits::steppe_folk`: `turf`, `boot_leg`, `sleeve` (`sleeve_on` for an arm of given joints), `closing`, `sash`, `reach`, `foal_head`, `foal_mane` |
| a wide sleeve, open at the forearm, with the arm in it, for Rust figures (Village Chaplain, Bishop, Sunken Shrine Keeper) | `kits::folk::wide_sleeve`; `wide_sleeve_on` for an arm of given joints |
| bell sleeve; open book, scroll, crossbow bolt; boat; faceted boulder of `galeb_duhr.py`; the ogre's grip | `kits::garb::bell_sleeve`; `kits::props`; `kits::sea::boat`; `kits::sculpt::Boulder`; `kits::ogre::grip` |
| `Swept` (a body with relief that follows its spine) and `Sheet` (a web with folds and veins) of `stirge.py`, `darkmantle.py` | `kits::skin`: `Swept`, `Web` |
| `_bone` and the carcass of the scavenging dogs; `priestess.face_ops`; `spine_coords` with another up; single plated segments, a leg that stands on the ground | `kits::wolf`: `long_bone`, `carcass`; `kits::pose::gentle_face`; `kits::monster::spinefur::spine_coords_up`; `kits::arthro`: `plated`, `jointed_shells`, `standing_leg` |
| gilled caps, toadstools growing out of a surface, bracket fungi, a cavern floor; a goblin's head that winces, stares or grins | `kits::fungus`; `kits::goblin` |
| a standing goblin's trunk to dress, with points on its skin, for Rust figures (Glowcap Barkeep, Lizard Handler) | `kits::goblin::Trunk` |
| a second field on the same grid, joined later; pieces that do not reach the ground left out | `Field::like`, `Field::merge`; `kits::common::grounded` |
| a trunk, neck and tail swept along one line with an elliptical section; rows of scales that follow it | `kits::sweep`: `Sweep` (`round_coords` for tight coils), `scales` (Giant Lizard, Allosaurus, Constrictor Snake) |
| a body along a curved center line (`_Coils` of `giant_snake.py`, `_Spine` of `giant_centipede.py`); ridged bark, a bowed leaf (blights) | `kits::spine`; `kits::foliage`: `Bark`, `bowed_leaf` |
| arms, legs, fists and patches of hair of the big humanoids; the cloven hoof and claws of the boars (also their head, legs and bristle crest: Boar, Giant Boar); an otyugh's or beholder's eye | `kits::ogre`: `arm`, `leg`, `fist`, `hair_patch`; `kits::boar::hoof_ops`; `kits::monster::otyugh::eye` |
| a whole snake with keeled scales, belly plates and an adder's zigzag; axes of a paw or head from the way it points, for Rust figures (no Python original) | `kits::serpent::Serpent`; `kits::place::facing` |
| a seahorse's body of bony rings and ridges at any size, with points on its skin, and rayed fins, for Rust figures (Giant Seahorse, Seahorse) | `kits::seahorse`: `Body`, `Skin`, `fin` |
| a hand closed round a rod (`yokai_kit.py`) | `kits::monster::yokai::grip` |
| the scaled serpent body of `lindworm.py`; `jar` of `ammit.py` | `kits::wetland`: `Hide`, `Part`; `kits::nile::jar` |
| an arrow standing in something, dressed stones (`knight.py`); dense cloth and the crossbow of `assassin.py`; turned cylinders, rings and a hand with set curls (`beacon_keeper.py`) | `kits::courtly`: `arrow`, `block`; `Sheet`, `crossbow`; `cyl`, `ring`, `hand` |
| `boulder` of random planes; `_crack` along a surface; `_skull` of `skeleton_mage.py`; a helmet with a nasal | `kits::sculpt::boulder`; `kits::elemental::crack`; `kits::undead::speaking_skull`; `kits::pose::nasal_helm` |
| plates, limbs, square faces and gears of the modrons, their hourglass and snail (`modron_monodrone.py`); hooves and leaves of `satyr.py`; head, hair, hand and sleeve of `rusalka.py`; body, relief and fins as one skin along a spine (Hippocampus, Onamazu) | `kits::modron`; `kits::satyr`; `kits::robed`; `kits::swept` |
| closed fist of `biped.py`; `fur_pass` without a default coat; convex solids of planes, ice crystals; a shape written in local axes; `np.convolve(x, w, "valid")` | `kits::biped::fist_ops`; `kits::fur::Bald`; `kits::sculpt`: `hull`, `ice_crystal`, `in_frame`, `averaged` |
| `Worm`, `sword_ops`, `helm_ops` of `grick.py`; `bullywug.py`; `scimitar_ops` of `goblin_scimitar.py`; `_helmet` of `dire_worg.py` | `kits::grick`; `kits::monster::bullywug`; `kits::scimitar`; `kits::monster::parts::dented_helmet` |
| head and paws of `black_shuck.py`; `ChitinBody`, `_eye`, `_stalk`, `_dir`, `_surf` of `beholder.py` | `kits::monster::black_shuck`; `kits::monster::beholder` |
| `_web`, `_drape`, `_strand` of `vodyanoy.py`; an open webbed hand; a tongue of fire; the blade at the tip of a dragon's tail | `kits::sea`: `web`, `drape`, `strand`, `hand`; the gull of `fisherman.py`: `gull`; `kits::fiend::tongue`; `kits::true_dragon::tail_spade` |
| `limb_regions` of `bodyfur.py`; `gaussian_filter(..., truncate=t)`; `np.nonzero(np.abs(f.d) < band)` | `kits::fur::limb_regions`; `Field::blur_cut`; `f.ripple(band, ..)`, `f.near_surface(band)` |
| `triceratops.py`: scales on a jittered lattice, pillar legs, ferns, logs, mud and tracks; flippers of `archelon.py` | `kits::dino` |
| `shrieker.py`, `myconid_adult.py`, `myconid_sovereign.py`: large caps with gills, the bell cap and fingers of the small myconids, veils, bracket fungi | `kits::fungi` (toadstools growing out of a surface: `kits::fungus`) |
| bony arms, slender hands and hanging sleeves of the robed yokai; `_feather` and rocky ground of `tengu.py`, maple leaf; `Skin` of `amabie.py` | `kits::thin_arms`; `kits::monster::yokai`; `kits::monster::loft` (`Skin`, `row`) |
| the body of `faerie_dragon.py` and `pseudodragon.py`; `lizardfolk.py`; `bugbear.py`: head, arms, hands, feet, morningstar | `kits::monster::small_dragon`; `kits::monster::lizardfolk`; `kits::monster::bugbear` |
| `_ribbon`, `_rope`, `_inside` of `scarecrow.py`; `sword_ops` of `grick.py`, `_lantern` of `rug_of_smothering.py` | `kits::strips`; `kits::litter` |
| a part turned, moved or stretched (`Flat` of `sobek.py`); `_in` of `bulette.py`; a grooved flat strap | `kits::prims`: `Posed`, `Stretched`, `within`, `Strap` |
| `Sweep` of `merfolk_wavebender_crest.py`; a round limb segment without a rim; quills lying on fur | `kits::sea::Swept`; `kits::arthro::Podomere::plain`; `kits::spinefur::Spines::relief` |
| `f.d` searched for the highest node; a sealed void inside a solid filled | `kits::common::top_of`; `mesh::fill_voids` |
| `no_specks` of `loft.py`: small loose shells left by a cut | `mesh::no_specks` |
| baseline figures: `minilib.py` (`ell`, `cap`, `chain`); `dnd-minis/src/sdf.py`; `surface.py`; `humanoid.py` (body, head and headgear, clothes and armor); `props.py` | `kits::baseline::Shapes`; `kits::node`; `kits::relief`; `kits::humanoid` (`Person`), `humanoid_head`, `humanoid_dress`; `kits::held`. Name the model `baseline_KEY` |
| a flat, creased tongue along a curve, ending in a point: fire, a breaking wave | `kits::flame::Flame` (Will-o'-Wisp, Water Weird) |
| `orc_warrior.py`, `tailor.py`: cloth panels, seams, welts, veins, relief on one layer of clothing; tufts of hair of `folk.py` | `kits::outfit` |
| the hood of `hooded_stranger.py`, an elf's face in it; `wizard_mentor.py`: robe, bell sleeves, mantle, book, staff | `kits::hood`; `kits::wizard` |
| `goblin_scimitar.py`: head, sinewy limbs, clawed hands and feet, wraps; the head, skin and scutes of `lizardfolk.py` | `kits::skirmisher`; `kits::lizard` |
| `giant_frog.py`: webbed feet, legs along a line; parts of `mushhushshu.py` that other figures use | `kits::monster::frog`; `kits::monster::mushhushshu` |
| `band`, `tube`, `hand` of `la_llorona.py`; the plank floor of `domovoi.py`; a boulder cut by planes | `kits::loft`: `band`, `tube`; `kits::thin_arms::long_hand`; `kits::parts`: `plank_floor`, `Boulder::faceted` |
| `cKDTree(points).query(P, k)`; slivers pared off (`_open` of `konaki_jiji.py`); a field on a finer grid | `kits::common::Sites` (K nearest, within a reach); `kits::edt::open`; `Field::refined` |
| a badger's head with its striped mask, digging paws, a coat of pointed locks laid along a flow, for Rust figures (Giant Badger, Badger) | `kits::badger`: `Head`, `Paw`, `locks` |
| a weasel's long flat head with its mouth open and eyes, ears, teeth and whiskers, and its clawed paws, for Rust figures (Giant Weasel, Weasel) | `kits::weasel`: `Head`, `Paw` |
| a bird's feather with shaft, barbs and cross bars, for Rust figures (no Python original) | `kits::plumage::Plume` (Giant Owl) |
| `rng.standard_exponential()`, `rng.dirichlet((1, 1, 1))` | `Rng::exponential`, `Rng::shares` |
| `palisade.py` (`_strip`, `_wall_run`, `_leaf`, `_skull`, `_torch`, `_drop_bar`, `_walk`; the gate's `_log` stays in Python for `swamp_palisade.py`); `carpenter.py` (`_ell`, `_earth`) | `kits::palisade`; `kits::carpenter` |
| `Noise2`, `Noise3`, `textured_base` | same values |

Not here yet, add with a test when needed: other random draws (arrays of `integers` or `choice`), k-d trees
(`kits::common::nearest` looks at every point), Gaussian filter.

**Heroes** (`src/heroes/`) are combinations of a race and a class; the model of a pair has the key `hero-RACE_CLASS`.

- `classes/`: all 13 classes. `races/`: all 69 races.
- `mod.rs` holds the traits `RaceKit` and `ClassKit` and puts a hero together (`compose.py`); `core.rs` is `core.py`,
  `headgear.rs` and `wear.rs` are what the former `headgear.py` and `parts.py` gave the outfits.
- Shared by several races: `races/avian.rs` (a `Bird` with its beak, crest and wings), `taur.rs` (set `Race::taur` to the
  scale of the animal), `beasthead.rs` (the place of an animal's head), `beast.rs` (tails, claws, scales, clawed feet),
  `variants.rs` (pointed ears).
- The Python file of a ported race keeps the description, name, size, tags and color, and says `RUST = True`.
- The Python classes hold the same. `compose.build` refuses a race or class without `RUST = True`.
- The Python originals are in the history. To compare a hero with its original:
  `python3 dnd-models/compare_port.py heroes:RACE_CLASS --draft --rev af10d66c`.

To add a race, write `races/KEY.rs` (`races/elf.rs` is a short example), add it to `races/mod.rs`, and add a Python file
like `races/elf.py` and a line in `heroes/roster.py`.

## Groups

`python3 dnd-models/port_status.py` shows the progress of the seven groups, `port_status.py 3` what is left in group 3.
The group follows from a file's folder, name and creature type.
