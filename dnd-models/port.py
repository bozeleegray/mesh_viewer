#!/usr/bin/env python3
"""Port a figure of dnd-minis/src/detailed/ from Python to Rust: the mechanical parts of the work.

    python3 dnd-models/port.py draft KEY [helper=param:TYPE,...]   # writes src/models/KEY.rs, a draft to finish by hand
    python3 dnd-models/port.py reduce KEY                          # shortens the Python file to what stays in Python, deletes its pictures
    python3 dnd-models/port.py check KEY [KEY ...]                 # both comparisons with the original, and the validation

draft translates statement by statement (`py2rs.py`; `py2rs_human.py` for posed people). What it cannot translate stays in the draft as a comment that starts with TODO.
The types of a helper's parameters are guessed; give them where the guess is wrong, e.g. `straw=f:Field,top:V,n:I,k:F:0.12`.
check works on a copy of the program, so the Rust files can be edited while it runs. It needs the packages named in CLAUDE.md."""
import argparse
import ast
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


def draft(a):
    import py2rs
    import py2rs_human
    src, out = read(figure(a.key)), os.path.join(HERE, "src", "models", a.key + ".rs")
    if "rustmodel." in src:
        sys.exit(f"{a.key} is ported already")
    if os.path.exists(out) and not a.force:
        sys.exit(f"{os.path.relpath(out)} exists; --force overwrites it")
    code = py2rs.translate(src, dict(s.split("=", 1) for s in a.helper))
    if not a.helper:  # posed people: a second translator knows their helpers; the draft with fewer gaps stays
        try:
            other = py2rs_human.translate(src, a.key)
            code = min(code, other, key=lambda c: c.count("TODO"))
        except Exception as e:  # it covers that one style only
            print(f"py2rs_human cannot read this figure ({type(e).__name__}): the draft is by py2rs")
    with open(out, "w", encoding="utf-8") as f:
        f.write(code)
    if subprocess.run(FORMAT + [out]).returncode:
        print("rustfmt cannot read the draft yet: see above")
    todo = [(n, line.strip()) for n, line in enumerate(read(out).splitlines(), 1) if "TODO" in line]
    print(f"{os.path.relpath(out)}: {len(todo)} TODO")
    for n, line in todo:
        print(f"{n:6} {line[:120]}")


def roster_key(module):
    """The key of a figure in the roster, which is also the name of its Rust file: `half_elf_sorcerer` for sorcerer.py."""
    names = {m: k for k, m in re.findall(r'"(\w+)": "detailed\.(\w+)"', read(os.path.join(SRC, "build_detail.py")))}
    return names.get(module, module)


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
                    # what it takes from the module, under any name: the attributes that are names of the figure's file
                    own = {q.name for q in ast.parse(read(figure(key))).body if isinstance(q, (ast.FunctionDef, ast.ClassDef))}
                    gone = sorted(own & {q.attr for q in ast.walk(ast.parse(text)) if isinstance(q, ast.Attribute)} - set(kept))
                    yield f"{os.path.relpath(path, ROOT)} imports {', '.join(gone) or 'the module'}"


def needed(tree, names):
    """The statements of a module that these names need, in order: definitions, constants, imports."""
    binds = lambda n: ([n.name] if isinstance(n, (ast.FunctionDef, ast.ClassDef)) else
                       [q.asname or q.name.split(".")[0] for q in n.names] if isinstance(n, (ast.Import, ast.ImportFrom)) else
                       [q.id for q in ast.walk(n) if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Store)])
    todo, got = list(names), set()
    while todo:
        name = todo.pop()
        for i, n in enumerate(tree.body):
            if not isinstance(n, ast.If) and name in binds(n) and i not in got:
                got.add(i)
                if not isinstance(n, (ast.Import, ast.ImportFrom)):
                    todo += [q.id for q in ast.walk(n) if isinstance(q, ast.Name)]
    used = {q.id for i in got for q in ast.walk(tree.body[i]) if isinstance(q, ast.Name)} | set(names)
    out = []
    for i in sorted(got):
        n = tree.body[i]
        if isinstance(n, (ast.Import, ast.ImportFrom)):  # only the names in use
            n.names = [q for q in n.names if (q.asname or q.name.split(".")[0]) in used]
        out.append(n)
    return out


