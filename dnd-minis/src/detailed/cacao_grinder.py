"""Cacao Grinder (#1819), human, Medium NPC, 25 mm base: she pours the chocolate from cup to cup for the foam and does not
look at it once. The foam on her upper lip shows who tastes first; a mouse on the grinding stone comes second.

- Pose: the right hand holds a beaker above head height, the left one the second beaker at the hip; the stream falls plumb
  between them. She looks ahead, one eyebrow raised.
- Clothes: wide embroidered tunic over a skirt, bead collar, ear spools, sandals. Two plaits bound with ribbon, a third laid
  over the head, with a bow.
- Base: paving; a three-legged grinding stone with its roller, the paste and the mouse; two cacao pods and an open one with the
  beans; a jar with carved signs; splashes.

Townsfolk NPC of the Cacao House (`village:jungle_cacao_house`); the SRD has no cacao grinder, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Cacao Grinder", "diam": 25.0, "size": "M", "height": 23.0, "color": (156, 84, 60)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "cacao grinder", "armor": "none",
        "weapons": [], "gear": ["beakers", "grinding stone", "stone roller", "cacao pods", "jar"],
        "features": ["stream of chocolate", "foam on the lip", "ribboned plaits", "embroidered tunic", "ear spools", "mouse"],
        "pose": "standing, pouring from a cup held high into one held low"}
INFO = {}


def build():
    return rustmodel.build("cacao_grinder", INFO)  # dnd-models/src/models/cacao_grinder.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cacao_grinder.py",
#  "items": [
#   {"id": "detail:cacao_grinder", "name": "Cacao Grinder", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "urban"],
#     "features": ["ear spools", "embroidered tunic", "foam on the lip", "mouse", "ribboned plaits", "stream of chocolate"],
#     "gear": ["beakers", "cacao pods", "grinding stone", "jar", "stone roller"],
#     "pose": ["standing, pouring from a cup held high into one held low"],
#     "race": ["human"],
#     "role": ["cacao grinder"]}}
#  ]}
# ///
