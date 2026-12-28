"""`port.py draft` and `port.py reduce` for the building files of `dnd-minis/src/village/`: a file holds several builders, and
its helpers may serve other files."""
import ast
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(os.path.dirname(HERE), "dnd-minis", "src")
VILLAGE = os.path.join(SRC, "village")
PICTURES = os.path.join(os.path.dirname(HERE), "dnd-minis", "previews", "village")
MODELS = os.path.join(HERE, "src", "models")


def path(name):
    return os.path.join(VILLAGE, name + ".py")


def is_building(name):
    """`village/NAME` for a file whose name a figure has too"""
    if name.startswith("village/"):
        return os.path.isfile(path(name[8:]))
    return os.path.isfile(path(name)) and not os.path.isfile(os.path.join(SRC, "detailed", name + ".py"))


def read(p):
    with open(p, encoding="utf-8") as f:
        return f.read()


def builders(name):
    """{function: key} from the block at the end of the file."""
    return {f: k for k, f in re.findall(r'"id": "village:(\w+)".*?"function": "(\w+)"', read(path(name)))}


def draft(names, fmt, force=False):
    """Writes src/models/KEY.rs for the builders of the files. Helpers that several of them share go to a file of their own."""
    if not sys.flags.optimize:  # the builders assert on sizes, which the stand-in for the solids cannot give
        raise SystemExit(subprocess.run([sys.executable, "-O", *sys.argv]).returncode)
    import py2rs_buildings
    names = [n.removeprefix("village/") for n in names]
    keys = {(n, f): k for n in names for f, k in builders(n).items() if "rustmodel." not in function(n, f)}
    for k in keys.values():
        if os.path.exists(os.path.join(MODELS, k + ".rs")) and not force:
            raise SystemExit(f"src/models/{k}.rs exists; --force overwrites it")
    for rel, code in sorted(py2rs_buildings.translate(SRC, list(keys), keys).items()):
        out = os.path.join(HERE, "src", rel)
        if rel.startswith("kits/") and os.path.exists(out):
            out = os.path.join(HERE, "src", "kits", "draft_" + os.path.basename(rel))
        with open(out, "w", encoding="utf-8") as f:
            f.write(code)
        bad = subprocess.run(fmt + [out], stderr=subprocess.DEVNULL).returncode
        print(f"{os.path.relpath(out)}: {code.count('TODO')} TODO" + "; rustfmt cannot read it yet" * bool(bad))
        if "draft_" in out:
            print("  move what is new in it to the kit, then delete it")


def function(name, f):
    text = read(path(name))
    return next(ast.get_source_segment(text, n) for n in ast.parse(text).body if isinstance(n, ast.FunctionDef) and n.name == f)


def defines(n):
    if isinstance(n, (ast.FunctionDef, ast.ClassDef)):
        return {n.name}
    if isinstance(n, ast.Assign):
        return {q.id for t in n.targets for q in ast.walk(t) if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Store)}
    return set()


def used_elsewhere(name):
    """What other Python files import from the module."""
    out = set()
    for folder, _, files in os.walk(os.path.dirname(HERE)):
        if "/target" in folder or "/." in folder:
            continue
        for f in files:
            p = os.path.join(folder, f)
            if f.endswith(".py") and p != path(name) and name in (text := read(p)):
                out |= {q.name for n in ast.walk(ast.parse(text)) if isinstance(n, ast.ImportFrom) and n.module and
                        n.module.split(".")[-1] == name for q in n.names}
    return out


