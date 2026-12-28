#!/usr/bin/env python3
"""Build dnd/catalog.sqlite: every D&D figure, hero, building, prop and map, cross-referenced by tags,
together with everything mesh_viewer needs to show and build them (the Python sources, map files, fonts and
preview pictures). The one file is all a copy of mesh_viewer needs.

    python3 dnd/build_index.py --src DIR [--commit SHA]   # DIR holds dnd-minis/ and dnd-maps/ (this repository)
    python3 dnd/build_index.py --src DIR --check          # exit 1 if an item has no environment or no picture
    python3 dnd/build_index.py --src . --embed            # write each file's tags into the file itself, no catalog.sqlite
    python3 dnd/build_index.py --src . --embed --check    # exit 1 if a file's embedded tags are missing or out of date

Exits with 1 and keeps the old file if a figure loses an origin or region tag it has in dnd/catalog.sqlite (a reworded
description, #1376): add it to origins.py, or pass --allow-lost-origins if the tag was wrong. Also writes nothing if a
building's key has a prefix that is not in BUILDING_SETS in extra_tags.py (#1501).

Models written in Rust get no preview: the viewer draws them (src/figures.rs).

Normally run by tools/import_dnd.sh. The Python sources are parsed, never imported. Needs Pillow (with WebP) to
shrink the previews; without it they are stored as they are, which makes the file several times larger.
The file is replaced on every run. Personal data (campaigns, your own tags) is kept elsewhere, in
~/.mesh_viewer_dnd.sqlite, so it survives.
"""
import argparse
import ast
import functools
import io
import importlib.util
import json
import os
import re
import sqlite3
import sys
import zlib
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
_args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
_args.add_argument("--src", required=True, help="folder holding dnd-minis/ and dnd-maps/")
_args.add_argument("--out", default=os.path.join(HERE, "catalog.sqlite"))
_args.add_argument("--commit", default="", help="commit the sources come from")
_args.add_argument("--check", action="store_true")
_args.add_argument("--embed", action="store_true",
                   help="write the catalog entry of every item into its source file, for the viewer's File > Import")
_args.add_argument("--no-files", action="store_true", help="index only, without sources and previews (quick test)")
_args.add_argument("--allow-lost-origins", action="store_true",
                   help="write the file even if figures lose origin or region tags they have in dnd/catalog.sqlite")
ARGS = _args.parse_args()
ROOT = os.path.abspath(ARGS.src)  # source tree; every path stored in the index is relative to it
SRC = os.path.join(ROOT, "dnd-minis", "src")
if not os.path.isdir(SRC):
    sys.exit(f"{SRC} not found: --src must name a folder holding dnd-minis/ and dnd-maps/")
sys.path[:0] = [HERE, SRC]

import embedded  # noqa: E402
import extra_tags as extra  # noqa: E402
import origins  # noqa: E402
import tagging  # noqa: E402

# One stat block per name and edition: the SRD first, then hand-entered numbers for creatures outside it.
SRD = []
for _name in ("srd_monsters.json", "other_stat_blocks.json"):
    with open(os.path.join(HERE, _name), encoding="utf-8") as _f:
        SRD += json.load(_f)["monsters"]
EDITIONS = list(dict.fromkeys(b["edition"] for b in SRD))  # 5.1, 5.2, Monster Manual 2014


def block_label(block):
    """'Wolf (SRD 5.1)', 'Yeti (Monster Manual 2014)'."""
    e = block["edition"]
    return f"{block['name']} ({'SRD ' + e if e[0].isdigit() else e})"


def srd_block(wanted, hp):
    """The stat block named `wanted` with `hp` hit points, SRD 5.1 tried first, then 5.2, then the others, or None.

    Shapechangers are listed once per form ("Werewolf, Human Form", "Werewolf, Wolf Form") and some names carry
    a gloss ("Deep Gnome (Svirfneblin)"): those count as the name, and the forms are merged."""
    w = wanted.lower()
    for edition in EDITIONS:
        forms = [b for b in SRD if b["edition"] == edition and
                 (b["name"].lower() == w or b["name"].lower().startswith((w + ", ", w + " (")))]
        if forms and all(b["hp"] == hp for b in forms):
            merged = dict(forms[0], name=wanted if len(forms) > 1 else forms[0]["name"])
            for field, _ in DAMAGE_FACETS:
                merged[field] = sorted({v for b in forms for v in b[field]})
            return merged
    return None
