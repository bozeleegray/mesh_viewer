"""Giant Weasel (#2138), Medium, 25 mm base: the weasel of the bestiaries, the one animal that can kill a cockatrice.
It arches over a young one that lies on its back, jaws closed on the throat, a forepaw on the breast, while the serpent
tail winds round its waist.

Weasel: long arched body on short legs, five clawed toes on each paw, a brushy tail curling up beside it; flat skull with
round ears, small eyes between lids, whiskers (resin). Coat of overlapping pointed locks laid on the skin: short on the
legs, longer over the loin and on the tail. Its other forepaw stands on a rock.

Cockatrice: rounded feathers on body and thighs, pointed hackles on the neck, comb, wattles and a hooked beak agape; one
leg claws at the weasel, the other kicks; one leathery wing beats behind it, the other is crushed on the ground. The
snake's tail has rows of scales and a barb.

Base (earth): rue, the herb that protects the weasel; a mouse the cockatrice has turned to stone, cracked and with an ear
broken off; lost feathers, stones and grass.

Engraved HP 9 (SRD 5.1 Giant Weasel).

Conventions: millimetres, Z up, the weasel faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Weasel", "diam": 25.0, "size": "M", "height": 11.4, "color": (150, 118, 88)}
TAGS = {"category": "monster", "race": "giant weasel", "creature_type": "beast", "role": "hunter",
        "weapons": ["bite"], "gear": ["cockatrice", "rue", "petrified mouse"], "armor": "none",
        "features": ["fur", "whiskers", "long tail", "claws"], "pose": "arched over a cockatrice, jaws on its throat"}
INFO = {}


def build():
    return rustmodel.build("giant_weasel", INFO)  # dnd-models/src/models/giant_weasel.rs


def measure_height(m):
    """Top of the arched back above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_weasel.py",
#  "items": [
#   {"id": "detail:giant_weasel", "name": "Giant Weasel", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 11.4, "hp": 9, "armor_class": 13, "challenge": 0.125, "stat_block": "Giant Weasel (SRD 5.1)", "engraved": "HP 9",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "forest", "grassland", "hills"],
#     "features": ["claws", "fur", "long tail", "whiskers"],
#     "gear": ["cockatrice", "petrified mouse", "rue"],
#     "pose": ["arched over a cockatrice, jaws on its throat"],
#     "race": ["giant weasel"],
#     "role": ["hunter"],
#     "weapons": ["bite"]}}
#  ]}
# ///
