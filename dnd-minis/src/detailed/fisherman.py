"""Fisherman, Medium NPC, 25 mm base: a weathered old fisherman standing on a harbour dock, his right hand on
a boat hook planted beside him, his left holding up the morning's catch by the gills, a clay pipe in the
corner of his mouth.

Coat: one heavy oilskin surface (`Smock`), an elliptical profile swept up a nearly upright centre line, with
stiff, broad folds below the belt, a lapped, toggled front that parts over the thighs, and turned-back
cuffs over bare forearms. Thigh-high sea boots with rolled tops. A coil of line is slung from the right
shoulder to the left hip; a gutting knife in a sheath hangs at the right hip. Head: a bearded, weathered face
under a sou'wester (a round crown, a short brim at the front and a long one sloping down over the neck), a
knitted scarf at the neck and a short clay pipe.

Boat hook: an ash pole with a ferrule, a socket, a forward hook and a straight spike.
Catch: a fish held head-up, its gill cover under his fingers: a deep, flank-flattened body with a lateral
line and scale rows, a dorsal fin, pectoral and pelvic fins, and a forked tail.

Base (dock): weathered planks with grain, gaps and nail heads, a mooring bollard wrapped with rope and topped
by a gull, a lidded wicker creel with two tails sticking out of it, and a flat coil of line.

Townsfolk NPC; the SRD has no fisherman, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Fisherman", "diam": 25.0, "size": "M", "height": 29.0, "color": (104, 112, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "fisherman",
        "weapons": ["boat hook", "knife"], "gear": ["fish", "rope", "pipe", "creel"], "armor": "none",
        "features": ["sou'wester", "beard", "oilskin coat", "sea boots", "scarf", "dock", "bollard", "gull"],
        "pose": "standing, holding up a fish"}
INFO = {}


def build():
    return rustmodel.build("fisherman", INFO)  # dnd-models/src/models/fisherman.rs


def measure_height(m):
    """Top of the sou'wester above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fisherman.py",
#  "items": [
#   {"id": "detail:fisherman", "name": "Fisherman", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/fisherman.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "urban", "water"],
#     "features": ["beard", "bollard", "dock", "gull", "oilskin coat", "scarf", "sea boots", "sou'wester"],
#     "gear": ["creel", "fish", "pipe", "rope"],
#     "pose": ["standing, holding up a fish"],
#     "race": ["human"],
#     "role": ["fisherman"],
#     "weapons": ["boat hook", "knife"]}}
#  ]}
# ///
