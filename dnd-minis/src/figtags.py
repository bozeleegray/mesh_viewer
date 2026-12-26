"""List, filter and sort the D&D figures by their ID tags; tag and index folders of built STLs.

Standard library only (no 3D packages needed).

    python figtags.py list [filters] [--sort race,name] [--format table|csv|json|paths]
    python figtags.py scan DIR [filters] [--sort ...] [--format ...]   # sidecars of built/premade STLs
    python figtags.py stamp DIR [--force] [--no-header]                # tag STLs that have no sidecar
    python figtags.py index DIR                                        # DIR/figures_index.json and .csv
    python figtags.py environments                                     # rewrite ../ENVIRONMENTS.md
    python figtags.py check                                            # every figure fully tagged, no key listed twice

Filters (combined with AND; values separated by commas are OR; matching ignores case):
    --where race=elf,half-elf      field equals a value (list fields: contains the value)
    --where weapons~bow            field contains the substring (list fields: any element)
    --where script=detail          any record field: id script key name category race creature_type role
                                   size base_mm height_mm armor pose weapons gear features source
                                   (scan/index also: file quality fdm triangles)
    --where environment=forest,arctic    figures usable there ("any" figures always match)
    --search cloak                 substring anywhere in the record
`list --format paths` prints the Python source files of the matching figures (one per line, sorted,
no repeats), e.g. `python figtags.py list --where race=goblin --format paths | xargs grep -n CROWN`.

`stamp` matches each `<key>[_fdm][_draft].stl` to a figure: files under a `detail` folder belong to
build_detail.py, files under heroes/npcs/monsters to catalog.py, otherwise the key must belong to only
one script. It writes `<stem>.tags.json` and the ID into the binary STL header (80 bytes; geometry
untouched). Quality is `draft` when the name ends in `_draft` or a folder is called `draft`/`stl_draft`.
"""
import argparse
import csv
import io
import json
import os
import sys

import tagging

BUILD_FIELDS = ["file", "quality", "fdm", "triangles"]
TABLE_COLS = ["id", "name", "category", "race", "creature_type", "role", "size", "environments", "armor", "weapons", "gear"]


def flat(rec):
    """One-level dict: build fields lifted to the top, lists kept."""
    out = {k: v for k, v in rec.items() if k not in ("build", "schema")}
    b = rec.get("build") or {}
    for k in BUILD_FIELDS:
        if k in b:
            out[k] = b[k]
    if "path" in rec:
        out["path"] = rec["path"]
    return out


def _text(v):
    if isinstance(v, list):
        return "; ".join(v)
    if v is None:
        return ""
    if isinstance(v, bool):
        return "yes" if v else "no"
    return str(v)


def parse_where(exprs):
    conds = []
    for e in exprs or []:
        for op in ("~", "="):
            if op in e:
                f, vals = e.split(op, 1)
                conds.append((f.strip(), op, [x.strip().lower() for x in vals.split(",") if x.strip()]))
                break
        else:
            sys.exit(f"bad --where {e!r}: use field=value or field~text")
    return conds


def matches(rec, conds, search):
    for f, op, vals in conds:
        if f == "environment":
            f = "environments"
        if f not in rec:
            return False
        v = rec[f]
        items = [_text(x).lower() for x in v] if isinstance(v, list) else [_text(v).lower()]
        if f == "environments" and "any" in items:
            ok = True
        elif op == "=":
            ok = any(x in items for x in vals)
        else:
            ok = any(val in x for val in vals for x in items)
        if not ok:
            return False
    if search:
        blob = " ".join(_text(v).lower() for v in rec.values())
        if search.lower() not in blob:
            return False
    return True


def sort_key(fields):
    def k(rec):
        out = []
        for f in fields:
            v = rec.get(f)
            if isinstance(v, (int, float)) and not isinstance(v, bool):
                out.append((0, v, ""))
            else:
                out.append((1, 0, _text(v).lower()))
        return out
    return k


