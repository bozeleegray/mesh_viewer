"""Adult Blue Dragon, Huge, 50 mm base: a blue dragon standing on all fours in the desert, the neck in an S, wings
raised, the right forefoot on the stump of a carved obelisk whose top lies half sunk in the sand before it. A
single great horn rises off its snout; short ringed brow horns and webbed, frilled ears frame its roaring jaws.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Blue Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); the scenery uses `kits::dragon_lairs`. Huge figures
use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: rippled sand with the fallen point of the obelisk, branching tubes of glass where lightning struck, the
ribs of a pack animal, skulls and a jar.

Engraved HP 212 (SRD 5.2 Adult Blue Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adult Blue Dragon", "diam": 50.0, "size": "L", "height": 33.0, "color": (60, 96, 160)}
TAGS = {"category": "monster",
        "race": "adult blue dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["obelisk", "skulls", "amphora"],
        "armor": "none",
        "features": ["snout horn", "frilled ears", "open mouth", "scales", "wings", "claws", "tail", "spines", "fulgurites"],
        "pose": "standing, one forefoot on an obelisk stump"}
INFO = {}


def build():
    return rustmodel.build("adult_blue_dragon", INFO)  # dnd-models/src/models/adult_blue_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adult_blue_dragon.py",
#  "items": [
#   {"id": "detail:adult_blue_dragon", "name": "Adult Blue Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "hp": 212, "armor_class": 19, "challenge": 16.0, "stat_block": "Adult Blue Dragon (SRD 5.2)", "engraved": "HP 212",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["lightning", "slashing"],
#     "environment": ["coast", "desert"],
#     "features": ["claws", "frilled ears", "fulgurites", "open mouth", "scales", "snout horn", "spines", "tail", "wings"],
#     "gear": ["amphora", "obelisk", "skulls"],
#     "immunity": ["lightning"],
#     "pose": ["standing, one forefoot on an obelisk stump"],
#     "race": ["adult blue dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///
