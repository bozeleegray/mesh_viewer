# stl-export

Rust tool, with a window and a command line, that runs the three dnd-minis Python build entry
points (`src/catalog.py`, `src/build_detail.py`, `src/build_village.py`) and collects the STLs
they produce into one folder of your choice, and builds the `dnd-maps` battle-map PDFs into the same
folder. You can build everything or pick individual models and maps.

The scripts write to fixed paths beside their source (`stl/`, `stl_draft/`, `previews/`), and
`catalog.py` overwrites the committed preview sheets. To keep the repository clean, `stl-export`
copies `dnd-minis/src` into a temporary work directory, runs the scripts there, copies the STLs
to `--out`, and deletes the work directory.

## Requirements
- Rust toolchain (`cargo`). Crates: `eframe` (window), `rfd` (folder picker), `serde` (saved settings).
- Any Python 3.9 or newer on the machine. You do not install packages by hand: the tool keeps its
  own virtual environment with `manifold3d>=4 trimesh numpy scipy scikit-image pillow` in
  `~/Library/Application Support/stl-export/python` (macOS), `%LOCALAPPDATA%\stl-export\python`
  (Windows) or `~/.local/share/stl-export/python` (Linux). The window creates it on first launch
  if no interpreter with the packages is found (a few minutes, once); `stl-export --setup-python`
  does the same from a terminal. The base interpreter is the newest standalone Python found,
  preferred over conda/pyenv project environments, which may be deleted later.
  (`--install-deps` instead installs into the `--python` interpreter.) Before any script runs, the tool checks that the
  interpreter can import these modules and exits with code 2, printing the interpreter path
  and the missing modules, if it cannot. The detailed models need manifold3d 4: on 3.x
  several come out as more than one body and fail validation. An older manifold3d counts as missing,
  and Python older than 3.9 is rejected (manifold3d 4 publishes no wheels for it).
- DejaVu Sans, which the models were designed with, ships inside the binary (`fonts/`, with its
  license) and is written next to the scripts at run time, so labels match Linux output on every OS.

## Build
```bash
cd dnd-minis/stl-export
cargo build --release
```
The binary is `target/release/stl-export` (`stl-export.exe` on Windows).