# Tag facets filled from the stat block: SRD list -> facet.
DAMAGE_FACETS = (("deals", "damage"), ("resistance", "resistance"), ("immunity", "immunity"),
                 ("vulnerability", "vulnerability"))

# Previews are shown at most 1100 px wide (src/previews.rs); 960 px WebP keeps the file well below GitHub's
# 100 MB limit for a single file.
PREVIEW_PX = 960
PREVIEW_QUALITY = 75
# What the programs read when they build (src/engine.rs unpacks these): folder or file, relative to ROOT.
BUILD_FILES = ["dnd-minis/src", "dnd-maps/src", "dnd-maps/maps", "dnd-maps/footprints.yaml",
               "dnd-minis/stl-export/fonts/DejaVuSans.ttf", "dnd-minis/stl-export/fonts/DejaVuSans-Bold.ttf",
               "dnd-minis/stl-export/fonts/LICENSE-DejaVu"]

with open(os.path.join(HERE, "schema.sql"), encoding="utf-8") as _f:  # shared with src/import.rs
    SCHEMA = _f.read()

# "<word> folklore / myth / legend" in the first sentences of a description -> origin tag
ORIGIN = re.compile(r"\b(Japanese|Okinawan|Chinese|Slavic|Greek|Norse|Germanic|Scottish|Irish|Alpine|Bavarian|Philippine|Egyptian|"
                    r"Mesopotamian|Amazonian|Australian|Aztec|South African|East Anglian|Orkney|Shetland|Latin American)\b")
FUNGUS = re.compile(r"fung|mushroom|toadstool", re.I)


@functools.lru_cache(maxsize=64)
def parse(path):
    with open(path, encoding="utf-8") as f:
        return ast.parse(f.read(), path)


def const(node):
    return node.value if isinstance(node, ast.Constant) else None


@functools.lru_cache(maxsize=None)
def docstring(rel):
    with open(os.path.join(ROOT, rel), encoding="utf-8") as f:
        text = f.read()
    # Parsing only the docstring: a whole figure module takes tens of milliseconds, and there are hundreds.
    m = re.match(r'(?:\s*#[^\n]*\n)*\s*[rR]?""".*?(?<!\\)"""', text, re.S)
    tree = ast.parse(m.group(0) if m else text)
    return re.sub(r"\s+", " ", ast.get_docstring(tree) or "").strip()


def first(*candidates):
    return next((c for c in candidates if os.path.isfile(os.path.join(ROOT, c))), None)


def in_rust(rel, key):
    """Whether the model is written in Rust (dnd-models/): the viewer draws its picture, so none is stored."""
    with open(os.path.join(ROOT, rel), encoding="utf-8") as f:
        return re.search(rf'rustmodel\.(build|pieces)\("{key}"', f.read()) is not None


@functools.lru_cache(maxsize=None)
def baseline_in_rust(rel, key):
    """The same for a baseline figure of catalog.py, as `figures::color` in src/ reads it."""
    with open(os.path.join(ROOT, rel), encoding="utf-8") as f:
        text = f.read()
    return f'C.figure("{key}")' in text or f"C.{key})" in text


@functools.lru_cache(maxsize=None)
def heroes_in_rust():
    """The race and class keys whose kit is written in Rust, as `figures::color` in src/ reads it."""
    tree = parse(os.path.join(SRC, "heroes", "roster.py"))
    found = []
    for folder, roster in (("races", "RACES"), ("classes", "CLASSES")):
        kits = {k: os.path.join(SRC, "heroes", folder, mod + ".py") for k, (_, mod) in tagging._literal(tree, roster).items()}
        found.append({k for k, path in kits.items() if os.path.isfile(path) and "\n    RUST = True" in open(path, encoding="utf-8").read()})
    return found


def hero_in_rust(key):
    """Whether both halves of `<race>_<class>` are written in Rust; both names can hold underscores."""
    races, classes = heroes_in_rust()
    return any(key == f"{r}_{c}" for r in races for c in classes)


