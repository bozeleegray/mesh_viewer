"""Adult Red Dragon, Huge, 50 mm base: a red dragon standing on all fours in the courtyard of a castle it has
taken, the neck in an S, wings raised, jaws wide open, the right forefoot on a fallen merlon. A crown of ringed
horns sweeps back over rows of small brow and cheek horns, with a crest of spikes along the skull.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Red Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); the scenery uses `kits::dragon_peaks`. Huge figures
use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: flagstones with blocks of the broken wall, three charred roof beams with flames, a heap of coins with a
crown, a goblet and a guard's sword standing in it, a helmet, a cleft shield, a skull and a broken spear.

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
        "gear": ["merlon", "burning beams", "coins", "crown", "goblet", "sword", "helmet", "shield", "skull"],
        "armor": "none",
        "features": ["horn crown", "cheek horns", "head spikes", "open mouth", "scales", "wings", "claws", "tail", "spines", "flames"],
        "pose": "standing, one forefoot on a merlon"}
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
#     "features": ["cheek horns", "claws", "flames", "head spikes", "horn crown", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["burning beams", "coins", "crown", "goblet", "helmet", "merlon", "shield", "skull", "sword"],
#     "immunity": ["fire"],
#     "pose": ["standing, one forefoot on a merlon"],
#     "race": ["adult red dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///
