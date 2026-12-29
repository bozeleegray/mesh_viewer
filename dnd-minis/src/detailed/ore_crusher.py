"""Ore Crusher (#1838), Medium duergar on a 25 mm base, a new NPC: the next boulder goes into the mill as gravel, like
all of them. The vein of gold in it, as thick as a finger, is on the side that she does not see.

- Crusher: legs apart, both bare arms straight up under the boulder, wrists wrapped; cloth over nose and mouth, two
  dusty braids, shirt with rolled sleeves, hide apron, a sledge through a loop at the right hip.
- Boulder: flat faces, the vein with nuggets across the front.
- Base: foot of a stamp mill with its mortar and two stamps, one down and one drawn up, heaps of crushed ore, a tub of
  ore.

She belongs to the Ore Lift and Crusher (`village:ud_ore_works`). Engraved HP 4 (Commoner), the stand-in named in the
issue: SRD 5.1 says that commoners "include peasants, serfs, slaves, servants, pilgrims, merchants, artisans, and
hermits".

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Ore Crusher", "diam": 25.0, "size": "M", "height": 19.7, "color": (118, 112, 108)}
TAGS = {"category": "npc", "race": "duergar", "creature_type": "humanoid", "role": "laborer", "armor": "none",
        "weapons": ["sledgehammer"], "gear": ["boulder", "hide apron", "face cloth", "ore tub"], "features":
        ["stamp mill", "gold vein", "crushed ore", "braids", "pointed ears"], "pose": "lifting a boulder overhead"}
INFO = {}


def build():
    return rustmodel.build("ore_crusher", INFO)  # dnd-models/src/models/ore_crusher.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ore_crusher.py",
#  "items": [
#   {"id": "detail:ore_crusher", "name": "Ore Crusher", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.7, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["underdark", "urban"],
#     "features": ["braids", "crushed ore", "gold vein", "pointed ears", "stamp mill"],
#     "gear": ["boulder", "face cloth", "hide apron", "ore tub"],
#     "pose": ["lifting a boulder overhead"],
#     "race": ["duergar"],
#     "role": ["laborer"],
#     "weapons": ["sledgehammer"]}}
#  ]}
# ///
