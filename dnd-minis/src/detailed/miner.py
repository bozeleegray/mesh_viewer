"""Miner (#1699), Medium NPC, 25 mm base: a dwarf at the top of the swing, the ore already showing in the face.

- Pose: feet braced wide, belly out, both arms overhead; the pick lies back over the right shoulder, eyes on the vein.
- Dress: padded cap with a lit candle on its brim, rolled sleeves, belted tunic, knee pads, hobnailed boots; the beard is
  tucked into the belt.
- Gear: pickaxe, hammer and wedge in the belt, a rope coil slung across the body.
- Base: broken rock with a raised vein of ore crystals, a length of rail on sleepers, a basket of ore, a caged canary.

No Miner in the SRD: hit points of the Commoner, the stand-in named in the issue.
Conventions: millimetres, Z up above the base top, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Miner", "diam": 25.0, "size": "M", "height": 22.0, "color": (164, 142, 118)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "miner",
        "weapons": ["pickaxe"], "gear": ["pickaxe", "hammer", "wedge", "rope coil", "candle"], "armor": "none",
        "features": ["beard tucked into the belt", "padded cap", "knee pads", "ore vein", "mine rail",
                     "ore basket", "caged canary"],
        "pose": "pickaxe swung overhead in both hands, feet braced wide"}
INFO = {}


def build():
    return rustmodel.build("miner", INFO)  # dnd-models/src/models/miner.rs


def measure_height(m):
    """Top of the cap above the base top (candle and pickaxe excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/miner.py",
#  "items": [
#   {"id": "detail:miner", "name": "Miner", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/miner.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "mountain", "underdark"],
#     "features": ["beard tucked into the belt", "caged canary", "knee pads", "mine rail", "ore basket", "ore vein", "padded cap"],
#     "gear": ["candle", "hammer", "pickaxe", "rope coil", "wedge"],
#     "pose": ["pickaxe swung overhead in both hands, feet braced wide"],
#     "race": ["dwarf"],
#     "role": ["miner"],
#     "weapons": ["pickaxe"]}}
#  ]}
# ///
