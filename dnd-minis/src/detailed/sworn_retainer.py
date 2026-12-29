"""Sworn Retainer (#1809), Medium NPC, 25 mm base: low stance, his thumb has pushed the blade a finger's width out of the
scabbard, the right hand hovers over the grip. It has to wait: a sparrow has settled on the end of it.

- Pose: bent forward over wide-set legs, the right one ahead; left hand on the scabbard, right hand open over the grip.
- Clothes: armor of laced rows of small plates with broad shoulder plates, splinted sleeves and shin guards, sash; topknot,
  chin beard. A long and a short sword in the sash, the helmet hung at the right hip.
- Base: gravel raked in lines and rings, a garden stone with moss, a bamboo stump with a slanting cut and the piece cut off.

NPC of the Warrior's Residence (`village:jp_samurai_residence`); the SRD has no sworn retainer, so the base carries the
Knight stand-in (HP 52).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Sworn Retainer", "diam": 25.0, "size": "M", "height": 20.1, "color": (58, 74, 92)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "sworn retainer", "armor": "scale",
        "weapons": ["long sword", "short sword"],
        "gear": ["scabbards", "helmet at the hip"],
        "features": ["topknot", "shoulder plates", "blade partly drawn", "sparrow on the grip", "raked gravel", "cut bamboo"],
        "pose": "low stance, about to draw"}
INFO = {}


def build():
    return rustmodel.build("sworn_retainer", INFO)  # dnd-models/src/models/sworn_retainer.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sworn_retainer.py",
#  "items": [
#   {"id": "detail:sworn_retainer", "name": "Sworn Retainer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.1, "hp": 52, "armor_class": 18, "challenge": 3.0, "stat_block": "Knight (SRD 5.1)", "engraved": "HP 52 (Knight)",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["urban"],
#     "features": ["blade partly drawn", "cut bamboo", "raked gravel", "shoulder plates", "sparrow on the grip", "topknot"],
#     "gear": ["helmet at the hip", "scabbards"],
#     "pose": ["low stance, about to draw"],
#     "race": ["human"],
#     "role": ["sworn retainer"],
#     "weapons": ["long sword", "short sword"]}}
#  ]}
# ///
