"""Stone Giant, Huge, on the 50 mm Large base (#1162): a gaunt, grey recluse of the deep mountains, braced in a wide
stance with a boulder heaved over his head, about to bring it down on whoever walked into his gallery.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), tall, long-limbed and lean.
- Head: bald and long, a shelf of a brow over deep-set eyes, flat broken nose, hollow cheeks, a slab of a chin and
  teeth bared with the effort.
- Body: bare, with the muscles cut as planes; the skin is split by shallow fissures like weathered rock (resin and
  FDM), and rings are carved round the upper arms and shins.
- Boulder: a faceted, cracked block, the fingers laid over its real surface (rays from its centre).
- Dress: a kilt of hide lappets, a twisted rope belt with a stone toggle, a necklace of drilled pebbles, bare feet.

Base (cave rock): a standing stone he has carved with spirals and chevrons, stalagmites, a balanced cairn, the
broken pieces of his first throw, and a round shield and helmet for scale.

FDM: thicker thongs, hems and shield; the finest carving left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailed.canine import _n
from detailkit import rustmodel
from detailkit.sdf import Func

META = {"name": "Stone Giant", "diam": 50.0, "size": "L", "height": 45.0, "color": (178, 174, 165)}
TAGS = {"category": "monster", "race": "stone giant", "creature_type": "giant", "role": "boulder thrower",
        "weapons": ["boulder"], "gear": ["hide kilt", "rope belt", "pebble necklace"], "armor": "none",
        "features": ["bald head", "fissured skin", "carved standing stone", "stalagmites", "cairn", "broken shield", "helmet"],
        "pose": "wide stance, boulder raised over his head in both hands"}
INFO = {}


def _hull(c, normals, dists, ext):
    """Convex faceted solid: the intersection of half-spaces n . (p - c) <= d."""
    c = np.asarray(c, float)
    ns = [_n(np.asarray(n, float)) for n in normals]

    def fn(X, Y, Z):
        d = None
        for n, e in zip(ns, dists):
            v = (X - c[0]) * n[0] + (Y - c[1]) * n[1] + (Z - c[2]) * n[2] - e
            d = v if d is None else np.maximum(d, v)
        return d

    return Func(fn, c - ext, c + ext)


def _rock(c, rad, rng, n=16, ext=None, flat=None):
    """Faceted boulder: random tangent planes of an ellipsoid with radii rad; flat: (normal, distance) extra cuts."""
    c, rad = np.asarray(c, float), np.asarray(rad, float)
    ns, ds = [], []
    for i in range(n):  # Fibonacci directions with jitter, so that the facets stay even
        z = 1 - 2 * (i + 0.5) / n
        a = 2.39996 * i
        d = _n(np.array([math.sqrt(1 - z * z) * math.cos(a), math.sqrt(1 - z * z) * math.sin(a), z]) + rng.normal(size=3) * 0.16)
        ns.append(d)
        ds.append(float(np.linalg.norm(d * rad)) * rng.uniform(0.86, 1.0))
    for nn, dd in flat or ():
        ns.append(nn)
        ds.append(dd)
    return _hull(c, ns, ds, float(rad.max()) * 1.5 if ext is None else ext)


def build():
    return rustmodel.build("stone_giant", INFO)  # dnd-models/src/models/stone_giant.rs


def measure_height(m):
    """Top of the head above the base top (the boulder rises higher)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/stone_giant.py",
#  "items": [
#   {"id": "detail:stone_giant", "name": "Stone Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 45.0, "hp": 126, "armor_class": 17, "challenge": 7.0, "stat_block": "Stone Giant (SRD 5.1)", "engraved": "HP 126",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "mountain", "underdark"],
#     "features": ["bald head", "broken shield", "cairn", "carved standing stone", "fissured skin", "helmet", "stalagmites"],
#     "gear": ["hide kilt", "pebble necklace", "rope belt"],
#     "pose": ["wide stance, boulder raised over his head in both hands"],
#     "race": ["stone giant"],
#     "role": ["boulder thrower"],
#     "weapons": ["boulder"]}}
#  ]}
# ///
