"""Bog Smith (#1798), human, Medium NPC, 25 mm base: she beats the slag out of a glowing bloom, on an anvil that is a stump.

- Pose: bent over the stump, the hammer coming down in the right hand, the left holding the bloom in tongs. Slag spurts from
  under the bloom; the frog in the puddle has ducked and holds its hands over its head.
- Clothes: knee-length dress, leather apron with burn holes, boots, a cloth over the hair knotted behind, a plait. Clay up
  to the middle of both forearms, cracked where it has dried.
- Gear: hammer, tongs, bloom of iron.
- Base: mud, the stump with an iron block let into it, a clay furnace with flames at its mouth and slag at the tapping
  arch, a basket of bog ore, lumps of ore, the puddle.

Townsfolk NPC of the Bog-Iron Forge (`village:swamp_bog_forge`); the SRD has no bog smith, so the base carries the Commoner
stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Bog Smith", "diam": 25.0, "size": "M", "height": 23.5, "color": (134, 106, 86)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "smith", "armor": "none",
        "weapons": ["hammer"], "gear": ["tongs", "iron bloom", "leather apron", "basket of ore"],
        "features": ["clay-caked arms", "singed apron", "kerchief", "braid", "stump anvil", "clay furnace", "flying slag", "ducking frog"],
        "pose": "hammer coming down on a bloom held in tongs"}
INFO = {}


def build():
    return rustmodel.build("bog_smith", INFO)  # dnd-models/src/models/bog_smith.rs


def measure_height(m):
    """Top of the kerchief above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bog_smith.py",
#  "items": [
#   {"id": "detail:bog_smith", "name": "Bog Smith", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["braid", "clay furnace", "clay-caked arms", "ducking frog", "flying slag", "kerchief", "singed apron", "stump anvil"],
#     "gear": ["basket of ore", "iron bloom", "leather apron", "tongs"],
#     "pose": ["hammer coming down on a bloom held in tongs"],
#     "race": ["human"],
#     "role": ["smith"],
#     "weapons": ["hammer"]}}
#  ]}
# ///
