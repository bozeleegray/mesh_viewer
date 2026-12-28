"""Rope Maker (#1737), Medium human on a 25 mm base, a new NPC: he leans back against three strands and lays them into one.

Both fists hold the bar of the laying top, a grooved wooden cone. The strands run from the hooks of the strand board into
its grooves; the laid rope leaves it past his right hip and falls onto the coil behind him. Combed hemp is wound round his
waist, and a gull on the hemp bale has got hold of its loose end. Knitted cap, moustache and beard, open leather jerkin,
rolled sleeves, leather palm guards, sheath knife, patched trousers. Base: boards of the walk, the strand board with its
cranks and a spare hank, the coil, the bale, a tar bucket with its brush, a hackle with hemp drawn through the teeth. He
belongs to the Ropewalk of the Coastal Fishing Village.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no rope maker.

Conventions: millimeters, Z up. He faces the strand board at the front right corner, 41 degrees from -Y.
"""
from detailkit import rustmodel

META = {"name": "Rope Maker", "diam": 25.0, "size": "M", "height": 23.0, "color": (150, 128, 92)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "rope maker", "armor": "none",
        "weapons": ["none"],
        "gear": ["laying top", "rope", "hemp bundle", "sheath knife", "palm guards", "strand board", "hackle", "tar bucket"],
        "features": ["beard", "moustache", "knitted cap", "hemp round the waist", "rolled sleeves", "gull"],
        "pose": "leaning back against three strands, laying them into a rope"}


def build():
    return rustmodel.build("rope_maker")  # dnd-models/src/models/rope_maker.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rope_maker.py",
#  "items": [
#   {"id": "detail:rope_maker", "name": "Rope Maker", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "urban"],
#     "features": ["beard", "gull", "hemp round the waist", "knitted cap", "moustache", "rolled sleeves"],
#     "gear": ["hackle", "hemp bundle", "laying top", "palm guards", "rope", "sheath knife", "strand board", "tar bucket"],
#     "pose": ["leaning back against three strands, laying them into a rope"],
#     "race": ["human"],
#     "role": ["rope maker"]}}
#  ]}
# ///
