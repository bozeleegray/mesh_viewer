# mesh_viewer: STL / 3MF viewer with transparency and a model library

## Build and run

Requires Rust 1.70 or newer (https://rustup.rs) and an OpenGL 3.3 capable graphics driver.

    cd mesh_viewer
    cargo run --release -- ~/Models                  # open a folder as the library
    cargo run --release -- samples/transparent_demo.3mf
    cargo run --release                              # reopens the last library folder

On Linux, the file dialog and window need the usual development packages, for example
`sudo apt install libgtk-3-dev libxkbcommon-dev libwayland-dev`.

## Window layout

* **Library (left).** Open a parent folder; every `.stl` / `.3mf` in it and its subfolders
  is listed (hidden folders are skipped). Filter by text, folder, format and tags; sort by
  name, folder, size or date. Click a model to open it, ↑/↓ to step through the list.
  ⌘-click / ⇧-click select several. Right-click, or use the details pane at the bottom, to
  tag, move, rename, show in Finder or copy the path.
* **View tools (right).** Camera presets, fit, orthographic/perspective, field of view;
  shaded / shaded + edges / wireframe; grid (with spacing), axes, size box with dimensions;
  background colour, light and ambient levels; X-ray with opacity slider; show
  all / transparent only / opaque only; explode slider. Per part: show/hide, solo, colour,
  opacity, and X/Y/Z offset to move it out of the way.
* **Top bar.** File menu (open folder, open file, recent folders, rescan), panel toggles,
  help, and the current model's name, part count and triangle count.

Models load on a background thread, so the window stays responsive with large files. When
you step through the list faster than files load, the skipped files are never parsed.

## Thumbnails

Each row in the library shows an iso-view preview; hover a row for a larger one. The 🖼
button next to Sort switches back to compact one-line rows. Previews are drawn on
background threads with a small software renderer (rows on screen first, then a few rows
either side) and cached as PNG files in `~/Library/Caches/mesh_viewer/thumbs` (macOS),
`~/.cache/mesh_viewer/thumbs` (Linux) or `%LOCALAPPDATA%\mesh_viewer\thumbs` (Windows).
The cache key is the file name, size and modification time, so moving or renaming a folder
does not redraw its previews, and editing a model does. File → Clear thumbnail cache
deletes them all.

## Tags

Tags are stored in `.mesh_viewer_tags.json` in the library folder, keyed by path relative
to that folder, so the tags travel with the folder (Dropbox, a network share, another
computer). Moving or renaming a file from inside the viewer keeps its tags. A file moved
outside the library loses its tags. Files moved or renamed with other programs lose their
tags until moved back.

* Add: type in the details pane and press Enter, click a suggested tag, or right-click → Add tag.
* Remove: click the ✖ on a tag chip.
* Filter: click tag chips under the search box (several = must have all), or type `#name`.
* Rename or delete a tag everywhere: right-click its chip under the search box.

Moving never overwrites an existing file. "Move to…" lists every folder in the library,
can create a new one (`name` or `sub/name`), or pick any other folder.

The last library folders are remembered in `~/.mesh_viewer.json`.

## Controls

| Input                          | Action                                         |
|--------------------------------|------------------------------------------------|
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
  object's base colour). Sizes are shown in mm, the unit both formats use by default.

## Files

    Cargo.toml
    src/main.rs      window and render loop
    src/app.rs       application state, actions, mouse and keyboard handling
    src/ui.rs        egui panels and dialogs
    src/view.rs      camera, per-part display state, grid/axes/size box, render passes
    src/library.rs   folder scan, filtering, tags, move / rename
    src/loader.rs    background model loading
    src/thumbs.rs    thumbnail rendering and cache
    src/model.rs     shared scene types, 3MF transform math
    src/stl.rs       STL loader
    src/threemf.rs   3MF loader
    samples/transparent_demo.3mf   clear blue box around an opaque red block

`cargo test` runs the tests (library scan, filter, tags, move, rename; thumbnail drawing and cache keys).
