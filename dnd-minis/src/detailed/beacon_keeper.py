"""Beacon Keeper (#1776), Medium NPC, 25 mm base: a mountain watchman lighting the signal fire.

- Pose: a lunge at the fire basket, torch thrust down among the logs in the right hand, the left forearm thrown up over
  the brow against the heat, head turned to the flames.
- Dress: a heavy fur cloak of overlapping locks (`_cloak`), open in front, over a belted tunic; fur cap, boots; a full
  beard with frost hanging from it in points.
- Gear: torch, a signal horn on the belt, an oil jar.
- Base: an iron fire basket on a tripod with the first flames climbing, split logs, a snowed-up parapet with merlons.

No Beacon Keeper in the SRD: hit points of the Guard, the stand-in named in the issue.
Conventions: millimetres, Z up above the base top, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Beacon Keeper", "diam": 25.0, "size": "M", "height": 25.5, "color": (176, 158, 136)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "guard",
        "weapons": ["torch"], "gear": ["torch", "signal horn", "oil jar"], "armor": "hide",
        "features": ["fur cloak", "fur cap", "frosted beard", "fire basket", "flames", "split logs", "snowy parapet"],
        "pose": "lunging to light the beacon, forearm raised against the heat"}
INFO = {}


def build():
    return rustmodel.build("beacon_keeper", INFO)  # dnd-models/src/models/beacon_keeper.rs


def measure_height(m):
    """Crown of the cap above the base top (the raised hand and the flames excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/beacon_keeper.py",
#  "items": [
#   {"id": "detail:beacon_keeper", "name": "Beacon Keeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.5, "preview": "dnd-minis/previews/detail/beacon_keeper.jpg", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["mountain"],
#     "features": ["fire basket", "flames", "frosted beard", "fur cap", "fur cloak", "snowy parapet", "split logs"],
#     "gear": ["oil jar", "signal horn", "torch"],
#     "pose": ["lunging to light the beacon, forearm raised against the heat"],
#     "race": ["human"],
#     "role": ["guard"],
#     "weapons": ["torch"]}}
#  ]}
# ///
