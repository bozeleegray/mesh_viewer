"""Myconid Adult (#1068), Medium, 25 mm base: a mushroom folk gardener that has heard strangers in the cave. It has
stepped in front of its sprout and holds up an open palm; heavy pacifying spores pour out of the palm, down to the rock
and over the torch that one of the intruders dropped.

- Cap: a tall, bell-shaped cap with a drooping tip, thrown back off the face, with a wavy inrolled rim, scabs and deep
  radial gills beneath. (The Sovereign has a broad, flat one.)
- Body: a pear-shaped stalk with sinuous fibres, split into two stout legs with root toes; a torn veil as a collar and
  bracket fungi up the back.
- Face: round, wide-set eyes under heavy lids drawn together, a small turned-down mouth, no nose.
- Arms: the left one thrust out, palm forward, three fingers and a thumb spread; the right one down and back, its hand on
  the sprout's cap.
- Sprout: pot-bellied and wide-eyed, clinging to the leg with both hands.
- Ground: cave rock, the spore cloud, the smothered torch, toadstools and puffballs.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np
from scipy.ndimage import map_coordinates

from detailkit import rustmodel

META = {"name": "Myconid Adult", "diam": 25.0, "size": "M", "height": 33.0, "color": (150, 168, 178)}
TAGS = {"category": "monster", "race": "myconid", "creature_type": "plant", "role": "circle guardian",
        "weapons": ["spores"], "gear": [], "armor": "none",
        "features": ["fungus", "mushroom cap", "gills", "torn veil", "bracket fungi", "spore cloud", "sprout",
                     "toadstools", "dropped torch"],
        "pose": "stepping in front of a sprout, left palm thrust out pouring spores, right hand on the sprout's cap"}
INFO = {}


def _poly_table(poly, lo, hi, h=0.05):
    """Signed distance to a closed polygon in the (r, w) half plane, as an interpolating function."""
    P = np.asarray(poly, float)
    r, w = np.meshgrid(np.arange(lo[0], hi[0], h), np.arange(lo[1], hi[1], h), indexing="ij")
    d, inside = np.full(r.shape, 1e9), np.zeros(r.shape, bool)
    for a, b in zip(P, np.roll(P, -1, 0)):
        e = b - a
        t = np.clip(((r - a[0]) * e[0] + (w - a[1]) * e[1]) / (e @ e + 1e-12), 0, 1)
        d = np.minimum(d, np.hypot(r - a[0] - t * e[0], w - a[1] - t * e[1]))
        if a[1] != b[1]:
            inside ^= ((a[1] > w) != (b[1] > w)) & (r < e[0] * (w - a[1]) / (b[1] - a[1]) + a[0])
    d = np.where(inside, -d, d).astype(np.float32)
    return lambda R, W: map_coordinates(d, [(R - lo[0]) / h, (W - lo[1]) / h], order=1, mode="nearest")


def build():
    return rustmodel.build("myconid_adult", INFO)  # dnd-models/src/models/myconid_adult.rs


def measure_height(m):
    """Tip of the cap above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/myconid_adult.py",
#  "items": [
#   {"id": "detail:myconid_adult", "name": "Myconid Adult", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["caves", "underdark"],
#     "features": ["bracket fungi", "dropped torch", "fungus", "gills", "mushroom cap", "spore cloud", "sprout", "toadstools", "torn veil"],
#     "pose": ["stepping in front of a sprout, left palm thrust out pouring spores, right hand on the sprout's cap"],
#     "race": ["myconid"],
#     "role": ["circle guardian"],
#     "theme": ["mushroom"],
#     "weapons": ["spores"]}}
#  ]}
# ///
