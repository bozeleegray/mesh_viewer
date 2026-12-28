#!/usr/bin/env python3
"""Port a figure of dnd-minis/src/detailed/ from Python to Rust: the mechanical parts of the work.

    python3 dnd-models/port.py draft KEY [helper=param:TYPE,...]   # writes src/models/KEY.rs, a draft to finish by hand
    python3 dnd-models/port.py reduce KEY                          # shortens the Python file to what stays in Python, deletes its pictures
    python3 dnd-models/port.py check KEY [KEY ...]                 # both comparisons with the original, and the validation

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

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
SRC = os.path.join(ROOT, "dnd-minis", "src")
FORMAT = ["rustfmt", "--edition", "2024", "--config", "max_width=130,use_small_heuristics=Max"]


def figure(key):
    return os.path.join(SRC, "detailed", key + ".py")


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
    import py2rs
    import py2rs_human
    src, out = read(figure(a.key)), os.path.join(HERE, "src", "models", a.key + ".rs")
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


def needed(tree, names):
    """The statements of a file that define the given names, with everything these use, in the order of the file."""
    if "the module" in names:
        sys.exit("a file imports the whole module: move what it uses first")
    out, todo = [], set(names)
    binds = lambda n: ({n.name} if isinstance(n, (ast.FunctionDef, ast.ClassDef)) else
                       {(q.asname or q.name).split(".")[0] for q in n.names} if isinstance(n, (ast.Import, ast.ImportFrom)) else
                       {q.id for q in ast.walk(n) if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Store)} if isinstance(n, (ast.Assign, ast.AnnAssign)) else set())
    while True:
        more = [n for n in tree.body if n not in out and binds(n) & todo]
        if not more:
            return sorted(out, key=lambda n: n.lineno)
        out += more
        todo |= {q.id for n in more for q in ast.walk(n) if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Load)}


def reduce(a):
    path = figure(a.key)
    text = read(path)
    if "rustmodel." in text:
        sys.exit(f"{a.key} is reduced already")
    if not os.path.isfile(os.path.join(HERE, "src", "models", a.key + ".rs")):
        sys.exit(f"there is no src/models/{a.key}.rs yet")
    code, mark, block = text.partition("# /// mesh_viewer")
    tree, lines = ast.parse(code), code.splitlines()
    source = lambda n: "\n".join(lines[n.lineno - 1:n.end_lineno])
    measure = next((n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == "measure_height"), None)
    found = {n.id for n in ast.walk(measure) if isinstance(n, ast.Name)} if measure else set()
    # numbers that build() leaves in a global come from Rust: `figure(solid, &[("head_top", head_top)])`
    told = sorted(found & {q for n in ast.walk(tree) if isinstance(n, ast.Global) for q in n.names})
    keep = [n for n in tree.body if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and
            (n.targets[0].id in ("META", "TAGS") or n.targets[0].id in found and n.targets[0].id not in told)]
    left = list(users(a.key, {n.targets[0].id for n in keep} | {"build", "measure_height"}))
    if left and not a.force and not a.keep_helpers:
        sys.exit("other files use what would go. Keep them with --keep-helpers, or move them first:\n" + "\n".join(left))
    helpers = needed(tree, {q for x in left if " imports " in x for q in x.split(" imports ")[1].split(", ")}) if a.keep_helpers else []
    helpers = [n for n in helpers if n not in keep]
    given = bool(told) or "INFO" in {n.targets[0].id for n in keep}  # or in the dict INFO, under the names it has there
    out = source(tree.body[0]) + "\n" + "import numpy as np\n\n" * ("np" in found) + "from detailkit import rustmodel\n"
    out += "from detailkit.bases import base_dims\n" * ("base_dims" in found) + "\n"
    imports = [n for n in helpers if isinstance(n, (ast.Import, ast.ImportFrom))]
    if helpers:  # only the names that the helpers use
        used = {q.id for n in helpers for q in ast.walk(n) if isinstance(q, ast.Name)} | found
        for n in imports:
            n.names = [q for q in n.names if (q.asname or q.name).split(".")[0] in used]
        lib = [ast.unparse(n) for n in imports if isinstance(n, ast.Import) and "numpy" not in ast.unparse(n)]
        own = [ast.unparse(n) for n in imports if isinstance(n, ast.ImportFrom) and not ("detailkit.bases" in ast.unparse(n) and "base_dims" in found)]
        out = source(tree.body[0]) + "\n" + "".join(x + "\n" for x in lib) + "import numpy as np\n" * ("np" in used) + "\nfrom detailkit import rustmodel\n"
        out += "from detailkit.bases import base_dims\n" * ("base_dims" in found) + "\n".join(own) + "\n\n"
    out += "\n".join(map(source, keep)) + "\nINFO = {}" * bool(told)
    kept = "".join(("\n\n\n" if isinstance(n, (ast.FunctionDef, ast.ClassDef)) else "\n") + source(n) for n in helpers if n not in imports)
    out += kept and "\n\n# used by other figures" + kept
    out += f'\n\n\ndef build():\n    return rustmodel.build("{a.key}"{", INFO" * given})  # dnd-models/src/models/{a.key}.rs\n'
    if measure:
        m = source(measure)
        for q in told:
            m = re.sub(rf"\b{q}\b", f'INFO["{q.lower()}"]', m)
        out += f"\n\n{m}\n"
    with open(path, "w", encoding="utf-8") as f:
        f.write(out + "\n\n" + mark + block if mark else out)
    print(f"{os.path.relpath(path)}: {len(text.splitlines())} -> {len(read(path).splitlines())} lines" +
          "".join(f'; Rust must return "{q.lower()}"' for q in told))
    for name in (a.key + ".jpg", a.key + "_fdm.jpg"):  # Mesh Viewer draws a Rust model itself
        picture = os.path.join(ROOT, "dnd-minis", "previews", "detail", name)
        if os.path.exists(picture):
            os.remove(picture)
            print(f"{os.path.relpath(picture)}: deleted")
    print("now run tools/embed_tags.sh")
    if given and not told:
        print("Rust must return " + ", ".join(sorted(set(re.findall(r'INFO\["(\w+)"\]', source(measure))))))
    loose = found - {"np", "base_dims", "m", "float", "max", "min", "abs", "len"} - set(told) - {n.targets[0].id for n in keep}
    loose -= {q.id for n in helpers for q in ast.walk(n) if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Store)}
    if loose:
        print("look at measure_height, it may still need: " + ", ".join(sorted(loose)))


def check(a):
    for k in a.key:
        if "rustmodel." not in read(figure(k)):
            sys.exit(f"{k} is still built in Python, so it would be compared with itself: port.py reduce {k}")
    if subprocess.run(["cargo", "build", "--release", "--quiet", "-p", "dnd-models"], cwd=ROOT).returncode:
        sys.exit(1)
    with tempfile.TemporaryDirectory() as tmp:
        program, call = os.path.join(tmp, "dnd-models"), os.path.join(tmp, "call")
        shutil.copy(os.path.join(os.environ.get("CARGO_TARGET_DIR") or os.path.join(ROOT, "target"), "release", "dnd-models"), program)
        with open(call, "w") as f:  # `rustmodel` puts --dnd-model first, for Mesh Viewer
            f.write(f'#!/bin/sh\nshift\nexec "{program}" "$@"\n')
        os.chmod(call, 0o755)
        env = {**os.environ, "DND_MODELS": call, "OPENBLAS_NUM_THREADS": "1", "OMP_NUM_THREADS": "1"}

        def job(k, what):
            compare = [sys.executable, os.path.join(HERE, "compare_port.py"), "detailed." + k, "--rev", a.rev]
            cmd = {"resin print": compare, "FDM draft": compare + ["--draft", "--fdm"], "validation": [sys.executable, "build_detail.py", k]}[what]
            r = subprocess.run(cmd, cwd=SRC, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="utf-8", errors="replace")
            last = [x for x in r.stdout.strip().splitlines() if not x.startswith("FAILED")][-1:] or ["no output"]
            print(f"{'FAIL' if r.returncode else 'ok  '} {k}, {what}: {last[0][:700 if r.returncode else 260]}", flush=True)
            return r.returncode

        with ThreadPoolExecutor(a.jobs) as pool:
            jobs = [pool.submit(job, k, w) for k in a.key for w in ("FDM draft", "resin print", "validation")]
            bad = sum(bool(j.result()) for j in jobs)
    print(f"{len(jobs) - bad} of {len(jobs)} checks passed; now look at dnd-minis/previews/rust/KEY.jpg")
    sys.exit(bad > 0)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(required=True, metavar="draft | reduce | check")
    d = sub.add_parser("draft")
    d.add_argument("key")
    d.add_argument("helper", nargs="*", help="param:TYPE[:default],... with TYPE F (number), I (count), V (point), M (rotation), LV (points), N (noise), Field")
    d.add_argument("--force", action="store_true", help="overwrite an existing draft")
    d.set_defaults(run=draft)
    r = sub.add_parser("reduce")
    r.add_argument("key")
    r.add_argument("--force", action="store_true", help="drop helpers that other files import")
    r.add_argument("--keep-helpers", action="store_true", help="keep the helpers that other files import, with what these use")
    r.set_defaults(run=reduce)
    c = sub.add_parser("check")
    c.add_argument("key", nargs="+")
    c.add_argument("--rev", default="origin/main", help="revision that holds the Python original")
    c.add_argument("--jobs", type=int, default=min(4, os.cpu_count() or 1))
    c.set_defaults(run=check)
    a = p.parse_args()
    a.run(a)


if __name__ == "__main__":
    main()
