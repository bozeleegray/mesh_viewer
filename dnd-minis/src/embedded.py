"""Catalog tags embedded in a source file: a comment block at its end, so that the file can be imported on its own
(File > Import D&D files in mesh_viewer). Standard library only.

    # /// mesh_viewer
    # {"path": "dnd-minis/src/detailed/wolf.py",
    #  "items": [
    #   {"id": "detail:wolf", "name": "Wolf", "kind": "monster", "size": "M", "hp": 11, ...,
    #    "tags": {
    #     "environment": ["forest", "hills"],
    #     "weapons": ["bite"]}}
    #  ]}
    # ///

The comment marks removed, it is JSON. Fields are the columns of `items` in dnd/schema.sql, plus `tags` (facet ->
values), `engraved` (second line under the base, as in detailkit/engrave.py), `function` (builder of a building)
and `uses` (what a map places on the table). `path` is where the file belongs in the source tree. A hero race or
class file has `"race": {"key": ..., "name": ...}` or `"class": ...` in place of `items`.

tools/embed_tags.sh writes the blocks of everything listed in the rosters, from the rosters and tag tables: edit
those, not the block. A file that no roster lists (one imported on its own) is built from its block alone.
"""
import importlib
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
START, END = "# /// mesh_viewer", "# ///"
BLOCK = re.compile(r"^# /// mesh_viewer\r?\n((?:#.*\n)*?)# ///[ \t]*\r?$", re.M)


def read(text):
    """The embedded data of a file's text, or None."""
    m = BLOCK.search(text)
    return json.loads("\n".join(line[1:] for line in m.group(1).splitlines())) if m else None


def _format(doc):
    j = lambda v: json.dumps(v, ensure_ascii=False)  # noqa: E731
    if "items" not in doc:
        return [j(doc)]
    out = [f'{{"path": {j(doc["path"])},', ' "items": [']
    for n, item in enumerate(doc["items"]):
        plain = ", ".join(f"{j(k)}: {j(v)}" for k, v in item.items() if k != "tags")
        tags = [f"    {j(k)}: {j(v)}" for k, v in item["tags"].items()]
        body = ["  {" + plain + ",", '   "tags": {'] + [t + "," for t in tags[:-1]] + tags[-1:]
        body[-1] += "}}" + ("," if n + 1 < len(doc["items"]) else "")
        out += body
    return out + [" ]}"]


def replace(text, doc):
    """The text with its block replaced by one for `doc`, or with one added at the end."""
    nl = "\r\n" if "\r\n" in text else "\n"
    block = nl.join([START] + ["# " + line for line in _format(doc)] + [END])
    if BLOCK.search(text):
        return BLOCK.sub(lambda _: block, text, count=1)
    return text.rstrip() + nl * 3 + block + nl


def find(script, key, folder):
    """(dotted module name, item) of the file in `folder` whose block has the item `<script>:<key>`, or None."""
    for f in sorted(os.listdir(os.path.join(HERE, folder))):
        if not f.endswith(".py"):
            continue
        with open(os.path.join(HERE, folder, f), encoding="utf-8") as fh:
            text = fh.read()
        if f'"{script}:{key}"' not in text:
            continue
        for item in (read(text) or {}).get("items", []):
            if item["id"] == f"{script}:{key}":
                return f"{folder.replace('/', '.')}.{f[:-3]}", item
    return None


def add_figure(key, models, hp):
    """Registers a detailed figure that is missing from the rosters: its module, and the text under its base."""
    if key in models and key in hp:
        return
    found = find("detail", key, "detailed")
    if found:
        models.setdefault(key, found[0])
        if "engraved" in found[1]:
            hp.setdefault(key, found[1]["engraved"])


def building(key):
    """(name, (w, h), builder, kind) of a building or prop that is missing from the rosters, or None."""
    found = find("village", key, "village")
    if not found or "function" not in found[1]:
        return None
    from village.ud_kit import filled
    from village.vkit_terrain import engraved
    module, item = found
    entry = {key: (item["name"], (item["grid_w"], item["grid_h"]), getattr(importlib.import_module(module), item["function"]))}
    if item["kind"] == "building":  # as village/buildings.py does
        entry = engraved(filled(entry))
    return (*entry[key], item["kind"])


def add_heroes(races, classes):
    """Adds the races and classes that have a file but are missing from heroes/roster.py."""
    for folder, what, roster in (("races", "race", races), ("classes", "class", classes)):
        listed = {mod for _, mod in roster.values()}
        for f in sorted(os.listdir(os.path.join(HERE, "heroes", folder))):
            if not f.endswith(".py") or f[:-3] in listed:
                continue
            with open(os.path.join(HERE, "heroes", folder, f), encoding="utf-8") as fh:
                entry = (read(fh.read()) or {}).get(what)
            if entry:
                roster.setdefault(entry["key"], (entry["name"], f[:-3]))
