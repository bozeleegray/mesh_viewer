"""Oni, Large, 50 mm base: an ogre-mage, a towering horned brute in lacquered lamellar armour, taking a
wide guard stance on a shrine's stone path, a great glaive held across the body in both fists, its face
twisted in a fanged scowl under a wild mane bound in a topknot.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) scaled to Large,
broad and muscular, bare-armed (biceps, triceps, forearms). Head: brows crushed down into a scowl, bulging glaring
eyes, a broad flat nose, a wide jaw with two lower tusks and fangs, two long curved horns, pointed ears, a corded
topknot and a mane of thick wild locks. Armour: a cuirass of crisp stepped plate rows (an offset of the torso)
laced with vertical cords, a skirt of six laced lamellar panels split at the front, sides and back, large sode of
stacked lames, a wide sash. Bracers, greaves, knee cops, sandals with straps. Naginata: a long haft with a binding,
a guard ring, a habaki collar and a crisp curved blade with a shinogi ridge and a back spike.

Base (flagstone): a shrine path with a tall carved stone lantern, moss between the stones and fallen leaves.

Engraved HP 110 (SRD 5.1 Oni).

Conventions: millimetres, Z up, the oni faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Oni", "diam": 50.0, "size": "L", "height": 50.0, "color": (120, 66, 70)}
TAGS = {"category": "monster", "race": "oni", "creature_type": "giant", "role": "spellcaster",
        "weapons": ["glaive", "claws"], "gear": ["glaive", "sash", "bracers", "greaves", "stone lantern"],
        "armor": "plate", "features": ["horns", "tusks", "fangs", "topknot", "mane"], "pose": "wide guard stance, glaive across"}
INFO = {}


def build():
    return rustmodel.build("oni", INFO)  # dnd-models/src/models/oni.rs


def measure_height(m):
    """Crown of the head above the base top (horns, topknot and glaive excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/oni.py",
#  "items": [
#   {"id": "detail:oni", "name": "Oni", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 110, "armor_class": 16, "challenge": 7.0, "stat_block": "Oni (SRD 5.1)", "engraved": "HP 110",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["giant"],
#     "damage": ["slashing"],
#     "environment": ["forest", "urban"],
#     "features": ["fangs", "horns", "mane", "topknot", "tusks"],
#     "gear": ["bracers", "glaive", "greaves", "sash", "stone lantern"],
#     "pose": ["wide guard stance, glaive across"],
#     "race": ["oni"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "glaive"]}}
#  ]}
# ///
