"""Sunken Shrine Keeper (#1806), Medium NPC, 25 mm base: blindfolded and up to her knees in the swamp, she shields the candle
on the head of the drowned idol. The firm ground that her sounding staff has found is a crocodile.

- Pose: wading, bent toward the idol at her left, the left hand round the flame, the right one on the staff.
- Clothes: soaked robe spread on the water, rolled collar, wide sleeves, prayer cords round the waist with three knotted ends;
  moss and water weed up to the knees. Hair combed back into a knot, the blindfold tied above it.
- Staff: rings for the depth, a knob with the shrine's three eyes.
- Base: rings on the water; the idol's hood with three eyes and a horned crest, a candle in place of the middle horn; the
  crocodile, which keeps still and squints at the floating candle that has come to rest on its nose; candles on lily pads.

Townsfolk NPC of the Sunken Shrine (`village:swamp_sunken_shrine`); the SRD has no shrine keeper, so the base carries the
Acolyte stand-in (HP 9). She stands in the water: the height is that of the part above it.

Conventions: millimeters, Z up, the base faces -Y.
"""
from detailkit import rustmodel

META = {"name": "Sunken Shrine Keeper", "diam": 25.0, "size": "M", "height": 22.0, "color": (112, 128, 112)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "priest", "armor": "none",
        "weapons": [], "gear": ["sounding staff", "candle", "prayer cords", "blindfold"],
        "features": ["drowned idol", "crocodile with a candle on its nose", "floating candles", "lily pads", "waterlogged robe",
                     "moss", "open water"],
        "pose": "wading and shielding the idol's candle, her staff planted on a crocodile"}
INFO = {}


def build():
    return rustmodel.build("sunken_shrine_keeper", INFO)  # dnd-models/src/models/sunken_shrine_keeper.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sunken_shrine_keeper.py",
#  "items": [
#   {"id": "detail:sunken_shrine_keeper", "name": "Sunken Shrine Keeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "hp": 9, "armor_class": 10, "challenge": 0.25, "stat_block": "Acolyte (SRD 5.1)", "engraved": "HP 9 (Acolyte)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp", "temple"],
#     "features": ["crocodile with a candle on its nose", "drowned idol", "floating candles", "lily pads", "moss", "open water", "waterlogged robe"],
#     "gear": ["blindfold", "candle", "prayer cords", "sounding staff"],
#     "pose": ["wading and shielding the idol's candle, her staff planted on a crocodile"],
#     "race": ["human"],
#     "role": ["priest"]}}
#  ]}
# ///
