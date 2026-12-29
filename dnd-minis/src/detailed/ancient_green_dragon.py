"""Ancient Green Dragon, Gargantuan, 50 mm base: a green dragon crouching on the stump of a giant tree with all
four feet at its rim, the head thrust forward, the tail wound round the stump down to the ground, holes in its
wings and three arrows in its shoulder, with the horned and frilled head of the Young Green Dragon.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Green Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`). Gargantuan figures use the 50 mm base, as the
Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: the stump with furrowed bark, growth rings, roots, bracket fungi and ivy; ferns, toadstools, a bow and two
skulls.

Engraved HP 402 (SRD 5.2 Ancient Green Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ancient Green Dragon", "diam": 50.0, "size": "L", "height": 48.0, "color": (96, 122, 86)}
TAGS = {"category": "monster",
        "race": "ancient green dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["tree stump", "bow", "skulls"],
        "armor": "none",
        "features": ["horns", "frills", "open mouth", "scales", "wings", "claws", "tail", "spines",
                     "torn wings", "arrows", "bracket fungi", "ivy", "ferns", "toadstools"],
        "pose": "perched on a tree stump"}
INFO = {}


def build():
    return rustmodel.build("ancient_green_dragon", INFO)  # dnd-models/src/models/ancient_green_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ancient_green_dragon.py",
#  "items": [
#   {"id": "detail:ancient_green_dragon", "name": "Ancient Green Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "hp": 402, "armor_class": 21, "challenge": 22.0, "stat_block": "Ancient Green Dragon (SRD 5.2)", "engraved": "HP 402",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["poison", "slashing"],
#     "environment": ["forest"],
#     "features": ["arrows", "bracket fungi", "claws", "ferns", "frills", "horns", "ivy", "open mouth", "scales", "spines", "tail", "toadstools", "torn wings", "wings"],
#     "gear": ["bow", "skulls", "tree stump"],
#     "immunity": ["poison"],
#     "pose": ["perched on a tree stump"],
#     "race": ["ancient green dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///
