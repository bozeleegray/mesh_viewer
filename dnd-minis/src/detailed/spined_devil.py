"""Spined Devil (spinagon), Small, 25 mm base: a gargoyle-like scout of the Hells perched on a crag, about to loose
the spines of its tail.

It squats on a ledge of broken rock, wings half open, its infernal fork grounded in the right hand and the left claw
reaching out. The tail arches up behind the back and over the head like a scorpion's; the tip is a club of long
spines aimed at whoever is in front. Below the crag lies a shield that has already caught two of them, still burning.

Head: broad and low, with a gaping underslung jaw, fangs, deep eyes under a spiked brow, a flat snout, ragged ears and
a crest of quills instead of horns.
Body: pot-bellied, with a ribbed chest, digitigrade legs and three-clawed feet hooked over the ledge. Quills stand
in rows down the back and tail, on the shoulders, elbows, knees and jaw.
Wings: `imp` panels between a bowed arm and three fingers with claws.
Fork: three curved tines on a collar, a bound haft and a butt spike.

Base (rocky): three tilted, broken slabs of rock, a split lava crust, the shield with boss, rim and planks, and rubble.

No SRD stat block, so the base is engraved with the name only. Size (Small), the fork, the fiery tail spines, flight
and the home plane (Nine Hells) are from the summary at https://www.aidedd.org/monster/spined-devil; the pose and scene
are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.undead import Tube, spline
from detailkit import config, rustmodel
from detailkit.sdf import Func

META = {"name": "Spined Devil", "diam": 25.0, "size": "S", "height": 21.0, "color": (150, 84, 62)}
TAGS = {"category": "monster", "race": "spined devil", "creature_type": "fiend", "role": "scout",
        "weapons": ["infernal fork", "tail spines", "claws"], "gear": ["shield"], "armor": "none",
        "features": ["wings", "spines", "tail", "fangs", "claws", "pointed ears", "digitigrade", "flames"],
        "pose": "perched on a crag, tail arched over the head"}
INFO = {}
GROW = 0.12  # the FDM field grows by this much (mm)


def _tip(r):
    """Radius at a point; the FDM build adds GROW to it."""
    return config.fdm_pick(r, 0.52 - GROW)


def _taper(r0, r1, n, p=1.8):
    return r0 + (r1 - r0) * np.linspace(0, 1, n) ** p


def _horn(f, pts, r0, r1, k=0.12, p=1.8, n=6):
    q = spline(pts, n)
    f.add(Tube(q, _taper(r0, _tip(r1), len(q), p)), k)
    return q


def _limb(f, a, b, prof, k=0.35):
    """Round limb from a to b; prof rows are (t, radius)."""
    t = np.linspace(0, 1, 12)
    T, R = zip(*prof)
    f.add(Tube([a + (b - a) * x for x in t], np.interp(t, T, R)), k)


def _flame(f, c, h, r, seed):
    """Lick of fire at c: a teardrop drawn out into a swaying point, with two smaller tongues wrapped round it."""
    up = np.array([0, 0, 1.0])
    a = np.array([math.cos(seed), math.sin(seed), 0])
    q = spline([c - up * r * 0.5, c + up * h * 0.22, c + up * h * 0.5 + a * r * 0.35, c + up * h * 0.78 - a * r * 0.25, c + up * h + a * r * 0.3], 6)
    f.add(Tube(q, np.interp(np.linspace(0, 1, len(q)), [0, 0.28, 0.55, 0.8, 1], [r * 0.6, r, r * 0.72, r * 0.45, _tip(0.24)])), 0.1)
    for g, l in ((1, 0.62), (-1, 0.5)):
        b = np.array([-a[1], a[0], 0]) * g
        _horn(f, [c + b * r * 0.4, c + b * r * 1.05 + up * h * 0.25, c + b * r * 1.0 + a * 0.2 + up * h * l], r * 0.6, 0.27, 0.15, 1.8)


def _slab(c, r, z0, z1, tilt, seed, stone):
    """Broken slab of rock: an irregular polygon in plan, undercut slightly, with a tilted top."""
    rng = np.random.default_rng(seed)
    m = 9
    an = 2 * math.pi * (np.arange(m) + rng.uniform(-0.28, 0.28, m)) / m
    rr = r * rng.uniform(0.86, 1.04, m)
    sl = rng.uniform(-0.08, 0.2, m)

    def fn(X, Y, Z):
        dx, dy = X - c[0], Y - c[1]
        d = np.maximum.reduce([dx * math.cos(a) + dy * math.sin(a) - q + k * (Z - z0) for a, q, k in zip(an, rr, sl)])
        t = Z - z1 - tilt[0] * dx - tilt[1] * dy
        return np.maximum(np.maximum(d * 0.97, t), z0 - Z) + stone(X, Y, Z)
    return Func(fn, (c[0] - r * 1.2, c[1] - r * 1.2, z0 - 0.3), (c[0] + r * 1.2, c[1] + r * 1.2, z1 + 1.0))


def build():
    return rustmodel.build("spined_devil", INFO)  # dnd-models/src/models/spined_devil.rs


def measure_height(m):
    """Top of the skull, without the quills, wings or tail, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spined_devil.py",
#  "items": [
#   {"id": "detail:spined_devil", "name": "Spined Devil", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/spined_devil.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["nine-hells"],
#     "features": ["claws", "digitigrade", "fangs", "flames", "pointed ears", "spines", "tail", "wings"],
#     "gear": ["shield"],
#     "pose": ["perched on a crag, tail arched over the head"],
#     "race": ["spined devil"],
#     "role": ["scout"],
#     "weapons": ["claws", "infernal fork", "tail spines"]}}
#  ]}
# ///
