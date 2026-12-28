#!/usr/bin/env python3
"""Port a figure of dnd-minis/src/detailed/ from Python to Rust: the mechanical parts of the work.

    python3 dnd-models/port.py draft KEY [helper=param:TYPE,...]   # writes src/models/KEY.rs, a draft to finish by hand
    python3 dnd-models/port.py reduce KEY                          # shortens the Python file to what stays in Python, deletes its pictures
    python3 dnd-models/port.py check KEY [KEY ...]                 # both comparisons with the original, and the validation

draft and reduce also take a building file of dnd-minis/src/village/ (KEY is its name without .py): all its buildings are drafted, or shortened, at once (`port_buildings.py`).
draft translates statement by statement (`py2rs_traced.py`, which runs the figure to learn its types; `py2rs_human.py` for posed people; `py2rs.py`). What it cannot translate stays in the draft as a comment that starts with TODO.
`py2rs.py` guesses the types of a helper's parameters; give them where the guess is wrong, e.g. `straw=f:Field,top:V,n:I,k:F:0.12`.
check works on a copy of the program, so the Rust files can be edited while it runs. It needs the packages named in CLAUDE.md."""
import argparse
import ast
import contextlib
import os
import re
import shutil
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

import port_buildings

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
SRC = os.path.join(ROOT, "dnd-minis", "src")
FORMAT = ["rustfmt", "--edition", "2024", "--config", "max_width=130,use_small_heuristics=Max"]


def figure(key):
    return os.path.join(SRC, "detailed", key + ".py")


def roster_key(key):
    """The figure's name in the roster, which some files do not share (rat.py is the giant_rat)."""
    found = re.search(r'"id": "detail:(\w+)"', read(figure(key)))
    return found[1] if found else key


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def traced(src, key):
    """Draft with the types noted while the figure runs in Python, which takes some seconds."""
    import py2rs_traced
    import tracetypes
    with open(os.devnull, "w") as null, contextlib.redirect_stdout(null):
        seen, values = tracetypes.trace(SRC, key)
    return py2rs_traced.translate(src, key, seen, values)


def draft(a):
    if port_buildings.is_building(a.key):
        return port_buildings.draft([a.key, *a.helper], FORMAT, a.force)
    import py2rs
    import py2rs_human
    src, out = read(figure(a.key)), os.path.join(HERE, "src", "models", roster_key(a.key) + ".rs")
    if "rustmodel." in src:
        sys.exit(f"{a.key} is ported already")
    if os.path.exists(out) and not a.force:
        sys.exit(f"{os.path.relpath(out)} exists; --force overwrites it")
    drafts = {}  # the one with the fewest gaps stays, the first of equals
    if not a.helper:
        for name in ("py2rs_traced", "py2rs_human"):
            try:
                drafts[name] = traced(src, a.key) if name == "py2rs_traced" else py2rs_human.translate(src, a.key)
            except Exception as e:  # each covers some styles only
                print(f"{name} cannot read this figure ({type(e).__name__}: {str(e)[:100]})")
    drafts["py2rs"] = py2rs.translate(src, dict(s.split("=", 1) for s in a.helper))
    name = min(drafts, key=lambda n: drafts[n].count("TODO"))
    code = drafts[name]
    print(f"draft by {name}; gaps: " + ", ".join(f"{n} {c.count('TODO')}" for n, c in drafts.items()))
    with open(out, "w", encoding="utf-8") as f:
        f.write(code)
    if subprocess.run(FORMAT + [out]).returncode:
        print("rustfmt cannot read the draft yet: see above")
    todo = [(n, line.strip()) for n, line in enumerate(read(out).splitlines(), 1) if "TODO" in line]
    print(f"{os.path.relpath(out)}: {len(todo)} TODO")
    for n, line in todo:
        print(f"{n:6} {line[:120]}")


def used_names(key):
    """Top-level names of the figure's file that other files import, or read from the module."""
    names = set()
    for folder, _, files in os.walk(SRC):
        for f in files:
            path = os.path.join(folder, f)
            if not f.endswith(".py") or path == figure(key) or key not in (text := read(path)):
                continue
            nodes = list(ast.walk(ast.parse(text)))
            names |= {q.name for n in nodes if isinstance(n, ast.ImportFrom) and n.module and n.module.split(".")[-1] == key for q in n.names}
            alias = {q.asname or q.name for n in nodes if isinstance(n, ast.ImportFrom) and n.module == "detailed" for q in n.names if q.name == key}
            names |= {n.attr for n in nodes if isinstance(n, ast.Attribute) and isinstance(n.value, ast.Name) and n.value.id in alias}
    return names - {"build", "measure_height"}


