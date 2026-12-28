"""Salt Raker (#1738), Medium human on a 25 mm base, a new NPC: barefoot in the brine of a salt pan, she draws the salt
toward her and stops at the sight of a crab that is riding on her rake.

The crab has one claw round the handle and the other raised at her; she has one eyebrow up. Wide straw hat over a knotted
kerchief, sleeves tied above the elbow, sash, patched skirt knotted up over bare knees, a wicker basket of salt on her back.
Base: shallow brine with rings round her ankles, furrows behind the rake, a ridge of salt before it, three cones of salt
with a scoop in the largest, the clay rim of the pan with a water gourd. She belongs to the Salt Works of the coastal village.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no salt raker.

Conventions: millimeters, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Salt Raker", "diam": 25.0, "size": "M", "height": 26.8, "color": (206, 196, 172)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "salt raker", "armor": "none",
        "weapons": ["none"],
        "gear": ["salt rake", "wicker basket", "wooden scoop", "water gourd"],
        "features": ["straw hat", "kerchief", "bare feet", "crab", "salt cones", "brine"],
        "pose": "drawing the rake toward her"}


def build():
    return rustmodel.build("salt_raker")  # dnd-models/src/models/salt_raker.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/salt_raker.py",
#  "items": [
#   {"id": "detail:salt_raker", "name": "Salt Raker", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.8, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "urban"],
#     "features": ["bare feet", "brine", "crab", "kerchief", "salt cones", "straw hat"],
#     "gear": ["salt rake", "water gourd", "wicker basket", "wooden scoop"],
#     "pose": ["drawing the rake toward her"],
#     "race": ["human"],
#     "role": ["salt raker"]}}
#  ]}
# ///