def reduce(a):
    path = figure(a.key)
    text = read(path)
    if "rustmodel." in text:
        sys.exit(f"{a.key} is reduced already")
    name = roster_key(a.key)
    if not os.path.isfile(os.path.join(HERE, "src", "models", name + ".rs")):
        sys.exit(f"there is no src/models/{name}.rs yet")
    code, mark, block = text.partition("# /// mesh_viewer")
    tree, lines = ast.parse(code), code.splitlines()
    source = lambda n: "\n".join(lines[n.lineno - 1:n.end_lineno])
    measure = next((n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == "measure_height"), None)
    found = {n.id for n in ast.walk(measure) if isinstance(n, ast.Name)} if measure else set()
    # numbers that build() leaves in a global come from Rust: `figure(solid, &[("head_top", head_top)])`
    told = sorted(found & {q for n in ast.walk(tree) if isinstance(n, ast.Global) for q in n.names})
    keep = [n for n in tree.body if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and
            (n.targets[0].id in ("META", "TAGS") or n.targets[0].id in found and n.targets[0].id not in told)]
    kept = {n.targets[0].id for n in keep} | {"build", "measure_height"}
    left = list(users(a.key, kept))
    helpers = []
    if left and a.keep:  # the helpers that other files import stay, with what they need
        asked = {q.strip() for line in left for q in line.partition(" imports ")[2].split(",")} - {"the module"}
        lost = asked - {q.name for q in tree.body if isinstance(q, (ast.FunctionDef, ast.ClassDef))} - \
            {t.id for q in tree.body if isinstance(q, ast.Assign) for t in ast.walk(q) if isinstance(t, ast.Name)} - \
            {q.asname or q.name for n in tree.body if isinstance(n, ast.ImportFrom) for q in n.names}
        if lost or any(line.endswith("imports the module") for line in left):
            sys.exit("cannot tell what these need; shorten the file by hand:\n" + "\n".join(left))
        helpers = [n for n in needed(tree, asked) if n not in keep and not (isinstance(n, ast.Assign) and ast.unparse(n) == "INFO = {}")]
        print("kept for other files: " + ", ".join(sorted(asked)))
    elif left and not a.force:
        sys.exit("other files use what would go. Keep those helpers and shorten the file by hand, or move them first:\n" + "\n".join(left))
    imports = [n for n in helpers if isinstance(n, (ast.Import, ast.ImportFrom))]
    helpers = [n for n in helpers if n not in imports]
    given = bool(told) or "INFO" in {n.targets[0].id for n in keep}  # or in the dict INFO, under the names it has there
    lines_of = [ast.unparse(n) for n in imports]
    lines_of += ["import numpy as np"] * ("np" in found and "import numpy as np" not in lines_of)
    lines_of += ["from detailkit.bases import base_dims"] * ("base_dims" in found and not any("base_dims" in q for q in lines_of))
    std = [q for q in lines_of if q.startswith("import ") and "numpy" not in q]
    ext = [q for q in lines_of if q not in std and "detail" not in q]
    own = sorted([q for q in lines_of if q not in std and q not in ext] + ["from detailkit import rustmodel"])
    out = source(tree.body[0]) + "\n" + "\n\n".join("\n".join(sorted(g)) for g in (std, ext, own) if g) + "\n\n"
    out += "\n".join(map(source, keep)) + "\nINFO = {}" * bool(told)
    out += f'\n\n\ndef build():\n    return rustmodel.build("{name}"{", INFO" * given})  # dnd-models/src/models/{name}.rs\n'
    if helpers:
        out += "\n\n# used by other Python models\n" + "\n\n".join(("\n" if isinstance(n, (ast.FunctionDef, ast.ClassDef)) else "") + source(n) for n in helpers) + "\n"
    if measure:
        m = source(measure)
        for q in told:
            m = re.sub(rf"\b{q}\b", f'INFO["{q.lower()}"]', m)
        out += f"\n\n{m}\n"
    with open(path, "w", encoding="utf-8") as f:
        f.write(out + "\n\n" + mark + block if mark else out)
    print(f"{os.path.relpath(path)}: {len(text.splitlines())} -> {len(read(path).splitlines())} lines" +
          "".join(f'; Rust must return "{q.lower()}"' for q in told))
    for picture in (name + ".jpg", name + "_fdm.jpg"):  # Mesh Viewer draws a Rust model itself
        picture = os.path.join(ROOT, "dnd-minis", "previews", "detail", picture)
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
    r.add_argument("--keep", action="store_true", help="keep the helpers that other files import, and what those need")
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