def reduce(name):
    """Builders with a Rust model become a call of it; helpers and imports that nothing uses any more go. Returns the keys."""
    name = name.removeprefix("village/")
    text = read(path(name))
    code, mark, block = text.partition("# /// mesh_viewer")
    made = {f: k for f, k in (builders(name) if mark else {}).items() if os.path.isfile(os.path.join(MODELS, k + ".rs"))}
    lines, tree = code.splitlines(), ast.parse(code)
    first = lambda n: min([n.lineno, *(d.lineno for d in getattr(n, "decorator_list", []))])
    body, last = [], 0  # [statement, its text with the comment above it, blank lines before]
    for n in tree.body:
        above = lines[last:first(n) - 1]
        last = n.end_lineno
        body.append([n, "\n".join([*above, *lines[first(n) - 1:last]])])
    done = []
    for item in body:
        n = item[0]
        if isinstance(n, ast.FunctionDef) and n.name in made and "rustmodel." not in item[1]:
            doc = "\n".join(lines[n.body[0].lineno - 1:n.body[0].end_lineno]) + "\n" if ast.get_docstring(n) else ""
            text_ = f'def {n.name}():\n{doc}    return rustmodel.pieces("{made[n.name]}")'
            item[:] = [ast.parse(text_).body[0], "\n\n" + text_]
            done.append(made[n.name])
    others, imports = used_elsewhere(name), (ast.Import, ast.ImportFrom)
    names = lambda ns: {q.id for n in ns for q in ast.walk(n) if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Load)}
    tables = {n.targets[0].id for n in tree.body if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and isinstance(n.value, ast.Dict)
              and names([n.value]) & set(builders(name))} if mark else set()
    wanted, stay = others | set(made) | tables, []
    while more := [i for i in body if i not in stay and not isinstance(i[0], imports) and (defines(i[0]) & wanted or not defines(i[0]) and
                   (isinstance(i[0], ast.Expr) and i is body[0] or isinstance(i[0], ast.Assign) and names([i[0]]) & wanted))]:
        stay += more
        wanted |= names(i[0] for i in more)
    kept, had = [], any("import rustmodel" in i[1] for i in body)
    for i in body:
        n = i[0]
        if isinstance(n, imports):
            q = [a for a in n.names if (a.asname or a.name).split(".")[0] in wanted]
            if len(q) == len(n.names):
                kept.append(i[1])
            elif q:
                above = i[1][:len(i[1]) - len(i[1].lstrip("\n"))]
                new = ast.unparse(ast.Import(q) if isinstance(n, ast.Import) else ast.ImportFrom(n.module, q, n.level))
                note = re.search(r"  # noqa.*$", i[1])
                kept.append(above + wrapped(new) + (note[0] if note else ""))
        elif i in stay:
            kept.append(i[1])
    kept = [q for j, q in enumerate(kept) if q.strip() != "from detailkit import rustmodel" or q not in kept[:j]]
    if done and not had:  # first of the program's own modules
        at = next((j for j, q in enumerate(kept) if re.match(r"\s*from (detail|village)", q)), None)
        if at is None:
            at = max([0, *(j for j, q in enumerate(kept) if re.match(r"\s*(import|from) ", q))]) + 1
            kept.insert(at, "\n" * (at > 1) + "from detailkit import rustmodel")
        else:
            above = "\n" * (at > 1)
            kept[at] = above + "from detailkit import rustmodel\n" + kept[at].lstrip("\n")
    out = re.sub(r"\n{4,}", "\n\n\n", "\n".join(kept)).rstrip("\n") + "\n"
    with open(path(name), "w", encoding="utf-8") as f:
        f.write(out + "\n\n" + mark + block if mark else out)
    print(f"{os.path.relpath(path(name))}: {len(text.splitlines())} -> {len(read(path(name)).splitlines())} lines")
    for k in done:
        for picture in (k + s + ".jpg" for s in ("", "_open", "_fdm")):  # Mesh Viewer draws a Rust model itself
            if os.path.exists(p := os.path.join(PICTURES, picture)):
                os.remove(p)
                print(f"{os.path.relpath(p)}: deleted")
    return done


def wrapped(line, width=150):
    """An import that is too long, broken after commas."""
    if len(line) <= width:
        return line
    head, rest = line.split(" import ")
    rows, pad = [head + " import ("], " " * (len(head) + 9)
    for q in rest.split(", "):
        if len(rows[-1]) + len(q) + 2 > width:
            rows[-1] = rows[-1].rstrip()
            rows.append(pad)
        rows[-1] += q + ", "
    return "\n".join(rows)[:-2] + ")"
