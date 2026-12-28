"""Wagon Driver (#1851), Medium NPC, 25 mm base: a steppe woman standing on the front board of a tent wagon, leaning her
whole weight back against the reins of a team of oxen that is out of sight in front of her.

Her left boot is braced on the dash board, the right one stands back on the deck. Two reins run from each fist through
the iron rings on the dash board and down to the ring of the draught pole; the right fist also holds the stock of the ox whip, whose
lash curls out behind her.

Clothes: a wrap-over robe (`Robe`, an elliptical profile in a frame leaning back, its skirt hanging plumb) with a sash, a
felt cloak (`Cloak`, a folded shell) with a ram's-horn applique, turned-up boots, and a fur-brimmed pointed hat.

Base: plank deck, axle, one spoked wheel in its rut, the far side of the wagon riding up on a boulder, a kettle swinging from the
deck, grass and hoof prints.

Townsfolk NPC; the SRD has no wagon driver, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Wagon Driver", "diam": 25.0, "size": "M", "height": 34.0, "color": (158, 104, 74)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "wagon driver", "armor": "none",
        "weapons": ["whip"], "gear": ["reins", "water flask", "kettle"],
        "features": ["felt cloak", "fur-brimmed hat", "braids", "sash", "wagon board", "wagon wheel", "grass"],
        "pose": "leaning back on the reins, one boot braced on the wagon's dash board"}
INFO = {}


def build():
    return rustmodel.build("wagon_driver", INFO)  # dnd-models/src/models/wagon_driver.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wagon_driver.py",
#  "items": [
#   {"id": "detail:wagon_driver", "name": "Wagon Driver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/wagon_driver.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["braids", "felt cloak", "fur-brimmed hat", "grass", "sash", "wagon board", "wagon wheel"],
#     "gear": ["kettle", "reins", "water flask"],
#     "pose": ["leaning back on the reins, one boot braced on the wagon's dash board"],
#     "race": ["human"],
#     "role": ["wagon driver"],
#     "weapons": ["whip"]}}
#  ]}
# ///
