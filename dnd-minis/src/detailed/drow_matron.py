"""Drow Matron (#1832), Medium drow on a 25 mm base, a new NPC: chin on her fist, she decides which advisor to punish.
Both stand on the arm of her throne, carved of bone. One has just fallen over; her finger is still on it.

- Matron: legs crossed, gown slit to the hip, collar of eight spider's legs with a web between them, diadem, long white
  hair, armlets and rings; the scepter with a spider clasping its head leans on the throne.
- Throne: grown together from stalagmites, a spider carved over her head.
- Base: polished slabs, a round dais, a silk runner with a web in it, the goblet she has thrown and its wine.

She belongs to the Noble House Spire (`village:ud_noble_house`). Engraved HP 9 (Noble), the stand-in named in the issue:
SRD 5.1 says that nobles "wield great authority and influence".

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Drow Matron", "diam": 25.0, "size": "M", "height": 20.0, "color": (92, 72, 112)}
TAGS = {"category": "npc", "race": "drow", "creature_type": "humanoid", "role": "noble", "armor": "none", "weapons":
        ["none"], "gear": ["scepter", "diadem", "goblet", "split gown", "jewelry"], "features": ["stalagmite throne",
        "spider-leg collar", "statuettes", "silk runner", "long hair", "pointed ears"], "pose":
        "seated on a throne, chin on one fist, fingers tapping"}
INFO = {}


def build():
    return rustmodel.build("drow_matron", INFO)  # dnd-models/src/models/drow_matron.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/drow_matron.py",
#  "items": [
#   {"id": "detail:drow_matron", "name": "Drow Matron", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["underdark", "urban"],
#     "features": ["long hair", "pointed ears", "silk runner", "spider-leg collar", "stalagmite throne", "statuettes"],
#     "gear": ["diadem", "goblet", "jewelry", "scepter", "split gown"],
#     "pose": ["seated on a throne, chin on one fist, fingers tapping"],
#     "race": ["drow"],
#     "role": ["noble"]}}
#  ]}
# ///
