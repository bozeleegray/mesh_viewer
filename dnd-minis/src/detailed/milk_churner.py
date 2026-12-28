"""Milk Churner (#1849), Medium NPC, 25 mm base: she works the paddle of the milk skin to a song, head back and mouth wide
open. The foal that is tied to the frame, because the milk is its mother's, has put back its head and sings along.

- Pose: both hands on the paddle, one over the other; her head is turned to the foal.
- Clothes: long side-fastened robe with trim, toggles and bands at the hem, sash, boots with turned-up toes; a tall pointed
  hat with a turned-up brim, a knob with a fringe and two ribbons down the back; two braids.
- Milk skin: stitched leather with a scroll of appliqué, a tied neck and milk running over; it hangs in slings from a frame
  of two forked posts and a bar. A horse's head is carved on the end of the paddle.
- Base: grass, the lying foal with halter and rope, a ladle on the bar, a tray of curds, a bowl of milk.

The issue asks for the head of a tethered foal; it is a whole foal, lying down, so that no neck grows out of the ground.

Townsfolk NPC of the Mare's Milk Dairy (`village:steppe_dairy_tent`); the SRD has no milk churner, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Milk Churner", "diam": 25.0, "size": "M", "height": 23.4, "color": (96, 122, 150)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "milk churner", "armor": "none",
        "weapons": [], "gear": ["churning paddle", "milk skin", "ladle", "bowl", "curd tray", "side-fastened robe", "tall boots"],
        "features": ["tall hat", "braids", "singing", "singing foal", "hanging milk skin", "carved horse head", "ribbons"],
        "pose": "churning mare's milk with both hands on the paddle, singing with her head thrown back"}
INFO = {}


def build():
    return rustmodel.build("milk_churner", INFO)  # dnd-models/src/models/milk_churner.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/milk_churner.py",
#  "items": [
#   {"id": "detail:milk_churner", "name": "Milk Churner", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.4, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["braids", "carved horse head", "hanging milk skin", "ribbons", "singing", "singing foal", "tall hat"],
#     "gear": ["bowl", "churning paddle", "curd tray", "ladle", "milk skin", "side-fastened robe", "tall boots"],
#     "pose": ["churning mare's milk with both hands on the paddle, singing with her head thrown back"],
#     "race": ["human"],
#     "role": ["milk churner"]}}
#  ]}
# ///
