"""Pirate (#1070), Medium, 25 mm base: he has the map, he has the island, and he cannot find the cross. He is standing on
it.

- Pose: both hands on the map, which he holds the wrong way round, so that the viewer can read it.
- Dress: leather vest over a striped shirt, sash, one boot, a peg from the right knee, kerchief, ring in the ear.
- Daggers: six, as in the stat block: five in the bandolier, one between his teeth.
- Head: a gull has settled on it.
- Base: sand with the cross of two boards under the peg, footprints all round it, a corner of the chest, a crab.

Statistics: SRD 5.2 (AC 14, HP 33, CR 1). The height is the intended one: the figure has not been built yet. The scene
is an original design. Conventions: millimeters, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Pirate", "diam": 25.0, "size": "M", "height": 27.2, "color": (132, 88, 58)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "raider",
        "weapons": ["daggers"],
        "gear": ["treasure map", "bandolier", "leather vest", "kerchief", "sash", "earring", "peg leg"],
        "armor": "leather",
        "features": ["gull on the head", "dagger between the teeth", "beard", "peg leg on the cross", "buried chest", "crab"],
        "pose": "reading a map with both hands, the peg leg on the cross"}
INFO = {}


def build():
    return rustmodel.build("pirate", INFO)  # dnd-models/src/models/pirate.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pirate.py",
#  "items": [
#   {"id": "detail:pirate", "name": "Pirate", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.2, "hp": 33, "armor_class": 14, "challenge": 1.0, "stat_block": "Pirate (SRD 5.2)", "engraved": "HP 33",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "urban", "water"],
#     "features": ["beard", "buried chest", "crab", "dagger between the teeth", "gull on the head", "peg leg on the cross"],
#     "gear": ["bandolier", "earring", "kerchief", "leather vest", "peg leg", "sash", "treasure map"],
#     "pose": ["reading a map with both hands, the peg leg on the cross"],
#     "race": ["human"],
#     "role": ["raider"],
#     "weapons": ["daggers"]}}
#  ]}
# ///
