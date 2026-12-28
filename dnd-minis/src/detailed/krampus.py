"""Krampus, Medium, 25 mm base: the horned winter demon of Alpine folklore, who walks beside Saint Nicholas on the eve of
6 December and carries the naughty children off.

Detail pass, sculpted from scratch:
- Pose: stalking forward through deep snow on goat legs, hunched under its load, a birch switch raised in its right fist
  and a rusty chain hanging from its left.
- Head: a long snarling goat muzzle with fangs, a wrinkled nose, slanted eyes under a heavy brow, drooping ears, a split
  beard and a long tongue lolling over the chest. Two ridged ibex horns sweep up, back and out.
- Body: bare, muscled chest and belly between shaggy shoulders, back, arms and haunches; the fur is laid in stranded locks
  that follow each limb. Cloven hooves with feathered fetlocks.
- Gear: a broad belt hung with cowbells, a woven basket on two straps, and in it a caught child in a bobble hat, howling
  over the rim with both mittens on it.
- Base: drifted snow with cloven prints behind it, an abandoned sledge, and a child's boot put out for Saint Nicholas with
  a birch twig in it.
In FDM the fingers, twigs, locks, chain and weave are thicker and fewer.

The tufts of the fur stand on places fixed in space (`scattered` in the Rust kit), not on vertices of the body mesh as in the
Python original, so they differ from it in place but no longer move with the mesher (#2112).

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Ellipsoid
from detailed.canine import _n

META = {"name": "Krampus", "diam": 25.0, "size": "M", "height": 22.1, "color": (118, 88, 70)}
TAGS = {"category": "monster", "race": "krampus", "creature_type": "fiend", "role": "brute",
        "weapons": ["birch switch", "chains"], "gear": ["basket", "chains", "belt", "cowbells", "sledge"], "armor": "none",
        "features": ["horns", "fur", "goat legs", "hooves", "long tongue", "fangs", "claws", "beard", "captive child", "snow"],
        "pose": "stalking through snow, switch raised"}
INFO = {}


def _seg(a, b, r):
    return Ellipsoid((a + b) / 2, (r, r, float(np.linalg.norm(b - a)) * 0.5), _along(b - a))


def _along(d):
    d = _n(d)
    u = _n(np.cross(d, (0.3, 1.0, 0.2) if abs(d[2]) > 0.5 else (0.0, 0.0, 1.0)))
    return np.stack([u, np.cross(d, u), d], 1)


def build():
    return rustmodel.build("krampus", INFO)  # dnd-models/src/models/krampus.rs


def measure_height(m):
    """Top of the skull above the base top (horns excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/krampus.py",
#  "items": [
#   {"id": "detail:krampus", "name": "Krampus", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.1, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["arctic", "mountain", "urban"],
#     "features": ["beard", "captive child", "claws", "fangs", "fur", "goat legs", "hooves", "horns", "long tongue", "snow"],
#     "gear": ["basket", "belt", "chains", "cowbells", "sledge"],
#     "origin": ["germanic"],
#     "pose": ["stalking through snow, switch raised"],
#     "race": ["krampus"],
#     "region": ["alpine"],
#     "role": ["brute"],
#     "weapons": ["birch switch", "chains"]}}
#  ]}
# ///
