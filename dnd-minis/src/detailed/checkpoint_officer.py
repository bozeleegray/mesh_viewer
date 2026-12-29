"""Checkpoint Officer (#1812), Medium NPC, 25 mm base: at arm's length he compares a wanted portrait with the traveler before
him, eyes narrowed. The portrait shows a cat with a notched ear. She sits on the notice board behind him.

- Pose: upright, the portrait held out in the left hand by its lower roller, the forked staff upright in the right one.
- Clothes: flat lacquered hat with a crest and a chin cord, stiff pleated vest that stands out over the shoulders, robe, sash,
  wide pleated trousers, sandals; short sword in the sash.
- Base: worn road stones, a barrier post with the bar in its forked rest, a notice board under a little roof with the cat on
  its ridge.

NPC of the Road Checkpoint (`village:jp_checkpoint`); the SRD has no checkpoint officer, so the base carries the Guard
stand-in (HP 11).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Checkpoint Officer", "diam": 25.0, "size": "M", "height": 22.0, "color": (74, 84, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "checkpoint officer", "armor": "none",
        "weapons": ["forked staff", "short sword"],
        "gear": ["wanted portrait", "notice board", "barrier post"],
        "features": ["flat lacquered hat", "stiff-shouldered vest", "pleated trousers", "moustache", "cat on the notice board"],
        "pose": "holding a portrait at arm's length"}
INFO = {}


def build():
    return rustmodel.build("checkpoint_officer", INFO)  # dnd-models/src/models/checkpoint_officer.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/checkpoint_officer.py",
#  "items": [
#   {"id": "detail:checkpoint_officer", "name": "Checkpoint Officer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["cat on the notice board", "flat lacquered hat", "moustache", "pleated trousers", "stiff-shouldered vest"],
#     "gear": ["barrier post", "notice board", "wanted portrait"],
#     "pose": ["holding a portrait at arm's length"],
#     "race": ["human"],
#     "role": ["checkpoint officer"],
#     "weapons": ["forked staff", "short sword"]}}
#  ]}
# ///
