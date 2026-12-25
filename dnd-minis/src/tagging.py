"""Figure ID tags: one record per buildable figure, plus per-file sidecars and STL header stamps.

Standard library only, and the rosters and modules are read with `ast`, never imported, so this works
without the 3D packages (the stl-export tool and `figtags.py` rely on that).

Where the tags live
- `src/detailed/<module>.py`: `META` (name, base diameter, size class, height) and, directly after it,
  `TAGS` (category, race, creature_type, role, weapons, gear, armor, features, pose).
- `src/catalog.py`: baseline roster. A catalog key reuses the `TAGS` of the detailed module with the same
  key (`build_detail.MODELS`); keys without one are tagged in `CATALOG_TAGS`.

Record fields (`FIELDS`): id (`<script>:<key>`), script, key, name, category, race, creature_type, role,
size, base_mm, height_mm, armor, pose, weapons, gear, features, environments (from
`environments.py`, by key), source (Python file, relative to dnd-minis/). A built STL gets `<stem>.tags.json` beside it: the record plus a `build` block (file,
quality, fdm, triangles, generated_utc, git_commit), and the ID string in its 80-byte binary header.
"""
import ast
import datetime
import json
import os
import struct
import subprocess

import embedded
from environments import ENVIRONMENTS

HERE = os.path.dirname(os.path.abspath(__file__))
SCHEMA = "dnd-minis-figure-tags/1"
TAG_KEYS = ["category", "race", "creature_type", "role", "weapons", "gear", "armor", "features", "pose"]
LIST_FIELDS = ("weapons", "gear", "features", "environments")
FIELDS = ["id", "script", "key", "name", "category", "race", "creature_type", "role", "size", "base_mm",
          "height_mm", "armor", "pose", "weapons", "gear", "features", "environments", "source"]
CATEGORIES = {"hero", "npc", "monster"}
ARMOR = {"none", "padded", "leather", "hide", "mail", "scale", "plate", "mixed"}
CATALOG_GROUP = {"heroes": "hero", "npcs": "npc", "monsters": "monster"}
SIDECAR_SUFFIX = ".tags.json"


def _parse(path):
    with open(path, encoding="utf-8") as f:
        return ast.parse(f.read(), path)


def _assigned(tree, name):
    """Value node of the top-level `name = ...` assignment, or None."""
    for n in tree.body:
        if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == name for t in n.targets):
            return n.value
    return None


def _literal(tree, name):
    node = _assigned(tree, name)
    if node is None:
        return None
    try:
        return ast.literal_eval(node)
    except ValueError:
        return None


def _const(node):
    return node.value if isinstance(node, ast.Constant) else None


def _module_path(src, dotted):
    return os.path.join(src, *dotted.split(".")) + ".py"


def _rel(src, path):
    return os.path.relpath(path, os.path.dirname(src)).replace(os.sep, "/")


def _detail_models(src):
    """key -> dotted module name, from `build_detail.MODELS`."""
    node = _assigned(_parse(os.path.join(src, "build_detail.py")), "MODELS")
    return {_const(k): _const(v) for k, v in zip(node.keys, node.values)} if node is not None else {}


def duplicate_keys(src=HERE):
    """`<file> <dict>: <key>` for each key written more than once in a roster dict (Python keeps the last one)."""
    out = []
    for rel, var in (("build_detail.py", "MODELS"), ("catalog.py", "ROSTER"), ("environments.py", "ENVIRONMENTS")):
        node = _assigned(_parse(os.path.join(src, rel)), var)
        keys = [_const(k) for k in node.keys] if node is not None else []
        out += [f"{rel} {var}: {k}" for k in sorted({k for k in keys if k and keys.count(k) > 1})]
    return out


def _module_info(src, dotted):
    tree = _parse(_module_path(src, dotted))
    return (_literal(tree, "META") or {}), _literal(tree, "TAGS")


def _record(script, key, name, size, base_mm, height_mm, tags, source):
    rec = {"id": f"{script}:{key}", "script": script, "key": key, "name": name, "size": size,
           "base_mm": base_mm, "height_mm": height_mm, "source": source}
    tags = tags or {}
    for k in TAG_KEYS:
        rec[k] = list(tags.get(k, [])) if k in LIST_FIELDS else tags.get(k, "")
    rec["environments"] = environments(key)
    return {k: rec[k] for k in FIELDS}


def environments(key):
    """Campaign environments of a figure key (empty if untagged)."""
    return list(ENVIRONMENTS.get(key, ("", []))[1])


