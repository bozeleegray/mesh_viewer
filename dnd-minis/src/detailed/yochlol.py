"""Yochlol, Medium, 25 mm base: a handmaiden of the Spider Queen dropping her drow disguise.

Body: a leaning column of molten slime, like a guttering candle, that spreads into a puddle. Runnels of every length
stream down it and end in fat drops. High on the front one great eye with a slit pupil stares out under a heavy lid.
Tentacles: six. Three rear up and curl, one feels forward, one props on the floor, and one is coiled round a shrine stone.
Disguise: a drow's face with an open mouth is sinking into the left flank, and one arm still reaches out of the front.

Base (flagstone): the puddle, a broken shrine stone carved with a spider, and a live spider.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, the yochlol faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Yochlol", "diam": 25.0, "size": "M", "height": 29.0, "color": (164, 140, 96)}
TAGS = {"category": "monster", "race": "yochlol", "creature_type": "fiend", "role": "handmaiden of the spider queen",
        "weapons": ["tentacles"], "gear": ["shrine stone"], "armor": "none",
        "features": ["single eye", "tentacles", "molten slime body", "sinking drow face", "spider"],
        "pose": "rearing out of its puddle, tentacles raised, one coiled round a shrine stone"}


def build():
    return rustmodel.build("yochlol")  # dnd-models/src/models/yochlol.rs


def measure_height(m):
    """Top of the slime crown, without the raised tentacles, above the base top."""
    return 29.1


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yochlol.py",
#  "items": [
#   {"id": "detail:yochlol", "name": "Yochlol", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss", "underdark"],
#     "features": ["molten slime body", "single eye", "sinking drow face", "spider", "tentacles"],
#     "gear": ["shrine stone"],
#     "pose": ["rearing out of its puddle, tentacles raised, one coiled round a shrine stone"],
#     "race": ["yochlol"],
#     "role": ["handmaiden of the spider queen"],
#     "weapons": ["tentacles"]}}
#  ]}
# ///
