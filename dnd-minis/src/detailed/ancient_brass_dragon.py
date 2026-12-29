"""Ancient Brass Dragon, Gargantuan, 50 mm base: a brass dragon perched on the stump of a mud-brick tower beside a
caravan route with all four feet at its rim, the head bent down to its guests, the tail wound round the tower
down to the ground, a chain with medallions round its neck. A broad, blade-like head plate flares back from its
brow, with swept horns beneath it and a ridge of fins along its chin.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Brass Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); the scenery uses `kits::dragon_lairs`. Gargantuan
figures use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows
upward.

Base: the tower with a band of lozenges and a pointed doorway; rippled sand with a campfire, a coffee pot and
two cups, two cushions, three rolled carpets and two jars.

Engraved HP 332 (SRD 5.2 Ancient Brass Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ancient Brass Dragon", "diam": 50.0, "size": "L", "height": 48.0, "color": (196, 150, 70)}
TAGS = {"category": "monster",
        "race": "ancient brass dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["tower", "campfire", "coffee pot", "cushions", "carpets", "amphorae", "medallion chain"],
        "armor": "none",
        "features": ["head plate", "chin ridge", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "perched on a broken tower"}
INFO = {}


def build():
    return rustmodel.build("ancient_brass_dragon", INFO)  # dnd-models/src/models/ancient_brass_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ancient_brass_dragon.py",
#  "items": [
#   {"id": "detail:ancient_brass_dragon", "name": "Ancient Brass Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "hp": 332, "armor_class": 20, "challenge": 20.0, "stat_block": "Ancient Brass Dragon (SRD 5.2)", "engraved": "HP 332",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["fire", "slashing"],
#     "environment": ["any"],
#     "features": ["chin ridge", "claws", "head plate", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["amphorae", "campfire", "carpets", "coffee pot", "cushions", "medallion chain", "tower"],
#     "immunity": ["fire"],
#     "pose": ["perched on a broken tower"],
#     "race": ["ancient brass dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///