## The window
Run it with no arguments (or `--gui`):
```bash
cargo run --release            # or target/release/stl-export
```
- **Output**: type a folder or click *Choose…*; `~` is expanded. Default `~/Desktop/stl`.
- **Models**: the middle list shows every model, grouped as Heroes, NPCs, Monsters, Detailed figures,
  Village buildings, Village props and Battle maps (PDF). Tick individual models or a whole group; search filters by name
  or key, and *Select*/*Clear* act on what the search shows.
- **Python**: picked automatically. On first launch, if no interpreter with the packages exists, the
  window sets up its own environment (progress in the log) and selects it. The drop-down lists other
  interpreters found on the machine; if one without the packages is chosen, *Set up Python
  automatically* switches back to the tool's own environment.
- **Options**: *Map sheet* picks ARCH E (36 x 48 in) or the 42 x 60 in roll for the maps.
  *FDM-safe variants* grows every figure surface by 0.2 mm (in Rust: `dnd-models/src/kits/humanoid.rs`), so parts
  that are 0.6 mm for resin come out at the 1.0 mm FDM minimum wall.
- **Export** shows a progress bar and the scripts' output; *Cancel* stops the scripts and copies nothing.
  *Copy* puts the whole log on the clipboard and *Copy failures* only the FAIL lines, errors and Python
  tracebacks; log text can also be selected and copied with Cmd/Ctrl+C.
- **Tags**: the search also matches figure ID tags (race, role, creature type, weapons, gear, features, ...;
  see `../README.md`, "Figure ID tags"). *Group figures by* regroups the figures by category, race, creature
  type, role, size, armor or pose; hovering a figure shows all its tags.
- Settings and the selection are saved between runs.

The model list is read from the rosters with Python's `ast` module (`src/list_models.py`, embedded in
the binary), so it appears even before the 3D packages are installed.

## Command line
```bash
stl-export --out ~/Prints/dnd-minis
stl-export --out ~/Prints/dnd-minis --quality draft --jobs 4 --clean
stl-export --out D:\Prints\minis --only detail,village --fdm
stl-export --list
stl-export --list-tags --tag weapons~bow
stl-export --out ~/Prints/undead --only detail --tag creature_type=undead
stl-export --out ~/Prints/party --tag category=hero --tag race=elf,half-elf,dwarf
stl-export --out ~/Desktop/stl --keys catalog:wolf,detail:ogre,cottage,barrels
```

| Option | Effect |
|---|---|
| `-o, --out <DIR>` | Destination folder (required, created if missing) |
| `--src <DIR>` | `dnd-minis/src`; default `$STL_EXPORT_SRC`, else found by searching upward from the current directory and the binary |
| `--python <BIN>` | Interpreter; default `$STL_EXPORT_PYTHON`, else the tool's own environment if it exists, else `python3` (`python` on Windows) |
| `--setup-python` | Create or update the tool's own Python environment, then exit |
| `--quality draft\|print` | Default `print` |
| `--fdm` | FDM-safe variants (`*_fdm.stl`) |
| `--jobs <N>` | Parallel processes for `catalog.py` |
| `--only <LIST>` | Subset of `catalog,detail,village,maps`; without it, everything but the maps |
| `--paper archE\|roll42` | Map sheet; default `archE` |
| `--keys <LIST>` | Models to build, as `script:key`, or a bare key if only one script has it (`wolf` and `ogre` exist in both catalog and detail) |
| `--tag <FILTER>` | Select figures by ID tag; repeatable, all must match. `field=value` (list fields: contains it) or `field~text`; commas are alternatives. Adds to `--keys`, limited to `--only` |
| `--list` | Print every model: script, group, key, name, category, race, role (with `--tag`: matching figures only) |
| `--list-tags` | Print every figure with all its tags, tab-separated, with a header row |
| `--gui` | Open the window |
| `--previews` | Also render previews into `<DIR>/previews` |
| `--no-validate` | Skip `catalog.py` printability checks |
| `--clean` | Delete existing `*.stl` under `<DIR>` first |
| `--install-deps` | `pip install` the Python packages first |
| `--keep-work` | Keep the temporary work directory |
| `--dry-run` | Print the commands only |

Output layout: `<DIR>/<category>/<key>.stl` (catalog: heroes, villagers, monsters, ...),
`<DIR>/detail/`, `<DIR>/village/`, `<DIR>/maps/<key>.pdf` (`<key>_roll42.pdf` on the roll sheet);
draft catalog builds go to `<DIR>/draft/<category>/`. Each figure STL comes with its `<stem>.tags.json`
(ID tags and build settings), and `<DIR>/figures_index.json` and `<DIR>/figures_index.csv` list every tagged
STL in the folder (written by `src/figtags.py index`; `--clean` also deletes old sidecars).

## Maps
The maps are built by `dnd-maps/src/build_maps.py`, found next to `dnd-minis` in the repository. It
writes only the git-ignored `dnd-maps/pdf/`, so it runs in place (no work copy, no preview PNGs), and the
tool copies the PDFs it wrote to `<DIR>/maps/`. The map packages (`reportlab pikepdf pyyaml shapely`)
are installed into the tool's own environment with the others; if they cannot be installed, the
figures still export and only a selection with maps is refused.
Exit code 0 if all scripts succeeded, 1 if any script reported a failure (STLs that were written
are still copied), 2 on usage or setup errors.

## Measured run times (4-core cloud container, draft quality)
| Script | Time | STLs |
|---|---|---|
| `catalog.py --jobs 4 --no-validate` | 137 s | 58 (244.7 MB) |
| `build_village.py` | 14 s | 28 |

Print quality is substantially slower.

## Running it on a schedule (local machine)
Linux/macOS, daily at 14:30 US Eastern (`crontab -e`; `CRON_TZ` is supported by cronie/Vixie cron,
otherwise convert to the machine's local time):
```
CRON_TZ=America/New_York
30 14 * * * /path/to/mesh_viewer/dnd-minis/stl-export/target/release/stl-export --out /path/to/output --clean >> /path/to/output/stl-export.log 2>&1
```
Windows (Task Scheduler; the machine's clock is assumed to be on Eastern time):
```
schtasks /Create /SC DAILY /ST 14:30 /TN "dnd-minis stl-export" /TR "C:\path\to\stl-export.exe --out D:\Prints\minis --clean"
```
