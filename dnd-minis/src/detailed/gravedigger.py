"""Gravedigger (#2667), Medium NPC, 25 mm base: a stooped old sexton halted beside a fresh grave at night,
his right hand on a spade driven into the turned earth, his left holding up a lit lantern, his head turned
to look along its light.

Coat: one heavy-cloth surface (`Coat`), an elliptical profile swept up a stooped centre line, with irregular
folds below the belt, a lapped, buttoned front that parts over the thighs, and a patch. Turned-back cuffs over
bare forearms, breeches, turned-down boots. A coil of coffin rope is slung from the right shoulder to the left
hip; a ring of keys hangs from the belt. Head: a bearded, aged face under a slouch hat, a scarf at the neck.

Base (packed earth): the mound with clods, a leaning headstone with a raven on it, a skull and a long bone.

Townsfolk NPC; the SRD has no gravedigger, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Gravedigger", "diam": 25.0, "size": "M", "height": 28.5, "color": (116, 110, 98)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "commoner",
        "weapons": ["spade"], "gear": ["lantern", "rope", "keys"], "armor": "none",
        "features": ["slouch hat", "beard", "patched coat", "scarf", "headstone", "raven"],
        "pose": "standing stooped, holding up a lantern"}
INFO = {}


def build():
    return rustmodel.build("gravedigger", INFO)  # dnd-models/src/models/gravedigger.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gravedigger.py",
#  "items": [
#   {"id": "detail:gravedigger", "name": "Gravedigger", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.5, "preview": "dnd-minis/previews/detail/gravedigger.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["tomb", "urban"],
#     "features": ["beard", "headstone", "patched coat", "raven", "scarf", "slouch hat"],
#     "gear": ["keys", "lantern", "rope"],
#     "pose": ["standing stooped, holding up a lantern"],
#     "race": ["human"],
#     "role": ["commoner"],
#     "weapons": ["spade"]}}
#  ]}
# ///
