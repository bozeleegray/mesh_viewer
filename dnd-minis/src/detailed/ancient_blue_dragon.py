"""Ancient Blue Dragon, Gargantuan, 50 mm base: a blue dragon perched on a pillar of wind-worn sandstone with all
four feet at its rim, the head thrust forward, the tail wound round the pillar down to the ground, holes in its
wings, two arrows in its shoulder and the stump of a lance in its neck. A single great horn rises off its snout;
short ringed brow horns and webbed, frilled ears frame its roaring jaws.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Blue Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); the scenery uses `kits::dragon_lairs`. Gargantuan
figures use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows
upward.

Base: the pillar in hollowed layers with cords of glass where lightning ran down it; rippled sand with a
half-buried wagon wheel, a jar, skulls, bones and branching tubes of lightning glass.

Engraved HP 481 (SRD 5.2 Ancient Blue Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ancient Blue Dragon", "diam": 50.0, "size": "L", "height": 48.0, "color": (60, 96, 160)}
TAGS = {"category": "monster",
        "race": "ancient blue dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["sandstone pillar", "wagon wheel", "skulls", "amphora"],
        "armor": "none",
        "features": ["snout horn", "frilled ears", "open mouth", "scales", "wings", "claws", "tail", "spines", "torn wings", "arrows", "fulgurites"],
        "pose": "perched on a rock pillar"}
INFO = {}


def build():
    return rustmodel.build("ancient_blue_dragon", INFO)  # dnd-models/src/models/ancient_blue_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ancient_blue_dragon.py",
#  "items": [
#   {"id": "detail:ancient_blue_dragon", "name": "Ancient Blue Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "hp": 481, "armor_class": 22, "challenge": 23.0, "stat_block": "Ancient Blue Dragon (SRD 5.1)", "engraved": "HP 481",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["bludgeoning", "lightning", "piercing", "slashing"],
#     "environment": ["coast", "desert"],
#     "features": ["arrows", "claws", "frilled ears", "fulgurites", "open mouth", "scales", "snout horn", "spines", "tail", "torn wings", "wings"],
#     "gear": ["amphora", "sandstone pillar", "skulls", "wagon wheel"],
#     "immunity": ["lightning"],
#     "pose": ["perched on a rock pillar"],
#     "race": ["ancient blue dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///
