"""Bugbear Stalker (#1049), Medium, 25 mm base: a bugbear ambusher sneaking up on its victim, bent low, the long
left arm stretched out with the claws open to seize it, the morningstar held back out of sight in the right hand.

SRD 5.2 (Bugbear Stalker): Medium fey, HP 65, gear chain shirt, six javelins and a morningstar; Quick Grapple and
Abduct (it seizes a creature and carries it off at no cost in speed). The figure carries exactly that gear.

Built on the Bugbear's kit (`bugbear.py`): the bearish head, muscled arms, clawed feet, gripping hand, morningstar
and the strand fur, which here shows on the head, neck, forearms and legs. The open left hand is `ghoul._hand`.

Chain shirt: a separate shell over the trunk and upper arms with short sleeves and a skirt hanging in folds to
the upper thigh (`goblin_boss.MailSkirt`), covered in staggered rows of rings laid round the trunk and round each
sleeve. A shaggy ruff falls over its collar. A belt with an iron buckle gathers it at the waist.
Javelins: six in a hide quiver slung across the back, leaf-shaped heads up over the right shoulder, on a baldric
crossing the chest. Earth base: a boot lost by its last victim, and stones.

Engraved HP 65 (SRD 5.2 Bugbear Stalker).

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bugbear Stalker", "diam": 25.0, "size": "M", "height": 33.0, "color": (128, 104, 84)}
TAGS = {"category": "monster", "race": "bugbear", "creature_type": "fey", "role": "ambusher",
        "weapons": ["morningstar", "javelins"], "gear": ["quiver", "belt", "baldric"], "armor": "mail",
        "features": ["fangs", "claws", "fur", "hunched", "muscular", "long arms"], "pose": "stalking, reaching to grab"}
INFO = {}


def build():
    return rustmodel.build("bugbear_stalker", INFO)  # dnd-models/src/models/bugbear_stalker.rs


def measure_height(m):
    """Crown of the head (ears and javelins excluded) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bugbear_stalker.py",
#  "items": [
#   {"id": "detail:bugbear_stalker", "name": "Bugbear Stalker", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "hp": 65, "armor_class": 15, "challenge": 3.0, "stat_block": "Bugbear Stalker (SRD 5.2)", "engraved": "HP 65",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["fey"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "mountain", "swamp", "underdark"],
#     "features": ["claws", "fangs", "fur", "hunched", "long arms", "muscular"],
#     "gear": ["baldric", "belt", "quiver"],
#     "pose": ["stalking, reaching to grab"],
#     "race": ["bugbear"],
#     "role": ["ambusher"],
#     "weapons": ["javelins", "morningstar"]}}
#  ]}
# ///