def emit(recs, fmt, cols):
    if fmt == "json":
        json.dump(recs, sys.stdout, indent=2)
        print()
    elif fmt == "paths":
        key = "path" if recs and "path" in recs[0] else "source"
        for p in sorted({r[key] for r in recs if r.get(key)}):
            print(p)
    elif fmt == "csv":
        w = csv.writer(sys.stdout)
        w.writerow(cols)
        for r in recs:
            w.writerow([_text(r.get(c)) for c in cols])
    else:
        rows = [[_text(r.get(c)) for c in cols] for r in recs]
        width = [min(max([len(c)] + [len(row[i]) for row in rows]), 40) for i, c in enumerate(cols)]
        print("  ".join(c.ljust(width[i]) for i, c in enumerate(cols)))
        for row in rows:
            print("  ".join(v[:40].ljust(width[i]) for i, v in enumerate(row)))
        print(f"{len(rows)} figure(s)")


def find_stls(root):
    for d, dirs, files in os.walk(root):
        dirs[:] = sorted(x for x in dirs if not x.startswith(".") and x != "previews")
        for f in sorted(files):
            if f.lower().endswith(".stl"):
                yield os.path.join(d, f)


def load_sidecars(root):
    """(records, stl paths without a sidecar)."""
    recs, untagged = [], []
    for p in find_stls(root):
        sc = tagging.sidecar_path(p)
        if not os.path.exists(sc):
            untagged.append(p)
            continue
        with open(sc, encoding="utf-8") as f:
            doc = json.load(f)
        doc["path"] = os.path.relpath(p, root).replace(os.sep, "/")
        recs.append(doc)
    return recs, untagged


def guess(path, by_script):
    """(script, key, quality, fdm) for an STL file name, or None."""
    stem = os.path.splitext(os.path.basename(path))[0]
    parts = [x.lower() for x in os.path.normpath(os.path.abspath(path)).split(os.sep)[:-1]]
    quality = "draft" if stem.endswith("_draft") or "draft" in parts or "stl_draft" in parts else "print"
    key = stem[:-6] if stem.endswith("_draft") else stem
    fdm = key.endswith("_fdm")
    key = key[:-4] if fdm else key
    if parts and parts[-1] == "detail":
        script = "detail"
    elif parts and parts[-1] in tagging.CATALOG_GROUP:
        script = "catalog"
    else:
        owners = [s for s, keys in by_script.items() if key in keys]
        if len(owners) != 1:
            return None
        script = owners[0]
    if key not in by_script.get(script, ()):
        return None
    return script, key, quality, fdm


def cmd_stamp(a):
    by_script = {}
    for r in tagging.figure_records():
        by_script.setdefault(r["script"], set()).add(r["key"])
    done = skipped = 0
    for p in find_stls(a.dir):
        if os.path.exists(tagging.sidecar_path(p)) and not a.force:
            continue
        g = guess(p, by_script)
        if g is None:
            print(f"skip (no unique figure for this name): {p}")
            skipped += 1
            continue
        script, key, quality, fdm = g
        tri = None
        if tagging.is_binary_stl(p):
            with open(p, "rb") as f:
                f.seek(80)
                tri = int.from_bytes(f.read(4), "little")
        tagging.write_tags(p, script, key, quality, fdm, triangles=tri, header=not a.no_header,
                           extra={"stamped_after_build": True})
        print(f"tagged {script}:{key} -> {tagging.sidecar_path(p)}")
        done += 1
    print(f"{done} tagged, {skipped} skipped")


def cmd_index(a):
    recs, untagged = load_sidecars(a.dir)
    rows = [flat(r) for r in recs]
    for r in rows:
        r["environments"] = tagging.environments(r.get("key"))
    rows.sort(key=sort_key(["category", "race", "name", "path"]))
    with open(os.path.join(a.dir, "figures_index.json"), "w", encoding="utf-8") as f:
        json.dump({"schema": tagging.SCHEMA, "figures": rows}, f, indent=2)
        f.write("\n")
    cols = ["path"] + [c for c in tagging.FIELDS] + BUILD_FIELDS[1:]
    buf = io.StringIO()
    w = csv.writer(buf)
    w.writerow(cols)
    for r in rows:
        w.writerow([_text(r.get(c)) for c in cols])
    with open(os.path.join(a.dir, "figures_index.csv"), "w", encoding="utf-8", newline="") as f:
        f.write(buf.getvalue())
    print(f"indexed {len(rows)} tagged STL(s) in {a.dir}; {len(untagged)} STL(s) without tags")


