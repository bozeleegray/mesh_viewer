"""Half-Red Dragon Veteran, Medium, 25 mm base: a battle-hardened warrior with a red dragon's blood, in
full plate, striding over scorched flagstones with a longsword raised high behind the right shoulder for
a cut and the left hand thrust forward wreathed in fire, swept-back horns rising from a scaled brow.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`, `boot_ops`).
Plate: a rounded breastplate with a central ridge, a fauld of three flared lames over the hips, domed
pauldrons with rolled rims, couters and poleyns, vambraces and greaves, gauntleted fists. Draconic
features: two ridged horns curving back from the brow, a crest of small spines down the back of the
skull, scale plates over the cheekbones and brow, a heavy jaw with fangs. Sword: an arming longsword
(`parts.sword_ops`). Fire: a lick of flame in the open left hand (`imp._flame_ops`).

Base (flagstone): scorch marks, two spent crossbow bolts and a cracked shield boss.

Engraved HP 65 (SRD 5.1 Half-Red Dragon Veteran).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Half-Red Dragon Veteran", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 70, 56)}
TAGS = {"category": "monster", "race": "half-dragon", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["longsword", "fire breath"], "gear": ["crossbow bolts"], "armor": "plate",
        "features": ["horns", "scales", "fangs", "head spines", "flames"], "pose": "striding, sword raised to cut"}
INFO = {}


def build():
    return rustmodel.build("half_red_dragon_veteran", INFO)  # dnd-models/src/models/half_red_dragon_veteran.rs


def measure_height(m):
    """Top of the head above the base top (sword and horns excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/half_red_dragon_veteran.py",
#  "items": [
#   {"id": "detail:half_red_dragon_veteran", "name": "Half-Red Dragon Veteran", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/half_red_dragon_veteran.jpg", "hp": 65, "armor_class": 18, "challenge": 5.0, "stat_block": "Half-Red Dragon Veteran (SRD 5.1)", "engraved": "HP 65",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "damage": ["fire", "piercing", "slashing"],
#     "environment": ["desert", "hills", "mountain", "plane-of-fire", "ruins", "urban"],
#     "features": ["fangs", "flames", "head spines", "horns", "scales"],
#     "gear": ["crossbow bolts"],
#     "pose": ["striding, sword raised to cut"],
#     "race": ["half-dragon"],
#     "resistance": ["fire"],
#     "role": ["warrior"],
#     "weapons": ["fire breath", "longsword"]}}
#  ]}
# ///
