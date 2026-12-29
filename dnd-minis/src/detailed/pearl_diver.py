"""Pearl Diver (#1745), Medium water genasi on a 25 mm base, a new NPC: just surfaced, the sea still heaped round her
thighs, she holds an open oyster high to see its pearl.

Behind her back, so to speak, an octopus has moved into her floating tub and is holding up another of her oysters.
Goggles pushed up, hair still drifting upward, a short wrap, a dive knife on the thigh, a net bag at the hip, the weight
stone on its line in her other hand. Base: heaped and rippled water with splashes, a coral head, the tub, a small ray.
She belongs to the Stilt House of the coastal village.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no pearl diver.

Conventions: millimeters, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Pearl Diver", "diam": 25.0, "size": "M", "height": 35.5, "color": (86, 164, 172)}
TAGS = {"category": "npc", "race": "water genasi", "creature_type": "humanoid", "role": "pearl diver", "armor": "none",
        "weapons": ["dagger"],
        "gear": ["oyster", "net bag", "weight stone", "diving goggles", "wooden tub"],
        "features": ["pearl", "drifting hair", "water", "octopus", "ray", "coral"],
        "pose": "holding up an open oyster"}


def build():
    return rustmodel.build("pearl_diver")  # dnd-models/src/models/pearl_diver.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pearl_diver.py",
#  "items": [
#   {"id": "detail:pearl_diver", "name": "Pearl Diver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 35.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "urban"],
#     "features": ["coral", "drifting hair", "octopus", "pearl", "ray", "water"],
#     "gear": ["diving goggles", "net bag", "oyster", "weight stone", "wooden tub"],
#     "pose": ["holding up an open oyster"],
#     "race": ["water genasi"],
#     "role": ["pearl diver"],
#     "weapons": ["dagger"]}}
#  ]}
# ///
