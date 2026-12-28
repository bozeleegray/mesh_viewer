"""Alchemist (#1727), Small NPC, 25 mm base: a gnome holding a flask at the end of her tongs as it boils over.

She leans away from it on a bent left leg, the right one stretched out toward the flask, her face turned aside behind her
goggles, yelling, the free hand thrown up. The blast has blown her singed hair back; one tuft still smokes.

Clothes: a scorched coat (`Coat`, an elliptical profile swept up a leaning centre line) with a ragged, burnt hem, a vial
bandolier across the chest, long rubber gloves, boots.

Base: cracked tiles, the burner stand the flask was lifted from, the foam running down into a spill that has eaten into the
floor, a broken flask with its shards, and a stack of books with a mortar on top.

Townsfolk NPC; the SRD has no alchemist, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Alchemist", "diam": 25.0, "size": "S", "height": 20.0, "color": (108, 150, 120)}
TAGS = {"category": "npc", "race": "gnome", "creature_type": "humanoid", "role": "alchemist",
        "weapons": ["none"], "gear": ["flask", "tongs", "vial bandolier", "goggles", "burner stand", "mortar", "books"], "armor": "none",
        "features": ["singed hair", "long gloves", "scorched coat", "boiling foam", "broken glass", "cracked tiles"],
        "pose": "leaning away from a flask boiling over in her tongs, face turned aside"}
INFO = {}


def build():
    return rustmodel.build("alchemist", INFO)  # dnd-models/src/models/alchemist.rs


def measure_height(m):
    """Top of the hair above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/alchemist.py",
#  "items": [
#   {"id": "detail:alchemist", "name": "Alchemist", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/alchemist.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["boiling foam", "broken glass", "cracked tiles", "long gloves", "scorched coat", "singed hair"],
#     "gear": ["books", "burner stand", "flask", "goggles", "mortar", "tongs", "vial bandolier"],
#     "pose": ["leaning away from a flask boiling over in her tongs, face turned aside"],
#     "race": ["gnome"],
#     "role": ["alchemist"]}}
#  ]}
# ///
