"""Bearded Devil, Medium, 25 mm base: a lean fiend of the Hells' shock troops striding forward with a
saw-toothed glaive levelled at chest height in both clawed hands, its beard of writhing, barbed tentacles
squirming from its chin, its tail lashing behind.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), sinewy, with pectorals,
abdominal blocks, lats, quads and calves, a scaly hide of cellular scales (resin) and three-clawed feet. Head:
a narrow devil's face with deep-set eyes under a scowl, a hooked nose, a grin of long needle teeth, swept-back
horns, pointed ears; the beard is a dense mass of fifteen writhing tentacles curling at the tips, barbed along
the outside and suckered inside (resin). A row of short spines down the back. Tail: long and whipping, ringed
with barbs, ending in an arrow-headed barb. Glaive: a short haft with a binding and a flat, crisp-edged blade
with a mid-rib and big saw teeth on its back.

Base (rocky): hellstone with branching molten fissures, brimstone lumps and a jet of flame from a crack.

Engraved HP 52 (SRD 5.1 Bearded Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bearded Devil", "diam": 25.0, "size": "M", "height": 25.0, "color": (140, 70, 54)}
TAGS = {"category": "monster", "race": "bearded devil", "creature_type": "fiend", "role": "soldier",
        "weapons": ["glaive", "beard", "claws"], "gear": ["glaive"], "armor": "none",
        "features": ["tentacle beard", "horns", "barbed tail", "needle teeth", "spines"], "pose": "striding, glaive levelled"}
INFO = {}


def build():
    return rustmodel.build("bearded_devil", INFO)  # dnd-models/src/models/bearded_devil.rs


def measure_height(m):
    """Crown of the head above the base top (horns and glaive excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bearded_devil.py",
#  "items": [
#   {"id": "detail:bearded_devil", "name": "Bearded Devil", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/bearded_devil.jpg", "hp": 52, "armor_class": 13, "challenge": 3.0, "stat_block": "Bearded Devil (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["nine-hells"],
#     "features": ["barbed tail", "horns", "needle teeth", "spines", "tentacle beard"],
#     "gear": ["glaive"],
#     "immunity": ["fire", "poison"],
#     "pose": ["striding, glaive levelled"],
#     "race": ["bearded devil"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["soldier"],
#     "weapons": ["beard", "claws", "glaive"]}}
#  ]}
# ///