def list_village():
    """(group, key, name, w, h, source, function or None) from the rosters, following `BUILDINGS.update(SET)` and `BUILDINGS.update(filled(SET))` imports."""
    spec = importlib.util.spec_from_file_location("lm", os.path.join(ROOT, "dnd-minis", "stl-export", "src", "list_models.py"))
    lm = importlib.util.module_from_spec(spec)
    argv, out = sys.argv, sys.stdout
    sys.argv, sys.stdout = ["list_models.py", SRC], open(os.devnull, "w")
    try:
        spec.loader.exec_module(lm)  # prints the whole list; only its find_dict() is needed here
    finally:
        sys.stdout.close()
        sys.argv, sys.stdout = argv, out
    funcs = {}  # function name -> file, to point at the module that draws the building
    roster_keys = {}  # file -> keys of its top-level dicts, to settle a function name defined in several files
    for f in sorted(os.listdir(os.path.join(SRC, "village"))):
        if f.endswith(".py"):
            for n in parse(os.path.join(SRC, "village", f)).body:
                if isinstance(n, ast.FunctionDef):
                    funcs.setdefault(n.name, []).append(f)
                elif isinstance(n, ast.Assign) and isinstance(n.value, ast.Dict):
                    roster_keys.setdefault(f, set()).update(const(k) for k in n.value.keys if k is not None)
    seen = set()
    for var, rel, group in (("BUILDINGS", "village/buildings.py", "building"), ("PROPS", "village/props.py", "prop")):
        for key, v in lm.find_dict(parse(os.path.join(SRC, rel)), var, rel):
            if key in seen:
                continue
            seen.add(key)
            w, h = (const(e) for e in v.elts[1].elts)
            func = getattr(v.elts[2], "id", None)
            files = funcs.get(func, [])
            if len(files) > 1:
                files = [f for f in files if key in roster_keys.get(f, ())] or files
            src = f"village/{files[0]}" if len(files) == 1 else rel
            yield group, key, const(v.elts[0]), w, h, f"dnd-minis/src/{src}", func if len(files) == 1 else None


def yaml_field(text, field):
    m = re.search(rf"^{field}: *(.+)$", text, re.M)
    return m.group(1).strip().strip("\"'") if m else ""


class Index:
    def __init__(self, db):
        self.db = db
        self.tag_ids = {}

    def item(self, **kw):
        cols = ", ".join(kw)
        self.db.execute(f"INSERT INTO items ({cols}) VALUES ({', '.join('?' * len(kw))})", list(kw.values()))

    def tag(self, item, facet, values, source):
        for v in [values] if isinstance(values, str) else values:
            v = v.strip().lower()
            if not v or (v == "none" and facet != "armor"):
                continue
            if (facet, v) not in self.tag_ids:
                self.tag_ids[facet, v] = self.db.execute("INSERT INTO tags (facet, value) VALUES (?, ?)", (facet, v)).lastrowid
            self.db.execute("INSERT OR IGNORE INTO item_tags VALUES (?, ?, ?)", (item, self.tag_ids[facet, v], source))


def engraved_hp():
    """key -> second line under the base: "HP 11", "HP 4 (Commoner)", "Folklore", "Player character",
    or None for a figure known to have no SRD stat block, which carries its name only."""
    tree = parse(os.path.join(SRC, "detailkit", "engrave.py"))
    for n in tree.body:
        if isinstance(n, ast.Assign) and any(getattr(t, "id", "") == "HP" for t in n.targets):
            return ast.literal_eval(n.value)
    print("warning: detailkit/engrave.py has no HP table", file=sys.stderr)
    return {}


HP_LINE = re.compile(r"HP (\d+)(?: \((.+)\))?$")


def stats(key, name, hp_table, warnings):
    """Columns hp, hp_note, armor_class, challenge, stat_block, and the stat block (or None) for its damage tags.

    The hit points are the engraved ones. The stat block is the one engrave.py names (the stand-in in
    parentheses, else the figure's name, else extra_tags.STAT_BLOCKS), in whichever SRD edition has those
    hit points; without one the figure keeps its hit points but gets no AC, CR or damage tags."""
    cols = dict(hp=None, hp_note=None, armor_class=None, challenge=None, stat_block=None)
    line = hp_table.get(key)
    m = HP_LINE.match(line or "")
    if not m:
        if line is None and key not in hp_table:
            print(f"warning: {key} is missing from the HP table of detailkit/engrave.py", file=sys.stderr)
        cols["hp_note"] = line or ("No SRD stat block" if key in hp_table else None)
        return cols, None
    cols["hp"] = int(m.group(1))
    wanted = extra.STAT_BLOCKS.get(key) or m.group(2) or name
    block = srd_block(wanted, cols["hp"])
    if block is None:
        warnings.append(key)
        return cols, None
    cols.update(armor_class=block["ac"], challenge=block["cr"], stat_block=block_label(block))
    return cols, block


