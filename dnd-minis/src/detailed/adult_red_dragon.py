"""Adult Red Dragon, Huge, 50 mm base: a red dragon standing on all fours in the castle it has burned down, the
neck in an S, wings raised, the right forefoot on what is left of the parapet. Two long, ringed horns sweep back
over rows of small brow and cheek horns, with a crest of spikes along the skull.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Red Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); much of the scenery is in `kits::dragon_lairs`.
Huge figures use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and
grows upward.

Base: flagstones with a heap of coins, a goblet, a crown and a sword stuck in the heap, a shield leaning on the
wall, skulls and fallen blocks, and charred beams still on fire behind the dragon.

Engraved HP 256 (SRD 5.2 Adult Red Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adult Red Dragon", "diam": 50.0, "size": "L", "height": 33.0, "color": (150, 52, 40)}
TAGS = {"category": "monster",
        "race": "adult red dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["parapet", "coins", "crown", "goblet", "sword", "shield", "burning beams", "skulls"],
        "armor": "none",
        "features": ["horn crown", "cheek horns", "head spikes", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "standing, one forefoot on a parapet"}
INFO = {}


def build():
    return rustmodel.build("adult_red_dragon", INFO)  # dnd-models/src/models/adult_red_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adult_red_dragon.py",
#  "items": [
#   {"id": "detail:adult_red_dragon", "name": "Adult Red Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "hp": 256, "armor_class": 19, "challenge": 17.0, "stat_block": "Adult Red Dragon (SRD 5.1)", "engraved": "HP 256",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["bludgeoning", "fire", "piercing", "slashing"],
#     "environment": ["hills", "mountain"],
#     "features": ["cheek horns", "claws", "head spikes", "horn crown", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["burning beams", "coins", "crown", "goblet", "parapet", "shield", "skulls", "sword"],
#     "immunity": ["fire"],
#     "pose": ["standing, one forefoot on a parapet"],
#     "race": ["adult red dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///
