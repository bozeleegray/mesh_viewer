"""Print every buildable model as tab-separated lines: script, group, key, display name, tags.

The tags column (figures only, from src/tagging.py; empty for village models or if tagging.py is
missing) is `field=value` pairs separated by \x1f, list values joined with "; ".

Reads the rosters with `ast` instead of importing them, so it needs no third-party
packages and builds no geometry. Run from dnd-minis/src (or pass that folder as argv[1]).
"""
import ast
import os
import sys

SRC = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else ".")


def parse(rel):
    with open(os.path.join(SRC, rel), encoding="utf-8") as f:
        return ast.parse(f.read())


def const(node):
    return node.value if isinstance(node, ast.Constant) else None


def find_dict(tree, var, rel):
    """Entries of `var = {...}` plus any `var.update(NAME)` or `var.update(wrapper(NAME))` (such as
    `filled(UD_TEMPLE)`, which keeps the keys) where NAME comes from a `from pkg.mod import NAME`
    (absolute or relative). Unresolvable names are skipped.
    A repeated key counts once, with its last value, as in Python."""
    pkg = os.path.dirname(rel)
    imports = {}
    for n in ast.walk(tree):
        if isinstance(n, ast.ImportFrom):
            base = pkg
            for _ in range(max(n.level - 1, 0)):
                base = os.path.dirname(base)
            mod = (n.module or "").replace(".", os.sep)
            path = os.path.join(base, mod) if n.level else mod
            for a in n.names:
                imports[a.asname or a.name] = (path + ".py", a.name)
    out = []
    for n in tree.body:
        if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == var for t in n.targets) \
                and isinstance(n.value, ast.Dict):
            out += [(const(k), v) for k, v in zip(n.value.keys, n.value.values) if const(k) is not None]
        elif isinstance(n, ast.Expr) and isinstance(n.value, ast.Call):
            f = n.value.func
            arg = n.value.args[0] if n.value.args else None
            if isinstance(arg, ast.Call) and len(arg.args) == 1:
                arg = arg.args[0]  # BUILDINGS.update(filled(UD_TEMPLE))
            if isinstance(f, ast.Attribute) and f.attr == "update" and isinstance(f.value, ast.Name) \
                    and f.value.id == var and isinstance(arg, ast.Name):
                target = imports.get(arg.id)
                if target is None:
                    continue
                try:
                    out += find_dict(parse(target[0]), target[1], target[0])
                except (OSError, SyntaxError) as e:
                    print(f"skipping {target[0]}: {e}", file=sys.stderr)
    return list(dict(out).items())


TAGS = {}
try:
    sys.path.insert(0, SRC)
    import tagging
    for r in tagging.figure_records(SRC):
        TAGS[r["id"]] = "\x1f".join(
            f"{k}={'; '.join(v) if isinstance(v, list) else ('' if v is None else v)}"
            for k, v in r.items() if k not in ("id", "script", "key", "name"))
except Exception as e:  # tags are optional: the list must still appear
    print(f"tags unavailable: {e}", file=sys.stderr)


def emit(script, group, key, name):
    print(f"{script}\t{group}\t{key}\t{name}\t{TAGS.get(f'{script}:{key}', '')}")


for key, v in find_dict(parse("catalog.py"), "ROSTER", "catalog.py"):
    emit("catalog", const(v.elts[0]), key, const(v.elts[1]))

for key, v in find_dict(parse("build_detail.py"), "MODELS", "build_detail.py"):
    name = key
    try:
        for n in parse(const(v).replace(".", os.sep) + ".py").body:
            if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == "META" for t in n.targets):
                meta = {const(k): const(x) for k, x in zip(n.value.keys, n.value.values)}
                name = meta.get("name") or key
    except (OSError, SyntaxError, AttributeError):
        pass
    emit("detail", "detail", key, name)

for var, rel, group in (("BUILDINGS", "village/buildings.py", "buildings"), ("PROPS", "village/props.py", "props")):
    for key, v in find_dict(parse(rel), var, rel):
        emit("village", group, key, const(v.elts[0]))
