"""Maintainer helper (bozeleegray/Personal#1320): build one hero at print quality, commit it on its own stacked branch
`claude/admiring-gates-f4skbz-<key>`, push and open a draft PR. Prints the PR number.

    python heroes/pr_figure.py human_wizard
"""
import importlib
import json
import os
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, HERE)
import build_heroes  # noqa: E402
from heroes.roster import CLASSES, RACES  # noqa: E402

PREFIX = "claude/admiring-gates-f4skbz"
REPO = "bozeleegray/mesh_viewer"
FOOTER = ("\n\n🤖 Generated with [Claude Code](https://claude.com/claude-code)\n\n"
          "https://claude.ai/code/session_011vKicgCZKmm9K5eHCgMUiP")
TRAILER = ("\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n"
           "Claude-Session: https://claude.ai/code/session_011vKicgCZKmm9K5eHCgMUiP")


def sh(*a, check=True):
    r = subprocess.run(a, cwd=HERE, capture_output=True, text=True)
    if check and r.returncode:
        raise SystemExit(f"{' '.join(a)} failed:\n{r.stdout}\n{r.stderr}")
    return r.stdout.strip()


def doc(mod):
    d = (importlib.import_module(mod).__doc__ or "").strip()
    return " ".join(d.split("\n\n")[0].split())


def main(key, rebuild=True, pr_only=False):
    r, c = build_heroes.split_key(key)
    name = f"{RACES[r][0]} {CLASSES[c][0]}"
    if rebuild:
        ok, rep = build_heroes.build_one(key, "print", False, True, False)
        if not ok:
            raise SystemExit(f"{key} failed validation: {json.dumps(rep)}")
    else:
        with open(os.path.join(HERE, "..", "previews", "heroes", ".cache", f"{key}.json")) as fh:
            rep = json.load(fh)
        if not rep.get("ok"):
            raise SystemExit(f"{key} failed validation: {json.dumps(rep)}")
    branch = f"{PREFIX}-{key.replace('_', '-')}"
    if not pr_only:
        commit_push(key, r, name, branch)
    open_pr(key, r, c, name, branch, rep)


def commit_push(key, r, name, branch):
    build_heroes.race_sheet(r)
    sh("git", "checkout", "-B", branch)
    sh("git", "add", "-A", "heroes", "build_heroes.py", os.path.join("..", "previews", "heroes", r, f"{key}.jpg"),
       os.path.join("..", "previews", "heroes", f"{r}.jpg"))
    sh("git", "commit", "-q", "-m", f"dnd-minis heroes: {name} (bozeleegray/Personal#1320){TRAILER}", check=False)
    for i in range(5):
        if subprocess.run(["git", "push", "-q", "-u", "origin", branch], cwd=HERE).returncode == 0:
            break
        time.sleep(2 ** (i + 1))


def open_pr(key, r, c, name, branch, rep):
    v = (f"`python build_heroes.py {key}` (print quality): PASS. Manifold {rep.get('status')}, "
         f"{rep.get('bodies')} body, watertight {rep.get('watertight')}, {rep.get('tris', 0):,} triangles, "
         f"thin fraction {100 * rep.get('thin_frac', 0):.2f} %, crown {rep.get('figure_height')} mm, "
         f"top {rep.get('height_above_base')} mm above the base.")
    body = (f"Part of bozeleegray/Personal#1320 (race × class hero figures). Figure: **{name}** (`{key}`). Stacked on the previous "
            f"figure's branch; merge in order.\n\n## Figure\n- Race kit (`heroes/races/{RACES[r][1]}.py`): "
            f"{doc('heroes.races.' + RACES[r][1])}\n- Class kit (`heroes/classes/{CLASSES[c][1]}.py`): "
            f"{doc('heroes.classes.' + CLASSES[c][1])}\n\n## Validation\n{v}\n\n"
            f"Preview: `dnd-minis/previews/heroes/{r}/{key}.jpg`{FOOTER}")
    with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False) as fh:
        fh.write(body)
    out = ""
    for i in range(16):  # GitHub's secondary (content-creation) limit: back off and retry
        res = subprocess.run(["gh", "api", f"repos/{REPO}/pulls", "-f", f"title=dnd-minis heroes: {name} (bozeleegray/Personal#1320)",
                              "-f", f"head={branch}", "-f", "base=main", "-F", "draft=true", "-F", f"body=@{fh.name}",
                              "--jq", ".number"], cwd=HERE, capture_output=True, text=True)
        out = res.stdout.strip()
        if out.isdigit():
            break
        msg, out = res.stdout + res.stderr, ""
        if "rate limit" not in msg:
            break
        time.sleep(300)
    time.sleep(20)  # pace PR creation (GitHub content-creation limit)
    print(key, out or "PR exists or failed", flush=True)


if __name__ == "__main__":
    main(sys.argv[1], rebuild="--no-build" not in sys.argv and "--pr-only" not in sys.argv, pr_only="--pr-only" in sys.argv)
