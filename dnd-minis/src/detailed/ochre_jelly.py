"""Ochre Jelly, Large, 50 mm base: a yellow-brown amoeboid jelly pouring down a flight of worn dungeon stairs and
splitting in two as it comes, the way a blow divides it: two rearing masses, still joined by a waist of
stretched jelly and a few strings that have not yet snapped.

Detail pass:
- Body: two smooth, heavy lobes with sagging folds that run downhill and a thick rounded lip where the jelly
  meets the stone (it was a lumpy crust). Fingers of jelly spill over the step edges.
- Division: the lobes pull apart over a narrow waist, with strings of slime slung across the gap.
- Pseudopods: each lobe rears one, thick at the root and swollen at the tip, with slime hanging from it.
- Victims: a skull and rib cage sinking into the lower lobe with one arm still reaching out, a round shield
  half swallowed by the upper lobe, and a sword standing in the waist.
- Stairs: laid stone blocks with joints, rounded, chipped nosings and hollowed treads (they were plain slabs).

Base (flagstone): the landing at the foot of the stairs, with a dropped lantern and slime trailing from it.

Engraved HP 45 (SRD 5.1 Ochre Jelly).

Conventions: millimetres, Z up, the stairs descend toward -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ochre Jelly", "diam": 50.0, "size": "L", "height": 14.0, "color": (196, 150, 70)}
TAGS = {"category": "monster", "race": "ochre jelly", "creature_type": "ooze", "role": "lurker",
        "weapons": ["pseudopod", "acid"], "gear": ["dissolved shield", "sword", "bones", "lantern"], "armor": "none",
        "features": ["amoeboid", "splitting", "pseudopods", "drips", "blisters"], "pose": "flowing down stairs, dividing"}
INFO = {}


def build():
    return rustmodel.build("ochre_jelly", INFO)  # dnd-models/src/models/ochre_jelly.rs


def measure_height(m):
    """Top of the lower lobe above the base top (pseudopods excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ochre_jelly.py",
#  "items": [
#   {"id": "detail:ochre_jelly", "name": "Ochre Jelly", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/ochre_jelly.jpg", "hp": 45, "armor_class": 8, "challenge": 2.0, "stat_block": "Ochre Jelly (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid", "bludgeoning"],
#     "environment": ["caves", "ruins", "sewer", "underdark", "water"],
#     "features": ["amoeboid", "blisters", "drips", "pseudopods", "splitting"],
#     "gear": ["bones", "dissolved shield", "lantern", "sword"],
#     "immunity": ["lightning", "slashing"],
#     "pose": ["flowing down stairs, dividing"],
#     "race": ["ochre jelly"],
#     "resistance": ["acid"],
#     "role": ["lurker"],
#     "weapons": ["acid", "pseudopod"]}}
#  ]}
# ///
