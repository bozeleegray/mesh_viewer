"""Glowcap Barkeep (#1841), Small goblin on a 25 mm base, a new NPC: on a keg beside a giant mushroom he fills a tankard
from the tap in its stalk, and grins at the next guest instead of at the foam.

What runs over trickles down the tankard and into the mouth of a cave snail that has reared up for it. The barkeep wears a
shirt with rolled sleeves, an open waistcoat, a bow tie, a short apron tied behind in a bow, trousers turned up below the
knee and no shoes; a bar cloth lies over his left shoulder, a ring hangs in his left ear, and the last of his hair is combed
over. The mallet that drove in the tap is in his raised right hand.
Base: cavern rock with a puddle under the tankard, the keg with a glowcap in relief on its front, the mushroom with a torn
skirt, a gilled cap and brackets, small glowcaps. He belongs to the Glowcap Tavern of the Underdark cavern city.

Engraved HP 4 (Commoner), the stand-in named in the issue: SRD 5.1 has no barkeep.

Conventions: millimeters, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Glowcap Barkeep", "diam": 25.0, "size": "S", "height": 19.8, "color": (122, 134, 104)}
TAGS = {"category": "npc", "race": "goblin", "creature_type": "humanoid", "role": "barkeep", "armor": "none",
        "weapons": ["none"],
        "gear": ["tankard", "tap mallet", "bar cloth", "keg", "apron"],
        "features": ["pointed ears", "long nose", "bow tie", "waistcoat", "earring", "giant mushroom", "tap", "foam", "snail",
                     "toadstools"],
        "pose": "filling a tankard on a keg"}
INFO = {}


def build():
    return rustmodel.build("glowcap_barkeep", INFO)  # dnd-models/src/models/glowcap_barkeep.rs


def measure_height(m):
    """Top of the head above the base top, the keg included (the mushroom is taller)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/glowcap_barkeep.py",
#  "items": [
#   {"id": "detail:glowcap_barkeep", "name": "Glowcap Barkeep", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 19.8, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["underdark", "urban"],
#     "features": ["bow tie", "earring", "foam", "giant mushroom", "long nose", "pointed ears", "snail", "tap", "toadstools", "waistcoat"],
#     "gear": ["apron", "bar cloth", "keg", "tankard", "tap mallet"],
#     "pose": ["filling a tankard on a keg"],
#     "race": ["goblin"],
#     "role": ["barkeep"]}}
#  ]}
# ///
