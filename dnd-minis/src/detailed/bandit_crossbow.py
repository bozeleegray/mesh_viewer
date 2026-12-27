"""Bandit (crossbow) (#57), Medium, 25 mm base: a bandit crossbowman taking aim, left foot forward, the
crossbow's butt braced in the right shoulder, the right hand on the wrist of the stock with a finger
by the trigger lever, the left hand under the fore-stock, and the head tilted onto the stock to sight
along the bolt.

Bandana knotted at the back of the head with two hanging tails; cloth mask over the nose and lower
face. Padded (quilted) jacket with vertical quilting channels on the body and skirt and ring-quilted
sleeves; belt with a buckle, a bolt quiver on the right hip and a pouch on the left; trousers; boots.
Crossbow: stock with a flared butt, bolt groove, nut and trigger lever; steel prod lashed to the
tiller; string drawn back to the nut; a bolt with a pointed head and fletching; a foot stirrup.

Conventions: millimetres, Z up, the bandit faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bandit (crossbow)", "diam": 25.0, "size": "M", "height": 31.0, "color": (146, 138, 120)}
TAGS = {"category": "monster", "race": "human", "creature_type": "humanoid", "role": "bandit",
        "weapons": ["crossbow"], "gear": ["quiver", "bolt", "pouch", "belt"], "armor": "padded",
        "features": ["bandana", "mask", "boots"], "pose": "aiming"}
INFO = {}


def build():
    return rustmodel.build("bandit_crossbow", INFO)  # dnd-models/src/models/bandit_crossbow.rs


def measure_height(m):
    """Crown of the skull above the base top (the bandana adds about 0.3 mm)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bandit_crossbow.py",
#  "items": [
#   {"id": "detail:bandit_crossbow", "name": "Bandit (crossbow)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/bandit_crossbow.jpg", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Bandit (SRD 5.1)", "engraved": "HP 11 (Bandit)",
#    "tags": {
#     "armor": ["padded"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "laboratory", "mountain", "ruins", "sewer", "swamp", "urban"],
#     "features": ["bandana", "boots", "mask"],
#     "gear": ["belt", "bolt", "pouch", "quiver"],
#     "pose": ["aiming"],
#     "race": ["human"],
#     "role": ["bandit"],
#     "weapons": ["crossbow"]}}
#  ]}
# ///