def helpers(tree, wanted):
    """The top-level statements that define the wanted names, with all they use themselves, and the imports for them."""
    defines = lambda n: ([n.name] if isinstance(n, (ast.FunctionDef, ast.ClassDef)) else
                         [q.id for t in n.targets for q in ast.walk(t) if isinstance(q, ast.Name)] if isinstance(n, ast.Assign) else [])
    stays, names = [], set(wanted)
    while more := [n for n in tree.body if n not in stays and names & set(defines(n))]:
        stays += more
        names |= {q.id for n in more for q in ast.walk(n) if isinstance(q, ast.Name)}
    imports = []
    for n in tree.body:
        if isinstance(n, (ast.Import, ast.ImportFrom)):
            q = [a for a in n.names if (a.asname or a.name).split(".")[0] in names]
            if q:
                imports.append(ast.unparse(ast.Import(q) if isinstance(n, ast.Import) else ast.ImportFrom(n.module, q, n.level)))
    return [n for n in tree.body if n in stays], imports


def users(key, kept):
    """Files that import something of the figure's file that would go."""
    for folder, _, files in os.walk(SRC):
        for f in sorted(files):
            path = os.path.join(folder, f)
            if not f.endswith(".py") or path == figure(key):
                continue
            text = read(path)
            if key not in text:
                continue
            for n in ast.walk(ast.parse(text)):
                if isinstance(n, ast.ImportFrom) and n.module and n.module.split(".")[-1] == key:
                    gone = [q.name for q in n.names if q.name not in kept]
                    if gone:
                        yield f"{os.path.relpath(path, ROOT)} imports {', '.join(gone)}"
                elif isinstance(n, ast.ImportFrom) and n.module == "detailed" and any(q.name == key for q in n.names):
                    yield f"{os.path.relpath(path, ROOT)} imports the module"


def reduce(a):
    if port_buildings.is_building(a.key):
        port_buildings.reduce(a.key)
        return print("now run tools/embed_tags.sh")
    path = figure(a.key)
    text = read(path)
    if "rustmodel." in text:
        sys.exit(f"{a.key} is reduced already")
    if not os.path.isfile(os.path.join(HERE, "src", "models", roster_key(a.key) + ".rs")):
        sys.exit(f"there is no src/models/{roster_key(a.key)}.rs yet")
    code, mark, block = text.partition("# /// mesh_viewer")
    tree, lines = ast.parse(code), code.splitlines()
    source = lambda n: "\n".join(lines[min([n.lineno, *(d.lineno for d in getattr(n, "decorator_list", []))]) - 1:n.end_lineno])
    measure = next((n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == "measure_height"), None)
    found = {n.id for n in ast.walk(measure) if isinstance(n, ast.Name)} if measure else set()
    # numbers that build() leaves in a global come from Rust: `figure(solid, &[("head_top", head_top)])`
    told = sorted(found & {q for n in ast.walk(tree) if isinstance(n, ast.Global) for q in n.names})
    keep = [n for n in tree.body if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and
            (n.targets[0].id in ("META", "TAGS") or n.targets[0].id in found and n.targets[0].id not in told)]
    stay, imports = helpers(tree, used_names(a.key) - {n.targets[0].id for n in keep}) if a.keep_used else ([], [])
    left = [] if a.keep_used else list(users(a.key, {n.targets[0].id for n in keep} | {"build", "measure_height"}))
    if left and not a.force:
        sys.exit("other files use what would go. Move them first, or keep them with --keep-used:\n" + "\n".join(left))
    given = bool(told) or "INFO" in {n.targets[0].id for n in keep}  # or in the dict INFO, under the names it has there
    lines_ = {"from detailkit import rustmodel", *imports}
    if "base_dims" in found and not any(i.startswith("from detailkit.bases") and "base_dims" in i for i in imports):
        lines_.add("from detailkit.bases import base_dims")
    if "np" in found:
        lines_.add("import numpy as np")
    blocks = [sorted(i for i in lines_ if test(i)) for test in (lambda i: i.startswith("import ") and "numpy" not in i, lambda i: "numpy" in i or
              i.startswith(("from scipy", "from manifold3d")), lambda i: i.startswith(("from detail", "from .")))]
    out = source(tree.body[0]) + "\n" + "\n\n".join("\n".join(b) for b in blocks if b) + "\n\n"
    out += "\n".join(map(source, [n for n in keep if n not in stay])) + "\nINFO = {}" * bool(told)
    out += f'\n\n\ndef build():\n    return rustmodel.build("{roster_key(a.key)}"{", INFO" * given})  # dnd-models/src/models/{roster_key(a.key)}.rs\n'
    before = None
    for n in stay:  # used by other files: assignments that stood together stay together
        out += ("\n" if isinstance(n, ast.Assign) and isinstance(before, ast.Assign) else "\n\n# used by other figures\n" if before is None else "\n\n") + source(n) + "\n"
        before = n
    if measure:
        m = source(measure)
        for q in told:
            m = re.sub(rf"\b{q}\b", f'INFO["{q.lower()}"]', m)
        out += f"\n\n{m}\n"
    with open(path, "w", encoding="utf-8") as f:
        f.write(out + "\n\n" + mark + block if mark else out)
    print(f"{os.path.relpath(path)}: {len(text.splitlines())} -> {len(read(path).splitlines())} lines" +
          "".join(f'; Rust must return "{q.lower()}"' for q in told))
    for name in (roster_key(a.key) + ".jpg", roster_key(a.key) + "_fdm.jpg"):  # Mesh Viewer draws a Rust model itself
        picture = os.path.join(ROOT, "dnd-minis", "previews", "detail", name)
        if os.path.exists(picture):
            os.remove(picture)
            print(f"{os.path.relpath(picture)}: deleted")
    print("now run tools/embed_tags.sh")
    if given and not told:
        print("Rust must return " + ", ".join(sorted(set(re.findall(r'INFO\["(\w+)"\]', source(measure))))))
    loose = found - {"np", "base_dims", "m", "float", "max", "min", "abs", "len"} - set(told) - {n.targets[0].id for n in keep}
    if loose:
        print("look at measure_height, it may still need: " + ", ".join(sorted(loose)))


