"""Longhouse Chief (#1794), Medium human on a 25 mm base, a new NPC: he gives away a ring from his own arm.

He has broken it off and holds it up in the right hand, a twisted ring with an open gap, and grins with all his teeth; the
left hand rests on the hilt of his sword. Red beard with a silver bead, circlet, rings on both forearms, a tunic with
woven borders, leg wraps, a drinking horn at the right hip. The skin of a bear hangs from his shoulders to the ground, its
forepaws tied on his chest under a brooch. One boot is on the hearth stone. Behind him stand the end of the turf wall with
grass on top, a round shield leaning on it, and a post carved with interlace. The magpie on the post has its eye on the
ring. He belongs to the Turf Longhouse of the Arctic Village.

Engraved HP 9 (Noble): SRD 5.1 has no longhouse chief; the Noble covers those who "wield great authority and influence".

Conventions: millimeters, Z up. He faces -Y, turned 10 degrees to his right.
"""
from detailkit import rustmodel

META = {"name": "Longhouse Chief", "diam": 25.0, "size": "M", "height": 26.0, "color": (142, 104, 78)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "chief", "armor": "none",
        "weapons": ["sword"],
        "gear": ["arm rings", "drinking horn", "round shield", "circlet", "belt", "brooch"],
        "features": ["red beard", "bear cloak", "broken ring held out", "leg wraps", "carved post", "magpie", "turf wall",
                     "hearth stone"],
        "pose": "holding out a broken arm ring, a hand on his sword"}


def build():
    return rustmodel.build("longhouse_chief")  # dnd-models/src/models/longhouse_chief.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/longhouse_chief.py",
#  "items": [
#   {"id": "detail:longhouse_chief", "name": "Longhouse Chief", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["arctic"],
#     "features": ["bear cloak", "broken ring held out", "carved post", "hearth stone", "leg wraps", "magpie", "red beard", "turf wall"],
#     "gear": ["arm rings", "belt", "brooch", "circlet", "drinking horn", "round shield"],
#     "pose": ["holding out a broken arm ring, a hand on his sword"],
#     "race": ["human"],
#     "role": ["chief"],
#     "weapons": ["sword"]}}
#  ]}
# ///
