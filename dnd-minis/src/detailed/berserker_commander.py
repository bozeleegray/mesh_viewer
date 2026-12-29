"""Berserker Commander (#1047), Medium, 25 mm base: she gives the sign for the charge.

One boot on a boulder, the greataxe thrown up in the right fist, she blows a war horn. Five javelins stand in the quiver on her back, the
sixth marks how far the enemy got. The marmot whose boulder it is covers its ears.

Puffed cheeks with war paint, a circlet with a spike, two long plaits, a wolf pelt pinned on the breast, a leather cuirass, a kilt of
fur strips, bracers, corded boots. The axe has two blades with a zigzag of thunder cut into them. Heath base with stones and grass.

Size, hit points 136, armor class 16 and challenge 8 from the Monster Manual (2024), as listed on aidedd.org and Roll20; no such
stat block in SRD 5.1 or 5.2. Greataxe and six javelins are the gear in the stat block; the horn stands for its Frenzied Rush, which sets the allies moving.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Berserker Commander", "diam": 25.0, "size": "M", "height": 30.5, "color": (150, 116, 88)}
TAGS = {"category": "npc",
        "race": "human",
        "creature_type": "humanoid",
        "role": "berserker chief",
        "weapons": ["greataxe", "javelins"],
        "gear": ["war horn", "wolf pelt", "cuirass", "quiver", "fur kilt", "circlet", "arm rings", "bracers"],
        "armor": "hide",
        "features": ["plaits", "war paint", "puffed cheeks", "marmot"],
        "pose": "one boot on a boulder, greataxe thrown up, blowing a war horn"}
INFO = {}


def build():
    return rustmodel.build("berserker_commander", INFO)  # dnd-models/src/models/berserker_commander.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/berserker_commander.py",
#  "items": [
#   {"id": "detail:berserker_commander", "name": "Berserker Commander", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 30.5, "hp": 136, "armor_class": 16, "challenge": 8.0, "stat_block": "Berserker Commander (Monster Manual 2024)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing", "thunder"],
#     "environment": ["arctic", "forest", "mountain"],
#     "features": ["marmot", "plaits", "puffed cheeks", "war paint"],
#     "gear": ["arm rings", "bracers", "circlet", "cuirass", "fur kilt", "quiver", "war horn", "wolf pelt"],
#     "pose": ["one boot on a boulder, greataxe thrown up, blowing a war horn"],
#     "race": ["human"],
#     "role": ["berserker chief"],
#     "weapons": ["greataxe", "javelins"]}}
#  ]}
# ///
