#!/usr/bin/env python3
"""Build dnd/catalog.sqlite: every D&D figure, hero, building, prop and map, cross-referenced by tags.

    python3 dnd/build_index.py            # rebuild the index
    python3 dnd/build_index.py --check    # exit 1 if an item has no environment or no preview

Standard library only; the Python sources are parsed, never imported. The file is replaced on every run.
Personal data (campaigns, your own tags) is kept elsewhere, in ~/.mesh_viewer_dnd.sqlite, so it survives.
"""
import ast
import functools
import importlib.util
import os
import re
import sqlite3
import sys

sys.dont_write_bytecode = True
ROOT = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(ROOT, "dnd-minis", "src")
sys.path[:0] = [ROOT, SRC]

import extra_tags as extra  # noqa: E402
import tagging  # noqa: E402

SCHEMA = """
CREATE TABLE items (
    id            TEXT PRIMARY KEY,   -- <script>:<key>
    script        TEXT NOT NULL,      -- catalog | detail | heroes | village | maps: what builds it
    key           TEXT NOT NULL,
    name          TEXT NOT NULL,
    kind          TEXT NOT NULL,      -- monster | npc | hero | building | prop | map
    size          TEXT,               -- S | M | L
    base_mm       REAL,
    height_mm     REAL,
    grid_w        INTEGER,            -- footprint in 1 in squares (buildings, props)
    grid_h        INTEGER,
    source        TEXT NOT NULL,      -- Python or YAML file, relative to dnd/
    preview       TEXT,               -- image, relative to dnd/
    description   TEXT,
    superseded_by TEXT REFERENCES items(id)   -- baseline figure that has a detailed version
);
CREATE TABLE tags (id INTEGER PRIMARY KEY, facet TEXT NOT NULL, value TEXT NOT NULL, UNIQUE (facet, value));
CREATE TABLE item_tags (
    item_id TEXT NOT NULL REFERENCES items(id),
    tag_id  INTEGER NOT NULL REFERENCES tags(id),
    source  TEXT NOT NULL,            -- where the tag comes from
    PRIMARY KEY (item_id, tag_id)
) WITHOUT ROWID;
CREATE INDEX item_tags_by_tag ON item_tags (tag_id, item_id);
CREATE TABLE map_items (              -- what each battle map places on the table
    map_id   TEXT NOT NULL REFERENCES items(id),
    item_id  TEXT NOT NULL REFERENCES items(id),
    quantity INTEGER NOT NULL,
    PRIMARY KEY (map_id, item_id)
) WITHOUT ROWID;
CREATE VIEW tagged AS
    SELECT i.id, i.name, i.kind, t.facet, t.value, it.source
    FROM items i JOIN item_tags it ON it.item_id = i.id JOIN tags t ON t.id = it.tag_id;
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT);
"""