def tag_stats(ix, item, block):
    if block:
        for field, facet in DAMAGE_FACETS:
            ix.tag(item, facet, block[field], f"stat block: {block_label(block)}")


def environments(key):
    """(source, [environments]) of a figure."""
    if key in tagging.ENVIRONMENTS:
        src, envs = tagging.ENVIRONMENTS[key]
        return f"environments.py: {src}", envs
    if key in extra.VARIANT:
        return f"extra_tags.py: variant of {extra.VARIANT[key]}", environments(extra.VARIANT[key])[1]
    for name in ("SRD", "REPO"):
        if key in getattr(extra, name):
            return f"extra_tags.py: {name.lower()}", getattr(extra, name)[key].split()
    return "", []


def add_origins(ix, item, key, intro):
    """Origins named in the figure's description, then those of origins.py. A local one (Orkney) becomes a region."""
    for place in (x.lower() for x in ORIGIN.findall(intro)):
        ix.tag(item, "origin", origins.MERGED.get(place, place), "description")
        if place in origins.MERGED:
            ix.tag(item, "region", place, "description")
    for article, (found, keys) in origins.ORIGINS.items():
        if key in keys.split():
            ix.tag(item, "origin", found.split(", "), f"origins.py: {article}")


def check_origins(db):
    """Figures per origin, each creature once: goblin_archer and goblin_boss are both a goblin."""
    known = {k for (k,) in db.execute("SELECT key FROM items")}
    for article, (_, keys) in origins.ORIGINS.items():
        for k in set(keys.split()) - known:
            print(f"warning: origins.py names {k} ({article}), which is not in the index", file=sys.stderr)
    creatures = {}
    for origin, key in db.execute("SELECT t.value, i.key FROM tagged t JOIN items i USING (id) WHERE t.facet = 'origin' "
                                  "AND i.kind = 'monster' AND i.superseded_by IS NULL"):
        same = next((keys.split()[0] for keys in origins.VARIANTS if key in keys.split()), key)
        creatures.setdefault(origin, set()).add(same)
    print("monsters per origin:", ", ".join(f"{o} {len(c)}/{origins.GOAL.get(o, origins.GOAL_OTHER)}"
                                            for o, c in sorted(creatures.items())))


def lost_origins(db, previous):
    """(item, facet, value) of the origin and region tags in the catalog `previous` that items of `db` no longer have.
    Items that are gone altogether do not count."""
    if not os.path.isfile(previous):
        return []
    query = "SELECT id, facet, value FROM tagged WHERE facet IN ('origin', 'region')"
    old = sqlite3.connect(previous)
    try:
        before = set(old.execute(query))
    finally:
        old.close()
    items = {i for (i,) in db.execute("SELECT id FROM items")}
    return sorted(t for t in before - set(db.execute(query)) if t[0] in items)


def add_figures(ix, warnings):
    records = tagging.figure_records(SRC)
    gone = set(tagging._detail_models(SRC)) - {r["key"] for r in records if r["script"] == "detail"}
    if gone:
        sys.exit(f"build_detail.py lists figures whose module is missing: {', '.join(sorted(gone))}")
    hp_table = engraved_hp()
    detailed = {r["key"] for r in records if r["script"] == "detail"}
    for r in records:
        key, item = r["key"], r["id"]
        source = "dnd-minis/" + r["source"]
        base = "dnd-minis/previews"
        if r["script"] == "detail":
            desc, preview = docstring(source), first(f"{base}/detail/{key}.jpg")
        else:
            desc, preview = "Baseline figure from catalog.py.", first(f"{base}/views/{key}.png")
        if (in_rust if r["script"] == "detail" else baseline_in_rust)(source, key):
            preview = None
        newer = f"detail:{key}" if r["script"] == "catalog" and key in detailed else None
        # A baseline figure with a detailed version warns through that version only.
        cols, block = stats(key, r["name"], hp_table, [] if newer else warnings)
        ix.item(id=item, script=r["script"], key=key, name=r["name"], kind=r["category"] or "monster", size=r["size"],
                base_mm=r["base_mm"], height_mm=r["height_mm"], source=source, preview=preview,
                description=desc, superseded_by=newer, **cols)
        tag_stats(ix, item, block)
        for facet in ("creature_type", "race", "role", "armor", "pose", "weapons", "gear", "features"):
            ix.tag(item, facet, r[facet], "TAGS")
        src, envs = environments(key)
        ix.tag(item, "environment", envs, src)
        intro = desc[:400]
        add_origins(ix, item, key, intro)
        if "yokai" in intro.lower():
            ix.tag(item, "origin", "japanese", "description")
        if key.startswith("candy_"):
            ix.tag(item, "theme", "candy", "key prefix")
        if FUNGUS.search(f"{r['name']} {r['race']}") or (r["creature_type"] == "plant" and FUNGUS.search(intro)):
            ix.tag(item, "theme", "mushroom", "name or description")


