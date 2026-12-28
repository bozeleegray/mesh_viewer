"""Sauna Keeper (#1791), Medium NPC, 25 mm base: a broad man in a felt hat and a towel tips a ladle of water over the hot
stones, eyes shut in bliss, the birch whisk raised for his own back. A seal has come in from the ice for the warmth and
lies beside the bucket with a folded towel on its head.

Bare feet, one on the wet boards and one in the snow; stove of field stones with a fire in it, the steam rolling up in
curls.

Townsfolk NPC of the Sauna Hut (`village:arctic_sauna`); the SRD has no sauna keeper, so the base carries the Commoner
stand-in (HP 4).
"""
from detailkit import rustmodel

META = {"name": "Sauna Keeper", "diam": 25.0, "size": "M", "height": 22.9, "color": (205, 160, 135)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "sauna keeper", "armor": "none",
        "weapons": [], "gear": ["ladle", "bucket", "birch whisk", "towel", "sauna stove"],
        "features": ["felt hat", "bare chest", "bare feet", "beard", "hot stones", "rolling steam", "basking seal",
                     "wet boards", "snow"],
        "pose": "pouring water on the stones, birch whisk raised"}


def build():
    return rustmodel.build("sauna_keeper")  # dnd-models/src/models/sauna_keeper.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sauna_keeper.py",
#  "items": [
#   {"id": "detail:sauna_keeper", "name": "Sauna Keeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.9, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["arctic"],
#     "features": ["bare chest", "bare feet", "basking seal", "beard", "felt hat", "hot stones", "rolling steam", "snow", "wet boards"],
#     "gear": ["birch whisk", "bucket", "ladle", "sauna stove", "towel"],
#     "pose": ["pouring water on the stones, birch whisk raised"],
#     "race": ["human"],
#     "role": ["sauna keeper"]}}
#  ]}
# ///