def environments_markdown():
    """ENVIRONMENTS.md: one table per environment, from environments.py."""
    names = {r["key"]: (r["name"], r["category"], r["size"]) for r in tagging.figure_records()}
    table = tagging.ENVIRONMENTS
    envs = sorted({e for _, es in table.values() for e in es} - {"any"})
    out = ["# Figures by campaign environment", "",
           "Generated by `python src/figtags.py environments` from `src/environments.py`; do not edit by hand.",
           "Sources are explained there. A key marked * has no figure on this branch yet (open pull request).",
           "Figures tagged `any` are listed once, at the end.", ""]
    for env in envs + ["any"]:
        rows = []
        for key, (src, es) in table.items():
            if env in es:
                name, cat, size = names.get(key, (key.replace("_", " ").title() + " *", "monster", ""))
                rows.append((cat, name, key, size, src))
        # no figure count in the heading: it would conflict whenever two figure branches merge (#1456)
        out += [f"## {env}", "", "| Figure | Key | Category | Size | Source |", "|---|---|---|---|---|"]
        out += [f"| {n} | `{k}` | {c} | {z} | {s} |" for c, n, k, z, s in sorted(rows)]
        out.append("")
    return "\n".join(out)


def cmd_environments(_a):
    path = os.path.join(os.path.dirname(tagging.HERE), "ENVIRONMENTS.md")
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(environments_markdown())
    print(f"wrote {path}")


def cmd_check(_a):
    bad = 0
    for r in tagging.figure_records():
        for p in tagging.problems(r):
            print(f"{r['id']}: {p}")
            bad += 1
    for d in tagging.duplicate_keys():
        print(f"duplicate key in {d}")
        bad += 1
    print("all figures tagged" if not bad else f"{bad} problem(s)")
    return 1 if bad else 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name in ("list", "scan"):
        p = sub.add_parser(name)
        if name == "scan":
            p.add_argument("dir")
        p.add_argument("--where", action="append", default=[])
        p.add_argument("--search")
        p.add_argument("--sort", default="")
        p.add_argument("--format", choices=("table", "csv", "json", "paths"), default="table")
        p.add_argument("--columns", help="comma-separated fields for table/csv")
    p = sub.add_parser("stamp")
    p.add_argument("dir")
    p.add_argument("--force", action="store_true", help="re-tag files that already have a sidecar")
    p.add_argument("--no-header", action="store_true", help="write sidecars only, leave STL bytes untouched")
    sub.add_parser("index").add_argument("dir")
    sub.add_parser("check")
    sub.add_parser("environments")
    a = ap.parse_args(argv)

    if a.cmd == "stamp":
        return cmd_stamp(a)
    if a.cmd == "index":
        return cmd_index(a)
    if a.cmd == "check":
        return cmd_check(a)
    if a.cmd == "environments":
        return cmd_environments(a)
    if a.cmd == "list":
        recs = tagging.figure_records()
        cols = TABLE_COLS
    else:
        recs, untagged = load_sidecars(a.dir)
        recs = [flat(r) for r in recs]
        for r in recs:  # by key, so STLs tagged before (or since a change of) environments.py are current
            r["environments"] = tagging.environments(r.get("key"))
        cols = ["path", "name", "category", "race", "role", "size", "environments", "quality", "fdm"]
        if untagged and a.format == "table":
            print(f"({len(untagged)} STL(s) without tags; run: python figtags.py stamp {a.dir})", file=sys.stderr)
    conds = parse_where(a.where)
    recs = [r for r in recs if matches(r, conds, a.search)]
    if a.sort:
        recs.sort(key=sort_key([s.strip() for s in a.sort.split(",") if s.strip()]))
    if a.columns:
        cols = [c.strip() for c in a.columns.split(",") if c.strip()]
    emit(recs, a.format, cols)
    return 0


if __name__ == "__main__":
    sys.exit(main())