def add_heroes(ix):
    tree = parse(os.path.join(SRC, "heroes", "roster.py"))
    races, classes = tagging._literal(tree, "RACES"), tagging._literal(tree, "CLASSES")
    for r, (race, rmod) in races.items():
        rsrc = f"dnd-minis/src/heroes/races/{rmod}.py"
        for c, (cls, cmod) in classes.items():
            if not (first(rsrc) and first(f"dnd-minis/src/heroes/classes/{cmod}.py")):
                continue
            key = f"{r}_{c}"
            item = f"heroes:{key}"
            ix.item(id=item, script="heroes", key=key, name=f"{race} {cls}", kind="hero", source=rsrc,
                    preview=first(f"dnd-minis/previews/heroes/{r}/{key}.jpg"), description=docstring(rsrc),
                    hp_note="Player character")
            ix.tag(item, "race", race, "roster.py")
            ix.tag(item, "role", cls, "roster.py")
            ix.tag(item, "environment", "any", "heroes are usable everywhere (as in environments.py)")


def add_village(ix):
    """Returns the buildings whose set is not known: they get no set or environment."""
    unknown = []
    for kind, key, name, w, h, source, _ in list_village():
        item = f"village:{key}"
        ix.item(id=item, script="village", key=key, name=name, kind=kind, grid_w=w, grid_h=h, source=source,
                preview=None if in_rust(source, key) else first(f"dnd-minis/previews/village/{key}.jpg"),
                description=docstring(source))
        if kind == "prop":
            ix.tag(item, "environment", extra.PROPS.get(key, "any").split(), "extra_tags.py: PROPS")
            continue
        prefix = "rustic" if key in extra.FIRST_SET else key.split("_")[0]
        if prefix not in extra.BUILDING_SETS:
            unknown.append(key)
            continue
        set_name, envs = extra.BUILDING_SETS[prefix]
        ix.tag(item, "set", set_name, "key prefix")
        ix.tag(item, "environment", envs.split(), "extra_tags.py: BUILDING_SETS")
        for word, env in extra.BUILDING_WORDS.items():
            if re.search(rf"\b{word}", name, re.I):
                ix.tag(item, "environment", env, "name")
        if prefix == "jp":
            ix.tag(item, "origin", "japanese", "key prefix")
        if FUNGUS.search(name):
            ix.tag(item, "theme", "mushroom", "name or description")
    return unknown


def report_unknown_sets(keys):
    print(f"nothing written: no village set for {', '.join(keys)}. Add the key prefix to BUILDING_SETS in dnd/extra_tags.py",
          file=sys.stderr)
    return 1


def add_maps(ix):
    folder = os.path.join(ROOT, "dnd-maps", "maps")
    for f in sorted(os.listdir(folder)):
        if not f.endswith(".yaml"):
            continue
        key, item = f[:-5], f"maps:{f[:-5]}"
        with open(os.path.join(folder, f), encoding="utf-8") as fh:
            text = fh.read()
        ix.item(id=item, script="maps", key=key, name=yaml_field(text, "title") or key, kind="map",
                source=f"dnd-maps/maps/{f}", preview=first(f"dnd-maps/previews/{key}_player.png"),
                description=yaml_field(text, "subtitle"))
        ix.tag(item, "environment", extra.MAPS.get(key, "").split(), "extra_tags.py: MAPS")
        # Entries look like `{key: wolf, at: C4}` (encounters) or `{key: tavern, ...}` (buildings).
        for k in re.findall(r"(?:^|[{,\s])key: *([a-z0-9_]+)", re.sub(r"^key:.*$", "", text, flags=re.M)):
            row = ix.db.execute("SELECT id FROM items WHERE key = ? AND script IN ('detail', 'village', 'catalog') "
                                "ORDER BY superseded_by IS NOT NULL LIMIT 1", (k,)).fetchone()
            if row is None:
                print(f"warning: {f} uses {k}, which is not in the index", file=sys.stderr)
                continue
            ix.db.execute("INSERT INTO map_items VALUES (?, ?, 1) ON CONFLICT DO UPDATE SET quantity = quantity + 1",
                          (item, row[0]))


