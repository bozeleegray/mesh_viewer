"""Bandit Captain (#58), Medium, 25 mm base: the bandit leader in a swaggering stance, weight on the
right leg, the left boot planted on a strongbox, chest out and chin up, a scimitar resting on the
right shoulder and a parrying dagger held low and forward in the left hand.

Three-cornered hat (brim turned up on three sides) with a hat band and an ostrich plume tucked in at
the left, its tip curling down behind; a scar from the brow across the left eye to the cheek; moustache and short beard; hair gathered
in a queue at the nape. Long coat with a turned-down collar, wide lapels, buttons along both front
edges, a split back vent and deep turned-back cuffs with buttons; under it, banded leather armour
with stitched plates; a wide sash and a belt with a large buckle; a baldric to an empty scabbard on
the left hip; trousers; turned-down boots. The strongbox has a domed lid, iron bands and a lock plate.

Conventions: millimetres, Z up, the captain faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Bandit Captain", "diam": 25.0, "size": "M", "height": 31.0, "color": (140, 130, 116)}
TAGS = {"category": "monster", "race": "human", "creature_type": "humanoid", "role": "bandit captain",
        "weapons": ["scimitar", "dagger"], "gear": ["strongbox", "baldric", "scabbard", "sash", "belt"],
        "armor": "leather", "features": ["hat", "moustache", "beard", "scar", "coat", "boots"], "pose": "swaggering"}
INFO = {}


def build():
    return rustmodel.build("bandit_captain", INFO)  # dnd-models/src/models/bandit_captain.rs


def measure_height(m):
    """Crown of the skull above the base top (the hat and plume rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bandit_captain.py",
#  "items": [
#   {"id": "detail:bandit_captain", "name": "Bandit Captain", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/bandit_captain.jpg", "hp": 65, "armor_class": 15, "challenge": 2.0, "stat_block": "Bandit Captain (SRD 5.1)", "engraved": "HP 65",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "laboratory", "mountain", "ruins", "sewer", "swamp", "urban"],
#     "features": ["beard", "boots", "coat", "hat", "moustache", "scar"],
#     "gear": ["baldric", "belt", "sash", "scabbard", "strongbox"],
#     "pose": ["swaggering"],
#     "race": ["human"],
#     "role": ["bandit captain"],
#     "weapons": ["dagger", "scimitar"]}}
#  ]}
# ///
