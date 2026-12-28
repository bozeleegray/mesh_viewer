#!/usr/bin/env python3
"""The Python models still to be ported to Rust, in seven groups (standard library only).

    python3 dnd-models/port_status.py            # progress of every group
    python3 dnd-models/port_status.py 3          # what is left in group 3, smallest first

Nothing is listed by hand: a file's group follows from its folder, name and creature type, so new files are included,
and a file counts as ported once all its models use `rustmodel` (a race or a class: `RUST = True`). Battle maps (dnd-maps/) are printed sheets, not models."""
import os
import re
import sys

SRC = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "dnd-minis", "src")
GROUPS = {
    1: "Monstrosities, oozes and swarms",
    2: "Fey, elementals and constructs",
    3: "Undead, fiends and giants",
    4: "Beasts, dragons, celestials, plants and aberrations",
    5: "Humanoids: NPCs, humanoid monsters and single heroes",
    6: "Buildings: capital, japan, mountain, infernal, desert, forest and steppe",
    7: "Buildings: the other sets; props; race and class heroes; baseline figures of catalog.py",
}
TYPES = {"monstrosity": 1, "ooze": 1, "swarm": 1, "fey": 2, "elemental": 2, "construct": 2, "undead": 3, "fiend": 3, "giant": 3,
         "beast": 4, "dragon": 4, "celestial": 4, "plant": 4, "aberration": 4, "humanoid": 5}
SETS = ("capital", "jp", "mtn", "mountain", "hell", "desert", "forest", "steppe")


def ported(text):
    """A file with several buildings is ported when each of them calls rustmodel, a race or class kit when it says so."""
    if "\n    RUST = True" in text:
        return True
    calls = len(re.findall(r"\brustmodel\.(?:build|pieces)\(", text))
    return calls >= max(1, len(re.findall(r'^# +\{"id": "', text, re.M)))


def items():
    """(group, path below dnd-minis/src, lines, ported) of every file that holds a model; shared kits hold none."""
    for folder in ("detailed", "village", "heroes/races", "heroes/classes", "."):
        for f in sorted(os.listdir(os.path.join(SRC, folder))):
            if not f.endswith(".py") or (folder == "." and f not in ("creatures.py", "humanoid.py")):
                continue
            with open(os.path.join(SRC, folder, f), encoding="utf-8") as fh:
                text = fh.read()
            if folder != "." and "\n# /// mesh_viewer" not in text:
                continue
            if folder == "detailed":
                kind = re.search(r'"creature_type": \["(\w+)', text)
                group = TYPES.get(kind.group(1) if kind else "", 1)
            else:
                group = 6 if folder == "village" and f[:-3].split("_")[0] in SETS else 7
            yield group, os.path.normpath(os.path.join(folder, f)).replace(os.sep, "/"), text.count("\n"), ported(text)


def main():
    rows = list(items())
    if len(sys.argv) > 1:
        g = int(sys.argv[1])
        print(f"Group {g}: {GROUPS[g]}")
        for n, path in sorted((n, path) for group, path, n, done in rows if group == g and not done):
            print(f"{n:6} {path}")
        return
    for g, name in GROUPS.items():
        mine = [r for r in rows if r[0] == g]
        left = [r for r in mine if not r[3]]
        print(f"{g}  {len(mine) - len(left):4} of {len(mine):4} files ported, {sum(r[2] for r in left):6} lines left  {name}")


if __name__ == "__main__":
    main()