def pack_sources(db):
    paths = []
    for rel in BUILD_FILES:
        full = os.path.join(ROOT, rel)
        if os.path.isfile(full):
            paths.append(rel)
            continue
        for d, dirs, files in os.walk(full):
            dirs[:] = sorted(x for x in dirs if x != "__pycache__" and not x.startswith("."))
            paths += [os.path.relpath(os.path.join(d, f), ROOT).replace(os.sep, "/")
                      for f in sorted(files) if not f.startswith(".") and not f.endswith(".pyc")]
    total = 0
    for rel in paths:
        with open(os.path.join(ROOT, rel), "rb") as f:
            data = f.read()
        packed = zlib.compress(data, 9)
        total += len(packed)
        db.execute("INSERT INTO files VALUES (?, 'source', 1, ?, ?)", (rel, len(data), packed))
    print(f"{len(paths):5d} source files, {total / 1e6:.1f} MB packed")


def pack_previews(db):
    try:
        from PIL import Image, features
        shrink = features.check("webp")
    except ImportError:
        shrink = False
    if not shrink:
        print("warning: Pillow with WebP not found; previews are stored at full size", file=sys.stderr)
    def load(rel):
        with open(os.path.join(ROOT, rel), "rb") as f:
            data = f.read()
        if shrink:
            im = Image.open(io.BytesIO(data)).convert("RGB")
            im.thumbnail((PREVIEW_PX, PREVIEW_PX), Image.LANCZOS)
            buf = io.BytesIO()
            im.save(buf, "WEBP", quality=PREVIEW_QUALITY, method=6)
            data = buf.getvalue()
        return data

    total = 0
    rows = db.execute("SELECT DISTINCT preview FROM items WHERE preview IS NOT NULL ORDER BY 1").fetchall()
    # Pillow releases the GIL while it encodes, so threads are enough; map() keeps the order.
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        for (rel,), data in zip(rows, pool.map(load, [r for (r,) in rows])):
            total += len(data)
            db.execute("INSERT INTO files VALUES (?, 'preview', 0, ?, ?)", (rel, len(data), data))
    print(f"{len(rows):5d} previews, {total / 1e6:.1f} MB")


def item_docs(db):
    """source file -> what its embedded block says (format: dnd-minis/src/embedded.py)."""
    docs = {}
    tree = parse(os.path.join(SRC, "heroes", "roster.py"))
    for what, folder, roster in (("race", "races", "RACES"), ("class", "classes", "CLASSES")):
        for key, (name, mod) in tagging._literal(tree, roster).items():
            path = f"dnd-minis/src/heroes/{folder}/{mod}.py"
            if first(path):
                docs[path] = {"path": path, what: {"key": key, "name": name}}
    hp_table = engraved_hp()
    functions = {key: func for _, key, *_, func in list_village()}
    tags, uses = {}, {}
    for item, facet, value in db.execute("SELECT id, facet, value FROM tagged ORDER BY id, facet, value"):
        tags.setdefault(item, {}).setdefault(facet, []).append(value)
    for item, other, n in db.execute("SELECT map_id, item_id, quantity FROM map_items ORDER BY 1, 2"):
        uses.setdefault(item, {})[other] = n
    db.row_factory = sqlite3.Row
    # superseded_by is worked out by the reader, and a module's docstring is its items' description.
    for row in db.execute("SELECT * FROM items WHERE script != 'heroes' ORDER BY source, id"):
        entry = {k: row[k] for k in row.keys() if row[k] not in (None, "") and k not in ("script", "key", "source", "superseded_by")}
        if row["script"] in ("detail", "village"):
            entry.pop("description", None)
        if row["script"] == "detail" and row["key"] in hp_table:
            entry["engraved"] = hp_table[row["key"]]
        if functions.get(row["key"]) and row["script"] == "village":
            entry["function"] = functions[row["key"]]
        if row["id"] in uses:
            entry["uses"] = uses[row["id"]]
        entry["tags"] = tags.get(row["id"], {})
        docs.setdefault(row["source"], {"path": row["source"], "items": []})["items"].append(entry)
    db.row_factory = None
    return docs


