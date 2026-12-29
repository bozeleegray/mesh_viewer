"""Palisade Sentry (#1804), Medium half-orc on a 25 mm base, a new NPC: he hits his neck, eyes shut. The mosquito sits
on his helmet by then, and in the pool before the stakes something has opened its eyes.

- Sentry: spear in the right hand, the left one flat on the neck, elbow high; coat stuffed with reeds and tied down with
  cords, helmet too small, tusks, horn on a strap.
- Mosquito: as large as his ear, on the top of the helmet.
- Base: four sharpened stakes lashed to rails, two short ones that point outward, the wicker shield, a warning post with
  a skull, mud, a crocodile's eyes and nostrils in the pool.

He belongs to the Spiked Palisade Gate (`village:swamp_palisade_gate`). Engraved HP 11 (Guard), the stand-in named in
the issue: SRD 5.1 says that guards "include members of a city watch, sentries in a citadel or fortified town".

Conventions: millimeters, Z up, the base faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Palisade Sentry", "diam": 25.0, "size": "M", "height": 24.8, "color": (104, 118, 78)}
TAGS = {"category": "npc", "race": "half-orc", "creature_type": "humanoid", "role": "guard", "armor": "padded",
        "weapons": ["spear"], "gear": ["wicker shield", "horn", "small helmet"], "features": ["sharpened stakes",
        "skull post", "mosquito", "crocodile", "mud", "tusks"], "pose":
        "slapping the neck with one hand, spear in the other"}
INFO = {}


def build():
    return rustmodel.build("palisade_sentry", INFO)  # dnd-models/src/models/palisade_sentry.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/palisade_sentry.py",
#  "items": [
#   {"id": "detail:palisade_sentry", "name": "Palisade Sentry", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.8, "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["padded"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["swamp"],
#     "features": ["crocodile", "mosquito", "mud", "sharpened stakes", "skull post", "tusks"],
#     "gear": ["horn", "small helmet", "wicker shield"],
#     "pose": ["slapping the neck with one hand, spear in the other"],
#     "race": ["half-orc"],
#     "role": ["guard"],
#     "weapons": ["spear"]}}
#  ]}
# ///
