"""Snow-Block Builder (#1787), Medium NPC, 25 mm base: he has cut the block that closes the wall, and the pup sits in the gap.

- Pose: knees bent, leaning back under the weight of a snow block that he holds by its ends in both mittens. The snow
  knife is between his teeth, one eyebrow is up, and he looks down at the pup.
- Clothes: parka with fur at the hem and cuffs, a band of incised triangles, a belt; the hood is thrown back. Fur boots
  with crossed thongs. The sheath of the knife hangs empty at his right side.
- Base: trodden snow, two courses of the wall of a snow house behind and beside him, leaning in, the joints and the strokes
  of the knife showing. The sled dog's pup sits in the last gap, tail curled over its back, one ear folded. In front the
  pit the blocks came from, two more blocks, tracks of boots and paws.

Townsfolk NPC of the Snow-Block Dome House (`village:arctic_snow_dome`); the SRD has no builder, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Snow-Block Builder", "diam": 25.0, "size": "M", "height": 24.5, "color": (150, 170, 186)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "snow-block builder", "armor": "none",
        "weapons": ["snow knife"], "gear": ["snow block", "knife sheath", "parka", "fur boots"],
        "features": ["knife in the teeth", "snow wall", "sled dog pup", "fur trim", "hood thrown back", "mittens"],
        "pose": "holding the last snow block in both arms while a pup sits in the gap"}
INFO = {}


def build():
    return rustmodel.build("snow_block_builder", INFO)  # dnd-models/src/models/snow_block_builder.rs


def measure_height(m):
    """Top of the hair above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/snow_block_builder.py",
#  "items": [
#   {"id": "detail:snow_block_builder", "name": "Snow-Block Builder", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["arctic"],
#     "features": ["fur trim", "hood thrown back", "knife in the teeth", "mittens", "sled dog pup", "snow wall"],
#     "gear": ["fur boots", "knife sheath", "parka", "snow block"],
#     "pose": ["holding the last snow block in both arms while a pup sits in the gap"],
#     "race": ["human"],
#     "role": ["snow-block builder"],
#     "weapons": ["snow knife"]}}
#  ]}
# ///
