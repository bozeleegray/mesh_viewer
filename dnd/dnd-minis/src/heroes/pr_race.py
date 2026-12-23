"""Maintainer helper (#1320): build every class for a race at print quality (parallel), then open one
stacked draft PR per figure in class order. Prints `key PR` lines; stops at the first failure.

    python heroes/pr_race.py elf [--jobs 4] [--no-build] [--from wizard]
"""
import argparse
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "heroes"))
import build_heroes  # noqa: E402
import pr_figure  # noqa: E402
from heroes.roster import CLASSES  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("race")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--no-build", action="store_true")
    ap.add_argument("--from", dest="start")
    a = ap.parse_args()
    keys = [f"{a.race}_{c}" for c in CLASSES]
    if a.start:
        keys = keys[[k.endswith("_" + a.start) for k in keys].index(True):]
    if not a.no_build:
        r = subprocess.run([sys.executable, os.path.join(HERE, "build_heroes.py"), *keys, "--jobs", str(a.jobs)], cwd=HERE)
        if r.returncode:
            print("build failures; fix before opening PRs")
            return 1
    for k in keys:
        pr_figure.main(k, rebuild=False)
    return 0


if __name__ == "__main__":
    sys.exit(main())