def embed(db):
    """Writes the blocks. Returns 1 if --check found one that is missing or old."""
    stale = []
    for path, doc in item_docs(db).items():
        full = os.path.join(ROOT, path)
        with open(full, encoding="utf-8", newline="") as f:
            old = f.read()
        new = embedded.replace(old, doc)
        if new != old:
            stale.append(path)
            if not ARGS.check:
                with open(full, "w", encoding="utf-8", newline="") as f:
                    f.write(new)
    if ARGS.check:
        for path in stale:
            print(f"{path}: embedded tags missing or out of date (run tools/embed_tags.sh)")
        return 1 if stale else 0
    print(f"embedded tags written to {len(stale)} files")
    return 0


def main():
    if ARGS.embed:
        db = sqlite3.connect(":memory:")
        db.executescript(SCHEMA)
        ix = Index(db)
        add_figures(ix, [])
        add_heroes(ix)
        unknown = add_village(ix)
        if unknown:
            return report_unknown_sets(unknown)
        add_maps(ix)
        return embed(db)
    path = os.path.abspath(ARGS.out)
    tmp = path + ".new"
    if os.path.exists(tmp):
        os.remove(tmp)
    db = sqlite3.connect(tmp)
    db.executescript(SCHEMA)
    ix = Index(db)
    warnings = []
    add_figures(ix, warnings)
    add_heroes(ix)
    unknown = add_village(ix)
    if unknown:
        db.close()
        os.remove(tmp)
        return report_unknown_sets(unknown)
    add_maps(ix)
    lost = lost_origins(db, os.path.join(HERE, "catalog.sqlite"))
    for item, facet, value in lost:
        print(f"{item}: lost {facet} '{value}'", file=sys.stderr)
    if lost and not ARGS.allow_lost_origins:
        db.close()
        os.remove(tmp)
        print(f"{len(lost)} origin or region tags of dnd/catalog.sqlite are lost, nothing written: add them to "
              "dnd/origins.py (its article, or the description they were read from), or pass --allow-lost-origins",
              file=sys.stderr)
        return 1
    if not ARGS.no_files:
        pack_sources(db)
        pack_previews(db)
    db.executemany("INSERT INTO meta VALUES (?, ?)", [("schema", "3"), ("source_commit", ARGS.commit)])
    db.commit()
    db.execute("VACUUM")
    for kind, n in db.execute("SELECT kind, count(*) FROM items GROUP BY kind ORDER BY kind"):
        print(f"{n:5d} {kind}")
    n_hp, n_block = db.execute("SELECT count(hp), count(stat_block) FROM items WHERE superseded_by IS NULL").fetchone()
    print(f"{n_hp:5d} with hit points, {n_block} of them with a stat block (AC, CR, damage types)")
    check_origins(db)
    if warnings:
        print(f"{len(warnings):5d} with hit points but no stat block of that name and those hit points, so no AC, CR "
              f"or damage tags (name one in extra_tags.STAT_BLOCKS, or add its numbers to other_stat_blocks.json): "
              f"{', '.join(sorted(warnings))}")
    print(f"{db.execute('SELECT count(*) FROM tags').fetchone()[0]:5d} tags, "
          f"{db.execute('SELECT count(*) FROM item_tags').fetchone()[0]} links")
    bad = db.execute("SELECT id, 'no environment' FROM items WHERE id NOT IN (SELECT id FROM tagged WHERE facet = 'environment') "
                     "UNION ALL SELECT id, 'no preview' FROM items WHERE preview IS NULL").fetchall()
    drawn = {i for i, source, key in db.execute("SELECT id, source, key FROM items WHERE script IN ('detail', 'village')")
             if in_rust(source, key)}
    drawn |= {i for i, source, key in db.execute("SELECT id, source, key FROM items WHERE script = 'catalog'")
              if baseline_in_rust(source, key)}
    drawn |= {i for (i,) in db.execute("SELECT id FROM items WHERE script = 'heroes'") if hero_in_rust(i.split(":")[1])}
    bad = [(i, what) for i, what in bad if what != "no preview" or i not in drawn]
    for item, what in bad:
        print(f"{item}: {what}")
    db.close()
    os.replace(tmp, path)
    print(f"wrote {path} ({os.path.getsize(path) / 1e6:.1f} MB)")
    return 1 if bad and ARGS.check else 0


if __name__ == "__main__":
    sys.exit(main())
