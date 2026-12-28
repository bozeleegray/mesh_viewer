"""Rice Farmer (#1814), Medium NPC, 25 mm base: an old woman straightening a sore back in the paddy, and the frog on her hat.

She stands shin-deep between the rows, belly pushed forward, one fist in the small of her back and a bundle of seedlings in the
other hand. A frog has climbed onto her hat and leans over the brim to look her in the face.

Clothes: a short work robe (`Robe`, an elliptical profile swept up a centre line that bends backwards), sash, a straw rain
cape in two tiers (`Cape`, short enough to leave the fist in view), kerchief and a conical hat (`hat`).

Base: flooded paddy with rows of seedlings and ripples; at the back the mud ridge, with her sandals and the seedling basket.

Townsfolk NPC; the SRD has no rice farmer, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Rice Farmer", "diam": 25.0, "size": "M", "height": 25.0, "color": (150, 160, 96)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "rice farmer", "armor": "none",
        "weapons": ["sickle"], "gear": ["rice seedlings", "seedling basket", "straw sandals"],
        "features": ["conical hat", "straw rain cape", "kerchief", "frog", "rice paddy", "mud ridge", "wrinkles"],
        "pose": "straightening a sore back, fist behind her, seedlings in the other hand, a frog on her hat"}
INFO = {}


def build():
    return rustmodel.build("rice_farmer", INFO)  # dnd-models/src/models/rice_farmer.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rice_farmer.py",
#  "items": [
#   {"id": "detail:rice_farmer", "name": "Rice Farmer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/rice_farmer.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["conical hat", "frog", "kerchief", "mud ridge", "rice paddy", "straw rain cape", "wrinkles"],
#     "gear": ["rice seedlings", "seedling basket", "straw sandals"],
#     "pose": ["straightening a sore back, fist behind her, seedlings in the other hand, a frog on her hat"],
#     "race": ["human"],
#     "role": ["rice farmer"],
#     "weapons": ["sickle"]}}
#  ]}
# ///
