# mesh_viewer: STL / 3MF viewer with transparency, a model library and a D&D catalog

## Install

The setup wizard installs what is missing, builds the program and puts it in the applications or Start menu:
`installer/install.sh` on macOS and Linux, `installer\install.cmd` on Windows. `installer/README.md` lists what the
computer needs, the options, and how to update and remove it.

## Build and run

Requires Rust 1.88 or newer (https://rustup.rs), git, cmake, a C++ compiler (for the Manifold library) and an OpenGL 3.3
capable graphics driver.

    cd mesh_viewer
    cargo run --release -- ~/Models                  # open a folder as the library
    cargo run --release -- samples/transparent_demo.3mf
    cargo run --release                              # reopens the last library folder

On Linux, the file dialog and window need the usual development packages, for example
`sudo apt install libgtk-3-dev libxkbcommon-dev libwayland-dev`.

To start it without a terminal window:

* **Windows:** after `cargo build --release`, open `target\release\mesh_viewer.exe`, or a shortcut to it. It has
  its own icon and opens no terminal. Error output is not shown in a terminal either; the program shows its errors itself.
* **macOS:** `tools/make_macos_app.sh` builds `target/Mesh Viewer.app`; `tools/make_macos_app.sh /Applications`
  puts it with the other programs.

## Window layout

* **Library (left).** Open a parent folder; every `.stl` / `.3mf` in it and its subfolders
  is listed (hidden folders are skipped). Filter by text, folder, format and tags; sort by
  name, folder, size or date. Click a model to open it, ↑/↓ to step through the list.
  ⌘/Ctrl-click and Shift-click select several. Right-click, or use the details pane at the bottom, to
  tag, move, rename, show in Finder or copy the path.
* **View tools (right).** Camera presets, fit, orthographic/perspective, field of view;
  shaded / shaded + edges / wireframe; grid (with spacing), axes, size box with dimensions;
  background color, light and ambient levels; X-ray with opacity slider; show
  all / transparent only / opaque only; explode slider. Per part: show/hide, solo, color,
  opacity, and X/Y/Z offset to move it out of the way.
* **Top bar.** File menu (open folder, open file, recent folders, rescan), View menu (panels, camera
  presets, and **Theme**: Tavern, Underdark, Feywild, Frostfell, Avernus, or Basic, which is egui's
  own look), help, and the current model's name, part count and triangle count.

Models load on a background thread, so the window stays responsive with large files. When
you step through the list faster than files load, the skipped files are never parsed.

## Thumbnails

Each row in the library shows an iso-view preview; hover a row for a larger one. The 🖼
button next to Sort switches back to compact one-line rows. Previews are drawn on
background threads with a small software renderer (rows on screen first, then a few rows
either side) and cached as PNG files in `~/Library/Caches/mesh_viewer/thumbs` (macOS),
`~/.cache/mesh_viewer/thumbs` (Linux) or `%LOCALAPPDATA%\mesh_viewer\thumbs` (Windows).
The cache key is the file name, size and modification time, so moving or renaming a folder
does not redraw its previews, and editing a model does. File → Clear cache
deletes them all, and the pictures and models of catalog items (see below).
Files not used for 90 days are deleted when the program starts.

## Tags

Tags are stored in `.mesh_viewer_tags.json` in the library folder, keyed by path relative
to that folder, so the tags travel with the folder (Dropbox, a network share, another
computer). Moving or renaming a file from inside the viewer keeps its tags. A file moved
outside the library loses its tags. Files moved or renamed with other programs lose their
tags until moved back.

If the tag file cannot be read (damaged, or written by a newer version), the viewer says so and
never overwrites it: the next tag change renames it to `.mesh_viewer_tags.json.unreadable-1`
and starts a new file.

* Add: type in the details pane and press Enter, click a suggested tag, or right-click → Add tag.
* Remove: click the ✖ on a tag chip.
* Filter: click tag chips under the search box (several = must have all), or type `#name`.
* Rename or delete a tag everywhere: right-click its chip under the search box.

Moving never overwrites an existing file. "Move to…" lists every folder in the library,
can create a new one (`name` or `sub/name`), or pick any other folder.

The last library folders and the theme are remembered in `~/.mesh_viewer.json`.

## D&D catalog

New models are written in Rust (`dnd-models/`), and the existing Python models are being ported. Both kinds are in the
catalog. A Rust model is built by the program itself, so its Python file only works with a version that contains it.
The program shows an item from its own Rust model whenever it contains one, also if the catalog file still holds the
Python version. Only a file you imported yourself decides on its own.

🎲 in the top bar (or `D`) opens an index of everything the D&D Python sources can build: monsters, NPCs,
every race and class combination, buildings, props and battle maps. Everything the catalog needs is in one file,
`dnd/catalog.sqlite`: the index, the Python sources (`dnd-minis/` and `dnd-maps/`), map files, fonts and preview
pictures. To give someone the catalog, give them that file; they open it with **File → Open D&D catalog file…**. **3D viewer** in the top bar, `Esc` or `D` goes back; opening a folder or file does too.

1. **Filter by tags.** Groups combine: environment *arctic* + kind *monster*. Within a group, "any of" shows arctic
   or forest, "all of" shows what lives in both. The search box matches names and every tag. Heroes and most props fit
   everywhere (environment `any`) and are hidden by an environment filter unless "Include items that fit everywhere"
   is ticked.
2. **Look.** Click a picture for its stat block and tags. **Double-click** it (or "View in 3D") to see the model in the
   3D viewer. The first time, a draft of it is built, which takes a few seconds; a figure of your own
   in Python needs Python for it (below). After that it
   opens at once. Its four views stand beside it, in the view tools; click one to turn the model to it. A building in several pieces shows them side by side. `D` goes back to the catalog. Battle maps
   have no 3D model: they open in the map window (below).
3. **Fill the basket** (bottom right). Press **+** on a picture, or select several (⌘/Ctrl-click, Shift-click,
   "Select all shown") and choose **Add to basket**. Filters, searches and selections do not change the basket, so
   figures, heroes, buildings, props and maps from different searches can be mixed. Set the copies there or in the details
   pane. The basket is kept until you empty it, also when the program is closed. A battle map goes in alone; "Put the map
   and all of these into the basket" in its details also takes the figures and buildings it uses.
4. **Create 3D files…** in the basket builds everything in it in one go and writes STL files (PDF for maps) to a folder. Only battle maps need Python for it (below). *Draft* is a quick
   look; *Print* is full detail and takes much longer. Several items are built at the same time. The export can be hidden
   while it works, or cancelled; finished files are kept. `print_list.csv` in the folder lists the copies, the
   files and the items that failed or should be checked. "Open in viewer" opens the folder as a library, with the
   environment, kind and creature tags set.

**Campaigns** (top left) are named lists to keep, one for each adventure. "Add to campaign" puts the selected items into the
open one; a battle map brings the figures and buildings it uses, in the numbers it uses. "Add all to …" copies the basket
into the campaign, "To basket" the campaign into the basket, and "Create 3D files…" below the campaign builds it directly.

**Under the base.** Every figure has its name engraved under its base, wrapped to stay readable. The export window
offers hit points (on at first), armor class and challenge rating besides. They are engraved where the figure has a
stat block and the base has room: the last ones are left out if the text would become too small, and the log says so.

Click a tag in the details pane to filter by it; right-click to remove it from the item. Add your own as `boss` or
`environment:arctic`. Campaigns, the basket and your own tags are stored in `~/.mesh_viewer_dnd.sqlite`, not in the index.

**Models in Rust** need neither Python nor a stored picture. The program draws their cards when they come onto the screen,
from a draft. The details show four views (front, three-quarter, side, back), and the 3D viewer the model itself, first
as a draft, then in print quality after some seconds. The text under the base is only in the files you create: the program engraves, checks and writes those itself too, in a
second process for each item.

**Map window.** Double-click a battle map (or "View map") to zoom into it. The mouse wheel, a pinch or a double-click zooms at
the pointer, dragging moves the page; `+`, `-`, the slider and the arrow keys do the same, and `0` or "Fit" shows the whole page. The
small catalog picture is there at once. The first time, the map's PDFs are built and drawn at 120 dpi, which takes some
seconds and needs Python (below); the sharp picture then takes its place, with a tab for each page of the player and DM sheets. The
DM layers of the map stay hidden, as in the PDF.

**Kept models and pictures.** The models shown in 3D and the pages of maps are kept in the `figures` folder next to the thumbnails, the drawn
pictures in `pictures`. They are made again when the program changes, the models and pages also when the catalog file does.

**Python.** Python 3.9 or newer with some packages is needed only to create battle maps or see them in full detail, and for figures from Python files you imported that this program has no Rust model for. If none is found, "Set up Python"
installs them into a separate folder, shared with `stl-export`. `MESH_VIEWER_PYTHON` selects a certain interpreter,
`MESH_VIEWER_DND` a certain catalog file (or the folder holding `catalog.sqlite`). Otherwise the file chosen last is
used, then `dnd/catalog.sqlite` above the current folder or the program. To build with Python, the sources are
unpacked from the file into a temporary folder, which is removed afterwards. **Show source** in the details pane shows an item's
Python file.

View → Animations switches off the start-up and export animations. A click or key skips the start-up one.

### Importing files

New and changed figures do not need a new `catalog.sqlite`. Every figure, race, class, building and map file carries its
own catalog entry (name, size, hit points, AC, CR and all tags) in a comment block at its end, and the program reads that:

* **File → Import D&D files…** adds one or more `.py` or `.yaml` files. Everything already in the catalog stays; an item
  that is there already is updated.
* **File → Import D&D folder…** adds every such file in a folder. Choose the folder that holds `dnd-minis` and `dnd-maps`
  to import everything (about a minute the first time, because the pictures are made smaller; later only what changed).

A file chosen in its place in the source tree brings its picture and any changed shared modules it needs. A file on its
own (a download, for example) can lie anywhere; its picture is taken from beside it if it is called as in the block
(`wolf.jpg`), and the program says so if it needs a module the catalog does not have. A race file adds that race in every
class, a class file that class in every race. Import only files you trust: they are programs, and run when you create 3D files.

Imports go to `~/.mesh_viewer_catalog.sqlite`, which starts as a copy of the catalog in use, or empty if there is none, and
is used from then on (unless `MESH_VIEWER_DND` is set). To go back, use File → Open D&D catalog file…; to start over,
delete it. A file deleted from the source tree stays in the catalog.

`tools/embed_tags.sh` writes the blocks, from the rosters and tag tables described below. Run it after adding an item or
changing its tags and commit the result; `tools/embed_tags.sh --check` tells whether a block is missing or out of date.
The format is described in `dnd-minis/src/embedded.py`.

### The index

`dnd/catalog.sqlite` is generated by `tools/import_dnd.sh`, which runs `dnd/build_index.py` on `dnd-minis/` and
`dnd-maps/`. It can be queried directly:

    sqlite3 dnd/catalog.sqlite "SELECT id, name FROM tagged WHERE facet = 'environment' AND value = 'arctic'"

| Table / view | Content |
|---|---|
| `items` | one row per buildable item: name, kind, size, base, source file, preview, description; `hp`, `armor_class`, `challenge`, `stat_block`, and `hp_note` where there are no hit points |
| `tags`, `item_tags` | facet and value (environment, creature_type, race, role, weapons, origin, theme, set, ...) and where each link comes from |
| `tagged` | view joining the three |
| `map_items` | what each battle map places on the table |
| `files` | the packed files: `source` (Python sources, map files, fonts; zlib-compressed) and `preview` (WebP, at most 960 px; none for a model in Rust), keyed by the paths in `items.source` and `items.preview` |
| `meta` | `schema` (3) and `source_commit`, the revision the sources come from (`personal_commit` in a file built before the sources moved here from `Personal`) |

**Hit points and damage.** `hp` is the standard number engraved under the base, from the table in
`dnd-minis/src/detailkit/engrave.py` (SRD hit points, or a stand-in such as "HP 4 (Commoner)").
Figures without one keep that table's label in `hp_note`: Folklore, Myth, Player character (every race and class
hero), ..., or "No SRD stat block" where the base carries the name only. Armor class, challenge rating and the tag facets `damage` (types its attacks deal), `resistance`,
`immunity` and `vulnerability` come from the SRD stat block with that name (the stand-in, else the figure's name,
else `STAT_BLOCKS` in `dnd/extra_tags.py`) in the edition that has those hit points; shapechanger forms are merged.
The catalog sorts by hit points, challenge rating or armor class (Sort, above the grid); items without the value
come last. The stat blocks are a snapshot in `dnd/srd_monsters.json`, written by `python3 tools/fetch_srd.py` from
[5e-bits/5e-database](https://github.com/5e-bits/5e-database) (MIT). It contains material from the System Reference
Document 5.1 and 5.2 by Wizards of the Coast LLC, licensed under
[CC-BY-4.0](https://creativecommons.org/licenses/by/4.0/legalcode). Creatures outside the SRD (17: aarakocra, banshee, bullywug, cyclops sentry, faerie dragon, jackalwere,
merfolk wavebender, mud and smoke mephits, needle and vine blights, psychic gray ooze, scarecrow, troglodyte, water weird,
yeti, young remorhaz) take their numbers from `dnd/other_stat_blocks.json`, entered by hand from the Monster Manual (2014;
2024 for the cyclops sentry, the wavebender and the psychic ooze): hit points, AC, CR and damage
types only, no stat-block text. One more block there is homebrew: the Normal Squirrel, a joke, with the numbers of the SRD 5.1
Weasel and made-up immunities and resistances. A block there is used only where its hit points equal the engraved ones.

    sqlite3 dnd/catalog.sqlite "SELECT name, hp, challenge FROM items WHERE id IN (SELECT id FROM tagged WHERE facet = 'immunity' AND value = 'fire') ORDER BY hp DESC"

Environment tags come from `dnd-minis/src/environments.py`. Items missing there are covered by
`dnd/extra_tags.py`: SRD lists from Open5e where the creature has one, otherwise read from the figure's own
description. `item_tags.source` tells them apart.

Origin tags (folklore origin) come from the figure's own description and from `dnd/origins.py`, which names the article
each one rests on. Origins of a single district are filed under a larger one (Orkney and Shetland under Scottish, Alpine
and Bavarian under Germanic, ...) and kept as a `region` tag. The build prints the number of monsters per origin against
the goal in that file: 21 for Germanic, Norse, Scottish, Irish, Greek, Roman and Britannic, 10 for the others.
Rewording a description can drop the phrase a tag was read from. The build therefore stops with an error, and leaves
the old file in place, if a figure loses an origin or region it has in `dnd/catalog.sqlite`: add it to
`dnd/origins.py`, or pass `--allow-lost-origins` if the tag was wrong.

The figures, buildings and maps are made in `dnd-minis/` and `dnd-maps/`; see the README in each. To bring changes there into
your catalog, import them (above). To rebuild the shared file, commit them and run `tools/import_dnd.sh`. It packs the committed sources (`HEAD`, or the revision
given) into `dnd/catalog.sqlite`. Issue numbers in sources written before the move are those of the `Personal`
repository; the issues moved here name their old number. Pillow with WebP support is needed to shrink
the previews (`PYTHON=<interpreter>` picks one); without it the file grows several times larger. Adding `--check`
(`tools/import_dnd.sh --check`) exits with an error if an item still needs an environment or
a preview. The file stays below GitHub's 100 MB limit for one file: about 16 MB for 2,006 items.

## Controls

| Input                          | Action                                         |
|--------------------------------|------------------------------------------------|
| D                              | D&D catalog / back to the 3D viewer            |
| Esc                            | Close a dialog or the map window, or leave the catalog |
| Left drag                      | Rotate                                         |
| Right / middle drag, ⇧ drag    | Pan                                            |
| Scroll                         | Zoom toward the cursor                         |
| ↑ / ↓ (or K / J)               | Previous / next model in the list              |
| ← / →                          | Turn the model 15°                             |
| F / R                          | Fit visible parts / reset to iso view and fit  |
| 0 – 6                          | Iso, front, back, left, right, top, bottom     |
| P                              | Perspective / orthographic                     |
| T                              | X-ray on/off                                   |
| W                              | Shaded / edges / wireframe                     |
| H                              | All / transparent only / opaque only           |
| G / A / X                      | Grid / axes / size box                         |
| B                              | Dark / light background                        |
| L / V                          | Library / view tools panel                     |
| ⌘O / O                         | Open folder / open file                        |
| ⌘F / ⌘A                        | Filter the library / select every listed model |

## Transparency

* **3MF**: colours are read from `<basematerials displaycolor="#RRGGBBAA">` and from
  Materials-extension `<m:colorgroup>` / `<m:color color="#RRGGBBAA">`. Any alpha below `FF`
  is drawn see-through, so blocks inside it stay visible. Object-level (`pid`/`pindex`) and
  per-triangle (`pid`/`p1`) properties both work.
* **STL** has no colour or alpha. Use X-ray (T), or the part's opacity slider.
* Transparent parts are drawn after opaque parts, sorted back to front, with blending on and
  back-face culling off.

## Supported

* STL: binary and ASCII (detection does not rely on the `solid` keyword).
* 3MF: meshes, components, build-item transforms, and multi-file Production-extension
  packages (Bambu Studio / OrcaSlicer projects).
* Not supported: textures, multiproperties, slicer paint data (painted areas show the
  object's base colour).
* Sizes are shown in mm. 3MF files in another unit (micron, centimeter, inch, foot, meter) are converted; STL files
  carry no unit and are read as mm.
* 3MF files that expand to more than 20 million triangles, or unpack to more than 1 GiB of
  model text, are refused.

## Files

    Cargo.toml
    src/main.rs      window and render loop
    src/app.rs       application state, actions, mouse and keyboard handling
    src/ui.rs        egui panels and dialogs
    src/catalog.rs   D&D index, filters, campaigns, own tags (SQLite)
    src/catalog_ui.rs  catalog screen, export windows
    src/import.rs    imports D&D source files with embedded tags into a catalog of your own
    src/engine.rs    creates 3D files and maps: runs this program for Rust models, Python for the rest, reports progress
    src/figtags.rs   tag files of the exported figures and their table
    src/previews.rs  catalog pictures
    src/map_view.rs  map window: zoom, pages; src/pdf_pages.py draws the PDFs for it
    src/figures.rs   builds and draws the models written in Rust
    src/anim.rs      start-up and export animations
    src/view.rs      camera, per-part display state, grid/axes/size box, render passes
    src/library.rs   folder scan, filtering, tags, move / rename
    src/loader.rs    background model loading
    src/thumbs.rs    thumbnail rendering and cache
    src/model.rs     shared scene types, 3MF transform math
    src/stl.rs       STL loader
    src/threemf.rs   3MF loader
    dnd/catalog.sqlite   D&D index with the sources, map files, fonts and previews packed in
    dnd/schema.sql       its tables
    dnd/build_index.py   builds it; dnd/extra_tags.py adds tags missing there
    dnd/origins.py       folklore origins and the article each rests on
    dnd/srd_monsters.json  SRD stat-block numbers (AC, CR, damage types); tools/fetch_srd.py refreshes it
    dnd/other_stat_blocks.json  the same numbers, by hand, for creatures outside the SRD
    tools/embed_tags.sh  writes the tags of every item into its source file, for File → Import
    tools/import_dnd.sh  rebuilds dnd/catalog.sqlite from dnd-minis/ and dnd-maps/
    tools/make_icon.py   draws assets/icon.png, .ico and .icns; build.rs puts the .ico into the Windows .exe
    tools/make_macos_app.sh  builds Mesh Viewer.app
    installer/           setup wizard for macOS, Linux and Windows, and its tests
    dnd-models/          figures and buildings modeled in Rust, how to add and port them
    dnd-minis/           Python sources and previews of the figures, heroes, buildings and props; stl-export
    dnd-maps/            Python sources and previews of the battle maps
    samples/transparent_demo.3mf   clear blue box around an opaque red block

`cargo test` runs the tests (library scan, filter, tags, move, rename; dropping an overtaken load; thumbnail drawing, cache keys and cleanup; D&D filters, campaigns, hit points, damage tags, sorting and origins, every item's source and preview packed in the index; stopping a build).
After `cargo build --release`, `DND_MODELS=$PWD/target/release/mesh_viewer MESH_VIEWER_PYTHON=<python> cargo test --release -- --ignored`
also builds one item of each type; `cargo test --release builds_models -- --ignored` with `DND_MODELS` alone those that need no Python.
