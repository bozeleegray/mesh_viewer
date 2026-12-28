"""Homunculus, Tiny, 25 mm base: an alchemist's little winged construct, shaped from clay and blood,
crouched on a stack of two old tomes on its maker's workbench, clutching a stoppered vial.

Built from the Imp's anatomy (wiry body, swept limb sections, clawed hands and feet, bat wings with a
hand-bone frame and scalloped membranes), reworked for a made thing: no horns and no tail, a bald, lumpy
clay skull with a thumb-pressed seam over the crown, a lipless grin with needle fangs (its poisonous
bite), and a ridge of stitched seams along the spine. The left hand holds up a stoppered glass vial; the
right forearm rests across the knee. Clay skin: a coarser, lumpy finish than the imp's leathery hide.

Base (rocky): the two stacked books, a candle stub in a dish, a round-bellied alchemist's flask with a
long neck, a small mortar and pestle, and pebbles.

Engraved HP 5 (SRD 5.1 Homunculus).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Homunculus", "diam": 25.0, "size": "S", "height": 18.0, "color": (150, 128, 104)}
TAGS = {"category": "monster", "race": "homunculus", "creature_type": "construct", "role": "familiar",
        "weapons": [], "gear": ["vial", "books", "candle", "flask", "mortar and pestle"], "armor": "none",
        "features": ["pointed ears", "fangs", "wings", "claws", "digitigrade", "clay skin", "seams"], "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("homunculus", INFO)  # dnd-models/src/models/homunculus.rs


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/homunculus.py",
#  "items": [
#   {"id": "detail:homunculus", "name": "Homunculus", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/homunculus.jpg", "hp": 5, "armor_class": 13, "challenge": 0.0, "stat_block": "Homunculus (SRD 5.1)", "engraved": "HP 5",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["piercing"],
#     "environment": ["laboratory"],
#     "features": ["claws", "clay skin", "digitigrade", "fangs", "pointed ears", "seams", "wings"],
#     "gear": ["books", "candle", "flask", "mortar and pestle", "vial"],
#     "immunity": ["poison"],
#     "origin": ["germanic"],
#     "pose": ["crouching"],
#     "race": ["homunculus"],
#     "role": ["familiar"]}}
#  ]}
# ///
