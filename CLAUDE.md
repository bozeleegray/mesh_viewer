# mesh_viewer

Rust desktop viewer (`src/`), a catalog of D&D figures and buildings (`dnd-minis/`, `dnd-models/`), and battle maps
(`dnd-maps/`). `README.md` describes the program and the catalog.

## Models are written in Rust, not Python

- **New figure, building, prop or hero:** model it in `dnd-models/`. Do not add Python geometry.
- **Detail pass on a Python model:** port it to Rust first, then add the detail there, in the same pull request.
  Small fixes to a Python model may stay in Python.
- **Every port of a figure starts with the porting tool**, not with typing: `python3 dnd-models/port.py draft KEY` writes the
  Rust draft, `reduce KEY` shortens the Python file, `check KEY` runs both comparisons and the validation (not in the
  cloud, see below). Finish the draft by hand (its TODO comments, then the compiler's errors). Teach the tool what it
  lacks when several figures need it.
- **Shared parts** go in `dnd-models/src/kits/`. If a helper exists only in Python, port what you need of it. Do not
  create a second crate or call Python from Rust.
- Each model keeps a short Python file (description, `META`, `TAGS`, a `build()` that calls `rustmodel`). The roster,
  tags and battle maps are still in Python.
- **Engraving and validation exist twice:** in Python for `build_detail.py` and the other build programs, and in Rust
  (`dnd-models/src/label.rs`, `check.rs`, `finish.rs`) for the files Mesh Viewer creates. Change both. The HP table in
  `detailkit/engrave.py` serves both.
- Do not commit pictures of Rust models: Mesh Viewer draws them. Porting a model deletes its pictures in
  `dnd-minis/previews/`.

`dnd-models/README.md` has the steps, the Python-to-Rust table and the checks. The reference is the Jelly Bean Swarm:
`dnd-models/src/models/candy_jelly_bean_swarm.rs` and `dnd-minis/src/detailed/candy_jelly_bean_swarm.py`.

Existing Python models are ported in seven groups: `python3 dnd-models/port_status.py [GROUP]`.

## Working in parallel

Several sessions work here at once.

- Before starting, search open issues and pull requests for the model's key. Claim it in an issue (the model's own issue
  if it has one).
- Before pushing, merge the latest `origin/main`.
- File problems you find but do not fix as issues.

## No builds in the cloud

Claude cloud sessions (`CLAUDE_CODE_REMOTE=true`) do not build figures, heroes, buildings or props: no `build_detail.py`,
`build_village.py`, `build_heroes.py`, `catalog.py`, `port.py check`, `compare_port.py` or `dnd-models build`. These stop
with a message there. Do not work around it (unset the variable, call `build()` directly, build in a reduced copy of the
crate). Instead:

- `cargo check -p dnd-models` after changing a model. Not `--release`: that compiles every model with optimization.
- `cargo test -p dnd-models --lib` only after changing the kernel or a kit; it skips the tests that build every model.
  Without `--lib`, cargo compiles the crate twice at once, which needs more memory than a cloud session has.
- `tools/embed_tags.sh`, `port.py draft` and `port.py reduce` work as before. `draft` runs the Python original at draft
  quality to learn its types; that is the one exception.
- State in the pull request that the model was not built, and list the commands under "Checks" that are still to be run on
  the owner's computer. Never report a build, a validation or a look at the preview that did not happen.

## Checks

On a person's own computer; in the cloud, the section above applies.

    cargo test --release -p dnd-models           # when dnd-models/ changed
    cargo test --release                         # when src/ changed
    cd dnd-minis/src && python3 build_detail.py KEY     # validates a figure, writes its preview; look at the preview
                                                        # (previews/rust/KEY.jpg for a Rust model)
    cd dnd-minis/src && python3 build_village.py KEY    # the same for a building
    tools/embed_tags.sh                          # after adding a model or changing its tags; commit the result

GitHub runs `cargo check`, the viewer's tests, the tests of `dnd-models` that do not build every model, and
`tools/embed_tags.sh --check` on every pull request and on `main` (`.github/workflows/checks.yml`). It does not replace the commands above.

The owner does not make test prints and does not look at the pictures of models to verify them. Do not ask for either, list
one as an open check, or keep an issue open for one.

Python packages for the checks: `pip install manifold3d trimesh numpy scipy scikit-image pillow rtree`.
