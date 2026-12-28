"""Potter (#1696), Medium NPC, 25 mm base: a potter raising a tall jar on her kick wheel, one bare foot keeping the flywheel turning.

She sits on a low stool, bent over the wheel, brows raised in concentration, both hands round the wet jar, clay to the elbows.
Sleeves tied back, headscarf knotted at the nape, apron slung between her knees. A cat has moved into the best of the drying jars.

Wheel: wheel head and flywheel on one shaft. Sponge and wire cutter lie ready on the clay block. Base: earth floor with a row of
drying jars on a board, a broken pot, trimmings.

Townsfolk NPC; the SRD has no potter, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Potter", "diam": 25.0, "size": "M", "height": 22.3, "color": (172, 122, 92)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "potter", "armor": "none",
        "weapons": ["none"], "gear": ["clay jar", "wire cutter", "sponge", "kick wheel", "stool"],
        "features": ["headscarf", "apron", "bare feet", "clay-covered arms", "drying jars", "broken pot", "cat"],
        "pose": "seated at a kick wheel raising a tall jar with both hands, one foot on the flywheel"}
INFO = {}


def build():
    return rustmodel.build("potter", INFO)  # dnd-models/src/models/potter.rs


def measure_height(m):
    """Top of the headscarf above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/potter.py",
#  "items": [
#   {"id": "detail:potter", "name": "Potter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.3, "preview": "dnd-minis/previews/detail/potter.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["desert", "urban"],
#     "features": ["apron", "bare feet", "broken pot", "cat", "clay-covered arms", "drying jars", "headscarf"],
#     "gear": ["clay jar", "kick wheel", "sponge", "stool", "wire cutter"],
#     "pose": ["seated at a kick wheel raising a tall jar with both hands, one foot on the flywheel"],
#     "race": ["human"],
#     "role": ["potter"]}}
#  ]}
# ///
