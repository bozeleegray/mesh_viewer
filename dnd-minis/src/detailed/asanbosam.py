"""Asanbosam, Medium, 25 mm base: the forest monster of Akan folklore in Ghana and Côte d'Ivoire, West Africa, also
called Sasabonsam: hairy, with bloodshot eyes, teeth of iron, long legs and feet that point both ways, it sits
on high branches and lets its legs dangle to catch hunters who walk below. Today they have caught only a gun and
a hat; the hunter's footprints lead away.

- Body on the posing kit with very long legs, a coat of tufts, long hair to the elbows and hooked toes at both
  ends of the feet.
- The flintlock hangs across the front hooks, the hat from one of the rear ones; a powder horn lies on the
  ground.

Base: a forest tree with a branch as a seat, a creeper, two lianas and grass.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Asanbosam", "diam": 25.0, "size": "M", "height": 36.0, "color": (92, 60, 46)}
TAGS = {"category": "monster",
        "race": "asanbosam",
        "creature_type": "monstrosity",
        "role": "tree-dwelling ambush predator",
        "weapons": ["iron teeth", "hooked feet"],
        "gear": ["flintlock", "hat"],
        "armor": "none",
        "features": ["long legs", "feet pointing both ways", "long hair", "iron teeth", "high branch", "powder horn", "footprints"],
        "pose": "seated on a high branch, legs dangling"}
INFO = {}


def build():
    return rustmodel.build("asanbosam", INFO)  # dnd-models/src/models/asanbosam.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/asanbosam.py",
#  "items": [
#   {"id": "detail:asanbosam", "name": "Asanbosam", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 36.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "jungle"],
#     "features": ["feet pointing both ways", "footprints", "high branch", "iron teeth", "long hair", "long legs", "powder horn"],
#     "gear": ["flintlock", "hat"],
#     "origin": ["african"],
#     "pose": ["seated on a high branch, legs dangling"],
#     "race": ["asanbosam"],
#     "role": ["tree-dwelling ambush predator"],
#     "weapons": ["hooked feet", "iron teeth"]}}
#  ]}
# ///
