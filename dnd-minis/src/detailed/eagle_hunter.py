"""Eagle Hunter (#1845), Medium NPC, 25 mm base: an old steppe hunter launching a golden eagle from the fist.

He has run up on a rock, left boot on top, and throws the right arm up and forward; the eagle is just going, still gripping the
glove, wings half open and raised, screaming. In his left hand, swung back, is the hood he has just pulled off its head.

Hunter: `Coat` is one distance function in the torso frame, from the collar to the flared hem, with the diamond quilting in it.
Fur (hat, collar, cuffs, hem) is a coat of short tufts laid along the surface (`fur`). Eagle: built in its own frame `E` with
the feathers of the Thunderbird kit.

Base: rocky grass, a block perch bound with leather, a fox pelt thrown over a low rock.

Townsfolk NPC; the SRD has no eagle hunter, so the base carries the Scout stand-in (HP 16).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Eagle Hunter", "diam": 25.0, "size": "M", "height": 28.0, "color": (150, 122, 84)}
TAGS = {"category": "npc", "creature_type": "humanoid", "race": "human", "role": "eagle hunter", "armor": "none",
        "weapons": ["knife"], "gear": ["falconry glove", "arm rest", "eagle hood", "jesses", "perch"],
        "features": ["golden eagle", "fox-fur hat", "quilted coat", "beard", "fox pelt", "rocks", "grass"],
        "pose": "foot up on a rock, launching an eagle from the raised fist"}
INFO = {}


def build():
    return rustmodel.build("eagle_hunter", INFO)  # dnd-models/src/models/eagle_hunter.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/eagle_hunter.py",
#  "items": [
#   {"id": "detail:eagle_hunter", "name": "Eagle Hunter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/eagle_hunter.jpg", "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["grassland"],
#     "features": ["beard", "fox pelt", "fox-fur hat", "golden eagle", "grass", "quilted coat", "rocks"],
#     "gear": ["arm rest", "eagle hood", "falconry glove", "jesses", "perch"],
#     "pose": ["foot up on a rock, launching an eagle from the raised fist"],
#     "race": ["human"],
#     "role": ["eagle hunter"],
#     "weapons": ["knife"]}}
#  ]}
# ///
