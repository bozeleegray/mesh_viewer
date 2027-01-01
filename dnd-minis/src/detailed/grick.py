"""Grick, Medium, 25 mm base: a stone-skinned cave worm rearing out of its coil over the gear of its last
victim, four thorned tentacles spread like a grasping claw round a gaping, hooked beak.

Detail pass:
- Body: one seamless rubbery tube (`Worm`). The tail tip lies at the front right; the coil runs round the right
  flank, across the back and down the left, turns in to the middle and rises in a cocked S. Annuli waver round
  the body with breathing spacing, fading on a flattened crawling sole; stony plates sit sunk in the skin in a
  double row down the back, with smaller ones on the flanks.
- Head: a rolled collar fold, an eyeless head under lapped stony plates (grooved on resin), thick lips round a
  round mouth, and a two-part hooked beak gaping out of it.
- Tentacles: four, set in an X, each one tapering tube with a muscular swelling that curls out, forward and in;
  hooked thorns raked back down the inner face, three spines on the back and a barbed hook tip.
- Base (rocky): a stalagmite inside the coil, a dropped shortsword, a dented open helm, two bones and pebbles.

Engraved HP 27 (SRD 5.1 Grick).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

from detailkit import rustmodel

META = {"name": "Grick", "diam": 25.0, "size": "M", "height": 18.0, "color": (110, 112, 96)}
TAGS = {"category": "monster", "race": "grick", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["tentacles", "beak"], "gear": ["shortsword", "helm"], "armor": "none",
        "features": ["worm body", "tentacles", "beak", "segments", "stony plates", "stalagmite", "bones"],
        "pose": "reared out of its coil, tentacles spread to strike"}
INFO = {}


def build():
    return rustmodel.build("grick", INFO)  # dnd-models/src/models/grick.rs


def measure_height(m):
    """Top of the head plates above the base top (tentacles excluded)."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grick.py",
#  "items": [
#   {"id": "detail:grick", "name": "Grick", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "hp": 27, "armor_class": 14, "challenge": 2.0, "stat_block": "Grick (SRD 5.1)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["caves", "forest", "mountain", "plane-of-earth", "ruins", "sewer", "tomb", "underdark"],
#     "features": ["beak", "bones", "segments", "stalagmite", "stony plates", "tentacles", "worm body"],
#     "gear": ["helm", "shortsword"],
#     "pose": ["reared out of its coil, tentacles spread to strike"],
#     "race": ["grick"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["ambusher"],
#     "weapons": ["beak", "tentacles"]}}
#  ]}
# ///