# "<word> folklore / myth / legend" in the first sentences of a description -> origin tag
ORIGIN = re.compile(r"\b(Japanese|Okinawan|Chinese|Slavic|Greek|Norse|Scottish|Irish|Alpine|Bavarian|Philippine|Egyptian|"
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


def list_village():
    """(group, key, name, w, h, source) from the rosters, following `BUILDINGS.update(SET)` imports."""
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
    for f in sorted(os.listdir(os.path.join(SRC, "village"))):
        if f.endswith(".py"):
            for n in parse(os.path.join(SRC, "village", f)).body:
                if isinstance(n, ast.FunctionDef):
                    funcs.setdefault(n.name, []).append(f)
    seen = set()
    for var, rel, group in (("BUILDINGS", "village/buildings.py", "building"), ("PROPS", "village/props.py", "prop")):
        for key, v in lm.find_dict(parse(os.path.join(SRC, rel)), var, rel):
            if key in seen:
                continue
            seen.add(key)
            w, h = (const(e) for e in v.elts[1].elts)
            files = funcs.get(getattr(v.elts[2], "id", ""), [])
            src = f"village/{files[0]}" if len(files) == 1 else rel
            yield group, key, const(v.elts[0]), w, h, f"dnd-minis/src/{src}"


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


def add_figures(ix):
    records = tagging.figure_records(SRC)
    detailed = {r["key"] for r in records if r["script"] == "detail"}
    for r in records:
        key, item = r["key"], r["id"]
        source = "dnd-minis/" + r["source"]
        base = "dnd-minis/previews"
        if r["script"] == "detail":
            desc, preview = docstring(source), first(f"{base}/detail/{key}.jpg")
        else:
            desc, preview = "Baseline figure from catalog.py.", first(f"{base}/views/{key}.png")
        newer = f"detail:{key}" if r["script"] == "catalog" and key in detailed else None
        ix.item(id=item, script=r["script"], key=key, name=r["name"], kind=r["category"] or "monster", size=r["size"],
                base_mm=r["base_mm"], height_mm=r["height_mm"], source=source, preview=preview,
                description=desc, superseded_by=newer)
        for facet in ("creature_type", "race", "role", "armor", "pose", "weapons", "gear", "features"):
            ix.tag(item, facet, r[facet], "TAGS")
        src, envs = environments(key)
        ix.tag(item, "environment", envs, src)
        intro = desc[:400]
        ix.tag(item, "origin", ORIGIN.findall(intro), "description")
        if "yokai" in intro.lower():
            ix.tag(item, "origin", "japanese", "description")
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
                    preview=first(f"dnd-minis/previews/heroes/{r}/{key}.jpg"), description=docstring(rsrc))
            ix.tag(item, "race", race, "roster.py")
            ix.tag(item, "role", cls, "roster.py")
            ix.tag(item, "environment", "any", "heroes are usable everywhere (as in environments.py)")


def add_village(ix):
    for kind, key, name, w, h, source in list_village():
        item = f"village:{key}"
        ix.item(id=item, script="village", key=key, name=name, kind=kind, grid_w=w, grid_h=h, source=source,
                preview=first(f"dnd-minis/previews/village/{key}.jpg"), description=docstring(source))
        if kind == "prop":
            ix.tag(item, "environment", extra.PROPS.get(key, "any").split(), "extra_tags.py: PROPS")
            continue
        prefix = key.split("_")[0]
        set_name, envs = extra.BUILDING_SETS.get(prefix, extra.BUILDING_SETS[""])
        ix.tag(item, "set", set_name, "key prefix")
        ix.tag(item, "environment", envs.split(), "extra_tags.py: BUILDING_SETS")
        for word, env in extra.BUILDING_WORDS.items():
            if re.search(rf"\b{word}", name, re.I):
                ix.tag(item, "environment", env, "name")
        if prefix == "jp":
            ix.tag(item, "origin", "japanese", "key prefix")
        if FUNGUS.search(name):
            ix.tag(item, "theme", "mushroom", "name or description")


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


def main():
    path = os.path.join(ROOT, "catalog.sqlite")
    tmp = path + ".new"
    if os.path.exists(tmp):
        os.remove(tmp)
    db = sqlite3.connect(tmp)
    db.executescript(SCHEMA)
    ix = Index(db)
    add_figures(ix)
    add_heroes(ix)
    add_village(ix)
    add_maps(ix)
    commit = ""
    if first("SOURCE_COMMIT"):
        with open(os.path.join(ROOT, "SOURCE_COMMIT")) as f:
            commit = f.read().strip()
    db.executemany("INSERT INTO meta VALUES (?, ?)", [("schema", "1"), ("personal_commit", commit)])
    db.commit()
    db.execute("VACUUM")
    for kind, n in db.execute("SELECT kind, count(*) FROM items GROUP BY kind ORDER BY kind"):
        print(f"{n:5d} {kind}")
    print(f"{db.execute('SELECT count(*) FROM tags').fetchone()[0]:5d} tags, "
          f"{db.execute('SELECT count(*) FROM item_tags').fetchone()[0]} links")
    bad = db.execute("SELECT id, 'no environment' FROM items WHERE id NOT IN (SELECT id FROM tagged WHERE facet = 'environment') "
                     "UNION ALL SELECT id, 'no preview' FROM items WHERE preview IS NULL").fetchall()
    for item, what in bad:
        print(f"{item}: {what}")
    db.close()
    os.replace(tmp, path)
    print(f"wrote {os.path.relpath(path)}")
    return 1 if bad and "--check" in sys.argv else 0


if __name__ == "__main__":
    sys.exit(main())
