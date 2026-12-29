"""Flameskull, Tiny (on a 25 mm base): the burning skull of a dead wizard has caught a goblin making off
with its spellbook. It has shot off its stone pedestal in a sweeping trail of fire and comes down on the
thief, jaw gaping, a pinpoint of light burning deep in each orbit, its mane of flame streaming back. The
goblin runs with the book hugged to its chest, eyes wide and the seat of its breeches alight. Behind lie
the pages it dropped, two half-melted candle stubs and a scatter of bones.

Skull: the anatomical skull from the undead kit (`undead.skull_ops`) at scale 1.25, face down on the thief
and turned toward the viewer; a few cracks across the cranium, a chipped brow and square-edged tooth crowns
over the kit's rounded teeth. Trail: a tube of fire from the back of the skull down to the pedestal, braided
with three strands; it holds the skull up. Goblin: the head, feet and book of the shared kits.

Base (flagstone): the crypt floor.

The Flameskull has no SRD stat block, so the base carries the name only.

Conventions: millimetres, Z up, the skull faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.canine import _n
from detailkit import config, rustmodel
from detailkit.sdf import Cone

META = {"name": "Flameskull", "diam": 25.0, "size": "S", "height": 20.0, "color": (196, 184, 160)}
TAGS = {"category": "monster", "race": "flameskull", "creature_type": "undead", "role": "spellcaster",
        "weapons": ["fire ray"], "gear": ["spellbook", "candles", "bones", "pedestal"], "armor": "none",
        "features": ["skull", "flames", "glowing eyes", "open jaw", "floating", "goblin"],
        "pose": "swooping down on a fleeing goblin thief"}
INFO = {}


def lick(ops, p0, d0, length, r0, rng, curl=(0, 1.0, 0.3), fork=True, n=9):
    """A licking flame: a thick root sweeping into an S-curve and tapering fast to a sharp tip, with
    an optional side fork splitting off two-thirds of the way up."""
    p0 = np.asarray(p0, float)
    d0 = _n(d0)
    cu = _n(curl)
    cr = np.cross(d0, cu)
    side = _n(cr) if np.linalg.norm(cr) > 1e-3 else np.array([1.0, 0, 0])
    wob = rng.uniform(0.15, 0.35) * (1 if rng.uniform() < 0.5 else -1)
    ctrl = [p0, p0 + d0 * length * 0.35 + side * wob * length * 0.5,
            p0 + _n(d0 * 0.6 + cu * 0.4) * length * 0.7 - side * wob * length * 0.3,
            p0 + _n(d0 * 0.35 + cu * 0.65) * length]
    ts = np.linspace(0, 1, n)
    pts = [(1 - t) ** 3 * ctrl[0] + 3 * (1 - t) ** 2 * t * ctrl[1] + 3 * (1 - t) * t * t * ctrl[2] + t ** 3 * ctrl[3]
           for t in ts]
    tip = config.r_feature(0.14)
    rs = [max(tip, r0 * (1 - t) ** 1.4 + tip * t) for t in ts]
    for i in range(n - 1):
        ops.append(("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.12 if i else 0.35))
    if fork and length > 2.2:
        j = int(n * 0.55)
        fd = _n((pts[j + 1] - pts[j]) + side * (0.9 if wob < 0 else -0.9))
        lick(ops, pts[j], fd, length * 0.4, rs[j] * 0.9, rng, curl=curl, fork=False, n=6)


def build():
    return rustmodel.build("flameskull", INFO)  # dnd-models/src/models/flameskull.rs


def measure_height(m):
    """Top of the cranium above the base top (flames excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flameskull.py",
#  "items": [
#   {"id": "detail:flameskull", "name": "Flameskull", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["flames", "floating", "glowing eyes", "goblin", "open jaw", "skull"],
#     "gear": ["bones", "candles", "pedestal", "spellbook"],
#     "pose": ["swooping down on a fleeing goblin thief"],
#     "race": ["flameskull"],
#     "role": ["spellcaster"],
#     "weapons": ["fire ray"]}}
#  ]}
# ///