def figure_records(src=HERE):
    """Every figure of catalog.py and build_detail.py, in roster order. Listed modules that are not there are left out:
    a catalog that files were imported into one by one can hold a roster that is newer than the rest."""
    src = os.path.abspath(src)
    out = []
    models = {k: m for k, m in _detail_models(src).items() if os.path.isfile(_module_path(src, m))}
    bases = _literal(_parse(os.path.join(src, "minilib.py")), "BASES") or {}
    cat_tree = _parse(os.path.join(src, "catalog.py"))
    cat_tags = _literal(cat_tree, "CATALOG_TAGS") or {}
    roster = _assigned(cat_tree, "ROSTER")
    for k, v in zip(roster.keys, roster.values):
        key = _const(k)
        group, name, size = (_const(e) for e in v.elts[:3])
        if key in cat_tags:
            tags = cat_tags[key]
        elif key in models:
            tags = _module_info(src, models[key])[1]
        else:
            tags = None
        if tags is not None and not tags.get("category"):
            tags = dict(tags, category=CATALOG_GROUP.get(group, group))
        out.append(_record("catalog", key, name, size, bases.get(size), None, tags,
                           _rel(src, os.path.join(src, "catalog.py"))))
    for key, dotted in models.items():
        meta, tags = _module_info(src, dotted)
        out.append(_record("detail", key, meta.get("name", key), meta.get("size", ""), meta.get("diam"),
                           meta.get("height"), tags, _rel(src, _module_path(src, dotted))))
    return out


def record(script, key, src=HERE):
    for r in figure_records(src):
        if r["script"] == script and r["key"] == key:
            return r
    found = embedded.find(script, key, "detailed") if script == "detail" and src == HERE else None
    if found:  # in no roster: a file imported on its own
        meta, tags = _module_info(src, found[0])
        rec = _record(script, key, meta.get("name", key), meta.get("size", ""), meta.get("diam"), meta.get("height"), tags,
                      _rel(src, _module_path(src, found[0])))
        return dict(rec, environments=rec["environments"] or found[1]["tags"].get("environment", []))
    raise KeyError(f"{script}:{key}")


def problems(rec):
    """Missing or invalid tag fields of a record (empty list = complete)."""
    bad = []
    for k in ("category", "race", "creature_type", "role", "armor", "pose"):
        if not isinstance(rec.get(k), str) or not rec[k] or rec[k] != rec[k].lower():
            bad.append(f"{k} missing or not lowercase")
    for k in LIST_FIELDS:
        if not isinstance(rec.get(k), list) or any(not isinstance(x, str) or x != x.lower() for x in rec[k]):
            bad.append(f"{k} must be a list of lowercase strings")
    if not rec.get("environments"):
        bad.append("no entry in environments.py")
    if rec.get("category") and rec["category"] not in CATEGORIES:
        bad.append(f"category {rec['category']!r} not in {sorted(CATEGORIES)}")
    if rec.get("armor") and rec["armor"] not in ARMOR:
        bad.append(f"armor {rec['armor']!r} not in {sorted(ARMOR)}")
    return bad


def _git_commit():
    try:
        r = subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=HERE, capture_output=True, text=True,
                           timeout=5)
        return r.stdout.strip() or None if r.returncode == 0 else None
    except (OSError, subprocess.SubprocessError):
        return None


def header_text(rec, quality, fdm):
    """ASCII ID for the 80-byte STL header. Never starts with 'solid' (that marks ASCII STL)."""
    s = f"dnd-minis {rec['id']} q={quality}{' fdm' if fdm else ''} {rec['race']}/{rec['role']} {rec['size']}"
    return s.encode("ascii", "replace")[:80]


def is_binary_stl(path):
    size = os.path.getsize(path)
    if size < 84:
        return False
    with open(path, "rb") as f:
        f.seek(80)
        (n,) = struct.unpack("<I", f.read(4))
    return size == 84 + 50 * n


def read_header(path):
    with open(path, "rb") as f:
        return f.read(80).rstrip(b"\0 ").decode("ascii", "replace")


def stamp_header(path, text):
    """Write `text` into the 80-byte header of a binary STL. Returns False for ASCII STL (left as is)."""
    if not is_binary_stl(path):
        return False
    with open(path, "r+b") as f:
        f.write(text[:80].ljust(80, b"\0"))
    return True


def sidecar_path(stl_path):
    return os.path.splitext(stl_path)[0] + SIDECAR_SUFFIX


def write_tags(stl_path, script, key, quality, fdm, triangles=None, src=HERE, header=True, extra=None):
    """Write `<stem>.tags.json` beside the STL and stamp its header. Returns the sidecar dict."""
    rec = record(script, key, src)
    build = {"file": os.path.basename(stl_path), "quality": quality, "fdm": bool(fdm), "triangles": triangles,
             "generated_utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
             "git_commit": _git_commit()}
    if extra:
        build.update(extra)
    doc = {"schema": SCHEMA, **rec, "build": build}
    if header:
        build["header_stamped"] = stamp_header(stl_path, header_text(rec, quality, fdm))
    with open(sidecar_path(stl_path), "w", encoding="utf-8") as f:
        json.dump(doc, f, indent=2)
        f.write("\n")
    return doc