def check(a):
    sys.path.insert(0, SRC)
    import cloud
    cloud.no_builds()
    for k in a.key:
        if "rustmodel." not in read(figure(k)):
            sys.exit(f"{k} is still built in Python, so it would be compared with itself: port.py reduce {k}")
    if not a.program and subprocess.run(["cargo", "build", "--release", "--quiet", "-p", "dnd-models"], cwd=ROOT).returncode:
        sys.exit(1)
    with tempfile.TemporaryDirectory() as tmp:
        program, call = os.path.join(tmp, "dnd-models"), os.path.join(tmp, "call")
        shutil.copy(a.program or os.path.join(os.environ.get("CARGO_TARGET_DIR") or os.path.join(ROOT, "target"), "release", "dnd-models"), program)
        with open(call, "w") as f:  # `rustmodel` puts --dnd-model first, for Mesh Viewer
            f.write(f'#!/bin/sh\nshift\nexec "{program}" "$@"\n')
        os.chmod(call, 0o755)
        env = {**os.environ, "DND_MODELS": call, "OPENBLAS_NUM_THREADS": "1", "OMP_NUM_THREADS": "1"}

        def job(k, what):
            compare = [sys.executable, os.path.join(HERE, "compare_port.py"), "detailed." + k, "--rev", a.rev]
            cmd = {"resin print": compare, "FDM draft": compare + ["--draft", "--fdm"], "validation": [sys.executable, "build_detail.py", roster_key(k)]}[what]
            r = subprocess.run(cmd, cwd=SRC, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="utf-8", errors="replace")
            lines = r.stdout.strip().splitlines()
            far = [x for x in lines if x.startswith("  far apart")]  # does not fail the check, but has to be looked at
            last = [x for x in lines if not x.startswith("FAILED") and x not in far][-1:] or ["no output"]
            print("\n".join([f"{'FAIL' if r.returncode else 'ok  '} {k}, {what}: {last[0][:700 if r.returncode else 260]}"] + far), flush=True)
            return r.returncode

        with ThreadPoolExecutor(a.jobs) as pool:
            jobs = [pool.submit(job, k, w) for k in a.key for w in ("FDM draft", "resin print", "validation")]
            bad = sum(bool(j.result()) for j in jobs)
    print(f"{len(jobs) - bad} of {len(jobs)} checks passed; now look at dnd-minis/previews/rust/KEY.jpg")
    sys.exit(bad > 0)


def part(a):
    import py2rs_village
    print(py2rs_village.part(a.module, a.function))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(required=True, metavar="draft | part | reduce | check")
    d = sub.add_parser("draft")
    d.add_argument("key")
    d.add_argument("helper", nargs="*", help="param:TYPE[:default],... with TYPE F (number), I (count), V (point), M (rotation), LV (points), N (noise), Field")
    d.add_argument("--force", action="store_true", help="overwrite an existing draft")
    d.set_defaults(run=draft)
    v = sub.add_parser("part")
    v.add_argument("module", help="village.MODULE")
    v.add_argument("function", nargs="+", help="functions to translate; main=1: the last one is the model's build(); pub=1: public "
                   "functions, for a kit; NAME=FILE::RUST_NAME: a helper that a kit has; FUNCTION.PARAM=TYPE: a type it guesses wrong")
    v.set_defaults(run=part)
    r = sub.add_parser("reduce")
    r.add_argument("key")
    r.add_argument("--force", action="store_true", help="drop helpers that other files import")
    r.add_argument("--keep-used", action="store_true", help="keep the helpers that other files import, with all they need")
    r.set_defaults(run=reduce)
    c = sub.add_parser("check")
    c.add_argument("key", nargs="+")
    c.add_argument("--rev", default="origin/main", help="revision that holds the Python original")
    c.add_argument("--program", help="use this dnd-models program instead of building it")
    c.add_argument("--jobs", type=int, default=min(4, os.cpu_count() or 1))
    c.set_defaults(run=check)
    a = p.parse_args()
    a.run(a)


if __name__ == "__main__":
    main()
