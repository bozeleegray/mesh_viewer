"""Bell Ringer (#1818), Medium NPC, 25 mm base: a young man swinging the striker beam of the temple bell with his whole
body. He hangs back on two ropes, both feet braced on the stone, cloth wound round his head against the ringing.

Rolled robe to mid-calf, sash at the waist, straw sandals. Base: stone platform with the striker, a squared timber hung
level from two ropes between two posts under a crossbeam, and two sparrows startled off the frame.

Townsfolk NPC of the Temple Bell Tower (`village:jp_bell_tower`); the SRD has no bell ringer, so the base carries the
Commoner stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Bell Ringer", "diam": 25.0, "size": "M", "height": 27.7, "color": (120, 112, 96)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "bell ringer", "armor": "none",
        "weapons": [], "gear": ["rope", "striker beam", "crossbeam", "posts"],
        "features": ["cloth round the head", "rolled robe", "sash", "straw sandals", "startled sparrows"],
        "pose": "hanging back on the ropes, both feet braced, the striker swung with the whole body"}


def build():
    return rustmodel.build("bell_ringer")  # dnd-models/src/models/bell_ringer.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bell_ringer.py",
#  "items": [
#   {"id": "detail:bell_ringer", "name": "Bell Ringer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.7, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cloth round the head", "rolled robe", "sash", "startled sparrows", "straw sandals"],
#     "gear": ["crossbeam", "posts", "rope", "striker beam"],
#     "pose": ["hanging back on the ropes, both feet braced, the striker swung with the whole body"],
#     "race": ["human"],
#     "role": ["bell ringer"]}}
#  ]}
# ///
