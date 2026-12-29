"""Terrace Farmer (#1782), human, Medium NPC, 25 mm base: she carries the harvest up the terraces by a strap round her forehead.
The basket gets no lighter to look after: a guinea pig rides on the potatoes and eats, and has dropped one to its mate below.

- Pose: bent forward uphill, one foot already on the upper terrace, both fists on the strap beside her head, cheeks blown up.
- Clothes: round felt hat with a flower, two layered skirts with woven borders, wound sash, pinned shoulder cloth, two plaits,
  ribbed stockings.
- Gear: woven back basket full of potatoes on the head strap; the foot plow stands in the furrow behind her.
- Base: a lower terrace and an upper one behind a dry-stone wall with steps that stick out of it, furrows, potato plants in
  flower, the second guinea pig with its potato.

Townsfolk NPC of the Terrace Farm Storehouse (`village:mtn_terrace_store`); the SRD has no terrace farmer, so the base carries
the Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y; the figure has its own axes, turned on the base (`scene`, `trunk`).
"""
from detailkit import rustmodel

META = {"name": "Terrace Farmer", "diam": 25.0, "size": "M", "height": 23.9, "color": (156, 84, 70)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "terrace farmer", "armor": "none",
        "weapons": [], "gear": ["back basket", "head strap", "potatoes", "foot plow", "felt hat", "layered skirts", "sash"],
        "features": ["guinea pigs", "plaits", "blown-up cheeks", "dry-stone terrace wall", "potato plants", "furrows"],
        "pose": "climbing bent under a basket, both hands on the head strap"}
INFO = {}


def build():
    return rustmodel.build("terrace_farmer", INFO)  # dnd-models/src/models/terrace_farmer.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/terrace_farmer.py",
#  "items": [
#   {"id": "detail:terrace_farmer", "name": "Terrace Farmer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.9, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["mountain"],
#     "features": ["blown-up cheeks", "dry-stone terrace wall", "furrows", "guinea pigs", "plaits", "potato plants"],
#     "gear": ["back basket", "felt hat", "foot plow", "head strap", "layered skirts", "potatoes", "sash"],
#     "pose": ["climbing bent under a basket, both hands on the head strap"],
#     "race": ["human"],
#     "role": ["terrace farmer"]}}
#  ]}
# ///
